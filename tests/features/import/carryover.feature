@local
Feature: Importing a bundle into a workspace
  `lynxer import --bundle B --instrument W` reads an export bundle and
  installs its method tree into workspace W. Every workspace owns its user
  configuration: labware definitions, pipette schemes, pressure profiles,
  motion profiles, axis and gripper speeds, and workspace variables with
  their values. A method names labware by GUID and name and everything else
  by plain name, directly or through a variable. Import finds each thing the
  bundle's methods use already on W, or adds it to W, asking first.

  Two users on two instruments create the same plate independently and get
  different ids and often different names, and every instrument tunes its
  plates for its own deck (heights, well depths, tip touch; the fleet has
  20 GUIDs whose values differ between instruments). So labware is matched
  on W in this order:
  - same GUID or same name, same well grid (rows x columns): the same
    plate, tuned for W. W's definition is used and the tuned fields are
    reported ("tuned differently on MK200"); nothing is added or asked.
  - same GUID or same name, a different well grid: a different plate. The
    incoming one is added renamed, "<name> (MK100)" under a new GUID.
  - same values under another GUID and name (ignoring the labels Id, Name,
    Notes, Manufacturer, PartNumber, Color, WellColor, ReadOnly, Display):
    W's definition is reused and the method rewritten to it.
  - nothing matches: the bundle's definition is added.

  Every change to W is a decision the user confirms: add a missing or
  renamed definition, a variable, a method, or a script; reuse W's identical
  definition under its own id; for a profile with the same name and a
  different value, keep W's or replace it. A table variable W holds with a
  different value is added as "<name>_MK100" with the bundle's value, and the
  imported methods read that one (in variable parameters and in #name#
  tokens of text), so neither workspace's methods change meaning: keeping
  W's value of a plate variable named a plate the imported layout lacked
  (tests/data/mm4/MK8669398689879528635-shuffle-variable-clash.log). MM4
  matches variable names ignoring case, so W's "Plate" is the variable an
  imported method reading "plate" gets: holding the same value it is reused,
  holding another the bundle's is added renamed
  (tests/data/mm4/MK2502877348344245060-shuffle-variable-case.log). MM4
  keeps a value a method assigns in the table, so a table variable W's
  methods assign is added renamed too, and a variable the bundle's methods
  only assign is renamed in them when W's table holds that name
  (tests/data/mm4/MK17532318403586101658-shuffle.log). A
  variable whose value names a nest or labware the import moves holds the
  new name. A method the bundle brings
  to a path where W already has a different method is installed renamed,
  "<name> (MK100).met", and W's stays. On a terminal each decision is a
  prompt; otherwise one answer is read per line from stdin. `--yes` takes
  every prompt's default: add, reuse, keep W's profile value.
  `--dry-run` prints the decisions and writes nothing. Declining stops the
  import and changes nothing. The bundle is only read.

  Blocking findings stop before any prompt and change nothing: a device W
  lacks (a barcode reader counts: its read feeds the method's data), a tool
  head W lacks and lynxer cannot translate to (heads.feature), no tipbox the
  destination tool can load, more labware stacks than W's deck has nests.

  Placement never fails on names or positions: decks name their nests
  wildly differently. Each labware stack goes to a nest of the same name if
  W has one, else a free nest of the same footprint, else any free nest,
  and every move is reported (`Placed SOURCE_1: Loc_07 -> bravo_3`) so the
  engineer can rearrange the deck after opening the method. The
  zero-footprint `WORKTABLESOURCETAG<time>` stamp every worktable carries
  is not a nest: MM4 does not offer it. The waste goes
  to W's waste; with no waste nest on W, tips are ejected back into their
  tipbox. A Set Output naming an IO label W lacks becomes a Comment
  `lynxer:note:: ...`.

  Importing a bundle whose result is already in W is a null import: no
  prompts, nothing written, exit 0.

  Background:
    Given a clean lynxer home
    And a mock pair "MK100" and "MK200" with one method on "MK100"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"

  Scenario: The installed method tree runs where it landed
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then every "Run Sub" Filename in the methods installed on "MK200" resolves to a .met on "MK200"
    And every "Run Script" Filename resolves to a .cs on "MK200"
    And every resource-map LocationName in the installed methods exists on that "MK200" worktable
    And every name the installed methods use is defined on "MK200"
