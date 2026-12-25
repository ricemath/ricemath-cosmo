Feature: Python uncertain numbers
  The Python binding accepts uncertain numbers. The proof is python/tests/test_uncertain.py.

  Scenario: Python plain compatibility
    Given the existing Python binding and plain numeric arguments
    When every scoped function runs
    Then the result, signature and errors are unchanged and no uncertainty attribute is read

  Scenario: Python measured arguments
    Given an offline object with nominal and std_dev in any scalar position
    When a scoped function runs
    Then the nominal bits equal the plain result and the deviation matches tests/data/uncertain_reference.tsv

  Scenario: Python shared uncertainty
    Given one uncertain input reused across two calls
    When the caller subtracts the results
    Then the deviation is zero

  Scenario: Python near limit
    Given an input near its limit
    When the call succeeds
    Then NearLimitWarning names the input

  Scenario: Python rejected inputs
    Given a negative deviation or an array with an uncertain sample
    When the binding runs
    Then the error names std_dev or a TypeError is raised

  Scenario: Python output availability
    Given an output that is unavailable
    When the binding builds the result
    Then UnavailableError is raised

  Scenario: Python usage pages
    Given docs/python.md and python/README.md
    When their structure is checked
    Then plain usage comes first and the uncertainty section comes later

  Scenario: Python gate and safeguards
    Given the Python changes
    When tools/gate.sh runs
    Then it ends with GATE GREEN
