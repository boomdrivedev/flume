# Verify

The verify of `a-hosts-capacity-lists-its-waiting-stages-in-start-order`
on `change/a-hosts-capacity-lists-its-waiting-stages-in-start-order` at
`81da55e06`, cut from `bolt/flume-reports-what-waits-for-room` at
`af548e376`, on 2026-12-08.

The verdict: the whole checks pass, every task is done, the change
validates, and the work meets each requirement and scenario of its
specs. The change is archived.

## The whole checks

`sluice exec bolt/flume-reports-what-waits-for-room` ran the gate's
checks, `check-static`, once on the branch as it stands. The run checked
the projects that the branch's changes since `af548e3` affect. It passed
all 9 tasks and recorded them under their keys for `81da55e`:

- `conformance:lint`
- `core:format`, `core:lint`
- `flume:format`, `flume:lint`
- `host-socket:format`, `host-socket:lint`
- `nix:typecheck`
- `root:format`

## OpenSpec

- `openspec instructions apply --change a-hosts-capacity-lists-its-waiting-stages-in-start-order --json`
  gives `state: all_done`, with all 20 tasks done (1.1 to 1.9, 2.1, 3.1
  to 3.9 and 4.1).
- `openspec validate a-hosts-capacity-lists-its-waiting-stages-in-start-order --strict`
  gives "Change 'a-hosts-capacity-lists-its-waiting-stages-in-start-order' is valid".
- `openspec status --change a-hosts-capacity-lists-its-waiting-stages-in-start-order`
  gives 4 of 4 artifacts complete: the proposal, the specs, the design
  and the tasks.

## The requirements and their scenarios

Each scenario's test was read against the scenario's words, and the
tests of the two crates the scenarios name were run once:

- `sluice exec bolt/flume-reports-what-waits-for-room -- moon run host-socket:test`:
  19 passed, none failed.
- `sluice exec bolt/flume-reports-what-waits-for-room -- moon run flume:test-files -- --test socket --test cloud`:
  `socket` 41 passed, none failed; `cloud` 2 ignored, as they need a
  running cloud.
- `sluice exec bolt/flume-reports-what-waits-for-room -- moon run site:build`,
  task 4.1's check: passed.

### host-socket-schema

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| Version 4 holds the capacity with its waiting stages and the versions the cloud speaks | The two messages and their permissions | `flume-host-socket` `schema::version_four_holds_the_capacity_and_the_spoken_versions` | passes. Version 4 holds `v4.Capacity` and `v4.Spoken` alone, with their permissions and required fields, each stream requiring `waiting` |
| Version 4 holds the capacity with its waiting stages and the versions the cloud speaks | Versions 1, 2 and 3 as they were | `schema::version_one_holds_the_capacity_alone`, `version_two_holds_the_drives_and_the_repositories`, `version_three_holds_the_drives_repositories` | pass. `schema/v1/`, `v2/` and `v3/` have no change on the branch |
| Version 4's host and streams take version 1's forms | Instances that read; Instances that do not read | `examples::version_fours_host_and_streams_take_version_ones_forms` | passes. The host's and the stream's properties of `v4` but `waiting` are version 1's, field for field |
| A waiting stage names its place, its stage, its place in line and the room it lacks | Waiting stages that read; Waiting stages that do not read | `examples::a_waiting_stage_takes_its_forms` | passes, for 64 stages, a stage of 300 characters at line 9007199254740991, and each `lacks`; and refusing 65 stages, a place of 31 digits or holding `A`, an empty stage, one of 301 characters, a line of 0 or 1.5, and `kept-free` |
| The spoken versions are a list of versions of the socket | Versions that read; Versions that do not read | `examples::the_spoken_versions_take_their_forms` | passes. `told_of` takes the list as a `BTreeSet`, so a repeat folds into one |
| Version 4's messages hold no field their schema does not name | A field beside a message's, a stream's or a stage's | `examples::version_four_is_closed` | passes |
| Version 4's Rust is what weir's generator writes | Alike with version 4 | `generated::the_generated_rust_is_what_weir_writes` | passes. `src/generated/` holds `mod.rs` and `v1.rs` to `v4.rs`, and `src/lib.rs` gives `v4` |
| Version 4's Rust is what weir's generator writes | Each example of version 4 | `examples::each_example_reads_through_its_type_and_its_schema` | passes. `v4.Capacity` gives an example waiting on nothing and one waiting on four stages, one lacking each room; `v4.Spoken` gives `{"versions":[1,2,3,4]}` |
| The socket's check is weir's generated check | Each example passes, and a message past its file is refused | `check::check_holds_a_message_to_its_schema` | passes, the line of 0 refused naming `v4.Capacity`, `/streams/0/waiting/0/line` and `minimum` |
| The socket's check is weir's generated check | The socket's versions and names | `schema::the_sockets_versions_and_names_are_weirs` | passes. `VERSIONS` is `[1, 2, 3, 4]`, and the six names |

