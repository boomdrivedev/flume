# Design

## Context

See proposal.md for why. Two accepted claims say what this change builds: `a-command-stage-runs-one-declared-command-in-place-of-an-agent` and `a-launch-carries-parameters-that-flume-never-reads`, with the term `parameters`. The statement's clauses 223 and 224 and its scenario S130 are the same rules as the suite's clause list numbers them. The list names them unbuilt today, under `COMMAND_STAGES`.

What flume has today, on this change's base:

- **One template.** `atoms::STAGE_TEMPLATE` is `stage@1.toml`. A launch passes it to the kinds seam's `read_statechart`, holds it as `ChartHeld.template`, and reads it back at each tick and each status. `chart_runs` refuses any `machine` but `stage`, and `stage_paths` finds the states that `stage` runs.
- **Sessions as stages.** `start_sessions` records one `StageHeld` for each session, its `ChartSession` naming its stage, its entry and its number, and its `declared` a `Stage` that the core builds. `start_stage` then claims and opens it, as any stage.
- **Every start is an agent's.** `claim` resolves the agent's settings through an agent profile, chooses an account, waits for room, fills the prompt, commits `StageStarted`, writes a `StartRecord`, and marks the stage `Starting`. `open` builds an `AgentCommand` through the agent seam, writes its `files`, and asks the stream's terminal to `open` it. The room's `queue` counts every live start against the host's bounds and its stream's.
- **No launcher.** An agent says it started through its own program's hook. Claude Code's SessionStart runs `flume ack started`, which compares the start's record from `Engine::start_record` with its environment and writes `started.json` in the place's own folder. Where they differ, it asks flume host to settle the place.
- **The terminals.** herdr starts an agent by `herdr agent start --kind <kind>`, and refuses a kind that it does not know. Rex allows `claude` alone. The printed command prints a line and reads every state as unknown.
- **A stage's end.** `stage_ends` reads `passed`, `sent-back` or `stopped` from a stage's sessions. A tick that fires `sent-back` counts it in `ChartStageHeld.send_backs` and keeps the found words in `ChartHeld.words`. The next recorded entry then takes those words.
- **The store seam.** It writes a file of a place's own folder (`write_file`), but reads none back.
- **Run ends.** A run's end is committed as `v1.StageEnded` with one of five outcomes. boomdrive-cloud's pin of flume's store schema marks version 1 spoken, at tree `6a023ffe`. So version 1 keeps its tree.
- **The launch.** `Launch` carries a brief and no parameters. `flume launch` reads `--brief-file` in `launch_at` and builds the engine in its own process, after it reaches flume host.

The claims this design relies on, beside the two above:

