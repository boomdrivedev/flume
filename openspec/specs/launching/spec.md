# launching Specification

## Purpose
A caller's launch making one place of a repository on the host, cut
from its base where the merge queue says the base lives, and starting,
holding or leaving waiting its first stage; or refused whole, naming
why, with nothing it made left behind (1 to 17, 19 to 23).

## Requirements

### Requirement: A launch's recipients

A launch naming no recipient SHALL take `$FLUME_RECIPIENT`, else the address of the agent of the place it runs in, else that of the standing agent it runs in, else the session that launched it as the terminal names it, else the answerer behind the place's stream. It SHALL record the place with its priority, its recipients, where each came from, and its holds' words, which nothing after the launch changes (7, 8, 43, 70, 132, 193; core.28).

#### Scenario: Recipients at the launch

- **WHEN** one launch names two recipients, another names none with `FLUME_RECIPIENT` set, and a third names none from a session the fake terminal names
- **THEN** status gives the first place both, the second the variable's, the third that session, and nothing after the launch changes them (7, 8)

#### Scenario: A launch from a place's agent

- **WHEN** a launch naming no recipient, with `FLUME_RECIPIENT` unset, runs with `$FLUME_PLACE` naming the fix `fix--one`, in a session the fake terminal names
- **THEN** the place's one recipient is the address of `fix--one`'s agent, and status gives it as from the place it was launched in

#### Scenario: A launch from no session takes its stream's answerer

- **WHEN** a launch in the stream `east` names no recipient, `FLUME_RECIPIENT` is unset, the fake terminal names no session, and the scratch source `acme` declares `east/operator` with a run, standing behind `east`
- **THEN** the place's one recipient is `east/operator`, and status gives it as from the stream's answerer, declared by `acme` (7, 193, S93)

#### Scenario: Each stream its own answerer

- **WHEN** `acme` also declares `west/operator` standing behind the stream `west`, and a like launch names `west`
- **THEN** the place's one recipient is `west/operator` (143, 193)

#### Scenario: A launch from a standing agent's pane

- **WHEN** `acme` gives `east/planner` the standing agent `east-planner` in the session `east`, the fake terminal holds it there, and a launch naming no recipient, with `FLUME_RECIPIENT` unset, runs in its pane
- **THEN** the place's one recipient is `east/planner`, and status gives it as from the standing agent `east-planner`, declared by `acme` (7, 132)

### Requirement: Readiness that fails

When a place's readiness fails, its first stage SHALL wait and status
SHALL name the failed step and its words, unless the kind starts its
first stage in a place that could not be made ready, when the stage
SHALL start with the step and its words in its prompt; a retry of that
first stage SHALL ready the place again at the revision its launch
read (12, 20).

#### Scenario: A change's place waits, a fix's starts

- **WHEN** the fake place's readiness fails at its first step for a change's launch and for a fix's launch
- **THEN** the change's construct stage waits on readiness with the step and words in status, and the fix's code stage starts with them in its prompt (S16)

#### Scenario: A retry readies at the launch's revision

- **WHEN** a change's readiness failed at its launch from main at R, main's revision moves on, the fake place's readiness is mended, and construct is retried
- **THEN** the fake place is readied at R, and construct starts (12, 20)

#### Scenario: Each step named as it passed

- **WHEN** the fake place's readiness passes `toolchain`, `proto install`, `moon --version` and `moon setup` for a change's launch
- **THEN** construct starts, and status names each step passed, in that order (S89, 12)

### Requirement: A statechart kind that starts unready

Where a statechart kind starts unready, each session of the first stage that its place enters SHALL start in a place whose readiness failed, with the failed step and its words in its prompt. A retry of a session of that stage's first entry SHALL ready the place again, and a retry of any other SHALL NOT (`a-failed-readiness-holds-the-first-stage-unless-its-kind-goes-on`).

#### Scenario: Two sessions of an unready place

- **WHEN** the engine scenario `statechart: a_kind_that_starts_unready` launches such a kind, whose first stage has two sessions, where the readiness fails, and then retries one once the readiness is mended
- **THEN** both start with the step and its words in their prompts, and the retry readies the place again

### Requirement: A place of commands alone is not set up

A place whose kind has no stage of an agent SHALL get no readiness, whichever way it starts or goes on: a launch, an offer taken, a retry, or a making that a restart left. No key of the kind says so beside its stages. A place whose kind has a stage of an agent SHALL be readied, whatever its other stages run (`a-place-is-made-ready-only-by-its-merge-queues-equipping`).

#### Scenario: A kind of commands alone, and one with an agent

- **WHEN** the engine scenarios `commands alone:` launch, offer, retry and go on with a place of a kind whose stages all run commands, in a repository whose readiness fails, and launch a kind of one agent's stage and one of a command and an agent
- **THEN** each command runs with no readiness run, and the two other places are readied

#### Scenario: A stage that gives no parameters

- **WHEN** the core's test `a_kind_runs_no_agent_where_no_state_of_its_own_is_an_agents_stage` reads a kind of a command alone, of a decision alone, and of a command beside a stage that gives no `params`, in the same region and in a state's own
- **THEN** the first two run no agent, and the last two do

### Requirement: A launch is refused whole

A launch SHALL be refused, naming why, and SHALL leave no worktree, branch or place that it made, when its place, branch or location already stands, but for a branch that it takes up, when its kind reads a change whose name its base or a live place already holds, or when its base's revision cannot be read. No refusal SHALL remove or rename a branch that the launch did not make, and no launch SHALL be refused for want of room (3, 9, 70).

#### Scenario: Two launches of one place at once

- **WHEN** two launches of one repository, kind and name run at once over one fake store
- **THEN** one place is made and the other launch is refused naming it (S11, 3, 75)

#### Scenario: Two take-ups of one kept branch at once

- **WHEN** two launches of one repository, kind and name, each naming the head of the branch that flume kept for them, run at once over one fake store
- **THEN** one place is made on that branch at that head, the other launch is refused naming it, and the branch stands at its head (3, 75; `one-live-place-for-each-repository-kind-and-name`)

### Requirement: A launch of a kind flume cannot run is refused whole

A launch SHALL be refused, naming the kind, the stage or the merge
queue, and SHALL leave nothing made, when its kind resolves to no
declaration, asks for more than flume runs or lands where no merge queue
is bound, or when a stage asks for a brief the launch lacks (4, 9, C.2).

#### Scenario: A kind no declaration holds

- **WHEN** a launch names a kind none of the three declarations holds
- **THEN** it is refused naming the kind, and the fakes record no make and no held state (S15)

#### Scenario: A stage with two agents

- **WHEN** a repository's kind gives one stage two agents
- **THEN** a launch of it is refused naming the kind and makes nothing (S31)

#### Scenario: A brief a later stage asks for

- **WHEN** a kind's second stage asks for the brief and the launch gives none
- **THEN** it is refused naming the stage and the brief, nothing is made, and no agent receives a prompt (S22)

