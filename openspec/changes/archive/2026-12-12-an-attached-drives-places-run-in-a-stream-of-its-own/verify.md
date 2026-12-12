# Verify

The change `an-attached-drives-places-run-in-a-stream-of-its-own` on
`change/an-attached-drives-places-run-in-a-stream-of-its-own` at
`0b3199165`, cut from `bolt/each-drive-runs-in-its-own-stream` at
`9af0b9309`.

## The whole checks

`sluice exec bolt/each-drive-runs-in-its-own-stream`, run once, exit 0:
the gate's checks (`check-static`) for the projects the branch affects
since `9af0b93`.

| task | outcome |
|---|---|
| `nix:typecheck` | passed |
| `root:format` | passed |
| `seams:format`, `seams:lint` | passed |
| `core:format`, `core:lint` | passed |
| `fakes:format`, `fakes:lint` | passed |
| `conformance:format`, `conformance:lint` | passed |
| `flume:format`, `flume:lint` | passed |

`passed: 12 tasks`, recorded under their keys for `0b31991`.

## OpenSpec

- `openspec instructions apply --change an-attached-drives-places-run-in-a-stream-of-its-own --json`:
  state `all_done`, each of the 14 tasks done.
- `openspec validate an-attached-drives-places-run-in-a-stream-of-its-own --strict`:
  `Change 'an-attached-drives-places-run-in-a-stream-of-its-own' is valid`.

## The specs against the work

Each scenario is read against the test it names. The gate runs no test
(`.config/sluice.toml`), so the tests ran as each task's own check at
apply, and not again here. The decision the deltas cite,
`an-attached-drives-places-run-in-a-stream-of-the-drives-own@a90a6a265f0c`,
is accepted in Boom.

### seam-contracts: The host gives the drives that its attachments name

`Host::attached_drives` gives `Vec<AttachedDrive>`, each by its id with
its name, in order of the id (`crates/flume-seams/src/host.rs`);
`attach::attached_drives` keeps the name of the first account's file to
name a drive, by `BTreeMap::entry(..).or_insert`, over the accounts' files
in their order (`crates/flume/src/host/attach.rs`), and the real host
gives it (`crates/flume/src/host/mod.rs`).

- "The fake host's drives": `the_fake_host_scripts_its_attached_drives`
  sets `drv-b`, `drv-a`, names `drv-a` `vpp`, and reads `drv-a` named
  `vpp` and `drv-b` with none, then none. Met.
- "The host's attachments":
  `the_attached_drives_are_each_drive_an_accounts_host_toml_names` writes
  `acct-1` (`drv-b`), `acct-2` (`drv-c`, `drv-a` named `vpp`), then
  `acct-3` (`drv-a`, `drv-b`, each `atlas`), and reads `drv-a` named
  `vpp`, `drv-b` and `drv-c` with none before and after the third file,
  and none from a missing folder. Met.

### streams: A place's stream is chosen once, at its launch

`Engine::stream_of` takes the place's drive, read by `drive_named` before
the stream, and after `stream_for` gives a drive other than `local` its
stream from `StreamFrom::Drive`, else `default`; the check against
`host_streams()` refuses a stream that is none of the host's, and the
refusal for a drive's source is `the place's drive names`
(`crates/flume-core/src/launch.rs`). `StreamFrom::Drive` is spelled
`drive` (`streams_and_pools_as_the_configuration_names_them`).

- "An undeclared stream": `an_undeclared_stream` attaches `drv-a` named
  `vpp`, launches `drv-a` with `--stream nightly`, is refused naming
  `nightly`, and nothing is made. Met.
- "A place of an attached drive": `a_place_of_an_attached_drive` gives
  the fix of `drv-a` `vpp` from `drive` and the other `default` from
  `default`, each in status's JSON form and in the held state;
  `a_drives_stream_line` gives `  stream vpp (from drive), intent of /r
  on main`. Met.
- "The host's word over the drive's": `the_hosts_word_over_the_drives`
  gives `work` from `host-repository`. Met.
- The scenarios the change keeps ("Each source in its order", "The
  launch's stream", "The stream fixed at the launch", "A later place of
  an intent") are as the spec gives them, and their engine scenarios
  stand.

### streams: Each attached drive has a stream of its own

`drive_streams` names each attached drive's stream by its name, else by
its id where it has none, an empty one, or shares it
(`crates/flume-core/src/drive.rs`; `a_drives_stream_is_its_name_else_its_id`).
`Engine::host_streams()` adds each that the configuration does not
declare with no settings, and every reader of the host's streams in the
core reads it: `launch.rs`, `room.rs` (the queue, status and so the
capacity the host sends), `list.rs`, `open.rs`, `standing.rs`,
`terminals.rs`. No reader of `host.streams()` stands outside
`host_streams()`.

- "Two drives, each its stream": `each_attached_drive_has_its_stream`
  reads status's streams `atlas`, `default`, `vpp`, and an open of `vpp`
  shows the session `vpp` from `stream-name`, the window titled `vpp`.
  Met.
- "Two drives of one name": the same scenario reads `default`, `drv-a`,
  `drv-b`, `drv-c`. Met.

### streams: A drive's stream takes the host's settings unless the host declares it

- "A drive's stream that the host does not declare":
  `a_drives_stream_takes_the_hosts_settings` opens the agent in the
  session `vpp` from `stream-name`, on `work`'s `work-1`, and status gives
  `vpp` at priority zero, no bound, one running, its multiplexer `fake`
  from `host` and its title `vpp` from `stream-name`. Met.
- "The host declares the drive's stream":
  `a_declared_drives_stream_keeps_its_settings` declares `[streams.vpp]
  agents = 1`; both fixes run in `vpp` from `drive`, one agent opens, and
  the second waits on `vpp`'s bound of one in the host's queue. Met.

### the-list: The list gives a line for each attached drive's stream

- "An attached drive's stream": `an_attached_drives_stream_in_the_list`
  gives `default · session own · not running` and `vpp · session vpp ·
  runs`. Met.

### The site

`guides/agent-settings.md` gives `drive` after `host-kind` and before
`default` with the drive's stream's settings, `reference/state.md` adds
`drive` to the stream's `from`, and `reference/commands.md`'s `--stream`
gives the drive's stream in the order. Met.

## Outcome

The whole checks pass, every task is done, the change validates strictly,
and the work meets every requirement and scenario of its deltas. The
change is archived.
