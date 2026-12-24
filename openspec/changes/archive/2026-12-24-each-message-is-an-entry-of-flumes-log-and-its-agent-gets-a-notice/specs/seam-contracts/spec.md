## ADDED Requirements

### Requirement: The agent seam's notice part

The agent seam SHALL post one line to a start's live agent by its program's own channel, read from the program's own record, and answer posted once the channel took it, or not reached with why, within its bound, never typing into its terminal. A profile that says nothing of it SHALL answer not reached, its program giving no channel (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A profile that keeps the seam's default

- **WHEN** the unit test `a_profile_that_keeps_the_seams_default_gives_no_channel` asks an agent profile that keeps the seam's defaults to post a line
- **THEN** it answers not reached, saying its program gives no channel, and its parts name `notice` degraded

#### Scenario: The seam's scenario

- **WHEN** the agent seam's scenario `a notice reaches the channel its session last reported` runs against a profile that builds `notice`, its harness reporting one channel, then another, and then closing it
- **THEN** the line is read once at the second channel, with nothing at the first, and the post after the close answers not reached

### Requirement: The types of a place's address and a message's state

The seams SHALL give a place's agent's address, `place/<kind>--<name>/<token>`, read back to its short name and token and never read as a role's address, none where the place holds no token; and SHALL read a held state whose starts hold messages, written before, passing them over (`a-message-is-a-delivery-of-flumes-store-of-the-host`).

#### Scenario: The address

- **WHEN** the unit test `a_places_address_is_never_a_roles` gives the address of a place `fix--one` whose token is `0a1b2c3d`, reads it back, and asks the same of `east/planner` and of a place with no token
- **THEN** it is `place/fix--one/0a1b2c3d`, read back to its two parts and not read as a role's; `east/planner` reads as no place's address, and the last gives none

#### Scenario: A state written before

- **WHEN** the unit test `a_start_written_with_messages_reads_without_them` reads a held state whose start holds a message
- **THEN** it reads, and is written back with no `messages` on the start

### Requirement: The store holds the times of a recipient's notices

The store seam's host documents SHALL hold, by recipient, when its last notice was posted, how often it was posted again since one covered something new, and when its agent last ended a turn since, written by compare-and-set on its version and removed as every host document is, a host's state written before reading as holding none (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`).

#### Scenario: Two recipients' times

- **WHEN** the store seam's scenario `store: the times of a recipient's notices are read and written by recipient` writes the times of `east/ops` and of `place/fix--one/0a1b2c3d`, writes the first again at a version already moved, and removes the first
- **THEN** each reads back as written under its own recipient, the write at the moved version is refused, and after the removal the first reads none and the second as written

### Requirement: A recipient taken from the launching place

The seams SHALL give, among where a launch took its recipients from, the place whose agent launched it, written `place-agent` and read back unchanged (`a-launch-carries-its-callers-settings-holds-recipients-and-mark`).

#### Scenario: Written and read

- **WHEN** the unit test `a_recipient_from_the_launching_place_round_trips` writes it to JSON and reads it back
- **THEN** its `from` is `place-agent`, and it equals the value written

### Requirement: A send to a session given no answer is unknown

A send to a recipient's session SHALL be answered as unknown, in the terminal's words, where the terminal gave it no answer within its bound once the text was handed over, since the text may stand in the session: a sending whose outcome is unknown, never a refused one (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A send to a session with no answer

- **WHEN** the unit test `a_send_to_a_session_with_no_answer_round_trips` writes the unknown answer of a send to a session to JSON and reads it back
- **THEN** it is `unknown` with why, and equals the value written

## MODIFIED Requirements

### Requirement: The agent seam says which parts its profile builds

The agent seam SHALL give, for its program, which of the parts a profile may degrade its profile builds from the program's own record; every other part is degraded, read as its part says. None SHALL be built by default. Whether a profile offers send-back and on-quiet, gives a channel, reports windows and reads its mode back SHALL be read from its parts, and a part not built SHALL be answered the lesser way where it is asked (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A profile that builds no part

- **WHEN** the unit test `a_profile_that_keeps_the_seams_defaults_builds_no_part` asks an agent profile that keeps the seam's defaults for its parts
- **THEN** each of the fifteen is degraded, in their order, each with how flume reads it; and it offers neither send-back nor on-quiet, gives no channel, reports no windows and reads no mode back

#### Scenario: A profile's answers agree with its parts

- **WHEN** the agent seam's scenarios run against a profile: the fake agent building every part, starting through the launcher, reading the four from its terminal, carrying none, taking no own settings, passing no instructions, reporting no windows and offering no hooks
- **THEN** its parts name each of the fifteen once; send-back, on-quiet, the notice, windows and the mode's read-back are offered exactly where its parts build them; and each part it does not build answers the lesser way: started, received, asking, own work, spent and windows unknown, last words none, guard and carry not offered, own settings given refused and no key reserved

### Requirement: The type of a part

The seams SHALL pass one type for a part a profile may degrade, which SHALL serialize to its word and back unchanged: `started`, `received`, `asking`, `own_work`, `last_words`, `spent`, `windows`, `send_back`, `guard`, `on_quiet`, `notice`, `mode`, `instructions`, `carry` or `own_settings`. A word that is no part SHALL be refused naming it. Each part SHALL give its name and how flume reads it where its profile does not build it, naming no tool (`code-outside-a-profile-names-no-tool`).

#### Scenario: Each part written and read

- **WHEN** the unit test `each_part_reads_back_from_its_word` writes each of the fifteen parts to JSON and reads it back, and reads the words `colour`, `ended` and `deliver` as parts
- **THEN** each reads back unchanged from its word, and `colour`, `ended` and `deliver` are each refused naming it

#### Scenario: A part's name and its lesser reading

- **WHEN** the same test reads the names of `send_back`, `own_work` and `own_settings`, and how flume reads `carry`, `own_work`, `started` and `notice` where a profile does not build them
- **THEN** the names are `send-back`, `own work` and `own settings`; carry reads as not offered, a stage whose agent stopped at its account's usage limit starting afresh; own work as read from the terminal, none once two settles a minute or more apart read the agent waiting; the notice as typed by the terminal once the agent waits; and started as read from flume's launcher, once the terminal reads the program running in the process its word names

### Requirement: The types around a hibernation

The seams SHALL pass a conversation carried from a hibernated start, an agent kept open closed by its hibernation, the acts `hibernate` and `resume`, a start's mark that an answer is being handed to it, and the setting `hibernate_after`, each serialized to JSON and back unchanged (54, 56, 61, 198, 212, 213).

#### Scenario: Each round-trips

- **WHEN** a conversation whose cause is `hibernated`, a close by `hibernated`, the acts `hibernate` and `resume`, a start marked handing, and settings giving `hibernate_after` `20m` are each written to JSON and read back
- **THEN** each equals the value written (61)

#### Scenario: A held state written before

- **WHEN** a held state written before this change is read
- **THEN** its stages hibernate none and its starts hold no hibernation and no resume (74)

## REMOVED Requirements

### Requirement: The agent seam's deliver part

**Reason**: No program takes words from flume by a hook, and no message is kept on a start (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

**Migration**: The requirement "The agent seam's notice part" holds how a profile gives its program's channel, and the log holds each message.
