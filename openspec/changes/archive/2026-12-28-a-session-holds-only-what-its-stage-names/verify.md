# Verification

The work was read against `bolt/flume-next` at `6f9f092ee0`, merged in here, with the commits of this stage on it. It holds each requirement of this change.

## Checks

- The tests were not run by me. They ran whole and green for conformance, core and the program at `e69fe80cb1`, on another computer. That head holds all the code of this change but this stage's two fixes.
- Owed, on the bolt's newest head before main: the whole tests. No run that I know of has read this stage's two fixes, or their tests: the scenarios "session contents: A source of the host's" and "session contents: A session resumed while the sources do not read", and the changed unit test `a_plugin_goes_with_the_source_that_is_asked`.
- Owed too, since the run above names neither: the tools layer (`the_pinned_codex_takes_both_keys`, `a_listed_starts_options_stand_in_the_release`, `a_change_runs_with_what_its_stages_name`), the tests of the Nix module and the site's build.
- The merge queue's whole checks were not run by hand here. Run on the merged code: the format of the crates, and clippy with warnings denied over all targets of `flume-core` and `flume-conformance`, which type checks both. Both passed.
- `openspec validate a-session-holds-only-what-its-stage-names --strict`: valid. `openspec instructions apply`: every task done. The archive was tried in a copy first, and each of the nine specs that it writes is valid.

## Requirements

Tests of `agent-profile` are in `crates/flume/tests/profiles/agent_claude_session.rs`, and those of `kinds-profile` in `kinds_weir.rs`, where no other file is named.

| Requirement | Code | Test |
|---|---|---|
| session-contents: what a stage and its repository name, the words for tools | `flume-core/src/settings.rs` (`named`), `flume-seams/src/contents.rs` | "session contents: A repository adds its own", "Another stage's names", "Nothing named", "Two more tools"; `a_stage_names_what_its_session_holds` |
| session-contents: the host and the launch name none; `servers` | `flume/src/host/config.rs` | `the_host_names_nothing_a_session_holds`, `the_host_says_where_plugins_stand` (`session_host.rs`), "The person's setup" |
| session-contents: plugins, of a tool and of a source | `flume-core/src/settings.rs` (`held_of`), `context.rs` (`plugins`) | "The bound merge queue", "A plugin named by the repository", "One stage asks and one does not", "A source of the host's", "A session resumed while the sources do not read", "Found nowhere", "In both" |
| session-contents: a named thing that is not there | `flume/src/profiles/agent/claude/listed.rs` (`holds`) | "A skill the repository lacks" |
| session-contents and place-status: `memories` | `flume-core/src/settings.rs`, `flume/src/commands/print.rs` | `memories_are_a_setting_of_their_own` |
| agent-profile: what a listed start loads, its servers, its plugins | `listed.rs`, `plugins.rs`, `found.rs` | `a_listed_start_loads_what_is_named`, `a_starts_servers_are_written_whole`, `a_plugin_gives_its_hooks_and_its_named_skills` |
| agent-profile: the hooks that guard the work | `plugins.rs` (`guarded`, `own_guarded`) | the six tests `hook_of_…` |
| agent-profile: the person's file | `person.rs` | `the_persons_file_comes_whole`, `an_import_of_the_persons_file_is_named` |
| agent-profile: own settings, reserved keys, auto memory | `settings.rs` | `auto_memory_follows_memories`, `auto_memory_enabled_names_memories`, `agent_claude.rs` |
| agent-profile: the consent, the account's settings | `account.rs` | the three tests `consent_…`, `an_accounts_settings_still_sign_it_in` |
| agent-profile: the program itself | `wrapper.rs` (`itself`) | `a_hosts_script_is_passed_over` |
| agent-profile: the options in the pinned release | `listed.rs` (`fragments`) | `a_listed_starts_options_stand_in_the_release` |
| agent-programs: Codex's memories | `flume/src/profiles/agent/programs.rs` | `codex_is_given_memories_on_or_off`, `the_common_profile_refuses_what_its_entry_cannot_pass`, `the_pinned_codex_takes_both_keys` |
| claude-code-plugin | `plugins.rs`, the skill `setting-up-flume` | `a_plugin_gives_its_hooks_and_its_named_skills`, `the_setup_guide_asks_whether_agents_remember` |
| host-configuration | `flume/src/host/config.rs`, `nix/modules/options.nix` | `the_host_says_where_plugins_stand`, `nix/tests/every-key.nix` |
| kinds-profile: skills, tools and prompts of the newest kinds | `kinds/weir/own/change@14`, `fix@3`, `chore@3` | `the_newest_kinds_name_their_skills_and_tools`, `the_newest_prompts_hold_the_standing_lines`, `the_newest_prompts_name_and_search_the_rules`, `change_14s_propose_writes_all_that_binds_the_work`, `an_apply_starts_with_the_change_alone`, `a_task_left_open_starts_propose_again`, `a_demand_that_no_task_carried_reaches_propose`, `change_14s_verify_opens_each_artifact_that_the_brief_names`, `fix_3s_and_chore_3s_code_prompts_put_a_retrys_words_last`, `each_stage_that_plans_or_builds_holds_the_brief_and_reads_it_first` |
| own-settings | `settings.rs` (`text`) | the engine's scenarios of own settings |
| place-status: what a session was started with | `flume-core/src/status.rs`, `flume/src/commands/print.rs` (`contents_lines`) | "A name not found", "A server dropped", "A start of an older flume" |
| terminal-profiles: the terminal's hook | `flume/src/profiles/terminal/herdr/mod.rs` (`session_hook`) | `herdr_gives_its_session_hook_or_refuses`, "A terminal's hook" |

## Mended here

- **A session lost its source's plugin on a resume.** A start that goes on with a conversation asks no source, so it goes on where `[context.<name>]` cannot be read. It was then given no plugin of a source, and lost the hooks that guard the work with nobody told. It keeps the plugins that the start before it recorded.
- **Status named the wrong layer.** A plugin that comes with a source of the host's configuration was recorded from `repository`. It is recorded from the layer that names its source.

## Text put right

`4645144a05` (each stage lists what its agent starts with) holds where it changed what this change said:

- `specs/kinds-profile/spec.md`: in propose, the paragraph on a subagent's rules stands between what the agent starts with and the sentence on reading what the brief names. Verify's prompt has a line on the brief, and its `context` gives the brief.
- `specs/session-contents/spec.md`: a source may be the host's, and what a resumed session keeps, each with a scenario.
- `design.md` 23: apply starts with no text by its empty `context`.
- `design.md` 24, `design.md` and `proposal.md`: the plugins that a resumed session keeps, and the accepted versions of the claims.
- `tasks.md` 4.1: each stage but apply lists its context.
