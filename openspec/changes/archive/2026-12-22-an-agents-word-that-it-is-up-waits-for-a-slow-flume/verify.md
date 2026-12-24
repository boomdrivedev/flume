# Verify

Verified at `f4842d706` against `bolt/flume-hears-each-agent-that-is-up` at `87a0525`. The checks pass, and the work meets each requirement of the change's specs.

## The checks

`sluice exec bolt/flume-hears-each-agent-that-is-up`, run once, exits 0: `passed: 19 tasks`, no test failed. sluice left out `site:release`, which runs only in forge.

## OpenSpec

- `openspec instructions apply --change an-agents-word-that-it-is-up-waits-for-a-slow-flume --json`: 13 of 13 tasks done.
- `openspec validate an-agents-word-that-it-is-up-waits-for-a-slow-flume --strict`: valid.

## Requirements

| Capability | Requirement | Result | Shown by |
|---|---|---|---|
| claude-code-plugin | The acks need no answer from flume host | met | `a_start_goes_on_by_itself_after_flume_host_was_silent`, `a_start_goes_on_by_itself_after_flume_host_was_away`, `the_acks_build_no_core_where_the_record_file_stands` |
| claude-code-plugin | An ack is taken only from the start its record names | met | `an_ack_is_taken_only_from_the_start_its_record_names`, `a_record_file_is_read_only_by_its_own_start` |
| claude-code-plugin | An agent with no record file acks through flume host | met | `an_agent_with_no_record_file_acks_through_the_core` |
| claude-code-plugin | A hook's ask to settle an agent begun otherwise is bounded | met | `a_prompt_in_another_mode_is_blocked_while_flume_host_is_silent`, `a_hooks_settle_ask_ends_at_its_moment` |
| own-settings | Nothing passed where no layer gives own settings | met | the engine's two scenarios of it, whose commands list the start's record alone |
| stage-runs | A start goes on from a word written while flume host was silent | met | the silent and away tests above, and the engine's scenario of an agent at its empty prompt |
| start-integrity | A start's record stands in its own file before its agent opens | met | the engine's three scenarios of the record file |

"Met" rests on reading the code and on each scenario's test. Each test named here passed in the checks, and the engine's scenarios passed in `the_engine_passes_its_scenarios`.

## Seen by reading

These break no scenario.

- **"Within a few of the watch's bounds" is tested loosely.** The silent and away tests serve flume host with a bound of 1 second and allow 30 seconds for the start to go on.
- **One page's list is not whole.** `site/src/content/docs/guides/agent-settings.md` lists flume's own variables that an agent starts with, and does not name `FLUME_RECORD`. It did not name `FLUME_BRANCH` before this change either. The Claude Code guide and the configuration reference both name `FLUME_RECORD`.
