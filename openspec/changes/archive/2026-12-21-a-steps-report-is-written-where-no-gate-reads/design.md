# Design

## Context

See proposal.md for why. Today `Engine::report_path` (`crates/flume-core/src/start.rs`) reads a `report:<path>` under the place's own folder where the path starts `{{state}}`, and otherwise at `<place>/<path>`, inside the place's tree. Neither judgment of a kind refuses the second: `Engine::runs` for a simple kind, and for a base place's fix kind, and `chart_stage_runs` for a state that runs the stage template (`crates/flume-core/src/launch.rs`). The doc comment of `Deliverable::Report` (`crates/flume-seams/src/kinds.rs`) gives both. No kind that flume, crew or a host's sources on deneb declare names a report inside the place: crew's five kinds deliver `report:{{state}}/turn.md`. weir's pack cases spell `report:notes/build.md` and `report:reports/five.md`, which weir-kinds parses and flume does not run. flume's own conformance scenario "a report written before an answer is owed again after it" delivers `report:notes.md`.

A stage's checks are the merge queue's command that its agent runs in the place, `{{checks}}`, and flume runs nothing of it (`an-agent-checks-its-places-changes-with-the-merge-queues-own-command`). The merge queue records that run only where the place holds exactly the head it read (`a-session-run-is-recorded-only-when-its-worktree-holds-exactly-its-head`). A file inside the place that the head does not hold, tracked or not, leaves the run unrecorded.

flume's own change runs its checks once, at verify (`a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once`, `one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`). change@11's verify prompt has its agent run `{{checks}}` first, then write `verify.md` in the change's folder and commit it. It does not say to wait for the run's end. On 2026-12-20 the agent wrote the report while the run went on (31da7e010).

This design rests on `each-deliverable-is-one-of-seven-forms-read-where-it-lives`, `a-deliverable-counts-only-when-made-since-its-stages-last-ask`, `a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`, `a-report-kept-beside-the-held-state-goes-with-the-place`, `flume-refuses-a-launch-that-asks-for-more-than-it-runs`, `a-statechart-kind-composes-the-templates-rules-and-atoms-flume-binds`, `a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`, `a-kinds-content-matches-its-locks-hash-at-each-launch`, `each-next-version-of-a-family-kind-is-a-statechart-kind`, `flumes-own-kinds-give-their-agents-full-and-one-way-to-ask` and `code-outside-a-profile-names-no-tool`. It departs from none.

## Goals / Non-Goals

**Goals:**

- A `report:<path>` that flume launches lies in the place's own folder, where no run of the checks reads it.
- A stage of flume's own change that runs the checks writes nothing inside the place while they run.
- A place held before keeps running as its launch read its kind.

**Non-Goals:**

- flume does not watch when an agent's checks run, and it does not hold a write back: the time a committed report is written is its prompt's.
- No change to the merge queue: its rule that a run counts only on a place that holds exactly its head stays as sluice holds it.
- fix@2 and chore@2 keep their content: their code stages run no `{{checks}}`.
- weir-kinds still parses any `report:<path>`; the judgment of where a report may lie is flume's, as every other judgment of what a stage asks is.

## Decisions

### 1. A report lies under `{{state}}/`, and flume refuses any other path at the launch

A `report:<path>` lies in the place's own folder when `<path>` starts `{{state}}/` and the rest is not empty, does not start `/`, and holds no `..` part. One function over a stage's deliverables judges it, and both `Engine::runs` and `chart_stage_runs` call it, so a simple kind, a base place's fix kind and a stage-template state are judged alike. A path that fails refuses the launch whole, before anything is made, with words that name the kind, the stage and the path, and say that a report lies in the place's own folder as `report:{{state}}/<path>`, where no gate reads it (clauses 4, 24, 128). `committed:<path>` is not judged so: a committed report lies inside the place, in a commit, by its form.

Alternatives:

- **Read a relative report path under the own folder, unasked.** This changes what a declared path means on a guess, and a kind that commits the file later would find nothing in the place. A refusal names the fix to the kind's author.
- **Have the merge queue ignore an untracked file.** A run that ignores a file of the tree can pass a tree that differs from the commit it records. The cause is where the report lies, which is flume's: the family fixes the tool where the cause is.
- **Refuse at the lock.** The lock records a kind's hash and judges no stage. A launch is where flume refuses what it cannot run (`flume-refuses-a-launch-that-asks-for-more-than-it-runs`).

### 2. A place held before reads its report where its launch named it

`Engine::report_path` keeps its branch for a path inside the place, and its comment says that only a place launched before this rule holds one. A place runs its kind as its launch resolved it (`a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`), so a held place whose stage delivers `report:notes.md` still delivers on `<place>/notes.md`. Re-judging a held kind at a settle would strand that place with no way to deliver.

### 3. change@12's verify writes nothing inside the place while the checks run

change@12 is change@11's statechart at version 12. Its propose and apply prompts are change@11's byte for byte. Its verify prompt is change@11's with one paragraph, and a blank line, directly after the paragraph that runs `{{checks}}`:

> While the checks run, write nothing inside this place, your report among it: the merge queue records their run only where the place holds exactly the head that the run read. Wait for the run to end before you write the report.

The paragraph names no tool, as a prompt of flume's own kinds names none. The report stays `verify.md` in the change's folder, committed and archived with the change, since a reader needs it after the tidy (`a-report-kept-beside-the-held-state-goes-with-the-place`). A bare change runs change@12. change@11 keeps its content and its hash, and runs where a lock records it (`a-kinds-content-matches-its-locks-hash-at-each-launch`). `kind.toml`'s header comment says what change@12 adds and names `a-steps-report-is-written-where-no-gate-reads`.

Alternatives:

- **Write the report in the place's own folder while the checks run, then copy it in.** verify's deliverable is `archived`, so `{{report}}` names no path for it, and the report still ends inside the place, after the run, as the paragraph has it.
- **Commit the report before the checks run.** The report holds the checks' outcome, which exists only once they end.
- **fix@3 and chore@3.** Their code stages run no checks, so they have nothing to wait on.

### 4. The fake's change@12, and the versions the scenarios name

`flumes_own` in `crates/flume-conformance/src/fake_harness.rs` pushes change@12, the fake's change@11 at version 12 whose verify adds one line. The kinds seam's scenarios hold change@1 to change@12, change@6 to change@12 the statechart kinds, and `World::new` leaves change@4 to change@12 out. A launch of `change@13` is refused naming the versions 1 to 12, and the host's `flume.toml` holds `change@13`.

### 5. The claim

The rule guides every kind's author and every next version of flume's own kinds, so it goes to Boom as the invariant `a-steps-report-is-written-where-no-gate-reads`, binding flume, with the sources above. It is included in a new version of the narrative `flumes-deliverables`, at its paragraph on reports, so the person accepts both in one sign.

## Risks / Trade-offs

- [A repository's or a host's kind that delivers a report inside the place is refused at its next launch] → The refusal names the path and the spelling `report:{{state}}/<path>`. The kinds known on deneb need no change.
- [An agent writes inside the place while the checks run despite the prompt] → The merge queue records no pass, and the work is checked again before it enters the queue. That costs a run and lands nothing wrong.
- [Another change on the same bolt adds a change@12 of its own] → Both touch `mod.rs`, `OWN_HASHES` and the specs' version lists, so the later landing conflicts and takes the next number.
