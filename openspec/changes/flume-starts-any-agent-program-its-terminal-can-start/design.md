# Design

## Context

See proposal.md for why. The claim this change builds is `flume-runs-every-program-its-terminal-can-start-under-a-profile`, with the terms `common-profile` and `degraded`. The suite's clause list numbers the same rules 170 to 174 and S71 to S75 and names them unbuilt under `PROFILES`.

The bolt at 9aa0dff built them in five changes, each archived there under `openspec/changes/archive/2026-11-18-*`. Its code is the reference for this build: `git diff 967b4fc5b 9aa0dff -- <path>` shows what it did to a file, and `git show 9aa0dff:<path>` shows a file it added. Main has the same shape as the bolt's base in most of the files that the bolt touched, so most of its code applies in place:

- **Settings** (`crates/flume-core/src/settings.rs`). `Engine::resolve`, `agent_for`, `resolution`, `mode_for`, `effort_taken` and `own_refused` are as the bolt found them. `Resolution` holds `resolved`, `agent` and `mode`, and no model or effort. `Settings::model` and `Settings::effort` (`crates/flume-seams/src/kinds.rs`) are plain strings. `Layer::Account` exists and names only an account's variables. `crates/flume/src/mode.rs` reads a `ModeSetting` for the weir profile, the host's configuration and a role's entry. `--agent` builds a table only for `mode.<program>`.
- **The resolver** (`crates/flume/src/profiles.rs`). `BuiltIn::agent` binds `claude` alone. `DEFAULT_PROGRAM` is `claude`. The conformance world's default program is `agent`.
- **Accounts** (`crates/flume-core/src/accounts.rs`, `room.rs`). `choose_account`, `AccountRoom::usable`, `PoolRoom::usable`, `runs`, `strategy`, `affinity_after` and `pool_runs` each take one program. `Waiting` holds one program. `Affinity` (`crates/flume-seams/src/store.rs`) has no last program.
- **The start** (`crates/flume-core/src/start.rs`). `claim` sends a command stage to `claim_run`, resolves the stage, chooses the account, asks carry, commits `StageStarted` to the drive store and records the start. `open` builds the command through `Agent::command`, writes its files and asks the terminal to open it. Nothing asks the terminal whether it starts a kind. `launch.rs`'s `make_place` resolves every stage and runs `pool_runs` before it creates the place.
- **The readings.** `read_agent` and `state_of` in `reading.rs`, `deliver_reading` and `begun_after` in `deliver.rs`, `hand` in `acts.rs`, `stop_words` in `agent_acts.rs`, `Engine::asking` in `line.rs`, `read_out` in `reading.rs` and `place_status_read` in `status.rs` each ask the agent seam for started, received, asking, own work, ended or last words. A statechart place reaches the same functions through `chart.rs`'s `step_session`. A start begun otherwise is kept in `HeldState.unsettled` by `read_unsettled` (`unsettled.rs`) and ended once quiet.
- **The held state** is still a document written by compare-and-set through `Engine::update`. The drive store's events carry no field of a start, so a new optional `StartHeld` field needs no event and no schema change. `StartHeld.asking_since` is written by `read_end` from the profile's asking. `HeldState.waiting` is the move a place waits on its caller for, which is unrelated.
- **The launcher.** Main already has flume's launcher, for command stages alone. `Engine::launched` (`command.rs`) finds a live command start by identity and secret. It compares each variable's digest, and the program by its string. It writes `LaunchedWord` (`at`, `matched`, `differed`, `program`) to `ran/<identity>/launched.json` through `Store::write_file`, which overwrites. `launch_command` (`crates/flume/src/commands/mod.rs`) runs it and execs the program with `FLUME_AGENT` and `FLUME_SECRET` unset. `Host::launcher` names flume's own executable. The store has no write-once write.
- **The terminals.** herdr's `open` links the kind's name in `<folder>/herdr/<digest>/bin` to the program's absolute path, and checks the pane's foreground by `pane process-info` (`runs`, `runs_now`). Its `KINDS` holds herdr 0.9.5's 24 kinds. Rex opens `claude` alone. The printed command prints a line.
- **Status.** `AgentStatus` and `EffortStatus` live in `crates/flume-core/src/answer.rs`. The person's form is `agent_lines` and `agent_line` in `crates/flume/src/commands/print.rs`.

The claims this design relies on, beside the one it builds:

