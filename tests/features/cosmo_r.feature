Feature: R uncertain numbers, proved by r/tests/testthat/test-uncertain.R
  Scenario: Plain R compatibility
    Given the existing R binding and plain numeric arguments
    When every scoped function runs
    Then its signature, error messages, return type and result bits are unchanged and there is no Imports entry

  Scenario: R measured arguments
    Given offline S3 uncertain objects in scalar argument positions
    When scoped functions run with mixed or entirely measured inputs
    Then the nominal bits equal the plain result and the deviations match tests/data/uncertain_reference.tsv

  Scenario: R shared uncertainty
    Given one uncertain input reused across two calls
    When the caller subtracts the results
    Then the deviation is that of the combined derivative and identical results cancel to zero

  Scenario: R near limit
    Given an input near its limit
    When the call succeeds
    Then a classed near_limit warning names the input and the result is kept

  Scenario: R rejected inputs
    Given a negative deviation, an out-of-range nominal, a C error or an array with an uncertain sample
    When the R binding runs
    Then std_dev or the input is named in the error, or a type error is raised

  Scenario: R output availability
    Given an output that is unavailable
    When the binding builds the result
    Then the binding error of class unavailable is raised

  Scenario: R usage page
    Given r/README.md
    When its structure is checked
    Then plain usage comes first and a later uncertainty section shows both calls

  Scenario: Integrated cosmo gate
    Given the integrated head
    When tools/check_pages.py and tools/gate.sh run offline
    Then the page checks pass and the gate ends with GATE GREEN
