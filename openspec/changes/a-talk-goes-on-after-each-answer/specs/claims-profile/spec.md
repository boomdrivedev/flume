# Spec Delta

## ADDED Requirements

### Requirement: The boom profile gives the variable of an id

Where `boom wait --help` names `--correlation`, the boom profile SHALL give `BOOM_CORRELATION` with the id as the one variable of an agent whose place keeps it. Where it does not, or boom cannot be asked, the profile SHALL give none. It SHALL take that variable out of the environment of each `boom` that it runs itself (`a-version-carries-the-correlation-id-of-the-place-that-proposed-it`).

#### Scenario: The variable

- **WHEN** the test `the_boom_profile_gives_the_variable_of_an_id` asks a boom that takes a correlation id for the variables of `elb-1`, and then reads a round with the variable set in flume's own environment
- **THEN** the profile gives `BOOM_CORRELATION=elb-1` alone, and the stand-in ran without it

### Requirement: The origin of an id

The boom profile SHALL make the origin `elaboration:<repository>/<id>` of an id, by which a version is named in a boom that takes no correlation id. `<repository>` SHALL be the repository that `boom query` finds for the repository's folder on the place's drive, asked once of each build of boom. It SHALL make none where Boom does not serve the folder, and SHALL say why where boom could not be asked or the id is not of the form that an elaboration's name takes.

#### Scenario: An origin of an id

- **WHEN** the test `the_boom_profile_makes_the_origin_of_an_id` has the stand-in find `acme` for a folder, and asks for the origin of one id twice
- **THEN** each is `elaboration:acme/<id>`, and boom was asked once

#### Scenario: No origin

- **WHEN** the same test has the stand-in refuse the folder with exit 2, and then exit 3
- **THEN** the first makes no origin, the second is a read that could not run, and boom is asked again

#### Scenario: A name that an elaboration cannot take

- **WHEN** the same test asks for the origin of `study--cache_1`
- **THEN** it is refused naming `study--cache_1` and the form of an elaboration's name, and boom is not asked

### Requirement: A repository that Boom does not serve

The boom profile SHALL say whether Boom serves the repository's folder, as `boom query` finds it there on the place's drive, and SHALL refuse with boom's words where it does not.

#### Scenario: Served, and not

- **WHEN** the test `the_boom_profile_says_whether_boom_serves_a_repository` has the stand-in find `acme` for a folder, and then refuse it with "boom query answers for a repository: name it with --repository, or register its remote with boom repo add"
- **THEN** the first is served, the second is refused with those words, and the stand-in recorded `boom query` run in the folder with `--drive` and the place's drive each time

## REMOVED Requirements

### Requirement: The origin is Boom's repository and the place's name

**Reason**: A place's claims carry one opaque id, which flume gives (`a-version-carries-the-correlation-id-of-the-place-that-proposed-it`).
**Migration**: "The origin of an id" says what names a version in a boom that takes no id, and "A repository that Boom does not serve" what is refused. A place that an earlier flume launched keeps its origin.
