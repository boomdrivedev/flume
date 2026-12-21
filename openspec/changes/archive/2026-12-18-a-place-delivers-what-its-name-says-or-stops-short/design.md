# Design

## Context

flume's own change@9 is released, so its prompts keep their content, and the rule that a coding stage delivers all its place names or stops short goes into change@10. A stage's end already carries the agent's last words where it is stuck, lost or never begun (`StageEnd.last_words`), read through `Engine::read_last_words`, the one reading of last words. A delivered end carries its head, its report and what the stage made, and its delivery's message is `ends::notice`, fixed when the delivery is recorded. See proposal.md for why.

Claims this design relies on:

- `a-stage-of-flumes-own-kinds-delivers-all-its-place-names-or-stops-short` (proposed by this change): the rule change@10's apply carries, and the `partial:` line flume keeps on a delivered end.
- `a-kinds-content-matches-its-locks-hash-at-each-launch`: change@9 keeps its content, so the paragraph is change@10's.
- `each-next-version-of-a-family-kind-is-a-statechart-kind` and `flume-defines-no-field-of-the-kind-format`: a next fix or chore is a statechart kind, and weir's statechart format reads no `starts_unready`, so this change builds no fix@3 or chore@3.
- `flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`: change@10 is a version of flume's own change, side by side with the others.
- `flumes-own-kinds-give-their-agents-full-and-one-way-to-ask`: change@10's prompts keep their way to stop short and their one way to ask.
- `a-stage-ends-only-when-its-deliverable-exists-or-its-agent-stops-short`: the `partial:` line ends nothing. A stage ends on its deliverable as before, and the line rides on that end.
- `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`: a recipient learns an end with what was delivered, so the delivery's message carries the line.
- `a-delivery-is-recorded-once-per-key-and-never-changes`: the line is on the end before its delivery is recorded, and the message never changes after.
- `the-agent-seam-answers-from-the-programs-own-record-or-says-unknown` and `flume-runs-every-program-its-terminal-can-start-under-a-profile`: last words come from the agent profile's own record where it builds them, and from what the terminal shows otherwise.
- `each-place-is-one-trace-and-no-telemetry-carries-words-or-paths`: telemetry reads no end's words, so the line reaches no trace.
- `code-outside-a-profile-names-no-tool`: the core reads the line through the agent seam and names no program.

## Goals / Non-Goals

**Goals:**

- change@10's apply tells its agent to deliver only all that the change names, to stop short naming each part it cannot do and what blocks it, and to begin its last words `partial:` where the change allows a partial result.
- A delivered end of any kind carries the agent's `partial:` line whole, and its notice, the inbox and status give it.

**Non-Goals:**

- fix@3 and chore@3. Each is a statechart kind (`each-next-version-of-a-family-kind-is-a-statechart-kind`), and a fix or a chore starts in a place that could not be made ready. weir's statechart format keeps `starts_unready` as an unread section, at flume's pin 47487cc and on weir's main c85d94c, and flume reads no field of its own (`flume-defines-no-field-of-the-kind-format`). boomdrive-design ruled on 2026-12-18 that they come in a flume change after weir's statechart format reads `starts_unready`.
- No change to change@10's statechart, its propose or verify prompt, or any earlier version.
- flume never reads the line to decide anything. A delivery with a `partial:` line ends, lands and is submitted as any other delivery. The caller reads the line and decides.

## Decisions

### change@10's paragraph

The paragraph reads, word for word, as its template holds it:

> Deliver only when your commits do all that the change {{name}} names. Where a part of it cannot be done, stop short, naming each part you cannot do and what blocks it, and never commit a part and deliver it as the whole. Where the change allows a partial result, the first line of your last words as you deliver says `partial:` and names what is left.

It goes directly after the paragraph that names apply's deliverable, and before change@9's pointer to Boom's proposing-claims skill: it says when the deliverable counts. It names no tool, and no word a prompt test rules out, such as submit, push or merge.

Alternative: the paragraph in propose and verify too. propose writes no code, and verify archives what apply built, so neither commits a part of the change's work.

### The line comes from the agent's last words

flume reads the agent's last words through `Engine::read_last_words` as the end is read delivered. Where the agent's terminal is read rather than its own record, the words are read before the agent is ended, while the terminal still shows them. `reading::partial_line` takes the first line that is not blank, trimmed, and keeps it where it starts `partial:` in any case. It keeps the line whole and never cuts it, since the line is what the caller acts on.

Alternatives:

- A command the agent runs, such as `flume partial "<words>"`. That adds a command and a write for what the agent already says in its last words.
- The first line of the last commit's message. The commit-msg hook takes only Conventional Commits subjects, and a commit is no place for what was not done.

### Where the line goes

`StageEnd.partial` holds the line, written only where it holds one, so a held document written before reads as before. `ends::what_ended` gives a delivered end as `code delivered, partial: <what is left>`, so the notice, the delivery's message, the inbox and status's end line give it. Status's stage line gives it after the head the stage ended at. Only a delivered end carries it: `Engine::ended_with` drops it for any other state, a repetition that repeats and a conversation's finish among them.

Alternative: a field of its own on the delivery. weir's delivery records a message, and `weir-delivery` alone spells a delivery's records (`weir-delivery-alone-spells-a-deliverys-records`).

### The scenarios that name change@9 keep their names

OpenSpec 1.14.3 refuses a MODIFIED requirement that drops a scenario. So `kinds-profile`'s "A bare change runs change@9" and `running-through`'s "A bare change runs change@9 through" keep their names, and now give a repository whose lock records `flume/change@9`. New scenarios give a bare change running change@10.

### The fake's change@10

The fake's change@10 is its change@9 at version 10, its apply prompt with one more line: "Deliver only when your commits do all the change names; where a part cannot be done, stop short naming it." It names no tool. No scenario reads the fake's prompt words beyond telling the versions apart.

### Sorting the versions

change@10 sorts before change@2 as text. The kinds seam's scenario and `each_versions_prompts_are_its_own` sort flume's own by name and then by version as a number.

## Risks / Trade-offs

- [An agent writes `partial:` with nothing left] → The line is the agent's own words, and flume carries it as written. The caller reads it.
- [An agent whose program builds no last words leaves a screen whose first line starts `partial:`] → The screen's first line is rarely the agent's own words. The line only adds to the end's words, and changes no move.
- [A delivered end's notice grows long with a long line] → The line is one line, and a notice stays one line.
- [change@10's prompts are edited after its release] → `built_in::the_hashes_recorded` fails on any change to the recorded content, as it does for every version.
