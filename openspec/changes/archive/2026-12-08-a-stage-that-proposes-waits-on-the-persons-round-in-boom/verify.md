# Verify

The verify of `a-stage-that-proposes-waits-on-the-persons-round-in-boom`
on `change/a-stage-that-proposes-waits-on-the-persons-round-in-boom` at
`772343d8a`, cut from `bolt/a-stage-that-proposes-waits-for-the-persons-round`
at `39a38e276`, on 2026-12-08.

The verdict: the whole checks pass, every task is done, the change
validates, and the work meets each requirement and scenario of its
specs. The change is archived. The whole suites of the crates the change
touches fail in two tests that are not this change's, named under "The
crates' whole suites".

## The whole checks

`sluice exec bolt/a-stage-that-proposes-waits-for-the-persons-round` ran
the gate's checks, `check-static`, once on the branch as it stands. The
run passed all 23 tasks and recorded them under their keys for
`772343d`:

- `conformance:format`, `conformance:lint`
- `core:format`, `core:lint`
- `events:format`, `events:lint`, `events:schema-generated`
- `fakes:format`, `fakes:lint`
- `flume:format`, `flume:lint`
- `host-socket:format`, `host-socket:lint`
- `models:typecheck`
- `nix:format`, `nix:lint`, `nix:typecheck`
- `plugin-claude:format`, `plugin-claude:typecheck`
- `plugin-herdr:lint`
- `root:format`
- `seams:format`, `seams:lint`

## OpenSpec

- `openspec instructions apply --change a-stage-that-proposes-waits-on-the-persons-round-in-boom --json`
  gives `state: all_done`, with all 23 tasks done (1.1 to 1.4, 2.1 to
  2.3, 3.1 to 3.3, 4.1, 4.2, 5.1, 6.1, 6.2, 7.1 to 7.6, 8.1 and 9.1).
- `openspec validate a-stage-that-proposes-waits-on-the-persons-round-in-boom --strict`
  gives "Change 'a-stage-that-proposes-waits-on-the-persons-round-in-boom' is valid".
- `openspec status --change a-stage-that-proposes-waits-on-the-persons-round-in-boom`
  gives 4 of 4 artifacts complete: the proposal, the specs, the design
  and the tasks.

## The requirements and their scenarios

Each scenario's test was read against the scenario's words, and each
task's own check was run once as the task names it:

| Task | Check | Outcome |
|---|---|---|
| 1.1 | `cargo test -p flume --test profiles kinds_weir::the_kinds_profile_passes_the_kinds_scenarios` | 1 passed |
| 1.2 | `cargo test -p flume-events -p flume-host-socket --test generated the_generated_rust_is_what_weir_writes` | 1 passed in each crate |
| 1.3 | `cargo test -p flume-seams a_stage_held_before_proposes_nothing` | 1 passed |
| 1.4 | `cargo test -p flume --test profiles -- kinds_weir::a_stages_proposes_is_read_through_weirs_crate kinds_weir::flumes_own_kinds_propose_nothing` | 2 passed |
| 2.1 | `cargo test -p flume-fakes --test fakes the_fake_claims_scripts_rounds_in_turn` | 1 passed |
| 2.2 | `cargo test -p flume-conformance --test seams the_fake_claims_pass_the_claims_scenarios` | 1 passed |
| 2.3 | `cargo test -p flume --test profiles kinds_weir::the_binding_names_a_claims_profile` | 1 passed |
| 3.1 | `cargo test -p flume --test profiles claims_boom::the_boom_profile_names_an_origin` | 1 passed |
| 3.2 | `cargo test -p flume --test profiles claims_boom::the_boom_profile_reads_boom_waits_answer` | 1 passed |
| 3.3 | `cargo test -p flume --features tools --test tools claims_boom::the_boom_profile_passes_the_claims_scenarios` | 1 passed, against boom 0.38.0 |
| 4.1 | `cargo test -p flume-seams a_proposing_stages_round_round_trips` | 1 passed |
| 4.2, 5.1, 6.1, 6.2, 7.1 to 7.6, 8.1 | `cargo test -p flume-conformance --test engine a_stage_that_proposes_waits_on_the_persons_round` | 1 passed: all 25 proposing stages scenarios |
| 9.1 | `sluice exec bolt/a-stage-that-proposes-waits-for-the-persons-round -- moon run site:build` | passed, every internal link valid |

