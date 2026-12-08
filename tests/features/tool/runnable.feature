@local
Feature: A random method runs in MethodManager test mode
  The next layer on fidelity.feature: a random workspace holds random
  methods, and a person runs one in MethodManager 4 test mode (no
  instrument attached) without an error. `--with runnable` keeps
  generation inside what a run can resolve; without it, methods keep the
  variants the import tests need (variables passed in from outside,
  scripts, storage moves on an incubator).

  The automated scenario checks what a run needs before it starts; the
  manual scenario is the run itself.

  Background:
    Given a clean lynxer home

  Scenario: Runnable methods only name what the workspace can resolve
    When I run "lynxer mock --instruments 1 --methods 4 --with runnable --out ~/out"
    Then no method under "~/out" runs a script
    And every variable a method under "~/out" reads is defined in its workspace or assigned earlier
    And every channel volume in a method under "~/out" fits the tip types and pipette tool of its instrument
    And every load and unload method a Lynx.config under "~/out" names exists in its Methods folder

  Scenario: An SV head can be loaded: tool changes ride a parked tool holder
    When I run "lynxer mock --instruments 1 --methods 1 --with runnable --with head=24SV --out ~/out"
    Then the file "~/out/MK100/Methods/Load24.met" exists
    And the file "~/out/MK100/Methods/Unload24.met" exists
    And every load and unload method a Lynx.config under "~/out" names exists in its Methods folder

  Scenario: Magnetic rods ride the Head Motor and get their own tool changes
    When I run "lynxer mock --instruments 1 --methods 1 --with runnable --with tools=24SV+96SV+96MagRod --out ~/out"
    Then the file "~/out/MK100/Methods/Load96.met" exists
    And the file "~/out/MK100/Methods/Load24.met" exists
    And every load and unload method a Lynx.config under "~/out" names exists in its Methods folder

  @manual
  Scenario: A random method runs in test mode
    Given "just mm4" wrote a random runnable workspace into MethodManager 4
    When a person opens each of its methods and runs it in test mode
    Then every run finishes without an error
    And whatever MM4 reports is copied into tests/data/mm4/ with the seed and method name
