@local
Feature: Importing a method tree again
  An import leaves a receipt in the workspace (`.lynxer/receipt.toml`):
  which method tree came from which workspace, where each of its files
  landed with the SHA-256 of what was written, and the conflicts the user
  answered "keep" to. The next import of the same tree reads it. A file
  lynxer wrote and nobody touched since is updated where it is; a file
  changed on the workspace since is a conflict the user decides; a "keep"
  already given for the same offer is not asked again. The same holds for
  the labware, profiles and variables an import added: the receipt keeps
  the digest of each record written, and one nobody changed since follows
  the source instead of arriving a second time under a new name. A file
  the tree no longer holds is offered for removal, kept by default, when
  nobody changed it and no method left on the workspace runs it; otherwise
  it stays and a note says why. The receipt also keeps where each of the
  tree's nests was placed: an update places a nest where it went before
  while that nest is still on the workspace, so labware set up on the deck
  does not move because the tree gained or lost a nest elsewhere. Without a receipt a
  different file at the same path is still the workspace's own, and the
  incoming one is added renamed.

  An import reads every method on the workspace to learn which variables
  they assign. What each method assigns is kept beside the receipt
  (`.lynxer/assigned.toml`) by the SHA-256 of the method file, so the next
  import parses only the methods that changed since: on a workspace of 30
  methods that took an import from seconds to tens of milliseconds. Each
  method's size and modification time are kept with its digest, so one
  that still matches is not hashed again either: hashing 150 MB of VVP96
  methods was half of an import. An import with nothing to do keeps them too;
  a dry run writes nothing. (tests/suite/scans.rs)

  Background:
    Given a clean lynxer home
    And I have run "lynxer mock --seed 50 --instruments 2 --methods 2 --with runnable,references,head=96SV,template=workflow --out ~/fleet"
    And I have run "lynxer export --method 'Workflow 96SV 02.met' --instrument ~/fleet/MK100 --out ~/v1.bdl"
    And I have run "lynxer import --bundle ~/v1.bdl --instrument ~/fleet/MK200 --yes"

  Scenario: An import leaves a receipt
    Then the receipt of "~/fleet/MK200" names the source "MK100" and the method "Methods/Workflow 96SV 02.met"
    And every file the receipt of "~/fleet/MK200" lists is on the workspace with the digest it records

  Scenario: An import keeps what the workspace's methods assign
    Then the file "~/fleet/MK200/.lynxer/assigned.toml" exists

  Scenario: A newer export of the same tree updates in place
    Given a step of the method "~/fleet/MK100/Methods/Common/Blocks/Workflow 96SV 04.met" is changed
    When I run "lynxer export --method 'Workflow 96SV 02.met' --instrument ~/fleet/MK100 --out ~/v2.bdl"
    And I run "lynxer import --bundle ~/v2.bdl --instrument ~/fleet/MK200 --yes"
    Then the exit status is 0
    And stdout contains "Update Methods/Common/Blocks/Workflow 96SV 04.met"
    And there is no file "~/fleet/MK200/Methods/Common/Blocks/Workflow 96SV 04 (MK100).met"
    And every file the receipt of "~/fleet/MK200" lists is on the workspace with the digest it records

  Scenario: A keep already given is not asked again
    When I run "lynxer import --bundle ~/v1.bdl --instrument ~/fleet/MK200 --dry-run"
    Then stdout contains "Kept, as decided on the last import"
    And stdout contains "Nothing to import"

  Scenario: A file changed on the workspace since its import is the user's to decide
    Given the file "~/fleet/MK200/Methods/Common/Blocks/Workflow 96SV 04.met" is edited by hand
    And a step of the method "~/fleet/MK100/Methods/Common/Blocks/Workflow 96SV 04.met" is changed
    When I run "lynxer export --method 'Workflow 96SV 02.met' --instrument ~/fleet/MK100 --out ~/v2.bdl"
    And I run "lynxer import --bundle ~/v2.bdl --instrument ~/fleet/MK200 --dry-run"
    Then stdout contains "Methods/Common/Blocks/Workflow 96SV 04.met was changed on MK200 since it was imported from MK100"

  Scenario: Definitions an import added follow the source
    Given in "~/fleet/MK100/WorkspaceVariables.config" the "Value" of "volume_32" changes from "2" to "3"
    And in "~/fleet/MK100/WorkspaceVariables.config" the "Value" of "myHeight2" changes from "2" to "3"
    And in "~/fleet/MK100/User.Labware.config" the "Height" of "Greiner_DW24" changes from "43.7" to "44.1"
    And in "~/fleet/MK100/User.PipetteScheme.config" the "Flowrate" of "Standard Mix" changes from "52.7" to "60.0"
    When I run "lynxer export --method 'Workflow 96SV 02.met' --instrument ~/fleet/MK100 --out ~/v2.bdl"
    And I run "lynxer import --bundle ~/v2.bdl --instrument ~/fleet/MK200 --yes"
    Then the exit status is 0
    And stdout contains "Update variable 'volume_32' = '3'"
    And stdout contains "Update variable 'myHeight2_MK100' = '3'"
    And stdout contains "Update labware 'Greiner_DW24'"
    And stdout contains "Update pipette scheme 'Standard Mix'"
    And the file "~/fleet/MK200/WorkspaceVariables.config" does not contain "volume_32_MK100"
    When I run "lynxer import --bundle ~/v2.bdl --instrument ~/fleet/MK200 --dry-run"
    Then stdout contains "Nothing to import"

  Scenario: A definition changed on the workspace since its import stays the user's to decide
    Given in "~/fleet/MK200/User.PipetteScheme.config" the "Flowrate" of "Standard Mix" changes from "52.7" to "10.0"
    And in "~/fleet/MK100/User.PipetteScheme.config" the "Flowrate" of "Standard Mix" changes from "52.7" to "60.0"
    When I run "lynxer export --method 'Workflow 96SV 02.met' --instrument ~/fleet/MK100 --out ~/v2.bdl"
    And I run "lynxer import --bundle ~/v2.bdl --instrument ~/fleet/MK200 --dry-run"
    Then stdout contains "The pipette scheme 'Standard Mix' differs on MK200: keep MK200's or replace"

  Scenario: A sub-method the source dropped can be removed
    Given the method "~/fleet/MK100/Methods/Common/Blocks/Workflow 96SV 04.met" stops running "Transfers\Workflow 96SV 03.met"
    When I run "lynxer export --method 'Workflow 96SV 02.met' --instrument ~/fleet/MK100 --out ~/v2.bdl"
    And I import "~/v2.bdl" into "~/fleet/MK200" confirming every prompt and answering "remove" to the last
    Then the exit status is 0
    And stdout contains "Methods/Transfers/Workflow 96SV 03.met is no longer part of the tree from MK100 and nothing runs it"
    And there is no file "~/fleet/MK200/Methods/Transfers/Workflow 96SV 03.met"
    And every file the receipt of "~/fleet/MK200" lists is on the workspace with the digest it records
    When I run "lynxer import --bundle ~/v2.bdl --instrument ~/fleet/MK200 --dry-run"
    Then stdout contains "Nothing to import"

  Scenario: A dropped sub-method stays unless the user says remove
    Given the method "~/fleet/MK100/Methods/Common/Blocks/Workflow 96SV 04.met" stops running "Transfers\Workflow 96SV 03.met"
    When I run "lynxer export --method 'Workflow 96SV 02.met' --instrument ~/fleet/MK100 --out ~/v2.bdl"
    And I run "lynxer import --bundle ~/v2.bdl --instrument ~/fleet/MK200 --yes"
    Then the exit status is 0
    And the file "~/fleet/MK200/Methods/Transfers/Workflow 96SV 03.met" exists

  Scenario: A dropped sub-method changed on the workspace is not offered for removal
    Given the method "~/fleet/MK100/Methods/Common/Blocks/Workflow 96SV 04.met" stops running "Transfers\Workflow 96SV 03.met"
    And the file "~/fleet/MK200/Methods/Transfers/Workflow 96SV 03.met" is edited by hand
    When I run "lynxer export --method 'Workflow 96SV 02.met' --instrument ~/fleet/MK100 --out ~/v2.bdl"
    And I run "lynxer import --bundle ~/v2.bdl --instrument ~/fleet/MK200 --dry-run"
    Then stdout contains "Methods/Transfers/Workflow 96SV 03.met is no longer part of the tree from MK100; it stays because it was changed on MK200 since"

  Scenario: Nests stay where the first import placed them
    Given the method "~/fleet/MK100/Methods/Common/Blocks/Workflow 96SV 04.met" stops running "Transfers\Workflow 96SV 03.met"
    When I run "lynxer export --method 'Workflow 96SV 02.met' --instrument ~/fleet/MK100 --out ~/v2.bdl"
    Then every nest "~/v2.bdl" moves on "~/fleet/MK200" goes where "~/v1.bdl" put it
    When I run "lynxer import --bundle ~/v2.bdl --instrument ~/fleet/MK200 --dry-run"
    Then stdout contains "Update Methods/Common/Blocks/Workflow 96SV 04.met"
    And stdout does not contain "Update Methods/Wash/Workflow 96SV 05.met"
    And stdout does not contain "Update Methods/Workflow 96SV 02"

  Scenario: A dry run leaves no receipt
    Given a clean lynxer home
    And I have run "lynxer mock --seed 50 --instruments 2 --methods 2 --with runnable,references,head=96SV,template=workflow --out ~/fleet"
    And I have run "lynxer export --method 'Workflow 96SV 02.met' --instrument ~/fleet/MK100 --out ~/v1.bdl"
    When I run "lynxer import --bundle ~/v1.bdl --instrument ~/fleet/MK200 --dry-run"
    Then there is no file "~/fleet/MK200/.lynxer/receipt.toml"
    And there is no file "~/fleet/MK200/.lynxer/assigned.toml"
