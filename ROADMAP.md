# Roadmap

## Where this is going

Deploy methods across a fleet of Dynamic Devices Lynx instruments: write a
method once, and have every instrument that should run it receive a copy
rewritten for its own deck, labware, and settings.

How methods will reach instruments (pulled by each instrument, published
from a central service, served over the lab intranet) is not decided yet.
That decision waits until moving one method between two workspaces on one
machine is something you can trust without checking by hand. That is the
work today.

## How lynxer decides what matches

A method names things that belong to the workspace it was written on:
devices, tool heads, worktable locations, labware, tip types, pipetting
and motion profiles, workspace variables, and other methods and scripts.
`lynxer export` gathers one method and everything it names into a bundle;
`lynxer import` installs the bundle into another workspace. Each
thing is either found on the destination, adapted, added, or reported as a
blocker. Every change to the destination is a question you answer first,
and answering no to an addition cancels the import with nothing written.

**Works today** (specified in `tests/features/import/export.feature`,
`carryover.feature` and `update.feature` unless an entry names another)

- **Devices** must exist on the destination. A missing device the methods
  use (a barcode reader counts) stops the import, and so does a tool head
  that rides the other arm of a dual deck.
- **Tool heads** (`tests/features/import/heads.feature`). A missing head
  stops the import unless the destination carries one that can lay down
  the same volume in every well. Stamp methods are then translated after
  you confirm, and open with a notice that they must be revalidated:
  - VVP96 and 96SV stand in for each other step for step.
  - A 384SV stamp becomes four quadrant passes on 96SV or VVP96, each
    with fresh tips.
  - Four quadrant passes that do the same work fold into one 384SV stamp,
    whether the method wrote them out, looped them, or looped a Run Sub.
    Export records every pass of every tip cycle in the manifest so import
    can tell.
  - Tips the destination tool cannot load are swapped for the smallest
    tipbox the destination defines that fits the tool and the volume.
  - A destination with two heads takes the first the work fits.

  Work that does not fit (channels or quadrants that differ, a volume
  above the tool's maximum, a volume or offset only the run knows) stops
  the import and names the step.
- **Worktable locations.** Each labware stack goes to a location of the
  same name, else a free location of the same footprint, else any free
  location. Every move is reported. The import stops only when the method
  places more stacks than the destination has locations.
- **Labware matched by what it is, not what it is called.** Two people who
  define the same plate on two instruments get different ids and usually
  different names, and every instrument tunes its plates for its own deck.
  Matching order on the destination:
  1. Same id or name, same well grid: the same plate, tuned for the
     destination. The destination's definition is used and the differences
     are reported.
  2. Same id or name, different well grid: a different plate. The incoming
     one is added renamed, for example `96 Well Plate (LM100)`.
  3. Same measurements under another id and name (names, notes,
     manufacturer, part number, and colors are ignored): the destination's
     definition is reused and the method rewritten to it.
  4. No match: the source's definition is added.
- **Tip types and tipboxes** are carried over the same way. With no
  tipbox the destination's tool can load, the import stops.
- **Profiles** (pipette schemes, pressure, motion, axis and gripper speeds)
  match by name. Missing ones are added; one with the same name but
  different values keeps the destination's unless you choose to replace it.
- **Workspace variables** the methods read are added with the source's
  values. One the destination holds with a different value, or that the
  destination's own methods assign, is added renamed (`Volume_LM100`) and
  the imported methods read that one, so neither workspace's methods
  change meaning.
- **Sub-methods and scripts** travel with the method at their paths under
  `Methods/`. A different method already at a path stays; the incoming one
  is added renamed.
- **Importing again.** A receipt in the workspace records what an import
  wrote. A newer export of the same method updates those files and
  definitions in place, asks about anything changed on the destination
  since, and offers to remove sub-methods the source dropped.
- **The installed method checked** (`tests/features/import/mir.feature`).
  After writing, import reads the method as the destination will run it,
  warns of problems such as a liquid step with no tips or an overfilled
  well, and compares it with the run the bundle recorded on the source.
  Warnings never stop the import.
- **Aliases.** `lynxer alias` saves a workspace under a name that `export`
  and `import` accept.

## Next

- **Each matching rule checked on its own.** Bundle import is exercised
  end to end over many generated workspaces, but few labware, profile and
  variable rules have a scenario of their own: those need the workspace
  generator to produce pairs that differ in exactly one way. Until they
  exist, check an import with `--dry-run`.
- **Head translation.** Moving a looped 96SV quadrant stamp that picks its
  tipbox inside the loop to VVP96 (issue #45) stops the import today, and
  24SV is not translated. A volume split into passes (issue #22) has not yet
  run in MethodManager.
- **Translated methods proven in MethodManager.** `just mm4::shuffle::run`
  generates a fleet whose first three workspaces exchange methods across
  384SV, 96SV and VVP96, imports every method into every other workspace,
  and runs the imported methods in MethodManager 4's simulation mode with
  no clicks. On the three head workspaces 10 of 12 imports went in and all
  10 passed; the other two are issue #45. Simulation moves no liquid. Still
  to see: how a method that pauses or asks for input is reported.
- **Dual and single decks.** A
  method written on a dual deck goes to a single-deck workspace, or back:
  the two arms' worktables merge onto one, and arm-named grippers and axes
  follow.
- **Workspaces where they live.** Network shares and instrument PCs over
  UNC paths, then GitHub repositories and S3 buckets, each with the sign-in
  it needs.
- **MethodManager version.** Record which MethodManager 4 release lynxer
  was last verified against, so an update is noticed and reviewed (issue
  #47).
- **Installers.** Today lynxer has to be built from source. The goal is a
  signed `.msi` that lab IT can approve and install on instrument PCs
  without Rust. `just test::msi` builds, test-signs and installs it on
  Windows; nothing is published anywhere before version 1.0.0. In order:
  1. *Public repository* (issues #30 to #32, #90): hash every name a lab
     chose in the fixtures with `lynx-hash` (#90), run every stage on the
     hashed copies, regenerate the catalog from them, then open the
     repository.
  2. *1.0.0* (issues #33 and #34): the first GitHub release, made by hand
     and unsigned or test-signed, then `winget install`.
  3. *Signed releases* (issues #35 to #39): apply to SignPath Foundation,
     which accepts only projects that have already released, then build,
     sign and publish each release from a tag.

  `brew install` comes after the first public release; it has no issue yet.

## Later

- **`replace`**: change a variable's value across many methods at once.
- **Fleet delivery**, once the mechanism is chosen.

## Contact

Samuel Mohler ([samuel.s.mohler@gmail.com](mailto:samuel.s.mohler@gmail.com))
