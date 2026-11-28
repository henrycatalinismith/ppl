
Feature: ppl phone

  Scenario: Add a preferred phone number with a type
    Given I am in an address book with a blank contact called bob
    And I run "ppl phone bob 123 --type cell --preferred"
    Then it should succeed
    And bob should have 1 phone number
    And the 1st phone number should be "*  123  (cell)"

  Scenario: Add a phone number to a contact
    Given I am in an address book with a blank contact called bob
    And I run "ppl phone bob 01234567890"
    Then it should succeed
    And bob should have 1 phone number
    And the 1st phone number should be "01234567890"

  Scenario: Update a phone number's type
    Given I am in the same address book as before
    And I run "ppl phone bob 01234567890 --type cell"
    Then it should succeed
    And bob should have 1 phone number
    And the 1st phone number should be "01234567890  (cell)"

  Scenario: Remove a phone number's type
    Given I am in the same address book as before
    And I run "ppl phone bob 01234567890 --type ''"
    Then it should succeed
    And bob should have 1 phone number
    And the 1st phone number should be "01234567890"

  Scenario: Set an existing phone number as the preferred number
    Given I am in the same address book as before
    And I run "ppl phone bob 01234567890 --preferred"
    Then it should succeed
    And bob should have 1 phone number
    And "01234567890" should be the preferred phone number

  Scenario: Remove the preferred flag from a phone number
    Given I am in the same address book as before
    And I run "ppl phone bob -P 01234567890"
    Then it should succeed
    And bob should have 1 phone number
    And there should be no preferred phone number

  Scenario: Remove a phone number from a contact
    Given I am in the same address book as before
    And I run "ppl phone bob --delete 01234567890"
    Then it should succeed
    And bob should have 0 phone numbers


  Scenario: Store international numbers without spaces as tel: URIs
    Given I am in an address book with a blank contact called bob
    And I run "ppl phone bob '+46 76 144 29 92' --type cell,voice"
    Then it should succeed
    And bob should have 1 phone number
    And the 1st phone number should be "+46761442992  (cell,voice)"
    And bob's vcard should include "TEL;VALUE=URI;TYPE=cell,voice:tel:+46761442992"
