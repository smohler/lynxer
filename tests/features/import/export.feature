@local
Feature: Exporting a method as a workspace slice
  `lynxer export` reads one workspace and writes a bundle: a `.bdl` file, a zip laid out
  like a workspace that holds only what one method needs, in MethodManager's
  own file formats. The method and every method it runs (Run Sub, at their
  paths under Methods/), the scripts they run, the labware, tipboxes, tip
  types and profiles they name, the workspace variables they read with this
  workspace's values, the devices and tools they use, and the worktable
  locations they bind with their footprints. A person can unzip a bundle and
  read it; `lynxer import` reads it with the same loader as a workspace.
  Export never changes the source workspace.

  Background:
    Given a clean lynxer home
    And I have run "lynxer mock --seed 50 --instruments 1 --methods 2 --with runnable,references,head=96SV,template=workflow --out ~/fleet"

  Scenario: The bundle holds the method and its whole Run Sub tree
    When I run "lynxer export --method 'Workflow 96SV 01.met' --instrument ~/fleet/MK100 --out ~/bundle.bdl"
    Then the exit status is 0
    And the bundle "~/bundle.bdl" holds "Workflow 96SV 01.met" and every method it runs, at their paths under Methods/
    And every "Run Script" Filename in the bundle "~/bundle.bdl" resolves to a .cs in the bundle

  Scenario: The bundle holds exactly the definitions its methods use
    When I run "lynxer export --method 'Workflow 96SV 01.met' --instrument ~/fleet/MK100 --out ~/bundle.bdl"
    Then every labware, tipbox, and tip type the methods in "~/bundle.bdl" name is defined in the bundle, and no other
    And every profile the methods in "~/bundle.bdl" name is in the bundle's user configs, and no other
    And every table variable the methods in "~/bundle.bdl" read is in the bundle with its "MK100" value, and no other

  Scenario: The bundle states what its methods need from the hardware
    When I run "lynxer export --method 'Workflow 96SV 01.met' --instrument ~/fleet/MK100 --out ~/bundle.bdl"
    Then the bundle "~/bundle.bdl" lists the devices its methods use in Workspace.config
    And the bundle "~/bundle.bdl" declares the tools its methods use in Lynx.config
    And the bundle "~/bundle.bdl" holds every location its methods bind, with the footprint it has on "MK100"

  Scenario: A bundle loads like a workspace
    When I run "lynxer export --method 'Workflow 96SV 01.met' --instrument ~/fleet/MK100 --out ~/bundle.bdl"
    Then the archive "~/bundle.bdl" loads as an instrument with 1 worktable
    And every method in the bundle "~/bundle.bdl" parses and round-trips unchanged

  Scenario: Exporting leaves the source untouched
    Given a snapshot of "~/fleet/MK100"
    When I run "lynxer export --method 'Workflow 96SV 01.met' --instrument ~/fleet/MK100 --out ~/bundle.bdl"
    Then "~/fleet/MK100" matches its snapshot

  Scenario: Same workspace, same method, same bytes
    When I run "lynxer export --method 'Workflow 96SV 01.met' --instrument ~/fleet/MK100 --out ~/a.bdl"
    And I run "lynxer export --method 'Workflow 96SV 01.met' --instrument ~/fleet/MK100 --out ~/b.bdl"
    Then the files "~/a.bdl" and "~/b.bdl" are byte-identical

  Scenario: An instrument can be named by its alias
    Given I have run "lynxer alias --name MK100 --instrument ~/fleet/MK100"
    When I run "lynxer export --method 'Workflow 96SV 01.met' --instrument MK100 --out ~/bundle.bdl"
    Then the exit status is 0

  Scenario: A method the workspace does not have cannot be exported
    When I run "lynxer export --method 'Nope.met' --instrument ~/fleet/MK100 --out ~/bundle.bdl"
    Then the exit status is 1
    And stderr contains "not found"
    And no file exists at "~/bundle.bdl"

  Scenario: A method naming labware the workspace lacks cannot be exported
    Given the method "Workflow 96SV 01.met" of "~/fleet/MK100" references a labware id the workspace does not define
    When I run "lynxer export --method 'Workflow 96SV 01.met' --instrument ~/fleet/MK100 --out ~/bundle.bdl"
    Then the exit status is 1
    And stdout contains "[BLOCKING]"
    And no file exists at "~/bundle.bdl"

  Scenario: A bundle is named after its method
    When I run "lynxer export --method 'Workflow 96SV 01.met' --instrument ~/fleet/MK100"
    Then the exit status is 0
    And the archive "~/Workflow_96SV_01.bdl" loads as an instrument with 1 worktable

  Scenario: The bundle carries the manifest of its export
    When I run "lynxer export --method 'Workflow 96SV 01.met' --instrument ~/fleet/MK100 --out ~/bundle.bdl"
    Then the manifest of "~/bundle.bdl" names the source "MK100" and the method "Methods/Workflow 96SV 01.met"
    And the manifest of "~/bundle.bdl" lists exactly the methods in the bundle
    When I run "lynxer import --bundle ~/bundle.bdl --instrument ~/fleet/MK100 --dry-run"
    Then stdout does not contain "EDITED"
    And stdout does not contain "differently than lynxer"

  Scenario: The manifest pins every file of the bundle
    When I run "lynxer export --method 'Workflow 96SV 01.met' --instrument ~/fleet/MK100 --out ~/bundle.bdl"
    Then the manifest of "~/bundle.bdl" holds the SHA-256 of every other file in the bundle

  Scenario: A bundle changed after export is refused
    When I run "lynxer export --method 'Workflow 96SV 01.met' --instrument ~/fleet/MK100 --out ~/bundle.bdl"
    And a method is removed from the bundle "~/bundle.bdl"
    And I run "lynxer import --bundle ~/bundle.bdl --instrument ~/fleet/MK100 --dry-run"
    Then the exit status is 1
    And stdout contains "(removed)"
    And stderr contains "changed after export"

  Scenario: A changed bundle imports when the user allows it
    When I run "lynxer export --method 'Workflow 96SV 01.met' --instrument ~/fleet/MK100 --out ~/bundle.bdl"
    And a method is removed from the bundle "~/bundle.bdl"
    And I run "lynxer import --bundle ~/bundle.bdl --instrument ~/fleet/MK100 --dry-run --allow-edited"
    Then the exit status is 0
    And stdout contains "(removed)"
