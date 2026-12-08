@local
Feature: Values taken literally or from variables
  `--with references` (passed by just mm4) lets a step take any value the
  command can also read from a variable from one instead. Each value is
  drawn on its own, so commands mix literal and referenced values, and a
  command may land all literal. A reference reads the workspace table
  (WorkspaceVariables.config), sometimes an entry another method made, or
  a variable the method assigned just before the step. Names follow no
  rule: a workspace's programmer may scope them per method, use plain
  shared names, or mix both. A referenced variable always holds what the
  literal beside it says, so a run is the same whichever MM4 reads. An SV
  step's plate is one such value: named directly (`plate`) or through
  `plateVariable` holding the same placed instance.

  Background:
    Given a clean lynxer home

  Scenario Outline: Methods mix literals and references
    When I run "lynxer mock --seed <seed> --instruments 1 --methods 4 --with runnable,references,head=<head> --out ~/out"
    Then the exit status is 0
    And the methods under "~/out/MK100" mix literal and referenced values, from the table and from the method
    And every referenced variable under "~/out/MK100" holds its literal's value
    And every plate variable under "~/out/MK100" holds a placed instance
    And every Load Tips under "~/out/MK100" names a tipbox with a tip per channel of its tool
    And every variable a method under "~/out" reads is defined in its workspace or assigned earlier
    And no step in a method under "~/out/MK100/Methods" repeats a parameter name
    And every method under "~/out/MK100/Methods" parses and round-trips unchanged

    Examples:
      | seed | head  |
      | 11   | 96SV  |
      | 15   | VVP96 |
      | 13   | 384SV |