- the agent and its settings: `the-agent-seam-answers-from-the-programs-own-record-or-says-unknown`, `an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order`, `a-model-and-an-effort-are-the-programs-own-words-passed-as-written`, `an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly`, `a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key`, `an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order`, `claude-codes-standing-prompt-goes-by-a-file-of-the-starts-own`, `an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment`, `each-prompt-gives-its-agent-the-one-way-to-stop-short`, `an-agent-stops-short-only-through-flume-with-its-starts-secret`, `each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`;
- the start: `flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`, `a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`, `a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name`, `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`, `each-agent-carries-an-identity-that-no-other-live-agent-carries`, `every-act-of-flume-is-safe-to-repeat`;
- the readings: `flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`, `a-message-reaches-a-waiting-agent-or-nothing-at-all`, `flume-never-ends-an-agent-that-is-not-quiet-unless-forced`, `flume-answers-for-an-agent-only-whether-it-may-work-in-the-place`, `a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended`, `a-lost-stage-waits-for-its-caller`, `a-settle-reads-only-the-places-where-something-is-pending`, `flumes-list-answers-at-once-from-the-held-state`;
- the launch: `flume-refuses-a-launch-that-asks-for-more-than-it-runs`, `a-launch-makes-one-place-whole-or-leaves-nothing`, `the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`;
- pools: `accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one`, `flume-chooses-an-account-at-each-start-under-the-room-lock`, `an-intents-agents-keep-to-one-account-for-each-program-while-it-is-usable`, `a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another`, `an-account-past-its-threshold-takes-no-new-start`;
- the seams and the tree: `code-outside-a-profile-names-no-tool`, `a-profile-implements-its-seams-interface-and-nothing-of-the-core`, `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`, `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`, `no-terminal-settles-a-place`, `one-conformance-suite-holds-every-profile-to-flumes-contracts`, `a-fake-is-proved-by-its-seams-suite-alone`, `tools-at-their-pinned-versions`, `a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`;
- status: `status-gives-each-fact-of-each-place-with-where-it-came-from`, `status-reads-each-fact-where-it-lives-and-changes-nothing`.

## Goals / Non-Goals

**Goals:**

- A stage of any program herdr starts runs through: it is taken at the launch, started through flume's launcher, sent its prompt on the turn the terminal sees, read quiet from the terminal, and delivered.
- No degraded part is read as a built one, and status names each.
- The core names no program and no terminal, and no profile reads a terminal or the core.
- A place or an affinity held before this change reads and runs as before.

**Non-Goals:**

- Each entry's flags for a program whose release the tree does not pin. Codex, Gemini CLI, Copilot CLI and OpenCode each come with the change that pins their release and reads its help in a `check-tools` test.
- The plan part and the usage part. Each joins the parts with the change that adds it to the agent seam, as the plan stage's and the standing prompt's changes do. S72 tells of a plan stage, so it moves to the plan stage's change.
- Rex starting any kind but `claude`. Its `open` keeps refusing one, so it never runs the launcher.
- The prompt carried as an argument under the printed command. The printed command reads no turn and sends nothing, so a stage of such a program stays starting there.

## Decisions

### 1. One change, in the bolt's order

The tasks build the bolt's five changes in its order: the parts, the entries and settings, the launcher, the terminal readings, and the pool's program. Each step leaves the suite passing, since each part a profile does not yet build answers the seam's lesser way until the step that reads it.

- Not taken: merging main into the bolt. Main is hundreds of commits past the bolt's base and has changed most of the files the bolt touched.
- Not taken: five changes again. One change lands the claim whole, so no host on main runs a program that is taken but never begins.

### 2. Sixteen parts, read from one declaration

`crates/flume-seams/src/agent.rs` gains `Part`, `Parts` and `Agent::parts()`. A profile names the parts it builds, and every other part is degraded. `Part::ALL` holds sixteen, in this order: started, received, asking, own work, ended, last words, spent, windows, send-back, guard, on-quiet, deliver, mode, instructions, carry and own settings. Each serializes to its snake-case word. Each gives its name and how flume reads it where its profile does not build it, naming no tool:

| part | read where its profile does not build it |
|---|---|
| started | read from flume's launcher, started once the terminal reads the program running in the process its word names, waiting |
| received | read from the terminal, received once it sees the turn the sending began, the agent working or asking, within 60 seconds |
| asking | read from the terminal, asking while it reads the agent waiting on a question |
| own work | read from the terminal, none once two settles a minute or more apart read the agent waiting, and running until then |
| ended | read from the terminal, ended once it reads the agent stopped |
| last words | read from the terminal, what it shows of the agent |
| spent | unknown, so the account it runs under is never recorded spent |
| windows | unknown, so the account it runs under has no reading |
| send-back | not offered, so it may go quiet with its deliverable missing |
| guard | not offered, so nothing refuses its submitting, merging or pushing its place's branch |
| on-quiet | not offered, so the host's watch, or a command where none keeps watch, settles its place |
| deliver | not offered, so words reach it by the terminal's send while it waits |
| mode | recorded and not compared with the mode it began in |
| instructions | not passed, so instructions given for its program are refused |
| carry | not offered, so a stage whose agent stopped at its account's usage limit starts afresh |
| own settings | none reserved and none taken, so own settings given for its program are refused |

`parts()` builds none by default, so a profile that declares nothing shows every part degraded. `send_back`, `on_quiet`, `deliver`, `reports_windows` and `mode_read_back` become the seam's provided readings of `parts()`. Claude Code's profile, the fake agent and each stand-in implementation of the seam drop their own answers to them. Claude Code's profile names each of the sixteen in turn, so a part added later is built for it only by the change that builds it. The agent seam's scenario "a profile's answers agree with its parts" holds every profile the suite runs.

The claim lists started among the parts a profile may degrade, read through flume's launcher, so started is a part. The core starts a program through the launcher exactly where its profile does not build started (decision 9), and needs no other mark.

`deliver` is a part since main gained it after the bolt: a profile that offers no deliver part has its words handed by the terminal's send, which is a lesser way, and status names it.

`instructions` is a part since the common profile names no way to give its program the settings' instructions, which Claude Code passes as its standing prompt's file. The core refuses instructions given for a program whose profile does not build the part, at the launch and at each start, in the words that refuse own settings, naming the program, the stage and the layer. This follows `flume-refuses-a-launch-that-asks-for-more-than-it-runs`.

- Not taken: the bolt's thirteen parts and a separate `Agent::launches`. The claim names started a part, and one declaration answers both.
- Not taken: instructions passed to no program and named only in status. That would run a stage without the instructions a layer asked for.
- Not taken: instructions typed as the first prompt's head. The standing prompt is its own layer, and a program's turn would then hold it as words of the prompt.
- Not taken: each profile writing its own words for a degraded part. Two profiles could then describe one reading two ways.

### 3. One table of entries

`crates/flume/src/profiles/agent/programs.rs` holds `PROGRAMS`, one `Program` per herdr kind in `KINDS`' order: `name`, `kind`, and a way to pass a model, an effort and each mode, none where no way is checked against the release the tree pins. `entry(name)` finds the entry that a program's name or path names, by the path's file name. `BuiltIn::agent` binds `claude` to Claude Code's profile, every other entry to `agent::common::Common` over its entry, and any other name to nothing. The table is code, and a unit test holds it to herdr's `KINDS`. The tree pins Claude Code alone, so the other 23 entries hold their name and kind and nothing more, and the common profile refuses every model, effort and mode for them in words naming the program: "the entry for `amp` names no way to give it a model".

The no-tool check keeps its words. The 23 names include `cursor`, `pi` and `amp`, words that Rust and prose use, so a check of words would refuse `std::io::Cursor`. The table is the one place the names are listed, and its test holds it to herdr's kinds.

- Not taken: a file of entries read at start. An entry mapping `edits` to a program's full-access flag would run every agent of it wider than asked, and nothing would check it against a release.
- Not taken: pinning Codex, Gemini CLI, Copilot CLI and OpenCode now. Each is a tool that `devenv.nix` fetches for every host that runs the gate, and each flag needs a `check-tools` test of the pinned binary.

### 4. A model and an effort per program

`crates/flume-seams/src/kinds.rs` gains `PerProgram`, `One(String)` or `Programs(BTreeMap<String, String>)`. It serializes as the string or the object it was written as, so a held state written before reads its model and effort unchanged. A table that names no program is refused where it is read. `entry(program)` gives the agent's value, and `written()` gives the form that status and refusals name, `opus` or `{ claude = "opus", codex = "gpt-5.5" }`. `Settings::model` and `Settings::effort` become `Option<PerProgram>`, each still taken whole by `Settings::under`. `PerProgram` takes `From<&str>` and `From<String>`. The mode keeps `ModeSetting`, whose bare word is one of flume's four.