#### Scenario: No binding

- **WHEN** a repository binds no profile and fix is launched in it, then a repository kind that does not land
- **THEN** the fix is refused naming the kind and the merge queue it needs, and the other makes its place with the place seam's no-tool profile (S33, 105)

### Requirement: A launch of a kind that the host does not take is refused whole

A launch of a kind that `[host] kinds` does not take SHALL be refused with "this computer's settings take only" the kinds or "take no" kinds, and make nothing: one by hand, from an offer, of a role's run, for a note, or of a base place's fix, and a base place whose fixes are of such a kind. The kind SHALL be judged by the identity that it resolved to, whatever a lock records (`a-launch-is-offered-only-to-hosts-that-can-take-it`).

#### Scenario: A kind added tomorrow

- **WHEN** the engine scenario `a_kind_added_tomorrow_under_each_form` launches a kind that no list names, under `only` and then under `except`
- **THEN** the first is refused and makes nothing, and the second is launched

#### Scenario: A namesake and a lock

- **WHEN** the engine scenarios `a_repositorys_kind_is_not_its_namesake` and `a_locked_kind_the_settings_do_not_take_is_refused` launch a repository's own `fix` where the host takes only `flume/fix`, and a kind that both locks record and the host's settings leave out
- **THEN** each is refused in the settings' words

#### Scenario: A version that the settings name

- **WHEN** the engine scenario `an_entry_with_a_version_is_judged_by_the_version_that_a_name_resolves_to` launches and offers a kind whose locks choose version 2, under `only` of version 1 and `except` of version 2, and then names version 1
- **THEN** the first are refused, under `only` with words that end in "not" and version 2's identity, and version 1 is launched each time

#### Scenario: A role and a base place's fix

- **WHEN** the engine scenarios `a_roles_run_of_a_kind_not_taken_is_not_launched` and `a_base_places_fixes_are_judged` wake a role, launch a base place and have an older one ask for a fix, each of a kind not taken
- **THEN** none is launched, and the caller reads the settings' words

### Requirement: A place older than the host's kinds starts nothing more

Where `[host] kinds` does not take the kind of a place that stands, at its version, each start and each resume of a stage SHALL be refused with the settings' words, and no step of its readiness run. The place SHALL keep its branch, its worktree and its session, and a retry SHALL go on once the settings take the kind (`flume-refuses-a-launch-that-asks-for-more-than-it-runs`).

#### Scenario: The next start

- **WHEN** the engine scenario `an_older_places_next_start_is_refused_and_keeps_its_work` retries a stopped stage after the setting, and again once the setting is gone
- **THEN** the stage is refused in the settings' words with no agent opened and its work kept, and the second retry opens one

#### Scenario: A resume and a setup

- **WHEN** the engine scenarios `an_older_places_resume_is_refused` and `an_older_places_setup_is_not_run_again` resume a hibernating conversation and retry a place whose readiness failed, after the setting
- **THEN** no agent opens and no step runs, each with the settings' words

#### Scenario: A version that the settings left

- **WHEN** the engine scenario `an_older_places_version_is_judged_at_its_next_start_and_resume` has the settings take only the next version of a hibernating place's kind, and then its own version too
- **THEN** its resume and its start are refused with words that name both versions, and it then goes on

### Requirement: A launch whose binding or settings flume cannot run is refused whole

A launch SHALL be refused, naming the program, field, stage or stream
and its layer, and SHALL leave nothing made, when the binding names a
place profile flume does not hold, when a stage's agent resolves to a
program no agent profile binds or its stream's terminal cannot run,
when its stream's multiplexer names a terminal profile flume does not
carry, when a declaration gives an agent an `env`, or when settings
name a stage the kind does not hold (4, 32, 158, 190, C.1, C.2).

#### Scenario: A program no agent profile binds

- **WHEN** a change is launched with `--agent code.program=nothing-here`
- **THEN** the launch is refused naming the program, the stage `code` and the layer `launch`, and nothing is made (4, 32)

#### Scenario: An environment in a repository's file

- **WHEN** a repository's `.config/flume.toml` gives `[kinds.change.agents] env = { A = "b" }` and a change is launched
- **THEN** the launch is refused naming the field, and nothing is made (C.2, core.30)

#### Scenario: A place profile flume does not hold

- **WHEN** a repository's binding names a place profile the resolver does not hold
- **THEN** the launch is refused naming the place profiles the resolver holds, and nothing is made (C.1, core.3)

#### Scenario: A stream's multiplexer flume does not carry

- **WHEN** the host's `[streams.trial]` gives `multiplexer = "cmux"` and a fix is launched on `trial`
- **THEN** the launch is refused naming `trial`, `cmux` and the terminal profiles the resolver carries, `rex` among them, and nothing is made (4, 190; core.8)

### Requirement: A place keeps what its launch resolved

A place SHALL run its kind and keep its repository's binding as each
resolved at its launch, and nothing after the launch SHALL change its
kind, brief, base, the settings its launch carries, the repository's and
the kind's settings as the launch read them, holds or submission's
hold; the host's configuration of its agents' settings SHALL be read at
each start (8, 21, 32).

#### Scenario: A kind's version changes after a launch

- **WHEN** a place is launched with a repository's kind at version 1, the fake kinds then give version 2 at the base's new revision, and a second place is launched
- **THEN** the first place runs version 1's stages and the second version 2's, and status names each place's kind at its version (S13)

#### Scenario: A repository's settings change after a launch

- **WHEN** a change is launched with the repository giving change@1's agents `model = "opus"`, and the base's next revision gives `model = "sonnet"`
- **THEN** the place's later stages start with `opus`, read from its held state (21, 32)

### Requirement: An agent's settings are resolved from eight layers at each start

At each start an agent's program, model, effort, mode, instructions
and own settings SHALL each come from the first of eight layers that
gives it: the launch's; the host's for the repository, for its kind,
then every kind; the host's for the kind, for the stream, for every
agent; the repository's, for a kind it does not declare, then every
kind; the kind's; flume's default. The host's four SHALL give no
program. In each, a stage's own SHALL come first, each setting taken
whole (32, 195, 197).

#### Scenario: Settings from four layers

- **WHEN** the host's pool has one account giving `CLAUDE_CONFIG_DIR = "~/.claude-work"`, the repository gives change@1's code stage `model = "opus"` without declaring it, and the launch gives verify `instructions`
- **THEN** construct's agent starts with `CLAUDE_CONFIG_DIR` under the host user's home from `account`, code's with the repository's model as well, and verify's with the launch's instructions (S44)

#### Scenario: A model for each kind

- **WHEN** the host gives `[kinds.change.agents] model = "opus"`, `[kinds.fix.agents] model = "sonnet"` and `[repositories."/r".kinds.fix.agents] model = "haiku"`
- **THEN** a change place's agents start with `opus` and a fix place's of `/s` with `sonnet`, each from `host-kind`, and a fix place's of `/r` with `haiku` from `host-repository` (32)

