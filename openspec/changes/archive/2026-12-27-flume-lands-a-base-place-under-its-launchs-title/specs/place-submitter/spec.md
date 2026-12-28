# Spec Delta

## ADDED Requirements

### Requirement: A base place is submitted under the title of its launch

flume SHALL submit a base place whose launch gave a title under the subject `chore(bolt): <title>`, whatever type its kind lands as, whatever its base is and whichever ask of its caller submits it. A title that starts with a type of its own SHALL be the whole subject. A base place whose launch gave no title SHALL be submitted with no subject, and never under its name (`flume-lands-a-place-under-its-title-and-its-kinds-type`).

#### Scenario: A title that names no type

- **WHEN** the scenario "titles: a base place is submitted under its launch's title" retries the submission of a base place onto the default branch, and asks by number for the merge of another onto a branch that is not the default one, each titled `People sign in with a passkey`, of a kind that lands as `feat`
- **THEN** the merge queue is given `chore(bolt): People sign in with a passkey` for each

#### Scenario: A title with a type of its own

- **WHEN** the same scenario retries the submission of a base place titled `feat: People sign in with a passkey`
- **THEN** the merge queue is given that title as the whole subject

#### Scenario: No title

- **WHEN** the scenario "titles: a base place with no title gives no subject" retries the submission of a base place whose launch gave no title, of a kind that lands as `feat`
- **THEN** the submission gives no subject

## MODIFIED Requirements

### Requirement: A place is submitted under its type and its title

flume SHALL submit each place but a base place under the subject `<type>: <title>`. The title SHALL be the one that its launch gave, else the place's name with a space for each dash. The type SHALL be the one that its kind lands as, else `chore`. A take SHALL give no subject, and flume SHALL take no subject from a commit, a brief or an agent's words (`flume-lands-a-place-under-its-title-and-its-kinds-type`).

#### Scenario: A title given and a name in words

- **WHEN** the scenario "titles: a place is submitted under its type and its title" submits, onto the default branch, a place of a kind that lands as `feat` titled `Release notes name each piece of work`, one of that kind named `a-settle-reads-each-place-once` with no title, and one titled `Tidy the docs` of a kind that gives no type
- **THEN** the merge queue is given `feat: Release notes name each piece of work`, `feat: a settle reads each place once` and `chore: Tidy the docs`

#### Scenario: A base place and its takes

- **WHEN** the scenario "titles: a take of a base place gives no subject" takes the base into a base place whose launch gave a title
- **THEN** the merge queue takes the base once, and is given no submission and no subject for it

#### Scenario: A place launched by an older flume

- **WHEN** the scenario "titles: a place launched before titles lands under its name" submits a place whose kept launch holds no title and whose kept kind holds no type
- **THEN** the subject is `chore: ` and its name in words
