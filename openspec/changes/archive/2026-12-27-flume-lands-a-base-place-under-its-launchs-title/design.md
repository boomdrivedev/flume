# Design

## Context

- `Engine::subject_of` (`crates/flume-core/src/submit.rs`) gives a base place no subject. For every other place it calls `subject` of `crates/flume-core/src/subject.rs`, whose `typed` says whether a title has a type of its own.
- A base place's launch takes, checks and keeps a title as any launch does (`launch.rs`, `machine/files.rs`). Nothing reads it.
- Each ask to submit a base place, a retry or a request to merge (`merge_requests.rs`), reaches `submit_here`, the one place where `SubmissionOf` is made. A take makes no `SubmissionOf`.
- The sluice profile's `submit` ask writes `subject` for any submission that has one, by worktree or by name (`merge_queue/sluice/ask.rs`). sluice 0.129.0, the pinned one, takes one subject with a branch submitted by name.
- `cliff.toml` passes over a `chore` with a scope, so `chore(bolt): …` adds no line to the notes.

Claims this rests on: `flume-lands-a-place-under-its-title-and-its-kinds-type@5da0e64a820a`, `a-versions-notes-hold-one-line-for-each-landed-piece-of-work`, `a-landing-writes-one-commit-per-entry-naming-its-work-and-its-verdict`, `a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live`, `flume-never-names-a-bolt`, `code-outside-a-profile-names-no-tool`, `flumes-pages-and-help-speak-to-any-hosts-operator`. It departs from none.

## Goals / Non-Goals

**Goals:** the subject of every place is made in `subject.rs`, from what the place already keeps.

**Non-Goals:**

- A title in an offer of the drive. `LaunchOffered` has no field for one, so a base place launched from an offer has no title and gives no subject, as the claim has it. A field there is a new version of the published schemas.
- When a base place is submitted, and who may ask.
- `cliff.toml` and the first line that sluice writes where it is given no subject.

## Decisions

1. **A second pure function in `subject.rs`** makes a base place's subject from its title alone: the title whole where `typed` holds, else `chore(bolt): ` and the title. `subject_of` maps the place's title through it, so no title gives no subject. The other way, one more parameter of `subject`, mixes in a name, a kind's type and a base that a base place's subject never reads.
2. **The type is fixed, not the kind's `lands_as`.** The units landed under their own types, and a `feat` here would name them twice in the notes. So the default branch is not read for a base place either.
3. **`bolt` is a word of the subject's scope and nothing more.** The core tells a base place by its kind's shape, as before. No field, event or command names a bolt, so `flume-never-names-a-bolt` holds.
4. **No name in words for a base place with no title.** Its name is a branch's name, which is what the landing must not read as. sluice's own line stays.

## Risks / Trade-offs

- [A caller launches a bolt with no title, and its landing still reads as its branch] → the help and the site say so where the title is given.
- [The pinned sluice writes the subject after `chore(land): #<n> `, as every sluice before 23 December 2026] → the line still says the goal; the tools test holds that the first line contains the subject.
- [A title given as a unit's might be, `feat: …`, makes the bolt a feature in the notes] → the claim gives that choice to whoever writes the title, and the site says what it does.
