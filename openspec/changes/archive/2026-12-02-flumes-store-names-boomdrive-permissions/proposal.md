# Proposal

## Why

The schemas of flume's store and of flume host's socket name each
permission with the prefix `fw.`, the prefix of Flywheel. The family is
Boomdrive now, and no name from before the rename may survive
(`the-rename-to-boomdrive`). The person chose the prefix `boomdrive.` on
2026-12-02. Version 1 of each schema is not yet spoken, so it changes in
place.

## What Changes

- **Each permission takes the prefix `boomdrive.`** The rest of each
  name stays. `fw.host.report` becomes `boomdrive.host.report`,
  `fw.launch.offer` becomes `boomdrive.launch.offer`, and
  `fw.hosts.manage` becomes `boomdrive.hosts.manage`.
- **Version 1 changes in place.** No version 2 is added, since no reader
  speaks version 1 yet.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store-schema`: each event of version 1 names its permission
  with the prefix `boomdrive.`.
- `host-socket-schema`: `Capacity` names `boomdrive.host.report`.

## Impact

- `crates/flume-events`: the `x-permission` of each of the eleven events
  of version 1, and the test that reads them.
- `crates/flume-host-socket`: the `x-permission` of `Capacity`, and the
  test that reads it.
- The generated Rust carries no permission, so weir writes it again with
  no change.
