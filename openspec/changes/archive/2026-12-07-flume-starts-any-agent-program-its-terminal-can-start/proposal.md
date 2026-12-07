# Proposal

## Why

herdr, flume's terminal, starts 24 kinds of agent program, and flume runs one of them. The resolver binds Claude Code's profile and nothing else, so a launch naming `amp` or `codex` is refused before anything is made, and a pool's account of any other program is never used. The accepted claim `flume-runs-every-program-its-terminal-can-start-under-a-profile` says how flume closes the gap: every program the terminal can start runs under its own profile or the common profile, each part the common profile cannot read from the program's own record is read a lesser way, and status names each such part with the agent.

The bolt `flume-runs-every-agent-its-terminal-can-start` built this at 9aa0dff in five changes, against main as it stood at 967b4fc. Main has since moved on: statechart kinds on weir's engine, flume host, the drive stores, and a launcher of flume's own for command stages. This change carries the five onto main as one change.

## What Changes

- **The agent seam's parts.** A profile names the parts of the agent seam it builds from its program's own record, and every other part is degraded, read as the claim says. There are sixteen parts: started, received, asking, own work, ended, last words, spent, windows, send-back, guard, on-quiet, deliver, mode, instructions, carry and own settings. Whether a profile offers send-back, on-quiet and deliver, reports windows and reads its mode back is read from its parts. Claude Code's profile builds every part, and a profile that declares nothing builds none.
- **An entry for every program herdr starts.** flume's agent profiles hold one table, an entry for each of herdr 0.9.5's 24 kinds, each giving its program's name and herdr's kind for it. `claude` is bound by Claude Code's profile. Every other entry is bound by the common profile, by its name or by a path whose file name is its name. A program with no entry is still refused, naming it. An entry gives a way to pass a model, an effort or a mode only where that way is checked against the release the tree pins. The tree pins Claude Code alone, so the other 23 entries hold their name and kind and nothing more.
- **What a program cannot take is refused, naming it.** The agent seam gains a model reading, which refuses every name by default. Claude Code's profile takes every name and passes it by `--model` as written. A model, an effort, a mode, instructions or own settings given for a program whose profile names no way to pass them refuses the launch, or the stage at a later start, naming the program, the stage and the layer.
- **A model and an effort per program.** `model` and `effort` may each be a table of programs in every agents table and at the launch, `--agent [<stage>.]model.<program>=<name>` and `--agent [<stage>.]effort.<program>=<word>`. Each table is taken whole, as a mode's table is. The agent's entry is its program's, and a table that names none refuses, never passing to a later layer.
- **A program herdr reads only through its integration.** The terminal seam says whether it starts a kind under an environment. herdr's profile refuses `omp` and `mastracode` while `herdr integration status` reports their integration not installed, naming `herdr integration install <name>`. The launch asks before anything is made, and each start asks again under the chosen account's environment.
- **flume's launcher starts a program whose profile does not build started.** The core runs such a program through `flume ack launched`, the launcher that command stages already use, and that one launcher serves both. For an agent's start the launcher records the process it becomes and writes its word once. It keeps the start's identity and secret in the environment, so the agent can stop short through flume. The start counts once the terminal reads the program running in that process and waiting. A program read running in another process began otherwise: flume sends it nothing, ends it once quiet and starts its stage afresh. herdr links the kind's name to the launcher, and the printed command prints the launcher's line. The terminal seam gains a reading of the process an agent's program runs in.
- **The core reads from the terminal each part a profile does not build.** A profile that does not build a part is asked nothing of it:
  - **received**: the prompt, or a message's words, is sent by a new send that watches the turn it began. It counts as received on the terminal's word, or on a reading of the agent working or asking within 60 seconds. Otherwise it is sent once more.
  - **asking**: the terminal reads the agent waiting on a question.
  - **own work**: none once two settles a minute or more apart read the agent waiting. Until then it runs.
  - **ended** and **last words**: the terminal's stopped, and what the terminal shows.
  
  herdr watches the turn with `agent prompt --wait`. A start holds when settles first and last read its agent waiting. The place's line reads asking from the held state.
- **A pool picks the program of a stage whose layers name none.** flume's default names a program only for an agent with no pool. With a pool, the account chosen names the program, among the accounts whose program can run the stage. The intent keeps the program its last agent ran. A wait, a refusal and the prompt's preview read the same accounts. A conversation stays with its program.
- **Status.** Each agent's model with its layer, the entry it took of a table and the name passed; the effort's entry beside it; the program an account named, from `account`; and each degraded part, with how flume reads it.
- **The clause list.** The suite builds 170 to 174, S71 and S73 to S75. S72 moves to the plan stage's change, since it needs a plan stage.