One reader, `crates/flume/src/per_program.rs` beside `mode.rs`, reads `model` and `effort` from TOML for the weir profile's `map_agent`, the host's agents tables and a role's entry. `--agent [<stage>.]model.<program>=<name>` and `effort.<program>=<word>` build one table per stage, as `mode.<program>` does.

### 5. The core takes the agent's entry and asks its profile

`Engine::resolution` resolves the agent's model and effort as it resolves its mode: the setting the first layer gives, its entry for the agent's program by `program_name`, then the profile asked. A table naming no entry refuses in the mode's words: "the stage `code`'s model `{ codex = "gpt-5.5" }`, from the layer `host-kind`, names no entry for `claude`". The agent seam gains `model(&self, name) -> Result<(), String>`, refusing every name by default, and `kind(&self) -> Option<&str>`, none by default. `Resolution` gains `model` and `effort`, the entries taken. The settings a claim hands `Agent::command` hold those entries as `PerProgram::One`, so a profile reads one name and one word. The start's record keeps the settings as the layers wrote them, with `from` naming each layer, so status gives the table beside the entry passed. The launch asks at every stage before anything is made, and a later start asks again, under the host's layers as they stand.

### 6. The common profile

`crates/flume/src/profiles/agent/common.rs` holds `Common`, built over an entry and the absolute path of the running binary, as Claude Code's profile is. Its command runs the program the settings name in the place: its entry's flags for the settings given, which no entry names now; the account's environment with `FLUME_AGENT`, `FLUME_SECRET`, `FLUME_PLACE` and `FLUME_STAGE` over it; its entry's kind; and no prompt argument, folder-trust question or file. Its way to stop short names `flume needs` by the binary's absolute path. It builds no part, so every reading answers as the seam's default, and the core reads each part the lesser way.

### 7. herdr's integration, asked at the launch and at each start

The terminal seam gains `starts(&self, kind, env) -> Result<(), String>`, every kind by default. herdr's profile holds `INTEGRATED`, `omp` and `mastracode`, the kinds whose state herdr 0.9.5 reads only through its integration. For one of them it runs `herdr integration status` within its bound, under the login environment with `env` over it, and reads the kind's line, `<name>: <state> (<path>)`. `not installed` refuses, naming `herdr integration install <kind>`. A status that does not answer within the bound, or holds no line for the kind, refuses in herdr's words. Any other state starts it. Every other kind starts with no call. The launch asks the stream's terminal of each stage's kind with no account's environment, before anything is made. Each start asks under the chosen account's environment, since an account's environment may move a program's home, where herdr installs the integration.

- Not taken: refusing in herdr's `open`. That comes after the place is made.

### 8. Status

`AgentStatus` gains `model`, given only where a layer gave one: `name` as written, `layer`, `entry` (the program whose table entry it took, none for a name given whole) and `passed`. `EffortStatus` gains `entry` the same way. `AgentStatus` gains `degraded`, each a `DegradedPart` with its `part` and `read` in the parts' order, left out where empty, read through the seam from the profile that binds the start's program. The program an account named reads from `account` in `settings.from`, with no new field. The person's form gives ", on the model opus (from launch)", ", the entry claude, passed as opus" for a table, and a line `    <name> degraded: <read>` for each degraded part. The JSON form only gains fields.

### 9. One launcher for a command's run and an agent's start

Where an agent's profile does not build started, the core's `open` sets the command's new `launcher` words to the host's launcher and `ack launched --`, after `Agent::command` builds it. The profile names no launcher, and the core names no tool: the launcher is flume's own executable.

`Engine::launched` takes any live start, a command's run or an agent's, by identity and secret. It compares as it does today, with two changes:

- **The program.** The launcher finds the program it is given as the command finds it, a path as given or the first file of that name on its `PATH` that is not its own binary. It passes `Engine::launched` the found path and that finder. The core compares the record's program, found by the same finder, with it. The start's folder leads herdr's pane `PATH` with the kind's name linked to the launcher, so a name found first would be the launcher itself. A command's run passes the program as recorded, so both find the same file, as the string comparison did.
- **The word.** `LaunchedWord` gains `pid`, the process the launcher becomes, left out where none. The word is written once, by the store's new `create_file`, which writes only where no file stands and gives the text that stands otherwise. A second launcher under one start writes nothing, runs nothing and exits non-zero, naming the process the first became.

