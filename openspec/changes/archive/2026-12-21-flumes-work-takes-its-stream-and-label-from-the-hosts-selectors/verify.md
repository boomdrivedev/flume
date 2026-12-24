# Verify: flumes-work-takes-its-stream-and-label-from-the-hosts-selectors

The verify stage's report on
`change/flumes-work-takes-its-stream-and-label-from-the-hosts-selectors`
at `19dd8bbb8`, cut from `bolt/flume-schedules-each-agent-from-declared-settings`
at `c078be1c0`. The bolt is now at `7c9714382`. Its four landings since
the cut change the specs `drive-stores`, `host-attachment`,
`merge-queue-profile` and `the-gate`, none of which this change's deltas
touch.

## The checks

`sluice exec bolt/flume-schedules-each-agent-from-declared-settings` ran
once in the place, with no command after it. It ran the gate's checks
for what the head touched since `c078be1` against the bolt at `7c97143`.

It passed: `passed: 24 tasks`, exit 0, with 24 results recorded under
their keys for `19dd8bb`. moon completed 25 tasks, 2 of them cached.
sluice had recorded no result for `conformance:coverage` and
`site:build` when it replayed them, so it ran them again, and both
passed.

| Project | Tasks |
|---|---|
| `conformance` | `format`, `lint`, `test`, `calls`, `coverage` |
| `core` | `format`, `lint`, `test` |
| `fakes` | `lint`, `test` |
| `flume` | `format`, `lint`, `test`, `calls` |
| `nix` | `typecheck`, `test` |
| `plugin-claude` | `test` |
| `root` | `format`, `fence`, `changes` |
| `seams` | `format`, `lint`, `test` |
| `site` | `install`, `build` |

No test failed. The counts were: `seams:test` 179, `core:test` 144,
`fakes:test` 5 and 99, `flume:test` 1257 over its 15 suites (2 ignored),
`conformance:test` 52 with `the_engine_passes_its_scenarios`,
`conformance:calls` 1, `flume:calls` 6, `root:fence` 8,
`plugin-claude:test` 22, and `nix:test` and `nix:typecheck` "every case
holds". `conformance:coverage` found every clause cited by the suite's
1681 scenarios. `root:changes` found 2 open changes, each valid under
`openspec validate --strict` and archiving to valid specs. `site:build`
built 18 pages, and all its internal links are valid.

## OpenSpec

- `openspec instructions apply --change flumes-work-takes-its-stream-and-label-from-the-hosts-selectors --json`
  gives `state: all_done`. All 13 tasks, 1.1 to 5.1, are done.
- `openspec validate flumes-work-takes-its-stream-and-label-from-the-hosts-selectors --strict`
  gives `Change 'flumes-work-takes-its-stream-and-label-from-the-hosts-selectors' is valid`.
- The head's `openspec/specs` are the same as at the cut, `c078be1c0`.
  Each `MODIFIED` requirement of the three deltas names a requirement
  that its capability's spec holds, and keeps every scenario that the
  spec gives it. The `streams` delta adds "Status names each start a
  stream's count holds", which no spec holds yet.

## The requirements and their scenarios

Each delta's requirements were read against the code and against the
tests that hold them. Every test named below exists and passed in the
checks.

### base-places (modified)

"A base place's fix is launched as its base place's":
`Engine::launch_fix` (`crates/flume-core/src/fixes.rs`) gives its launch
`drive: Some(place.drive)` and no `stream`. So `Engine::stream_of` takes
the selectors for the fix's repository and its own kind, else that
drive's own stream, else `default`.

| Scenario | Held by |
|---|---|
| A forecast conflict launches mend | `a_forecast_conflict_launches_mend` (`base_places.rs`): `train--spring` launched in `east`, and the selector `{ kind = "mend" }` giving `build` and `operation`. The fix is in `build` from `host-kind` with that selector, and its label in status is `operation` from `host-kind`. Its priority, recipients, base place, number and cause are as before |
| A fix of an attached drive's base place | `a_fix_of_an_attached_drives_base_place`: `mend--spring-1` is a place of `drv-a` in `vpp`, from `drive`, and its base place runs in `east` |
| A fix where nothing names a stream | `s120_a_base_place_forecast_in_conflict_launches_its_fix`: the fix is in `default`, from `default` |

### sent-notes (modified)

"A launch that names an origin keeps it on the host": `OriginKept`
(`crates/flume-seams/src/store.rs`) has no `stream`, and `origin_kept`
(`crates/flume-core/src/notes.rs`) writes none.

