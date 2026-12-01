# Verify

The change `flume-hosts-socket-schema-version-1` on `change/flume-hosts-socket-schema-version-1` at `8e926bec`, cut from `main`.

## The whole checks

`sluice exec main`, once, as the branch stands: **passed**, 51 tasks, recorded under their keys for `8e926be`. They are the `check-fast` and `check-tools` layers that `.config/sluice.toml` requires of `main`, `flume:tools` among them.

The new project's tasks:

| task | outcome |
|---|---|
| `host-socket:format` | passed |
| `host-socket:lint` | passed |
| `host-socket:test` | passed: `version_one_holds_the_capacity_alone`, `the_generated_rust_is_what_weir_writes`, `each_example_reads_through_its_type_and_its_schema`, `the_schema_takes_each_range_and_refuses_beyond_it`, `the_capacity_is_closed` |

`root:format`, `root:layers`, `root:specs` (58 items, 0 failed), `root:changes` and `site:build` also passed, the checks that tasks 1.1, 2.3 and 3.1 name.

## OpenSpec

- `openspec instructions apply --change flume-hosts-socket-schema-version-1 --json`: state `all_done`, 8 of 8 tasks done.
- `openspec validate flume-hosts-socket-schema-version-1 --strict`: `Change 'flume-hosts-socket-schema-version-1' is valid`.

## The spec `host-socket-schema` against the work

| requirement | scenario | held by |
|---|---|---|
| The socket's schema is one folder in a store's form | weir reads the schema | `crates/flume-host-socket/schema/v1/`, `Capacity.schema.json` with `x-permission` at its root and `shared.schema.json`. `weir_schema::check` and `check_schema` in the store form refuse nothing (`tests/generated.rs`, `tests/schema.rs`) |
| The socket's Rust is what weir's generator writes from its schema | Alike | `the_generated_rust_is_what_weir_writes` finds no difference between `src/generated/` and what weir at `def4ff55` writes |
| | A file changed by hand | the same test changes the last byte of a copy of `v1.rs` and holds that the one difference names `v1.rs` |
| Version 1 holds the host's capacity alone | The capacity and its permission | `version_one_holds_the_capacity_alone`: versions `[1]`, messages `["Capacity"]`, `v1.Capacity`, `fw.host.report`, the host's and the stream's required fields |
| A count, a bound, a room and a priority are integers in their ranges | A full host | `the_schema_takes_each_range_and_refuses_beyond_it`, `full()` |
| | An unbounded host | the same test, `unbounded()`, with priority -5 |
| | A number out of its range | the same test: a bound of 0, a room of -1, a stream's running of -1, a stream's bound of 0 and a priority of 1.5. Each is refused at its own pointer alone |
| A capacity holds at most 16 streams, each named in 1 to 64 characters | The most streams and the longest name | the same test, `streams(16)`, the first named in 64 characters |
| | Too many streams or a name out of its length | the same test: 17 streams, 65 characters and the empty string, each refused at its own pointer |
| A capacity holds no field its schema does not name | A field beside the capacity's or a stream's | `the_capacity_is_closed`: `host`, a stream's `labels` and a missing `streams`, each refused by the schema and by `v1::Capacity` |
| Each example of the socket reads through its type and its schema | Each example | `each_example_reads_through_its_type_and_its_schema`: both examples pass the schema, with `shared.schema.json` retrieved from the version's folder and nothing fetched, and come back from `v1::Capacity` as the same JSON. The test also holds that `v1` is the one version folder and `Capacity` its one message file |

## The design and the tasks against the work

- Decision 1 and task 1.1: the crate `flume-host-socket` is at the workspace's version, edition and licence, with `publish = false`, `doctest = false`, `livestore-schema`, and `weir-schema` and `jsonschema` as dev-dependencies, each with a comment. It is in `Cargo.toml`'s `members` and in `Cargo.lock`. `.moon/workspace.yml` lists it as `host-socket`, and its `moon.yml` has the inputs that `crates/flume-events/moon.yml` declares, for its own folder. `lib.rs` names the two claims and no tool.
- Decision 3: the ranges, the 16 streams, the 1 to 64 characters, the `stream` definition in `shared.schema.json`, and the two examples are as the design's table gives them. Each integer is an `i64` and no newtype.
- Decision 4 and task 2.3: `lib.rs` takes the generated Rust under `#[rustfmt::skip]`, and `treefmt.nix` excludes `crates/flume-host-socket/src/generated/*` with its reason.
- Decision 6: no file under `crates/flume-events/` changes, and no spec that the change beside this one changes.
- Task 3.1: `README.md`, `CLAUDE.md` and `site/src/content/docs/architecture/overview.md` name `flume-host-socket` (`host-socket`), and none names a cloud's product.

## Outcome

The whole checks pass, OpenSpec reads every task done and the change valid, and the work meets each requirement and scenario of `host-socket-schema`. The change is ready to archive.
