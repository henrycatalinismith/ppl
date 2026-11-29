
Feature: ppl cat

  Scenario: Add a category to a contact
    Given I am in an address book with a blank contact called bob
    And I run "ppl cat bob friends"
    And I run "ppl cat bob work"
    Then it should succeed
    And running "ppl cat bob" should output 2 lines
    And the 1st line should be "friends"
    And the 2nd line should be "work"

  Scenario: Adding an existing category does nothing
    Given I am in the same address book as before
    And I run "ppl cat bob friends"
    Then running "ppl cat bob" should output 2 lines

  Scenario: Remove a category from a contact
    Given I am in the same address book as before
    And I run "ppl cat bob --delete friends"
    Then it should succeed
    And running "ppl cat bob" should output 1 line
    And the 1st line should be "work"