`launch_command` becomes the program for an agent's start with `FLUME_AGENT` and `FLUME_SECRET` kept, since the agent stops short through flume with them. A command's run still unsets them. Where the start's record differs, an agent's launcher asks flume host to settle the place through `crate::served::settle`, as Claude Code's `began_otherwise` does, since no `ack exited` follows. The word stays at `ran/<identity>/launched.json` for both.

- Not taken: the bolt's second launcher in `profiles/agent/launcher.rs`, writing `launched/<identity>.json` itself. Two launchers would do one thing two ways.
- Not taken: the common profile reading the word. The word is flume's own, not the program's, so started is degraded and the core reads it, as it reads a command's run.
- Not taken: a word read, then written. Two launchers under one start could both find none.

### 10. The terminal reads the process an agent's program runs in

The terminal seam gains `program_process(&self, agent) -> ProgramProcess`: `Runs { pid }`, `Nothing`, or `Unknown { why }`, unknown by default. herdr reads it by `pane process-info --pane <id>` within its bound: the foreground process that `runs_program` reads running the program its open checked, which `open` now keeps in its record by its absolute path. A record written before names none, and reads unknown. herdr's `open`, where the command carries launcher words, links the kind's name to the launcher's program and passes the launcher's arguments, the program's absolute path and the command's arguments, so the shell runs `<kind> ack launched -- /abs/amp …`. The printed command's line puts the launcher's words before the program, by its name as the settings give it.

- Not taken: the check made once inside `open`. It would miss a program run by hand after `open` returned.

### 11. The core reads a launched start in one place

`reading.rs` gains `Engine::started` and `Engine::began_otherwise`, which take the place of every `agent.started` and `agent.started_without` the core reads: in `read_agent`, `deliver_reading`, `begun_after`, `hand` and `stop_words`. For a profile that builds started, each gives the profile's answer. For one that does not, each reads the launcher's word with `Store::read_file`:

- **started**: no where no word stands or it names a difference; otherwise the terminal's `program_process` for the start's agent. It is yes where the program runs in the word's process and, until the start's prompt is first sent, `state_of` reads the agent waiting; no where it runs in no process, in another, or not yet waiting before its first prompt; and unknown where the terminal cannot read it. An agent at work on its prompt is so never read foreign for working.
- **began otherwise**: the word's differences, as `Unsettled` with each variable and the program; else, with the word's process read, the terminal reading the program in another process, as `Unsettled { process: true }`. `read_unsettled` then keeps it in `HeldState.unsettled` and ends the agent once quiet, so the reading need not hold at every settle.

`Unsettled` gains `process`, left out while false, whose words name no process's id.

- Not taken: the agent profile asking the terminal. That would put a terminal's reading inside an agent profile.

### 12. The other degraded readings, each in one place

`reading.rs` gains one reading for each part the core reads from the terminal, used wherever the core reads it now:

- **asking.** `Engine::read_asking`: the profile's answer where it builds asking, else the terminal's state, asking as yes, unknown as unknown, and anything else as no. It takes the place of each `agent.asking` read in `read_agent`, `deliver_reading`, `hand`, `hand_by_take`, `stop_words`, `batch.rs`'s `take` and `line.rs`'s `Engine::asking`. In the line, which reads no terminal, a profile that does not build asking is read from `StartHeld.asking_since`, which `read_end` now writes from `read_asking`.
- **state.** `state_of` reads the terminal's asking as asking where the profile's mark says so, as now, or where the profile does not build asking, and as unknown otherwise. It reads the terminal's unknown as stopped only where the profile builds ended and its record says the session ended.
- **own work.** `Engine::read_own_work`: the profile's answer where it builds own work. Otherwise it is none where the agent is read stopped, or waiting with the start's `waiting_read` a minute or more from first to last; running where it is read working, asking, or waiting short of that; and unknown where its state is unknown.
- **last words.** `Engine::read_last_words`: the profile's answer where it builds last words, else what the terminal's `screen` shows of the agent, trimmed as a dialog's words are, none where it shows nothing. It takes the place of `agent.last_words` in `read_out` and `place_status_read`.
- **received.** Where the profile does not build received, `deliver_reading` sends the prompt, and `hand` sends a message's words, by the terminal's new `send_watching` with `RECEIVED_WITHIN`. `Began` reads it received at once: the prompt's `received_at` and the start's `begun_at` are the time it answered. Otherwise a reading within 60 seconds of the last sending that finds the agent working or asking reads it received, since the agent was read waiting and not asking when it was sent. Otherwise it is sent once more after the 60 seconds, as for any prompt. Such a start names no record, so `own_record` reads it its start's. Main's `deliver.rs` already has a free function `received_now`, so the new reading takes another name.

