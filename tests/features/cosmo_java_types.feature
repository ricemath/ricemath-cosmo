Feature: Java uncertainty types, proved by java/src/test/java/com/ricemath/cosmo/UncertainTypesTest.java
  Scenario: Construct a measured input
    Given a finite nonnegative standard deviation
    When a caller constructs Measured
    Then value() and stdDev() preserve the supplied numbers
  Scenario: Construct an exact input
    Given an input value
    When a caller uses Measured.exact(value)
    Then value() preserves the value and stdDev() is zero
  Scenario: Reject invalid standard deviations
    Given a negative, infinite or NaN standard deviation
    When a caller constructs Measured
    Then the binding exception identifies std_dev and the kind BAD_STD_DEV
  Scenario: Inspect an available result
    Given an available uncertainty result
    When a caller reads its fields
    Then it exposes value, standard deviation, gradient and warnings, and toString() includes warnings
  Scenario: Read an unavailable output
    Given an unavailable output with a reason
    When a caller checks isAvailable() and reads the output
    Then isAvailable() is false and the exception identifies the output and reason
  Scenario: Verify shared type guardrails
    Given the changed code and its importers
    When the new test and the Java gate steps run
    Then the new test takes under one minute, no whole-board read occurs and the Petri net is unchanged
