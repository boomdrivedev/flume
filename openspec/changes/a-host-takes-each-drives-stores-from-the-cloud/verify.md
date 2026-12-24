# Verify

The whole checks pass, OpenSpec takes the change, and the work meets each
requirement and scenario of the change's specs.

## The whole checks

`sluice exec bolt/flume-learns-what-each-drive-syncs-at-each-connection`,
run once on `change/a-host-takes-each-drives-stores-from-the-cloud` at
`12377022b`. moon said "50 completed (38 cached)"; sluice ran `flume:lint`
again, which passed, said "passed: 49 tasks (37 replayed)", recorded 12
results for `1237702` and exited 0.

- Run afresh, among them: `flume:test`, `flume:lint`, `flume:calls` and
  `flume:format`.
- From the cache, among them: `host-socket:test`, `host-socket:lint`,
  `host-socket:schema-generated` and `site:build`.

## OpenSpec

- `openspec instructions apply --change a-host-takes-each-drives-stores-from-the-cloud --json`:
  `state` `all_done`, 10 of 10 tasks done.
- `openspec validate a-host-takes-each-drives-stores-from-the-cloud --strict`:
  "Change 'a-host-takes-each-drives-stores-from-the-cloud' is valid".

## The specs against the work

Read against the diff of the apply stage's commits, `1531a2af3` to
`12377022b`. Each test named here passed in the whole checks.

- `host-socket-schema`: version 8's two messages, their permission and
  their fields by `version_eight_holds_the_drives_with_their_stores`; the
  forms of its drives by `version_eights_drives_take_their_forms`; its Rust
  by `the_generated_rust_is_what_weir_writes` and
  `each_example_reads_through_its_type_and_its_schema`; the versions, the
  names and the check by `the_sockets_versions_and_names_are_weirs` and
  `check_holds_a_message_to_its_schema`; the pinned copy by
  `the_crate_holds_no_schema_of_its_own` and
  `each_version_the_crate_gives_is_marked_stable`. Between the two pins,
  `sockets/flume-host/` of the published schemas gains `v8/` and its mark
  and changes no file of versions 1 to 7, and `v1.rs` to `v7.rs` are
  unchanged.
- `host-socket`, "Each drive takes its stores from v8.Drives": by
  `each_drive_takes_its_stores_from_the_clouds_drives` and
  `a_messages_stores_are_kept_as_it_gives_them`.
- `host-socket`, "A v2.Drives and the v8.Drives after it are kept as one":
  by `a_v2_drives_and_the_v8_drives_after_it_are_one_write` and
  `a_v2_drives_with_no_v8_drives_after_it_is_kept`, which holds another
  frame, a `v8.Drives` that does not read, silence, a drop, a close and a
  stop.
- `host-socket`, "Each drive keeps its stores at a v2.Drives": by
  `a_socket_opened_again_leaves_each_drives_stores`, on a cloud of version
  7, `drives_alike_leave_each_drives_stores_unwritten`,
  `drives_changed_keep_each_drives_stores_by_its_id` and
  `a_drive_left_out_goes_and_the_others_keep_their_stores`.
- `host-socket`, a person's file and the frames left unread: by
  `a_host_toml_a_person_wrote_stays_as_written`,
  `a_frame_flume_host_does_not_take_is_left_unread` and
  `follows_that_do_not_read_are_left_unread`.
- `drive-repositories`, "A drive made on the page, with its stores": by
  `the_repositories_go_again_at_each_change`.
- The page `reference/commands.md` says what task 4.1 asks.
