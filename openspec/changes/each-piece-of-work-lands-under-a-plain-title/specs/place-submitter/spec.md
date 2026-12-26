# Spec Delta

## ADDED Requirements

### Requirement: A place is submitted under its type and its title

flume SHALL submit each place but a base place under the subject `<type>: <title>`. The title SHALL be the one that its launch gave, else the place's name with a space for each dash. The type SHALL be the one that its kind lands as, else `chore`. A base place's submission and a take SHALL give no subject, and flume SHALL take none from a commit, a brief or an agent's words (`flume-lands-a-place-under-its-title-and-its-kinds-type`).

#### Scenario: A title given and a name in words

- **WHEN** the scenario "titles: a place is submitted under its type and its title" submits, onto the default branch, a place of a kind that lands as `feat` titled `Release notes name each piece of work`, one of that kind named `a-settle-reads-each-place-once` with no title, and one titled `Tidy the docs` of a kind that gives no type
- **THEN** the merge queue is given `feat: Release notes name each piece of work`, `feat: a settle reads each place once` and `chore: Tidy the docs`

#### Scenario: A base place and its takes

- **WHEN** the scenario "titles: a base place gives no subject" takes the base into a base place whose launch gave a title, and submits it
- **THEN** neither the take nor the submission gives a subject

#### Scenario: A place launched by an older flume

- **WHEN** the scenario "titles: a place launched before titles lands under its name" submits a place whose kept launch holds no title and whose kept kind holds no type
- **THEN** the subject is `chore: ` and its name in words

### Requirement: A fix of a base that is not released lands as a chore

A place whose type is `fix` and whose base is not the repository's default branch SHALL be submitted as `chore`, since no release holds what it mends. Every other type SHALL stay on any base. Where the default branch cannot be read, the type SHALL stay and the submission SHALL go on (`flume-lands-a-place-under-its-title-and-its-kinds-type`).

#### Scenario: One fix on each base

- **WHEN** the scenario "titles: a fix of a bolt lands as a chore" submits a place of a kind that lands as `fix` onto the default branch, one of that kind onto `bolt/spring`, and one of a kind that lands as `feat` onto `bolt/spring`
- **THEN** their types are `fix`, `chore` and `feat`

#### Scenario: A default branch that cannot be read

- **WHEN** the scenario "titles: an unread default branch holds no submission" submits a fix onto `bolt/spring` while the default branch cannot be read
- **THEN** the place is submitted once, as `fix`

### Requirement: A title with a type of its own keeps it

A title that starts with a Conventional type of its own SHALL be the whole subject, whatever the place's kind and base: lowercase letters, a scope in parentheses or none, `!` or none, a colon, a space and a description (`flume-lands-a-place-under-its-title-and-its-kinds-type`).

#### Scenario: Titles with a type and titles that only look like it

- **WHEN** the unit test `a_title_with_a_type_of_its_own_is_the_whole_subject` makes the subject of a chore titled `fix: a git host with a hole is no longer used`, of a fix onto a bolt titled `fix(gate)!: count each run once`, and of chores titled `Review cards: first pass`, `feat:no space` and `Fix: one`
- **THEN** the first two subjects are their titles, and the others are their titles after `chore: `