Each ran through `devenv shell --`.

### The crates' whole suites

Beside the tasks' checks, the suites of the crates the change touches
ran once:
`sluice exec bolt/a-stage-that-proposes-waits-for-the-persons-round -- moon run seams:test fakes:test core:test conformance:test flume:test`.
`seams` (166), `fakes` (85) and `core` (131) passed whole. Two tests
failed, neither in a file the branch changes:

- `flume-conformance` `no_tool::no_tool_is_named_outside_a_profile`:
  "a tool is named outside a profile (core.1):
  `crates/flume/tests/socket.rs:541: claude`". The line is the base's,
  from `9d7e06aa0` (`test(host): each room a waiting stage lacks reads
  in the decision's words`), which
  `bolt/a-stage-that-proposes-waits-for-the-persons-round` holds. Its
  fix, `947adfd13` on `fix/main--no-test-names-a-tool-outside-a-profile`,
  is not in the base yet. The search lists every hit, and this is the
  only one: the branch adds none.
- `flume` `socket::an_unreachable_cloud_is_tried_again_on_a_bounded_backoff`:
  "the open 1 came 2s after the one before, its step 1s". The backoff
  (`crates/flume/src/host/socket.rs`, `backon` with jitter) and its test
  are unchanged on the branch, and `Cargo.lock` moves no crate they use.
  Run alone, the test passed 8 times of 8: a flake of its random pause
  under the load of the run.

moon stopped the run at the first failure, so the test binaries after
each failing one were run alone, once:
`cargo test -p flume-conformance --test seams --test suite` (16 and 1
passed), `cargo test -p flume --test telemetry` (6 passed) and
`cargo test -p flume --doc` (none). `conformance`'s `engine` passed its 4,
`the_engine_passes_its_scenarios` among them, and `flume`'s other
binaries passed whole: the unit tests 534, `commands` 22, `host` 32,
`profiles` 260, `scratch` 2 and `socket` 40 of 41.

### kinds-profile

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| A stage's proposes read through weir's crate | A stage that proposes read | `flume` `profiles::kinds_weir::a_stages_proposes_is_read_through_weirs_crate` | passes. conclude, a conversation, proposes `narrative` then `decision`; review (`proposes = []`) and gather (none) propose nothing. `map_stage` reads weir's `Stage.proposes` alone, weir's crates at `d30fa654` |
| A stage's proposes read through weir's crate | A proposes weir refuses | the same test | passes. `proposes = "decision"` refuses the launch naming `kinds.bump.stages[0].proposes`, nothing made |
| A stage's proposes read through weir's crate | flume's own kinds propose nothing | `profiles::kinds_weir::flumes_own_kinds_propose_nothing` | passes |
| A stage's proposes read through weir's crate | A stage held before | `flume-seams` `round_trip::a_stage_held_before_proposes_nothing` | passes. A stage with no `proposes` reads as proposing nothing and writes back the same; one proposing `narrative` then `decision` round trips |
| The binding names a claims profile | A repository that binds boom | `profiles::kinds_weir::the_binding_names_a_claims_profile` | passes. `claims = "boom"` binds `boom` |
| The binding names a claims profile | A repository that binds no claims profile | the same test | passes. `place` and `merge_queue` alone leave `claims` none |
| The binding names a claims profile | A claims profile that is no name | the same test | passes. `claims = 3` is refused naming `profiles.claims` |

### claims-profile