#### Scenario: A mode beside a model

- **WHEN** the host gives `[repositories."/r".kinds.fix.agents] mode = "edits"` and `[kinds.fix.agents] model = "sonnet"`, and the repositories `/r` and `/s` each give `[kinds.fix.agents] mode = "ask"` in their own file
- **THEN** a fix place's agent of `/r` starts in `edits` from `host-repository` with `sonnet` from `host-kind`, and one of `/s` in `ask` from `repository` (32, 162)

#### Scenario: A model for a stream and for every agent

- **WHEN** the host gives `[agents] model = "sonnet"`, `[agents.streams.work] model = "opus"` and `[kinds.fix.agents] model = "haiku"`, and the repository's file gives `[kinds.change.agents] model = "other"`
- **THEN** a change place's agents start with `opus` from `host-stream` in `work` and with `sonnet` from `host` in `default`, and a fix place's with `haiku` from `host-kind` in either (32, 143)

#### Scenario: A model for every kind of a repository

- **WHEN** the host gives `[repositories."/r".agents] model = "opus"` and `[kinds.fix.agents] model = "haiku"`, and the repository `/s`'s file gives `[agents] model = "sonnet"`
- **THEN** a fix's and a chore's agents in `/r` start with `opus` from `host-repository`, a fix's in `/s` with `haiku` from `host-kind`, and a chore's in `/s` with `sonnet` from `repository` (32)

### Requirement: The host's configuration is read at each start

The host's layers, its streams', its pools' and their accounts' SHALL
be read as they stand at each start, and an agent already started SHALL
keep what it started with. A start whose account names a variable the
login environment lacks SHALL leave the stage refused, naming it and the
account, starting no agent, until a retry (8, 27, 32).

#### Scenario: The host's configuration changes while a stage works

- **WHEN** the host's configuration changes the account's `CLAUDE_CONFIG_DIR` while code's agent works under it
- **THEN** code's agent keeps the value it started with, and verify's starts with the new one (S44, 8)

#### Scenario: A later start refused

- **WHEN** after a launch the host's configuration gives the stage's account `env = { X = "$NOT_SET" }` and the login environment lacks `NOT_SET`
- **THEN** verify is refused naming the variable and the account, no agent starts, and a retry after the host's configuration is mended starts it (27, 32)

#### Scenario: An account added to a pool

- **WHEN** an account is added to a stage's pool while the place's code agent works under another
- **THEN** code's agent is unchanged, and verify's start may take the new account (32, 145)

### Requirement: A launch may name its kind's version

A launch's kind SHALL be a name, a name and a version, or an identity,
`<source>/<name>` with or without `@<version>`, resolved as the
kind-sources capability says: a name over the launch's declaration, the
repository's and flume's own, and a version the one named, else the
newest the locks record, else the newest its source holds; a version its
source does not hold SHALL refuse the launch naming it and the versions
held, and leave nothing made (4, 19, 22, 154).

#### Scenario: No version named

- **WHEN** a repository that declares no `change` and locks nothing launches `change`
- **THEN** the place runs change@15, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@15` (22, 154, 162)

#### Scenario: change@14 named

- **WHEN** the same repository launches `change@14`
- **THEN** the place runs change@14, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@14` (22, 154, 162)

#### Scenario: change@13 named

- **WHEN** the same repository launches `change@13`
- **THEN** the place runs change@13, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@13` (22, 154, 162)

#### Scenario: change@12 named

- **WHEN** the same repository launches `change@12`
- **THEN** the place runs change@12, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@12` (22, 154, 162)

#### Scenario: change@11 named

- **WHEN** the same repository launches `change@11`
- **THEN** the place runs change@11, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@11` (22, 154, 162)

#### Scenario: change@10 named

- **WHEN** the same repository launches `change@10`
- **THEN** the place runs change@10, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@10` (22, 154, 162)

#### Scenario: change@9 named

- **WHEN** the same repository launches `change@9`
- **THEN** the place runs change@9, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@9` (22, 154, 162)

#### Scenario: change@8 named

- **WHEN** the same repository launches `change@8`
- **THEN** the place runs change@8, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@8` (22, 154, 162)

#### Scenario: change@6 named

- **WHEN** the same repository launches `change@6`
- **THEN** the place runs change@6, its region `main` at `propose` with one session whose agent is in `full` from its kind, and status names `flume/change@6` (22, 154, 162)

#### Scenario: change@5 named

- **WHEN** the same repository launches `change@5`
- **THEN** the place runs change@5, its first stage construct, its code stage one agent for the whole change and its agents in `full` from its kind, and status names `flume/change@5` (22, 154, 162)

#### Scenario: change@3 named

- **WHEN** the same repository launches `change@3`
- **THEN** the place runs change@3, its code stage one agent for the whole change, and status names `flume/change@3` (22, 154, S119)

#### Scenario: change@2 named

- **WHEN** the same repository launches `change@2`
- **THEN** the place runs change@2, its code stage repeating per task group, and status names `flume/change@2` (22, 154)

#### Scenario: change@1 named

- **WHEN** the same repository launches `change@1`
- **THEN** the place runs change@1, its code stage one agent for the whole change, and status names `flume/change@1` (22, 154)

#### Scenario: A version flume does not hold

- **WHEN** a launch names `change@16`
- **THEN** it is refused naming change@16 and the versions held, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14 and 15, and nothing is made (4)

#### Scenario: A version the repository's declaration does not hold

- **WHEN** a repository declares `change` at version 1 and a launch names `change@2`
- **THEN** the launch is refused naming the version, since the repository's declaration resolves the name, and nothing is made (4, 19, 154)

#### Scenario: A kind of a host's source named whole

- **WHEN** the host's source acme holds `review@2`, locked by the host, and a launch names `acme/review@2`
- **THEN** the place runs acme's review@2, and status names `acme/review@2` (154, 155)

### Requirement: The environment is the account's, its values read against the login environment

An agent's environment SHALL be the variables of the account chosen
for it and nothing else's, over the login environment; no launch, host
table, repository or kind SHALL give one. An account's value SHALL read
a leading `~` as the host user's home and `$VAR` or `${VAR}` from the
login environment, never the caller's session (29, 32, 144).

#### Scenario: The account's variables

- **WHEN** a stage's account gives `env = { CLAUDE_CONFIG_DIR = "~/.claude-work-1", TOOL_HOME = "$HOME/tool" }`
- **THEN** the agent starts with both read against the host user's home, status naming each from `account`, and no other variable of its settings (29, 32)

### Requirement: A place is cut where its base's current revision lives

A launch SHALL cut its place at the base's current revision: where a
merge queue lands the base, its head where the merge queue's profile
says it lives, read through the host's fetcher; otherwise at
`origin/<base>`, read through the host's fetcher; and at the host's own
branch only where the repository has no `origin` or origin holds no
such branch. A head the fetcher refuses SHALL refuse the launch,
nothing made. The place SHALL keep where its base was read (9, 56, 126,
C.1, S92).

