# Design

## Context

A command stage's run is a start of its own. `claim_run` in `crates/flume-core/src/start.rs` takes the next identity and a fresh secret, commits the run's `StageStarted`, and records the start's record: its program, no account, and the digests of `FLUME_AGENT`, `FLUME_PLACE` and `FLUME_STAGE` (`a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`). `open_run` asks the stream's terminal to run `/bin/sh` and the run's script under those three and `FLUME_SECRET`. The script runs flume's launcher, `flume ack launched`, which compares the start's record with its own environment, writes its word, and becomes the command with `FLUME_AGENT` and `FLUME_SECRET` unset (`a-commands-run-script-keeps-its-output-and-tells-its-exit`). So the command reads `FLUME_PLACE`, the place's location, and `FLUME_STAGE`.

A place's id in flume's store is the id of its trace, and status gives it as `store_id` (`a-place-is-named-in-flumes-store-by-its-trace`). A location is no id: a later launch can take the same location. A run starts only for a place that names a trace, since `commit_run` refuses a place with none, so every run has an id when it starts.

A command's words take one part, `{{params}}`, and flume fills them from the launch's parameters and from nothing else (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`, `a-launch-carries-parameters-that-flume-never-reads`).

The claims that bind the files this change touches, as `boom query --path flume:<file>` gives them, include those above and `each-agent-carries-an-identity-that-no-other-live-agent-carries`, `flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`, `each-place-is-one-trace-and-no-telemetry-carries-words-or-paths` and `names-use-the-domains-terms`. This design departs from none.

## Goals / Non-Goals

**Goals:** a command stage's command, and each process it starts, reads its place's id, the id flume's store and status give the place, with no word of its kind's declaration changed.

**Non-Goals:**

- An agent's start. The brief names command stages, and an agent's environment stays as `an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment` gives it.
- The id of the run, the `run_id` of its `StageStarted`. A planning run's proposal names the planning run, which is the place.
- Rollway's planning commands, which read the variable in Rollway's own change.

## Decisions

### 1. `FLUME_PLACE_ID` in the run's environment

`open_run` gives the run `FLUME_PLACE_ID`, the place's id as `crate::drive::store_id` reads it from the held trace, beside `FLUME_AGENT`, `FLUME_PLACE`, `FLUME_STAGE` and `FLUME_SECRET`. `claim_run` reads the id inside the write that claims the run, and `RunClaim` carries it to `open_run`. `start_record.rs` names the variable as `PLACE_ID_VARIABLE`, beside `PLACE_VARIABLE`. The variable goes through the terminal seam's command as the others do, so the printed command, herdr and Rex profiles run it unchanged, and no profile names it. The prefix `FLUME_` is already refused as a drive variable, so no layer can set it.

The name says what it holds: the place's id, beside `FLUME_PLACE`, the place's location (`names-use-the-domains-terms`).

The paths not taken:

- A part `{{place}}` in a command's words. flume then fills a command from more than the launch's parameters, against `a-command-stage-runs-one-declared-command-in-place-of-an-agent`, and each kind that wants the id changes its declaration, which its lock hashes.
- A file in the run's folder, `ran/<identity>/place`. The command then needs the folder's path, which only flume knows, and the place's own folder is flume's (`a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`).
- The command asks `flume status` for the place at `FLUME_PLACE`. The command then reaches flume host, and a location names a launch only while it stands.

### 2. The run's record holds the id's digest

`claim_run` gives `start_record` the variable as the run's one resolved variable, so the record holds its digest beside those of `FLUME_AGENT`, `FLUME_PLACE` and `FLUME_STAGE`, and never its value. The launcher compares every variable the record names, so a run whose `FLUME_PLACE_ID` is missing or another's began otherwise: it runs nothing, its word names the variable alone, and the run fails as any run that began otherwise does (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`). A command then never writes a proposal under a place's id that is not its own.

The path not taken: the variable given and not recorded, as `TRACEPARENT` is. A terminal that drops it then runs a command that names no place, and nothing says so.

### 3. The launcher keeps it

`flume ack launched` removes `FLUME_AGENT` and `FLUME_SECRET` alone before it becomes a command, so `FLUME_PLACE_ID` reaches the command and each process it starts, as `FLUME_PLACE` and `FLUME_STAGE` do. The launcher's code is unchanged, and its doc and the site's kinds guide name the variable the command reads.

### 4. The decision in Boom

The decision is proposed to Boom as `a-command-stage-is-given-its-places-id`, binding flume, with the claims above as its sources and `a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources` as its cause.

## Risks / Trade-offs

- [A place's id is the id of its trace, which a command can also put in a span of its own] → The id is no secret: status gives it, and a span that names it joins the place's trace as flume's own do. flume gives no `TRACEPARENT` to a command, and sends nothing for it.
- [A command started by an older flume host's start has no digest of the variable] → The record is the start's own, written at its claim, so a start an older release wrote compares only what it recorded, and its command reads no id.
