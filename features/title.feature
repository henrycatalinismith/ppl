
Feature: ppl title

  Scenario: Add a job title to a contact
    Given I am in an address book with a blank contact called bob
    And I run "ppl title bob 'Software Engineer'"
    Then it should succeed
    And bob should have 1 job title
    And the 1st job title should be "Software Engineer"

  Scenario: Remove a job title from a contact
    Given I am in the same address book as before
    And I run "ppl title bob --delete 'Software Engineer'"
    Then it should succeed
    And bob should have 0 job titles
