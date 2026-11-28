
Feature: ppl role

  Scenario: Add a role to a contact
    Given I am in an address book with a blank contact called bob
    And I run "ppl role bob 'Project Leader'"
    Then it should succeed
    And bob should have 1 role
    And the 1st role should be "Project Leader"

  Scenario: Remove a role from a contact
    Given I am in the same address book as before
    And I run "ppl role bob --delete 'Project Leader'"
    Then it should succeed
    And bob should have 0 roles