The stand-in `boom` of `crates/flume/tests/profiles/claims_boom.rs`
answers from the fixtures under `tests/profiles/fixtures/boom/`, whose
`README.md` names boom 0.38.0.

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| The origin is Boom's repository and the place's name | An origin named | `profiles::claims_boom::the_boom_profile_names_an_origin` | passes. `elaboration:acme/study--cache`; the stand-in recorded `--version`, then `--drive dev query --json`, each in the repository's folder |
| The origin is Boom's repository and the place's name | A repository Boom does not serve | the same test | passes. The origin is refused with boom's words as given |
| The origin is Boom's repository and the place's name | A name an elaboration cannot take | the same test | passes. `study--cache_1` refused naming it and "lowercase letters, digits and hyphens", with no boom run |
| The round is boom wait's answer | Accepted | `profiles::claims_boom::the_boom_profile_reads_boom_waits_answer` | passes. Ended accepted with ada's act in entry 12; the stand-in recorded `--drive dev wait --origin elaboration:acme/study--cache --timeout 0s --json` |
| The round is boom wait's answer | Sent back with notes | the same test | passes. Ended sent back by ada in entry 14, two notes with name, claim, version, paragraph and words, the second with the selected words "a drive" and the words before and after |
| The round is boom wait's answer | Dropped by a withdrawal | the same test | passes. Exit 4, ended dropped, one act `withdrawn` with no person and the reason "folded into b" |
| The round is boom wait's answer | Still waiting | the same test | passes. Exit 5 reads waiting on `a@1` |
| The round is boom wait's answer | Boom could not run | the same test | passes. Exit 3 with `boom-not-run/1` reads could not run with boom's reason; boom on no folder of `PATH` reads could not run naming boom |
| The boom the profile needs | An older boom | `profiles::claims_boom::the_boom_profile_names_an_origin` | passes. `boom 0.29.3` refuses the origin naming 0.29.3 and 0.38.0, with only `--version` asked; no boom on `PATH` refuses naming boom and 0.38.0 |
| The kinds of claims Boom keeps | The kinds | the same test | passes. invariant, decision, assumption, term, context, narrative and outline |
| The profile is held to the pinned boom | The claims scenarios against boom | `flume` `--features tools` `tools::claims_boom::the_boom_profile_passes_the_claims_scenarios` | passes in 3.96s against `boom 0.38.0` from the devenv shell. Its harness signs with an ed25519 key held in software as a security key's, through a stand-in `ssh-keygen`; makes a scratch store under its own `XDG_DATA_HOME` with `boom init --person ada`, and a scratch repository `boom repo add` registers; and proposes, sends back with a note, accepts and withdraws as each of the eight scenarios asks |

`devenv.nix` pins boom 0.38.0 from its GitHub release for
aarch64-darwin, aarch64-linux and x86_64-linux, each with its hash, and
throws naming any other system; `devenv shell -- boom --version` gives
`boom 0.38.0`.

### seam-contracts

The claims seam's scenarios are `crates/flume-conformance/src/seams/claims.rs`,
listed in `suite::every()`, run over the fake by
`the_fake_claims_pass_the_claims_scenarios` and over the boom profile by
the tools layer's `the_boom_profile_passes_the_claims_scenarios`.
`crates/flume-seams/src/claims.rs` names no tool; `boom` appears in the
core and the seams only in the name of the claim they cite.

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| The claims seam names an origin and reads a round | An origin named and refused | seam `an origin is named`, `an origin is refused` | passes over the fake and over the pinned boom |
| The claims seam names an origin and reads a round | A round read once | seam `a round that waits`, `a round accepted`, `a round sent back with its notes`, `a round dropped`, `a read that cannot run` | passes over the fake and over the pinned boom. Each read is one call of `round`, held to what its harness made |
| The claims seam names an origin and reads a round | The kinds of claims | seam `the kinds of claims` | passes over the fake and over the pinned boom. Each kind once, as the harness's store keeps them |
| The types of a round | A send back with a note on selected words | seam `a round sent back with its notes` | passes over the fake and over the pinned boom. One act `sent_back` by ada, one version, the note on paragraph 3 with "say what a drive is" and the selected words "a drive", its entry and time as made |

### seam-fakes

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| The fake claims scripts origins and rounds | Rounds in turn | `flume-fakes` `fakes::the_fake_claims_scripts_rounds_in_turn` | passes. Waiting on `a@1`, ended accepted, accepted again; the log holds three reads of the origin on `local` |
| The fake claims scripts origins and rounds | A read that cannot run while told | the same test | passes. Could not run with "the store cannot be opened", then the scripted round |
| The fake claims scripts origins and rounds | The fake passes the claims scenarios | `flume-conformance` `seams::the_fake_claims_pass_the_claims_scenarios` | passes. Each of the eight claims scenarios passes over `FakeClaimsHarness` |

