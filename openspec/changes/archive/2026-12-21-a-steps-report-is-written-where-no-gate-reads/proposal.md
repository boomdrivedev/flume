# Proposal

## Why

On 2026-12-20 the verify stage of `flume-takes-each-agents-account-from-the-pools-strategy` ran `sluice exec` in its place and wrote `verify.md` into the change's folder while the run went on. The place then held one file beyond the head the run read, so sluice recorded no pass: "after the run of 2aa8063 the worktree holds openspec/changes/flume-takes-each-agents-account-from-the-pools-strategy/verify.md beyond its head" (31da7e010). sluice records a session's run only when its worktree holds exactly its head (`a-session-run-is-recorded-only-when-its-worktree-holds-exactly-its-head`), so a report written inside the place while the stage's checks run leaves them unrecorded, and the work is checked again before it enters the queue (`work-with-no-gate-run-at-its-head-runs-the-gate-before-the-queue`).

`each-deliverable-is-one-of-seven-forms-read-where-it-lives` gives a report as a file at the path its stage names, and flume reads that path today either in the place's own folder, where it starts `{{state}}`, or inside the place's tree. A report inside the tree stands there uncommitted (`a-deliverable-counts-only-when-made-since-its-stages-last-ask`: "a report written after the answer that stands uncommitted"), so every later run of the checks in that place holds it beyond its head. A stage's report is written where no gate reads it: never inside the tree that the stage's checks test while they run.

## What Changes

- **A report lies in the place's own folder.** A `report:<path>` deliverable names a path that starts `{{state}}/`, whose rest is relative and names a file under the place's own folder. A launch whose kind, of either format, has a stage deliver a report anywhere else, in the place's tree, at an absolute path or out of the own folder by `..`, is refused whole, naming the kind, the stage and the path, and nothing is made. A base place's fix kind is refused the same way.
- **A place launched before keeps its report where its launch named it.** A held place whose stage delivers a report inside its tree, as an earlier flume launched it, reads that report where it did, since a place keeps its kind as its launch read it.
- **A committed report stays inside the place.** `committed:<path>` names a file in the place, in a commit, as before; a stage writes it once its checks' run has ended, which its prompt says.
- **change@12.** flume's own change gains change@12, change@11's statechart at version 12. Its propose and apply prompts are change@11's. Its verify prompt is change@11's with one paragraph after the one that runs the checks: while they run, write nothing inside the place, the report among it; wait for their end, then write the report. A bare change runs change@12. change@11 keeps its content and its hash, and runs where a lock records it.
- **The scenarios' report moves into the own folder.** The conformance scenario "a report written before an answer is owed again after it" delivers `report:{{state}}/notes.md` in place of `report:notes.md`.
- **The fake's own kinds hold change@12**, the fake's change@11 at version 12 whose verify adds one line, so the kinds seam's and the engine's scenarios name change@1 to change@12.

## Capabilities

### New Capabilities

### Modified Capabilities

- `launching`: a launch whose stage delivers a report outside the place's own folder is refused whole, for either kind format; a change named with no version runs change@12, change@11 named runs change@11, and a launch of change@13 is refused naming the versions 1 to 12.
- `stage-runs`: a report is read in the place's own folder, `{{report}}` naming that path, and a place launched before reads its report where its launch named it; the scenario of a report written before an answer delivers `report:{{state}}/notes.md`.
- `kinds-profile`: flume's own kinds are change@1 to change@12; change@12's verify writes nothing inside the place while the checks run, and its propose and apply are change@11's; a bare change runs change@12, and a lock that records change@9, change@10 or change@11 runs that version.
- `running-through`: a bare change in a repository that locks nothing runs change@12 through, and one whose lock records change@11 runs change@11 through.
- `kind-sources`: a file taking flume's own source's name holds `change@13`, a version flume does not hold.

## Impact

- `crates/flume-core/src/launch.rs`: the simple kind's and the statechart stage's judgments refuse a report outside the place's own folder. `crates/flume-core/src/start.rs` keeps `report_path` reading a held place's report where its launch named it. `crates/flume-seams/src/kinds.rs`: `Deliverable::Report`'s comment.
- `crates/flume/src/profiles/kinds/weir/own/change@12/`: its declaration and three prompts. `mod.rs`: change@12 among flume's own.
- Tests: `built_in.rs` records change@12's hash; `kinds_weir.rs` and `tools/walkthroughs.rs`; the conformance fake and its kinds, and the launching, statecharts, stage-runs, running-through and kind-sources scenarios.
- The site: the kinds guide names change@12 and the report's place, and the configuration and prompt-parts references give `report:{{state}}/<path>` alone.
- No store schema, socket schema, event or seam call changes. fix@2, chore@2 and change@1 to change@11 keep their content. Repository and host kinds that deliver `report:{{state}}/...`, as crew's do, launch as before.
