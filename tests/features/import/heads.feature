@local
Feature: Moving a method between heads
  Lynxer is opinionated: a method written for one head should run on
  another when the work maps. VVP96 and 96SV, both 96 channels, stand in
  for each other step for step. 384SV and a 96-channel head stand in for
  each other by quadrants (below). 24SV still blocks.

  A step written for the bundle's head becomes its counterpart on the
  destination's head: Load Tips, Aspirate, Dispense, Mix, Eject Tips, Set Tip
  Type, Move To Plate and Move To Location exist on both. An SV head works
  with its tool on, so a method going to 96SV loads the tool before its
  first head step and unloads it after its last (the workspace's own
  Load96/Unload96 run there); a method going to VVP96 drops Load Tool,
  Unload Tool, Initialize Tool and Set Tool Type. Values carry over: a VVP
  per-channel volume becomes SV's A01 volume and back to every channel, a
  VVP pressure profile and an SV pipette scheme stand in for each other by
  the destination's own definitions, and plates, heights, offsets and
  variable references keep their meaning. A command with no counterpart
  that does not change what moves where (Vent) becomes a Comment step,
  `lynxer:note:: Vent(VVP96) has no 96SV counterpart; removed`. One that
  does (Liquid Level Detect, Solid Phase Extraction) blocks the import and
  says which step. Every translation is reported and confirmed like any
  other change. MethodManager runs the translated method (`just mm4::heads`).

  A translated method is not the method that was validated. Every method
  lynxer rewrites opens with a Comment, `lynxer:revalidate:: VVP96 steps
  rewritten for 96SV on import. ...`, and a Show Message that holds the run
  until someone acknowledges it; whoever revalidates the method removes
  both. Every later opinionated resolution flags its methods the same way.

  Quadrants. A 384SV reaches every well of a 384-well plate at once; a
  96-channel head reaches one well in four and the other three by stepping
  one well down, one across, or both. Going to a 96-channel head, each tip
  cycle of the method (Load Tips, its liquid steps, Eject Tips) is written
  four times, in the order row 0 column 0, row 0 column 1, row 1 column 0,
  row 1 column 1; every step on a 384-well plate takes that quadrant's
  `rowOffset` and `columnOffset`, a step on a single-well reservoir takes
  none, and each channel moves the volume the 384SV channel moved. Each
  cycle loads fresh tips, so no tip touches two wells the 384SV kept
  apart. Going to 384SV, lynxer folds four quadrant passes that do the
  same work into one cycle with no offset, however the method wrote them:
  four tip cycles one after another with the offsets as numbers, one cycle
  in a loop that steps the offsets through variables, or a loop in one
  method around a Run Sub that pipettes in another. Export is what makes
  this readable: it already walks the Run Sub tree in the order it runs,
  and the manifest records what that walk found, for each tip cycle the
  plate, volume and row and column offset of every liquid step on every
  pass, with loops over fixed bounds run through and the Ifs and
  assignments on their counters followed. Import folds what the manifest
  shows to be four alike passes naming each quadrant once, and the loop
  that stepped through them goes with its offset assignments. A pass the
  walk could not follow (an offset or a volume from a User Input, a script
  or a worklist) or fewer than four quadrants blocks and names the step.
  So does a loop that does anything beside stepping the quadrants (a
  Comment in it stays), and a Dispense that leaves liquid in the tips,
  since a 384SV Dispense empties them. Where passes written out one after
  another say different things beside plate, offset and volume, the first
  pass's stay and a note names what differed. Where the destination
  carries two heads the work could move to, lynxer takes the first it fits,
  96SV before 384SV for VVP96 work: quadrant passes a loop steps through
  variables do not move to 96SV and fold into the 384SV beside it. Work
  that fits neither blocks, and every finding says which head it is about.
  Within a cycle every step is rewritten as between the 96-channel heads:
  same values, tool commands, schemes and pressures, flags. A 384SV
  Dispense names no volume, it empties its tips; the 96-channel Dispense
  names what the tips hold, the volumes aspirated since the Load Tips less
  those dispensed, and blocks when only the run knows them or when a loop
  or an If around the liquid steps makes them more than one amount.

  Volumes. What a liquid step does to a plate is a volume for each well,
  and that is what the manifest records for every pass, whether the method
  wrote the passes out or looped them. Each head can lay down only some
  such distributions in one pass: VVP96 any volume in each of its 96
  wells, 96SV one volume in all 96, 384SV one volume in all 384. A method
  moves to a head when the destination's passes can lay down the same
  volume in every well, and blocks when they cannot, saying what the
  distribution is: VVP96 channels that differ do not fit 96SV, and four
  quadrants that move 10, 10, 10 and 20 uL do not fit 384SV, which would
  put one volume in all four. The same four quadrants do fit 96SV from
  VVP96 or back, one volume a pass.

  Tips. A tipbox fits the head it was written for. When the destination
  tool cannot load the bundle's tips (always, across 384SV and a
  96-channel head), lynxer picks a tipbox the destination already defines:
  one in the tool's format (8x12 or 16x24) whose tip type has a loading
  depth for the tool's mandrel and holds at least the largest volume a
  channel carries (volume plus air gaps); of those the smallest, and of
  equals the one filtered like the bundle's, then the first by name. The
  choice is made per tipbox nest, for the tip cycles that load from it. The
  bundle's tipbox and tip type are then not installed, and Set Tip Type
  names the one chosen. Tips the destination tool can load stay as they
  are: the mock's 96-channel tips load on both VVP96 and 96SV, so the
  scenarios below first take the other tool's loading depth away.
  Going to a 96-channel head the bundle's tipbox nest becomes four, one
  per quadrant, placed like any other nest; going to 384SV four become one.
  The three more tipboxes sit on nests of the tipbox nest's footprint that
  the method leaves empty; a method that leaves none gets new nests, and a
  destination deck with too few nests for them blocks like any other.

  Background:
    Given a clean lynxer home

  Scenario Outline: A stamp moves between VVP96 and 96SV
    Given I have run "lynxer mock --seed 60 --instruments 2 --methods 1 --with runnable,template=stamp,tools=<from>,sibling-tools=<to> --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the exit status is 0
    And stdout contains "Translate <from> to <to>"
    And every head step of the method installed on "MK200" is written for "<to>"
    And every method installed on "MK200" opens with a Comment starting "lynxer:revalidate:: <from> steps rewritten for <to>" and a Show Message
    And the method installed on "MK200" moves the same volumes between the same plates as the bundle's

    Examples:
      | from  | to    |
      | VVP96 | 96SV  |
      | 96SV  | VVP96 |

  Scenario: Going to 96SV puts the tool on and takes it off
    Given I have run "lynxer mock --seed 61 --instruments 2 --methods 1 --with runnable,template=stamp,tools=VVP96,sibling-tools=96SV --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the method installed on "MK200" runs "Load Tool(96SV)" before its first head step and "Unload Tool(96SV)" after its last

  Scenario: Going to VVP96 drops the tool commands
    Given I have run "lynxer mock --seed 62 --instruments 2 --methods 1 --with runnable,template=stamp,tools=96SV,sibling-tools=VVP96 --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the method installed on "MK200" has no "Load Tool", "Unload Tool", "Initialize Tool", or "Set Tool Type" step

  Scenario: A Vent with no SV counterpart becomes a note
    Given I have run "lynxer mock --seed 63 --instruments 2 --methods 1 --with runnable,template=stamp,tools=VVP96,sibling-tools=96SV --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" has a "Vent(VVP96)" step
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the exit status is 0
    And the method installed on "MK200" has a Comment starting "lynxer:note:: Vent(VVP96)" where the Vent was
    And the method installed on "MK200" has no "Vent" step

  Scenario Outline: A VVP-only command that changes the work blocks, naming the step
    Given I have run "lynxer mock --seed 65 --instruments 2 --methods 1 --with runnable,template=stamp,tools=VVP96,sibling-tools=96SV --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" has a "<command>" step
    And the method of "MK100" is exported to "~/bundle.bdl"
    And a snapshot of "MK200"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the exit status is 1
    And stdout contains "[BLOCKING]"
    And stdout contains "<command>"
    And "MK200" matches its snapshot

    Examples:
      | command                       |
      | Liquid Level Detect(VVP96)    |
      | Solid Phase Extraction(VVP96) |

  Scenario: A head lynxer cannot translate to still blocks
    Given I have run "lynxer mock --seed 64 --instruments 2 --methods 1 --with runnable,template=stamp,tools=VVP96,sibling-tools=24SV --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the exit status is 1
    And stdout contains "[BLOCKING]"
    And stdout contains "head"

  Scenario Outline: A 384SV stamp becomes four quadrant stamps
    Given I have run "lynxer mock --seed 80 --instruments 2 --methods 1 --with runnable,template=stamp,plates=384,tools=384SV,sibling-tools=<to> --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the exit status is 0
    And stdout contains "Translate 384SV to <to>"
    And every head step of the method installed on "MK200" is written for "<to>"
    And the method installed on "MK200" runs each tip cycle of the bundle's four times, with row and column offsets 0 0, 0 1, 1 0 and 1 1 on every 384-well plate
    And no step in a method under "~/pair/MK200/Methods" repeats a parameter name
    And every method installed on "MK200" opens with a Comment starting "lynxer:revalidate:: 384SV steps rewritten for <to>" and a Show Message
    And the method installed on "MK200" moves the same volume in and out of every well as the bundle's

    Examples:
      | to    |
      | 96SV  |
      | VVP96 |

  Scenario Outline: A 384SV step on a single-well reservoir takes no offset
    Given I have run "lynxer mock --seed 80 --instruments 2 --methods 1 --with runnable,template=stamp,plates=reservoir-to-384,tools=384SV,sibling-tools=<to> --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the exit status is 0
    And stdout contains "Translate 384SV to <to>"
    And the method installed on "MK200" runs each tip cycle of the bundle's four times, with row and column offsets 0 0, 0 1, 1 0 and 1 1 on every 384-well plate
    And no step of the method installed on "MK200" on a single-well labware carries a row or column offset
    And no step in a method under "~/pair/MK200/Methods" repeats a parameter name
    And the method installed on "MK200" moves the same volume in and out of every well as the bundle's

    Examples:
      | to    |
      | 96SV  |
      | VVP96 |

  Scenario Outline: Four quadrant stamps become one 384SV stamp
    Given I have run "lynxer mock --seed 81 --instruments 2 --methods 1 --with runnable,template=stamp,plates=384,quadrants=<written>,tools=<from>,sibling-tools=384SV --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the exit status is 0
    And stdout contains "Translate <from> to 384SV"
    And no loop, If or assignment that only stepped the quadrants is left in the method installed on "MK200"
    And every head step of the method installed on "MK200" is written for "384SV"
    And the method installed on "MK200" runs one tip cycle for every four of the bundle's, with no row or column offset
    And every method installed on "MK200" opens with a Comment starting "lynxer:revalidate:: <from> steps rewritten for 384SV" and a Show Message
    And the method installed on "MK200" moves the same volume in and out of every well as the bundle's

    Examples:
      | from  | written         |
      | 96SV  | one-after-other |
      | VVP96 | one-after-other |
      | 96SV  | looped          |
      | VVP96 | looped          |
      | 96SV  | loop-around-sub |

  Scenario: A looped 96SV quadrant stamp keeps each pass's tipbox and offsets on VVP96
    Given I have run "lynxer mock --seed 1 --instruments 2 --methods 1 --with runnable,template=stamp,plates=384,quadrants=looped,tools=96SV,sibling-tools=VVP96 --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the exit status is 0
    And stdout contains "Translate 96SV to VVP96"
    And every head step of the method installed on "MK200" is written for "VVP96"
    And the method installed on "MK200" runs every tip cycle of the bundle's from the same tipbox, on the same plates at the same row and column offsets
    And the method installed on "MK200" moves the same volume in and out of every well as the bundle's

  Scenario: A destination with two heads takes the one the work fits
    Given I have run "lynxer mock --seed 81 --instruments 2 --methods 1 --with runnable,template=stamp,plates=384,quadrants=looped,tools=VVP96,sibling-tools=384SV+96SV --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the exit status is 0
    And stdout contains "Translate VVP96 to 384SV"
    And every head step of the method installed on "MK200" is written for "384SV"

  Scenario Outline: The manifest records every pass of every tip cycle
    Given I have run "lynxer mock --seed 83 --instruments 1 --methods 1 --with runnable,template=stamp,plates=384,quadrants=<written>,tools=96SV --out ~/one"
    And "MK100" is an alias for its workspace
    When the method of "MK100" is exported to "~/bundle.bdl"
    Then the manifest of "~/bundle.bdl" lists four passes of one tip cycle
    And the passes name row and column offsets 0 0, 0 1, 1 0 and 1 1 on every 384-well plate, with the volume each liquid step moves

    Examples:
      | written         |
      | one-after-other |
      | looped          |
      | loop-around-sub |

  Scenario: A bundle exported before the manifest recorded passes asks for a new export
    Given a bundle of a quadrant stamp whose manifest is format 1
    When I import it into a workspace that carries only 384SV
    Then the exit status is 1
    And stdout contains "[BLOCKING]"
    And stdout contains "export it again"

  Scenario Outline: Quadrant work that is not one whole 384 stamp blocks, naming the step
    Given I have run "lynxer mock --seed 82 --instruments 2 --methods 1 --with runnable,template=stamp,plates=384,tools=<from>,sibling-tools=<to> --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" <differs>
    And the method of "MK100" is exported to "~/bundle.bdl"
    And a snapshot of "MK200"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the exit status is 1
    And stdout contains "[BLOCKING]"
    And stdout contains "<says>"
    And stdout contains ".met step "
    And "MK200" matches its snapshot

    Examples:
      | from  | to    | differs                                             | says           |
      | 384SV | 96SV  | stamps a 96-well plate, four tips to a well         | 96-well        |
      | 96SV  | 384SV | stamps only three quadrants                         | quadrant       |
      | 96SV  | 384SV | moves 10 uL in three quadrants and 20 in the fourth | 10, 10, 10, 20 |
      | 96SV  | 384SV | reads its offsets from a User Input                 | variable       |

  # Issue smohler/lynxer-archive#22. The tips stay on across the passes; a Mix before the
  # Aspirate or after the Dispense runs once; a pass holds at most the
  # tool's MaxVolume, and a tip chosen for it holds at least that much.
  Scenario Outline: A volume above the destination tool's maximum runs in passes
    Given I have run "lynxer mock --seed <seed> --instruments 2 --methods 1 --with runnable,template=stamp,plates=<plates>,tools=<from>,sibling-tools=<to> --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And the method of "MK100" moves <volume> uL per channel in one transfer
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the exit status is 0
    And every Aspirate installed on "MK200" moves <pass> uL per channel, in passes after a Comment starting "lynxer:note:: split"

    Examples:
      | seed | from  | to    | plates | volume | pass |
      | 82   | 96SV  | 384SV | 384    | 150    | 75   |
      | 85   | VVP96 | 96SV  | 96     | 1500   | 750  |

  Scenario Outline: Translated tips load from a tipbox the destination tool can load
    Given I have run "lynxer mock --seed <seed> --instruments 2 --methods 1 --with runnable,template=stamp,plates=<plates>,tools=<from>,sibling-tools=<to> --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And every tipbox the methods of "MK100" place holds tips only its <from> tool loads
    And the method of "MK100" is exported to "~/bundle.bdl"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the exit status is 0
    And every Load Tips installed on "MK200" names a tipbox whose tip type the <to> tool has a loading depth for
    And every tip the method installed on "MK200" loads is the smallest "MK200" defines for <to> that holds the largest volume a channel carries
    And the method installed on "MK200" loads tips from <boxes> for each tipbox the bundle's loads from
    And stdout names each tipbox chosen and the nest it sits on

    Examples:
      | seed | from  | to    | plates | boxes         |
      | 85   | VVP96 | 96SV  | 96     | one tipbox    |
      | 69   | 384SV | 96SV  | 384    | four tipboxes |
      | 69   | 384SV | VVP96 | 384    | four tipboxes |
      | 73   | 96SV  | 384SV | 384    | a quarter     |

  Scenario Outline: No tipbox the destination tool can load, or no nest for it, blocks
    Given I have run "lynxer mock --seed 67 --instruments 2 --methods 1 --with runnable,template=stamp,plates=<plates>,tools=<from>,sibling-tools=<to> --out ~/pair"
    And "MK100" and "MK200" are aliases for their workspaces
    And every tipbox the methods of "MK100" place holds tips only its <from> tool loads
    And "MK200" <lacks>
    And the method of "MK100" is exported to "~/bundle.bdl"
    And a snapshot of "MK200"
    When I import "~/bundle.bdl" into "MK200" answering every prompt yes
    Then the exit status is 1
    And stdout contains "[BLOCKING]"
    And stdout contains "<says>"
    And "MK200" matches its snapshot

    Examples:
      | from  | to    | plates | lacks                                             | says  |
      | VVP96 | 96SV  | 96     | has no tipbox its 96SV tool can load              | tip   |
      | 384SV | 96SV  | 384    | has no tipbox its 96SV tool can load              | tip   |
      | 384SV | 96SV  | 384    | has two nests fewer than the four tipboxes need   | nests |
      | 96SV  | 384SV | 384    | has no tipbox its 384SV tool can load             | tip   |
