## ADDED Requirements

### Requirement: The types of an unread report

The held state SHALL hold an end `of` `unread`, with its stage, its start's number, `since`, when its agent was first read unread, and `unread`, what flume could not read of it. Its key SHALL be `unread/<stage>/<start>`, a stage name that holds `/` among them, read back from that token alone (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: An unread report

- **WHEN** the unit test `an_unread_report_reads_back` writes and reads an unread report of `code`'s start 2 and a held state holding it, and reads the keys `unread/code/2` and `unread/talk/east/3`
- **THEN** each reads back unchanged, the end keys as `unread/code/2`, and the second key names the stage `talk/east` and start 3

#### Scenario: A key in another form

- **WHEN** the unit test `a_key_in_another_form_is_refused` reads `unread/construct`, `unread//1`, `unread/construct/one` and `unread/construct/01`
- **THEN** each is refused, naming the forms
