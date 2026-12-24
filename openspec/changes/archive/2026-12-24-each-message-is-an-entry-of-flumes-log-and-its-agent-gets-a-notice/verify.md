# Verify

The checks pass at `51c007bac`, and the work holds. The change is archived.

## The repository's checks

`sluice exec bolt/flume-gives-each-agent-a-notice-of-its-messages` ran twice, with no command after it, and exited 0 each time.

- The first run waited for room on the host while the corrections below were committed: `passed: 40 tasks (28 replayed)`, `not recorded: the worktree moved from 8ff0bde to 51c007b while the run ran`.
- So it ran once more over `51c007bac`, with nothing committed meanwhile: `passed: 40 tasks (28 replayed)`, `recorded 12 results under their keys for 51c007b`.

Both left out `site:release`, which runs only in `forge`. The commit of this report and the archive's hold no code, and the checks were not run again over them.

## OpenSpec

- `openspec instructions apply --change <change> --json`: `all_done`, 39 of 39 tasks.
- `openspec validate <change> --strict`: valid.
- Each requirement that a delta modifies or removes stands in the main specs by its name.

## The specs against the work

This was a reading of the code and of the tests, beside the runs above.

- The eight cases that the verification before found are settled, each in the code, the design or its delta as boomdrive-planner decided it. I read the code of a send with no answer in the core, herdr and Rex, and the scenarios of the claim, the answer being handed and the hibernation begun.
- I read the core's code for the notice, its times and claims, a start's prompt, the message act, the hibernation, the round, the sender told and what status says that a message waits on, and Claude Code's inbox channel.
- Each test and engine scenario that a delta names in backticks stands in the tree. I did not trace every scenario assertion by assertion.
- Nothing of the old path is left in the crates, the plugins or the site: no `flume hook deliver`, no `FLUME_DELIVER`, no deliver part and no message kept on a start.

## Corrected in this verification

boomdrive-planner decided that each of these is words alone, with nothing wrong in what flume does, and had the verification correct them.

1. `9fdac1483`, `site/src/content/docs/guides/claude-code.mdx`: where a conversation's channel is only not reached, flume tries it again at each settle; the message waits for the next session where the program gives no channel, or the channel is never reached.
2. `9fdac1483`, `site/src/content/docs/reference/commands.md`: an unforced `flume hibernate` is refused over an unread end too, naming the key, but where the place waits on an answer.
3. `9fdac1483`, `site/src/content/docs/guides/callers-and-holds.md`: the same of an unread end.
4. `51c007bac`, the place-status delta: from the begin of an agent's hibernation to its recorded exit, a waiting message waits on the next settle, as status says. The code stays. The requirement's other words are shortened to keep it within OpenSpec's 500 characters, with the same meaning.

## Not run

No gate requires the `check-tools` and `check-live` layers, so neither ran.
