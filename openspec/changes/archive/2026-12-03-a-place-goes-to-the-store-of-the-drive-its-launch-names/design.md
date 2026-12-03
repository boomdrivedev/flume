# Design

## Context

See proposal.md for why.

**flume's store today.** flume host opens one store, `flume_local`, through weir-resident, with no `host.toml` (`crates/flume/src/profiles.rs`, `drive_store`). `drive_of` gives `local` for every place (`crates/flume-core/src/drive.rs`). The core holds one drive store, `Engine::drive`, and every reader and writer of the store goes through it: the launch's and the end's commits (`held.rs`), a run's start (`start.rs`), the joined read of a place (`joined.rs`), the questions brought into line (`Engine::keep_drive`), and the members' moves (`Engine::answer_moves`). flume host keeps the store in one slot, `resident::Opened`, which its lead, `DriveLead`, fills and brings into line. Every other process reaches the store through `served::SocketDrive`, whose id is always `flume_local`, by the socket's `read` and `commit` asks.

**The attachments.** `flume host attach` writes one `host.toml` for each account, at `accounts/<account id>/host.toml` under flume's configuration folder (`crates/flume/src/host/attach.rs`). Each file names the drives that its account held at the attach, by id, and nothing writes the file again. So a host learns its drives only at the attach. `host::attach::host_of_drive` already finds the account whose file names a drive, the first in the order of the accounts' ids, for the host's id in a move's answer.

**weir-resident.** At `4ab932d`, the revision that flume pins, `weir_resident::store::Opening` takes an `attached`: a `host.toml`'s path and a source of sync tokens. Where that file names the store's drive, the store syncs with the cloud at the file's origin, asks a fresh token before each connection, and pulls live. The drive `local` never syncs. A store's backend is fixed while it is open. `AttachedTokens` gives the tokens, signed by the host's key for that file in a `KeyStore` (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

**sluice.** sluice host already does this for its own store. It opens `sluice_<drive>` for the drive each submission names, with the first account's `host.toml` that names the drive, and a key store that it reaches only when a sync asks a token (sluice's `crates/sluice-store/src/drive.rs`). `sluice submit --drive <id>` names a submission's drive from 0.114.0 on. flume pins sluice 0.112.4 in `devenv.nix`, and hands work to any sluice from 0.97.0 on.

**What binds this design.** It relies on these accepted claims, each read whole: `a-places-drive-is-the-one-its-launch-names`, `a-submissions-drive-is-the-one-its-caller-names`, `each-tool-keeps-its-own-store-for-each-drive`, `a-tool-opens-its-store-for-a-drive-through-weir-resident`, `a-store-syncs-with-its-object-while-host-toml-names-its-drive`, `a-store-of-a-drive-is-named-by-its-store-and-its-drive`, `an-unattached-host-keeps-one-drive-of-its-own-named-local`, `a-host-that-is-not-attached-serves-one-drive-named-local`, `a-hosts-attachment-lies-in-flumes-configuration-folder`, `a-hosts-key-is-kept-under-the-path-of-its-host-toml`, `flume-keeps-its-held-state-on-its-host-outside-every-repository`, `flume-host-brings-flumes-store-into-line-with-the-held-state`, `each-command-of-flume-asks-flume-host`, `reads-go-through-the-resident`, `one-resident-per-tool`, `the-service-manager-starts-each-resident`, `a-members-move-on-a-places-question-is-an-event-in-flumes-store`, `flume-host-does-a-members-move-once-while-its-question-takes-it`, `a-place-is-named-in-flumes-store-by-its-trace`, `code-outside-a-profile-names-no-tool`, `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`, `one-conformance-suite-holds-every-profile-to-flumes-contracts`, `weir-residents-kit-makes-a-unit-test-the-easy-test`, `logic-is-tested-as-units-and-few-tests-run-the-binary`, `a-tool-has-no-mode-that-only-its-tests-use`, `a-gate-test-asserts-no-real-time-bound`, `tools-at-their-pinned-versions` and `one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`.

It amends one accepted claim, `flume-host-opens-its-store-before-it-binds-its-socket`, from one store to each store of the drives flume host serves (decision 3). It departs from no other claim.

## Goals / Non-Goals

**Goals:**

- A place launched with `--drive <id>`, on a host whose attachment names that drive, goes to `flume_<id>`, which weir-resident syncs with the cloud.
- Every act and every read of a place goes to its drive's store alone.
- sluice gets the place's drive with each submission of it.

**Non-Goals:**

