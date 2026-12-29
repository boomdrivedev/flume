# place-submitter Specification

## Purpose
`flume host` as each place's one submitter: it claims each place's worktree in the merge queue for its own socket, makes every submission and take of a place, and releases the claim before the place is removed, so the merge queue takes a place's work only from flume host (`a-worktree-names-its-one-submitter`).

## Requirements

### Requirement: A launch has flume host claim the place's worktree before its first stage starts

A launch that makes a place with a worktree SHALL have flume host claim that worktree, with its branch, for flume host's own socket, through the merge-queue seam, once the worktree is made and before the place's first stage starts. A base place and a standing role's place have no worktree of their own, and SHALL be claimed nowhere (`a-worktree-names-its-one-submitter`).

#### Scenario: A fix's worktree claimed before its first start

- **WHEN** the engine scenario `submitters: a launch claims its worktree before its first start` launches a fix on `fix/one` over the fakes
- **THEN** the fake merge queue holds one claim of the fix's worktree on `fix/one`, and its log shows the claim before the fake agent's first start

#### Scenario: A base place and a standing role claim nothing

- **WHEN** the engine scenario `submitters: a base place and a standing role claim no worktree` launches a base place `train/a` and wakes a standing role over the fakes
- **THEN** the fake merge queue holds no claim and logged no claim

### Requirement: A refused claim leaves the launch whole

Where the merge queue refuses a place's claim, or cannot be reached, the launch SHALL go on and start the place's first stage. flume host SHALL say each refusal in one line on its error stream, naming the place and the merge queue's words, and SHALL not say the same words again for that place until they change.

#### Scenario: The launch goes on

- **WHEN** the engine scenario `submitters: a refused claim leaves the launch whole` scripts the fake merge queue to refuse each claim and launches a fix
- **THEN** the launch answers the place launched, its first stage starts, and the fake merge queue holds no claim

#### Scenario: One line for each refusal

- **WHEN** the resident's test `a_refused_worktree_claim_is_said_once` has flume host's settles meet a merge queue that refuses one place's claim with the same words three times, then with other words
- **THEN** flume host's error stream holds two lines, each naming the place and that refusal's words

### Requirement: flume host claims each live place at its start, and a refused claim again each minute

When flume host starts, it SHALL claim the worktree of each live place with a worktree, so a place made before this release is claimed. At each look over the host, once a minute, it SHALL claim again each place whose claim was refused since it started. A claim taken, or not offered, SHALL not be asked again while flume host runs.

#### Scenario: Each live place claimed at flume host's start

- **WHEN** the engine scenario `submitters: each live place is claimed at flume host's start` holds a live fix, a fix whose work is over and a base place, and has the engine claim every live place's worktree as flume host does at its start
- **THEN** the fake merge queue holds the live fix's claim alone

#### Scenario: Claimed again at the next settle, once

- **WHEN** the engine scenario `submitters: a refused claim is claimed again at the next settle` scripts the fake merge queue to refuse a fix's claim at its launch and take it after, and settles the fix twice
- **THEN** the first settle's claim is taken, the fake merge queue holds the fix's claim, and the second settle logged no claim

### Requirement: The claim is released before its place is removed

Before flume removes a place with a worktree, flume host SHALL release the place's claim through the merge-queue seam (`flume-releases-what-the-merge-queue-holds-for-a-place-before-it-removes-it`). A release that the merge queue refuses SHALL keep no place: the tidy SHALL give the refusal's words and remove the place, since the merge queue drops the claim of a worktree that is gone.

#### Scenario: Released, then removed

- **WHEN** the engine scenario `submitters: a tidy releases the claim before it removes the place` drops a fix and tidies it
- **THEN** the fake merge queue holds no claim of the fix's worktree, and the fakes' log shows the release before the place seam's remove

#### Scenario: A refused release removes the place all the same

- **WHEN** the engine scenario `submitters: a refused release removes the place all the same` scripts the fake merge queue to refuse each release, then drops a fix and tidies it
- **THEN** the place is removed, and the tidy's answer gives the merge queue's words for the refused release

### Requirement: Only flume host's engine claims, submits, takes or releases

The core SHALL make a worktree's claim, a submit, a take and a claim's release only in flume host's engine, or in an engine built with no submitter, as a test's is. The core in every other process SHALL ask flume host for that act, and SHALL make no call of the merge-queue seam's submit, take, claim or release itself. flume host SHALL make the act with the checks that the core makes for it.

#### Scenario: An engine with a submitter asks it

- **WHEN** the engine scenario `submitters: an engine with a submitter asks it for each act` builds the engine over a fake submitter, launches a fix, retries its submission once it delivered, takes `main` into a base place's branch, and tidies the fix once it is dropped
- **THEN** the fake submitter was asked `claim`, `submit` with the retry, `take` and `release`, each naming its place, and the fake merge queue logged no claim, submit, take or release

