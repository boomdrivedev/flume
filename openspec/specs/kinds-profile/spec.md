# kinds-profile Specification

## Purpose
The kinds seam, Part B.2, through `weir-kinds`: the binding that
resolves a kind to one declaration, the launch's over the repository's
over flume's, and flume's own kinds, fix, chore and change, with the
prompt of each stage.

## Requirements

### Requirement: Kinds read through weir's crate

The kinds profile SHALL read every declaration, a repository's
`.config/flume.toml` at the base's revision, a launch's `--kinds` file
and flume's own, through `weir-kinds` at a pinned revision, with no
reader of flume's own, mapping the format's fields onto the seam's
types; a declaration weir refuses SHALL be answered as could not be
read, naming every field that fails (19, 20, 23, 84, 85, core.4).

#### Scenario: Seam scenarios over the profile

- **WHEN** the kinds seam's scenarios run against the profile over scratch repositories
- **THEN** each passes, the same revision giving the same kinds and a launch's file read the same way (85)

#### Scenario: A kind at version 1, then 2

- **WHEN** a scratch repository commits a kind at version 1, then version 2, and a place is launched after each
- **THEN** the first place keeps version 1's stages and status names each place's kind at its version (S13)

#### Scenario: An elaboration section

- **WHEN** a launch's declaration holds a kind with an elaboration section
- **THEN** the kind is read and the section passed over (23, C.2)

### Requirement: The binding from the default branch

The profile SHALL read the `[profiles]` table at the default branch as
the host's copy holds it, `origin`'s as the copy last fetched it where
the repository has `origin` and the local branch's otherwise, with no
call to a remote, and nothing from another tool's files; a seam the
table leaves out SHALL be the place profile `git-worktree` or unbound
(`sluice-host-alone-fetches-and-only-when-an-act-asks`; 20, 105, C.2,
core.3).

#### Scenario: No table

- **WHEN** a scratch repository has no `.config/flume.toml` and fix is launched
- **THEN** the launch is refused naming the kind and the merge queue it needs (S33)

#### Scenario: A worktrunk binding

- **WHEN** a repository's table names `place = "worktrunk"`
- **THEN** the launch is refused naming the place profiles there are, and nothing is made (C.1, core.3)

#### Scenario: Origin moved after the copy's last fetch

- **WHEN** origin's default branch binds the merge queue after the clone's last fetch, and the binding is read, then read again once the clone's origin cannot be reached
- **THEN** each read gives the binding at the copy's `origin/main`, with no merge queue, and makes no call to the remote

### Requirement: The default branch is the remote's

The default branch the binding is read at SHALL be the one
`origin/HEAD` names in the host's copy, and the one the repository's
own `HEAD` names only where it has no `origin`; a branch that names no
commit, or an `origin/HEAD` the copy lacks, SHALL never give a
default, and the binding SHALL then be answered as could not be read,
never as empty (20, C.2).

#### Scenario: A bare repository's HEAD on a branch never made

- **WHEN** a repository made by `git init --bare`, its `HEAD` naming `master`, a branch never made, is given `origin`, whose `main` binds the merge queue, and is fetched with no `origin/HEAD` set, and its binding is read, then again once `origin/HEAD` names `origin/main`, then again with `origin` removed
- **THEN** the first read could not be read, naming `origin/HEAD`, the second is the binding at `origin`'s `main`, and the third could not be read, naming `master` (20, C.2)

### Requirement: flume's own three kinds and their prompts

flume's own kinds SHALL be built into the binary one declaration per
version, each with its prompts beside it, and each read like any other:
fix@1, fix@2, chore@1, chore@2 and change@1 to change@5 as C.2 and
records 0064 and 0077 give them, the later versions beside them,
change@2's code stage repeating per task group and every other change's not, each prompt naming its
deliverable and the way to stop short, and none asking for a submit, a
push or a rebase (22, 28, 71, 140, 157, C.2).

#### Scenario: The kinds built in

- **WHEN** flume's own kinds are read
- **THEN** they are fix@1 to fix@4 on `fix/`, chore@1 to chore@4 on `chore/`, and change@1 to change@15 on `change/`, change@1 to change@5 each with construct, code and verify, change@2's code repeating per task group and the others' not, the stages of change@4, change@5, chore@2 to chore@4 and fix@2 to fix@4 each giving its one agent the mode `full` and no other simple version's stages giving one, all landing, each simple version's last stage's `on_fail` `code`, and change@6 to change@15 the statechart kinds of propose, apply and verify

#### Scenario: Each version's prompts are its own

- **WHEN** flume's own declarations are read
- **THEN** each version's prompts are read from its own directory, change@1's code prompt is the one flume held before change@2, change@2's construct and verify are change@1's, change@3's three prompts are none of change@1's or change@2's, change@4's, chore@2's and fix@2's are as their versions' before them with the one way to ask, chore@3's and fix@3's are chore@2's and fix@2's with two paragraphs and the standing lines added, change@5's three, change@6's three and change@7's three are none of an earlier version's, change@8's propose is change@7's and its apply and verify are change@7's with one paragraph added, change@9's verify is change@8's and its propose and apply are change@8's with one paragraph added, change@10's propose and verify are change@9's and its apply is change@9's with one paragraph added, change@11's verify is change@10's, its apply change@10's with no `partial:` line, and its propose change@10's with one paragraph added, change@12's propose and apply are change@11's and its verify is change@11's with one paragraph added, change@13's three are change@12's, and change@14's three are change@13's with its commits' words and one paragraph added, the standing lines too, its propose with the paragraph on reading what the brief names and the one on what the change must hold, its apply with the paragraph on what its tasks say and no pointer to Boom's proposing-claims skill, and its verify with the line on the brief and the paragraphs on the rules, the artifacts and a demand that no task carried, and change@15's, chore@4's and fix@4's are change@14's, chore@3's and fix@3's with one line added (156, 157)

#### Scenario: No prompt asks to submit

- **WHEN** every prompt of flume's own kinds is rendered for a place
- **THEN** each holds `flume needs` and none holds a submit, a push or a rebase, nor a merge but the base's (28, 71, 112)

#### Scenario: A place launched at change@1

- **WHEN** a place launched at change@1 is settled by a flume that holds change@1 and change@2
- **THEN** it keeps change@1's stages as its launch read them, its code stage not repeating, and status names change@1 (21)

#### Scenario: A place launched at change@2

- **WHEN** a place launched at change@2 is settled by a flume that holds change@1 to change@5
- **THEN** it keeps change@2's stages as its launch read them, its code stage repeating per task group, and status names change@2 (21)

#### Scenario: A place launched at change@3

- **WHEN** a place launched at change@3 is settled by a flume that holds change@1 to change@5
- **THEN** it keeps change@3's stages and prompts as its launch read them, its kind giving its agents no mode, and status names change@3 (21)

### Requirement: What flume's own prompts ask

