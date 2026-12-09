# The Windows installer stage of CI (.github/workflows/ci.yml), on this PC:
# what a company's IT does with its own certificate. Make a throwaway
# code-signing certificate this PC trusts, sign lynxer.exe, build the .msi
# around it, sign the .msi, install it silently, run lynxer, check both
# signatures, then uninstall and check nothing is left (install folder, PATH
# entry). The PC is put back either way: lynxer uninstalled (unless it was
# already installed), the certificate gone from every store.
#
#   just test::msi     from a terminal opened with "Run as administrator"
#
# Needs cargo-wix, cargo-about and WiX Toolset 3, all
# pinned in mise.toml and installed by `just test::installer` (`mise install`).
$ErrorActionPreference = 'Stop'

# See wix/sign.ps1: Windows PowerShell started from PowerShell 7 needs its own module path.
if ($PSVersionTable.PSEdition -ne 'Core') {
    $env:PSModulePath = @(
        "$HOME\Documents\WindowsPowerShell\Modules"
        "$env:ProgramFiles\WindowsPowerShell\Modules"
        "$PSHOME\Modules"
    ) -join ';'
}

$me = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $me.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Trusting a certificate and installing an .msi need an administrator terminal: open one with "Run as administrator" and run this again.'
}

# Whether the machine PATH, as the registry holds it now, lists $dir.
function System-Path-Has([string] $dir) {
    $path = [Environment]::GetEnvironmentVariable('Path', 'Machine')
    return @($path -split ';' | Where-Object { $_.TrimEnd('\') -ieq $dir.TrimEnd('\') }).Count -gt 0
}

$exe = "$env:ProgramFiles\lynxer\bin\lynxer.exe"
$hadLynxer = Test-Path $exe
$msi = $null
$installed = $false

$cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject 'CN=lynxer CI throwaway' -CertStoreLocation Cert:\CurrentUser\My
$thumb = $cert.Thumbprint
$cer = Join-Path ([IO.Path]::GetTempPath()) "lynxer-throwaway-$thumb.cer"
try {
    Export-Certificate -Cert $cert -FilePath $cer | Out-Null
    Import-Certificate -FilePath $cer -CertStoreLocation Cert:\LocalMachine\Root | Out-Null
    Import-Certificate -FilePath $cer -CertStoreLocation Cert:\LocalMachine\TrustedPublisher | Out-Null
    Write-Host "== throwaway certificate $thumb trusted on this PC"

    $env:LYNXER_SIGN_THUMBPRINT = $thumb
    just test::installer
    if ($LASTEXITCODE -ne 0) { throw "just test::installer exited $LASTEXITCODE" }

    $msi = (Get-ChildItem target/installer/*.msi | Sort-Object LastWriteTime | Select-Object -Last 1).FullName
    Write-Host "== installing $msi"
    $p = Start-Process msiexec -ArgumentList "/i `"$msi`" /qn /norestart" -Wait -PassThru
    if ($p.ExitCode -ne 0) { throw "msiexec exited $($p.ExitCode)" }
    $installed = $true
    & $exe --version
    if ($LASTEXITCODE -ne 0) { throw "$exe --version exited $LASTEXITCODE" }

    foreach ($license in 'LICENSE-MIT', 'LICENSE-APACHE', 'THIRD-PARTY-NOTICES.txt') {
        if (-not (Test-Path "$env:ProgramFiles\lynxer\$license")) { throw "$license was not installed beside bin" }
    }
    Write-Host '== license files and third-party notices installed'

    # build.rs: code signing (SignPath) requires name and version on every signed file.
    $info = (Get-Item $exe).VersionInfo
    $want = ((& $exe --version) -split ' ')[-1]
    if ($info.ProductName -ne 'lynxer' -or $info.ProductVersion -ne $want) {
        throw "lynxer.exe version resource: '$($info.ProductName)' '$($info.ProductVersion)', want 'lynxer' '$want' (build.rs; needs the Windows SDK's rc.exe)"
    }
    Write-Host "== lynxer.exe carries product name and version $want"

    foreach ($file in $msi, $exe) {
        $sig = Get-AuthenticodeSignature $file
        if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Thumbprint -ne $thumb) {
            throw "${file}: $($sig.Status) $($sig.StatusMessage)"
        }
        Write-Host "${file}: signed by $($sig.SignerCertificate.Subject)"
    }

    # winget validation fails a package whose uninstall leaves anything behind (#6).
    $bin = Split-Path $exe
    if (-not (System-Path-Has $bin)) { throw "$bin was not added to the system PATH" }
    Write-Host "== $bin on the system PATH"
    if ($hadLynxer) {
        Write-Warning 'lynxer was installed before this run: uninstall not checked'
    } else {
        $p = Start-Process msiexec -ArgumentList "/x `"$msi`" /qn /norestart" -Wait -PassThru
        if ($p.ExitCode -ne 0) { throw "uninstall: msiexec exited $($p.ExitCode)" }
        $installed = $false
        if (System-Path-Has $bin) { throw "uninstall left $bin on the system PATH" }
        if (Test-Path "$env:ProgramFiles\lynxer") { throw "uninstall left $env:ProgramFiles\lynxer" }
        Write-Host '== uninstall removed the install folder and the PATH entry'
    }
    Write-Host '== installer stage passed'
}
finally {
    if ($installed -and -not $hadLynxer) {
        $p = Start-Process msiexec -ArgumentList "/x `"$msi`" /qn /norestart" -Wait -PassThru
        if ($p.ExitCode -ne 0) { Write-Warning "uninstall: msiexec exited $($p.ExitCode); remove lynxer from Installed apps" }
    }
    foreach ($store in 'Cert:\LocalMachine\Root', 'Cert:\LocalMachine\TrustedPublisher') {
        Remove-Item "$store\$thumb" -ErrorAction SilentlyContinue
    }
    Remove-Item "Cert:\CurrentUser\My\$thumb" -DeleteKey -ErrorAction SilentlyContinue
    Remove-Item $cer -ErrorAction SilentlyContinue
    if (Get-ChildItem Cert:\CurrentUser\My, Cert:\LocalMachine\Root, Cert:\LocalMachine\TrustedPublisher | Where-Object Thumbprint -eq $thumb) {
        Write-Warning "throwaway certificate $thumb is still in a store: remove it in certmgr.msc"
    } else {
        Write-Host '== throwaway certificate removed'
    }
}
