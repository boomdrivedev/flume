# Verify

The verify stage of `flume-takes-each-agents-account-from-the-pools-strategy`, on `change/flume-takes-each-agents-account-from-the-pools-strategy` at `2aa8063a6`, cut from `bolt/flume-schedules-each-agent-from-declared-settings` at `ed7193252`, with which its merge base is the bolt's head.

## The checks

`sluice exec bolt/flume-schedules-each-agent-from-declared-settings`, run once with no command after it, read the bolt at `ed71932` and ran the checks that the worktree's changes since `ed71932` affect: **passed, 25 tasks, exit 0.**

The tasks its log names: `conformance:calls`, `conformance:coverage`, `conformance:format`, `conformance:lint`, `conformance:test`, `core:format`, `core:lint`, `core:test`, `fakes:lint`, `fakes:test`, `flume:calls`, `flume:format`, `flume:lint`, `flume:test`, `nix:test`, `nix:typecheck`, `plugin-claude:test`, `root:changes`, `root:fence`, `root:format`, `root:specs`, `seams:format`, `seams:lint`, `seams:test`, `site:build` and `site:install`. Every test result reads `0 failed`, and the site's build finds all its internal links valid.

sluice did not record the pass: "after the run of 2aa8063 the worktree holds openspec/changes/flume-takes-each-agents-account-from-the-pools-strategy/verify.md beyond its head". That file is this report, which the stage wrote while the run went on. It is no output of the checks.

## OpenSpec

- `openspec instructions apply --change flume-takes-each-agents-account-from-the-pools-strategy --json`: state `all_done`, 15 of 15 tasks complete, none remaining.
- `openspec validate flume-takes-each-agents-account-from-the-pools-strategy --strict`: `Change 'flume-takes-each-agents-account-from-the-pools-strategy' is valid`.
- `openspec archive flume-takes-each-agents-account-from-the-pools-strategy --yes`, run on a scratch copy of `openspec/` before the real archive: it applies `account-pools` (+5, ~4, −8), `place-status` (~3), `seam-contracts` (+2, ~3, −2), `store-profile` (~1) and `streams` (~1), totals +7, ~12, −10, and the specs it makes pass its check. Each REMOVED requirement stands in the main spec, no ADDED one does, and each MODIFIED requirement keeps every scenario its main spec holds; "An account past its threshold takes no new start" adds "A stage started again past its threshold", and "Status gives a place's stream, intent, account and moves" and "Status says a move off an account past its threshold" add "Two programs of one place" and "A stage's move past a threshold".

## The work against the specs

### account-pools

- **flume keeps no affinity.** `Engine::choose_account` (`crates/flume-core/src/accounts.rs`) takes the place, the stage, its `Programs`, the conversation's `AccountHeld` and the queue, and returns a `Choice` alone: the pool, its refusals, the conversation's account where the pool declares it and it is usable for the stage's programs, then `PoolRoom::strategy`, else a wait. `affinity`, `affinity_unwritten`, `folded`, `write_affinity`, `affinity_after`, `intent_left`, `AFFINITY_KEPT` and their `TRIES` are gone; `start.rs` reads no affinity, pushes no intent's move and writes nothing once claimed; `tidy.rs` calls no `intent_left`; `acts.rs`'s `agent_on_pool` passes no conversation. Scenarios: `s56_three_units_of_one_intent` (Three places of one intent: work-1, work-2, work-1, then work-2, each from the strategy, no moves), `s80_two_programs_of_one_intent` (Two programs of one intent: agent-1 and other-1, then agent-2, no moves), `never_back` (An account an earlier agent left: review on work-1 from the strategy).
- **A most-left pool chooses the usable account with the most left.** `a_later_stage_of_one_place_on_most_left` (A later stage of one place: review on work-2 from the strategy, no moves); Four places of four intents and No reading anywhere stand as the main spec held them.
- **A lost conversation's start takes the account that holds it before the strategy's.** `the_lost_starts_account_over_the_strategys_pick` (talk on work-2 from its conversation though fill-first would take work-1, resuming `s-1`, no moves); the spent, gone and all-spent scenarios stand as before.
- **A stage's prompt is previewed on the account the strategy would choose.** `the_preview_of_a_stage_on_the_strategys_pick` (the prompt holds `other`'s way to stop short, and the store logs no write).
- **A stream's threshold holds an account from each new start of the stream's agents.** `its_agents_run_on` (the two agents stay begun on work-1, none closed, review on work-2 from the strategy, no moves, and a place of `vpp` after 17:00 on work-1).
- **An account is chosen under the room lock.** The choice above; its scenarios are unchanged.
- **An account past its threshold takes no new start.** `s87_past_ninety_percent` (review on work-2 from the strategy, no moves) and `a_stage_moved_off_a_threshold` (code from work-1 to work-2, `threshold`, `5-hour`, 17:00).
- **A conversation stays with its program.** `a_lost_conversations_retry` (other-1 for its conversation, no move); `a_stage_that_names_no_program_takes_the_strategys_pick` shows a review that names no program on agent-1 from the strategy, its program `agent` from `account`, no moves.
- **An older reading holds until a newer reading of its window.** `a_full_week_the_host_reads`.
- **The removed requirements.** `a_start_on_another_program`, the intent's `a_document_written_before` and `a_document_written_before_whose_account_is_gone`, `dropped_an_hour_after_the_last_place`, `no_intent_named`, `the_last_program_cannot_run_the_stage` and `the_last_programs_account_is_spent` are gone from `engine/account_pools.rs`. (`engine/telemetry.rs` holds its own `a_document_written_before`, of a held state, which this change does not touch.)