- A drive that an account gains after the attach. The host learns its drives only at the attach, from the attach's answer that `host.toml` keeps. A new attach writes the file again.
- A store whose backend changes while it is open. weir-resident fixes a store's backend at its opening.
- A launch from an offer in a drive's store, and the lease. A later change gives a place the drive of the store that holds its offer.
- Any change to flume's events. A place's drive is the store that holds its events, so no event names it.
- Moving a place from one drive's store to another.

## Decisions

### 1. A launch names its drive, and the place's document keeps it

`flume launch` takes `--drive <id>`. The launch's JSON form and the `launch` tool over MCP take `drive`, which the MCP tool turns into `--drive` as it turns its other fields. `Launch` in `flume-seams` gains `drive: Option<String>`.

The core gives the place its drive at the launch (`a-places-drive-is-the-one-its-launch-names`). Where an attachment of the host names the drive the launch names, the place takes that drive. Where none names it, or the launch names none, the place takes `local`. The core reads the attached drives through a new fact of the host, `Host::attached_drives`: each drive that a `host.toml` of the accounts folder names, in order of its id, and none on a host that is not attached. `RealHost` reads the files through `host::attach`. The fake host scripts the list.

`PlaceRecord` gains `drive`, which the place's document keeps beside its trace, written only where it is not `local`. The document must hold it, since the store that holds the place's launch is found by it. `drive_of` gives the record's drive.

Status gives each place's `drive`. So the launch's answer, which gives the place as status does, says the drive the place took. A caller that named a drive no attachment holds reads `local` there.

Alternatives:

- A launch that names a drive no attachment holds is refused. The accepted decision gives such a place the drive `local`.
- The drive in `PlaceLaunched`. The store that holds the event already is the drive's, and a reader that has the event has its store.

### 2. The core reaches the store of each drive through one seam

`flume-seams` gains the seam `DriveStores` beside `DriveStore`:

```rust
pub trait DriveStores: Send + Sync {
    /// The store of the drive `drive`, `flume_<drive>`; where none is
    /// open for it, a store that refuses each read and commit, naming
    /// the drive and why.
    fn store(&self, drive: &str) -> Arc<dyn DriveStore>;
    /// Each drive whose store is open, in order of its id; or why they
    /// cannot be read.
    fn drives(&self) -> Result<Vec<String>, String>;
}
```

`Engine` holds `drives: Arc<dyn DriveStores>` in place of `drive`, and `Engine::with_drives` replaces `with_drive`. Each act that writes a place commits through `self.drives.store(drive_of(&place))`. `Joined::read` reads a place's facts from the store of its document's drive. `Joined::read_every` reads the places of each drive's store, and joins each document with the store of its own drive. `Engine::keep_drives(drives)` brings the stores of those drives into line in one run: it reads each store's places once and every document once, joins them through `Joined::read_every_in`, and splits the held places by their drive, so a run over several drives reads no store twice. `Engine::answer_moves(drive, host)` does the moves of one drive's store, and names the host's id for that drive.

The fakes give `FakeDriveStores`, a fake store for each drive by its id, each the fake drive store as it stands. The fake that a test gives for `local` is the one that a test of one store reads. The conformance suite's world holds the fake stores, and its engine scenarios read the store of each place's drive.

`served::SocketDrives` is the seam over flume host's socket for every other process. `store(drive)` gives a `SocketDrive` of that drive, whose `place`, `places` and `commit` asks name it, and `drives()` asks `drives`. flume host's own cores take its open stores (decision 3).

Alternatives: a `drive` argument on each call of `DriveStore`. Each store has its own id, its own wait and its own lead, so one store stays one value, and the set of them is its own seam.

### 3. flume host serves each drive that an attachment or a held place names

flume host serves `local`, each drive that a `host.toml` of the accounts folder names, and each drive that a held place's document names (`flume-host-serves-each-drive-an-attachment-or-a-held-place-names`, proposed). It learns its drives from these two facts alone, and reads no folder's name for a drive. `DriveLead::served` reads the attachments, and the held places' drives through `Engine::held_drives`, at each run of the lead. Before it binds its socket, it opens the store of each (`flume-host-opens-its-store-before-it-binds-its-socket`, the new version this change proposes). The store of `local` that does not open refuses its start, since every place of a host that is not attached is there. The store of another drive that does not open stays closed in its slot of `Opened`, with its words. It holds back no other store: flume host binds its socket and serves the others, says the words once on its standard error, and tries the store again at each run and at each ask that names its drive. The `read` document gives the open stores' places, and names each closed store with why (`places-are-independent`). An ask or a run that names a drive whose store is not open reads the attachments and the held places again. Where one names the drive, flume host opens its store then. So an attach made while flume host runs takes effect at the first launch that names one of its drives. Otherwise the ask is refused, naming the drive.