### launching

The engine's scenarios run over the fakes in
`crates/flume-conformance/src/engine/proposing_stages.rs`, through
`a_stage_that_proposes_waits_on_the_persons_round`.

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| A launch of a stage that cannot propose is refused whole | No claims profile | engine `no_claims_profile` | passes. Refused naming study, conclude and "binds no claims profile for it to propose through"; no make, no held state, the fake claims not asked |
| A launch of a stage that cannot propose is refused whole | An origin the claims profile refuses | engine `an_origin_the_claims_profile_refuses` | passes. Refused naming study, conclude and the fake's words; nothing made |
| A launch of a stage that cannot propose is refused whole | A kind of claim the store does not keep | engine `a_kind_of_claim_the_store_does_not_keep` | passes. Refused naming study, conclude and `ruling`; nothing made, no origin asked |
| A launch of a stage that cannot propose is refused whole | A repeating stage that proposes | engine `a_repeating_stage_that_proposes` | passes. Refused naming make, build and "flume runs no repeating stage that proposes"; nothing made |
| A place keeps its origin | The origin kept | engine `the_origin_kept` | passes. With the fake then naming another origin, status, draft's prompt and both reads of the round name `elaboration:acme/study--cache` |

### proposing-stages

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| A stage that proposes is told its origin | The words of a stage that proposes | engine `the_words_of_a_stage_that_proposes` | passes. conclude's prompt gives its own text, the origin, "narrative and decision", "flume waits on the person's round", then the way to stop short, in that order; gather's none of them |
| A stage that proposes waits on its round where it would end | A delivered stage waits on its round | engine `a_delivered_stage_waits_on_its_round` | passes. draft's agent closed through the fake terminal, its start not live and hibernated by its round, no end, its round begun at its start; review not reached; the host runs no agent |
| A stage that proposes waits on its round where it would end | A conversation finished by its caller | engine `a_conversation_finished_by_its_caller` | passes. conclude hibernates by its round, no end recorded; a second finish is refused naming the round |
| A stage that proposes waits on its round where it would end | A long wait | engine `a_long_wait` | passes. Four settles an hour apart: never past its limit or quiet, the place's phase, current stage and ends unchanged |
| The round is read at each settle | The round goes on | engine `the_round_goes_on` | passes. The watch's settle settles the place each time, one read of the origin on `local` for each, the held state unchanged |
| The round is read at each settle | A read that could not run | engine `a_read_that_could_not_run` | passes. The settle records "the store cannot be opened" and changes nothing else, status gives the words; the next settle reads the accept and draft is delivered |
| Accept ends the stage as it would have ended | An accept moves the place on | engine `an_accept_moves_the_place_on` | passes. draft delivered with starts 1 and the round taken at entry 12, review begun, draft's session never resumed |
| Accept ends the stage as it would have ended | An accept of a landing kind's last stage | engine `an_accept_of_a_landing_kinds_last_stage` | passes. No submission while it waits; once accepted, draft delivered and the place submitted at its head |
| Accept ends the stage as it would have ended | An accept of a conversation | engine `an_accept_of_a_conversation` | passes. conclude reads finished and the place goes on as its kind says |
| Send back resumes the stage's own session with the notes | Two notes sent back | engine `two_notes_sent_back` | passes. `flume:<repository>:paper--cache:draft:1.1` live carrying session `s-1`, resumed by the round, starts still 1, the round taken at entry 14; its prompt names the send back by ada in entry 14, each note with `a@1` and its paragraph, the second on "a drive", and ends with the way to stop short |
| Send back resumes the stage's own session with the notes | The next round | engine `the_next_round` | passes. Quiet again, draft waits on `a@2` with its round begun at the resume; a later accept of `a@2` ends draft delivered |
| Drop drops the place | The person drops the proposal | engine `the_person_drops_the_proposal` | passes. Over `dropped`, no agent closed, the words naming "dropped by ada in entry 16" and the origin |
| Drop drops the place | The author withdraws the proposal | engine `the_author_withdraws_the_proposal` | passes. Over `dropped`, no agent closed, the words naming "withdrawn by its author" and "folded into b" |
| A stage takes only a round of its own, once | Nothing proposed | engine `nothing_proposed` | passes. draft ends short needing an answer, its words naming the origin and `flume retry paper--cache`; the caller gets one notice of it |
| A stage takes only a round of its own, once | A resumed agent that proposes nothing | engine `a_resumed_agent_that_proposes_nothing` | passes. The same send back read again ends draft short naming the origin, with one resume and no second |
| A stage takes only a round of its own, once | A round of an earlier place of the same name | engine `a_round_of_an_earlier_place_of_the_same_name` | passes. An accept made an hour before the new start is not taken; draft ends short naming the origin, never delivered |
| A stage takes only a round of its own, once | Two settles read one accept | engine `two_settles_read_one_accept` | passes. A second settle run before the first's write: one end of draft delivered, review begun with starts 1 |
| A caller's acts on a stage that waits on its round | A message while the round goes on | engine `a_message_while_the_round_goes_on` | passes. draft:1.1 resumed by the message, carrying its session, its prompt "add the term too" then the way to stop short; quiet again, it waits on its round begun at that resume |
| A caller's acts on a stage that waits on its round | A caller's drop while the round goes on | engine `a_callers_drop_while_the_round_goes_on` | passes. Over `dropped`, no agent closed |
| Status names the round a stage waits on | Status of a waiting round | engine `status_of_a_waiting_round` | passes. Status gives draft's round on `elaboration:acme/study--cache` with `a@1` waiting since the settle's time and no unread words, the place's `claims_origin`, and a line that says "waits on the person's round" |

