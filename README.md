<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/dynamic-devices-white.png">
    <img alt="Dynamic Devices" src=".github/assets/dynamic-devices-dark.png" width="354">
  </picture>
</p>

# lynxer

Move methods between Dynamic Devices Lynx liquid handlers. `lynxer export`
packs a method and everything it needs from its MethodManager workspace
into one bundle file; `lynxer import` installs that bundle into another
workspace, checking it against what that workspace has and asking before
every change.

## Install

**Windows:** download `lynxer-<version>-x86_64.msi` from the
[latest release](https://github.com/smohler/lynxer/releases/latest) and
run it. It installs lynxer for every user and adds it to the system PATH;
open a new terminal and run `lynxer --version`. Releases are not yet signed
by a public certificate authority, so Windows SmartScreen may warn first.

**From source** (Linux, macOS, or Windows without the installer):

1. Install Rust from [rustup.rs](https://rustup.rs). On Windows, also
   install the Visual Studio C++ Build Tools when rustup asks for them.
2. Clone and install:

   ```bash
   git clone https://github.com/smohler/lynxer.git
   cd lynxer
   cargo install --path .
   ```

3. Check it works:

   ```bash
   lynxer --version
   ```

## Try it

You don't need a MethodManager workspace to start: `lynxer mock` generates
a pair to try it on.

```bash
lynxer mock --seed 44 --instruments 2 --methods 1 --with runnable --out try/
lynxer export --method "Workflow VVP96 01.met" --instrument try/MK100
lynxer import --bundle Workflow_VVP96_01.bdl --instrument try/MK200 --dry-run
```

The dry run prints every question the import would ask and writes nothing.
Run it again without `--dry-run` to answer them and install, or with
`--yes` to take every default. `lynxer --help` and `lynxer <command> --help`
explain each command with examples.

## Commands

### export

```bash
lynxer export --method Method.met --instrument WORKSPACE [--out FILE-OR-FOLDER]
```

Writes `Method.bdl`: a zip laid out like a workspace that holds the method,
every method it runs with Run Sub, the scripts they run, and the labware,
tips, profiles, variables, devices and worktable locations they use.
`--instrument` takes a workspace folder, a MethodManager export zip, or an
alias. Export only reads the workspace.

### import

```bash
lynxer import --bundle Method.bdl --instrument WORKSPACE [--yes | --dry-run]
```

Installs a bundle into a workspace folder. **It writes into that
workspace**: close the workspace in MethodManager, copy the folder first,
and start with `--dry-run`.

- **Labware, tips, profiles and variables** the destination lacks are
  added; ones that differ keep the destination's unless you choose
  otherwise; name clashes are added under a new name.
- **Labware stacks** go to a worktable location of the same name, else one
  of the same footprint, else any free one, and every move is reported.
- **Tool heads:** if the destination lacks the head the methods use but
  has VVP96, 96SV or 384SV, stamp methods are translated to it after one
  confirmation. A translated method opens with a comment and a message
  asking you to revalidate it.
- **It stops before writing anything** when the destination lacks a device
  or head the methods need, the worktable they run on, or enough locations,
  and says why.
- **After installing**, it checks the method as the destination will run
  it and warns (`MIR ... step N:`) about problems such as pipetting with no
  tips, or work that changed from the source.

Importing a newer export of the same method updates what the last import
wrote. lynxer keeps a record of that under `.lynxer/` in the workspace,
which MethodManager ignores.

### alias

```bash
lynxer alias --instrument C:\MethodManager4\Workspaces\LM200 --name LM200
lynxer export --method Method.met --instrument LM200
```

Saves a short name for a workspace, usable wherever `--instrument` is.
Names live in `.config/lynx/config.ini` in your home folder (`%APPDATA%` on
Windows); set `LYNX_CONFIG_PATH` to use another file.

### mock

```bash
lynxer mock --seed 7 --instruments 2 --methods 2 --out mock/
```

Generates synthetic workspaces and methods. The same seed always writes
the same workspaces; `--zip` writes export zips instead of folders.

## Share a workspace without its names

`lynx-hash` writes a copy of a workspace in which every name your lab chose
(methods, folders, variables, labware, tips, profiles) is replaced by a
code, the same name the same way everywhere, so the copy still loads and
runs:

```bash
cargo run -p lynx-hash -- WORKSPACE... --out DIR [--strip]
```

`--strip` also replaces scripts with stubs that still run, the text of
comments and messages with `Note`, and data files with empty ones. The test
workspaces in this repository were made this way.

## Develop

```bash
cargo test        # the fast tests
cargo fmt && cargo clippy --all-targets
```

For the full suite, install [mise](https://mise.jdx.dev) and run
`mise trust && mise run setup` once, then `just test`. See
[CONTRIBUTING.md](CONTRIBUTING.md) for how the code and tests are laid out
and how to send a pull request.

## License

Licensed under either of the [MIT license](LICENSE-MIT) or the
[Apache License, Version 2.0](LICENSE-APACHE), at your option. Unless you
state otherwise, any contribution you submit for inclusion in lynxer is
licensed the same way, with no additional terms.

lynxer sends nothing over the network. Maintained by Samuel Mohler
([smohler@labautomators.com](mailto:smohler@labautomators.com)).