`StartHeld` gains `waiting_read: Option<WaitingRead>`, with `since` and `at`: when a settle first read the agent waiting, and when one last did. It is left out of the JSON while none. `HeldState.waiting` is another thing, so the field is not named `waiting`. `settle_place` (`settle.rs`), before its steps, reads each live start whose profile does not build own work. Where `state_of` reads its agent waiting, it writes `waiting_read` with `since` kept, or now where none, and `at` now. Any other reading clears it. Every sending to the agent clears it. Running once per settle covers simple and statechart places alike. Status, the list and a wait's own readings write nothing. A wait while no caller keeps watch runs `settle_pending` between its readings, and those settles record it as every settle does (`a-settle-reads-only-the-places-where-something-is-pending`), since without them an agent whose profile does not build own work would never read quiet while no host watches.

The terminal seam gains `send_watching(&self, agent, text, within) -> SentWatching`: `Began`, `NotSeen { why }`, or `Refused { reason }`. Its default refuses, with `NO_TURN`, "the terminal reads no turn a sending began". herdr's finds the pane as `send` does, sends `agent send-keys <pane> ctrl+c`, then `agent prompt <pane> <text> --wait --until working --until blocked --timeout <ms>` under a bound of `within` and its `PAST_TIMEOUT`. An answer is `Began`. `agent_prompt_stalled` and `timeout` are `NotSeen` in herdr's words. Anything else is `Refused`.

- Not taken: one part, "read from the terminal", for the five. A profile that reads its program's asking but not its own work would have no way to say so.
- Not taken: a flag on `send`. That would change every terminal profile and fake for one reading.
- Not taken: `first_quiet` for own work. It counts from a reading already quiet.

### 13. A pool's account names the program of a stage whose layers name none

- **The layer.** `Engine::resolve` takes the program an account names. Where a layer above the default names the program, it stands; where only the default does and an account's program is given, that program stands with its layer `account`. `Resolved::names_program` says whether a layer above the default names one.
- **The programs that can run a stage.** `Engine::runs_on(place, stage, programs)` resolves the stage once for each distinct program of the pool's accounts, in the pool's order, through `resolution`'s own checks: a profile binds it, and it takes the mode, model, effort, instructions and own settings given. It answers each program with its resolution or the words that refuse it, so the choice, the wait, the refusal and the start read one answer.
- **The choice.** `AccountRoom::usable`, `PoolRoom::usable`, `runs` and `strategy` take the programs that can run the stage, one where a layer names it. For a stage whose layers name none, `choose_account` takes the conversation's account first while it is usable and its program can run the stage; then the affinity's account for the intent's last program, under the same conditions; then the strategy's choice. A stage whose pool holds no account that can run it is `Choice::NoAccount`, naming the stage, the pool and each program with why.
- **The affinity.** `Affinity::last`, an optional program left out while none, is written with the affinity at every start with a pool.
- **The start.** In `claim`, a stage whose settings name a program, or whose stream has no pool, runs as today. Otherwise it reads the programs that can run it, chooses among their accounts, and takes the chosen program's resolution. The terminal is asked whether it starts that program's kind under the account's environment. A start after a spent, lost or hibernated agent asks carry only where the chosen account runs the earlier start's program. Otherwise its conversation stays, with the words that the account chosen runs another program.
- **The queue and the launch.** Each `Waiting` holds the programs that can run it, read once per queue reading, and `Queue::runs` and `Queue::wants` read them. The launch reads such a stage by `runs_on` over the declared pool and is refused, with nothing made, where no program can run it.
- **The preview.** `prompt` asks `choose_account` what a start would choose now, writing nothing, else takes the first account in the pool's order that can run the stage, and fills with that program's profile. The fake agent gains a scripted way to stop short, so a scenario can see which profile filled it.

- Not taken: dropping the program from `Defaults`. Status would have no layer to give for it.
- Not taken: the terminal's start among what makes an account usable. herdr answers only by a call under each account's environment, which the room lock would hold for every account of the pool.

