# Verify

The work falls short: the repository's checks fail in two tasks at `0a4a98250`. The change is not archived.

## The repository's checks

`sluice exec bolt/flume-gives-each-agent-a-notice-of-its-messages` ran once, over `0a4a98250`, and exited 1: `failed: conformance:test, flume:test`. The other tasks that it ran passed, `root:openspec`, `site:build`, `core:test`, `seams:test`, `fakes:test`, `plugin-claude:test`, `conformance:coverage` and each crate's lint among them.

1. **`conformance:test`**, `no_tool_is_named_outside_a_profile` in `crates/flume-conformance/tests/no_tool.rs`:

   > a tool is named outside a profile (code-outside-a-profile-names-no-tool): crates/flume/tests/commands.rs:4358: claude

   The line is of this change's own test `a_message_asks_flume_host_to_settle_its_place`, which launches with `program=claude`.

2. **`flume:test`**, `a_target_names_an_address_or_a_place` at `crates/flume/tests/command_line.rs:516`:

   > left: Some("flume: 1 waits for place/fix--one/699021cd. caller: \"words\". Read it: flume inbox --recipient place/fix--one/699021cd"), right: Some("words")

   The test still expects a message's words typed into the agent. The caller-acts scenario "An address and a place" has them recorded at the agent's address, so the code is right and the test is of the old path. Its last assertion counts one message key in the store of the host. It reads the same old path, since the message to `fix--one` is now a delivery there too.

`cargo test` stops at the first test target that fails. No result of the `flume` crate's targets after `command_line`, `commands` and `profiles` among them, is in the run's output, so this run does not show that they pass.

## OpenSpec

- `openspec instructions apply --change <change> --json`: `all_done`, 28 of 28 tasks.
- `openspec validate <change> --strict`: valid.
- `openspec archive`: not run.

## The specs against the work

This was a reading of the code and of the tests that the deltas name, not a second run. Every test that a delta names by its function stands in the tree. The core's readings, the notice, the channel and its fallback, the repeats' times, what a start carries, hibernation, waking, the sender told and status read as the deltas give them.

- **caller-acts, "An address and a place"**: its test is the second failure above.
- **end-delivery, "A repeat already posted"**: I found no test of it. `Engine::tell` in `crates/flume-core/src/batch.rs` reads the store and the notices' times again after its claim, as the scenario asks. `messages: two settles post one repeat` runs the second settle during the first one's send, while the claims are held. It does not reach a settle that claims after another has posted and let go.
- **The `check-tools` and `check-live` layers**: not run here, as no gate requires them. So the tests of the pinned release's inbox, of the draft kept, of the fix's agent at work and of the live session were read and not run.
