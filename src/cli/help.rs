//! The walkthroughs under `--help`: enough to use lynxer with nothing but
//! the binary. `-h` stays the short list and points here.

/// Under every `-h`, and under the usage a bare `lynxer` prints.
pub const MORE: &str = "Use --help instead of -h for a walkthrough and examples.";

pub const ROOT: &str = "\
How it works:
  A workspace is the MethodManager folder that holds Workspace.config, the
  User.*.config files, Configuration, Methods and Scripts.
  1. `lynxer export` copies one method and everything it needs out of a
     workspace into a bundle, a .bdl file. It only reads the workspace.
  2. `lynxer import` installs a bundle into another workspace. It asks before
     every change, and --dry-run shows the questions and writes nothing.

Try it without an instrument (writes only under the current folder):
  lynxer mock --seed 44 --instruments 2 --methods 1 --with runnable --out try
  lynxer export --method \"Workflow VVP96 01.met\" --instrument try/MK100
  lynxer import --bundle Workflow_VVP96_01.bdl --instrument try/MK200 --dry-run
Then run the last line without --dry-run to answer the questions.

With your own workspaces (copy the destination folder first):
  lynxer export --method My.met --instrument C:\\MethodManager4\\Workspaces\\A
  lynxer import --bundle My.bdl --instrument C:\\MethodManager4\\Workspaces\\B --dry-run

Exit status: 0 done, 1 stopped or failed, 2 wrong arguments.
More on one command: lynxer export --help (or import, alias, mock).";

pub const EXPORT: &str = "\
What goes in the bundle:
  The method and every method it runs with Run Sub, the scripts they run, the
  labware, tips and profiles they name, the workspace variables they read, and
  the devices, tools and worktable locations they use. A .bdl is a zip: you
  can unzip it and look. Editing it makes import refuse it.
  Export stops when the method names labware the workspace does not define.

Examples:
  A method by file name, when only one method has it:
    lynxer export --method Stamp.met --instrument C:\\MethodManager4\\Workspaces\\A
  A method in a folder under Methods, from an export zip, into a folder:
    lynxer export --method QC/Stamp.met --instrument A.zip --out bundles/";

pub const IMPORT: &str = "\
What it asks:
  [Y/n]           add what the workspace lacks. Enter is yes; no cancels the
                  whole import and nothing is written.
  [keep/replace]  the workspace has the same name with other values. Enter
                  keeps the workspace's.
  [keep/remove]   an earlier import added a method the source has dropped.
                  Enter keeps it.

What it reports:
  BLOCKING  the workspace cannot run the method (a device, tool head,
            worktable or enough locations missing). Nothing is written.
  Placed    a labware stack goes to another location on this deck.
  MIR       a warning after writing: a liquid step with no tips, an overfilled
            well, or a step that does other work than it did at the source.
            Warnings do not undo the import. Read them before running.
  Translate the method's steps are rewritten for another tool head. Such a
            method opens with a message until someone has revalidated it.

Good to know:
  The destination is a live workspace folder, not a zip. Close it in
  MethodManager and copy the folder first: there is no undo command.
  lynxer keeps its records in .lynxer inside the workspace. Importing a newer
  export of the same method updates what the last import wrote.

Examples:
  lynxer import --bundle Stamp.bdl --instrument C:\\MethodManager4\\Workspaces\\B --dry-run
  lynxer import --bundle Stamp.bdl --instrument C:\\MethodManager4\\Workspaces\\B";

pub const ALIAS: &str = "\
Example:
  lynxer alias --name B --instrument C:\\MethodManager4\\Workspaces\\B
  lynxer import --bundle Stamp.bdl --instrument B --dry-run

Saving a name again replaces it. Names are kept in .config/lynx/config.ini in
your home folder (in %APPDATA% on Windows); LYNX_CONFIG_PATH names another
file. Edit the file to remove a name.";

pub const MOCK: &str = "\
Values for --with, comma separated:
  Methods
    runnable            methods MethodManager can run in simulation mode
    template=T          transfer, stamp, serial-dilution, tip-load-test, workflow
    wild                steps in unusual orders, kept only when they check clean
    branches            every arm of an If does work
    references          some values come from variables
    varied-channels     channels of a step move different volumes
    tour                methods that use every command (implies runnable)
    plates=P            what stamps work: 96, 384, reservoir-to-384
    quadrants=Q         one-after-other, looped, loop-around-sub
  Instrument
    head=H              head the methods use: VVP96, 24SV, 96SV, 384SV
    tools=H+H           pipette tools on the instrument
    dual-worktable      a left and a right arm
    liconic, lunatic, bioshake  integration devices
    locations=N         how many deck locations
    sysdefs=S           vendor tip definitions: ddx, ddi-ddx, ddx-old
    generation=G        current, old (older files lack some fields)
    anything            may also draw a dual deck and integration devices
    workspace-name, quirks, clutter  oddities real exports have
  Second and later instruments
    renamed-locations   other location names than the first
    missing-device      only the first has a LiCONiC
    sibling-tools=H+H   other pipette tools than the first
  With --fleet
    exchange            the first three carry 384SV, 96SV and VVP96

Examples:
  Two workspaces to move a method between:
    lynxer mock --seed 44 --instruments 2 --methods 1 --with runnable --out try
  A method that has to change tool heads:
    lynxer mock --seed 7 --instruments 2 --methods 1 --out heads \\
      --with runnable,template=stamp,tools=VVP96,sibling-tools=96SV";

#[cfg(test)]
mod tests {
    use super::MOCK;
    use crate::mock::dims::KNOWN;

    #[test]
    fn mock_help_names_every_with_value() {
        let words: Vec<&str> = MOCK.split([' ', ',', '=', '\n']).collect();
        let missing: Vec<_> = KNOWN.iter().filter(|k| !words.contains(k)).collect();
        assert!(
            missing.is_empty(),
            "not in `lynxer mock --help`: {missing:?}"
        );
    }
}