#### Scenario: A base no merge queue lands, its local copy lagging origin

- **WHEN** a fix is launched in a clone bound to no merge queue whose own `main` lags origin's by two commits, or under a merge queue that lands no `main`
- **THEN** the place is cut at origin's `main` after the fetcher's head of it for a launch, the clone's own `main` is left where it was, and status gives `base_from` `origin` (9, 126, C.1)

#### Scenario: A base origin lacks

- **WHEN** a fix is launched on `trial`, a branch the clone holds and origin does not, or in a repository with no `origin`
- **THEN** the place is cut at the host's own branch, and status gives `base_from` `origin-lacks` or `no-origin` (9, 56, C.1)

#### Scenario: A fetch from origin that fails

- **WHEN** a fix is launched on `main` with origin out of reach
- **THEN** the launch is refused naming the fetcher's words for `main` on origin, and nothing is made (2, 9)

#### Scenario: A base the merge queue lands

- **WHEN** a fix is launched in a clone whose merge queue lands `main` on a remote of its own, where the fetcher holds it at a revision other than origin's
- **THEN** the place is cut where the merge queue says, origin's `main` never read for it, and status gives `base_from` `merge-queue` (9, 126)

### Requirement: How long an agent is kept open is the launch's or the host's

An agent's `keep_open` SHALL be resolved at its start as clause 32
resolves every setting, taken whole from the first that gives it of the
launch's settings, the host's for the repository and kind, then for the
repository's every kind, the host's for the kind, the host's for the
place's stream, and the host's for every agent, a stage's own first in
each, else flume's own one hour; a repository's settings and a kind's
declaration SHALL give none (32, 158, 198).

#### Scenario: From the host's kind

- **WHEN** the host gives `[kinds.fix.agents] keep_open = "10m"`
- **THEN** a fix place's code agent starts with `keep_open` `10m` from `host-kind` (32)

#### Scenario: The host's kind over its stream

- **WHEN** the host gives `[kinds.fix.agents] keep_open = "10m"` and `[agents.streams.work] keep_open = "2h"`, and a fix runs in the stream `work`
- **THEN** its code agent starts with `10m` from `host-kind` (32)

#### Scenario: The launch over the host

- **WHEN** a launch gives `--agent code.keep_open=0` over the host's `10m`
- **THEN** code's agent starts with `0` from `launch`, and once it stops short needing an answer it is ended once quiet (32, 198)

#### Scenario: No layer gives one

- **WHEN** no layer gives `keep_open`
- **THEN** the agent starts with `1h` from `default` (32, 198)

#### Scenario: A host change after the launch

- **WHEN** the host's `[agents] keep_open` changes from `1h` to `15m` while a place's first stage runs
- **THEN** that stage's agent keeps `1h`, and the place's next stage's agent starts with `15m` (8, 32)

### Requirement: A recipient a launch names

A recipient the launch names SHALL be a session's name, whether or not a pane holds it, or a role's address of any stream written whole, `<stream>/<role>`, and SHALL be recorded as from the launch, whatever the place's own stream (7, 132, 193).

#### Scenario: Another stream's role named

- **WHEN** a launch in the stream `east` names the recipient `west/planner`, which the scratch source `acme` declares
- **THEN** the place's one recipient is `west/planner`, from the launch

#### Scenario: A role's address and a reader beside it

- **WHEN** a launch names the recipients `madswan/planner` and `boomdrive`, a name no pane holds
- **THEN** status gives the place's recipients `madswan/planner` and `boomdrive`, from the launch, and a retry after the launch leaves them as they were (7, 8)

### Requirement: A launch no one would answer is refused

A launch that finds no recipient, no `$FLUME_RECIPIENT`, no session and
no answerer behind its stream SHALL be refused, naming `--recipient`,
`$FLUME_RECIPIENT`, a session and a stream a role stands behind, and
SHALL make nothing. So SHALL such a launch into a stream two roles stand
behind, naming both (4, 7, 193; core.8). A launch that flume host makes
from an offer SHALL name no recipient and SHALL NOT be refused for it.

#### Scenario: A launch from a shell into a stream no role stands behind

- **WHEN** a launch in the stream `default` names no recipient, `FLUME_RECIPIENT` is unset, the fake terminal names no session, and no source declares a role standing behind `default`
- **THEN** the launch is refused naming the four ways to give a recipient, and no branch, worktree or held state is made

#### Scenario: Two roles behind one stream

- **WHEN** the sources `acme` and `beta` each declare a role of `east` standing behind it, and a launch from no session names `east` and no recipient
- **THEN** the launch is refused naming both roles and their sources, and nothing is made (193)

#### Scenario: A launch from an offer

- **WHEN** the engine scenario `a_place_from_an_offer_names_no_recipient` launches a place from a settled take with `FLUME_RECIPIENT` unset, no session and no role behind its stream
- **THEN** the place is launched with no recipient

### Requirement: A launch naming an address that wakes nothing

A launch whose recipients hold a role's address that no source of the
host declares, or that two declare, SHALL be refused, naming the
address and making nothing, where no answerer stands behind its stream,
and SHALL be taken where one does. An address a source declares
carried SHALL be taken (4, 132, 193; core.8).

#### Scenario: An address that wakes nothing, with no answerer

- **WHEN** a launch in `default` names `east/planner`, no source declares it, and no role stands behind `default`
- **THEN** the launch is refused naming `east/planner`, and nothing is made

#### Scenario: An address that wakes nothing, behind an answerer

- **WHEN** the same launch is made in `east`, behind which a source declares `east/operator`, with a run
- **THEN** the launch is taken, its recipient `east/planner`, and status says the address wakes nothing

#### Scenario: A carried address

- **WHEN** a launch names `north/planner`, which a source declares carried, in a stream no role stands behind
- **THEN** the launch is taken, its recipient `north/planner`

### Requirement: A launch reads its repository's address from its clone's origin

A launch SHALL read its repository's address from the origin of the
clone it runs in or is given, before anything is made: the path of an
origin URL that names a host, scp-like or by `ssh`, `git+ssh`,
`ssh+git`, `git`, `http` or `https`, a trailing `/` and `.git`
dropped, where it is exactly `<owner>/<name>`, and none otherwise (143,
C.7; record 0055).

#### Scenario: Each form of a forge origin

- **WHEN** the address is read from `git@github.com:acme/acme.git`, `https://github.com/acme/acme`, `https://github.com/acme/acme.git/`, `ssh://git@github.com:22/acme/acme.git`, `git://git.example.org/acme/acme.git` and `https://user:token@git.example.org/acme/acme.git`
- **THEN** each gives `acme/acme` (143)

#### Scenario: No forge origin

- **WHEN** the address is read from `/srv/git/notes.git`, `../notes`, `file:///srv/git/notes.git`, `codecommit::us-east-1://notes`, `https://github.com/acme`, `https://gitlab.com/group/sub/name.git` and `git@host:~me/notes.git`
- **THEN** each gives none, and its repository is named by its folder (143)

