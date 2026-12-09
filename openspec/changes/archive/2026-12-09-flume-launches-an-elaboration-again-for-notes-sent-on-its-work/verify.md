# Verify: flume-launches-an-elaboration-again-for-notes-sent-on-its-work

Checked on 2026-12-09 at
`change/flume-launches-an-elaboration-again-for-notes-sent-on-its-work`
7100ac0d4, cut from
`bolt/flume-launches-an-elaboration-again-for-sent-notes` at 02e1eaeb2,
which is still the bolt's head on origin. The check covers the change's
proposal, design, four delta specs and tasks.

**The work holds, and the change is archived.** The gate's whole checks
pass at 7100ac0d4. Every task is done as OpenSpec reads them, and the
change passes the strict check. Every requirement of the four specs is
built, and each of their 34 scenarios has a test that asserts its WHEN
and THEN. Each task's own check passes.

## The whole checks

`devenv shell -- sluice exec bolt/flume-launches-an-elaboration-again-for-sent-notes`,
run once with the worktree clean, ran the gate's `#check-static` tasks
that 7100ac0d4 affects against the bolt at 02e1eaeb2. It passed all 12
and recorded their results for 7100ac0:

- `seams`, `fakes`, `core`, `conformance` and `flume`: format and lint;
- `nix:typecheck`;
- `root:format`.

## OpenSpec

- **Tasks.** `openspec instructions apply --change flume-launches-an-elaboration-again-for-notes-sent-on-its-work --json`
  gives the state `all_done`: all 17 tasks of the seven groups are done,
  and none is open.
- **Validation.** `openspec validate flume-launches-an-elaboration-again-for-notes-sent-on-its-work --strict`
  answers "Change 'flume-launches-an-elaboration-again-for-notes-sent-on-its-work' is valid".

## Each task's own check

The gate runs no test, so each task's check was run once as the task
names it, after the gate:

| Task | Check | Outcome |
|---|---|---|
| 1.1 | `cargo test -p flume-fakes --test fakes the_fake_claim_store_scripts_the_sends_of_each_drive` | 1 passed |
| 1.2 | `cargo test -p flume-conformance --test seams the_fake_claim_store_passes_the_claim_store_scenarios` | 1 passed |
| 1.3 | `cargo test -p flume --test profiles claims_boom::the_boom_profile_reads_boom_sends_answer` | 1 passed |
| 1.4 | `cargo test -p flume --features tools --test tools claims_boom::the_boom_profile_passes_the_claim_store_scenarios`, against the pinned boom 0.38.0 | 1 passed |
| 2.1 | `cargo test -p flume-seams a_drives_notes_and_a_places_notes_of_round_trip` | 1 passed |
| 2.2 | `cargo test -p flume --test profiles store_state_dir::a_drives_notes_lie_in_their_own_file` | 1 passed |
| 3.1 to 6.1 | `cargo test -p flume-conformance --test engine a_send_of_notes_launches_the_kind_again`, the 24 scenarios of SN | 1 passed |
| 6.2 | `cargo test -p flume --lib a_drives_notes_and_a_place_for_notes_are_printed` | 1 passed |
| 7.1 | `sluice exec bolt/flume-launches-an-elaboration-again-for-sent-notes -- moon run site:build` | 2 tasks completed, 1 from cache |

Each ran under `devenv shell --`.

## Requirements and scenarios

Each test below exists under its name at 7100ac0d4. Each was matched to
its scenario, and its assertions were read against the scenario's WHEN
and THEN. SN is `crates/flume-conformance/src/engine/sent_notes.rs`,
run alone by `a_send_of_notes_launches_the_kind_again` in
`crates/flume-conformance/tests/engine.rs`. CS is
`crates/flume-conformance/src/seams/claim_store.rs`.

