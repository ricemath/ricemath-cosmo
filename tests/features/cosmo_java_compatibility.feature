Feature: Java compatibility, proved by java/src/test/java/com/ricemath/cosmo/CompatibilityTest.java
  Scenario: Compile and run unchanged plain calls
    Given plain calls with double and float arguments
    When Java compiles and runs them
    Then they need no cast and return the same types and bits as before
  Scenario: Preserve plain call behavior
    Given the plain API and an invalid input
    When the compatibility checks run
    Then the error kind and field are unchanged and no plain method returns Uncertain
  Scenario: Replay the uncertainty reference table
    Given tests/data/uncertain_reference.tsv
    When the Java Propagate methods and overloads replay each in-scope case
    Then value, stdDev and gradient agree with the table and the nominal value matches the plain bits
  Scenario: Verify boundary behavior through Java
    Given an invalid input and an input near its limit
    When Java runs them
    Then the error names the reason and input, and the near-limit case returns a result with near_limit
  Scenario: Verify Java usage examples
    Given java/README.md
    When the page is checked
    Then the plain example comes first, a later section shows both forms and the page says plain calls do not change
  Scenario: Check generated content and pages
    Given the completed changes
    When tools/check_pages.py runs
    Then the page checks pass
  Scenario: Pass the repository gate
    Given the completed head
    When tools/gate.sh runs
    Then it exits 0 with GATE GREEN as its last line