### host-socket

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| flume host takes the versions the cloud names in v4.Spoken as those it speaks | Versions spoken over a connection | `flume` `socket::a_capacity_of_version_four_goes_only_where_the_cloud_spoke_version_four` | passes. The first `v4.Capacity` follows the second `v4.Spoken`, the third keeps 4 spoken, the start sends one more, no frame is left unread and no file under the scratch host changes |
| A capacity of version 4 goes only where the cloud spoke version 4 | A cloud that speaks version 4; A cloud that sends no v4.Spoken; A v4.Spoken that does not name version 4 | the same test | passes. `v1.Capacity`, then two `v4.Capacity`, each passing version 4's schema; two `v1.Capacity` and no frame of version 4 in each of the other two |
| Version 4's capacity lists the account's waiting stages in flume's start order | Three stages wait in one stream | `socket::three_stages_wait_in_one_stream` | passes over the fakes: `four` (priority 10) at line 1, `three` at 2, `five` at 3, each with its store's id and stage, each lacking `host`, in status's order of `work`'s queue |
| Version 4's capacity lists the account's waiting stages in flume's start order | Each room a stage lacks | `socket::each_room_a_waiting_stage_lacks_reads_in_the_decisions_words` | passes: `host`, `stream`, `label`, `pool` |
| A waiting stage of another drive counts in line and is never named | Two accounts and a place of local | `socket::a_capacity_of_version_four_names_only_the_accounts_stages` | passes. `atlas` at lines 1 and 4, `boreas` at 3, `local` named by neither, both with version 1's host and streams |
| A capacity of version 4 lists at most 64 waiting stages in each stream | Sixty-six stages wait | `socket::a_capacity_of_version_four_lists_at_most_64_stages_in_a_stream`, and the 66 stages of `the_accounts_capacity_of_version_four_goes_again_once_on_each_change` | pass. Lines 1 to 64, one line naming `acct-1`, `work` and 2, starting with its time, and the frame passes version 4's schema |
| The account's capacity of version 4 goes again once on each change of it | A stage of the account starts; A stage of another drive comes to wait behind | `socket::the_accounts_capacity_of_version_four_goes_again_once_on_each_change` | passes. One more `v4.Capacity` under a new id listing the second stage at line 1; no frame for `boreas`'s stage |
| After a reconnect the account's capacity of version 4 goes again whole | A reconnect with no change; A reconnect after a change | `socket::after_a_reconnect_the_accounts_capacity_of_version_four_goes_again_whole` | passes. The same args under the same id, then the new stage under a new id |
| Each frame is one message of a version flume host speaks | A frame read by its schema; of version 2; of version 4 | `socket::the_capacity_goes_first_in_a_frame_of_version_one`, the repositories' tests, and `a_capacity_of_version_four_goes_only_where_the_cloud_spoke_version_four` | pass |
| The capacity is the host's as status gives it | A host and its streams | `socket::the_capacity_is_the_hosts_as_status_gives_it`, and `socket::the_capacity_gives_each_streams_waiting_stages_in_statuss_order` for task 2.1 | pass. Each stream's `waiting` is status's queue of it, place, stage and want, each with its store's id and `atlas` |
| The capacity goes again once on each change of the host's room | An agent starts; A settle that changes nothing; A capacity that returns to an earlier one; A stage comes to wait on a cloud of version 1 | `socket::the_capacity_goes_again_once_on_each_change` | passes. A reading that changes only the waiting stages keeps the `v1.Capacity`'s id, gives no words, and sends no frame |
| A frame of the cloud's that flume host does not take is left unread | Frames left unread, then one read; A drive's repositories that do not read; Spoken versions that do not read | `socket::a_frame_flume_host_does_not_take_is_left_unread` | passes. The `v4.Spoken` of version 0 is said in one line naming `acct-1` and `/versions/0` `minimum`, the socket stays open, and the next `v4.Spoken` brings a `v4.Capacity` |

The code holds the requirements beyond their tests too:

- `Engine::capacity` in `crates/flume-core/src/room.rs` builds each
  stream's `waiting` from the same `queue.waiting` and the same
  `wants(&queue).unwrap_or(RoomWanted::Host)` that `host_status` builds
  each stream's `queue` from, so the order and the room are status's.
- `socket::listed` numbers each stage of the stream before it filters
  by drive and store id, so every waiting stage counts in the line, and
  truncates to `WAITING_LIMIT` (64) after it filters.
- `Reported::speaks` extends the connection's set of spoken versions,
  so no later `v4.Spoken` takes version 4 away. `Reported::named` reads
  the drives of `host.toml` through `weir_attach::read_attachment` in a
  call of the core as each connection opens, and `spoke` replaces them
  at each `v2.Drives`.
- `LastListed` lives in `hold`, across its connections. On a
  connection's first `v4.Capacity` it keeps the last id where the args
  are the same, and the left-out line is said only under a new id.
- Once version 4 is spoken, a change of the channel sends only
  `listed_due` and never the `v1.Capacity` frame.

## Notes

- The decision of design 9,
  `flume-hosts-socket-version-4-carries-each-accounts-waiting-stages-and-the-clouds-spoken-versions`,
  stands in Boom as proposed (version `6021203b4c31`, entry 3541). No
  version is accepted yet. It waits on a person.
- The page's sentence "A stage of another drive, or of `local`, counts
  in the line of each stage behind it, and no account's capacity names
  it" in `site/src/content/docs/reference/commands.md` reads wider than
  the work. A stage of a drive that another account's `host.toml` names
  is named in that account's capacity, as "Two accounts and a place of
  local" holds. No requirement of the specs covers the page, and the
  sentence before it says rightly which stages are the account's.

## What was not run

The verify ran the gate's layer, `check-static`, as the whole checks,
and the tests of `flume-host-socket` and of `flume`'s `socket` and
`cloud` files for the scenarios. It did not run the `check-fast`,
`check-tools` and `check-live` layers whole, which no branch requires.
The two tests of `tests/cloud.rs` are ignored without a running cloud,
and the design takes no proof at a running cloud until the cloud speaks
version 4.
