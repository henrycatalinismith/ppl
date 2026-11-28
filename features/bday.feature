
Feature: ppl bday

  Scenario: Set a contact's birthday
    Given I am in an address book with a blank contact called bob
    And I run "ppl bday bob 2000-01-02"
    Then it should succeed
    And bob's birthday should be "2000-01-02"

  Scenario: Set a birthday without a year
    Given I am in the same address book as before
    And I run "ppl bday bob '3 March'"
    Then it should succeed
    And bob's birthday should be "--03-03"
    And bob's vcard should include "BDAY:--0303"
