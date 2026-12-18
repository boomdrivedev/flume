# Design

## Context

See proposal.md, "Why". The design rests on these accepted claims:

- The follow: `a-drive-follows-releases-by-one-choice-and-one-yes@46f567924b04` (step 3: the host that runs the drive's sources records new settings with a source that names the follow; step 4: headwater reads the follow for the packages the source asks for), `a-drive-reads-another-drives-publishes-through-headwater@f56f509ef6b9` and `a-follow-reads-releases-and-nothing-else-of-the-drive@5c6570462ba1`.
- millpond's settings: `millponds-settings-are-the-newest-settingsset-of-its-store@4c0de63139ae` (the newest `SettingsSet`, recorded whole by `millpond settings --set` only where they read), `a-millpond-command-opens-its-store-only-to-read-or-write-it@82f8890f31f1` (a read never waits; a write waits up to 30 seconds for a held store and 30 seconds for the cloud), `the-service-manager-ticks-millpond@86b51d9868a6` and `headwaters-plugin-carries-the-whole-update-path-as-one-package@6690337226c3` (headwater's adapter is declared in its own plugin).
- Settings' names: `a-settings-names-are-settled-on-its-draft-documentation@0a38fb85ae53`. The review of the configuration page settled each key and value below.
- The socket and its schema: `flume-hosts-socket-is-a-hosts-call-with-a-pinned-schema@1b2c4eb552e8`, `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@20304756bf2b`, `a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`, `each-tool-offers-only-schema-versions-the-cloud-speaks@b23fcb837246`, `a-released-schema-version-only-grows@7420e75352dd`, `a-reader-ignores-properties-its-pinned-set-lacks@642fda32dab3`, `each-stores-events-have-one-schema-and-one-generator@fdb635162496`, `each-stores-schema-is-closed-json-schema-one-folder-per-version@161f36564386`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission@75985c6e943b`, `flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once@f2b3518610fa` and `flume-host-keeps-each-drives-registered-repositories-in-host-toml@592db89b3a7b`.
- Seams and profiles: `code-outside-a-profile-names-no-tool@b5d4362bd9a3`, `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed@8f0310e47e14`, `a-profile-implements-its-seams-interface-and-nothing-of-the-core@31e73cfbee98`, `one-conformance-suite-holds-every-profile-to-flumes-contracts@cfefdcfab3eb`, `a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2` and `a-residents-core-stays-synchronous-behind-a-tokio-edge@914dd32ed8dd`.
- The host's configuration: `the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it@0770e491d65b`.
- Two tools and one answer: `a-rule-two-tools-apply-has-one-owner@9141538ac2c2` and `a-capability-is-built-once-in-the-context-responsible-for-it@978c1dd5fda6`.
- Lines and tests: `each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time@54096774622d`, `flumes-pages-and-help-speak-to-any-hosts-operator@5a7858589d34`, `a-leaked-child-fails-its-test@ca837ece1755` and `a-test-reads-no-file-of-its-hosts-home@ca9854ac7889`.

What flume and the other tools have today, on this change's base:

- `crates/flume-host-socket/schema/` holds versions 1 to 4, flume's own folder. `boomdrivedev/schemas` at `ac3cdcf11df06eff7eb14e14e7c8a3bf4425d736`, the commit that production speaks, holds `sockets/flume-host/` with versions 1 to 7 and `marks.json`, which marks each of them stable. Its versions 1 to 4 are flume's, byte for byte. weir-schema at flume's revision, `47487cc3`, refuses `marks.json` as no version; weir's main reads it.
- `v7.DriveFollows` names one drive and its follows that stand, whole: each follow's `id`, `channel` and `repositories`, each repository's `name` and its 1 to 64 `packages`. The cloud sends it for each drive of the account after the drive's `v3.DriveRepositories` on each connection, and again at each yes and each change of what a follow reads. `crates/flume/src/host/socket.rs` takes `v2.Drives`, `v3.DriveRepositories` and `v4.Spoken`, and leaves every other frame unread with one line.
- millpond's settings are TOML. `[adapters.<name>]` names the adapter that a declaration of the host declares under `<name>`, with `host`, `schedule`, a five-field cron schedule, and `config`, and with no other key. So the settings hold at most one source of each declaration. `millpond settings --drive <d> --json` answers the recorded text, or none; `millpond status --drive <d> --json` answers `host`, millpond's name of this host; `millpond settings --drive <d> --set <file>` records a file's text, exits 0 with its answer, or exits 1 with `millpond: <why>`.
- headwater's plugin declares one adapter, `headwater`, whose configuration schema names `repository`, `repositories` and `drive`, and no other key. No headwater release reads a follow.
- `[host] fetcher` and `[host] clones` are the pattern of a host's profile and a key that the managed layer alone gives.

## Goals / Non-Goals

**Goals:**

- flume's part of step 3: each standing follow becomes a source of the drive's settings on the host that runs the drive's sources, and a follow that ends leaves it, with no person's act.
- One owner for each part: the cloud tells the follows; the host's configuration says which host runs a drive's sources; millpond records the settings; headwater declares and reads the source.
- flume host's socket built from the published set that flume pins.

**Non-Goals:**

- headwater's side: the declaration of the follows' source and its read of each follow. That is headwater's change, `headwater-reads-each-follow-its-source-names`, which the decision of decision 9 binds.
- The configurer that writes `[host] sources` and `[host] inbox`, such as the set's module from the drives the host ticks millpond for.
- flume's store's schema, `crates/flume-events/schema/`, which moves to the pinned copy in a change of its own.
- Moving flume's revision of weir.
- `v5.Versions`. flume host sends no frame of version 5, 6 or 7.
- A drive's follows in `host.toml`. No tool of the host reads them there.
- A follow of another account's public repository, which a later version of the socket names.

## Decisions

### 1. The socket's schema is the pinned published copy

`devenv.yaml` pins `boomdrivedev/schemas` at `ac3cdcf11df06eff7eb14e14e7c8a3bf4425d736` as the input `schemas`, with `flake: false`, as millpond's shell pins it. `devenv.nix` gives its folder as `FLUME_PUBLISHED_SCHEMAS`. The socket's schema is `sockets/flume-host/` of that folder. `crates/flume-host-socket/schema/` goes, and no file of flume's holds a JSON Schema of the socket.

weir's generator writes `src/generated/` from the copy's version folders: `v1.rs` to `v4.rs` as they are, with `v5.rs`, `v6.rs`, `v7.rs` and a `mod.rs` that names versions 1 to 7. The crate gives `flume_host_socket::v5`, `v6` and `v7`. weir-schema at flume's revision refuses `marks.json`, so the crate's check copies the copy's `v<N>` folders, and nothing else, into a scratch folder under the target folder, and checks there. A unit test reads `marks.json` and holds each version that the crate gives to a `stable` mark (`each-tool-offers-only-schema-versions-the-cloud-speaks`).

The check is `examples/schema-generated.rs`, as `flume-events` has it, the task `host-socket:schema-generated` in `check-static` and `devenv`, which fails naming `FLUME_PUBLISHED_SCHEMAS` where it is unset. The crate's tests that read the schema's files read the copy. Their task takes `/devenv.yaml` as an input and the tag `devenv`.

- Not taken: copy versions 5 to 7 into flume's own folder. The gate of `a-tool-builds-each-schema-only-from-its-pinned-set` fails a schema folder of the tool's own.
- Not taken: version 7 alone. weir names a message `<Name>` in the lowest version that holds it, so `v7.DriveFollows` would take another variant's name than the published set gives it.
- Not taken: move flume's revision of weir to one that reads `marks.json`. Every weir crate of flume moves together, and that move is a change of its own.

### 2. flume host reads `v7.DriveFollows`

`told_of` takes `v7.DriveFollows` beside `v2.Drives`, `v3.DriveRepositories` and `v4.Spoken`, checked against version 7 as every frame is. A frame of `v6.DriveFollows`, which the cloud sends no more, is left unread as any other. A `v7.DriveFollows` writes no file of the host's. The connection hands it, with its account, to the follows' keeper of decision 6, and goes on reading at once.

A drive that the account's `host.toml` does not name is kept nowhere, and one line names the account and the drive, as for registered repositories. A drive that the host's configuration does not name among the drives whose sources it runs is handed nowhere, and nothing is said: every host of the account but one hears each drive's follows.

### 3. The host's configuration names the drives whose sources it runs

The managed layer's `[host]` gains two keys, each the managed layer's alone, as `fetcher` and `clones` are:

| Key | Values | Meaning |
|---|---|---|
| `inbox` | `"millpond"` | The profile of the host's inbox, which keeps a drive's follows as its sources. None where unset. |
| `sources` | a list of drives' ids | The drives whose sources this host runs. Each follow of such a drive becomes a source of the drive's settings on this host. None where unset. |

A `sources` that is not a list of non-empty strings, or an `inbox` that names no profile, refuses the configuration naming its key. A `sources` that names a drive while `inbox` is unset refuses it naming `host.inbox`, so a host that runs a drive's sources never drops its follows unsaid. Status gives each key with its layer. The configurer names each drive on one host of the drive.

- Not taken: the host that the drive's headwater source names in millpond's settings. A drive with no such source would have no host to record its first follow.
- Not taken: every host of the drive records. Two hosts read and write the settings apart, and a host whose copy of the store lags writes over a newer person's settings.
- Not taken: the profile alone, `[host] inbox`, as the sign. Every host that runs millpond for a drive would record its follows.

### 4. The inbox seam keeps a drive's follows as its sources

`crates/flume-seams/src/inbox.rs` holds the seam. It names no tool:

```rust
pub struct FollowedRepository { pub name: String, pub packages: Vec<String> }
pub struct Follow { pub id: String, pub channel: String, pub repositories: Vec<FollowedRepository> }
pub enum Kept { Recorded, Alike }

