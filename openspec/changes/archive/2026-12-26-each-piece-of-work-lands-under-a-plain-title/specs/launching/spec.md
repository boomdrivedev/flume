# Spec Delta

## ADDED Requirements

### Requirement: A launch may carry a title

A launch MAY carry a title, which its place SHALL keep as given for as long as the place stands. A title that is blank, holds a line break or another control character, or has more than 200 characters SHALL refuse the launch in words that say which, before anything is made (`flume-lands-a-place-under-its-title-and-its-kinds-type`).

#### Scenario: A title kept over a restart

- **WHEN** the scenario "titles: a place keeps its launch's title" launches a place titled `A settle reads each place once` and another with no title, and reads both with a core built anew over the same stores
- **THEN** the first holds the title as given and the second holds none

#### Scenario: A title that is no line

- **WHEN** the scenario "titles: a title that is no line refuses the launch" launches with a blank title, with one that holds a line break, and with one of 201 characters
- **THEN** each launch is refused in words that name the title and what is wrong with it, and no place, branch or record is made