### Requirement: A place keeps its address and its starts take its tables

A place SHALL keep the address its launch read. Its stream SHALL take
the host's selectors for that address at its launch, and its starts'
settings and its label the host's tables and selectors for it as the
configuration stands at each, a place held with no address taking its
folder's (8, 32, 143, 180).

#### Scenario: Its starts take the address's tables

- **WHEN** a place launched in a repository whose address is `acme/acme` starts its stage, the host giving `[repositories."acme/acme".kinds.chore.agents] model = "haiku"` and a selector of `match = { repository = "acme/acme", kind = "chore" }` with `label = "construction"`
- **THEN** its agent starts with the model `haiku` from `host-repository`, and the place's label is `construction` from `host-repository-kind` (32, 180)

#### Scenario: A place held with no address

- **WHEN** a place launched in a repository with no origin, so its record has no address, starts its stage once the repository's origin is `git@github.com:acme/acme.git`, the host giving its folder's `[repositories."<folder>".kinds.chore.agents] model = "opus"` and `[repositories."acme/acme".kinds.chore.agents] model = "haiku"`
- **THEN** its agent starts with the model `opus` from `host-repository` (32)

#### Scenario: A launch over git

- **WHEN** a launch runs in a scratch clone whose origin is `git@github.com:acme/acme.git`, fetched from a bare remote on the host by `url.<bare>.insteadOf`, the host declaring `work` and giving a selector of `match = { repository = "acme/acme" }` with `stream = "work"`
- **THEN** the place runs in `work` from `host-repository` and `flume status --json` gives its address `acme/acme` (56, 143)

### Requirement: Status gives a place's address and nothing holds its origin's URL

Status SHALL give a place's address beside its repository, and no part
of the origin's URL but the address SHALL be kept, given or written,
since a URL may carry a credential (56; core.30).

#### Scenario: The address kept and given, the URL never

- **WHEN** chore@1 is launched in a repository whose origin is `https://user:token@github.com/acme/acme.git`, the host declaring `work` and giving a selector of `match = { repository = "acme/acme" }` with `stream = "work"`, naming no stream
- **THEN** the place runs in `work` from `host-repository`, status gives its address `acme/acme` beside its repository, and neither its held state nor status holds `token` (56, 143; core.30)

### Requirement: flume finds no clone by its address

A command SHALL take its repository by the folder it runs in or is
given, and flume SHALL find no clone by an address and ask no other
tool where a repository is (143; record 0055). flume host's launch from
an offer alone SHALL find its repository by the offer's address, and
only at the host's one clone of it under the root of clones that the
host's configuration names.

#### Scenario: No clone found by its address

- **WHEN** `flume launch --repository acme/acme` runs in a folder holding nothing at `acme/acme`
- **THEN** the launch is refused naming the folder it was given, and nothing is made (4; record 0055)

#### Scenario: An offer's repository

- **WHEN** the engine scenario `a_place_runs_the_offers_launch_under_its_lease` launches a place from an offer of `acme/atlas`
- **THEN** the place runs in the fake host's clone of `acme/atlas`, and no other folder is read for it

### Requirement: The hibernate time is the launch's or the host's

An agent's `hibernate_after` SHALL be resolved at its start from the
layers `keep_open` is resolved from, taken whole from the first that
gives it of the launch's settings, the host's for the repository and
kind, then for the repository's every kind, the host's for the kind,
the host's for the place's stream, and the host's for every agent, a
stage's own first in each, else flume's own one hour; a repository's
settings and a kind's declaration SHALL give none (32, 158, 198, 212).

#### Scenario: From the host's kind

- **WHEN** the host gives `[kinds.research.agents] hibernate_after = "20m"`
- **THEN** a research place's talk agent starts with `hibernate_after` `20m` from `host-kind` (32, 212)

#### Scenario: No layer gives one

- **WHEN** no layer gives `hibernate_after`
- **THEN** the agent starts with `1h` from `default` (32, 212)

#### Scenario: Read at each start

- **WHEN** the host's `[agents] hibernate_after` changes from `1h` to `15m` while talk hibernates, and the place is resumed
- **THEN** the resumed agent starts with `15m` (32, 213)

### Requirement: A launch from the pane of an agent standing for several addresses

A launch naming no recipient, with `$FLUME_RECIPIENT` unset, from the pane
of an agent its sources give more than one address SHALL be refused,
naming the agent and each address and asking for `--recipient`, and
SHALL make nothing (7, 132; core.8, core.28).

#### Scenario: A launch from the pane of an agent standing for two addresses

- **WHEN** `acme` gives `east/planner` and `east/ops` each the standing agent `east-planner` in `east`, and a launch naming no recipient, with `FLUME_RECIPIENT` unset, runs in its pane
- **THEN** the launch is refused naming `east-planner`, `east/ops`, `east/planner` and `--recipient`, and no branch, worktree or held state is made (132; core.8)

### Requirement: A launch gives its place the drive it names

A launch MAY name a drive. Where an attachment of the host names that drive, the place SHALL take it. Where no attachment names it, or the launch names none, the place SHALL take the drive `local` (`a-places-drive-is-the-one-its-launch-names`). The core SHALL read the attached drives from the host at the launch.

#### Scenario: A drive that an attachment names

- **WHEN** a fix is launched over the fakes naming the drive `drv-a`, on a fake host whose attachments name `drv-a` and `drv-b`
- **THEN** the place's drive is `drv-a`, and the answer's place names it

#### Scenario: A drive that no attachment names

- **WHEN** a fix is launched over the fakes naming the drive `drv-z`, on a fake host whose attachments name `drv-a`
- **THEN** the place's drive is `local`, and the answer's place names `local`

#### Scenario: No drive

- **WHEN** a fix is launched over the fakes naming no drive, on a fake host whose attachments name `drv-a`
- **THEN** the place's drive is `local`

### Requirement: A place keeps its drive

A place SHALL keep the drive its launch gave it for its whole life, and nothing after the launch SHALL change it. A launch that names no drive SHALL make a place of `local`.

#### Scenario: The drive after a restart

- **WHEN** a fix is launched over the fakes naming an attached drive, the fake host's attachments then name no drive, and a core built afresh over the same held state starts its next stage
- **THEN** the stage's `StageStarted` is committed in the fake store of the place's drive

#### Scenario: A place of local

- **WHEN** a fix is launched over the fakes naming no drive
- **THEN** status gives its drive as `local`

### Requirement: A launch carries parameters

A launch MAY give parameters, a caller's text. flume SHALL keep them whole in the place's own folder as `params` before its first stage starts, read and rewrite no word of them, and let them go with the folder at the tidy. A kind with no command stage SHALL be launched with parameters or without (`a-launch-carries-parameters-that-flume-never-reads`, `a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`).

#### Scenario: Parameters kept whole