pub trait Inbox: Send + Sync {
    /// Makes the drive's sources name each of `follows` and no other follow,
    /// recording the drive's settings only where they differ.
    fn keep_follows(&self, drive: &str, follows: &[Follow]) -> Result<Kept, String>;
}
```

`profiles::inbox` builds the profile that `[host] inbox` names, `millpond`, or none. The core holds no inbox: flume host's edge calls it. The fake inbox keeps each drive's follows in memory, answers `Alike` where they are the same set, scripts a refusal, and logs each ask. The conformance suite runs the seam's scenarios against the fake and, over a stand-in millpond, the profile.

### 5. The `millpond` profile writes one source of the drive's follows

The profile runs, from `PATH`, `millpond settings --drive <drive> --json`, and reads `recorded.text`, or none. It forms the drive's entries: one for each repository of each follow, in the message's order, each naming the follow's id, the repository and its packages. A follow that reads no repository has no entry. The source is one of its own, so a person's sources stay as they are:

```toml
[adapters.headwater-follows]
host = "deneb"
schedule = "0 * * * *"

[[adapters.headwater-follows.config.follows]]
follow = "4f1c2a9e-8b3d-4c5e-9a7f-1b2c3d4e5f60"
repository = "madswan/web"
packages = ["pkg:github/madswan/web"]
```

The profile edits the recorded text as a TOML document, so every other table, key and comment stays as recorded:

- Where the settings hold the source and its `config.follows` gives the same entries, each entry's packages taken as a set and the entries as a set, it records nothing and answers `Alike`.
- Where the source stands, it replaces `config.follows` alone, and keeps `host`, `schedule` and every other key as recorded, so a person may move the source or its schedule.
- Where no source stands, it adds one: `host`, millpond's name of this host from `millpond status --drive <drive> --json`, `schedule` each hour, `0 * * * *`, and `config.follows`.
- Where no entry remains, the source goes whole, and where none stood, it records nothing.
- With no settings recorded and entries to name, the text holds the source alone.

It writes the text to a file of its own under the system's temporary folder, runs `millpond settings --drive <drive> --set <file> --json`, removes the file, and answers `Recorded` at exit 0. Recorded text that does not parse as TOML is refused, naming the drive and why, and nothing is written over it. Exit 1 is refused with millpond's words. A run of millpond is ended past 120 seconds, more than millpond's own two waits of 30 seconds, and is refused naming the bound.

- Not taken: the follows in the drive's `headwater` source, `[adapters.headwater]`. headwater's schema takes no `follows`, so millpond would stop that source's runs until headwater reads follows, and a source that a person keeps would carry keys of flume's.
- Not taken: one entry for each follow with its repositories nested. headwater reads releases by a follow and one repository, so one entry for each pair is what it asks.
- Not taken: the channel in each entry. The follow's id names it, and headwater's read answers it.
- Not taken: the settings written again whole from millpond's parsed answer. A person's comments and order would go.

The source's shape is one answer that flume writes and headwater reads. headwater owns it, by its declaration's schema, and decision 9's claim binds both to it (`a-rule-two-tools-apply-has-one-owner`).

### 6. flume host keeps each drive's newest follows on a task of its own

`crates/flume/src/host/follows.rs` holds the keeper, one task of flume host for every account. Each connection hands it `(drive, follows)` and never waits. The keeper:

- Keeps the newest set of each drive, so a set that comes while the drive's recording runs replaces any set that waits, and is recorded after it.
- Records one drive at a time, on tokio's blocking pool, through the inbox that `[host] inbox` names as the configuration stands at the recording. A drive that `[host] sources` no longer names at the recording is passed over.
- Says one line at each `Recorded`, naming the drive and how many follows its source names, and none at `Alike`. Each line starts with its UTC time.
- Tries a failed recording again while its set is the newest, after 1 minute, doubling to 1 hour. It says one line at a failure, naming the drive and why, and none at a failure whose words are the last one's for the drive. A drive's failure delays no other drive's recording beyond the one at a time.
- Ends with flume host. A recording that runs ends at its run's bound, and nothing more starts.

Each connection hears every drive's follows again, so a host started again, or a socket opened again, checks each drive, and records only where the settings differ.

- Not taken: the recording on the socket's own task. A write waits up to a minute on millpond, and the socket's frames and capacity would wait with it.
- Not taken: a failed recording tried again only at the next telling. A socket can stay open for days.

### 7. The flake declares the two keys

`services.flume.settings` declares `host.inbox`, a word, and `host.sources`, a list of strings, each null unless set and left out of the file where null, as `host.fetcher` is. Each description says what flume does with it and that the managed layer alone gives it.

### 8. The operator's pages

`site/src/content/docs/reference/configuration.md` gives `[host] inbox` and `[host] sources` in `[host]`'s table and among the refusals, and a section on the source that the inbox writes, with the example of decision 5. `site/src/content/docs/reference/commands.md` gives, in `flume host`'s section, what flume host does with `v7.DriveFollows`, its lines and its retry, and adds `v7.DriveFollows` to the frames it takes. Each names no cloud's product and no hosting (`flumes-pages-and-help-speak-to-any-hosts-operator`).

### 9. The decisions are proposed to Boom

Two decisions guide other work, so each is proposed to Boom with this design as its origin, under the cause `a-drive-follows-releases-by-one-choice-and-one-yes@46f567924b04`:

- `a-drives-follows-are-one-source-of-its-settings`, binding flume, headwater and millpond: decisions 5 and 6, the one source of the drive's follows, what each entry names, when the host records it and when it goes.
- `a-hosts-configuration-names-the-drives-whose-sources-it-runs`, binding flume and boomdrive, whose set writes the managed layer's two keys: decision 3.

The socket's pinned copy applies `a-tool-builds-each-schema-only-from-its-pinned-set` and needs no claim of its own. The seam and the profile stay in this change.

## Risks / Trade-offs

- [headwater declares no follows' source when this lands] → millpond's tick names the source as one that no declaration of the host declares, in its status, and runs the drive's other sources as before. The source runs once headwater's plugin declares it.
- [headwater's change chooses another name or other keys] → The claim of decision 9 holds both tools to the source's name and keys as the configuration page gives them. The profile's name and keys are one table of constants.
- [A person records settings on another host between the profile's read and its write] → The write is the newest and stands, without the person's change. The window is one run of millpond. Each connection checks the settings again, and the person records again.
- [The host's copy of millpond's store lags the cloud] → The profile edits the copy it reads, as `millpond settings --set` does for a person.
- [Two hosts name one drive in `sources`] → Each records where its read differs, the newest stands, and both add the same entries. The configurer names each drive on one host.
- [Recorded settings that millpond refuses] → The profile edits the text as TOML and millpond refuses the new text with its words, said once, and nothing is recorded.
- [The crate's tests read the pinned copy] → `host-socket:test` runs in a devenv shell, tagged `devenv`, so CI's fast job runs it no more. The gate's `host-socket:schema-generated` runs where `FLUME_PUBLISHED_SCHEMAS` is set.
- [The cloud's set moves past version 7] → flume takes a new version by moving the pin in a change of its own, and weir names each later message its own variant.

## Migration Plan

Nothing to migrate. A flume host of this change with no `[host] inbox` or `sources` records nothing, so the configurer turns it on for each drive. A host whose configuration names a drive records each standing follow at its next connection. To roll back, an earlier flume host leaves `v7.DriveFollows` unread, and the source stays in the settings as recorded; a person removes it with `millpond settings --set`.