### streams

- **A place's stream is chosen once, at its launch, and kept.** `stream_of` (`crates/flume-core/src/launch.rs`) takes no `IntentKey`: the launch's, else `Host::stream_for`, else the drive's own, else `default`; no launch gives `StreamFrom::Intent`, whose refusal words say an earlier version took it from the intent. `a_later_place_of_an_intent` (`engine/streams.rs`) shows a later place of an intent whose earlier place runs in `personal` by its launch running in `work` from `host-repository`.

### place-status

- **Status gives a place's stream, intent, account and moves.** `two_programs_of_one_place` (code on agent-2 from the strategy, the review's agent other-1 from `strategy`, moves empty); `an_intent_that_moved_for_one_program` (an earlier version's held state: stream from `intent`, the intent's move for `agent` as written with the cache lost, the review's account from `affinity`, and the words "the intent moved for agent from agent-1 to agent-2"). The person's form of an agent's account is `print.rs`'s: `from the strategy`, `its conversation's` and `from the affinity for <program>`, each in its unit tests (`an_agents_account`).
- **Status says a move off an account past its threshold.** `a_stages_move_past_a_threshold` (code from work-1 to work-2, `threshold`, `5-hour`, 17:00, in the JSON and the person's form) and `an_intents_move_past_a_threshold` (an earlier version's intent's move, as written).
- **Status gives an account taken for its conversation.** `the_conversations_account`, holding no intent's document.

### seam-contracts

- **The store keeps the host's own documents.** `HostKey::Intent`, `HostDocument::Intent`, `Affinity`, `AffinityAccount` and `Affinity::left` are gone from `crates/flume-seams/src/store.rs`; the store seam's scenarios (`seams/store.rs`) write and read an account's document and a kept branch's record, and no intent's document.
- **The types read an earlier version's affinity choices as written.** `StreamFrom::Intent`, `AccountFrom::Affinity` and `MoveOn::Intent` keep their names and JSON, each comment saying an earlier version wrote it; `a_held_state_an_earlier_version_wrote_reads_as_written` (`round_trip.rs`) reads and writes back the three values, with an intent's move with a program and one with none.
- **The types of streams, pools, an account's choice and a start's record.** `a_stages_move`; **a reading and a move past a threshold**, `a_move_past_a_threshold` of a stage's move; `two_programs`, `an_affinity_keeps_its_last_program`, `an_affinity_of_two_programs` and `an_affinity_written_before` are gone.

### store-profile

- **The host's own documents.** `host_path` (`crates/flume/src/profiles/store/state_dir/mod.rs`) maps no key to `intents/`; `an_intents_document_an_earlier_release_wrote_is_read_by_nothing` (`tests/profiles/store_state_dir.rs`) writes an earlier release's affinity to `intents/0f1e2d.json` and shows it unchanged, byte for byte, beside an account's document and the host's watch.

### The site and the specs' Purposes

- `guides/agent-settings.md`'s section is "flume keeps no affinity", with every link to it at `#flume-keeps-no-affinity` and none to the old anchor; `reference/state.md` lists no `intents/<digest>.json`, says nothing reads an earlier version's `intents/` folder and that a host may remove it, and gives `intent`, `affinity` and `on` `intent` as an earlier version's values; `reference/commands.md`'s `--intent` row chooses no stream and no account.
- The Purposes of `openspec/specs/account-pools/spec.md` and `openspec/specs/streams/spec.md` name no intent's account or stream.

## Notes

- `choose_account` takes no time: the design and task 1.2 list "the time" among its arguments, which the base used only to stamp the intent's move that this change removes. It has no use left, so its absence is no shortfall of a requirement.
- `openspec/specs/launching/spec.md`, a capability this change does not modify, keeps one scenario that launches "naming no stream and no intent with an affinity". It still holds, since no intent has one, and reads as stale; a later fix may drop the words in that spec's text.
- The change `flume-reads-the-hosts-selectors`, which the design names as editing the same `streams` requirement, has not landed on the bolt, so this change's delta of that requirement carries no selectors.

## Verdict

The checks pass, every task is done, the change validates strictly, and each requirement and scenario of its five delta specs is met by the work. The change is archived with `openspec archive flume-takes-each-agents-account-from-the-pools-strategy --yes`.