`profiles::drive_store` takes the drive and its `attached`. A drive other than `local` opens with the first `host.toml`, in the order of the accounts' ids, that reads and names it, and sync tokens that the host's key for that file signs (`a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it`, proposed). This is the rule that sluice host already follows, written into one claim that binds both tools. `host::attach` gives it as `Accounts::attached(drive)`, beside `host_of_drive`, which reads the same file for the host's id. `Accounts` holds the accounts folder, the key store and the calls' words. `flume host` gives it `host::attach::accounts()`, a key store that reaches the host's credential store only when a sync asks a token, and `host::attach::words()`. A test gives a scratch folder and a key store in memory, so no test reads the host's credential store.

`resident::Opened` holds a store for each drive by its id, and implements `DriveStores`. Each commit of each store moves `changed`, as the one store's did. `DriveLead` leads every store: each run opens what is not open, does each store's moves, and brings each store into line, in order of the drive's id. It holds weir-resident's wait on the moves of each store, and wakes at any of them. It names the host's id for each drive from that drive's attachment.

Alternatives:

- A store of any drive that does not open refuses flume host's start. One account's `host.toml` that does not read would then stop every place of the host, those of `local` among them.
- flume host serves each drive whose store's folder lies in `stores/` of its state folder. A folder's name would be a fact about the drives, and a folder that a person or another tool makes there would open a store.
- flume host opens a drive's store at the first commit that names it, as sluice host does. A read of a store's places after a restart would find a store that is not open.
- flume host serves `local` and the drives of the attachments at its start alone. An attach would need a restart of flume host.
- Each tool writes its own rule for the file that attaches a drive. Two rules of one fact drift. weir-resident is the one place where both tools can call it, and the claim holds the two alike.

### 4. The socket's asks name their drive

flume host's socket speaks protocol 4:

- `{"ask":"read"}` brings each store into line, and answers `{"document": {"stores": [{"store": "flume_<drive>", "drive": <id>, "places": [...]}, ...]}}`, each store in order of its drive's id.
- `{"ask":"place","drive":<id>,"place":<id>}` and `{"ask":"places","drive":<id>}` read that drive's store with no run of the lead.
- `{"ask":"commit","drive":<id>,"events":[...]}` commits through that drive's store.
- `{"ask":"drives"}` answers `{"drives": [<id>, ...]}`, each drive whose store is open.

Each of `place`, `places` and `commit` is a form of its own whose `drive` is a string, so a line that names no drive is not read, and no arm of the socket's code checks for one. Where the drive's store is not open and no attachment names the drive, the answer is `{"error": <words>}` naming the drive. `flume store`, with or without `--json`, prints the `read` document, so it gives every store of the host.

Alternatives: `drive` left out to mean `local`. Every client of the socket is the same binary as flume host, and a missing drive is a fault, not a place of `local`.

### 5. flume names the place's drive to sluice

`PlaceRef` gains `drive`, the place's drive. The sluice profile submits a place from its worktree by `sluice submit <base> --drive <drive> --no-wait --json`, and a base place's branch by `sluice submit <base> --head <branch> --drive <drive> --no-wait --json` (`a-submissions-drive-is-the-one-its-caller-names`). It names `local` too, so each submission names its drive. A forecast, `--check`, makes no submission and names no drive.

flume hands work to no sluice before 0.114.0, the first release whose submit takes `--drive`. That release also merges work by itself, so the one least release stands for both, and the words of a refusal name 0.114.0. `devenv.nix` pins sluice 0.115.1, with the checksums of its release's assets.

### 6. Where each behaviour is proven

