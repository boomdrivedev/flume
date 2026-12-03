# Tasks

## 1. The permissions

- [x] 1.1 Each of the eleven events in `crates/flume-events/schema/v1/` names its permission with the prefix `boomdrive.` in place of `fw.`, and the test reads the new names. Check: `devenv shell -- cargo test -p flume-events --test schema version_one_holds_each_event_with_its_permission`.
- [x] 1.2 `Capacity` in `crates/flume-host-socket/schema/v1/` names `boomdrive.host.report`, and the test reads it. Check: `devenv shell -- cargo test -p flume-host-socket --test schema version_one_holds_the_capacity_alone`.

## 2. The generated Rust

- [x] 2.1 `crates/flume-events/src/generated/` holds what `weir schema gen crates/flume-events/schema --rust crates/flume-events/src/generated` writes, with the `weir` of the workspace's revision of weir. Check: `devenv shell -- cargo test -p flume-events --test generated the_generated_rust_is_what_weir_writes`.
- [x] 2.2 `crates/flume-host-socket/src/generated/` holds what `weir schema gen crates/flume-host-socket/schema --rust crates/flume-host-socket/src/generated` writes. Check: `devenv shell -- cargo test -p flume-host-socket --test generated the_generated_rust_is_what_weir_writes`.
