# Proposal

## Why

flume keeps an affinity for each intent in the host's own documents: the stream that its later places take, and, for each program, the account that its first agent on that program started on. So a record of an earlier agent picks a later agent's account, and a record of an earlier place picks a later place's stream. On 2026-12-19 two places took their stream from an affinity over the host's word and held a stream's room that the release train's fixes waited for.

The person ruled on 2026-12-19 that flume keeps no affinity. Each start takes the account of a session that it carries, else the pool's strategy's pick, so the pool's accounts drain evenly; each choice of where and when an agent runs comes from declared settings alone (`flume-chooses-an-account-at-each-start-under-the-room-lock@d8b15625e135`, `affinity@e85d629a0f5b`, `flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone@475dbdc77460`, the narrative `flumes-accounts@ba4d7507fa75`).

## What Changes

- **Each start's account is its carried session's, else the strategy's pick.** A start that carries a lost or hibernated agent's session takes the account that the session ran under, where that account is in the pool, can run the stage and is usable. Every other start takes the pool's strategy's pick among the usable accounts that can run its stage: fill-first's, least-busy's or most-left's. With none usable the stage waits for room, as it does now.
- **A stage that names no program runs the program of the account that the strategy picks.** flume keeps no last program of an intent.
- **flume keeps no affinity record.** The host's document of an intent goes: its key, its type, its read, its write, its expiry an hour after the intent's last place, and the write that a tidy makes of it. No start records a move of an intent. The store profile reads and writes nothing under `intents/`; a folder that an earlier version wrote there stays as it stands, and nothing reads it.
- **A place's stream takes no step from its intent.** It is the launch's, else the host's word, else its drive's own, else `default`.
- **State that an earlier version wrote reads as written.** A held state whose place's stream is `from` `intent`, whose start's account is `from` `affinity`, or whose moves hold one `on` `intent` reads, and status gives it as written. No launch or start of this version chooses or records any of them, and no code converts them (`an-upgrade-of-flume-or-sluice-starts-with-no-state@0c7fb686e0dc`).
- **Status** gives each agent's account from the strategy or from its conversation, and each move as a stage's.
- **The intent stays a fact of each place**, its name or its repository and base, which status gives. It chooses nothing of where or when an agent runs.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `account-pools`: the choice of an account under the room lock takes a carried session's account, else the strategy's pick; the requirements of an intent's account per program, its move for one program, its document written before and its last program go; flume keeps no affinity; a most-left pool, a threshold, a stream's threshold, an older reading, a lost conversation's start, a conversation's program and a prompt's preview name no affinity.
- `streams`: a place's stream is chosen with no step from its intent.
- `place-status`: an agent's account is from the strategy or from its conversation, each move is a stage's, and an earlier version's intent's move and affinity's account read as written.
- `seam-contracts`: the store keeps no intent's document, the seams pass no affinity type, an earlier version's values of a stream's, an account's and a move's source read and write back unchanged, and an affinity written before is no longer read.
- `store-profile`: the host's own documents hold no intent's affinity, and an `intents/` folder that an earlier version wrote is read by nothing.

## Impact

- `crates/flume-core`: `accounts.rs` (the choice, and the affinity's read, write, fold, expiry and the intent's leaving go), `start.rs`, `launch.rs`, `acts.rs`, `tidy.rs` and `answer.rs`.
- `crates/flume-seams`: `store.rs` (the intent's key and document, `Affinity` and `AffinityAccount` go), `held.rs` and `host.rs` (the earlier version's values, read alone), and `round_trip.rs`.
- `crates/flume`: `profiles/store/state_dir/mod.rs`, `commands/print.rs` and `tests/profiles/store_state_dir.rs`.
- `crates/flume-conformance`: `engine/account_pools.rs`, `engine/place_status.rs`, `engine/streams.rs` and `seams/store.rs`.
- `site/src/content/docs/`: `guides/agent-settings.md`, `reference/state.md` and `reference/commands.md`.
- No event, no socket schema, no drive store schema and no host configuration key changes.
- The change `flume-reads-the-hosts-selectors`, on the same bolt, changes the host's word for a stream into selectors and edits the same requirement of `streams` and the same table of `agent-settings.md`.