- The core's units over the fakes: a launch that names an attached drive, one that names a drive no attachment holds, and one that names none; each act's commit to the store of its place's drive; the moves and the questions of each drive's store; and status's drive.
- The conformance suite's engine scenarios, over fake stores of two drives.
- flume host's units in `crates/flume/src/resident.rs`, through weir-resident's kit: the stores of the attachments' drives and of the held places' drives opened by the lead, a drive attached after the start opened at the ask that names it, a drive no attachment and no held place names refused, the store of `local` that does not open refusing the start, and the store of another drive that does not open holding back no other.
- The profile's tests in `crates/flume/tests/profiles/drive_livestore.rs`, through the kit: a drive that an attachment names opens with the cloud's backend at that file's origin, and `local` opens with none.
- flume host's units start no socket server. They drive `DriveLead`, its `lead` and `Opened` directly, and read each store through its open store (`logic-is-tested-as-units-and-few-tests-run-the-binary`).
- One end-to-end test of two drives' stores, `two_drives_places_go_to_their_own_stores`, in `crates/flume/tests/commands.rs`, runs the binary: on a scratch host whose one account's `host.toml` names one drive at an origin where nothing answers, `flume launch --drive <the drive>` and a launch with no drive, then `flume store --json` gives each place in the store of its own drive alone, and `flume status --json` gives each place's drive. The drive's store asks its sync's token of the key kept under the scratch file's path, which no credential store keeps, so nothing leaves the host.
- The binary's tests in `crates/flume/tests/commands.rs` read `flume store --json` as a list of stores, and the walkthrough `a_fixs_store_agrees_with_status_as_it_lands` reads every store's places.

## Risks / Trade-offs

- [A `host.toml` that does not read keeps the store of a drive that no file that reads names from opening.] → The store stays closed, and the others serve. flume host's line, `flume store`'s `closed` and each refused ask name the file and why. The next run after a person fixes the file opens the store. A file that does not read names no drive, so a launch gives no new place its drives.
- [A drive that an account gains after the attach never gets a place of this host.] → A launch that names it gives its place `local`, and status says so. A new attach writes the drives again.
- [flume and sluice each write the rule of the file that attaches a drive.] → One claim binds both, and the rule is one function in each tool. weir-resident is where both tools can call it.
- [Each store holds a wait and its own leader task, so a host of many drives holds many.] → A host serves the few drives of its accounts.
- [The pin of sluice moves from 0.112.4 to 0.115.1.] → The tools layer runs the sluice profile and the walkthroughs against the pinned release. A change of sluice between them that breaks flume fails those checks.

## Migration Plan

Every place launched before the change names no drive, so its document reads as the drive `local`'s, and it stays in `local`. No code moves a place. The tree holds no code for the move.

deneb runs flume today, and crew runs on it. deneb's flume is 0.38.3: its state folder `~/.local/state/flume/` holds no `stores/` folder, its configuration folder holds no `accounts/`, and each place's document, `~/.local/state/flume/places/<location, each / as %>.json`, is in the form from before the store. flume host commits no launch, no run and no end (`flume-host-brings-flumes-store-into-line-with-the-held-state`), and a read joins no document whose launch its store lacks. So on the new release, a live place whose events no store holds leaves status and its acts. An agent moves deneb's live places once, by hand, as the steps below say. It runs each command on deneb as the user `chuck`, uid 501.

