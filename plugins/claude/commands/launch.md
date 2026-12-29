---
description: Launch a place for a brief with flume, choosing its kind, name and title with the operator
argument-hint: <brief>
allowed-tools: Bash(flume launch:*), Bash(flume status:*)
---

Launch one place for this brief with flume:

$ARGUMENTS

1. Choose the kind with the operator. flume's own kinds are `fix` (one
   stage that commits a fix), `chore` (one stage that commits a chore)
   and `change` (an OpenSpec change written, coded and verified); the
   repository's `.config/flume.toml` may declare more. A kind of a source
   the host declares is named by its source, `<source>/<name>`, as
   `acme/review`, or `<source>/<name>@<version>`; a bare name never
   reaches it, and `flume status --json` lists the host's sources and the
   kinds each holds under `status.host.sources`. Say which you would
   choose and why, and take the operator's word.
2. Choose a name with the operator: a few words in kebab case saying what
   the place will do, such as `the-parser-reads-tabs`.
3. Choose a title with the operator: one line, of at most 200
   characters, that a reader of the release notes understands, saying
   what is different once the work lands, such as `The parser keeps a tab
   after a quote`. The work lands under it, after the type its kind lands
   as. A title that starts with a type of its own, such as `fix: `, keeps
   it.
4. Where the repository's `.config/flume.toml` names a source of context
   that keeps its rules, a command under `[context.<name>]`, find the rules
   that bind this work and pass each that you know to bind it as
   `--rule <name>@<version>`, with the version that stands now. flume hands
   the names to the source of each stage that asks it. It takes none from
   the brief, so a rule that only the brief names reaches the agent as a
   name alone. Where the file names no such source, pass no `--rule`.
5. Run `flume launch --kind <kind> --name <name> --title "<title>"
   --brief "<brief>" --json` in the repository, the brief whole, with each
   `--rule` of step 4. Pass
   `--base <branch>` only where the operator names a base other than the
   repository's default branch.
6. Report what the answer says: the place's location and branch, its first
   stage and whether that stage started or waits, and for what, and,
   where the answer is a refusal, its reason in its own words.
7. Say how to follow the place: `flume status <kind>--<name>`, and that
   flume submits the place once its last stage delivers. Where a stage asks
   a question and nothing is left for it to do, `flume finish
   <kind>--<name> --owes-nothing` ends it, and an answer would only leave it
   owing new work. Do not submit, merge or push the place's branch
   yourself.
