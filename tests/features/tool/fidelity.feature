@local
Feature: A random workspace opens in MethodManager
  `lynxer mock` writes a random workspace; a person opens it on a real
  MethodManager 4 install. That is the whole test. The automated scenario
  only checks what MM4 needs before it can open anything: the hardware
  file Configuration/Lynx.config exists, the Warp3 axis files it names
  exist beside it, and the methods only use pipette tools it declares.

  Every run without --seed is a different workspace; the summary prints
  the seed so a workspace MM4 rejects can be written again.

  Background:
    Given a clean lynxer home

  Scenario: Runs without a seed write different workspaces
    When I run "lynxer mock --instruments 1 --methods 2 --out ~/a"
    And I run "lynxer mock --instruments 1 --methods 2 --out ~/b"
    Then the directories "~/a" and "~/b" differ

  Scenario: A random workspace carries the hardware MethodManager needs
    When I run "lynxer mock --instruments 3 --methods 2 --out ~/out"
    Then every instrument under "~/out" has a Configuration/Lynx.config
    And every Warp3 file a Lynx.config under "~/out" names exists beside it
    And every tool-head suffix in a method under "~/out" names a PipetteTool its instrument declares

  @manual
  Scenario: A random workspace opens on a real MethodManager install
    Given "lynxer mock --instruments 1 --methods 2 --out mock" was run on the MethodManager machine
    And C:\MethodManager4\Workspaces and C:\ProgramData\MethodManager4 were emptied
    And mock\MK100 was copied to C:\MethodManager4\Workspaces\MK100
    When "C:\Program Files (x86)\Dynamic Devices\MethodManager4\MethodManager.DX.exe" opens that workspace
    Then it opens without a device or configuration error
    And whatever MM4 reports or rewrites is copied into tests/data/mm4/ with the seed
