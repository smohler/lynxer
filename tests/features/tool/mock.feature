@local
Feature: Mock instruments and methods
  A generator for synthetic Lynx workspaces and methods written on them.
  Output is coherent, not random noise: every method references only
  locations, labware, tip types, devices, and tool heads that exist on its
  instrument, so it loads through the real loaders and resolves cleanly
  against its own instrument. Output is deterministic per seed. Generated
  instrument names use the MK prefix and never resemble real serial numbers.

  Each instrument draws its shape from the dimensions the real fleet shows:
    devices      Core+Lynx, optionally LiCONiC, Lunatic, BioShake
    worktables   Left only, or Left+Right+Complete
    decks        rows (mostly 6) by columns (3 to 11), 50 to 100% of the grid
                 filled with SBS nests (at least 10), plus zero-footprint specials
    naming       Loc_NN, lynx_730i_alpha_N, bravo_N
    labware      6 to 25 user plates, each instrument owns its definitions
    profiles     pipette schemes, pressure profiles, motion profiles, axis and
                 gripper speeds, referenced by methods as plain string values
    tips         1 or 2 user tip types; methods mostly name system DD* tip types
    variables    10 to 280 WorkspaceVariables.config entries; methods read them,
                 assign their own, and read inputs defined nowhere
    system defs  DDX only, DDI+DDX, or DDX with _old decoys
    heads        VVP96, 96, 384
    clutter      Scripts, Output, Worklists, Backups with a nested zip,
                 root folder name unequal to zip stem, utf-16 declaration
                 over utf-8 bytes, generation-dependent missing fields
  Methods are sensible, meaning they follow the real grammar: every step
  carries the real CommandId and the DeviceId of Logic or Lynx, commands
  come from a catalog extracted from real exports, the head picks the command
  family (VVP96, 96SV, 24SV), and every parameter that names an instrument
  entity resolves on that instrument. Shapes come from templates seen in the
  fleet: transfer, stamp, serial dilution, tip-load test, plus composed
  workflows, wrapped in Comment, If/Else/End If, loops and Run Script.
  Methods run other methods with Run Sub: helpers sit in folders under
  Methods/, Filenames are paths relative to Methods/, and calls never cycle.

  `--with plates=384|96|reservoir-to-384` says which labware the stamp
  template works: 384-well plates at both ends, the stamp as it always was
  (96), or a single-well reservoir into a 384-well plate. A 384SV stamps a
  384-well plate in one tip cycle with no offsets, from a 16x24 tipbox. A
  96-channel head reaches one well in four, so it stamps in four quadrant
  passes, row and column offsets 0 0, 0 1, 1 0 and 1 1, fresh tips each
  pass from four tipboxes on nests of their own. `--with quadrants=` says
  how the passes are written: one-after-other (the default) is four tip
  cycles in a row with the offsets as numbers; looped is one tip cycle in a
  Begin Loop / Loop Until over a counter, with an If per quadrant assigning
  the offset variables the liquid steps read and the tipbox the pass loads,
  as the fleet writes it; loop-around-sub keeps that loop in the caller and
  runs the tip cycle in a method under Methods/Quadrants. The workspace
  defines the plates and has the nests, and everything else a mock
  workspace guarantees still holds.

  `--with` pins dimension values; `--cover` guarantees every value appears
  at least once across the instruments of one run.

  `--with wild` writes methods the templates never would: the mock's
  pieces recombined with none of their rules (tip cycles of liquid steps in
  any order, tips held across a loop, loose Load and Eject Tips and liquid
  steps, the workflow blocks, lid steps anywhere, volumes over the whole
  range). Each candidate is lowered to MIR on the workspace being written
  and kept only when the check finds nothing, run as a top-level method:
  the head starts with no tips and holds none at the end. A rejected
  candidate is redrawn from the same seeded stream, up to 64 times, then a
  plain mock method is written instead.

  Background:
    Given a clean lynxer home

  Scenario: Same seed, same bytes
    When I run "lynxer mock --seed 7 --instruments 2 --methods 2 --out ~/a"
    And I run "lynxer mock --seed 7 --instruments 2 --methods 2 --out ~/b"
    Then the exit status is 0
    And the directories "~/a" and "~/b" are byte-identical

  Scenario: Different seeds, different instruments
    When I run "lynxer mock --seed 1 --instruments 1 --out ~/a"
    And I run "lynxer mock --seed 2 --instruments 1 --out ~/b"
    Then the worktable location names under "~/a" and "~/b" differ

  Scenario: Generated workspace loads through the real zip loader
    When I run "lynxer mock --seed 3 --instruments 1 --methods 1 --zip --out ~/out"
    Then the exit status is 0
    And the file "~/out/MK100.zip" exists
    And the archive "~/out/MK100.zip" loads as an instrument with 1 worktable
    And the archive "~/out/MK100.zip" contains 1 method under "Methods/"

  Scenario: Generated workspace is a live folder by default
    When I run "lynxer mock --seed 3 --instruments 1 --methods 1 --out ~/out"
    Then the file "~/out/MK100/Workspace.config" exists
    And the file "~/out/MK100/Configuration/Lynx.Left.Worktable.config" exists
    And the file "~/out/MK100/User.Labware.config" exists
    And the file "~/out/MK100/User.TipType.config" exists
    And the file "~/out/MK100/User.TipboxType.config" exists
    And exactly 1 file matches "~/out/MK100/Methods/*.met"

  Scenario: Generated method round-trips through the writer
    When I run "lynxer mock --seed 3 --instruments 1 --methods 1 --out ~/out"
    Then every method under "~/out/MK100/Methods" parses and round-trips unchanged

  Scenario: Method imports into its own workspace as a null import
    Given I have run "lynxer mock --seed 4 --instruments 1 --methods 1 --out ~/out"
    And "MK100" and "MK100" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK100" with --yes
    Then the exit status is 0
    And stdout contains "Nothing to import"

  Scenario: Sibling with renamed locations moves every placement
    Given I have run "lynxer mock --seed 5 --instruments 2 --methods 1 --with renamed-locations --out ~/out"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" with --dry-run
    Then the exit status is 0
    And stdout contains "Placed MK100:"

  Scenario: Sibling missing a device blocks
    Given I have run "lynxer mock --seed 6 --instruments 2 --methods 1 --with missing-device --out ~/out"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" with --dry-run
    Then the exit status is 1
    And stdout contains "[BLOCKING]"
    And stdout contains "LiCONiC"

  Scenario: Every named thing a method uses exists on its own instrument
    When I run "lynxer mock --seed 8 --instruments 1 --methods 3 --out ~/out"
    Then every labware id in the methods under "~/out/MK100/Methods" is defined in the labware definitions of "~/out/MK100"
    And every pipette scheme named in those methods is defined in "~/out/MK100/User.PipetteScheme.config"
    And every pressure profile named in those methods is defined in "~/out/MK100/User.VVPPressure.config"
    And every motion profile named in those methods is defined in "~/out/MK100/User.MotionProfile.config"
    And every axis speed named in those methods is defined in "~/out/MK100/User.AxisSpeed.config"
    And every gripper speed named in those methods is defined in "~/out/MK100/User.GripperSpeed.config"

  Scenario: Steps carry real command and device identities
    When I run "lynxer mock --seed 23 --instruments 1 --methods 2 --out ~/out"
    Then every step in the methods under "~/out/MK100/Methods" has a CommandId equal to the catalog id for its CommandName
    And every Logic step's DeviceId is the Core device id of "~/out/MK100/Workspace.config"
    And every Lynx step's DeviceId is the Liquid Handler device id of "~/out/MK100/Workspace.config"
    And every step's VID parameter equals its CommandId

  Scenario Outline: Head selects the command family
    When I run "lynxer mock --seed 24 --instruments 1 --methods 1 --with head=<head> --out ~/out"
    Then every liquid-handling step in the methods under "~/out/MK100/Methods" is named with suffix "(<head>)"
    And the parameter schema of each step matches the catalog schema for that command

    Examples:
      | head  |
      | VVP96 |
      | 96SV  |
      | 24SV  |

  Scenario: VVP heads carry the per-channel parameter block, SV heads one A01 block
    When I run "lynxer mock --seed 25 --instruments 1 --methods 1 --with head=VVP96 --out ~/out"
    Then every Aspirate step has parameters "A01.volume" through "H12.volume"
    And the method round-trips unchanged
    When I run "lynxer mock --seed 25 --instruments 1 --methods 1 --with head=96SV --out ~/sv"
    Then every Aspirate step under "~/sv/MK100/Methods" has parameter "A01.enable" and no "B01.enable"

  Scenario Outline: Method shapes follow fleet templates
    When I run "lynxer mock --seed 26 --instruments 1 --methods 1 --with template=<template> --out ~/out"
    Then the command sequence of the method under "~/out/MK100/Methods" matches the "<template>" shape
    And the method contains at least one of "Section", "Comment", "If"

    Examples:
      | template        |
      | transfer        |
      | stamp           |
      | serial-dilution |
      | tip-load-test   |
      | workflow        |

  Scenario: Resource map binds labware instances to worktable locations
    When I run "lynxer mock --seed 27 --instruments 1 --methods 1 --out ~/out"
    Then the method under "~/out/MK100/Methods" has exactly 1 resource map on worktable "Left"
    And it has between 12 and 33 labware stacks
    And stack categories include "Plate" and "Tipbox"
    And every stack LocationName exists on "~/out/MK100/Configuration/Lynx.Left.Worktable.config"
    And every stack LabwareId exists in the user labware or the system tipbox definitions of "MK100"
    And about half the instance names follow "<LabwareName>_NN"

  Scenario: Plate parameters use both instance names and location names
    When I run "lynxer mock --seed 28 --instruments 1 --methods 3 --with head=96SV --out ~/out"
    Then some "plate" parameters equal a resource-map instance name
    And some "plate" or "_source" or "_destination" parameters equal a worktable location name
    And some "plateVariable" parameters name a variable instead

  Scenario: Variables are read from the workspace file, assigned, or passed in
    When I run "lynxer mock --seed 33 --instruments 1 --methods 2 --out ~/out"
    Then the file "~/out/MK100/WorkspaceVariables.config" exists with at least 10 variables
    And some variables read by the methods are defined in "~/out/MK100/WorkspaceVariables.config"
    And some variables read by the methods are assigned earlier in the same method
    And some variables read by the methods are defined nowhere in "MK100"

  Scenario: Methods run other methods by their path under Methods/
    When I run "lynxer mock --seed 31 --instruments 1 --methods 2 --with template=stamp --out ~/out"
    Then every "Run Sub" Filename in the method resolves to a .met under "~/out/MK100/Methods"
    And a method in a folder under "~/out/MK100/Methods" is run by another method
    And no Run Sub chain under "~/out/MK100/Methods" repeats a method or runs deeper than 3 calls
    And every "Run Script" Filename in the method resolves to a .cs under "~/out/MK100/Scripts"

  Scenario: Catalog is extracted from real exports, not typed by hand
    Then the file "src/mock/catalog.rs" lists at least 25 commands
    And every catalog entry has a CommandId, a device class, and a parameter schema
    And the catalog contains "Aspirate(VVP96)", "Aspirate(96SV)", "Aspirate(24SV)", "Load Tips(VVP96)", "Set Tip Type(VVP96)", "Run Sub", "If", "Section"

  Scenario: Dual-worktable variant
    When I run "lynxer mock --seed 9 --instruments 1 --methods 1 --zip --with dual-worktable --out ~/out"
    Then the archive "~/out/MK100.zip" loads as an instrument with 3 worktables
    And every method of "~/out/MK100.zip" binds the Left or Right worktable

  Scenario: Integrated devices appear in the workspace
    When I run "lynxer mock --seed 12 --instruments 1 --with liconic,bioshake --out ~/out"
    Then the workspace "~/out/MK100" lists devices "Logic, Lynx, LiCONiC, BioShake"

  Scenario: Method on an integrated device blocks on a plain sibling
    Given I have run "lynxer mock --seed 23 --instruments 2 --methods 1 --with liconic --out ~/out"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" with --dry-run
    Then the exit status is 1
    And stdout contains "[BLOCKING]"
    And stdout contains "LiCONiC"

  Scenario: Head type drives tool-head command names, not tip types
    When I run "lynxer mock --seed 14 --instruments 1 --methods 1 --with head=VVP96 --out ~/out"
    Then every method under "~/out/MK100/Methods" has a command named "Load Tips(VVP96)"
    And every tipTypeName parameter names a tip type defined in "~/out/MK100/User.TipType.config"

  Scenario: Zip carries the system definitions sidecar with decoys
    When I run "lynxer mock --seed 15 --instruments 1 --zip --with sysdefs=ddx-old --out ~/out"
    Then the archive "~/out/MK100.zip" contains "ProgramData/Labware/DDX.TipType.config"
    And the archive "~/out/MK100.zip" contains "ProgramData/Labware/DDX.TipType_old.config"
    And the archive "~/out/MK100.zip" loads as an instrument whose tipboxes come from system definitions

  Scenario: Root folder name differs from the zip stem
    When I run "lynxer mock --seed 16 --instruments 1 --zip --with workspace-name --out ~/out"
    Then the archive "~/out/MK100.zip" has root folder "MK100 Workspace"
    And the archive "~/out/MK100.zip" loads as an instrument named "MK100 Workspace"

  Scenario: Encoding quirks match the real exports
    When I run "lynxer mock --seed 17 --instruments 1 --methods 1 --with quirks --out ~/out"
    Then the file "~/out/MK100/Configuration/Lynx.Left.Worktable.config" declares encoding "utf-16" over utf-8 bytes
    And every method under "~/out/MK100/Methods" starts with a UTF-8 byte order mark
    And the archive or folder still loads through the real loaders

  Scenario: Older generation omits optional labware fields
    When I run "lynxer mock --seed 18 --instruments 1 --with generation=old --out ~/out"
    Then the file "~/out/MK100/User.Labware.config" has no "LidZOffset" element
    And the file "~/out/MK100/User.Labware.config" has no "WellColor" element
    And the folder "~/out/MK100" still loads through the real loaders

  Scenario: Clutter does not confuse discovery or loading
    When I run "lynxer mock --seed 19 --instruments 1 --methods 1 --zip --with clutter --out ~/out"
    Then the archive "~/out/MK100.zip" contains a nested zip under "Backups/"
    And the archive "~/out/MK100.zip" contains "Scripts/" and "Output/" and "Worklists/"
    And the archive "~/out/MK100.zip" contains 1 method under "Methods/"
    And the archive "~/out/MK100.zip" loads as an instrument with 1 worktable

  Scenario: Cover mode hits every dimension value in one run
    When I run "lynxer mock --seed 20 --instruments 8 --methods 1 --zip --cover --out ~/out"
    Then the exit status is 0
    And stdout contains a coverage table with no "missing" row
    And at least one archive under "~/out" loads with 3 worktables
    And at least one archive under "~/out" lists device "LiCONiC"
    And at least one archive under "~/out" lists device "Lunatic"
    And at least one archive under "~/out" has a root folder unequal to its stem
    And every archive under "~/out" loads through the real zip loader

  Scenario Outline: The stamp template works the labware it is told to
    When I run "lynxer mock --seed 90 --instruments 1 --methods 1 --with runnable,template=stamp,plates=<plates>,tools=<tool> --out ~/out"
    Then the exit status is 0
    And every stamp under "~/out/MK100" aspirates from a <source> and dispenses to a 384-well plate
    And every stamp under "~/out/MK100" loads tips from <boxes> of <format> tips, each on a nest of its own
    And every labware id in the methods under "~/out/MK100/Methods" is defined in the labware definitions of "~/out/MK100"
    And every channel volume in a method under "~/out" fits the tip types and pipette tool of its instrument
    And every method under "~/out/MK100/Methods" parses and round-trips unchanged

    Examples:
      | plates           | tool  | source                | boxes | format |
      | 384              | 384SV | 384-well plate        | 1     | 16x24  |
      | reservoir-to-384 | 384SV | single-well reservoir | 1     | 16x24  |
      | 384              | 96SV  | 384-well plate        | 4     | 8x12   |
      | 384              | VVP96 | 384-well plate        | 4     | 8x12   |
      | reservoir-to-384 | 96SV  | single-well reservoir | 4     | 8x12   |

  Scenario: A 384SV stamps a 384-well plate in one pass with no offsets
    When I run "lynxer mock --seed 90 --instruments 1 --methods 1 --with runnable,template=stamp,plates=384,tools=384SV --out ~/out"
    Then every stamp under "~/out/MK100" runs 1 tip cycle
    And no liquid step of a stamp under "~/out/MK100" carries a row or column offset

  Scenario: plates=96 is the stamp as it always was
    When I run "lynxer mock --seed 93 --instruments 2 --methods 1 --with runnable,template=stamp,tools=96SV --out ~/a"
    And I run "lynxer mock --seed 93 --instruments 2 --methods 1 --with runnable,template=stamp,plates=96,tools=96SV --out ~/b"
    Then the directories "~/a" and "~/b" are byte-identical

  Scenario Outline: A 96-channel head stamps a 384-well plate in four quadrant passes
    When I run "lynxer mock --seed 91 --instruments 1 --methods 1 --with runnable,template=stamp,plates=<plates>,quadrants=<written>,tools=<tool> --out ~/out"
    Then the exit status is 0
    And every stamp under "~/out/MK100" writes its quadrant passes <written>
    And every stamp under "~/out/MK100" runs 4 tip cycles
    And the passes of every stamp under "~/out/MK100" land at row and column offsets 0 0, 0 1, 1 0 and 1 1 on every 384-well plate and move one volume
    And no step of a stamp under "~/out/MK100" on a single-well reservoir carries a row or column offset
    And every stamp under "~/out/MK100" loads tips from 4 of 8x12 tips, each on a nest of its own
    And every channel volume in a method under "~/out" fits the tip types and pipette tool of its instrument
    And no method under "~/out" runs a script
    And every variable a method under "~/out" reads is defined in its workspace or assigned earlier
    And no Run Sub chain under "~/out/MK100/Methods" repeats a method or runs deeper than 3 calls
    And every method under "~/out/MK100/Methods" parses and round-trips unchanged

    Examples:
      | tool  | plates           | written         |
      | 96SV  | 384              | one-after-other |
      | 96SV  | 384              | looped          |
      | 96SV  | 384              | loop-around-sub |
      | VVP96 | 384              | one-after-other |
      | VVP96 | 384              | looped          |
      | VVP96 | 384              | loop-around-sub |
      | 96SV  | reservoir-to-384 | looped          |
      | VVP96 | reservoir-to-384 | one-after-other |

  Scenario: Quadrant passes are written one after the other unless told otherwise
    When I run "lynxer mock --seed 94 --instruments 1 --methods 1 --with runnable,template=stamp,plates=384,tools=96SV --out ~/a"
    And I run "lynxer mock --seed 94 --instruments 1 --methods 1 --with runnable,template=stamp,plates=384,quadrants=one-after-other,tools=96SV --out ~/b"
    And I run "lynxer mock --seed 94 --instruments 1 --methods 1 --with runnable,template=stamp,quadrants=one-after-other,tools=96SV --out ~/c"
    Then the directories "~/a" and "~/b" are byte-identical
    And the directories "~/a" and "~/c" are byte-identical

  Scenario: A looped quadrant pass loads its tipbox from the variable the loop assigns
    When I run "lynxer mock --seed 91 --instruments 1 --methods 1 --with runnable,template=stamp,plates=384,quadrants=looped,tools=96SV --out ~/out"
    Then every stamp under "~/out/MK100" has 4 If steps on the counter of its Begin Loop, comparing it to 1, 2, 3 and 4
    And the Loop Until of every stamp under "~/out/MK100" steps that counter by 1 until it is 5
    And the Load Tips and Eject Tips of every stamp under "~/out/MK100" read their tipbox from a variable every one of those Ifs assigns

  Scenario Outline: Quadrant stamps are the same bytes per seed and load through the real loader
    When I run "lynxer mock --seed 92 --instruments 2 --methods 2 --with runnable,template=stamp,plates=384,quadrants=<written>,tools=<tool> --out ~/a"
    And I run "lynxer mock --seed 92 --instruments 2 --methods 2 --with runnable,template=stamp,plates=384,quadrants=<written>,tools=<tool> --out ~/b"
    And I run "lynxer mock --seed 92 --instruments 2 --methods 2 --with runnable,template=stamp,plates=384,quadrants=<written>,tools=<tool> --zip --out ~/z"
    Then the directories "~/a" and "~/b" are byte-identical
    And every archive under "~/z" loads through the real zip loader

    Examples:
      | tool  | written         |
      | 96SV  | one-after-other |
      | VVP96 | looped          |
      | 96SV  | loop-around-sub |
      | 384SV | one-after-other |

  Scenario Outline: A stamp on 384-well plates imports into its own workspace as a null import
    Given I have run "lynxer mock --seed 95 --instruments 1 --methods 1 --with runnable,template=stamp,plates=<plates>,quadrants=<written>,tools=<tool> --out ~/out"
    And "MK100" and "MK100" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK100" with --yes
    Then the exit status is 0
    And stdout contains "Nothing to import"

    Examples:
      | tool  | plates           | written         |
      | 96SV  | 384              | one-after-other |
      | 96SV  | 384              | looped          |
      | 96SV  | 384              | loop-around-sub |
      | VVP96 | reservoir-to-384 | looped          |
      | 384SV | 384              | one-after-other |

  Scenario: A sibling places the four tipboxes of a quadrant stamp on nests of its own
    Given I have run "lynxer mock --seed 96 --instruments 2 --methods 1 --with runnable,template=stamp,plates=384,tools=96SV,renamed-locations --out ~/out"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" with --yes
    Then the exit status is 0
    And every stamp under "~/out/MK200" loads tips from 4 of 8x12 tips, each on a nest of its own

  Scenario: Both workspaces of a pair stamp 384-well plates, each with its own head
    When I run "lynxer mock --seed 97 --instruments 2 --methods 1 --with runnable,template=stamp,plates=384,tools=384SV,sibling-tools=96SV --out ~/out"
    Then every stamp under "~/out/MK100" loads tips from 1 of 16x24 tips, each on a nest of its own
    And every stamp under "~/out/MK200" loads tips from 4 of 8x12 tips, each on a nest of its own
    And every stamp under "~/out/MK200" runs 4 tip cycles

  Scenario: A deck pinned too small grows to hold the stamp
    When I run "lynxer mock --seed 98 --instruments 1 --methods 1 --with runnable,template=stamp,plates=384,tools=VVP96,locations=3 --out ~/out"
    Then the exit status is 0
    And every stamp under "~/out/MK100" loads tips from 4 of 8x12 tips, each on a nest of its own

  Scenario Outline: A plates or quadrants value the mock does not know is refused
    When I run "lynxer mock --seed 99 --instruments 1 --methods 1 --with <flags> --out ~/out"
    Then the exit status is 1
    And stderr contains "<says>"

    Examples:
      | flags                      | says               |
      | plates=48                  | plates=48          |
      | quadrants=sideways         | quadrants=sideways |
      | plates=96,quadrants=looped | quadrants=looped   |

  Scenario: Generated names never look like real serials
    When I run "lynxer mock --seed 10 --instruments 5 --out ~/out"
    Then every instrument name under "~/out" matches "^MK[0-9]{3}$"

  Scenario: Summary tells what was written
    When I run "lynxer mock --seed 11 --instruments 2 --methods 3 --out ~/out"
    Then the exit status is 0
    And stdout contains "2 instruments"
    And stdout contains "6 methods"
    And stdout contains "seed 11"

  Scenario: Wild methods check clean as MIR
    Given I have run "lynxer mock --seed 12 --instruments 1 --methods 4 --with runnable,wild --out ~/out"
    And "MK100" and "MK100" are aliases for their workspaces
    Then every top-level method of "MK100" checks clean as MIR

  Scenario: Wild methods are the same bytes per seed
    When I run "lynxer mock --seed 12 --instruments 1 --methods 4 --with runnable,wild --out ~/a"
    And I run "lynxer mock --seed 12 --instruments 1 --methods 4 --with runnable,wild --out ~/b"
    Then the exit status is 0
    And the directories "~/a" and "~/b" are byte-identical

  Scenario: Wild methods take shapes the templates never do
    When I run "lynxer mock --seed 12 --instruments 1 --methods 4 --with runnable,wild --out ~/wild"
    And I run "lynxer mock --seed 12 --instruments 1 --methods 4 --with runnable --out ~/plain"
    Then some method under "~/wild/MK100/Methods" aspirates twice with no Dispense between
    And no method under "~/plain/MK100/Methods" aspirates twice with no Dispense between