| Spec | Requirements | Scenarios | Tests | Met |
|---|---|---|---|---|
| sent-notes | 12 | 24 | SN, one function for each scenario, by its name: `an_origin_kept_after_the_tidy`, `a_later_place_of_the_same_origin`, `a_kind_that_proposes_nothing`, `a_place_launched_before`, `one_read_at_each_watch`, `a_drive_that_keeps_no_origin`, `a_drive_the_host_no_longer_serves`, `one_drive_cannot_be_read`, `notes_on_two_origins_and_on_none`, `a_send_flume_launches_nothing_for`, `two_sends`, `two_settles_at_once`, `a_settle_that_died_after_its_write`, `a_launch_made_before_its_owed_entry_was_cleared`, `the_place_launched_for_a_send`, `a_kind_its_launch_carried`, `the_new_place_proposes_under_its_own_origin`, `a_first_send`, `a_send_on_what_a_place_for_notes_proposed`, `the_brief_of_two_notes`, `the_round_cannot_be_read`, `a_base_that_no_longer_stands`, `status_of_a_drives_notes`, `status_of_a_place_launched_for_notes`; and `print.rs` `a_drives_notes_and_a_place_for_notes_are_printed` for status's words | yes |
| claims-profile | 2 | 4 | `crates/flume/tests/profiles/claims_boom.rs` `the_boom_profile_reads_boom_sends_answer` over the fixtures `sends-two.json`, `sends-none.json` and `sends-refused.json`; the tools layer's `claims_boom::the_boom_profile_passes_the_claim_store_scenarios` against the pinned boom 0.38.0 | yes |
| seam-contracts | 2 | 4 | CS `the sends after a position` (with `made_as_asked`, the note on paragraph 3 selecting "a drive" under one origin), `no send after the last entry`, `a read of the sends that cannot run`; run over the fake by `the_fake_claim_store_passes_the_claim_store_scenarios` and over boom by the tools layer | yes |
| seam-fakes | 1 | 2 | `crates/flume-fakes/tests/fakes.rs` `the_fake_claim_store_scripts_the_sends_of_each_drive` | yes |

The code, read against each requirement:

- **The origin kept.** `Engine::make_place` keeps the place's
  `claims_origin` through `notes.rs` `keep_origin`, replacing an entry
  of the same origin; a place whose kind proposes nothing names no
  origin, and nothing is written. `keep_held_origins` keeps, at each
  watch, the origin of each held place that has none kept, and writes
  nothing where each is kept.
- **The read.** `read_sends` reads each served drive (its attachments,
  its held places' drives and `local`) whose notes keep an origin, once
  for each claims profile they name, after the kept position or 0. A
  read that could not run writes only its words and time for that
  profile. A read writes, in one compare-and-set, the last entry as the
  position and each launch owed for a send after the position the
  notes hold at the write, so a settle that lost the race adds nothing.
- **The owed launches.** `owed_by` groups a send's notes by origin in
  the order written, skips a note of no origin or of an origin not kept
  under the profile, and owes none already owed or refused.
- **The new place.** `launch_notes` launches the kept kind by
  `<source>/<kind>` or the kept declaration, in the kept repository and
  drive, on the kept base, in the kept stream, at the kept priority,
  with the kept recipients and intent and nothing else, named
  `<stem>-notes-<entry>`, and keeps `notes_of`. A place that stands, or
  that the drive's store holds launched by that name on that base and
  not refused, is taken as made.
- **The brief.** `brief_of` gives the one line, each note with its
  claim, version, paragraph, selected words in their context, person and
  words, then the earlier place, its origin and each version of the last
  round with the act that closed it. Where the round cannot be read or
  gives no version, nothing is launched and the launch stays owed.
- **A refusal.** A refused launch is held with its words and filtered
  out of each later launch; flume's log line names
  `<kind>--<name>` and the entry, and none of the words.
- **Status.** `notes_status` gives each served drive whose notes keep
  an origin, with each profile's position and words, and each launch
  owed or refused. A place's status gives `notes_of`, and its line says
  it was launched for the notes sent in its entry on what its earlier
  place proposed; `flume status` prints the count and the origin beside
  it.
- **The boom profile.** `sends` runs
  `boom --drive <drive> sends --after <n> --json` in no folder, reads
  exit 0 with `boom-sends/1` as `head` and each send, a note's origin
  from its `elaboration`'s `reference` or none where null, and every
  other exit or answer as a read that could not run in boom's words.
- **The site.** `site/src/content/docs/guides/kinds.mdx` says what a
  note sent from the book does, under "Notes sent from the book", and
  names no cloud's product.

## Outside the change

- **The claims proposed to Boom.** Design 14 names three versions
  proposed under the cause
  `flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work`:
  `flume-launches-only-when-a-caller-asks-and-only-on-its-own-host@ebe21f8c84a1`,
  `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed@8f0310e47e14`
  and
  `flume-keeps-each-origin-on-its-host-and-reads-the-sends-at-each-watch@776c25abb03f`.
  Their state could not be read from this place: `boom show` answers
  that this host has no store for the drive `local`. Accepting them is
  the person's act, with `boom accept --cause`, and does not hold the
  archive.