1. **Gate.** The agent starts only when both releases are ready for deneb: in flume's repository, `git tag --contains <this change's landing commit on main>` names a release, and sluice's newest release is 0.114.0 or later.
2. **Drain.** The orchestrators on deneb launch no place until step 8 ends. The agent waits until deneb's places finish or land, so that `ls ~/.local/state/flume/places/*.json | grep -v @` lists as few documents as it can. A document whose name holds `@<time>` is a tidied place's. Each document that the list still gives is a live place's, and the move keeps it.
3. **Stop flume host.** `launchctl bootout gui/501/org.nixos.flume-host`. `launchctl print gui/501/org.nixos.flume-host` then answers that it finds no such service. The agent stops flume host before step 4, so no writer changes the folder while it is copied.
4. **Keep a copy.** `cp -Rp ~/.local/state/flume ~/.local/state/flume.kept-<YYYY-MM-DD>`. The agent deletes nothing, here or in any later step.
5. **Install.** deneb's configuration, `~/Code/boomdrive/afterthought/swancloud`, takes the release that step 1 names and a sluice of 0.114.0 or later, and switches: `darwin-rebuild switch --flake ~/Code/boomdrive/afterthought/swancloud#deneb`. Then `flume --version` prints that release, and `sluice --version` prints 0.114.0 or later. Where either prints an older version, the agent stops here and goes back to step 3's state with step 9.
6. **Start flume host.** Where `launchctl print gui/501/org.nixos.flume-host` gives no running service, the agent runs `launchctl bootstrap gui/501 ~/Library/LaunchAgents/org.nixos.flume-host.plist`. flume host opens an empty `~/.local/state/flume/stores/flume_local/` and binds `/private/tmp/flume-501/host-bc5eccf7fc.sock`, the first 10 hexadecimal digits of the SHA-1 of `/Users/chuck/.local/state/flume`. `flume store --json` then answers `{"stores": [{"store": "flume_local", "drive": "local", "places": []}], "closed": []}`.
7. **Commit each live place.** For each document that step 2's list gives, a script that the agent keeps outside the tree reads the document's `state` and makes the place's events below, each with `"lease": null`. It sends them in one `commit` ask, in the order the list gives, on one connection to the socket: the line `{"hello":"move/1"}`, then `{"ask":"commit","drive":"local","events":[<the events>]}`. Each event is written whole, as `{"name": "v1.<Name>", "args": {...}}`. flume host answers its hello, then `{"committed": <n>}`, where `n` is the number of events sent. Where it answers `{"error": <words>}`, the agent stops, and the place's document and the kept copy stand as they were. Each time is RFC 3339 in UTC, from the document's seconds since the epoch.

   | Event | Its args, from the document's `state` |
   |---|---|
   | `PlaceLaunched`, once | `place`: `trace.trace`. `name`: `place.name`. `kind`: `place.kind_from.identity.spelled`. `repository`: `place.address`, or `null` where it is `null`. `branch`: `place.branch`. `base`: `place.base`. `launched_at`: `trace.from`. |
   | `StageStarted`, one for each run of each stage | For each entry of `stages`, in order, and each run `r` from 1 to its `starts`: `run_id`, a new UUID version 7; `place`: `trace.trace`; `stage`: the stage's `name`; `run`: `r`; `started_at`: `start.started_at` for the run `start.n`, and `trace.from` for each earlier run, whose start time the document does not keep. |
   | `StageEnded`, one for each end of a run | Each entry of `ends` whose `of` is `stage` and whose `state` is `delivered`, `ended_short`, `finished`, `lost` or `never_begun`, in the order of `ends`, sent after the `StageStarted` of its run: `run_id`: that run's id, the run `start` of the stage `stage`; `end`: 1 for the first end of that run in `ends`, then 2 and on; `outcome`: the `state` with `_` as `-`; `ended_at`: `read_at`. An end in any other state ends no run, and has no event. |
   | `PlaceEnded`, where the work is over | Where `phase` is `{"over": ...}` or `{"gone": ...}`: `place`: `trace.trace`; `outcome`: `landed`, `dropped` or `done`, the word that `over` gives; `commit`: the landed commit, `over.landed.commit`, or `null`; `ended_at`: the phase's `at` where it has one, else the greatest `read_at` of `ends`. It is sent last. |

8. **Check.** `flume status --json | jq -r '.status.places[].store_id' | sort` gives the same ids as `trace.trace` of each document that step 2's list gives, sorted. `flume store --json | jq '.stores[0].places | length'` gives their number. The lead then asks each live place's open questions again from its held state. Each tidied place, whose document's name holds `@<time>`, is no longer in status. Its history stays only in the kept copy, `~/.local/state/flume.kept-<YYYY-MM-DD>/places/`. The orchestrators launch again.
9. **Rollback.** `launchctl bootout gui/501/org.nixos.flume-host`. Move `~/.local/state/flume` aside as `~/.local/state/flume.moved-<YYYY-MM-DD>`, and copy the kept copy back to `~/.local/state/flume` with `cp -Rp`. Switch deneb's configuration back to flume 0.38.3, and `launchctl bootstrap gui/501 ~/Library/LaunchAgents/org.nixos.flume-host.plist` where the switch did not start it. Nothing is deleted.

## The claims proposed to Boom

| Claim | Version | What it is |
|---|---|---|
| `flume-host-serves-each-drive-an-attachment-or-a-held-place-names` | `f7113a0e3011` | New decision, binding flume: flume host serves `local`, each drive an attachment names, and each drive a held place's document names, and opens a drive attached after its start at the first ask that names it. |
| `a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it` | `378d63b8627e` | New decision, binding flume and sluice: a tool opens a drive's store with the first `host.toml`, in the order of the accounts' ids, that reads and names the drive. It narrows the accepted `a-store-syncs-with-its-object-while-host-toml-names-its-drive`: a file that does not read refuses only the opening of a drive that no file that reads names. |
| `flume-host-opens-its-store-before-it-binds-its-socket` | `0b89c0285dfe` | New version, binding flume: flume host opens its store of each drive that it serves before it binds its socket. The store of `local` that does not open refuses its start, and another drive's store that does not open stays closed and holds back no other. |

The first two name `a-places-drive-is-the-one-its-launch-names` as their cause. The third names the first.