- **WHEN** update@1 is launched with parameters that hold quotes, `{{brief}}`, `$HOME` and a line that is not JSON
- **THEN** the fake store holds the place's `params` file with that text byte for byte, and no event of the place holds any of it

#### Scenario: A kind with no command stage

- **WHEN** fix@1 is launched with no parameters, and again under another name with parameters
- **THEN** both launches are taken, and only the second place's folder holds `params`

#### Scenario: A launch refused after its parameters were read

- **WHEN** update@1 is launched with parameters on a repository whose binding names no merge queue
- **THEN** the launch is refused, and the fake store holds no `params` file and no folder of the place

### Requirement: A launch whose command stage asks for parameters it does not give is refused

A launch SHALL be refused, naming the command stage and the parameters and making nothing, where a command stage of its kind names `{{params}}` and the launch gives no parameters (`a-launch-makes-one-place-whole-or-leaves-nothing`, `a-prompt-is-filled-whole-and-never-sent-with-a-blank`).

#### Scenario: No parameters for a command that asks for them

- **WHEN** update@1's move runs `bin/move {{params}}`, and the launch gives no parameters
- **THEN** the launch is refused naming `main.move` and the parameters, and the fakes record no make and no held state

### Requirement: flume's default names a program only for an agent with no pool

flume's default layer SHALL give a stage's program only to an agent with no pool. An agent with a pool, whose layers above the default name no program, SHALL run the program of the account chosen for it, its layer `account` (`flume-runs-every-program-its-terminal-can-start-under-a-profile`, `an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order`).

#### Scenario: flume's default and a pool

- **WHEN** a fix's stage names no program in any layer, and it runs once on a stream with no pool and once on a stream whose pool holds other-1 of `other` alone
- **THEN** the first agent runs flume's default program, from `default`, and the second runs `other`, from `account`, under other-1

### Requirement: A place keeps its origin

A launch of a kind whose repository binds a claims profile SHALL keep one id for the place's claims, its origin: the elaboration's id, else the origin of the earlier place for whose notes it is launched, else the place's own id in flume's store. Each later prompt and read of the place SHALL use that origin, and status SHALL give it (`a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`, `a-version-carries-the-correlation-id-of-the-place-that-proposed-it`).

#### Scenario: The origin kept

- **WHEN** a place is launched for the elaboration `elb-1`, and flume host starts again
- **THEN** status gives the place's origin `elb-1`, and its stage's prompt and each read of its round name it

#### Scenario: A place of no elaboration

- **WHEN** a place is launched and names no elaboration
- **THEN** its origin is its own id in flume's store, and a second place of the same kind and name, launched once the first was tidied, has another

### Requirement: A launch records the default branch its copy lacks

A launch SHALL read its repository's default branch from the host's
copy. Where the copy names none, it SHALL ask the host's fetcher to
record it before it reads its binding, its default base or a checkout's
base, then read it from the copy, else take the branch the copy names.
It SHALL make no such ask where the copy names one, and be refused only
for the fetcher's words or a copy that names no branch
(`sluice-host-alone-fetches-and-only-when-an-act-asks`; 20, 126).

#### Scenario: A copy that names no default branch

- **WHEN** a fix is launched on `main` over the fakes in a repository whose copy names no default branch of `origin`, whose default branch is `main`, then a second fix is launched there
- **THEN** the first launch asks the fetcher for one record before it reads its binding, and is cut at origin's `main`; the second asks no record; and git's history then gives `main` with no call (20, 126)

#### Scenario: Origin out of reach

- **WHEN** a fix is launched in a repository whose copy names no default branch and whose `origin` is out of reach
- **THEN** the launch is refused naming the fetcher's words, and nothing is made (2, 20)

#### Scenario: A record that sets no default branch

- **WHEN** a fix is launched over the fakes in a repository whose copy names no default branch, the fake fetcher answers its record and sets none, and the copy names `main`
- **THEN** the launch is cut at origin's `main`, and is not refused for the copy naming no default branch (20, 126)

#### Scenario: An offer naming no base

- **WHEN** a host decides an offer that names no base, of a repository whose clone's copy names no default branch, and its take settles
- **THEN** the decision records nothing and takes the offer, and the take's launch cuts the place from `main`, recorded by one ask (20, 126)

#### Scenario: A role naming no base

- **WHEN** a role whose entry names no base is woken in a repository whose copy names no default branch
- **THEN** its run is cut from `main`, recorded by one ask (20, 126)

#### Scenario: A standing role's checkout

- **WHEN** a standing role is woken with a repository whose copy names no default branch
- **THEN** its checkout of that repository is at `main`, recorded by one ask (20, 126)

### Requirement: Each act reads its base through the host's fetcher

A launch, a launch from a won take, a move of a standing role's checkout, a submit of a base place by name and a take SHALL each read the head of their base through the host's fetcher, naming the act, where the merge queue says the base lives on a remote; and a launch and a move SHALL read `origin` through it where no merge queue lands the base. The core SHALL make no other call to a remote for them (`a-host-fetches-only-for-an-act-even-under-load`).

#### Scenario: The acts' asks

- **WHEN** the conformance scenario `acts: each act asks the fetcher once for its base`, over a bolt's base place on `main`, the fake merge queue landing both on its remote, launches a fix on the bolt, launches one on `trial`, which it lands not, starts a standing role with one checkout of `main`, asks the base place to take `main` in, and retries its submission once no place on it is live
- **THEN** the fake fetcher logs, from the first of these acts, one `head` for each, naming `launch`, `launch`, `move`, `take` and `submit`, and no other ask

#### Scenario: An engine built with no fetcher

- **WHEN** the unit test `an_engine_with_no_fetcher_reads_no_base` launches a fix over the fakes through an engine built with no fetcher
- **THEN** it is refused naming that the engine has no fetcher, and nothing is made

### Requirement: The calls to a remote count each record of a default branch

The count of the calls to a remote SHALL count each record of a default branch that a launch asks of the host's fetcher. A record SHALL be asked at a launch alone, never at an offer's decision, a settle or a status, and only where the copy names no default branch (`a-host-fetches-only-for-an-act-even-under-load`; 20, 126).

#### Scenario: The calls of a launch over a copy with no default branch

- **WHEN** 100 decisions of an offer naming no base into a stream with no room run over the fakes in a repository whose copy names no default branch, then a fix is launched there, then 100 rounds of a settle, a status of every place and a decision run, six seconds of the fake host's clock apart, then a second fix is launched there
- **THEN** the fake fetcher logs one `record_default_branch`, at the first launch, and none for the decisions, the rounds or the second launch, and no `head` for the rounds

### Requirement: A launch takes up the branch that its kind and name give

A launch that names a head SHALL take up the branch that its kind and name give where the branch stands at that head, whoever made the branch: the place SHALL be a worktree on that branch at that head, holding the change the branch holds, no branch cut, and the record of a kept branch SHALL go where there is one. The place SHALL run its kind from its first stage as any launch's place does (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A kept branch taken up at its head

