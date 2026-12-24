# Design

## Context

See proposal.md for why. The affinity lives in these places today:

- `crates/flume-core/src/accounts.rs`: `Engine::choose_account` takes the intent's `Affinity`. It takes a carried conversation's account first, then the affinity's account for the stage's program (`AccountFrom::Affinity`), then `PoolRoom::strategy`, and returns an intent's `AccountMove` where the strategy left the affinity's account. A stage whose layers name no program keeps to `Affinity.last`. `affinity_after` writes the document after each start; `affinity`, `affinity_unwritten`, `folded`, `write_affinity`, `intent_left`, `AFFINITY_KEPT` and the `TRIES` beside them read, fold, write and expire it.
- `crates/flume-core/src/start.rs` reads the affinity before the choice, pushes the intent's move into the held state's `moves`, and calls `affinity_after` once the start is claimed.
- `crates/flume-core/src/acts.rs`'s `agent_on_pool`, the program that `flume prompt` fills a stage with, reads `affinity_unwritten` and calls `choose_account`.
- `crates/flume-core/src/launch.rs`'s `stream_of` takes the affinity's stream, as `StreamFrom::Intent`, before the host's word.
- `crates/flume-core/src/tidy.rs` calls `intent_left`.
- `crates/flume-core/src/answer.rs`'s `MoveStatus::words` says an intent's move; `crates/flume/src/commands/print.rs` says `from the affinity for <program>`.
- The seams: `flume-seams/src/store.rs` holds `HostKey::Intent`, `HostDocument::Intent`, `Affinity`, `AffinityAccount` and `Affinity::left`; `held.rs` holds `AccountFrom::Affinity` and `MoveOn::Intent`; `host.rs` holds `StreamFrom::Intent`.
- The store seam's state-directory profile, `crates/flume/src/profiles/store/state_dir/mod.rs`, keeps `HostKey::Intent` at `intents/<digest>.json`.

The store seam and its state-directory profile are the one seam that this change reaches. No tool is reached, and no profile is chosen anew.

The claims this design rests on are these:

- `flume-chooses-an-account-at-each-start-under-the-room-lock@d8b15625e135`
- `affinity@e85d629a0f5b`
- `flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone@475dbdc77460`
- the narrative `flumes-accounts@ba4d7507fa75`
- `each-place-runs-in-one-stream-that-the-host-declares@638e4fd3bc14`
- `accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one`
- `a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another`
- `a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume`
- `a-resume-goes-on-with-the-hibernating-stages-own-session`
- `a-sessions-context-comes-in-layers-from-the-drive-to-the-piece-of-work`
- `status-gives-each-fact-of-each-place-with-where-it-came-from@7e50244ba64a`
- `status-reads-each-fact-where-it-lives-and-changes-nothing`
- `a-prompt-is-filled-whole-and-never-sent-with-a-blank`
- `an-upgrade-of-flume-or-sluice-starts-with-no-state@0c7fb686e0dc`
- `a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over@b4d27277bb7b`
- `intent@935cd4537cd1`
- `names-use-the-domains-terms`
- `a-code-comment-says-its-point-or-names-a-claim`
- `a-fake-is-proved-by-its-seams-suite-alone`
- `code-outside-a-profile-names-no-tool`

## Goals / Non-Goals

**Goals:**

- One function, `choose_account`, gives each start's account from the pool and the conversation that the start carries alone, and the start and the prompt's preview both call it.
- Nothing of an intent is written to or read from the host's own documents.
- Each held state that an earlier version wrote reads as it did, and status gives what it holds.

**Non-Goals:**

- The host's selectors and their order. The change `flume-reads-the-hosts-selectors` on the same bolt writes them.
- What a place's intent is. `intent@935cd4537cd1` gives a chore's launch no intent, and flume still takes the repository and base where a launch names none. This change makes nothing depend on the intent, and leaves that fallback as it stands.
- A prompt cache shared across one piece of work's accounts. The strategy and the session's layers decide what is shared (`a-sessions-context-comes-in-layers-from-the-drive-to-the-piece-of-work`).
- Removing an `intents/` folder from a host.
- Calling the carried conversation the carried session in status or the types. The specs and status name it the conversation now, and this change keeps that word.

## Decisions

### 1. `choose_account` takes no affinity and returns no move

Its arguments become the place, the stage, the `Programs` that can run it, the conversation's `AccountHeld`, the queue and the time; it returns a `Choice` alone. Its order is the pool, the refusals for a pool that is undeclared or holds no account that can run the stage, the conversation's account where it is declared in the pool, can run the stage and is usable, the strategy's pick, and else a wait. For a stage whose layers name no program, `Programs::of_pool` gives every program that can run it, and the strategy chooses over all their accounts; no last program filters them. `PoolRoom::strategy` is unchanged.

