# Verify

The change `flumes-guard-refuses-an-agents-git-remote-calls-in-a-place`, on
`change/flumes-guard-refuses-an-agents-git-remote-calls-in-a-place` at
`72846a7`, cut from `bolt/a-place-calls-no-git-remote-where-sluice-runs`.
It holds, and is archived.

## The checks

`sluice exec bolt/a-place-calls-no-git-remote-where-sluice-runs`, run once
with no command after it, ran the checks that the worktree's own changes
affect since `cfc0322`: 15 tasks, all passed, recorded under their keys
for `72846a7`.

| project | tasks |
|---|---|
| `seams` | `format`, `lint` |
| `core` | `format`, `lint` |
| `fakes` | `format`, `lint` |
| `conformance` | `lint`, `calls` (1 passed) |
| `flume` | `format`, `lint`, `calls` (3 passed) |
| `plugin-claude` | `format`, `typecheck` |
| `nix` | `typecheck` |
| `root` | `format` |

## OpenSpec

- `openspec instructions apply --change flumes-guard-refuses-an-agents-git-remote-calls-in-a-place --json`: state `all_done`, each of the 15 tasks done.
- `openspec validate flumes-guard-refuses-an-agents-git-remote-calls-in-a-place --strict`: valid.

## The requirements against the work

### seam-contracts: The merge queue's refresh

`MergeQueue::refresh(&self, place: &PlaceRef) -> Option<String>` in
`crates/flume-seams/src/merge_queue.rs` gives none by default, and its
comment says that forming it asks nothing and runs nothing. The test
`a_merge_queue_names_no_refresh_unless_its_profile_does` asks a merge queue
that gives only the required parts and gets none. Met.

### seam-fakes: The fake merge queue gives its refresh

`FakeMergeQueue::refresh` gives `queue-refresh`, and none after
`keep_no_copy`. It logs no call. The test
`the_fake_gives_its_refresh_unless_it_keeps_no_copy` asserts both answers
and an empty log. Met.

### merge-queue-profile: sluice's refresh is `sluice refresh`

The sluice profile gives `Some("sluice refresh")`, citing
`the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch`. The test
`a_places_refresh_is_sluice_refresh` uses a place on `bolt/a-piece` over a
`StandInHost`, and asserts no ask and no `sluice` command. Met.

### agent-profile

- **The stop check, the guard and on-quiet through hooks (modified).**
  `an_agent_merges_the_base_for_a_conflict` runs `git merge 4f2a9c1` alone,
  which goes with no refused act. The plugin's fixture
  `pre-tool-use-merge.json` runs the same line. The push guard is
  unchanged: `guard::refused` is checked first, and its refusal and record
  are as before. Met.
- **The guard refuses a call to a remote where the merge queue keeps the
  copy.** `guard::remote_call` walks the same commands and words as
  `guard::refused`, through the shared `act(words, Looking)`. It finds
  `git fetch`, `git pull`, `git ls-remote`, and `git remote` whose own
  subcommand past its options is `update`.
  `calls_to_a_remote_are_found_wherever_a_line_runs_them` reads each of the
  scenario's 11 lines and finds its act.
  `no_mention_or_read_of_the_copy_is_a_call_to_a_remote` reads each of the
  scenario's 10 lines and finds none. `an_agent_tries_to_fetch` refuses
  `git fetch origin main`. Status then lists `git fetch` under
  `refused_acts`, and the place is still at `code`. Met.
- **A refusal of a call to a remote names the refresh and the copy's age.**
  `remote_reason` names the act and the refresh, and gives each copy
  through `print.rs`'s `copies_lines`, now `pub(crate)` and shared with
  status. `an_agent_tries_to_fetch` asserts `` `git fetch` ``,
  `` `queue-refresh` `` and `copy of origin: fetched 2m ago, at <began>`.
  `a_refusal_names_copies_that_could_not_be_read` asserts `` `git pull` ``,
  `` `queue-refresh` `` and the fake's words after
  `copies: could not be read:`, with `git pull` listed in status. Met.
- **A call to a remote goes where no merge queue keeps the copy.**
  `remote_refused` returns none, and records nothing, unless the core
  answers `Kept`. It returns none on `NotKept`, on `CouldNotRead`, or when
  no core is built. `a_fetch_goes_where_no_merge_queue_keeps_the_copy`
  allows `git fetch origin main` after `keep_no_copy`, with no refused act.
  `the_core_answers_what_keeps_a_places_copy` reads `Kept`, `NotKept` and
  `CouldNotRead` from `Engine::refresh`. Met.
- **The guard of a call to a remote acts only in a place's own session.**
  The PreToolUse arm returns nothing before either guard when the start
  names no branch. `a_start_with_no_branch_is_not_guarded` runs
  `git fetch origin` and `git pull` for a start that names no branch. Each
  is allowed, with no core built and no refusal recorded. Met.

### claude-code-plugin: No file of the plugin tells an agent to call a remote

`no_file_of_the_plugin_tells_an_agent_to_call_a_remote` reads each file of
`PLUGIN` as the binary writes it. It finds none of the four calls, and
finds `sluice refresh` in the skill. In step 5 of the `setting-up-flume`
skill, `sluice refresh` replaces `git fetch origin`. The skill also names
`copies.read[].age`, which `RepositoryStatus.copies` serializes. The
description in `hooks.json` names the guard on calling a remote and names
none of the four calls. A search of `plugins/claude/` outside its tests
finds none of the four calls. Met.

### kinds-profile: flume's own kinds tell no agent to call a remote

`no_own_kind_tells_an_agent_to_call_a_remote` reads the declaration and
each prompt of every entry of `OWN`. `OWN` holds every version of flume's
own change, chore and fix. The test finds none of the four calls. A search
of `crates/flume/src/profiles/kinds/` finds the four only in that test.
Met.

### The pages

`site/src/content/docs/reference/commands.md` says that
`flume status --binding` reads `origin` as the host's copy last fetched
it, gives that copy's age, and that `sluice refresh` brings it up under
sluice. It tells no reader to run `git fetch`.
`site/src/content/docs/guides/claude-code.mdx` names the new refusal in
its PreToolUse row and in its paragraph on the guard. No check reads these
pages (`no-task-reads-markdown`), and task 4.4 names `site:build`, which
the gate does not run.

## Findings

None. Each task is done, each requirement and scenario is met by the code
and tests it names, and the gate's checks pass.
