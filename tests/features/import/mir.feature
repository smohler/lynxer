@local
Feature: A method tree as MIR
  MIR (the method intermediate representation, crates/lynx-mir) is a method
  tree as a vendor-neutral program: the deck it runs on (labware with its
  well grid and an upper bound on what a well holds, tip kinds and what
  they hold, pipetting heads as channel grids) and the run in order, as far
  as a reader can know it without running it. Loops over known bounds are
  unrolled, Ifs on known values decided, Run Sub inlined. Each op keeps the
  method and step it came from; one in a branch or loop the lowering could
  not decide is marked as one that may not run, a value only the run knows
  is left unknown, and every step the lowering could not follow is a gap.

  The check walks the ops once and finds liquid steps on a head with no
  tips, tips loaded onto channels that already carry one or ejected from a
  head with none, tips asked to hold more than their kind does, a well
  filled past what it holds, and pipetting under a lid. Tips are tracked
  per channel: a Load Tips at an offset tips only the channels over the
  tipbox, and Set Tip Type(None) tells the head it holds none. A head's
  tips are unknown when a method starts (a caller or an earlier run may
  have loaded them). A channel without a tip, or one that lands off the
  labware, moves nothing; a dispense asking more than the tips hold pushes
  air, and only what they hold reaches the wells. Only an op that surely
  runs, against state the check surely knows, raises a finding; findings
  are reported and never block.

  The mock is the known-good baseline: every runnable method it writes
  checks clean (a method's one volume fits the most dispenses its tree can
  make into its smallest well, and a workflow puts a lid back only as its
  last step).

  Export writes the tree's MIR on the source deck into the bundle as
  `method.mir`, pinned by the manifest. Import lowers the installed tree
  against the destination and keeps it at `.lynxer/mir/<method>.mir`.

  Import also compares the two: the tree's tip loads and liquid steps in
  the order they run, on the source deck and on the destination's. Labware
  is matched by instance name, whatever nest it sits on, and a name off the
  deck (a nest a step names directly) matches any; volumes are compared per
  well, so another head over the same wells moving the same volumes is the
  same work. Reported, never blocking: a well given a different volume,
  a step reaching other wells or tips, a step the export ran that no longer
  runs or one it never ran, and a step the lowering could not follow on the
  destination only. What either side does not know is never a difference.

  Background:
    Given a clean lynxer home

  Rule: A bundle and an import each keep the tree as MIR

    Background:
      Given I have run "lynxer mock --seed 9 --instruments 2 --methods 2 --with runnable,anything --out ~/pair"
      And "MK100" and "MK200" are aliases for their workspaces
      And the method of "MK100" is exported to "~/bundle.bdl"

    Scenario: A bundle carries its tree as MIR on the source deck
      Then the bundle "~/bundle.bdl" holds the MIR of its method on "MK100"
      And the manifest of "~/bundle.bdl" holds the SHA-256 of every other file in the bundle

    Scenario: An import keeps the installed tree as MIR on the destination deck
      When I import "~/bundle.bdl" into "MK200" answering every prompt yes
      Then the exit status is 0
      And "MK200" keeps the MIR of its installed method on "MK200"

    Scenario: Every runnable mock method checks clean
      Then every top-level method of "MK100" checks clean as MIR

    Scenario: What the check finds is reported and does not block
      Given the exported method in "~/bundle.bdl" loses its Load Tips steps
      When I run "lynxer import --bundle ~/bundle.bdl --instrument MK200 --yes --allow-edited"
      Then the exit status is 0
      And the output names every finding the check makes of the MIR kept on "MK200", at least one

    Scenario: Checking a kept MIR takes well under a millisecond
      When I import "~/bundle.bdl" into "MK200" answering every prompt yes
      Then checking the MIR kept on "MK200" a thousand times takes under a second

  Rule: Import reports where the installed tree does other work than the export

    Scenario: The tree on its own workspace does what the bundle's MIR says
      Given I have run "lynxer mock --seed 9 --instruments 2 --methods 2 --with runnable,anything --out ~/pair"
      And "MK100" is an alias for its workspace
      And the method of "MK100" is exported to "~/bundle.bdl"
      Then the MIR of the bundle's method on "MK100" is like the one "~/bundle.bdl" carries

    Scenario: An import onto the same layout reports no difference
      Given I have run "lynxer mock --seed 9 --instruments 2 --methods 2 --with runnable,anything --out ~/pair"
      And "MK100" and "MK200" are aliases for their workspaces
      And the method of "MK100" is exported to "~/bundle.bdl"
      When I import "~/bundle.bdl" into "MK200" answering every prompt yes
      Then the exit status is 0
      And the MIR kept on "MK200" is like the one "~/bundle.bdl" carries

    Scenario: Labware moved to other nests is no difference
      Given I have run "lynxer mock --seed 96 --instruments 2 --methods 1 --with runnable,template=stamp,renamed-locations --out ~/pair"
      And "MK100" and "MK200" are aliases for their workspaces
      And the method of "MK100" is exported to "~/bundle.bdl"
      When I import "~/bundle.bdl" into "MK200" answering every prompt yes
      Then the exit status is 0
      And the MIR kept on "MK200" puts the labware of "~/bundle.bdl" on other nests
      And the MIR kept on "MK200" is like the one "~/bundle.bdl" carries

    Scenario Outline: A <template> translated from VVP96 to 96SV does the same work
      Given I have run "lynxer mock --seed <seed> --instruments 2 --methods 1 --with runnable,template=<template>,tools=VVP96,sibling-tools=96SV --out ~/pair"
      And "MK100" and "MK200" are aliases for their workspaces
      And the method of "MK100" is exported to "~/bundle.bdl"
      When I import "~/bundle.bdl" into "MK200" answering every prompt yes
      Then stdout contains "Translate VVP96 to 96SV"
      And the MIR kept on "MK200" is like the one "~/bundle.bdl" carries

      Examples:
        | template | seed |
        | stamp    | 60   |
        | workflow | 9    |

    Scenario: A volume changed after export is reported and does not block
      Given I have run "lynxer mock --seed 60 --instruments 2 --methods 1 --with runnable,template=stamp,tools=96SV --out ~/pair"
      And "MK100" and "MK200" are aliases for their workspaces
      And the method of "MK100" is exported to "~/bundle.bdl"
      And the exported method in "~/bundle.bdl" moves twice its volumes
      When I run "lynxer import --bundle ~/bundle.bdl --instrument MK200 --yes --allow-edited"
      Then the exit status is 0
      And the output names every difference of the MIR kept on "MK200" from the one "~/bundle.bdl" carries, a volume among them
