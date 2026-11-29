
Feature: ppl ls

  Scenario: List contacts' names and email addresses
    Given I am in an address book with a blank contact called bob
    And bob's name is "Robert Testing"
    And bob's email address is "bob@example.org"
    Then running "ppl ls" should output 1 line
    And the 1st line should be "bob:  Robert Testing  <bob@example.org>"

  Scenario: Custom output with %i
    Given I am in the same address book as before
    Then running "ppl ls --format '%i'" should output 1 line
    And the 1st line should be "bob"

  Scenario: Custom output with %N
    Given I am in the same address book as before
    Then running "ppl ls --format '%N'" should output 1 line
    And the 1st line should be "Robert Testing"

  Scenario: Custom output with %e
    Given I am in the same address book as before
    Then running "ppl ls --format '%e'" should output 1 line
    And the 1st line should be "bob@example.org"


  Scenario: Filter by organization
    Given I am in an address book with a blank contact called bob
    And I run "ppl add alice Alice"
    And I run "ppl org bob Acme"
    Then running "ppl ls org:acme --format '%i'" should output 1 line
    And the 1st line should be "bob"

  Scenario: Multiple filters must all match
    Given I am in the same address book as before
    Then running "ppl ls org:acme org:globex" should output 0 lines

  Scenario: Filter by category
    Given I am in the same address book as before
    And I run "ppl cat alice Friends"
    Then running "ppl ls cat:friends --format '%i'" should output 1 line
    And the 1st line should be "alice"
    And running "ppl ls category:FRIENDS --format '%i'" should output 1 line

  Scenario: Unknown filter field
    Given I am in the same address book as before
    When I run "ppl ls foo:bar"
    Then it should fail
