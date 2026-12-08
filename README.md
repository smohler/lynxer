<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/dynamic-devices-white.png">
    <img alt="Dynamic Devices" src=".github/assets/dynamic-devices-dark.png" width="354">
  </picture>
</p>

# lynxer

Move methods between Dynamic Devices Lynx liquid handlers. lynxer exports
a method and everything it needs from its workspace as a bundle, checks
the bundle against the workspace it is going to (devices, tool heads,
worktable locations, labware, tips, profiles and variables), brings along
what the destination lacks, rewrites what can be rewritten, and tells you
what cannot.

## Install

lynxer builds from source with Rust. There are no prebuilt binaries yet.

1. Install Rust from [rustup.rs](https://rustup.rs). On Windows, also
   install the Visual Studio C++ Build Tools when rustup asks for them.
2. Install lynxer from a clone of this repository:

   ```bash
   git clone https://github.com/smohler/lynxer.git
   cd lynxer
   cargo install --path .
   ```

3. Check it is on your `PATH`:

   ```bash
   lynxer --version
   ```

### Windows installer

Releases will carry a `lynxer-<version>-x86_64.msi` so a PC needs no Rust;
none is published yet. The first, 1.0.0, will not carry a trusted
signature: SignPath signs only projects that have already released (see
[Code signing policy](#code-signing-policy)). Signed releases follow once
SignPath accepts the project. The installer needs administrator rights and
installs for every user of the PC:

- `lynxer.exe` goes to `C:\Program Files\lynxer\bin`, and that folder is
  added to the system `PATH`. Open a new terminal afterwards: one that was
  already open does not see the change.
- The license files sit beside `bin`.
- To install without clicks: `msiexec /i lynxer-<version>-x86_64.msi /qn`.
- To remove it: Settings, Apps, Installed apps, lynxer.

### If your IT blocks it

On a locked-down Windows PC, policy may refuse to run a program it has no
trusted signature for. `lynxer.exe` is one file with nothing else to
install, so the way through is a signature your company already trusts:
its own. Ask IT for a code-signing certificate, build lynxer on a PC that
is allowed to build, and sign the result with the tools Windows ships:

```powershell
cargo build --release
$cert = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert | Select-Object -First 1
Set-AuthenticodeSignature target\release\lynxer.exe $cert
```

Add `-TimestampServer` with the address IT gives you so the signature
outlasts the certificate. The signed `lynxer.exe` can then be copied to
any PC your policy covers. IT can sign and roll out the `.msi` the same
way (`wix/sign.ps1`).

## Try it

lynxer moves methods as bundles: `export` writes one from the workspace a
method lives in, `import` installs it into another workspace. `lynxer mock`
generates a pair of workspaces to try it on:

```bash
lynxer mock --seed 44 --instruments 2 --methods 1 --with runnable --out try/
lynxer export --method "Workflow VVP96 01.met" --instrument try/MK100
lynxer import --bundle Workflow_VVP96_01.bdl --instrument try/MK200 --dry-run
```

The dry run prints every decision the import would ask about (labware to
add, profiles that differ, where each plate was placed on MK200's deck)
and writes nothing. Drop `--dry-run` to answer them and install.
`lynxer --help` carries this walkthrough, and `lynxer <command> --help`
explains one command with examples.

## Export a bundle

```bash
lynxer export --method Method.met --instrument WORKSPACE [--out FILE-OR-FOLDER]
```

| Option         | What it takes                                                    |
| -------------- | ---------------------------------------------------------------- |
| `--method`     | A path under `Methods/`, or a file name that is unique there     |
| `--instrument` | Workspace folder, MethodManager export zip, or an alias          |
| `--out`        | Bundle file, or a folder for it (default: the current folder)    |

A bundle is a `.bdl` file named after the method (`Method.bdl`): a zip laid
out like a workspace that holds only what the method needs. The method and
every method it runs with Run Sub, the scripts they run, the labware,
tipbox, tip type and profile definitions they name, the workspace variables
they read, and the devices, tools and worktable locations they use. You can
unzip it and read it. A `manifest.toml` inside records what was exported,
a checksum of every file, and what each tip cycle pipettes (plate, volume
and well offset of every pass, with loops run through), which is what lets
import move the method to another head. `method.mir` beside it is the method
as it runs on the source deck, for import to compare the installed method
with.

Export only reads the workspace. It stops when the method names labware
the workspace does not define.

## Import a bundle

```bash
lynxer import --bundle Method.bdl --instrument WORKSPACE [--yes | --dry-run]
```

| Option           | What it takes                                                |
| ---------------- | ------------------------------------------------------------ |
| `--bundle`       | The `.bdl` file `lynxer export` wrote                        |
| `--instrument`   | Workspace folder to install into, or an alias                |
| `--yes`          | Take every prompt's default: add, reuse, keep the workspace's |
| `--dry-run`      | Print the decisions and write nothing                        |
| `--allow-edited` | Accept a bundle whose files were changed after export        |

**This writes into the destination workspace**, so it must be the live
workspace folder, not an export zip. Close the workspace in
MethodManager and copy the folder first: there is no undo command. Run with
`--dry-run` before the real import. lynxer records what it did under
`.lynxer/` in the workspace. A bundle is the only thing import takes; there
is no import of a loose `.met` file.

lynxer looks for each thing the methods use on the destination and asks
before every change:

- **Labware and tipboxes**: a plate the destination already has (same id or
  name, same well grid) is used as the destination defines it. The same plate under
  another id and name is reused and the method rewritten to it. A
  different plate under the same id or name is added as
  `<name> (<source>)`. Anything else is added.
- **Tip types and profiles** (pipette schemes, pressure, motion, axis and
  gripper speeds): missing ones are added. One with the same name and
  different values keeps the destination's unless you answer `replace`.
- **Workspace variables** the methods read are added with the source's
  values. One the destination holds with a different value, or that its own
  methods assign, is added as `<name>_<source>` and the imported methods
  read that one. Names match ignoring case, as in MethodManager.
- **Methods and scripts** land at the same path under `Methods/`. Where
  the destination has a different method at that path, the incoming one
  is added as `<name> (<source>).met`.
- **Worktable locations**: each labware stack goes to a location of the
  same name, else a free one of the same footprint, else any free one.
  Every move is reported.
- **Tool heads**: when the destination lacks the head the methods use but
  carries one that can do the same work, stamp methods are translated to
  it after one confirmation. VVP96 and 96SV stand in for each other step
  for step. A 384SV stamp becomes four quadrant passes on a 96-channel
  head, each with fresh tips, and four quadrant passes that do the same
  work (written out, looped, or looped around a Run Sub) fold into one
  384SV stamp. Where the destination's tool cannot load the bundle's
  tips, lynxer picks the smallest tipbox the destination defines that
  fits the tool and holds the volume. A translated method is not the
  method that was validated: it opens with a `lynxer:revalidate::` comment
  and a message that holds the run until someone acknowledges it. Whoever
  revalidates the method removes both.

Answering no to an "add" question cancels the import with nothing
written. `--yes` adds, reuses, and keeps the destination's profile values.

The import **stops before asking anything** when the destination lacks a
device the methods use (a barcode reader counts), a tool head lynxer
cannot translate to, the worktable (Left or Right) they run on, or enough
deck locations for their labware, or when the tool head rides the other arm
of a dual deck. A head translation that cannot keep the
same volume in every well stops it too, naming the step: channels that
differ going to an SV head, quadrants that differ going to 384SV, a
volume above what the destination tool holds, no tipbox the tool can
load, or a volume only the run knows.

After writing, lynxer reads the installed method as the destination will
run it and prints a `MIR <method> step <n>:` warning for each problem it
finds: a liquid step with no tips, tips loaded twice, a tip or a well
filled past what it holds, or pipetting under a lid. It also compares the
installed method with the one the bundle recorded on the source and warns
where the work changed: a well given another volume, a step reaching
other wells or tips, a step that no longer runs or is new, or a step it
can no longer follow. Moving labware to other nests and translating to
another head over the same wells are not changes. These warnings never
stop the import.

### Importing again

An import leaves a receipt in the workspace (`.lynxer/receipt.toml`;
MethodManager ignores the folder). Import a newer export of the same
method and lynxer updates the files and definitions it wrote last time in
place. Anything you changed on the destination since is yours: lynxer
asks instead of overwriting. A sub-method the source no longer has is
offered for removal, and kept unless you say so. Importing the same
bundle twice changes nothing.

## Aliases

Save a workspace under a short name, then use the name wherever `export`
or `import` take `--instrument`:

```bash
lynxer alias --instrument C:\MethodManager4\Workspaces\LM200 --name LM200
lynxer export --method 'Method.met' --instrument LM200
```

Saving a name again replaces it. Names are kept in `.config/lynx/config.ini`
in your home folder (in `%APPDATA%` on Windows); set `LYNX_CONFIG_PATH` to
use another file. Edit the file to remove a name.

## Not ready yet

Head translation covers stamps between VVP96, 96SV and 384SV; anything
else stops the import and names the step, and 24SV is not translated. A
transfer the destination tool cannot hold in one go runs as several equal
passes on the same tips, after a note in the method; split methods have not
yet run in MethodManager. One case it does not handle yet: a looped 96SV
quadrant stamp that picks its tipbox inside the loop does not move to VVP96
([#13](https://github.com/smohler/lynxer/issues/13)). Generated stamps
translated across 384SV, 96SV and VVP96 have run in MethodManager's
simulation mode, which moves no liquid: revalidate before trusting one.

Moving a method between a dual deck and a single deck is not built. Fetching
workspaces from a file share, GitHub, or S3 is planned. See
[ROADMAP.md](ROADMAP.md).

## Development

For working on lynxer itself, install [mise](https://mise.jdx.dev)
(`brew install mise` or `winget install jdx.mise`), then from the clone run
`mise trust && mise run setup`. It installs the pinned Rust toolchain and
`just`, builds everything, and smoke-tests the CLI. `just` lists the
targets; `just test` runs every suite. On a Windows PC with MethodManager 4,
`just mm4` opens generated workspaces in it, `just mm4::shuffle` imports
every workspace's methods into every other, and `just mm4::shuffle::run`
then runs the imported methods in simulation mode with no clicks and
reports which passed. `just mm4::run` generates one workspace and runs its
workflow the same way. All of them first delete every workspace and system definition
MethodManager holds on that PC, so never run them on one in use. See
[CONTRIBUTING.md](CONTRIBUTING.md) for code style, tests and pull requests.

To share a workspace without the names your lab chose, hash it first:
`cargo run -p lynx-hash -- WORKSPACE... --out DIR` writes a copy of each
workspace (folder or export zip) into `DIR`. Method, script and folder names
(every folder but the ones MethodManager installs), whole variable names,
nests, labware, tip types and profiles are each replaced by twelve letters
and digits, the same name the same way across every workspace you pass, and
MM4 password files are left out. A name a method finds by part (`If name
BeginsWith "Fine"`, a tipbox name it builds from a counter) is hashed piece
by piece, so the method still finds it; one that would then stop matching a
vendor name, and names your workspaces use but don't define, are kept and
listed. Add `--strip` to also leave out what your lab wrote besides names:
each script becomes a stub that still runs and sets the variables it set,
the text of comments, messages and prompts becomes `Note`, and data files
in your folders are emptied. The repository's own test workspaces are
hashed and stripped this way. Keep `--map` private (it undoes the hashing)
and `--salt` too (with it anyone can test a guessed name).

## Code signing policy

Windows releases are to be signed through
[SignPath Foundation](https://signpath.org)'s free code signing for open
source. The application is not yet approved and no release is signed
through it yet; once it is, this section reads "Free code signing provided
by [SignPath.io](https://about.signpath.io), certificate by
[SignPath Foundation](https://signpath.org)".

- Committers and reviewers: [Samuel Mohler](https://github.com/smohler)
- Approvers: [Samuel Mohler](https://github.com/smohler)

Every signed file is built by GitHub Actions on GitHub-hosted runners from
this repository's source, and each release is approved for signing by
hand. A pull request from anyone who is not a committer is reviewed before
it is merged.

**Privacy.** This program will not transfer any information to other
networked systems unless specifically requested by the user or the person
installing or operating it.

## License

Licensed under either of the [MIT license](LICENSE-MIT) or the
[Apache License, Version 2.0](LICENSE-APACHE), at your option. Unless you
state otherwise, any contribution you submit for inclusion in lynxer is
licensed the same way, with no additional terms.

Maintained by Samuel Mohler
([smohler@labautomators.com](mailto:smohler@labautomators.com)).