### The site

`site/src/content/docs/reference/configuration.md` gives the `claims`
key of `[profiles]`, `"boom"`, and the boom 0.38.0 it needs;
`site/src/content/docs/guides/kinds.mdx` gives the stage's `proposes`
field and a section, "A stage that proposes", on its origin, its wait,
accept, send back, drop and no round of its own. Neither names a cloud's
product.

## Notes

- The base has not moved since the branch was cut:
  `origin/bolt/a-stage-that-proposes-waits-for-the-persons-round` is
  still at `39a38e276`.
- `claims-profile` and `proposing-stages` are new capabilities; the
  archive makes their specs. `kinds-profile`, `launching`,
  `seam-contracts` and `seam-fakes` exist, and the archive adds the
  change's requirements to them.
- The design's section 13 proposed five claims to Boom, each caused by
  the accepted `a-stage-that-proposes-waits-on-the-persons-round-in-boom@1bb83d5e4340`.
  Boom gives them still proposed, waiting on the person:
  `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed@5c00dee9bd46`,
  `code-outside-a-profile-names-no-tool@b5d4362bd9a3`,
  `a-delivered-stage-ends-once-its-agent-is-quiet-and-the-next-stage-follows@466cfc1948e7`,
  `a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done@1a3d8d804385`
  and the new decision
  `flume-reads-a-proposing-stages-round-at-each-settle-through-its-claims-seam@b9b502a05a4f`.
  The code cites them; the person takes them in one batch with
  `boom accept --cause a-stage-that-proposes-waits-on-the-persons-round-in-boom`.
- The proposed version of `code-outside-a-profile-names-no-tool`
  (`b5d4362bd9a3`) counts a `boom` command or flag outside a profile as
  a breach. `crates/flume-conformance/src/no_tool.rs` does not search
  for boom, and no task asks it to. Read by hand, the branch's `boom`
  outside `crates/flume/src/profiles/claims/boom/` is in the names of
  the claims the code cites, in `profiles.rs`'s list of the built-in
  profiles beside sluice's, in the profile's and the binding's tests,
  and in the engine scenario "An origin the claims profile refuses",
  whose fake refuses with the spec's own words "boom finds no
  repository for this folder". The core and the seams name no tool.
