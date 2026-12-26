Feature: README factory progress block
  The README carries one factory-progress block between marker lines.

  Scenario: README refresh uses ordinary project tasks
    Given README.md contains exactly one factory-progress block between its markers
    When the block is refreshed by an ordinary project task
    Then only the progress block in README.md changes
    And tests run under one minute with no whole-board or logfile reads
    And the Petri net is unchanged