- the kinds: `a-statechart-kind-composes-the-templates-rules-and-atoms-flume-binds`, `each-atom-is-bound-to-one-operation-of-one-seam`, `flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition`, `flume-reads-and-runs-both-kind-formats-side-by-side`, `a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`, `nothing-from-outside-runs-unlocked`, `a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself`, `a-kinds-content-matches-its-locks-hash-at-each-launch`, `the-kinds-seam-gives-the-same-kinds-for-the-same-revision-and-changes-nothing`;
- the launch: `a-launch-makes-one-place-whole-or-leaves-nothing`, `a-launch-fixes-what-its-place-runs`, `flume-refuses-a-launch-that-asks-for-more-than-it-runs`, `a-prompt-is-filled-whole-and-never-sent-with-a-blank`, `a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`;
- the run: `flume-runs-in-a-place-only-its-readiness-teardown-agents-and-commands`, `flume-never-commits-merges-rebases-or-lands`, `flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`, `flume-runs-every-program-its-terminal-can-start-under-a-profile`, `each-agent-carries-an-identity-that-no-other-live-agent-carries`, `how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it`, `an-agent-stops-short-only-through-flume-with-its-starts-secret`;
- the terminal: `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`, `each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened`, `no-terminal-settles-a-place`, `when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there`, `code-outside-a-profile-names-no-tool`;
- the end and the caller: `a-deliverable-counts-only-when-made-since-its-stage-started`, `a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`, `a-retry-runs-the-stage-it-names-afresh-with-its-words`, `a-stop-ends-the-agent-and-nothing-else`, `status-reads-each-fact-where-it-lives-and-changes-nothing`;
- the store: `an-act-is-done-only-after-its-event-is-committed`, `flume-confirms-an-outcome-only-once-it-acted-on-it`, `each-leased-event-names-its-lease-and-each-act-runs-once`, `each-stores-events-have-one-schema-and-one-generator`, `each-stores-schema-is-closed-json-schema-one-folder-per-version`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission`, `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`, `the-cloud-leads-each-stores-schema`, `each-tool-offers-only-schema-versions-the-cloud-speaks`.

## Goals / Non-Goals

**Goals:**

- A kind that holds a command stage launches and runs as the two claims say, through the terminal, with no process of flume's as the command's parent.
- Every rule that flume holds for a statechart kind's stage of agents holds as before, and a place held before this change reads and runs as before.

**Non-Goals:**

- A command reported working past its stage's limit. A command stage names no limit, and its run is never stuck.
- A launch offered by the cloud carrying parameters. `v1.LaunchOffered` holds none, so the cloud's offer would need a version of its own. A caller on the host gives parameters by `flume launch --params-file`.
- The MCP server's `launch` tool taking parameters. It gains them in a change of its own, when a caller asks for them.
- A program checked against its package's hash at the run. The lock checks the package's content at each launch, and the run runs the file that the launch found.
- boomdrive-cloud's pin of version 2 and its mark as spoken. That is the cloud's change.

## Decisions

### 1. Both templates in one text

`atoms.rs` gains `command@1.toml` beside `stage@1.toml`, and `TEMPLATES`, the text of both, the stage template's first. A launch passes `TEMPLATES` to `read_statechart` and holds it as `ChartHeld.template`. The weir kinds profile and the fake kinds read every statechart kind of the templates' text into `Charts.templates`, by its name. A place launched before this change holds the stage template's text alone, which reads back as `stage` alone, so it runs as before (`flume-reads-and-runs-both-kind-formats-side-by-side`).

The command template reuses the stage template's atoms. Its region `run` starts at `working`, where `{ always = true }` performs `start_sessions` until `stage.started` proves it. `stage.end` moves it to the final state `passed` or `failed`. So the tick, its proofs and the snapshot change only by the word `failed` (`atoms::FAILED`) and the name `command` (`atoms::COMMAND`). `chart_runs` takes both names, and `stage_paths` finds the states of either.

- Not taken: a template with its own atoms, such as `run_command` and `command.exit`. Each atom is one operation of one seam, and the run is a start like any session's, so the stage template's atoms already name it.
- Not taken: one text for each template held apart. `ChartHeld.template` is one text today, and one text of both keeps a held place's form.

### 2. A command stage is read by the kinds profile, and judged by the launch

The weir profile reads `params.command` raw, as it reads `prompt` today, since weir's `Params` names neither. It gives `ChartStage.command` as a `StageCommand`, with the program and the arguments unfilled. The program is one of three things:

- `Repository(<path>)`: a word that holds `/`, in a repository's declaration, as its path from the repository's root, such as `.config/bin/move`. The profile checks the file at the base's revision, as for a prompt.
- `Host(<absolute path>)`: such a word in a launch's file or a package, as its path on the host. The profile checks that the file is present.
- `Named(<word>)`: a word with no `/`, which the host user's login environment finds.

A command stage's `agents`, `join`, `deliverables`, `prompt` and `on_fail` are read as for any state, so the launch can refuse them by name. `max_send_backs` is weir's own field, and is read as `send_back_limit`.

`chart_stage_runs` judges a command stage. The launch refuses the stage, naming it, in these cases:

- it has no command, or an empty one;
- its program is absolute or goes through `..`;
- a word names a part other than `{{params}}`;
- it gives a parameter of the stage template.

It also refuses where a word names `{{params}}` and the launch gives no parameters. A program that is absent is refused by the profile's read, as a prompt that is absent is.

- Not taken: the program copied into the place's folder as a material at the launch. A script that runs files beside it would break, and the lock already checks a package's content at the launch.
- Not taken: a bare name refused. The update ladder's move may be a tool on the host's `PATH`, and the command is still the kind's content, hashed with it.

### 3. The parameters are a file of the place's own folder

`Launch.params` holds the parameters' text, which `--params-file` reads whole. A file that is not UTF-8 refuses the launch, naming the file. `make_place` writes the text to `<folder>/params` with the store's `write_file`, once the place is made and before its held state's first write. It records `PlaceRecord.params`, the file's absolute path, or none.

- No event and no held field holds the text.
- A refusal after the write removes the folder with the place, as a failed make removes what it made.
- The tidy removes the folder, the file with it.
- `{{params}}` is filled with that path when a session is recorded. No other part is filled.

So flume reads no word of the parameters, and the command reads them whole (`a-launch-carries-parameters-that-flume-never-reads`).

- Not taken: the text in the held document or in an event. The cloud's store would then hold a caller's data, and a prompt part could reach it.
- Not taken: the text on the command's standard input. A command that the person watches in a pane has the terminal as its input.

### 4. A command's session carries its words; its start is no agent's

`ChartSession` gains `command`, the words with the program's path made absolute and `{{params}}` filled. A repository's program is joined to the place's location. Its `declared` stage delivers `commits`, has no prompt and no agents, and never repeats or hibernates.

`claim` takes a session with a command on a path of its own:

- It resolves no settings and chooses no account.
- It calls neither `must_wait` nor the account's choice, and fills no prompt.
- It takes the next identity and a fresh secret.
- It writes a `StartRecord` naming the program, no account, no mode and no session, and the digests of `FLUME_AGENT`, `FLUME_PLACE` and `FLUME_STAGE`.
- It marks the `StartHeld` `command`.
- It commits `StageStarted` as any claim does, before the start is written.

The room's `queue` counts no start marked `command`, and `start_waiting` never holds one (`how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it`).

`open` then writes the run's script and asks the stream's terminal to `run` it. It does not build its command through the agent seam. The command it gives is an `AgentCommand` with these parts:

- the program `/bin/sh`, with the script's path as its one argument;
- the environment `FLUME_AGENT`, `FLUME_SECRET`, `FLUME_PLACE` and `FLUME_STAGE`;
- no prompt and no kind;
- the script as its one file.

The core writes the file through `write_files`, readable by the host user alone. A terminal that refuses the run, or a run that never comes up, fails the run with the terminal's words, since the command stopped with no exit recorded.

- Not taken: a command session that waits for room as an agent's does. A run is no agent, and the claim forbids that it count against its stream's room.

### 5. The run script, the launcher and the exit

The script is `ran/<identity>/run` in the place's own folder. The core writes it, and a pure function makes its text from the launcher's path, the run's folder and the command's words. Each word is single-quoted, with `'` written as `'\''`, so no shell reads any of it. A unit test runs the script's words through `/bin/sh` and gets the words back as given. The script does three things:

1. It runs `<launcher> ack launched -- <words>` inside braces that write `$?` to `ran/<identity>/code`, with both of the braces' streams piped through `tee ran/<identity>/output.log`. The person who watches sees the output, and the folder keeps it whole.
2. It then ends by `exec <launcher> ack exited "$(cat ran/<identity>/code)"`.
3. A script that is killed tells nothing. The terminal then reads the run stopped with no exit recorded.

`flume ack launched` is flume's launcher (`flume-runs-every-program-its-terminal-can-start-under-a-profile`):

- It reaches flume host, and takes `FLUME_AGENT` and `FLUME_SECRET` from its environment.
- It asks `Engine::launched(identity, secret, env)`. The engine compares the start's record with the launcher's environment, as `ack started` compares an agent's: each variable by its digest, and the program by its path. It writes the word to `ran/<identity>/launched.json` through `write_file`: the time, whether the start matched, and each variable that differed, by name alone.
- Where the start matched, the launcher removes `FLUME_AGENT` and `FLUME_SECRET` from its environment and becomes the program by `exec`. So the command's parent is the script's shell, and no process of flume's runs it. The command cannot speak as its start: it cannot stop short, and it cannot ack.
- Where the start differed, the launcher runs nothing and exits 125.

`flume ack exited <code>` asks `Engine::exited(identity, secret, code)`. The engine takes the secret against the start, and writes `{"exit": <code>}` to `ran/<identity>/exit.json`. The ack then asks flume host to settle the place, as the plugin's hooks do. The script is the start's own program, not the terminal or a plugin of the terminal, so this is a run telling flume that it ended, as an agent's quiet does (`no-terminal-settles-a-place`).

- Not taken: the launcher as the command's parent, which writes the exit and the output itself. The claim forbids that a process of flume's runs the command.
- Not taken: the terminal reading the exit and the output. No terminal profile reads a program's whole output or its exit through the seam, and the printed command reads nothing.
- Not taken: `script` for a pseudo-terminal under the command. Its flags differ between BSD and util-linux, so the command's output goes through a pipe, and a program that checks for a terminal sees none.

### 6. A run's end is read from its records

A session whose start is marked `command` is stepped by `read_run`, in a new `crates/flume-core/src/command.rs`, in place of `deliver` and `read_end`. It reads `launched.json` and `exit.json` through the store's new `read_file`, and the run's state through the terminal that opened it, as for an agent. It then takes the first of these that holds:

- an exit 0, and `history.holds_since(start_head)` at the settle's head: **delivered**;
- any other exit, or exit 0 with nothing committed: **failed**;
- a launcher's word that the start differed: **failed**;
- a launcher's word that the start matched, and no exit: **begun**;
- the terminal reads the run stopped, and no exit is recorded: **failed**;
- otherwise the run stays as it stands. An unknown reading fails nothing (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`).

