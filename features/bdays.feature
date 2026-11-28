Feature: ppl bdays

  Scenario: List an upcoming birthday
    Given I am in an address book with a blank contact called bob
    And bob's 30th birthday is in 5 days
    Then running "ppl bdays" should output 1 line
    And the 1st line should match "^bob:  \d{4}-\d{2}-\d{2}  in 5 days  30$"

  Scenario: Today's birthday
    Given I am in the same address book as before
    And bob's 31st birthday is in 0 days
    Then running "ppl bdays" should output 1 line
    And the 1st line should match "^bob:  \d{4}-\d{2}-\d{2}  today  31$"

  Scenario: Birthdays beyond the window are left out
    Given I am in the same address book as before
    And bob's 40th birthday is in 45 days
    When I run "ppl bdays"
    Then it should fail
    And it should output 0 lines

  Scenario: Widen the window
    Given I am in the same address book as before
    Then running "ppl bdays 60" should output 1 line
    And the 1st line should match "^bob:  \d{4}-\d{2}-\d{2}  in 45 days  40$"