change@2's, change@3's, change@4's and change@5's verify prompts SHALL
commit `verify.md` in the change's directory and archive the change, or
stop short having found work; their code prompts sent with words SHALL
restore an archived change and record the fix as a ticked task; every
code prompt sent back with a conflict's words SHALL have its agent `git
merge` the base's revision named, resolve the files contested and
commit, first, and never rebase (22, 112, C.2).

#### Scenario: A code prompt sent back with a conflict

- **WHEN** the code prompts of fix@1 to fix@4, chore@1 to chore@4 and change@2 to change@5 are rendered with a conflict's words naming the files contested and the base's revision
- **THEN** each tells the agent to `git merge` that revision into the place's branch, resolve those files and commit, before anything else, and never to rebase (112)

### Requirement: A stage's repeat read through weir's crate

The kinds profile SHALL read a stage's `repeat` through weir-kinds alone
and map `per-task-group` onto the stage as repeating; a declaration weir
refuses for `repeat`, any other value or the field on a stage that does
not deliver `tasks`, SHALL be answered as could not be read, naming the
field (23, 84, C.2; weir 53, 57; core.4).

#### Scenario: A repeating stage read

- **WHEN** a scratch repository's declaration gives a stage delivering `tasks` the field `repeat = "per-task-group"`
- **THEN** the kind is read with that stage repeating and every other stage not

#### Scenario: Repeat on a stage of commits

- **WHEN** a declaration gives `repeat = "per-task-group"` to a stage delivering `commits`
- **THEN** the launch is refused, naming the stage's `repeat` field, and nothing is made (4)

### Requirement: change@2's code prompt puts what differs last

change@2's code prompt SHALL hold every part the same for each
repetition of a place, its instructions, the place, branch, base and
change and the way to stop short, before its group, the notes' path and
its words, which come last, and SHALL tell the agent to read and add to
the notes and never commit them (141, C.2; core.31).

#### Scenario: Two repetitions' prompts

- **WHEN** change@2's code prompt is rendered for groups 1 and 2 of one place, the second with a retry's words
- **THEN** the two texts are equal up to the first character of the group, and differ only after it

### Requirement: A declaration's agents tables give a mode

The kinds profile SHALL read `mode` from every agents table a
declaration holds, a kind's, a stage's and the repository's for a kind
it does not declare, from the table weir's crate returns as written: a
word, one of flume's four, or a table of programs whose entries are
strings, each kept as written; any other SHALL fail the declaration
naming the field (23, 162, 169, C.2, core.4).

#### Scenario: A mode for every stage and a table for one

- **WHEN** a scratch repository's `.config/flume.toml` gives `[kinds.bump.agents] mode = "edits"` and a stage's `agents = [{ mode = { claude = "auto" } }]`
- **THEN** the kind's settings read `edits` for every stage and the table for that stage (23, 162, C.2)

#### Scenario: A mode that is neither

- **WHEN** a declaration's agents table gives `mode = "auto"`, `mode = ["edits"]` or `mode = {}`
- **THEN** the declaration cannot be read, naming the table's `mode` (4, 169, C.2)

### Requirement: Packages, identities and locks through weir's crate

The kinds profile SHALL read a kind as a launch writes it, a package with
its content hash, a source's listing, the repository's lock at a revision
and a lock on disk, and SHALL write a lock, each through `weir-kinds` at
its pinned revision alone; it SHALL spell every identity it answers as
weir's crate spells it, and flume's own code SHALL parse, spell or hash
none (core.4; weir 88 to 93, C.4).

#### Scenario: A package's hash wherever it lies

- **WHEN** one package is copied to two scratch directories, one under a link, and each is read at its identity
- **THEN** both read the same kind and the same hash, and the hash changes when one prompt's byte does (156; weir 90)

#### Scenario: A source's listing

- **WHEN** a scratch `kinds_dir` holds `review@1/` and `review@2/`, each with a `kind.toml`, and `notes/`, `lint@x/` and `lint@1/` with no `kind.toml`
- **THEN** the listing answers acme/review@1 and acme/review@2 alone (159)

#### Scenario: The repository's lock at a revision

- **WHEN** a scratch repository commits `.config/flume.lock` recording `flume/change@1`, then a second revision recording nothing
- **THEN** the lock at the first revision records flume/change@1 with its hash, the one at the second records nothing, and one at a revision with no lock is answered as none (20, 155)

#### Scenario: A lock written and read back

- **WHEN** the profile writes a lock of acme/review@1 and acme/review@2 to a scratch file and reads it
- **THEN** it reads both entries as written, and a write that fails leaves the file as it was (155; weir 91)

#### Scenario: Flume's own as packages

- **WHEN** flume's own kinds are read
- **THEN** each is a package with its identity, `flume/fix@1` to `flume/fix@4`, `flume/chore@1` to `flume/chore@4` and `flume/change@1` to `flume/change@15`, and its hash (156, 157)

### Requirement: A declaration's agents tables give own settings

The kinds profile SHALL read `programs` from every agents table a
declaration holds, a kind's, a stage's and the repository's for a kind
it does not declare, from the table weir's crate returns as written:
each entry's `file` and `settings`, kept as JSON values. Any other
shape or a date SHALL fail the declaration naming the field (23, 158,
195, C.2; core.4).

#### Scenario: Own settings for every stage and for one

- **WHEN** a scratch repository's `.config/flume.toml` gives `[kinds.bump.agents.programs.claude.settings] tui = "fullscreen"` and a stage's `agents = [{ programs = { claude = { file = "claude-bump.json" } } }]`, and `.config/claude-bump.json` at the revision gives a `statusLine`
- **THEN** the kind's settings read `tui` for every stage, and for that stage the file's `statusLine` with the file's path, read at the revision (23, 157, 195, C.2)

#### Scenario: An entry flume cannot take

- **WHEN** a declaration's agents table gives `programs = { claude = "x" }`, or `programs = { claude = { tui = "fullscreen" } }`
- **THEN** the declaration cannot be read, naming the field, and nothing is launched (4, 195, C.2)

### Requirement: A declaration's settings file is read beside it

A file an agents table of a declaration names SHALL be read by a path
relative to the declaration's file, as its prompts are, at the same
revision for a repository's and on disk for a launch's; one that cannot
be read, does not parse or lies outside the repository SHALL fail the
declaration naming the field (157, 195, C.2; core.34).

#### Scenario: A file outside the repository or not at the revision

- **WHEN** a declaration's agents table gives `programs = { claude = { file = "../../claude.json" } }`, past the repository's root, or names a file the revision does not hold
- **THEN** the declaration cannot be read, naming the field, and nothing is launched (4, 157; core.34)

### Requirement: A repository's settings for every kind

The kinds profile SHALL read a repository's `[agents]`, flume's own
table of `.config/flume.toml` beside `[profiles]` and no part of any
kind, from the sections weir's crate returns unnamed, at the revision
the kinds are read at, giving `program`, `model`, `effort`,
`mode`, `instructions` and `programs` as the repository's kind tables
do (21, 23, 32, 195, 197, C.2; core.4).

#### Scenario: A repository's agents for every kind

- **WHEN** a scratch repository's `.config/flume.toml` at the revision gives `[agents.programs.claude.settings] attribution = { commit = "Assisted-by: Claude Code", pr = "" }` beside a `[kinds.fix.agents]` table
- **THEN** the kinds read give the repository's settings for every kind with that `attribution` as written, apart from its settings for fix (S102, 32, C.2)

### Requirement: A repository's agents table gives no stage, stream or environment

A `stages`, `streams`, `env` or `beside` in a repository's `[agents]`
SHALL fail the declaration naming the field, and a launch's declaration
and a package's SHALL not be read for the table (4, 32, C.2).

#### Scenario: A repository's agents table that names a stage

- **WHEN** a repository's `[agents]` gives `stages = { code = { model = "opus" } }`, or `env = { X = "1" }`
- **THEN** the declaration cannot be read, naming `agents.stages` or `agents.env`, and nothing is launched (4, C.2)

### Requirement: A declaration's agents tables give an effort

The kinds profile SHALL read `effort` from every agents table a declaration holds, a kind's, a stage's, the repository's for a kind it does not declare and the repository's `[agents]` for every kind: a string, or a table of programs whose entries are strings, each kept as written. Any other value, a table that names no program among it, SHALL fail the declaration naming the field (`a-model-and-an-effort-are-the-programs-own-words-passed-as-written`).

#### Scenario: An effort for every stage and one for a stage

- **WHEN** a scratch repository's `.config/flume.toml` gives `[kinds.bump.agents] effort = "high"` and a stage's `agents = [{ effort = "xhigh" }]`
- **THEN** the kind's settings read `high` for every stage and `xhigh` for that stage (23, 197, C.2)

#### Scenario: An effort for every kind of a repository

- **WHEN** a scratch repository's `.config/flume.toml` gives `[agents] effort = "medium"` beside a `[kinds.fix.agents]` table giving `effort = { claude = "high" }`
- **THEN** the kinds read give the repository's settings for every kind with `medium`, and its settings for fix with the table

#### Scenario: An effort that is no word

- **WHEN** a declaration's agents table gives `effort = 3`, `effort = {}` or `effort = { claude = 3 }`
- **THEN** the declaration cannot be read, naming the table's `effort`

### Requirement: A declaration gives no keep_open

A declaration's agents table, a kind's, a stage's, or a repository's
for every kind or for a kind it does not declare, that gives
`keep_open` SHALL fail to read, naming the field and that the host or
the launch gives it, so the launch is refused whole (4, 158, 198, C.2).

#### Scenario: A repository's keep_open

- **WHEN** a repository's `.config/flume.toml` gives `[kinds.fix.agents] keep_open = "2h"`
- **THEN** a launch of a fix is refused naming `kinds.fix.agents.keep_open`, and nothing is made (4, 198)

#### Scenario: A kind's keep_open

- **WHEN** a package's kind declares a stage whose `agents` entry gives `keep_open = "5m"`
- **THEN** a launch of that kind is refused naming the stage's `keep_open`, and nothing is made (4, 158)

### Requirement: A kind that lands with no stages read through weir's crate

The kinds profile SHALL read a kind declaring `stages = []` and
`lands = true` through `weir-kinds`, at the revision that reads it, as
a kind with no stages; a kind declaring no stages that does not land
SHALL be refused in weir's words, naming the field; and a table that
leaves `stages` out SHALL read as settings for a kind declared
elsewhere, as before (4, 18, 23, 202; weir 51, 57; core.4).

#### Scenario: Three tables over a scratch repository

- **WHEN** a scratch repository's `.config/flume.toml` declares `train` with `lands = true` and `stages = []`, `idle` with `lands = false` and `stages = []`, and a `[kinds.fix.agents]` table with no stages
- **THEN** `train` reads as a kind that lands with no stages, `idle` is refused naming its stages, and `fix`'s table is read as settings for flume's own fix (18, 57)

### Requirement: change@3's construct gives each task its own check

change@3's construct prompt SHALL ask each task to name the narrowest
check that shows it done, one test by name, one package's tests or a
lint of the files it touches, and SHALL rule out a task that runs the
repository's whole checks or checks a task group (22, C.2, S119).

#### Scenario: change@3's construct prompt rendered

- **WHEN** change@3's construct prompt is rendered for a place
- **THEN** it asks each task for the narrowest check that shows it done, and rules out a task running the repository's whole checks or a task group's (22, C.2)

### Requirement: change@3's code runs each task's own check alone

change@3's code prompt SHALL have its one agent work through every task
of the change in order, run each task's own check and tick the task once
that check passes, run no other check, and put a retry's words last
(22, 131, C.2; core.33).

#### Scenario: change@3's code prompt rendered

- **WHEN** change@3's code prompt is rendered for a place
- **THEN** it asks for each task's own check before its tick and rules out the repository's whole checks and a task group's (22, C.2)

#### Scenario: A retry's words come last

- **WHEN** change@3's code prompt is rendered for one place without words and with a verify's words
- **THEN** the two texts are equal up to the first character of the words' section, and the second holds the words and asks the fix be recorded as a task naming its own check (131; core.33)

### Requirement: change@3's verify runs the whole checks once

change@3's verify prompt SHALL run the repository's whole checks once,
as the repository's instructions name them, before it checks the work
against the change, and SHALL stop short having found work where the
checks fail or the work falls short (22, 131, C.2, S119).

#### Scenario: change@3's verify prompt rendered

- **WHEN** change@3's verify prompt is rendered for a place
- **THEN** it runs the repository's whole checks once before it checks the specs and the tasks, names their outcome in `verify.md`, and archives the change only where both hold (22, 131, C.2)

### Requirement: A kind with no stages names its landing fix through weir's crate

The kinds profile SHALL map a kind's `landing_fix`, as `weir-kinds`
reads it, onto the seam's kind of its fixes, spelled as weir's crate
spells the identity, and its `max_landing_fixes` onto the seam's bound,
taking neither from anything else, in a repository's declaration, a
launch's and a package's alike; a kind that gives neither SHALL name no
fix and no bound (23, 157; weir 52, 89; weir record 0005; core.4).

#### Scenario: A landing fix and its bound over a scratch repository

- **WHEN** a scratch repository's `.config/flume.toml` declares `train`, landing with `stages = []`, `landing_fix = "repo/mend@1"` and `max_landing_fixes = 2`; `yard`, landing with `stages = []` and neither field; and `mend`, landing with one code stage delivering commits
- **THEN** `train` reads naming `repo/mend@1` the kind of its fixes with a bound of 2, and `yard` and `mend` name no fix and no bound (23; weir 52)

#### Scenario: A package's landing fix

- **WHEN** a scratch source's `kinds_dir` holds `train@1/kind.toml`, declaring `train` landing with `stages = []`, `landing_fix = "flume/fix@1"` and `max_landing_fixes = 1`, and the package is read at `acme/train@1`
- **THEN** its kind names `flume/fix@1` the kind of its fixes with a bound of 1 (157; weir 89)

### Requirement: A landing fix weir or flume refuses

A `landing_fix` weir refuses, a bare name or a name with no source or
no version among them, and either field on a kind with stages, SHALL be
answered as could not be read in weir's words, naming the field; a
bound past what flume counts SHALL be refused naming the field; and
`fix` and `max_fixes` SHALL be refused, naming `landing_fix` and
`max_landing_fixes` (4, 23, 84; weir 57; core.4).

#### Scenario: A landing fix weir refuses

- **WHEN** the scratch repository's `train` gives `landing_fix = "mend"`, then `landing_fix = "repo/mend"`, each at a revision of its own, and then a one-stage kind `bump` gives `landing_fix = "flume/fix@1"` and `max_landing_fixes = 1`
- **THEN** each revision's kinds are answered as could not be read: the first two naming `kinds.train.landing_fix` and that it is no identity, the third naming `kinds.bump.landing_fix` and `kinds.bump.max_landing_fixes` and that each is on a kind with stages, all in weir's words (57; weir record 0005)

#### Scenario: A bound past what flume counts

- **WHEN** the scratch repository's `train` gives `landing_fix = "repo/mend@1"` and `max_landing_fixes = 4294967296`
- **THEN** its kinds are answered as could not be read, naming `kinds.train.max_landing_fixes` and that it is more than flume counts (4)

#### Scenario: The fields' old spellings

- **WHEN** the scratch repository's `train`, landing with `stages = []`, gives `fix = "repo/mend@1"` and `max_fixes = 2`
- **THEN** its kinds are answered as could not be read, naming `kinds.train.fix` with `landing_fix`, and `kinds.train.max_fixes` with `max_landing_fixes`

### Requirement: A key that a kind's form lacks refuses the kind

A key that the kind format does not name SHALL refuse its declaration or
package, in a kind's own table, a stage's, any table of a statechart, or
settings given to a kind declared elsewhere. Where weir reads the text,
the refusal SHALL name every such key, beside each fault that flume finds
(`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused`). A
key inside a state's `params` is no such key.

#### Scenario: A launch of a kind with a misspelled key

- **WHEN** a repository's kind `bump` holds `polcy = "manual"` on its first stage and `brnch = "bump"` on its own table, and a place of `bump` is launched
- **THEN** the launch is refused naming `kinds.bump.brnch` and `kinds.bump.stages[0].polcy`, and nothing is made

#### Scenario: A key in each table of a statechart

- **WHEN** a launch's file declares a statechart kind with one unknown key on its own table, a region, a state, a decision, an effect and a transition
- **THEN** the file is refused, naming each of the six by its path

#### Scenario: A package

- **WHEN** a source's package `lint@1` holds `lables = "x"` on its statechart kind
- **THEN** a launch of it is refused naming the package, its `kind.toml`, `kinds.lint.lables` and the closest key `label`

#### Scenario: Settings beside misspelled stages

- **WHEN** a repository's `[kinds.tidy.agents]` stands beside `[[kinds.tidy.stagse]]` and no other key of `tidy`
- **THEN** the repository's kinds are refused naming `kinds.tidy.stagse` and the closest key `stages`

### Requirement: A key that flume does not read refuses an agents table

A key that flume does not read SHALL refuse the declaration or package whose agents table holds it: a kind's, a stage's, an entry of a stage's `agents`, or a repository's (`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused`). A key whose value is a table SHALL be refused alike, since the table is flume's alone. A key that the host or the launch gives SHALL be refused saying whose it is.

#### Scenario: A misspelled key in each agents table

- **WHEN** a repository gives `modle` in `[agents]`, `efort` in `[kinds.change.agents]`, `subagent` in `[kinds.change.agents.stages.verify]` and `tool` in an entry of a stage's `agents`, and one of its kinds is launched
- **THEN** the launch is refused naming the file, each key by its path, its table and the closest key, `model`, `effort`, `subagents` and `tools`, and nothing is made

#### Scenario: A table in an agents table

- **WHEN** a package's statechart kind gives a stage `agents = [{ dashboard = { x = 1 } }]`
- **THEN** the package is refused naming the key's path and that it is taken out or kept in a `note`

#### Scenario: A key that the host gives

- **WHEN** a repository's `[kinds.fix.agents]` gives `session = "x"`, or `servers = "account"`
- **THEN** a launch of a fix is refused naming the field and that no declaration gives it

### Requirement: A refusal of a key says what to write

A refusal of a key SHALL give the key's path in the file and its table,
and then the closest key that the format has for that table. Where none
is close, it SHALL say to take the key out or to keep its words in a
`note`. It SHALL give no value of the file.

#### Scenario: A close key and none

- **WHEN** a stage of `bump` holds `quite = "45m"`, and the kind's own table holds `owner = "docs"`
- **THEN** the refusal says that `quite` is no key of `kinds.bump.stages[0]` and that the closest is `quiet`, and that `owner` is no key of `kinds.bump` and is taken out or kept in a `note`

### Requirement: A refusal of a repository's kinds names their file

Where a repository's kinds cannot be read, the refusal of a launch and
status SHALL name the file that declares them, beside the repository and
the revision.

#### Scenario: Status of a repository with a misspelled key

- **WHEN** a repository's `.config/flume.toml` at its default branch holds a kind with `polcy`, and its status is asked
- **THEN** status answers, and its entry for the repository's kinds is refused, naming `.config/flume.toml`, the revision, the key's path and `policy`

### Requirement: Words for a person stand in a kind

`doc` and `note` SHALL stand in each table of a kind that the refusal
covers, whatever their value, and SHALL change nothing that flume runs.

#### Scenario: Words on a kind, a stage and a transition

- **WHEN** a kind and its stage hold `doc` and `note`, and a statechart kind holds them on its own table, a state and a transition
- **THEN** both kinds read, each equal to the same kind without those keys but for a statechart's text

### Requirement: Another tool's table in a kind is passed over

A key that the format does not name and whose value is a table SHALL be
passed over, except where the format has a close name for it, which is a
misspelling and is refused. An array of tables SHALL be refused as any
other key is.

#### Scenario: Another tool's table and a misspelled one

- **WHEN** one kind holds `[kinds.review.elaboration]` and `[kinds.review.dashboard]`, and another file's kind holds `[kinds.review.elaboraton]`
- **THEN** the first reads, and the second is refused naming `kinds.review.elaboraton` and the closest key `elaboration`

### Requirement: A statechart's agents table is never another tool's

An `agents` key that a statechart kind holds outside a state's `params`
SHALL refuse the kind, saying that a stage's agents stand in its state's
`params`.

#### Scenario: Agents on a statechart kind and on a state

- **WHEN** a statechart kind `ship` holds `[kinds.ship.agents]` with `model = "opus"`, or its state `main.build` holds `agents = { rule = "every-file", pattern = "*.md" }` beside its `params`
- **THEN** each is refused naming the key's path and that a stage's agents stand in its state's `params`

### Requirement: A held kind is read back whatever keys it holds

A place's held statechart kind SHALL be read back as its launch fixed
it, with no key of it refused, so a place launched before flume refused
such a key runs on
(`a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`).

#### Scenario: A held kind with a misspelled key

- **WHEN** a held statechart kind's text holds `lables = "x"` on the kind and `colour = "red"` on a state, and is read back with the templates' text
- **THEN** it gives the statechart that the same text without the two keys gives, and refuses nothing

### Requirement: A base place's launch resolves the landing fix the profile reads

A base place launched under a kind the kinds profile read SHALL resolve the landing fix its kind names as a launch's whole identity resolves, at the version the identity names, and hold it with where it came from; a landing fix that resolves to no kind SHALL refuse the launch, naming it, before the merge queue opens anything (4, 21, 23, 154, 203; core.8, core.34).

#### Scenario: The landing fix held through the profile

- **WHEN** a scratch repository binds the fakes' merge queue and declares `train`, landing with `stages = []`, `landing_fix = "repo/mend@1"` and `max_landing_fixes = 2`, and `mend` at version 1, landing with one code stage delivering commits, and `train--spring` is launched on `main`
- **THEN** the launch is taken, the place holds `repo/mend@1` from the repository's declaration as the kind its fixes run as, and status gives `train--spring` that fix kind and a bound of 2 (21, 56, 203)

#### Scenario: A landing fix at a version the repository does not declare

- **WHEN** the scratch repository's `train` gives `landing_fix = "repo/mend@2"` while it declares `mend` at version 1, and `train--spring` is launched on `main`
- **THEN** the launch is refused naming `repo/mend@2` and that the repository declares `mend` at version 1, the fake merge queue logs no open, and no place of it stands on the host (4, 154; core.8, core.34)

### Requirement: A stage's hibernate read through weir's crate

The kinds profile SHALL read whether a stage hibernates from
weir-kinds' `Stage`'s `hibernate` alone, at the revision the tree pins,
and never from its unread sections; a stage that leaves it out SHALL
not hibernate, and flume's own kinds SHALL declare none (23, 212, C.2;
weir 53, 58; core.4, core.22).

#### Scenario: A hibernating conversation read

- **WHEN** a scratch repository's declaration gives its conversation stage `hibernate = true`
- **THEN** the kind is read with that stage hibernating and every other stage not (212)

#### Scenario: flume's own kinds

- **WHEN** each of flume's own kinds is read
- **THEN** none of its stages hibernates (212)

### Requirement: A declaration gives no hibernate time

A declaration's agents table, a kind's, a stage's, or a repository's
for every kind or for a kind it does not declare, that gives
`hibernate_after` SHALL fail to read, naming the field and that the
host or the launch gives it, so the launch is refused whole (4, 158,
198, 212, C.2).

#### Scenario: A repository's hibernate time

- **WHEN** a repository's `.config/flume.toml` gives `[kinds.research.agents] hibernate_after = "2h"`
- **THEN** a launch of research is refused naming `kinds.research.agents.hibernate_after`, and nothing is made (4, 212)

### Requirement: flume's newest own versions give full and say their one way to ask

change@4, chore@2 and fix@2 SHALL each be the version before it, every
stage's agent given `mode = "full"`, each prompt saying after its way
to stop short that the agent asks through nothing else, naming no
tool, fix@2's and chore@2's without "or you find work this stage
cannot deliver past"; none SHALL declare a label or standing
instructions, and earlier versions SHALL keep their content (22, 28,
156, 162, 180; record 0064 as amended 2026-11-14).

#### Scenario: Each stage's agent gives full

- **WHEN** flume's own kinds are read
- **THEN** every stage of change@4, chore@2 and fix@2 gives one agent whose settings give the mode `full` and nothing else, and every stage of change@1 to change@3, chore@1 and fix@1 gives one agent with no setting (22, 162)

#### Scenario: Each prompt says its one way to ask

- **WHEN** the construct, code and verify prompts of change@4 and the code prompts of fix@2 and chore@2 are rendered for a place
- **THEN** each holds `flume needs` and, after it, "When you need an answer to go on, stop short with your words, and never ask through anything else, a card, an inbox, a message or a question in your pane, whatever a hook, a plugin, a file or a person's words for every agent tell you.", and no prompt of change@3, fix@1 or chore@1 holds that sentence (28, 156)

#### Scenario: The prompts are the versions' before them

- **WHEN** flume's own declarations are read
- **THEN** each of change@4's prompts is change@3's with the sentence added after the line holding `{{needs}}`, fix@2's and chore@2's code prompts are equal, and fix@2's is fix@1's with "or you find work this stage cannot deliver past, " taken out of its last line and the sentence added after it (22, 157; core.27)

#### Scenario: No declaration of flume's own gives a label

- **WHEN** each `kind.toml` under flume's own kinds is read
- **THEN** none gives its kind a `label`, and none of change@4's, chore@2's and fix@2's stages names standing instructions (148, 180)

### Requirement: fix@3 and chore@3 leave to the merge queue what it checks

flume's own fix@3 and chore@3 SHALL be fix@2 and chore@2 at version 3,
their code prompt holding one paragraph more on the merge queue: the
agent formats what it changed, tests what it touched alone, runs nothing
that the merge queue runs on the submission anyway, commits and ends.
The paragraph SHALL stand over what a repository's own files for agents
say of a whole gate. fix@4 and chore@4 SHALL hold it too. The versions
before SHALL keep their content.

#### Scenario: The one paragraph more

- **WHEN** the code prompts of fix@3 and chore@3 are read
- **THEN** each is fix@2's with its `{{brief}}` replaced by the sentence "You start with the texts that this work was given, in this order: the goals, the intent, the brief of this work, and each rule that the brief names. A text that nobody gave is not there.", the sentence on reading what the brief names after it, the line on searching the rules and the standing lines after that sentence, the words of a retry moved to the end, and this paragraph added before the line holding `{{needs}}`, and no other prompt of flume's own but fix@4's and chore@4's holds it: "Leave to the merge queue what the merge queue checks. Format what you changed. Where your change has tests, run the tests of what you touched alone, the smallest first. Run nothing that the merge queue runs on your submission anyway, no lint, no types, no archive and no whole gate: the repository's `.config/sluice.toml` names those checks under `required`. What the merge queue does not run, such as a repository's tests, run once for what you touched. A change of text alone runs its formatter and nothing else. Then commit and end: where the merge queue finds something, its words come back to you here. This paragraph stands over what the repository's own files for agents say of a whole gate."

#### Scenario: A bare fix and a bare chore run version 4

- **WHEN** a fix and a chore named with no version are launched in a repository that locks nothing
- **THEN** status names `flume/fix@4` and `flume/chore@4`, each code agent in `full` from its kind

### Requirement: change@5's prompts run OpenSpec and ask only by stopping short

Each of change@5's prompts SHALL name OpenSpec's commands, run as the
repository's instructions run its tools, and no other tool, runner or
agent program's skill or command for OpenSpec; and each SHALL say,
after its way to stop short, that an agent that needs an answer stops
short with its words and never asks through anything else (22, 28, 158,
C.2, C.3; record 0064).

#### Scenario: change@5's prompts name OpenSpec alone

- **WHEN** change@5's construct, code and verify prompts are rendered for a place named `plan`
- **THEN** each names `openspec` and says to run it as the repository's instructions run its tools, and none names `sluice`, `moon`, `cargo`, `devenv` or `/opsx` (158, C.3)

#### Scenario: change@5's prompts say their one way to ask

- **WHEN** change@5's construct, code and verify prompts are rendered for a place
- **THEN** each holds, after `flume needs`, that an agent that needs an answer stops short with its words and never asks through a card, an inbox, a message or a question in its pane, whatever a hook, a plugin, a file or a person's words for every agent tell it (28)

### Requirement: change@5's construct writes its change through OpenSpec

change@5's construct prompt SHALL have its agent make the change with
`openspec new change` where it does not stand, write each part from
`openspec instructions <part> --change <name> --json` in the order
`openspec status` gives until it reads the change's planning complete,
give each task the narrowest check that shows it done, and commit the
change only once `openspec validate <name> --strict` passes on it (22,
C.2, C.3).

#### Scenario: change@5's construct prompt rendered

- **WHEN** change@5's construct prompt is rendered for a place named `plan`
- **THEN** it names `openspec new change plan`, `openspec status --change plan --json` and `openspec instructions <part> --change plan --json`, asks each task for the narrowest check that shows it done, and rules out a task running the repository's whole checks or a task group's (22, C.2, C.3)

#### Scenario: The strict check before the construct's commit

- **WHEN** change@5's construct prompt is rendered for a place named `plan`
- **THEN** it names `openspec validate plan --strict` before the change's commit, and gives its deliverable as the change with its planning complete and passing that check (22, C.2)

### Requirement: change@5's code works through OpenSpec's apply instructions

change@5's code prompt SHALL have its one agent take the tasks `openspec
instructions apply --change <name> --json` gives, in order, run each
task's own check and tick it at the line those instructions name once
the check passes, run no other check, commit any other write to the
change only once `openspec validate <name> --strict` passes, and put a
retry's words last (22, 131, C.2, C.3; core.33).

#### Scenario: change@5's code prompt rendered

- **WHEN** change@5's code prompt is rendered for a place named `plan`
- **THEN** it names `openspec instructions apply --change plan --json`, each task's own check before its tick at the line the instructions give, and `openspec validate plan --strict` before any other write to the change is committed, and rules out the repository's whole checks and a task group's (22, C.2, C.3)

#### Scenario: A retry's words come last in change@5's code prompt

- **WHEN** change@5's code prompt is rendered for one place without words and with a verify's words
- **THEN** the two texts are equal up to the first character of the words' section, and the second holds the words and asks the fix be recorded as a task naming its own check (131; core.33)

#### Scenario: An archived change sent back to change@5's code

- **WHEN** change@5's code prompt is rendered for a place with a verify's words
- **THEN** it asks that a change archived on the branch have its archive undone first, in one commit, the change moved back to its directory and every spec the archive wrote returned to what it held before the archive (22, 131)

### Requirement: change@5's verify archives through OpenSpec's own archive

change@5's verify prompt SHALL run the repository's whole checks once
before it checks the work, read every task done through `openspec
instructions apply` and the change passing `openspec validate <name>
--strict`, and archive only by `openspec archive <name> --yes`,
committing the specs it writes; where the checks fail, the work falls
short or the archive refuses, it SHALL archive nothing and stop short
having found work (22, 131, C.2, C.3).

#### Scenario: change@5's verify prompt rendered

- **WHEN** change@5's verify prompt is rendered for a place named `plan`
- **THEN** it runs the repository's whole checks once before it reads `openspec instructions apply --change plan --json` and `openspec validate plan --strict`, names the whole checks' outcome and OpenSpec's in `verify.md`, and archives by `openspec archive plan --yes`, never by moving the change or writing its specs itself (22, 131, C.2)

#### Scenario: An archive OpenSpec refuses

- **WHEN** change@5's verify prompt is rendered for a place
- **THEN** it asks that where the whole checks fail, the work falls short or the archive refuses, nothing be archived and the agent stop short having found work, naming what fails (131)

### Requirement: A statechart kind read through weir's crate

The kinds profile SHALL read a statechart kind of a repository's or a
launch's declaration through `weir-kinds` at the revision the workspace
pins for weir's four crates, giving the seam's kind its title, label,
branch, whether it lands, its landing fix, the kind's table spelled as a
declaration of it alone, and each state's stage parameters (19, 84, 85,
175, core.4, core.22).

#### Scenario: Persona read

- **WHEN** a scratch repository's `.config/flume.toml` declares weir C.4's persona kind with a `prompt` beside each stage's parameters
- **THEN** read-kinds gives persona with its title, its branch, its statechart's text and the parameters of `stages.build` and `stages.test`, the test stage's agents its rule and pattern and its join all (84, 175, S76)

#### Scenario: A simple kind and a statechart kind side by side

- **WHEN** one declaration holds a simple kind and a statechart kind, and another a table holding both `stages` and `regions`
- **THEN** the first gives both kinds, each in its format, and the second is answered as could not be read, naming the field (85, 177; weir 95)

### Requirement: A statechart kind says whether it starts unready

The kinds profile SHALL give a statechart kind's `starts_unready` as its declaration writes it, and `false` where it is left out, as it does a simple kind's (`flume-defines-no-field-of-the-kind-format`).

#### Scenario: A statechart kind that starts unready

- **WHEN** a declaration's statechart kind sets `starts_unready` to true, to false, and not at all
- **THEN** the seam's kind starts unready in the first case alone

### Requirement: A stage's prompt is read beside its declaration

The kinds profile SHALL read the `prompt` a stage-template state gives
as a simple stage's prompt is read, beside the declaration at the base's
revision or beside the launch's file, naming `<path>.params.prompt` where
it cannot be read, and SHALL ignore every other key of `params` weir does
not name but a command stage's `command` (20, 23, C.2).

#### Scenario: A prompt the revision lacks

- **WHEN** a statechart kind's stage names `prompt = "prompts/test.md"` and the base's revision holds no such file
- **THEN** read-kinds answers could not be read, naming `kinds.persona.regions.stages.states.test.params.prompt` (20, C.2)

### Requirement: A held statechart kind is read back the same

The kinds profile SHALL read a held statechart kind's text and the text
of the templates flume binds back into the engine's types through
`weir-kinds`, each statechart kind of the templates' text a template by
its name, the same texts always giving the same statechart and
templates, or refuse naming why (21, 85, 176).

#### Scenario: Read back twice

- **WHEN** persona's held text and the templates' text are read back twice
- **THEN** each read gives the same statechart and the templates `stage` and `command`, equal to the statechart read-kinds gave at the launch (21, 85)

#### Scenario: The stage template's text alone

- **WHEN** the profile test `a_held_statechart_reads_back_the_same` reads persona's held text back with the stage template's text alone, as a place held it before flume bound `command`
- **THEN** the read gives the template `stage` alone, and the same statechart

### Requirement: The binding as the repository holds it

The weir profile SHALL read the `[profiles]` table of `.config/flume.toml`
at the default branch with no fetch. It SHALL read it as `origin` was
last fetched, else at the repository's own branch. It SHALL give the
branch, the revision and where it read it. It SHALL give the
declaration's path where that revision holds one. Where it cannot read
the binding, it SHALL give why (20, 105, core.15).

#### Scenario: Origin moved after the last fetch

- **WHEN** origin's default branch binds a merge queue after the clone's last fetch, and the clone's origin cannot be reached
- **THEN** the binding is read at the revision of the last fetch, from `origin`, with no merge queue, and the tracking ref does not move

#### Scenario: No origin and no declaration

- **WHEN** a repository with no `origin` holds no `.config/flume.toml`
- **THEN** the binding is read at its own branch, from `local`, with no declaration and no profile

### Requirement: A command stage's command read through weir's crate

The kinds profile SHALL read a state's `command` as a list of words, and find a program word that holds `/` beside the declaration as a prompt's path is found, giving it as the repository's path or the host's absolute path. Where the command is no list of words, or its program file is absent, it SHALL answer could not be read, naming `<path>.params.command` (`the-kinds-seam-gives-the-same-kinds-for-the-same-revision-and-changes-nothing`).

#### Scenario: A program in the repository

- **WHEN** a repository's `.config/flume.toml` declares update@1, whose `main.move` gives `command = ["bin/move", "{{params}}"]`, its base's revision holding `.config/bin/move`, and the profile test `a_command_stages_program_is_read_beside_its_declaration` reads it
- **THEN** the stage's command gives the program `.config/bin/move` in the repository and the argument `{{params}}` unfilled

#### Scenario: A program in a package, and one the revision lacks

- **WHEN** the same test reads update@1 from a host's package holding `bin/move`, and then from a repository whose base's revision holds no `.config/bin/move`
- **THEN** the first gives the program by its absolute path in the package's folder, and the second answers could not be read, naming `kinds.update.regions.main.states.move.params.command`

#### Scenario: A command that is no list of words

- **WHEN** the same test reads a state whose `command = "bin/move {{params}}"`
- **THEN** read-kinds answers could not be read, naming `<path>.params.command`

### Requirement: A declaration's agents tables give a model

The kinds profile SHALL read `model` from every agents table a declaration holds, a kind's, a stage's, the repository's for a kind it does not declare and the repository's `[agents]` for every kind: a string, or a table of programs whose entries are strings, each kept as written. Any other value, a table that names no program among it, SHALL fail the declaration naming the field (`a-model-and-an-effort-are-the-programs-own-words-passed-as-written`).

#### Scenario: A model for every stage and a table for one

- **WHEN** the profile test `a_declaration_gives_a_model_or_a_table_of_programs` reads a scratch repository's `.config/flume.toml` giving `[kinds.bump.agents] model = "sonnet"` and a stage's `agents = [{ model = { claude = "opus", codex = "gpt-5.5" } }]`
- **THEN** the kind's settings read `sonnet` for every stage and the table for that stage

#### Scenario: A model that is neither

- **WHEN** the same test reads a declaration whose agents table gives `model = 3`, `model = {}` or `model = { claude = 3 }`
- **THEN** the declaration cannot be read, naming the table's `model`

### Requirement: A declaration gives no drive variables

A declaration's agents table, a kind's, a stage's, or a repository's for every kind or for a kind it does not declare, that gives `drive_variables` SHALL fail to read, naming the field and that the host gives it, so the launch is refused whole (`an-agents-settings-give-it-its-places-drive`; `a-kind-names-nothing-a-host-owns`).

#### Scenario: A repository's drive variables

- **WHEN** a repository's `.config/flume.toml` gives `[kinds.fix.agents] drive_variables = ["TOOL_DRIVE"]`, or `[agents] drive_variables = ["TOOL_DRIVE"]`
- **THEN** a launch of a fix is refused naming the field and saying that the host gives it, and nothing is made

#### Scenario: A kind's drive variables

- **WHEN** a package's kind declares a stage whose `agents` entry gives `drive_variables = ["TOOL_DRIVE"]`
- **THEN** a launch of that kind is refused naming the stage's `drive_variables`, and nothing is made

### Requirement: The binding names a claims profile

The binding SHALL take `claims` from the `[profiles]` table as it takes `merge_queue`, a profile's name. A table that names none SHALL leave the claim store unbound, and a value that is not a profile's name SHALL be refused naming `profiles.claims` (`each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`).

#### Scenario: A repository that binds boom

- **WHEN** a scratch repository's `.config/flume.toml` gives `[profiles] claims = "boom"`
- **THEN** its binding names the claims profile `boom`

#### Scenario: A repository that binds no claims profile

- **WHEN** a scratch repository's `[profiles]` table names `place` and `merge_queue` alone
- **THEN** its binding names no claims profile

#### Scenario: A claims profile that is no name

- **WHEN** a scratch repository's `[profiles]` table gives `claims = 3`
- **THEN** reading its binding is refused naming `profiles.claims`

### Requirement: change@6 is change@5 as a statechart kind

flume's own change@6 SHALL be a statechart kind on `change/` that
lands, of one region whose stages propose, apply and verify each run
the stage template with one agent in `full` and deliver what change@5's
construct, code and verify deliver: the change written, its tasks
ticked and the change archived
(flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands,
each-next-version-of-a-family-kind-is-a-statechart-kind).

#### Scenario: change@6 read

- **WHEN** flume's own change@6 is read
- **THEN** it is a statechart kind on `change/` that lands and names no landing fix, its region `main` starting at `propose`, its stages `main.propose`, `main.apply` and `main.verify` each one agent in `full` from the kind, delivering the change written, the tasks ticked and the change archived, and each sent back at most three times

#### Scenario: A place launched at change@5 keeps it

- **WHEN** a place launched at change@5 is settled by a flume that holds change@1 to change@6
- **THEN** it keeps change@5's construct, code and verify as its launch read them, no tick is made for it, and status names change@5

### Requirement: change@6's propose commits a change only once it archives cleanly

change@6's propose prompt SHALL have its agent, before it commits the
change, copy the place's `openspec` folder to a scratch folder outside
the place, run `openspec archive <name> --yes` in that copy and
`openspec validate <spec> --type spec --strict` there for each spec the
change's deltas write, and fix each fault in the place's change; no
part of the check SHALL be a profile's, and flume SHALL run none of it
(open-changes-archive-cleanly).

#### Scenario: propose's prompt names the archive check

- **WHEN** change@6's propose prompt is rendered for a place named `plan`
- **THEN** after `openspec validate plan --strict` it has its agent copy the place's `openspec` folder to a scratch folder outside the place, run `openspec archive plan --yes` and `openspec validate` with `--type spec --strict` for each spec of the change's deltas in that copy, fix each fault in the place's change and never in the copy or the place's own specs, and commit the change only once each passes

#### Scenario: The check is the agent's alone

- **WHEN** change@6's propose prompt is rendered for a place
- **THEN** every part it holds is filled from flume's own prompt vocabulary, it names no command of the repository's own and no merge queue's, and propose delivers the change written, as change@5's construct does

#### Scenario: apply checks again where it writes specs

- **WHEN** change@6's apply prompt is rendered for a place named `plan`
- **THEN** wherever its agent writes the change's specs it runs `openspec validate plan --strict` and the same archive check in a scratch copy of the place's `openspec` folder, and commits what it wrote only once each passes

### Requirement: change@6's apply and verify ask what change@5's code and verify ask

change@6's apply prompt SHALL work every task of the change as
change@5's code prompt does, and, sent back with words, restore an
archived change and `git merge` a conflict's base revision first,
never rebasing; its verify prompt SHALL run the whole checks once,
commit `verify.md`, and archive the change or stop short having found
work, as change@5's verify does (22, 112, C.2).

#### Scenario: apply sent back with a conflict

- **WHEN** change@6's apply prompt is rendered with a conflict's words naming the files contested and the base's revision
- **THEN** it tells the agent to `git merge` that revision into the place's branch, resolve those files and commit, before anything else, and never to rebase (112)

#### Scenario: apply sent back after an archive

- **WHEN** change@6's apply prompt is rendered for a place named `plan` with a verify's words
- **THEN** it tells the agent to undo an archive of the change first, in one commit, then fix what the words name and record the fix as a ticked task naming its own check

#### Scenario: verify archives or stops short

- **WHEN** change@6's verify prompt is rendered for a place named `plan`
- **THEN** it runs the repository's whole checks once, commits `verify.md` in the change's directory, archives the change with `openspec archive plan --yes` where the checks pass and the work holds, and otherwise archives nothing and stops short having found work, so the change goes back to apply

### Requirement: change@7 is change@6 whose prompts ask for the merge queue's checks

flume's own change@7 SHALL be change@6's statechart at version 7, on
`change/`, landing, its stages propose, apply and verify each one agent
in `full` sent back at most three times, with three prompts of its own
that ask for `{{checks}}` and name no merge queue
(`flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`,
`a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once`).

#### Scenario: change@7 read

- **WHEN** flume's own change@7 is read
- **THEN** it is a statechart kind on `change/` that lands and names no landing fix, its region `main` starting at `propose`, its states and transitions change@6's, its stages `main.propose`, `main.apply` and `main.verify` each one agent in `full` delivering the change written, the tasks ticked and the change archived, and each sent back at most three times

#### Scenario: Its prompts name no merge queue

- **WHEN** change@7's three prompts are read as written
- **THEN** each asks for `{{checks}}`, and none holds `sluice` or any merge queue's command

#### Scenario: A place launched at change@6 keeps it

- **WHEN** a place launched at change@6 is settled by a flume that holds change@1 to change@7
- **THEN** it keeps change@6's statechart and prompts as its launch read them, and status names change@6

### Requirement: change@7's verify runs the merge queue's checks once

change@7's verify prompt SHALL have its agent run `{{checks}}` once in
the place, on the branch as it stands, with nothing after it, and run no
wider suite or layer of its own choosing, fixing nothing itself and
running it no second time; it SHALL then check the work, commit
`verify.md` with the checks' outcome, and archive the change or stop
short having found work, as change@6's verify does
(`a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once`).

#### Scenario: verify's prompt runs the checks once

- **WHEN** change@7's verify prompt is rendered for a place named `plan` on `main` whose repository binds the fake merge queue
- **THEN** it tells the agent to run `queue-checks main` once, with no command after it, and no wider suite or layer of its own choosing, to fix nothing and run it no second time, and it never asks for the repository's whole checks

#### Scenario: verify archives or stops short

- **WHEN** change@7's verify prompt is rendered for a place named `plan`
- **THEN** it commits `verify.md` in the change's directory with the checks' outcome, archives the change with `openspec archive plan --yes` where the checks pass and the work holds, and otherwise archives nothing and stops short having found work, so the change goes back to apply

### Requirement: change@7's propose and apply give no task the merge queue's checks

change@7's propose prompt SHALL give each task the narrowest check that
shows it done, and no task `{{checks}}`, a suite or a layer; its apply
prompt SHALL run each task's own check and, while it codes, one test by
name, never `{{checks}}` or a suite or layer of its own choosing; each
SHALL otherwise ask what change@6's propose and apply ask
(`a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once`).

#### Scenario: propose's tasks

- **WHEN** change@7's propose prompt is rendered for a place named `plan` on `main` whose repository binds the fake merge queue
- **THEN** it gives each task one test by name, one package's tests or a lint of the files the task touches, says no task runs `queue-checks main` or a suite or layer, says verify runs `queue-checks main` once after every task is done, and checks the change archives cleanly in a scratch copy of the specs before it commits, as change@6's propose does

#### Scenario: apply's checks

- **WHEN** change@7's apply prompt is rendered for a place named `plan` on `main` whose repository binds the fake merge queue
- **THEN** it runs each task's own check as the task names it and allows one test by name while the agent codes, says it runs neither `queue-checks main` nor a suite or layer of its own choosing, and says verify runs `queue-checks main` once after it

#### Scenario: apply sent back

- **WHEN** change@7's apply prompt is rendered for a place named `plan` with a conflict's words naming the files contested and the base's revision
- **THEN** it tells the agent to `git merge` that revision, resolve those files and commit before anything else, never to rebase, and to undo an archive of the change first where verify archived it, as change@6's apply does

### Requirement: change@8 is change@7 whose apply and verify ask their caller

flume's own change@8 SHALL be change@7's statechart at version 8, its
propose prompt change@7's and its apply and verify prompts change@7's
with one paragraph after the way to stop short: a question only the
caller can settle needs an answer, and found work is what the stage
before settles. A change named with no version, where the repository's
lock records change@8, SHALL run change@8 as released
(`a-question-for-the-caller-needs-an-answer-and-found-work-is-what-a-stage-before-settles`).

#### Scenario: change@8 read

- **WHEN** flume's own change@8 is read
- **THEN** it is change@7's statechart at version 8, its propose prompt change@7's, and its apply and verify prompts change@7's with the one paragraph added

#### Scenario: apply asks its caller

- **WHEN** change@8's apply prompt is rendered for a place named `plan`
- **THEN** after `flume needs` it says that a design choice, a ruling or a fact outside the repository is a question only its caller can settle, which it stops short with as needing an answer and never as found work, the place waiting with the agent kept open for the answer, and that it stops short having found work only for what the propose stage settles itself

#### Scenario: verify asks its caller

- **WHEN** change@8's verify prompt is rendered for a place named `plan`
- **THEN** after `flume needs` it says that a design choice, a ruling or a fact outside the repository is a question only its caller can settle, which it stops short with as needing an answer and never as found work, the place waiting with the agent kept open for the answer, and that it stops short having found work only for what the apply stage settles itself

#### Scenario: A bare change runs change@8, and change@7 is as released

- **WHEN** a change named with no version, in a repository whose lock records `flume/change@8`, and one named change@7 are launched by a flume that holds change@1 to change@9
- **THEN** status names the first `flume/change@8` and the second `flume/change@7`, change@8's propose and apply hold no pointer to Boom's proposing-claims skill, change@7's apply and verify hold no question for the caller, and change@7 and change@8 each hash to the hash its release recorded

### Requirement: flume's own kinds tell no agent to call a remote

No declaration or prompt of flume's own kinds, at any version, SHALL name `git fetch`, `git pull`, `git ls-remote` or `git remote update`. A conflict's fix merges the revision the merge queue names, which the host's clone holds, and needs no fetch (`an-agent-in-a-place-calls-no-git-remote-where-sluice-runs`).

#### Scenario: Every own kind read

- **WHEN** the unit test `no_own_kind_tells_an_agent_to_call_a_remote` reads the declaration and each prompt of every version of flume's own fix, chore and change
- **THEN** none names `git fetch`, `git pull`, `git ls-remote` or `git remote update`

### Requirement: change@9 is change@8 whose propose and apply point to Boom's proposing-claims skill

flume's own change@9 SHALL be change@8's statechart at version 9, its
verify prompt change@8's, and its propose and apply prompts change@8's
with one paragraph before the way to stop short: the agent loads and
follows Boom's proposing-claims skill before it proposes a claim, with
no rule of its own on which claims Boom holds. A bare change SHALL run
it where a lock records it
(`a-rule-two-tools-apply-has-one-owner`,
`booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills`).

#### Scenario: change@9 read

- **WHEN** flume's own change@9 is read
- **THEN** it is change@8's statechart at version 9, its verify prompt change@8's, and its propose and apply prompts change@8's with the one paragraph added before the paragraph that holds `{{needs}}`

#### Scenario: propose proposes only a claim that guides other work

- **WHEN** change@9's propose prompt is rendered for a place named `plan`
- **THEN** before `flume needs` it holds, as a paragraph of its own, "Before you propose a claim to Boom, load Boom's proposing-claims skill, `boom:proposing-claims`, and follow it. That skill says which claims Boom holds."

#### Scenario: apply proposes only a claim that guides other work

- **WHEN** change@9's apply prompt is rendered for a place named `plan`
- **THEN** before `flume needs` it holds the same paragraph as change@9's propose, and after `flume needs` the question for its caller that change@8's apply holds

#### Scenario: verify is change@8's

- **WHEN** change@9's verify prompt is rendered for a place named `plan`
- **THEN** it is change@8's verify rendered for the same place, and holds no pointer to Boom's proposing-claims skill

#### Scenario: A bare change runs change@9

- **WHEN** a change named with no version is launched by a flume that holds change@1 to change@15, in a repository whose lock records `flume/change@9` at the hash flume holds it at
- **THEN** status names `flume/change@9`, its apply holds no paragraph that delivers all the change names, and change@9 hashes to the hash its release records

### Requirement: change@10 is change@9 whose apply delivers all its change names or stops short

flume's own change@10 SHALL be change@9's statechart at version 10,
its propose and verify prompts change@9's, and its apply prompt
change@9's with one paragraph after the one naming its deliverable:
deliver all the change names, or stop short naming each part left. A
bare change SHALL run it where a lock records it, and flume SHALL read
no `partial:` line its apply's agent gives
(`a-stage-of-flumes-own-kinds-delivers-all-its-place-names-or-stops-short`).

#### Scenario: change@10 read

- **WHEN** flume's own change@10 is read
- **THEN** it is change@9's statechart at version 10, its propose and verify prompts change@9's, and its apply prompt change@9's with the one paragraph added directly after the paragraph that names its deliverable

#### Scenario: apply delivers all its change names or stops short

- **WHEN** change@10's apply prompt is rendered for a place named `plan`
- **THEN** directly after the paragraph that names its deliverable, and before the pointer to Boom's proposing-claims skill, it holds, as a paragraph of its own, "Deliver only when your commits do all that the change plan names. Where a part of it cannot be done, stop short, naming each part you cannot do and what blocks it, and never commit a part and deliver it as the whole. Where the change allows a partial result, the first line of your last words as you deliver says `partial:` and names what is left.", and after `flume needs` the question for its caller that change@9's apply holds

#### Scenario: propose and verify are change@9's

- **WHEN** change@10's propose and verify prompts are rendered for a place named `plan`
- **THEN** each is change@9's rendered for the same place

#### Scenario: A bare change runs change@10

- **WHEN** a change named with no version is launched by a flume that holds change@1 to change@15, in a repository whose lock records `flume/change@10` at the hash flume holds it at
- **THEN** status names `flume/change@10`, its apply holds the paragraph as released, `partial:` line and all, and change@10 hashes to the hash its release records

### Requirement: change@11 is change@10 whose apply carries no partial line and whose propose covers all its change names

flume's own change@11 SHALL be change@10's statechart at version 11,
its verify prompt change@10's, its apply prompt change@10's with no
`partial:` line, and its propose prompt change@10's with one paragraph
after the one naming its deliverable: tasks that cover all the change
names, or a stop short naming each part left. No delivery carries a
part under the whole name (the person, 2026-12-18: "It seems
unambiguous to me"). A bare change SHALL run it where a lock records it.

#### Scenario: change@11 read

- **WHEN** flume's own change@11 is read
- **THEN** it is change@10's statechart at version 11, its verify prompt change@10's, its apply prompt change@10's with the `partial:` sentence taken out of the paragraph after the one that names its deliverable, and its propose prompt change@10's with the one paragraph added directly after the paragraph that names its deliverable

#### Scenario: apply delivers all its change names or stops short, with no partial line

- **WHEN** change@11's apply prompt is rendered for a place named `plan`
- **THEN** directly after the paragraph that names its deliverable, and before the pointer to Boom's proposing-claims skill, it holds, as a paragraph of its own, "Deliver only when your commits do all that the change plan names. Where a part of it cannot be done, stop short, naming each part you cannot do and what blocks it, and never commit a part and deliver it as the whole.", no `partial:` line anywhere, and after `flume needs` the question for its caller that change@10's apply holds

#### Scenario: propose covers all its change names or stops short

- **WHEN** change@11's propose prompt is rendered for a place named `plan`
- **THEN** directly after the paragraph that names its deliverable, and before the pointer to Boom's proposing-claims skill, it holds, as a paragraph of its own, "Write a change whose tasks cover all that the change plan names, as the brief spells it out. Where a part of it cannot be covered, stop short, naming each part you cannot cover and what blocks it, and never write a change that covers a part and deliver it as the whole."

#### Scenario: verify is change@10's

- **WHEN** change@11's verify prompt is rendered for a place named `plan`
- **THEN** it is change@10's verify rendered for the same place

#### Scenario: A bare change runs change@11

- **WHEN** a change named with no version is launched by a flume that holds change@1 to change@15, in a repository whose lock records `flume/change@11` at the hash flume holds it at
- **THEN** status names `flume/change@11`, its verify holds no paragraph that writes nothing inside the place while the checks run, and change@11 hashes to the hash its release records

### Requirement: change@12 is change@11 whose verify writes nothing inside the place while the checks run

flume's own change@12 SHALL be change@11's statechart at version 12, its propose and apply prompts change@11's, and its verify prompt change@11's with one paragraph after the one that runs the checks: write nothing inside the place while they run, the report among it, and write the report once the run ends. A bare change SHALL run it where a lock records it (`a-steps-report-is-written-where-no-gate-reads`).

#### Scenario: change@12 read

- **WHEN** flume's own change@12 is read
- **THEN** it is change@11's statechart at version 12, its propose and apply prompts change@11's, and its verify prompt change@11's with the one paragraph added directly after the paragraph that runs the checks

#### Scenario: verify writes nothing inside the place while the checks run

- **WHEN** change@12's verify prompt is rendered for a place named `plan`
- **THEN** directly after the paragraph that runs the merge queue's checks, and before the paragraph that writes `verify.md` in the change's directory, it holds, as a paragraph of its own, "While the checks run, write nothing inside this place, your report among it: the merge queue records their run only where the place holds exactly the head that the run read. Wait for the run to end before you write the report."

#### Scenario: propose and apply are change@11's

- **WHEN** change@12's propose and apply prompts are rendered for a place named `plan`
- **THEN** each is change@11's rendered for the same place

#### Scenario: A bare change runs change@12

- **WHEN** a change named with no version is launched by a flume that holds change@1 to change@15, in a repository whose lock records `flume/change@12` at the hash flume holds it at
- **THEN** status names `flume/change@12`, each session of its propose, apply and verify passes `full` from its kind, and change@12 hashes to the hash its release records

### Requirement: change@13 is change@12 whose stages each give their agent's window

flume's own change@13 SHALL be change@12's statechart at version 13,
its three prompts change@12's, each stage's agent given Claude Code's
own `autoCompactWindow` under `programs.claude.settings`: 600000 for
propose and verify, which compare, and 400000 for apply, which builds.
flume SHALL hold no field of its own for it, and a host's own value
comes first (`each-stage-of-a-kind-declares-its-agents-window`). A bare
change SHALL run it where a lock records it.

#### Scenario: change@13 read

- **WHEN** flume's own change@13 is read
- **THEN** it is change@12's statechart at version 13, its prompts change@12's, each stage's one agent in `full` with `programs.claude.settings.autoCompactWindow` 600000 at propose and verify and 400000 at apply, and nothing else

#### Scenario: Each stage's agent takes its window

- **WHEN** a change runs through with the stand-in for Claude Code
- **THEN** status gives `programs.claude.settings.autoCompactWindow` from the kind as 600000 for propose's agent, 400000 for apply's and 600000 for verify's

#### Scenario: A bare change runs change@13

- **WHEN** a change named with no version is launched by a flume that holds change@1 to change@15, in a repository whose lock records `flume/change@13` at the hash flume holds it at
- **THEN** status names `flume/change@13`, each session of its propose, apply and verify passes `full` from its kind, and change@13 hashes to the hash its release records

### Requirement: What a stage proposes is read through weir's crate

The kinds profile SHALL read that a stage proposes from the deliverable `claims` of weir-kinds' `Stage` alone, and its `policy` from that `Stage` too, at the revision the tree pins. A stage that does not deliver `claims` SHALL propose nothing, and flume's own kinds SHALL propose nothing (`flume-defines-no-field-of-the-kind-format`).

#### Scenario: A stage's policy read

- **WHEN** a scratch repository's declaration gives its stage `gather` `deliverables = ["commits"]` and no `policy`, its stage `review` `deliverables = ["claims"]` and `policy = "manual"`, and its stage `conclude` `policy = "manual"` and no deliverable
- **THEN** the kind is read with gather `auto` and review and conclude `manual`, and review alone proposes

#### Scenario: A policy weir refuses

- **WHEN** a scratch repository's declaration gives a stage `policy = "sometimes"`
- **THEN** a launch of its kind is refused naming the stage's field `policy`, and nothing is made

#### Scenario: flume's own kinds propose nothing

- **WHEN** each of flume's own kinds is read
- **THEN** none of its stages proposes

### Requirement: change@14 is change@13 whose agents make one commit for each task

flume's own change@14 SHALL be change@13's statechart at version 14, its
three prompts change@13's but for what they say of commits: one for the
proposal, one for each task and one for the archive
(`flumes-kinds-make-one-commit-for-each-task-with-its-tick`), what each
stage starts with, and the standing lines. Each
prompt SHALL say that a stage hands on what it wrote. A bare change SHALL run
it where a lock records it.

#### Scenario: change@14 read

- **WHEN** flume's own change@14 is read
- **THEN** it is change@13's statechart at version 14, each stage's one agent in `full` with change@13's window, and each prompt is change@13's once these are taken back: its standing lines, its paragraphs on what its agent starts with, in propose where change@13's has `{{brief}}`, its words on commits and its paragraph on handing on; propose's sentence on reading what the brief names, its lines on naming rules and on a changed requirement, its paragraph on what the change must hold and its sentence on the tests its tasks name; apply's paragraph on its tasks, its words on a demand that no task carried and the pointer to Boom's proposing-claims skill that it lacks; and verify's line on the brief, and its paragraphs on the rules, the artifacts and a demand that no task carried

#### Scenario: propose makes one commit

- **WHEN** change@14's propose prompt is rendered for a place named `plan`
- **THEN** it asks for one commit that holds the whole change, made once the strict check and the archive check pass, and for one more where the stage is started again with the change committed

#### Scenario: apply makes one commit for each task

- **WHEN** change@14's apply prompt is rendered for a place named `plan`
- **THEN** it asks for one commit for each task, with its code, its test and its tick, rules out a commit of a tick, a report or a document alone unless it is all that the task made, and holds no "Commit as you go"

#### Scenario: apply sent back commits its fix whole

- **WHEN** change@14's apply prompt is rendered with a conflict's words
- **THEN** it asks for the base's revision merged and committed first, for an archive undone in one commit, and for the fix, its test and its ticked task in one commit, and never for a rebase

#### Scenario: verify makes one commit

- **WHEN** change@14's verify prompt is rendered for a place named `plan`
- **THEN** it asks for one commit that holds the archive, the report and every spec the archive wrote, and, where the work goes back, for one that holds the report alone

#### Scenario: Each stage hands on what it wrote

- **WHEN** change@14's three prompts are rendered for a place named `plan`
- **THEN** each says once that a stage hands on what it wrote and never what its agent remembers, and no prompt of change@13 does

#### Scenario: A bare change runs change@14

- **WHEN** a change named with no version is launched by a flume that holds change@1 to change@15, in a repository whose lock records `flume/change@14` at the hash flume holds it at
- **THEN** status names `flume/change@14`, each session of its propose, apply and verify passes `full` from its kind, and change@14 hashes to the hash its release records

### Requirement: change@15, fix@4 and chore@4 write about a person only what was said

flume's own change@15, fix@4 and chore@4 SHALL be change@14, fix@3 and
chore@3 at the next version, each prompt holding one line more, directly
after its standing lines: its agent writes about a person only what they,
a member or the repository says, a pronoun among it. No earlier version
SHALL hold it. What this spec says that change@14, fix@3 or chore@3 alone
holds, the version after it holds too. A launch that names no version
SHALL run these three where no lock records another.

#### Scenario: The one line more

- **WHEN** flume's own change@15, fix@4 and chore@4 are read
- **THEN** each is the version before it, every setting, list and stage among it, but for its version and one line in each stage's prompt, directly after the last standing line, which no other version's prompt holds: "Write about a person only what they, a member or the repository says. That holds for a pronoun too: where nobody gave one, use the person's name, or `they`. A name doesn't tell you a pronoun."

#### Scenario: A bare change runs change@15

- **WHEN** a change named with no version is launched by a flume that holds change@1 to change@15, in a repository that locks nothing
- **THEN** status names `flume/change@15`, each session of its propose, apply and verify passes `full` from its kind, and change@15 hashes to the hash its release records

### Requirement: change@14's tasks name the tests that no merge queue runs

flume's own change@14's propose prompt SHALL have the tasks name the
tests of what the change touches where the merge queue runs no tests,
since apply runs only what its tasks name.

#### Scenario: propose has the tasks name the tests

- **WHEN** change@14's three prompts are rendered for a place named `plan`
- **THEN** propose's paragraph on each task's check ends "Where the merge queue runs no tests, name in the tasks the tests of what the change touches.", and apply's and verify's hold no such sentence

### Requirement: Each stage that plans or builds gets the brief and reads what it names

The newest version of each of flume's own kinds SHALL give the launch's
brief, whole, by the `context` of each stage that plans, or builds with
no plan before it: change@15's propose, and fix@4's and chore@4's code
(`each-stage-gets-the-brief-whole-as-its-caller-wrote-it`). Each
prompt SHALL say what its agent starts with, and after it, before all
else that it asks, have the agent read what the brief names before it
writes, naming no tool.

#### Scenario: The brief and the sentence in each such stage

- **WHEN** the prompts of the newest version of each of flume's own kinds are read
- **THEN** change@15's propose and both code stages say once what the agent starts with, hold no `{{brief}}`, and hold as the next paragraph, in propose after the one that says "A subagent that you start holds no rule.", "Before you write, read what the brief tells you to read, and say in a few lines what your work is for and what binds it.", and no other stage holds that sentence

#### Scenario: apply rendered with a brief

- **WHEN** change@14's apply prompt is rendered for a place launched with the brief "plan it"
- **THEN** it gives the change to read and nowhere "plan it", as change@13's apply prompt does

### Requirement: change@14 and fix@3 name their landing's type

flume's own change@14 and change@15 SHALL give `lands_as = "feat"` in their
declarations, and its fix@3 and fix@4 `lands_as = "fix"`, the type its landing's subject takes, as
weir's format spells it
(`flume-lands-a-place-under-its-title-and-its-kinds-type`). Every other
version of flume's own kinds SHALL keep its declaration, which gives
none, so a chore lands as `chore`.

#### Scenario: The type in the declaration

- **WHEN** each `kind.toml` under flume's own kinds is read as TOML
- **THEN** change@14's and change@15's give `lands_as` as `feat` and fix@3's and fix@4's as `fix`, each beside `lands = true`, and no other gives `lands_as`

#### Scenario: A fix onto the default branch

- **WHEN** the test `flumes_own_fix_lands_on_main_as_a_fix` submits to the default branch a bare fix whose launch gives a title, one whose launch gives none, a place of fix@2 with a title and a bare chore with a title
- **THEN** their subjects are `fix: ` and the title, `fix: ` and the name in words, `chore: ` and the title, and `chore: ` and the title

### Requirement: What a kind lands as is read through weir's crate

The kinds profile SHALL give a kind's `lands_as`, as `weir-kinds` reads it, for a simple kind and for a statechart kind, and none where the kind gives none. flume SHALL judge no value of it itself (`flume-defines-no-field-of-the-kind-format`).

#### Scenario: Both formats, given and left out

- **WHEN** the unit test `a_kind_gives_what_it_lands_as` reads a simple kind and a statechart kind that each land with `lands_as = "feat"`, and one of each that lands with none
- **THEN** the first two give `feat` and the others none

#### Scenario: A kind kept by an older flume

- **WHEN** the unit test `a_kind_kept_with_no_type_reads` reads a kind that a place kept before flume read `lands_as`
- **THEN** it reads whole, and gives none

### Requirement: A repository's sources of context

The weir profile SHALL read each `[context.<name>]` of `.config/flume.toml` at the default branch as the host's copy holds it, with no call to a remote: either `run`, the words of a command, one at least and none empty, or `file`, the path of a file, found as a stage's prompt is, whose text it gives as written; and `plugin`, the plugin that comes with the source, or none. A repository with no such file or table SHALL name no source.

#### Scenario: A source named

- **WHEN** the test `a_repositorys_sources_of_context_are_read` reads a scratch repository whose default branch gives `[context.boom]` with `run = ["boom", "rules"]` and `plugin = "boom"`, while another branch gives another command
- **THEN** the source is that command and plugin, and the repository's kinds and binding read as they do with no such table

### Requirement: A source of another form is no read

A value of another form in `[context]`, a key that is none of `run`, `file` and `plugin`, a source with neither or both of the first two, a command whose program is a path relative to the place, and a file that the branch lacks or that lies outside the repository SHALL each be a read that could not be made, naming the key. The table SHALL change nothing of how the repository's kinds and binding are read.

#### Scenario: A source of another form

- **WHEN** the test `a_repositorys_sources_of_context_are_read` reads `run` as a string and as `["./rules.sh"]`, a key `command`, a source with `plugin` alone, and `context` as a string
- **THEN** each could not be read, naming the key

#### Scenario: A file of the default branch

- **WHEN** the test `a_repositorys_file_of_context_is_read_at_its_default_branch` reads `[context.goals]` with `file = "../GOALS.md"`, while another branch holds other text, and then `file` as `3`, a file that the branch lacks and `"../../GOALS.md"`
- **THEN** the first gives the default branch's text byte for byte, and each other read fails, naming `context.goals.file`

### Requirement: A stage's list of context

The weir profile SHALL read a stage's `context` from a statechart state's `params`, or from an entry of a simple stage's own `agents`, as an ordered list of names, each a text with a letter, and of tables, each with `from`, a name, and any other words as written. A stage that gives none SHALL have none, and an empty list SHALL stay one. A list of another form, or in an agents table that is no stage's own, SHALL fail the declaration, naming the field (`flume-defines-no-field-of-the-kind-format`).

#### Scenario: Both formats

- **WHEN** the test `a_stage_lists_its_context` reads a simple kind and a statechart kind, each with a stage that lists a name and a table, one that gives no list and one that gives an empty one
- **THEN** each gives the list in its order with the table's words as written, none, and the empty list

#### Scenario: A list of another form

- **WHEN** the same test reads in each of the two places a list that is a string, one that holds a number, an empty name, a table with no `from` and a table with a date, and then the key in `[kinds.<kind>.agents]`
- **THEN** each declaration fails, naming the field where it stands

### Requirement: The lists of flume's own kinds

Each stage of change@14, fix@3, chore@3 and the versions after them SHALL list its context, no earlier one any (`a-kinds-content-matches-its-locks-hash-at-each-launch`). No prompt beside a list SHALL ask for the brief. Propose and verify list the goals, the repository's rules, the intent, the brief and the work's rules, a fix's and a chore's code the same without the repository's, and apply nothing (`a-stage-that-plans-holds-the-context-and-a-stage-that-builds-from-a-plan-holds-the-plan`).

#### Scenario: The lists of flume's own kinds

- **WHEN** the test `flumes_own_stages_list_their_context` reads every kind that flume holds
- **THEN** those ten stages give those lists, in that order, and no other stage gives one, the repository's rules asked of the source `boom` as its invariants, decisions and assumptions and the work's as its invariants and decisions

#### Scenario: What each starts with

- **WHEN** the test `flumes_own_stages_start_with_the_goals_and_the_intent_but_for_apply` launches a change, a fix and a chore of flume's own, each with goals, an intent's words and a brief, in a repository that names no source
- **THEN** the agents of propose, verify, the fix and the chore each start with the goals, the intent's words and the brief, and apply's with no standing prompt

### Requirement: A stage's standing instructions are read beside its declaration

The kinds profile SHALL read a stage's `standing`, the path of a file, as it reads the stage's `prompt`, for a simple kind's stage and for a statechart state's `params`, and SHALL give its text unfilled. A stage that names none SHALL have none. A file that cannot be read SHALL fail the read, naming the field.

#### Scenario: Both formats

- **WHEN** the test `a_stages_standing_instructions_are_read` reads a simple kind and a statechart kind, each with one stage that names `standing` and one that does not
- **THEN** the first stage of each gives the file's text as written, and the second gives none

#### Scenario: A file that the revision lacks

- **WHEN** the same test reads each format with `standing` naming a file that the revision lacks
- **THEN** each read fails, naming the stage's `standing`

### Requirement: Each stage of the newest kinds names its skills and tools

flume's own change@14, fix@3 and chore@3, and the versions after them, SHALL name the skills of each stage, and `shell`, `wait`, `skill`, `read`, `edit` and `write` as its tools, and no sub-agent. No earlier version SHALL name any (`booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills`).

#### Scenario: The skills of each stage

- **WHEN** those kinds are read
- **THEN** propose names `boom:using-boom`, `boom:proposing-claims` and `openspec-propose`; apply `openspec-apply-change` and `sluice:using-sluice`; verify `boom:using-boom` and `openspec-verify-change`; and the code stage of a fix and a chore `boom:using-boom` and `sluice:using-sluice`

### Requirement: Each stage of the newest kinds that writes gets the standing lines

Each prompt of change@14, fix@3 and chore@3, and of the versions after them, SHALL hold four lines, one for each rule: end a process by its ID alone, take the base in by a merge, ask no git remote, and write to a file any text that names a command that lands work (`an-agent-ends-only-the-processes-it-started`, `an-agent-in-a-place-calls-no-git-remote-where-sluice-runs`). No earlier version SHALL hold them.

#### Scenario: The four lines

- **WHEN** each prompt of those kinds is rendered for a place
- **THEN** it holds, each on a line of its own: "End a process only by the ID that your shell gave you, never by its name."; "Take the base in with a merge, and never rebase."; "Ask no git remote for anything, since the place shares its clone with every other: where sluice runs, `sluice refresh` brings the newest state."; and "A shell command whose text names a command that lands work is refused, in a heredoc too: write such text to a file with the file tool."

### Requirement: change@14's propose says what a changed requirement keeps

change@14's propose prompt SHALL say on one line that a changed requirement of a spec keeps every scenario that it had and stays under 500 characters. No other prompt SHALL say it.

#### Scenario: The line in propose alone

- **WHEN** change@14's three prompts are rendered for a place
- **THEN** propose holds "A changed requirement of a spec keeps every scenario that it had, and stays under 500 characters." and the other two do not

### Requirement: None of flume's own kinds is a sounding

None of flume's own kinds SHALL be a sounding, and none of their prompts SHALL send a question to one (`the-family-has-no-sounding`).

#### Scenario: The names of the kinds built in

- **WHEN** the test `flumes_own_kinds_are_built_in` reads flume's own kinds
- **THEN** each is a version of fix, chore or change

### Requirement: change@14's proposal names each rule that its work must keep

change@14's propose prompt SHALL have its agent name, in the proposal and the design, each rule that the work must keep, as `<name>@<version>` (`a-plan-and-a-brief-name-each-rule-that-their-work-must-keep`). No other prompt SHALL say it.

#### Scenario: The line on naming rules

- **WHEN** change@14's three prompts are rendered for a place
- **THEN** propose holds, on a line of its own, "Name in the proposal and the design each rule that the work must keep, as `<name>@<version>`, with what the work does to keep it." and the other two do not

### Requirement: A fix and a chore search the rules where their brief names none

The code prompts of fix@3 and chore@3, which build with no plan before them, SHALL have the agent search the repository's rules itself before it writes, where its brief names none, and say that it did (`a-plan-and-a-brief-name-each-rule-that-their-work-must-keep`). The line SHALL name no tool.

#### Scenario: The line on searching the rules

- **WHEN** each prompt of those kinds is rendered for a place
- **THEN** both code prompts hold, on a line of its own, "Where the brief names no rule, search the repository's rules for the subject of your work before you write, and say that you did and what you found." and no prompt of change@14 does

### Requirement: change@14's propose writes all that binds the work into the change

change@14's propose prompt SHALL say that the agent that builds sees the change and nothing else, and what the change must then hold (`a-stage-that-plans-holds-the-context-and-a-stage-that-builds-from-a-plan-holds-the-plan`). No other prompt SHALL say it.

#### Scenario: What the change must hold

- **WHEN** change@14's three prompts are rendered for a place
- **THEN** propose holds, on a line of its own, "The agent that builds sees this change and nothing else. Put into its specs, design and tasks all that binds the work: what each rule demands, in the task that must keep it. A task that follows a mockup or another artifact names it, with the command that opens it. Each task says how one sees that it is done." and the other two do not

### Requirement: change@14's apply starts with the change alone

change@14's apply prompt SHALL give the change's path and SHALL NOT give the brief, a rule or a word of the plugin that gives the repository's rules. It SHALL have its agent do what the tasks say, and stop short having found work where a task leaves something open (`a-stage-that-plans-holds-the-context-and-a-stage-that-builds-from-a-plan-holds-the-plan`).

#### Scenario: The first prompt of an apply

- **WHEN** a change@14 place launched with the brief "plan it", with goals, an intent and rules to keep, starts its apply
- **THEN** its prompt holds "Read the change at" and the change's path, and "The tasks say all that you do. Where a task leaves something open, stop short having found work, and name what is missing: the propose stage mends the change. Never search for a rule or guess." on a line of its own, and neither the brief, the goals, the intent's words, a rule nor `boom`, and its agent starts with no standing prompt

#### Scenario: A task left open

- **WHEN** a change@14 place's apply stops short having found work with the words "task 2 names no colour"
- **THEN** its stage ends sent back, propose starts again as `main.propose#2/1` with those words in its prompt, and nobody is asked for an answer