At each end, the run's pane or block is closed, as an agent's is at its end. The output stays in the folder.

`StageState::Failed`, the word `failed`, is an end of a run: `ends_a_run` and the store's outcomes take it. Its `StageEnd` carries `ran`, a `Ran` holding the exit (none where none was recorded) and the output's path. Its words name the session and how it ended, such as "`main.move#1/1` exited with 2; its output is at `<path>`". They never hold the output. The end is recorded once, and delivered to the place's recipients by `ends.rs` and `deliveries.rs` as any end is. Status gives `ran` with the session.

### 7. `stage.end` of a command stage, and the failure's words

`stage_ends` reads a command stage from its one session. A delivered session gives `passed`. A failed session gives `failed` where both of these hold:

- the stage's state has a transition whose guard reads `{ final = "failed" }`, which the tick reads from the statechart read back at that tick;
- the failures taken, `ChartStageHeld.send_backs`, are fewer than its `send_back_limit`, flume's `send_backs` default where it names none.

Otherwise it gives nothing. A stopped session gives nothing too, so the stage waits for a retry or a drop.

When the tick fires `failed`, it counts it in `send_backs` and keeps the failure's words in `ChartHeld.words`, as it does for `sent-back`. A recorded entry takes the words only where its sessions run agents, so the words reach the next stage of agents.

