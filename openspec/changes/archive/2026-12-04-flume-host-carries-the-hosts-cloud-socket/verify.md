# Verify

The verify stage of `flume-host-carries-the-hosts-cloud-socket`, on `change/flume-host-carries-the-hosts-cloud-socket` at `2784bc580`, cut from `bolt/flume-host-holds-the-hosts-socket-to-the-cloud`. The whole checks pass and the work holds.

## The whole checks

`sluice exec bolt/flume-host-holds-the-hosts-socket-to-the-cloud`, run once: **passed**, exit 0. It ran the checks that the worktree's changes since `9670ba6` affect, 11 tasks, and recorded their results under their keys for `2784bc5`:

| task | outcome |
|---|---|
| `nix:typecheck` | passed |
| `root:format` | passed |
| `core:format`, `core:lint` | passed |
| `host-socket:lint` | passed |
| `events:lint` | passed |
| `seams:lint` | passed |
| `fakes:lint` | passed |
| `conformance:lint` | passed |
| `flume:format`, `flume:lint` | passed |

`flume:lint` is clippy with `--all-targets --all-features -D warnings`, so it compiles `tests/socket.rs` and `tests/cloud.rs` too.

## OpenSpec

- `openspec instructions apply --change flume-host-carries-the-hosts-cloud-socket --json`: `state` is `all_done`. All 23 tasks are done.
- `openspec validate flume-host-carries-the-hosts-cloud-socket --strict`: `Change 'flume-host-carries-the-hosts-cloud-socket' is valid`.

## The tasks' tests

The gate runs no test, so the stage ran the tests that the tasks name once, `sluice exec bolt/flume-host-holds-the-hosts-socket-to-the-cloud -- cargo test -p flume --test socket --test command_line`: **passed**. `tests/socket.rs` passed 20 of 20, and `tests/command_line.rs` passed 22 of 22.

`cargo tree -p flume -d` names no second copy of `tokio-tungstenite`, `tungstenite` or `rustls` (task 2.1).

## Each requirement and scenario

| requirement | scenario | held by |
|---|---|---|
| flume host holds one socket for each account the host is attached to | Two accounts | `each_account_holds_a_socket_of_its_own` |
| | An attach while flume host runs | `an_attach_while_flume_host_runs_opens_its_socket` |
| A host with no host.toml opens no socket | No attachment | `a_host_with_no_host_toml_opens_no_socket`, its key store failing at any read |
| The socket opens as a host's signed upgrade at /host/v1/connect | The upgrade a stand-in cloud takes | `the_socket_opens_as_a_hosts_signed_upgrade` |
| Each open stops at the family's limit | A cloud that never answers the upgrade | `an_open_stops_at_the_familys_limit` |
| Each frame is one message of version 1 | A frame read by its schema | `the_capacity_goes_first_in_a_frame_of_version_one`, each frame checked against version 1's `Capacity.schema.json` |
| The capacity is the host's as status gives it | A host and its streams | `the_capacity_is_the_hosts_as_status_gives_it` |
| A capacity holds only what version 1 carries | Seventeen streams and a long name | `a_capacity_holds_only_what_version_one_carries` |
| The capacity goes first on each connection | A first connection | `the_capacity_goes_first_in_a_frame_of_version_one` |
| The capacity goes again once on each change of the host's room | An agent starts | `the_capacity_goes_again_once_on_each_change`, `the_resident_reads_the_capacity_at_each_change` |
| | A settle that changes nothing | `the_capacity_goes_again_once_on_each_change`, `the_resident_reads_the_capacity_at_each_change` |
| | A capacity that returns to an earlier one | `the_capacity_goes_again_once_on_each_change` |
| After a reconnect the whole capacity goes again | A reconnect with no change | `after_a_reconnect_the_whole_capacity_goes_again` |
| | A reconnect after a change | `after_a_reconnect_the_whole_capacity_goes_again` |
| Pings keep the socket alive | An idle socket | `pings_keep_the_socket_alive` |
| | A cloud that falls silent | `a_silent_cloud_drops_the_socket` |
| A socket that drops is opened again on a bounded backoff with jitter | An unreachable cloud | `an_unreachable_cloud_is_tried_again_on_a_bounded_backoff`, and the backoff starting again after 30 seconds open |
| A refusal stops the account's socket until its host.toml is written again | A statement refused | `a_refusal_stops_the_accounts_socket` |
| | A key not kept | `a_refusal_stops_the_accounts_socket` |
| | A frame refused | `a_refusal_stops_the_accounts_socket` |
| | The host.toml written again | `a_written_host_toml_opens_a_stopped_socket_again` |
| | A replaced socket | `a_replaced_socket_is_not_opened_again` |
| | A failure tried again | `a_failure_of_the_cloud_is_tried_again`, with a close of `1011` also tried again |
| flume host says one line when the cloud goes and one when it returns | Five failed tries and a return | `one_line_when_the_cloud_goes_and_one_when_it_returns` |
| A stopping flume host closes each socket | flume host stops | `a_stopping_flume_host_closes_each_socket`, which also checks a silent cloud's close is waited on for no more than 30 seconds |
| The capacity is proven at a running cloud | The host alive with its streams | `the_host_alive_with_its_streams_at_a_running_cloud` in `tests/cloud.rs`, which `flume:cloud` runs (see below) |

A read of the code against the spec found these:

- `crates/flume/src/host/socket.rs`: `open` asks `weir_attach::socket_upgrade` through `Tasks::core` and puts the TCP connection, TLS and upgrade under one `timeout(TRY_FOR, …)`. A 401 and a statement that weir does not give are refusals. Every other failure is tried again. `connection` sends the channel's capacity first, sends each change of the channel, pings every 30 seconds, drops a socket that gives no frame within 30 seconds of a ping, and stops on `1008` and `1000`. `hold` says one line when a socket drops or its first open fails and one when it opens again. Its backoff is `backon`'s, from 1 second up to 30 seconds with jitter, and it starts again after 30 seconds open. `carry` reads the capacity and the accounts folder at its start and at each move of `changed`, holds each socket in a scope of its own, stops the scope of a file that goes, and starts again a refused socket whose `host.toml` has a newer modification time.
- `crates/flume/src/resident.rs`: `serves` starts `carry` beside the watch, the status socket and the store's lead. `changed` moves after each settle (`run`), at each commit a store takes (`Opened`) and at each event in the state folder (`watch_state`). `subject` keeps `flume host:` at the start of the other tasks' lines, and each line about the cloud starts with its UTC time.
- `crates/flume-core/src/room.rs`: `Engine::capacity` reads the room queue as `host_status` does, with one `status_order` for both.
- The help of `flume host` and the site's section of `flume host` say what the socket does, and name no cloud's product, no hosting and no claim. `each_commands_help_says_its_words` holds the help.

## Not run at this stage

`the_host_alive_with_its_streams_at_a_running_cloud` needs a running cloud whose origin `FLUME_CLOUD_ORIGIN` gives. This shell had no `FLUME_CLOUD_ORIGIN`, so the stage did not run `flume:cloud`. That task belongs to no layer, never runs in CI, and runs by hand only where a cloud is running. The test compiled under `flume:lint`, is ignored unless named, as the file's other test is, and holds that the view names the scratch host `alive` with `default` at a room of 3 within 60 seconds.