- **WHEN** a fix whose branch holds a commit its base lacks is dropped and tidied, and a fix of the same repository and name is launched naming that branch's head
- **THEN** the fake place takes the branch up at that head and cuts no branch, the place's first stage starts, and no record of the kept branch stands (`one-live-place-for-each-repository-kind-and-name`)

#### Scenario: A kept branch taken up again

- **WHEN** a place that took up a kept branch commits on it, is dropped and tidied, and a launch of the same repository, kind and name names the branch's new head
- **THEN** the tidy keeps the branch and records it at its new head, and the launch takes it up at that head (`one-live-place-for-each-repository-kind-and-name`)

#### Scenario: A branch made by git alone

- **WHEN** the engine scenario `a_branch_made_by_git_alone_taken_up_at_its_head` makes `fix/one` by git in a repository with no record of it, and launches a fix named `one` naming that branch's head
- **THEN** the place stands on that branch at that head, and its first stage starts (`one-live-place-for-each-repository-kind-and-name`)

### Requirement: A launch over a branch that stands names its head or is refused

A launch whose branch stands SHALL be refused where it names a head that is not the branch's head now, and where it names none. The refusal SHALL name the branch and its head, and SHALL leave the branch, its record and everything else as they stood (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: No head named

- **WHEN** a fix whose branch holds a commit its base lacks is dropped and tidied, and a fix of the same repository and name is launched naming no head
- **THEN** the launch is refused naming `fix/<name>` and its head, no place, worktree or branch is made, the branch stands at its head, and its record stands (`one-live-place-for-each-repository-kind-and-name`)

#### Scenario: A head the branch no longer holds

- **WHEN** a fix's branch is kept at one commit, a commit is then made on the branch, and a fix of the same repository and name is launched naming the first commit
- **THEN** the launch is refused naming the branch and the head it stands at now, and nothing is made (`one-live-place-for-each-repository-kind-and-name`)

### Requirement: A report that lies outside the place's own folder is refused

A launch SHALL be refused whole, naming the kind, the stage and the path, and SHALL leave nothing made, when a stage of its kind, simple or statechart, delivers `report:<path>` whose path does not lie in the place's own folder: one that does not begin `{{state}}/`, or whose rest is empty, absolute or holds a `..` part. A report lies where no gate reads it (4, 24, 128; `a-steps-report-is-written-where-no-gate-reads`).

#### Scenario: A report inside the place

- **WHEN** a repository's simple kind `notes` has its stage `write` deliver `report:notes.md`, and a launch names `notes`
- **THEN** it is refused naming the kind, the stage `write`, `notes.md` and `{{state}}`, and the fakes record no make and no held state (4, 24)

#### Scenario: A statechart stage's report inside the place

- **WHEN** a statechart kind's stage-template state `main.work` delivers `report:out/notes.md`, and a launch names the kind
- **THEN** it is refused naming the state and `out/notes.md`, and nothing is made (4, 24, 175)

#### Scenario: A report that leaves the place's own folder

- **WHEN** one launch's kind has its stage deliver `report:{{state}}/../notes.md`, and another's `report:{{state}}`
- **THEN** each launch is refused naming its stage and its path, and nothing is made (4, 24, 128)

#### Scenario: A committed report inside the place

- **WHEN** a repository's simple kind has its stage deliver `committed:notes.md`, and a launch names it
- **THEN** the place is made and its stage begins (24)

### Requirement: A launch whose branch's earlier submission cannot be read is refused

Where a place's kind lands and the merge queue cannot be read for the last submission of its branch, flume SHALL refuse the launch with the merge queue's words before anything is made, since an earlier place's landing would be taken for the new one's. A merge queue that holds no submission of the branch, and a launch that no merge queue lands, SHALL refuse nothing for it.

#### Scenario: A name used again while the merge queue cannot be read

- **WHEN** the engine's scenario "launching: a name used again after its place landed" launches a fix whose namesake landed, while the merge queue cannot be read and again once it can, and its work is queued
- **THEN** the first launch is refused with the merge queue's words and makes nothing, and the second place stays live with a submission of its own

### Requirement: A launch makes one place and answers without waiting on an agent

A launch SHALL name a repository, a kind, a name and a base, a brief where a stage asks for one, and may carry a priority and recipients; it SHALL resolve its kind to one declaration, the launch's over the repository's over flume's (19). It SHALL make one place on `<prefix>/<name>` at the base's current revision, record it, ready it, and answer once its first stage is started, waiting on its caller, waiting on readiness or waiting for room, never on an agent (2, 6, 8, 9, 70).

#### Scenario: A fix launched

- **WHEN** a fix is launched on a repository whose fakes bind a merge queue, with a brief
- **THEN** one place is made on `fix/<name>` at the merge queue's base revision, its readiness runs, its code stage's agent is started, and the answer gives the place with the stage started and its agent state unknown (S1, 2, 6, 35)

#### Scenario: A first stage that is manual

- **WHEN** a launch's kind gives its first stage the policy `manual`
- **THEN** the place is made and readied, the stage's agent is started, and the place waits on nobody (47, 130)

#### Scenario: A launch on a full host

- **WHEN** a launch with priority 5 finds the host at its bound
- **THEN** the place is made and readied, its first stage waits for room, and the answer gives its priority and its place in the queue (70)

### Requirement: A head with no branch refuses the launch

