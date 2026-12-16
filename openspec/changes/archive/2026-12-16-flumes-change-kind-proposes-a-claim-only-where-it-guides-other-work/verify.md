# Verify

The verify stage of `flumes-change-kind-proposes-a-claim-only-where-it-guides-other-work`,
on `change/flumes-change-kind-proposes-a-claim-only-where-it-guides-other-work`
at `f9ca53b96`, against its base
`bolt/flumes-change-kind-proposes-only-guiding-claims`.
The work holds: the checks pass, OpenSpec reads every task done and the
change valid, and each requirement and scenario of the delta specs
`kinds-profile`, `launching`, `running-through` and `kind-sources` is
met.

## The checks

`sluice exec bolt/flumes-change-kind-proposes-only-guiding-claims`, run
once with no command after it, exited 0: `passed: 9 tasks`. They were
`root:fence`, `root:format`, `nix:typecheck`, `flume:format`,
`flume:lint`, `conformance:format`, `conformance:lint`,
`conformance:calls` and `flume:calls`, each `passed` in moon's run
report. `flume:calls` ran its 5 tests, all passing.

sluice recorded no results for `f9ca53b`. This stage wrote this report
into the worktree while the run went on, and sluice records nothing for
a worktree that holds a file beyond its head. The run's outcome stands.

## OpenSpec

- `openspec instructions apply --change flumes-change-kind-proposes-a-claim-only-where-it-guides-other-work --json`
  gives `"state": "all_done"`, each of the 17 tasks (1.1, 2.1 to 2.10,
  3.1, 3.2, 4.1 to 4.3, 5.1) `"done": true`.
- `openspec validate flumes-change-kind-proposes-a-claim-only-where-it-guides-other-work --strict`
  gives `Change 'flumes-change-kind-proposes-a-claim-only-where-it-guides-other-work' is valid`.

## change@9 as built

`crates/flume/src/profiles/kinds/weir/own/change@9/` holds `kind.toml`
and `prompts/propose.md`, `prompts/apply.md` and `prompts/verify.md`.
Against change@8's:

- `kind.toml` differs in its header comment and `version = 9` alone. The
  header names `boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`.
- `prompts/verify.md` is change@8's byte for byte.
- `prompts/propose.md` and `prompts/apply.md` are change@8's, each with
  the paragraph of design.md, word for word, and a blank line added
  directly before "If you cannot go on without an answer, stop short:
  {{needs}}". apply keeps change@8's question for its caller after it.
- change@1 to change@8 are unchanged on the branch, so each keeps the
  hash its release recorded.

`mod.rs` builds `flume/change@9` in after change@8, and `OWN_HASHES` in
`tests/profiles/built_in.rs` records it, 13 entries.

## The delta specs, read against the work

### `kinds-profile`

- **flume's own three kinds and their prompts** (modified).
  "The kinds built in": `flumes_own_kinds_are_built_in` reads change@1
  to change@9 on `change/`, change@6 to change@9 the statechart kinds.
  "Each version's prompts are its own": `each_versions_prompts_are_its_own`
  reads change@9's directory, its stages change@8's, its verify change@8's
  and its propose and apply change@8's once the paragraph is cut out.
  "No prompt asks to submit": `no_prompt_of_flumes_own_asks_to_submit`
  renders versions 1 to 9. The scenarios of places launched at change@1,
  change@2 and change@3 are unchanged, with their tests.
- **change@8 is change@7 whose apply and verify ask their caller**
  (modified). "apply asks its caller" and "verify asks its caller":
  `change_8s_apply_…` and `change_8s_verify_…` now render change@8 by its
  name. "A bare change runs change@8, and change@7 is as released": the
  new `a_bare_change_runs_change_8_where_its_lock_records_it` locks
  `flume/change@8` at the built-in hash, and status names `flume/change@8`
  for a bare change and `flume/change@7` for one named. change@8's
  propose and apply hold no "Before you propose a claim to Boom", and
  change@7's apply and verify no "A question only your caller can
  settle". `the_hashes_recorded` holds each version's hash.
- **change@9 is change@8 whose propose and apply propose only a claim
  that guides other work** (added). "change@9 read" is
  `each_versions_prompts_are_its_own`. "propose proposes only…" and
  "apply proposes only…": `change_9s_propose_…` and `change_9s_apply_…`
  render a bare change for a place named `plan`, and find the paragraph
  once, whole, between blank lines, directly before the way to stop
  short. apply then holds change@8's question for its caller. "verify is
  change@8's": `change_9s_verify_prompt_is_change_8s` compares the two
  rendered prompts for the same place. "A bare change runs change@9":
  `flumes_newest_own_kinds_give_full_from_the_kind` runs a bare change as
  `flume/change@9`, each of its sessions in `full` from the kind, and
  `the_hashes_recorded` holds change@9's hash.

### `launching`

**A launch may name its kind's version** (modified). "No version named":
`no_version_named` launches `change` and gets change@9 at `propose`.
"change@8 named": the new `change_8_named`. The scenarios for change@6,
change@5, change@3, change@2 and change@1 keep their cases. "A version
flume does not hold": `a_version_flume_does_not_hold` launches
`change@10`, and the refusal names it and versions 1 to 9 with nothing
made. `the_identity_status_names` names `flume/change@9` for a bare
change and `flume/change@8` for one named.

### `running-through`

**change@7 runs its change through as change@6 does** (modified). "A
bare change runs change@7 through": the new
`a_bare_change_runs_change_7_through` locks `flume/change@7` at the
fake's hash and runs it through, verify prompted with `queue-checks
main`. "A bare change runs change@9 through":
`a_bare_change_runs_change_9_through`, in a repository that locks
nothing. "A change@7 verify finding goes back to apply" keeps its case.

### `kind-sources`

**A source's fault refuses only the launches naming it** (modified). "A
file taking flume's own source's name": `a_file_taking_flumes_name` has
the host's `flume.toml` hold `change@10`. `flume/change@2` runs flume's
own, and `flume/change@10` is refused naming the versions flume holds.
The other two scenarios are unchanged.

### The fake's change@9

`flumes_own` in `fake_harness.rs` pushes the fake's change@8 at version
9, its propose and apply each with the line "Propose a claim only where
an agent doing a different change in its scope would make a mistake
without it." `OWN` in `seams/kinds.rs` holds 13 entries, and the
statechart kinds are change@6 to change@9. `World::new` leaves out
change@4 to change@9.

## Boom

The change proposes no claim, as its design says: the rule it carries is
the accepted decision `boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`,
and what change@9 holds is `kinds-profile`'s requirement.

## What the gate cannot hold

The tests above are tagged `check-fast` or `check-tools`, not
`check-static`, so the gate's run did not run them, and this stage ran
no layer beyond the gate. Each task names its check, which the apply
stage ran.
