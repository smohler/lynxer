@local
Feature: A tour that runs every command once
  `--with tour` adds methods under Methods/Tour/ that together run every
  catalog command the workspace's rig can: every Logic command, axes and IO,
  the gripper, the barcode reader when the rig has one, every tool the rig
  declares, and LiCONiC storage when the workspace has one. Each group is
  its own method so MM4 reports each on its own; `Tour/Every Command` runs
  them all with Run Sub. The tour implies `runnable`: literal values, no
  variables from WorkspaceVariables.config. MM4 test mode is the arbiter
  (fidelity.feature); this file only pins what is written.

  Background:
    Given a clean lynxer home

  Scenario Outline: The tour covers every command its workspace can run
    When I run "lynxer mock --seed <seed> --instruments 1 --methods 1 --with tour,tools=<tools> --out ~/out"
    Then the exit status is 0
    And every catalog command "~/out/MK100" can run has a step under "~/out/MK100/Methods/Tour"
    And every "Run Sub" Filename in the method resolves to a .met under "~/out/MK100/Methods"
    And no step in a method under "~/out/MK100/Methods" repeats a parameter name
    And every Load Tips under "~/out/MK100" names a tipbox with a tip per channel of its tool

    Examples:
      | seed | tools       |
      | 61   | VVP96       |
      | 62   | 96SV+24SV   |
      | 63   | 384SV       |
      | 888  | VVP96+24SV+384SV |

  Scenario: The tour reaches LiCONiC storage when the workspace has one
    When I run "lynxer mock --seed 64 --instruments 1 --methods 1 --with tour,liconic --out ~/out"
    Then every catalog command "~/out/MK100" can run has a step under "~/out/MK100/Methods/Tour"
    And a method under "~/out/MK100/Methods/Tour" has a "Motion Control(Storage_1)" step
    And the file "~/out/MK100/Configuration/LiCONiC.config" exists

  Scenario: Every tour method stays runnable
    When I run "lynxer mock --seed 65 --instruments 1 --methods 1 --with tour --out ~/out"
    Then no method under "~/out/MK100/Methods/Tour" reads a variable from WorkspaceVariables.config
    And every method under "~/out/MK100/Methods/Tour" parses and round-trips unchanged

  Scenario: The tour on a dual-worktable rig works each arm on its own worktable
    When I run "lynxer mock --seed 101 --instruments 1 --methods 1 --zip --with tour,dual-worktable --out ~/out"
    Then every method of "~/out/MK100.zip" binds the Left or Right worktable
    When I run "lynxer mock --seed 101 --instruments 1 --methods 1 --with tour,dual-worktable --out ~/dual"
    Then every catalog command "~/dual/MK100" can run has a step under "~/dual/MK100/Methods/Tour"

  Scenario: Anything goes: random decks and integrations for just mm4
    When I run "lynxer mock --seed 7 --fleet --instruments 12 --methods 1 --with tour,anything --out ~/wild"
    Then the exit status is 0
    And some instruments under "~/wild" have a dual deck and some an integration device
    When I run "lynxer mock --seed 7 --fleet --instruments 12 --methods 1 --with tour --out ~/plain"
    Then no instrument under "~/plain" has a dual deck or an integration device