### Requirement: flume host's submitter ask

flume host's socket SHALL take `{"ask":"submitter","act":<act>,"place":<location>}`, `act` one of `claim`, `submit`, `take` and `release`, with `"retried":true` for a caller's retry of a submission. flume host SHALL make the act in its own engine, answer one `{"taken":true}` line once it is made, or one `{"error":<words>}` line where it could not make it, and close the connection.

#### Scenario: A submit made by flume host

- **WHEN** the unit test `a_submitter_ask_is_made_in_flume_hosts_engine` asks flume host's socket to submit a delivered place with `"retried":true`, then asks it to submit a place that it holds no place for, then asks an act it does not know
- **THEN** the first answer is `{"taken":true}` and the fake merge queue holds the place's submission, the second is an `error` naming the place, and the third is an `error` naming the act

#### Scenario: A command's retry goes to flume host

- **WHEN** the unit test `a_commands_retry_is_submitted_by_flume_host` builds a command's engine whose submitter is the client of a running flume host's socket, over a fake merge queue of its own, and retries a delivered place's submission through it
- **THEN** flume host's engine made the submit, which flume host's fake merge queue holds, and the command's fake merge queue logged no submit

### Requirement: Only flume host submits a place through the pinned sluice

Through the pinned sluice, a place's worktree SHALL be submitted only by flume host. A `sluice submit` that runs in the place's worktree, by its words or by a script, SHALL be refused by sluice and SHALL queue nothing. flume host's submission of the place SHALL be queued.

#### Scenario: A script's submit refused, flume host's taken

- **WHEN** the tools test `a_place_is_submitted_only_by_flume_host` launches a fix in a scratch repository with flume host and the pinned sluice host running, runs a script in the fix's worktree that runs `sluice submit main --no-wait`, and then retries the fix's submission
- **THEN** the script exits 7, saying that only flume host's socket submits `fix/one`, and queues nothing, and the retry's submission is queued and lands

### Requirement: flume host sends its client lines while it makes a submitter's act

Where a `submitter` ask carries `"lines":true`, flume host SHALL send its client one `{"waiting":<words>}` line every ten seconds until it answers. The words SHALL name the act and its place and say how long since the ask. flume host SHALL put no bound of its client's on the act, and SHALL answer it once it is made or refused. An ask without `lines` SHALL get its one answer alone (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: A submit that takes long

- **WHEN** the unit test `a_long_submit_sends_its_client_a_line_every_ten_seconds` asks flume host's socket, over a paused clock, for a submit with `"lines":true` that is held for 95 seconds and then made
- **THEN** the client reads nine `waiting` lines, ten seconds apart, each naming the submit, its place and the seconds since the ask, and then `{"taken":true}`

#### Scenario: A client that reads one line

- **WHEN** the same test asks the same submit with no `lines`
- **THEN** the client reads `{"taken":true}` alone, once the submit is made

### Requirement: A submitter's client bounds each line and never the whole answer

A command that asks flume host for a submitter's act SHALL ask it with `"lines":true`, pass over each `waiting` line, and wait at most its bound of 60 seconds for each line. It SHALL NOT bound the whole answer, and SHALL NOT refuse the act while lines come (`a-client-waits-on-a-busy-flume-host`, `sluice-host-sends-a-line-every-ten-seconds-while-it-makes-a-change`).

#### Scenario: An answer past the bound for a line

- **WHEN** the unit test `a_submit_answered_past_the_bound_for_a_line_is_taken` asks a submit through the socket's submitter, its bound for a line cut to 200 milliseconds, of a flume host that sends a `waiting` line every 50 milliseconds and answers after 600
- **THEN** the act is taken, and its ask carried `"lines":true`

#### Scenario: Lines that stop

- **WHEN** the same test asks a flume host that sends one `waiting` line and nothing after it
- **THEN** the act is refused, its words naming the bound, `200ms`

### Requirement: flume host's answer to a submit says why it was not made

flume host SHALL answer a client's retried submit with an `error` line holding the words where the merge queue refused it or flume host could not make it, and with `{"taken":true}` only where the merge queue took it, gave the entry back or holds it landed (`a-worktree-names-its-one-submitter`, `flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A refused submit over the socket

- **WHEN** the unit test `a_refused_submit_is_answered_with_its_words` asks a running flume host's socket for a retried submit that its fake merge queue refuses
- **THEN** the answer is an `error` line with the merge queue's words

### Requirement: A client with no answer never says that the submit was not made

Where flume host's client gets no answer to a submitter's act, its error SHALL differ from a refusal, and the words flume logs and answers SHALL say that whether the act was made is not known yet (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A socket that answers nothing

- **WHEN** the unit test `a_client_with_no_answer_says_it_is_not_known_yet` asks for a submit on a socket that takes the ask and closes
- **THEN** the client's error is one of no answer, and the words logged for it say `not known yet`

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