## Capabilities

### New Capabilities

- `agent-programs`: the programs flume runs. It covers the entry for each kind the terminal starts, the resolver binding each entry to its own profile or the common profile, an entry's ways only from a pinned release, the common profile's command and the parts it builds, and the terminal asked whether it starts each stage's program.
- `agent-model`: an agent's model, its program's own name or a table of programs, the agent's entry its program's, taken or refused by its profile at the launch and at each start.
- `agent-launcher`: flume's launcher for an agent's start. It covers the word it writes once with the process it becomes, the start counted once the terminal reads that process, and a program in another process read begun otherwise.
- `terminal-readings`: what the core reads from an agent's terminal for a part its profile does not build: received, asking, own work, ended and last words.

### Modified Capabilities

- `agent-effort`: an effort may be a table of programs, its entry the agent's program's.
- `agent-profile`: Claude Code builds every part, takes every model name and passes it by `--model`.
- `account-pools`: a stage whose layers name no program runs on the program of the account chosen among those that can run it; the intent keeps its last program; a wait, a refusal and the prompt's preview read those accounts.
- `launching`: flume's default names a program only for an agent with no pool.
- `command-line`: `--agent` tables of a model and an effort per program, and `flume ack launched` for an agent's start.
- `kinds-profile`: a declaration's agents tables give a model and an effort as a word or a table of programs.
- `store-profile`: the host's agents tables give a model and an effort as a word or a table of programs.
- `place-status`: an agent's model, its effort's entry, the program an account named, and each degraded part.
- `place-line`: the line reads asking from the held state for an agent whose profile does not build asking.
- `terminal-profiles`: herdr refuses a kind whose integration is not installed, runs the launcher in the program's place, reads the program's process and watches a turn; the printed command prints the launcher's line.
- `seam-contracts`: the agent seam's parts, its model and its kind; the terminal seam's `starts`, its program's process and its watched send; settings carrying a model and an effort per program; a command's launcher words; a start begun in another process; a start's held reading of its agent waiting; an affinity's last program; the store writing a file of a place's folder once.
- `seam-fakes`: the fake agent's parts, models, way to stop short and reading from its terminal; the fake terminal's kinds, processes and watched send.
- `clause-coverage`: 170 to 174, S71 and S73 to S75 built, and S72 named for the plan stage's change.

## Impact

- `crates/flume-seams`: `Part`, `Parts` and `Agent::parts`, with `send_back`, `on_quiet`, `deliver`, `reports_windows` and `mode_read_back` read from them; `Agent::model` and `Agent::kind`; `PerProgram`, with `Settings::model` and `Settings::effort` of it; `AgentCommand::launcher`; `Unsettled::process`; `Terminal::starts`, `Terminal::program_process` and `Terminal::send_watching`, with `ProgramProcess` and `SentWatching`; `StartHeld::waiting_read`; `Affinity::last`; `Store::create_file`.
- `crates/flume-core`: the settings resolved for a program's entry and asked of its profile, and resolved for the program an account names; the programs that can run a stage, the account chosen among theirs, the queue's waits, the launch's checks and the prompt's preview; the launcher's word of an agent's start; the readings of a degraded part from the terminal, used wherever the core reads it; the settle's reading of an agent waiting; status.
- `crates/flume`: `profiles/agent/programs.rs`, the table; `profiles/agent/common.rs`, the common profile; the resolver; Claude Code's parts, model and kind; herdr's `starts`, its launcher link, `program_process` and `send_watching`; the printed command's launcher line; one reader of a model and an effort for the kinds profile, the host's agents tables and a role's entry; `--agent`'s tables; `flume ack launched` for an agent's start; the person's form of status.
- `crates/flume-fakes` and `crates/flume-conformance`: the fakes' scripts; the seams' scenarios; the engine's scenarios of agent programs, models, the launcher, terminal readings and a pool's program; the clause list.
- `crates/flume/tests/profiles`: the common profile and the launcher over scratch files; herdr's integration, launcher, process and watched send under the pinned herdr; S73's walkthrough with a stand-in `amp`.
- `site/`: the agent-settings, kinds, places-and-herdr and Claude Code guides, and the configuration, commands and state references.
- No new crate, plugin or site part, so no new moon project. No new dependency and no new pinned tool. No store schema changes: every new held field is optional and left out while empty, and no event changes.