Where a command stage's session failed and its template region is still `working`, status's `chart_waiting_on` gives `Waits::Failed`, a new wait on the caller, with the failure's words. A place waits there from the end's time, and stalls after five minutes as for any wait (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

- Not taken: `failed` read whatever the kind's transitions say. A kind with no transition from `failed` would leave the template region final and the kind's state unmoved, with nothing to wait on and nothing that a retry could run again.
- Not taken: a launch refused where no transition reads `failed`. The claim lets a place wait on its caller for a failure that no stage takes, and a kind with no fix stage is such a kind.

### 8. A retry and a stop of a command

`retry_answering` takes a command stage by its session's name, and `retry_chart_stage` by its path, where the path is a command stage's.

- A retry with words is refused, naming the session as a command stage's, since a command takes no prompt.
- A retry with no words ends a run that works with no force, then calls `start_stage` for the session. Its next start commits its own `StageStarted` and runs the command from the place's head.
- `stop` ends a working command's run with no force. The session reads `Stopped`, which is no run end, and `stage_ends` gives nothing, so the stage neither ends nor moves on (`a-stop-ends-the-agent-and-nothing-else`).

A force guards an agent's work at its quiet, which a command does not have.

### 9. The seams and their profiles

These are the seam changes, each with its profiles:

- **The terminal seam's `run`** (`crates/flume-seams/src/terminal.rs`). It takes the place, the folder, the command, the identity, where to open it, and the session, and it answers `Opened`. Its default refuses with "the terminal runs no command". `state`, `screen`, `close` and `tidy` reach a run by its identity, as they reach an agent. No tool is named outside a profile (`code-outside-a-profile-names-no-tool`).
  - **herdr** (`crates/flume/src/profiles/terminal/herdr/mod.rs`) makes the pane as `open` does, with the cwd, the environment and the pane shell that sets flume's `PATH`. It waits for the shell's prompt, then runs `herdr pane run <id> <line>`. The line quotes `/bin/sh` and the script's path whole. It never calls `agent start`, and it checks no kind. It records the pane as for an agent. Its state is the pane's: stopped once the pane is gone or the shell is foreground again.
  - **Rex** (`crates/flume/src/profiles/terminal/rex/mod.rs`) writes its start script with the run's program and arguments, and checks no agent kind. Its state is the block's.
  - **The printed command** (`crates/flume/src/profiles/terminal/printed/mod.rs`) prints the run's line, with its environment file beside it. A person runs the line in the place. Its state is unknown.
  - **The fake** logs `run <identity> <location>` and keeps the command. It reads the states that a scenario scripts.
- **The store seam's `read_file`** gives a file of a place's own folder by its absolute path, and none for one that is absent or outside the folder. It is implemented by the state directory's profile (`crates/flume/src/profiles/store/state_dir/mod.rs`) and the fake.
- **The host's `launcher`** is flume's own executable by its absolute path: `std::env::current_exe` on the real host, and `/host/bin/flume` on the fake.

The profile that runs a stage's terminal is chosen as for any start, from the host's display for the stream, by the resolver.

### 10. Version 2 of the store's schema holds `failed`

`crates/flume-events/schema/v2/` holds two files:

- `StageEnded.schema.json`, with `boomdrive.host.report`, version 1's five fields, and examples, a `failed` one among them;
- `shared.schema.json`, with `run_id`, `lease`, the time, and `outcome` as version 1's five words and `failed`.

`weir schema gen` writes `src/generated/v2.rs` beside `v1.rs`. The binary is built from weir at the revision that the workspace's weir crates take, `4ab932dba7e9e4f0b9631b481fa0da7fd7dc59d3`, and the test `the_generated_rust_is_what_weir_writes` holds both files alike.

- `Event` gains `V2StageEnded`.
- The fold of a place's events in `places.rs` reads a run's end of either version.
- `drive::stage_ended_of` builds `v2.StageEnded` for a `failed` end and `v1.StageEnded` for every other.
- The join in `joined.rs` reads `failed` back as `StageState::Failed`.
- The LiveStore profile and flume host's commit ask take `v2.StageEnded`.

Version 1 keeps its tree, which the cloud's pin names (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).

- Not taken: a failed run committed as `lost` or `ended-short`. A run's outcome is status's word for its end, and the claims tell a failed command stage apart from a lost stage and from a stop-short.
- Not taken: all of version 1 copied into version 2. A cloud that speaks version 1 alone then refuses only a failed command's end, and nothing else that it reads today changes.

### 11. The suite and the site

The command stages' scenarios live in a new `crates/flume-conformance/src/engine/command_stages.rs` and cite 223, 224 and S130. `clauses.rs` then lists them as built: `COMMAND_STAGES` and its entries leave `unbuilt`.

The kinds guide gains a section on command stages, and the commands reference gains `--params-file`, `ack launched` and `ack exited`.

### Claims that bind the files

- `crates/flume-core/src/launch.rs`, `chart.rs`, `start.rs`, `room.rs`, `acts.rs` and the new `command.rs`: the claims of the run, the end and the caller above.
- `crates/flume-seams/src/terminal.rs`, `store.rs` and `host.rs`, with their profiles and the fakes: the terminal's claims and `a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`.
- `crates/flume-events/schema/`: the store's claims.
- `crates/flume/src/profiles/kinds/weir/mod.rs`: the kinds' claims.

This design departs from no claim.

## Risks / Trade-offs

- [The cloud does not yet speak version 2] → Until boomdrive-cloud's pin marks version 2 spoken, a host whose command fails commits an event that the cloud does not take, and that drive's sync to the cloud is refused for it. Only a place that runs a command stage writes version 2. This change lands on its bolt, which reaches main only once the cloud's pin moves (`each-tool-offers-only-schema-versions-the-cloud-speaks`).
- [The command's output goes through a pipe] → A program that checks for a terminal prints as it would to a file. A person still watches it in the pane, and the folder keeps it whole. A command stage runs no interactive program, since nothing in it would answer.
- [A repository's program is read from the place's head, not the base's revision] → An earlier stage may change the program. It is the repository's own content, as the code that the program runs is, and the launch checked that it was present at the base.
- [A run that a person never starts under the printed command] → It stays starting and fails nothing, since an unknown reading fails nothing. Status gives the printed line, and a stop or a retry acts on it.
- [herdr's `pane run` types the line into the pane's shell] → The line holds only `/bin/sh` and the script's path, quoted, so the shell reads none of the command's words. Those words are in the script, each quoted.

## Migration Plan

Nothing to migrate. A place held before this change holds the stage template's text alone, no parameters and no start marked `command`, and runs as before. A rollback leaves a place of a command stage unread by an earlier flume, which refuses the template `command` at the place's next tick and records that failure. An earlier flume does not read a `v2.StageEnded` that a drive's store holds, so a rollback suits a host whose command stages have not failed.