### 14. The fakes and the suite

The fake agent's `parts()` follows its scripts (`seam-fakes`). Its new scripts are `take_no_model`, `pass_no_instructions`, `start_through_the_launcher`, `reads_from_its_terminal(parts)` and `stop_short_as(words)`. Its harness gains `offering_no_hooks`, `starting_through_the_launcher` and `reading_from_its_terminal`, beside `carrying_none`, `taking_no_own` and `reporting_no_windows`. The fake terminal gains `refuse_kind`, `process_of` and `watch_as`, each asking logged. The fake store gains `create_file`, held to the store scenario. The conformance suite gains `engine/agent_programs.rs`, `engine/agent_model.rs`, `engine/agent_launcher.rs` and `engine/terminal_readings.rs`, with the pool's program in `engine/account_pools.rs`. Their scenarios cite 170 to 174, S71 and S73 to S75. `clauses.rs` drops `PROFILES`, and S72 moves to `PLAN`.

Two of the bolt's last fixes, on `fix/flume-runs-every-agent-its-terminal-can-start-3`, carry over:

- Every stand-in implementation of the agent seam in the tests declares the parts it builds. The herdr and Rex tools tests' stand-in builds started, received, asking, own work, ended and last words from its own marks, as the commands' stand-in does. Otherwise the core reads those parts from the terminal, and a prompt the stand-in takes is never read received (dec6d01c5).
- A scenario whose subject is a stage's named program names it at a layer above flume's default, since flume's default names a program only for an agent with no pool. The bolt's S81 walkthrough met this on a pool of codex accounts (f9fde4b70). On main, S81 lives in `engine/account_pools.rs`, whose two S81 scenarios name review's program so.

### 15. The site

The agent-settings guide gains the model's and the effort's tables, the program a pool's account names and the degraded parts. The kinds guide gains `model` beside `effort`. The places-and-herdr guide gains every program herdr starts, the integration it needs, the launcher and the readings from the terminal. The Claude Code guide says its profile builds every part. The configuration reference gains `model` and `effort` tables, the commands reference `--agent`'s tables and `ack launched` for an agent, and the state reference `model`, `degraded`, `waiting_read`, `launcher`, `process` and `last`.

## Risks / Trade-offs

- [A minute of waiting after every turn] A stage of a program read from its terminal delivers no sooner than a minute after its agent goes quiet → the claim reads own work so. Claude Code's profile builds own work and is not slowed.
- [Own work the terminal cannot see] Background work a program runs while it waits ends when flume ends the agent → status names own work read from the terminal, so the host and the kind's author know.
- [A start the launcher refuses waits on herdr's bound] The launcher exits, the pane's program never comes up, and herdr's agent start answers only at its 120 seconds → the settle the launcher asks for reads the start begun otherwise at once, and the pane's screen names why.
- [herdr reads a launcher before its exec] For a moment the pane's foreground is flume under the kind's name, with the program's path among its arguments → `runs_program` reads it running the program, in the process the word names, so neither check is misled.
- [A program forks a process of its own] A script's subshell, or any child that keeps the program's file or arguments, runs the program in the pane's foreground beside the process the launcher became → `program_process` takes, of those that run the program, the one whose parent runs none of them, so a fork is never read as the program in another process and its healthy agent is never ended.
- [A watched send waits] A prompt's sending waits up to herdr's 5000 ms, and at most the 60 seconds, inside the settle or start that sends it → no longer than the 60 seconds a sending is already read within.
- [Each queue reading resolves a waiting stage once per program of its pool] → the checks are table lookups, and no tool is called.
- [`Settings::model`'s type changes every reader] → `PerProgram` takes `From<&str>` and `From<String>`, so a setting built from one name reads as before.
- [A stream's terminal starts not every program of its pool, as Rex starts only `claude`] → the stage is refused at its start, naming the program and the terminal's words; the host keeps such accounts out of that stream's pool.

## Migration Plan

None. Every new held field (`StartHeld.waiting_read`, `Affinity::last`, `AgentCommand::launcher`, `Unsettled::process`, `LaunchedWord::pid`) is optional, left out while empty, and none in state written before. A model or an effort written as a string reads as one value. A host with no pool, or whose pools hold accounts of one program, sees no change but the program's layer, `account`, where an account names it and no layer does. No event and no store schema changes.
