# Design

## Context

- The core submits in `Engine::submit_here` (`crates/flume-core/src/submit.rs`) through the merge queue seam, whose `SubmissionOf` says whose submission it is. Takes give no `SubmissionOf`.
- The sluice profile sends a `submit` ask on sluice host's socket (`merge_queue/sluice/ask.rs`). That ask has held `subject`, a list with one line for each worktree, since before 0.114.0, the least sluice that flume hands work to. A sluice since 23 December writes a Conventional subject as the landing's first line whole; an older one, the pinned 0.129.0 among them, writes it after `chore(land): #<n> `.
- `weir-kinds` at the pinned revision reads `lands_as` in both formats, one word of lowercase letters.
- What only this computer reads of a launch is in `SettingsFile`, the material that `PlaceLaunched.settings_file` names. A field that a file lacks reads as its default.

Claims this rests on: `flume-lands-a-place-under-its-title-and-its-kinds-type`, `a-versions-notes-hold-one-line-for-each-landed-piece-of-work`, `a-landing-writes-one-commit-per-entry-naming-its-work-and-its-verdict`, `flume-defines-no-field-of-the-kind-format`, `a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`, `flumes-reads-start-no-git-process`, `code-outside-a-profile-names-no-tool`. It departs from none.

## Goals / Non-Goals

**Goals:** one function makes the subject, from what the place already keeps.

**Non-Goals:**

- flume's own kinds' files, which work beside this one gives `lands_as`.
- The policy of a stage's end.
- `cliff.toml`, and how the notes pass over the commits under a landing.
- A title in status, or in an event of the drive.

## Decisions

1. **The title is kept in the settings file.** `Launch` and `PlaceRecord` gain `title: Option<String>`, and `SettingsFile` the same, as `take_up` is kept today; `homes.rs` gains its row, a material. The other way, a field of `PlaceLaunched`, needs a new version of the published schemas for a fact that only the submitting host reads.
2. **The title is judged in `resolve_launch`**, where the name and the base are, so every way to launch meets one rule and nothing is made before it. 200 characters leave room for a type in the 300 that sluice keeps of a subject. A base place's launch may carry a title, which its submission does not use, so a runner can give each launch one.
3. **`Kind` gains `lands_as: Option<String>`**, defaulted, so a kind kept by an older flume reads. `map_kind` and `map_statechart` copy what weir read.
4. **One pure function makes the subject**, in a new `crates/flume-core/src/subject.rs`, from the title, the name, the kind's type and whether the base is the default branch. Whether a title has a type of its own is sluice's rule, but for the letters' case: only lowercase counts, as in `lands_as` and in the `cliff.toml` of the family. So `Fix: one` lands as `chore: Fix: one`, which a reader of types still reads.
5. **The subject is made at the submit.** The default branch is read with `History::default_branch` alone, and only where the type is `fix` and the title has none of its own. It starts no git process and asks no remote. Where it gives no answer the type stays: a wrong type costs one line of notes, and a held submission costs the landing.
6. **`SubmissionOf` gains `subject: Option<String>`.** It is the same each time that a submission is asked, like the rest of it, and a take has no `SubmissionOf`, so it can give no subject. The fake merge queue tells one submission from another by the place, the launch and the number, as sluice does, never by the subject. A parameter of its own on `submit` would change every caller and say nothing more.

## Risks / Trade-offs

- [A place of a kind with no `lands_as` lands as `chore`, which the notes leave out] → the kinds' next versions give it; a title can carry its own type until then.
- [An older sluice host, as the pinned one, writes the subject after `chore(land): #<n> `] → the line still names the work, and the tools test holds only that the first line holds the subject.
- [A place's name in words can read poorly] → the launch command asks its operator for a title.
