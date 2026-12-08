# Signs each file with a code-signing certificate from this PC's certificate
# store, then checks that Windows accepts the signature here.
#
#   powershell -File wix/sign.ps1 target\release\lynxer.exe
#
# Uses only what Windows ships (no SDK, no signtool), because on a locked-down
# PC nothing unsigned can be run to do the signing.
#
#   LYNXER_SIGN_THUMBPRINT   which certificate, when the store holds several
#   LYNXER_SIGN_TIMESTAMP    time stamp server (http://...) so the signature
#                            outlasts the certificate
param(
    [Parameter(Mandatory = $true, ValueFromRemainingArguments = $true)]
    [string[]]$Path
)
$ErrorActionPreference = 'Stop'

# Started from PowerShell 7 (or a shell it started), Windows PowerShell inherits
# PowerShell 7's module path, loads the wrong Security module and loses the
# certificate commands. Give it back its own.
if ($PSVersionTable.PSEdition -ne 'Core') {
    $env:PSModulePath = @(
        "$HOME\Documents\WindowsPowerShell\Modules"
        "$env:ProgramFiles\WindowsPowerShell\Modules"
        "$PSHOME\Modules"
    ) -join ';'
}
Import-Module Microsoft.PowerShell.Security

# Certificates that can sign code: a private key and the code-signing usage.
# Read through .NET, not `Get-ChildItem -CodeSigningCert`, which exists only
# when the certificate provider loaded cleanly.
$codeSigning = '1.3.6.1.5.5.7.3.3'
$certs = foreach ($location in 'CurrentUser', 'LocalMachine') {
    $store = New-Object System.Security.Cryptography.X509Certificates.X509Store('My', $location)
    $store.Open('ReadOnly')
    $store.Certificates | Where-Object {
        $_.HasPrivateKey -and ($_.Extensions | Where-Object {
            $_ -is [System.Security.Cryptography.X509Certificates.X509EnhancedKeyUsageExtension] -and
            ($_.EnhancedKeyUsages | Where-Object { $_.Value -eq $codeSigning })
        })
    }
    $store.Close()
}
if ($env:LYNXER_SIGN_THUMBPRINT) {
    $certs = $certs | Where-Object { $_.Thumbprint -eq $env:LYNXER_SIGN_THUMBPRINT }
}
$cert = $certs | Select-Object -First 1
if (-not $cert) {
    throw 'No code-signing certificate in the Personal store of this user or PC. Ask IT for one.'
}

foreach ($file in $Path) {
    $opts = @{ FilePath = $file; Certificate = $cert; HashAlgorithm = 'SHA256' }
    if ($env:LYNXER_SIGN_TIMESTAMP) { $opts.TimestampServer = $env:LYNXER_SIGN_TIMESTAMP }
    Set-AuthenticodeSignature @opts | Out-Null
    $sig = Get-AuthenticodeSignature $file
    if ($sig.Status -ne 'Valid') {
        throw "${file}: signature is $($sig.Status): $($sig.StatusMessage)"
    }
    Write-Host "signed ${file} as $($cert.Subject)"
}
