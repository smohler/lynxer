@local
Feature: Composed workflows
  Half of all random methods are composed workflows: tool on, a transfer,
  then up to four more blocks, tool off. Blocks are tip cycles (plain, in
  a loop, behind an If, inside a Section) and commands the tour ran in MM4:
  a plate moved out and back with the arm's gripper, a lid off and on,
  ForEach over a literal list, If / Else If / Else on a computed value,
  timing with TimeStamp and Time past, Move To Plate and Move To Location.
  Every block leaves the head as it found it, so blocks compose in any
  order, and every value is literal or assigned in the method itself.

  Background:
    Given a clean lynxer home

  Scenario: Workflows mix the blocks the tour proved
    When I run "lynxer mock --seed 7 --fleet --instruments 4 --methods 3 --with runnable,template=workflow --out ~/flow"
    Then the exit status is 0
    And the methods under "~/flow" use at least 30 distinct commands
    And the methods under "~/flow" include "Move Plate", "Get Lid", "Put Lid", "Begin ForEach", "Else If", "Section", "End Section", "Move To Location", "Run Sub"

  Scenario: Workflows stay runnable on every rig
    When I run "lynxer mock --seed 8 --instruments 1 --methods 4 --with runnable,template=workflow,anything --out ~/out"
    Then every variable a method under "~/out" reads is defined in its workspace or assigned earlier
    And no step in a method under "~/out/MK100/Methods" repeats a parameter name
    And every Load Tips under "~/out/MK100" names a tipbox with a tip per channel of its tool
    And every method under "~/out/MK100/Methods" parses and round-trips unchanged

  Scenario: The just mm4 sweep MM4 stopped on runs clean
    The fleet of 2026-12-03 (tests/data/mm4/MK15673844187784754099-if-arm-variable.log,
    MK6129760292619971758-lid-gripper.log): an If read a variable only the
    If arm above it assigned, and a gripper holding a lid moved a plate.
    When I run "lynxer mock --seed 6129760292619971758 --fleet --instruments 10 --methods 2 --with runnable,tour,anything,references,branches --out ~/sweep"
    Then the exit status is 0
    And every variable a method under "~/sweep" reads is defined in its workspace or assigned earlier
    And no method under "~/sweep" moves a plate while its gripper holds a lid
