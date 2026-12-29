---
title: Prompt parts
description: Every part a stage's prompt may ask for, what fills it, and what flume adds to every prompt.
sidebar:
  order: 4
---

A stage's prompt is a text file with parts written in double braces,
`{{brief}}`. flume fills every part at each start of the stage, and
`flume prompt <place> <stage>` shows the result without starting
anything.

## The parts

| Part | Filled with | With nothing to fill it |
|---|---|---|
| `{{brief}}` | the launch's brief, whole | the launch is refused when a stage asks for it and the launch gives none, or when the stage lists a `context`, which gives the brief ([what a stage starts with](/guides/kinds/#what-a-stage-starts-with)) |
| `{{name}}` | the work's name, as in `the-parser-reads-tabs` | always filled |
| `{{kind}}` | the kind's name, as in `fix` | always filled |
| `{{stage}}` | the stage's name, as in `code` | always filled |
| `{{branch}}` | the place's branch, as in `fix/the-parser-reads-tabs` | always filled |
| `{{base}}` | the base the place was cut from, as in `main` | always filled |
| `{{place}}` | the place's location | always filled |
| `{{change}}` | the place's change, `openspec/changes/<name>` | refused where the repository binds no change tool |
| `{{report}}` | the path of the stage's report: for `report:{{state}}/<path>`, the path in the place's own folder; for `committed:<path>`, the path in the place | refused for a stage with neither deliverable |
| `{{words}}` | the words the stage was sent back with, a failed or conflicting submission's or a finding's, then a retry's question and answer | refused; put it inside `{{#words}}…{{/words}}` |
| `{{unready}}` | what readiness came to: the step that failed and what it printed, that it passed, or that the repository declares none | always filled |
| `{{needs}}` | the way to stop short, `flume needs` and `flume needs --found`, and that it is the agent's one way to ask | always filled |
| `{{made}}` | the path of the place's `made.jsonl` | refused for a stage that declares no `makes` |
| `{{session}}` | the number of a statechart kind's session, from 1 | refused for a simple kind's stage |
| `{{file}}` | the file a statechart kind's session was given by its rule, as in `personas/a.md` | refused for a simple kind's stage, and the launch is refused where a stage lists its agents |
| `{{checks}}` | the merge queue's command that runs in the place the checks its repository names for what the place's head touched against its base, as in `sluice exec main`; flume forms it and runs none of it | refused where the repository binds no merge queue, and for a standing role's place, which has no branch |

A part refused at a start leaves the stage refused, naming the part in
status, and starts no agent. Text in double braces that names no part
is left as written.

## The words section

`{{#words}}…{{/words}}` holds text sent only when the stage starts
with words: a retry's `--words`, a failed or conflicting submission's
words, or found work that sends the place back to its fix round. Each
fresh agent of a stage that was sent back has those words first. With no
words, the whole section is left out. Where a prompt has no `{{words}}`,
flume adds the words itself
([what flume adds](#what-flume-adds)). flume's own code prompt uses it so:

```markdown
{{#words}}This stage has been sent back to you with these words:

{{words}}

Where the words name files contested and the base's revision the merge
queue tested against, take that revision in before anything else: …

{{/words}}Do the work the brief names, and commit it on {{branch}} in this place.
```

A retry's words reach the agent as the question its stage stopped on
and your answer:

```text
The question: Which README, the root's or the parser's?

The answer: The root's README.
```

## What flume adds

flume adds these to a prompt, the words of a new start, the way to stop
short and a failed readiness only where the template does not place them
itself:

- **The words of a new start.** Where a stage starts with words and the
  template has no `{{words}}`, flume puts them at the end, before
  the way to stop short where that comes last, under this line:

  ```text
  These words answer what this stage asked, or say what to do now:
  ```

- **The way to stop short.** Every prompt carries it. Where the
  template has no `{{needs}}`, flume appends it at the end:

  ```text
  run `flume needs "<words>"` when you cannot go on without an answer,
  saying what you need, or `flume needs --found "<words>"` when you found
  work a stage before this one must do again, saying what you found;
  then stop. Where the answers to your question can be picked, or it has
  more than one part, ask it as a set in place of the words: `flume needs
  --set <file>`, or `--set -` for standard input, in the form that `flume
  needs --help` gives. Stopping short is your one way to ask for what your
  stage needs: write no card and no message to a person yourself, since
  whoever answers your question decides whether it is a person's.
  ```

- **A failed readiness.** A kind's first stage, started in a place
  whose readiness failed, carries what `{{unready}}` gives. Where the
  template has no `{{unready}}`, flume appends it.

- **How to read its intent again.** Where the agent starts with the
  words of its intent, flume says, just before the way to stop short:

  ```text
  When you are unsure what this work is for, or which of two ways serves
  it, run `flume intent`: it gives the words of the intent that this work
  serves and the claims accepted under it. Decide from what it says.
  ```

- **The roles it may ask.** Where a source of the host declares roles
  with words of what they answer, flume appends, after everything else,
  each role the agent may name with `flume needs --to`: the place's own
  stream's by the role alone, then every other stream's by its address,
  each with its source's words. It reads them from the sources at each
  start, so the list comes after every part a stage's repetitions share
  ([asking a role](/guides/callers-and-waits/#asking-a-role)).

What a stage lists as its `context`, and its standing instructions, stand ahead of the prompt in the
agent's [standing prompt](/guides/agent-settings/#what-an-agent-starts-with),
where no part is filled.

flume adds nothing between a prompt's parts, and nothing that differs
from start to start beyond what the parts fill and the roles a source
declares at that start.