Alternative: keep the affinity as a tie-break among the strategy's equals. Rejected: a record of an earlier agent would still pick a later agent's account, which `flume-chooses-an-account-at-each-start-under-the-room-lock@d8b15625e135` and `flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone@475dbdc77460` break on.

### 2. The record goes whole

`HostKey::Intent`, `HostDocument::Intent`, `Affinity`, `AffinityAccount` and `Affinity::left` leave the store seam. `affinity`, `affinity_unwritten`, `folded`, `write_affinity`, `affinity_after`, `intent_left`, `AFFINITY_KEPT` and the `TRIES` that only `write_affinity` uses leave the engine, and `tidy.rs` and `start.rs` call none of them. `stage_moved` stays: a stage's move off its last start's account is a fact of the stage, recorded in its own held state.

Alternative: keep writing the record and stop reading it. Rejected: `affinity@e85d629a0f5b` says flume keeps no such record, and a record that is written invites a later reader.

### 3. An earlier version's values stay, to be read alone

`StreamFrom::Intent`, `AccountFrom::Affinity` and `MoveOn::Intent { program }` keep their names and their JSON (`"from": "intent"`, `"from": "affinity"`, `"on": "intent"`). Each one's comment says that an earlier version wrote it and that no launch or start of this version gives it. Status gives them in the words it gives now: `from intent`, `from the affinity for <program>`, `the intent moved for <program>`.

Alternative: drop the values and make this a breaking version whose notes name a reset. Rejected: a live host's places hold these values now, and `an-upgrade-of-flume-or-sluice-starts-with-no-state@0c7fb686e0dc` keeps the earlier state where this version reads it with a small difference. With the values dropped, `a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over@b4d27277bb7b` would refuse each such held state and stop its place.

Alternative: read them as the strategy's, or as the host's word. Rejected: status would give a source that did not choose (`status-gives-each-fact-of-each-place-with-where-it-came-from@7e50244ba64a`), and the read would be code that converts the earlier state.

### 4. Nothing reads or writes `intents/`

The state-directory profile maps no key to `intents/`. A folder that an earlier version wrote stays byte for byte, as `a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over@b4d27277bb7b` keeps every document that a version does not write. The state reference page says that a host may remove it.

Alternative: remove the folder when flume host starts. Rejected: that is code that rewrites an earlier version's state, which `an-upgrade-of-flume-or-sluice-starts-with-no-state@0c7fb686e0dc` forbids.

### 5. `stream_of` takes no intent

The launch's stream comes first, then the host seam's `Host::stream_for`, the drive's own stream and `default`. The function takes no `IntentKey`, and its refusal for an undeclared stream names no affinity. No launch gives `StreamFrom::Intent`.

### 6. The checks keep each clause cited

The conformance scenarios that assert an affinity are rewritten to assert the strategy's pick, and keep their cites (`147`, `S56`, `S80`, `S87`, `S113`), so `conformance:coverage` still finds each clause cited. A scenario that has nothing left to show goes: an intent's account on another program, an intent's document written before and its account gone, the affinity's expiry an hour after its last place, two places that name no intent sharing an affinity, and the last program's two other cases. A seam's round trip of a held state an earlier version wrote holds the three values.

## Risks / Trade-offs

- [The change `flume-reads-the-hosts-selectors` on the same bolt modifies the same `streams` requirement, "A place's stream is chosen once, at its launch, and kept", and the same `stream_of` and stream table of `agent-settings.md`] → A MODIFIED requirement replaces its whole block at the archive. The change that lands on the bolt second takes the first in through the bolt, and its own delta of that requirement must then carry both: this change's has no step from the intent, and the other's names the selectors.
- [The agents of one piece of work can run on several accounts and share no prompt cache across them] → The claim accepts this, so the pool's accounts drain evenly. Agents on one account still share each layer of their context that they have in common.
- [`intents/` folders stay on hosts] → Nothing reads them, and the state reference page says a host may remove the folder.
- [A scenario that goes leaves its clause cited by nothing] → Each rewritten scenario keeps its cites, and the task that rewrites them runs `conformance:coverage`.

## Migration Plan

A host needs no move: this version reads what the version before it wrote. On a rollback, the earlier version reads this version's held states, since this version writes no value the earlier one lacks. It finds no intent's document, so it treats each intent as new and starts it by the strategy.
