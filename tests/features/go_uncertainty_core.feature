Feature: Go uncertainty core
  The native Go core in go/uncertain.go propagates standard uncertainties like src/uncertain.rs.
  Each scenario is proved by a Go test in go/uncertain_test.go.

  Scenario: Independent and correlated propagation
    Given measured inputs and a gradient
    When propagation runs with an omitted or supplied correlation matrix
    Then the variance equals the sum of g[i] g[j] u[i] u[j] r[i][j] with identity correlation by default
    And exact inputs contribute zero and all-exact inputs give zero standard deviation

  Scenario: Invalid standard deviations
    Given a negative, infinite or NaN standard deviation
    When Go validates the measurement
    Then it returns an error naming std_dev that errors.As can inspect

  Scenario: Range warnings and nominal errors
    Given an input whose two-standard-deviation interval leaves its range
    When Go checks the range
    Then the result has a nil error and a near_limit Warning naming the input
    And an out-of-range nominal value gives a plain error

  Scenario: Corners with linked and exact inputs
    Given seams within two standard deviations of their branch-deciding quantities
    When the runtime step s is at most 0.01 times the largest propagated deviation u
    Then Go compares complete gradients across all side combinations, reports near_limit and u + s
    And the winning gradient is scaled by (u + s)/u when u is positive

  Scenario: Jumps and unavailable outputs
    Given a seam with runtime step s greater than 0.01 times u
    When Go evaluates the outputs
    Then each affected output has NaN and an inspectable Err
    And unaffected outputs remain usable and losing every output returns an error

  Scenario: Native Go compatibility
    Given the shared Go implementation
    When dependency checks and affected importer tests run
    Then the module uses only the standard library and go/cgo and plain calls are unchanged

  Scenario: Core change guardrails
    Given the child changes
    When the new tests and repository gate run
    Then new tests finish in under one minute and tools/gate.sh ends with GATE GREEN