| Scenario | Held by |
|---|---|
| An origin kept after the tidy | `an_origin_kept_after_the_tidy` through `kept_as` (`sent_notes.rs`): the origin with every field but a stream, and its JSON has no `stream` key |
| A later place of the same origin, A kind that proposes nothing | their scenarios in `sent_notes.rs`, which are as before except that no stream is kept |
| An origin an earlier release kept with its stream | `a_drives_notes_and_a_places_notes_of_round_trip` (`crates/flume-seams/src/round_trip.rs`): notes whose origin holds `"stream": "east"` read equal to this release's notes. Written again, they hold no `stream`, and they equal what this release writes |

"The new place is launched as the earlier place's": `Engine::launch_notes`
gives its launch no `stream`, and it names the drive.
`the_place_launched_for_a_send` holds the earlier place in `east` from
`launch` and the new place in `talks` from `host-kind` by the selector
`{ kind = "study" }`, with priority 3, the recipient `ops` and drive
`local`. "A kind its launch carried" and "The new place proposes under
its own origin" are held by their scenarios as before. `notes_of`
(`crates/flume/tests/profiles/store_state_dir.rs`) builds its origin with
no stream, and `a_drives_notes_lie_in_their_own_file` passed.

### streams (modified and added)

"A place's stream is chosen once, at its launch, and kept": its
scenarios from before are held by their tests in `streams.rs` and
`live_controls.rs`, which are as before. The comments of `launch.rs`'s
module and of `stream_of` say that a fix and a place for notes take
their stream by the same order and that no launch copies an origin's
stream. The scenarios that this change adds:

| Scenario | Held by |
|---|---|
| A talk of a base intent a fix started | `a_talk_of_a_base_intent_a_fix_started`: the fix in `build` by `{ repository = "/r" }`, and the research place of the same intent in `talks` by `{ kind = "research" }`, held and in status |
| A talk after one launched into build | `a_talk_after_one_launched_into_build`: the first in `build` from `launch`, and the second, of the same intent, in `talks` from `host-kind` |
| A talk within the hour after a tidy | `a_talk_within_the_hour_after_a_tidy`: the fix in `build` lands and is tidied. 15 minutes after, the research place of its intent is in `talks` from `host-kind` |
| A fix and a place for notes take the host's order | `a_forecast_conflict_launches_mend` and `the_place_launched_for_a_send`, as above |

"Status names each start a stream's count holds" (added): `StreamStart`
and `StreamStatus::starts` (`crates/flume-core/src/answer.rs`) hold each
start. A start's `label` is left out of the JSON where none, and
`starts` reads as empty where it is absent. `StreamRoom::starts`
(`room.rs`) is pushed from the same `live_starts()` read, without
command stages, that the count takes, and status gives `running` as the
list's length.

| Scenario | Held by |
|---|---|
| A stream's count lists its starts | `a_streams_count_lists_its_starts`: `work` gives 6 running and 6 starts, 2 deploys under `operation` and 4 research places with no label. `operation` runs 2, and the JSON form gives 6 `starts`, 4 of them with no `label` key. `a_streams_starts_under_its_labels` (`crates/flume/src/commands/print.rs`) gives the person's form: 6 names, 2 under `label operation` and 4 under `no label: 4 agents running`, and `label nightly, which the stream gives no share` |
| Quiet ends hold nothing | `quiet_ends_hold_nothing`: 3 fixes end short for quiet, then are let go and held, stopped and held, or let go and dropped. After, `work` gives 1 running and the fourth fix's start alone. A stop of each held place is refused with "no live agent", and status gives neither held place an agent |

### The site

- `guides/merge-queue.md`: the fix runs in its base place's drive, takes
  its stream by the host's selectors for its own repository and kind,
  else its drive's own, else `default`, and never its base place's.
- `guides/kinds.mdx`: the drive's notes keep no stream. The place
  launched for notes takes its stream by the same order and never the
  earlier place's, with the `study` example of `east` and `talks`.
- `guides/agent-settings.md`: a place flume launches for another place
  takes its stream by the same order. The stream status example names
  each start under its label and under `no label`, 5 names for
  `5 agents running`.
- `reference/state.md`: each stream gives `starts`, with `place`,
  `stage`, `start` and `label`, and `running` is their number.

## Observations

- The bolt moved on after the cut. Its later spec changes are in other
  capabilities, so the archive writes onto the same specs that the bolt
  holds for `base-places`, `sent-notes` and `streams`.
- A fix of an attached drive's base place now runs in that drive and
  writes to its store, where before it ran in `local` (design 1).
  `a_fix_of_an_attached_drives_base_place` holds this.
- The gate's selection did not include `root:specs`. The archive checks
  the specs that it writes.

## Verdict

The checks pass and the work holds. Every task is done, the change
validates strictly, and the work meets each requirement and scenario of
its three deltas. The change is archived with
`openspec archive flumes-work-takes-its-stream-and-label-from-the-hosts-selectors --yes`.