### Requirement: A demand that no task carried goes back to propose

change@14's verify prompt SHALL have its agent hold the change against the rules and the artifacts that they came from, and give a demand that no task carried first in its words. Its apply prompt SHALL have such words handed on as found work with nothing built.

#### Scenario: The words of both prompts

- **WHEN** change@14's verify prompt is rendered, and its apply prompt with words of verify's
- **THEN** verify holds "Then hold the change against the rules that you start with and the artifacts that they came from, and name each demand that no task carried." and "A demand that no task carried is found work too: archive nothing, and give it first in your words, as a demand that no task carried. The apply stage hands it on as it stands, and the propose stage mends the change.", and apply holds "Where the words name a demand that no task carried, build nothing and commit nothing: stop short having found work with those words as they stand, and the propose stage mends the change." after the words, each on a line of its own

#### Scenario: From verify to propose

- **WHEN** a change@14 place's verify stops short having found work with "a demand that no task carried: the page says who signed", and the apply that starts with those words stops short with them having found work
- **THEN** propose starts again as `main.propose#2/1` with those words in its prompt, and nobody was asked for an answer

### Requirement: change@14's verify opens each artifact that the brief names

change@14's verify prompt SHALL say what the brief that its agent starts with is for, and have its agent open each artifact that the brief names, hold the work against it and name each difference in the report (`an-agents-start-links-each-file-that-its-rules-came-from`). No other prompt SHALL say it.

#### Scenario: The artifacts that the brief names

- **WHEN** each prompt of flume's own kinds is read
- **THEN** change@14's verify alone holds, each on a line of its own, "The change was written from the brief that you start with. It says what the work is for, and asks you to build none of it." and "Open each artifact that the brief names as showing what the work builds, whatever its kind, with the command that the brief gives for it, and hold what was built against what the artifact shows. Name each difference in the report, with the rule that asks for it: a rule goes before an artifact, and a difference that no rule asks for is found work. Name in the report each artifact that did not open."

### Requirement: A retry's words come last in fix@3 and chore@3

The code prompts of fix@3 and chore@3 SHALL put a retry's words, with what to do of a conflict, after everything else that they say, as change@14's prompts do. fix@2 and chore@2 SHALL keep their place for them.

#### Scenario: Sent back with words

- **WHEN** the code prompts of fix@3 and chore@3 are rendered with the words "the lint fails"
- **THEN** each gives the words after its way to stop short and its one way to ask, and nothing but what to do with them follows

#### Scenario: Not sent back

- **WHEN** they are rendered with no words
- **THEN** neither speaks of a stage sent back
