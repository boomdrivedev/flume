# Proposal

## Why

The person wants to see a flume place on the staging page through LiveStore. Their words, 2026-12-03: "signin/host are givens. i want to see something with livestore. like a boom claim or a flume place". Today flume opens one store, `flume_local`, with no backend, so nothing of a place leaves the host. weir-resident already syncs a store while a `host.toml` names its drive, and sluice already sends each submission to the store of the drive its caller names. flume is the step that is missing.

## What Changes

- A launch names its place's drive: `flume launch --drive <id>`, and the same field in the launch's JSON form and in the `launch` tool over MCP. A drive that no attachment of the host names, or no drive, gives the place the drive `local` (`a-places-drive-is-the-one-its-launch-names`). The place's document keeps its drive.
- flume host opens one store for each drive it serves: `local`, each drive that an attachment names, and each drive whose store lies in flume's state folder. A drive that an attachment names opens with that account's `host.toml`, so weir-resident syncs it with the cloud.
- flume host commits each event of a place in its drive's store. Status, the questions, the members' moves and every other reader read the place from that store.
- Status gives each place's drive. `flume store` gives every store of the host. **BREAKING**: the document of `flume store --json` and of the socket's `read` ask holds a list of stores, and the socket's `read` and `commit` asks name their drive.
- flume names the place's drive to sluice when it submits: `sluice submit <base> --drive <id>`. flume hands work to no sluice before 0.114.0, the first that takes `--drive`, and the tree pins sluice 0.115.1.
- No path keeps `flume_local` beside the drives' stores for places launched before this change. Those places were all launched with no drive, so they are the drive `local`'s already.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-stores`: a place goes to the store of its drive, and flume host opens, leads and brings into line one store for each drive it serves.
- `drive-store-profile`: the profile opens the store of any drive, with a backend where an attachment names the drive.
- `launching`: a launch names its place's drive, and the place keeps it.
- `command-line`: `flume launch --drive`, `flume store` over every store, and the socket's asks that name a drive.
- `place-status`: status gives each place's drive.
- `merge-queue-profile`: the submit names the place's drive, and flume needs sluice 0.114.0.
- `question-moves`: flume host follows the moves of each store, and answers each with the host's id for that store's drive.
- `seam-contracts`: the stores of the host's drives, and the drives that the host's attachments name.
- `seam-fakes`: the fake stores of several drives, and a fake host that names its attached drives.

## Impact

- Code: `crates/flume-seams` (the drive stores seam, the host's attached drives, the place's drive), `crates/flume-core` (the launch, `drive_of`, every reader and writer of the store, status), `crates/flume-fakes`, `crates/flume-conformance`, `crates/flume` (flume host's stores and lead, its socket, `flume store`, `flume launch`, the MCP `launch` tool, the attachments, the sluice profile).
- Dependencies: sluice's pin in `devenv.nix` moves to 0.115.1. weir stays at `4ab932d`, whose weir-resident already syncs a store from a `host.toml`.
- Docs: the site's command and state reference pages.
- Operations: once a release holds this change, deneb's store needs one move by hand. See the design's migration plan.
