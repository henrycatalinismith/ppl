Feature: ppl migrate

  Scenario: Upgrade an older card to vCard 4.0
    Given I am in an address book with a blank contact called bob
    And bob's vcard is:
      """
      BEGIN:VCARD
      VERSION:3.0
      N:Smith;Bob;;;
      EMAIL;TYPE=pref:bob@example.org
      END:VCARD
      """
    And I run "ppl migrate"
    Then it should succeed
    And bob's vcard should include "VERSION:4.0"
    And bob's vcard should include "FN:Bob Smith"
    And bob's vcard should include "EMAIL;PREF=1:bob@example.org"
    And running "ppl name bob" should output 1 line
    And the 1st line should be "Bob Smith"

  Scenario: Leave up to date cards alone
    Given I am in the same address book as before
    Then running "ppl migrate" should output 0 lines