A launch that names a head SHALL be refused, with nothing made, where no branch of its kind and name stands. A branch that stands with no record that flume kept it SHALL refuse a launch that names no head (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A branch flume did not keep

- **WHEN** the branch `fix/one` stands in the fake repository with no record of a kept branch, and a fix named `one` is launched naming none
- **THEN** the launch is refused naming the branch and its head, nothing is made, and the branch stands at its head (3; `one-live-place-for-each-repository-kind-and-name`)

#### Scenario: No branch to take up

- **WHEN** a fix named `one` is launched naming a head, and no branch `fix/one` stands
- **THEN** the launch is refused naming the head and the branch, no branch is cut, and nothing is made (`one-live-place-for-each-repository-kind-and-name`)

### Requirement: A launch with an id is one launch

A launch that its caller gave an id SHALL make one place for that id, at whatever moment and however often it is asked. A second ask SHALL make nothing, and SHALL be answered with the place that the id has, or with how it ended, and with each fact of the ask that differs from the first (`every-act-of-flume-is-safe-to-repeat`).

#### Scenario: The place stands

- **WHEN** the engine scenario `a_second_ask_answers_with_the_place_that_stands` launches twice with one id
- **THEN** one place is made, and the second answer names it

#### Scenario: The place ended

- **WHEN** the engine scenario `a_second_ask_answers_with_how_it_ended` asks again after the end
- **THEN** nothing is made, and the answer says how the place ended

#### Scenario: Two asks at once

- **WHEN** the engine scenario `two_asks_with_one_id_make_one_place` asks two times at one moment
- **THEN** one place is made

#### Scenario: An ask that differs

- **WHEN** the engine scenario `an_ask_that_differs_changes_nothing` asks again with another name and brief
- **THEN** the first place stands as it was, and the answer names what differs

### Requirement: A refused launch leaves its id free

A launch refused before its events are committed SHALL leave its id free for the next ask. After any end of its place the id SHALL be spent.

#### Scenario: A refused ask

- **WHEN** the engine scenario `a_refused_ask_leaves_its_id_free` launches with an id, is refused, and launches again with it
- **THEN** the second makes its place

### Requirement: An id is for a drive of this host alone

A launch with an id on an attached drive SHALL be refused, since another host can hold the id, and nothing SHALL be made. An id given before the drive was attached SHALL still be found.

#### Scenario: An attached drive

- **WHEN** the engine scenario `an_id_on_an_attached_drive_is_refused` launches with an id on an attached drive
- **THEN** the launch is refused, and nothing is made

#### Scenario: A drive attached later

- **WHEN** the engine scenario `an_id_is_found_after_its_drive_is_attached` attaches the drive after the launch and asks again
- **THEN** the answer names the first place

### Requirement: A launch with an id is finished by flume host

Where flume host stopped while it made the place of a launch with an id, it SHALL finish that place after its start, or end it refused with why where it cannot. So SHALL it finish a base place's fix, and a place whose first stage was started, whether its launch has an id or none. Any other launch with no id SHALL be undone and ended refused (`a-launch-makes-one-place-whole-or-leaves-nothing`).

#### Scenario: Finished

- **WHEN** the engine scenario `a_launch_with_an_id_is_finished` leaves a launch half made, and settles
- **THEN** the place is whole, made once, and its first stage starts

#### Scenario: Its first stage started

- **WHEN** the engine scenario `a_making_whose_first_stage_started_is_finished` has the store refuse the last write of a launch with no id, whose agent then commits, and settles, once with flume host started again and once without
- **THEN** the place is whole, its branch holds the commit, and no second agent is opened

#### Scenario: One with no id

- **WHEN** the engine scenario `a_launch_that_died` leaves a launch with no id half made, and settles
- **THEN** the store holds it ended `refused`, and no worktree of it stands

### Requirement: A place's folder stands before its first stage

A launch SHALL make the place's own folder before its first stage starts, and SHALL first remove what stands there of a place that was tidied or whose making was cut off, but never where a place stands.

#### Scenario: A folder with files of an earlier place

- **WHEN** the engine scenario `a_launch_clears_what_stands_at_its_folder` launches over such a folder
- **THEN** the new place's folder holds its own files alone

### Requirement: A launch may carry a title

A launch MAY carry a title, which its place SHALL keep as given for as long as the place stands. A title that is blank, holds a line break or another control character, or has more than 200 characters SHALL refuse the launch in words that say which, before anything is made (`flume-lands-a-place-under-its-title-and-its-kinds-type`).

#### Scenario: A title kept over a restart

- **WHEN** the scenario "titles: a place keeps its launch's title" launches a place titled `A settle reads each place once` and another with no title, and reads both with a core built anew over the same stores
- **THEN** the first holds the title as given and the second holds none

#### Scenario: A title that is no line

- **WHEN** the scenario "titles: a title that is no line refuses the launch" launches with a blank title, with one that holds a line break, and with one of 201 characters
- **THEN** each launch is refused in words that name the title and what is wrong with it, and no place, branch or record is made

### Requirement: A launch may name rules

A launch MAY name up to 100 rules that its work must keep, in an order, each as `<name>@<version>`. Its place SHALL keep them as given for as long as it stands, and nothing after the launch SHALL change them (`a-plan-and-a-brief-name-each-rule-that-their-work-must-keep`, `a-launch-fixes-what-its-place-runs`). Flume SHALL take them from the launch alone and never from the brief's words.

#### Scenario: Rules kept over a restart

- **WHEN** the engine scenario "piece rules: a place keeps its launch's rules" launches a place with the rules `b-rule@2` and `a-rule@1` and a brief that names `c-rule@3`, and reads it with a core built anew over the same stores
- **THEN** the place holds `b-rule@2` and `a-rule@1`, in that order, and no other

#### Scenario: A launch's id again with other rules

- **WHEN** the engine scenario "piece rules: a launch's id with other rules is told so" repeats a launch by its id with its rules in another order, while its place stands
- **THEN** the answer is the place that stands, with its own rules, and names `rules` among the fields that differ

### Requirement: A launch whose rules cannot stand is refused

A launch SHALL be refused before anything is made, in words that name the rule, where a rule is not one name, one `@` and one version, each of 1 to 200 letters, digits, `-`, `_`, `.`, `:` and `/` that starts with a letter or a digit, where two of its rules have one name, or where it names more than 100.

#### Scenario: A rule that is none

- **WHEN** the engine scenario "piece rules: a rule that is none refuses the launch" launches with `a-rule`, `a-rule@`, `--help@1`, `a rule@1`, and then `a-rule@1` with `a-rule@2`
- **THEN** each launch is refused naming the rule and what is wrong with it, and no place, branch or record is made

#### Scenario: A rule that holds a start's secret

- **WHEN** the engine scenario "piece rules: a rule that holds a start's secret refuses the launch" launches with a rule whose version is the secret of an agent's start
- **THEN** the launch is refused as one whose brief holds it is, its words do not repeat the secret, and nothing is made

### Requirement: A launch whose stage cannot propose makes nothing

A launch SHALL be refused, naming the kind and the stage, and SHALL leave nothing made, where a stage proposes and the repository binds no claims profile or one flume does not hold, where the claims profile does not serve the repository, or where a stage that proposes repeats (`flume-refuses-a-launch-that-asks-for-more-than-it-runs`).

#### Scenario: No claims profile

- **WHEN** a repository whose `[profiles]` table names no claims profile launches a kind whose stage `draft` delivers claims
- **THEN** the launch is refused naming the kind, draft and that the repository binds no claims profile for it to propose through, and the fakes record no make and no held state

#### Scenario: An origin the claims profile refuses

- **WHEN** the fake claim store refuses the repository with "boom finds no repository for this folder"
- **THEN** the launch is refused naming the kind, draft and those words, and nothing is made

#### Scenario: A repeating stage that proposes

- **WHEN** a kind's stage `build` repeats per task group and delivers claims
- **THEN** the launch is refused naming the kind, build, and that flume runs no repeating stage that proposes, and nothing is made

### Requirement: A launch of a kind that reads a change needs a change profile

A launch of a kind with a stage that delivers a change, its tasks ticked or its archive SHALL be refused where the repository binds no change profile. The refusal SHALL name the kind and the repository, and nothing SHALL be made.

#### Scenario: A repository that binds no change profile

- **WHEN** `change` is launched in a repository whose `[profiles]` table names a merge queue and no change profile
- **THEN** the launch is refused, saying that the kind reads a change and that the repository binds no change profile, and no place is made
