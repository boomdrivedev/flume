# Design

## Context

flume's own change@8 sits at `crates/flume/src/profiles/kinds/weir/own/change@8/`: a statechart kind of propose, apply and verify, its three prompts beside its declaration. It is built into the binary through `mod.rs`, and its content hash is recorded in `tests/profiles/built_in.rs`. A bare `change` resolves to the newest version flume holds, and a lock or a launch names an older one. The conformance suite's fake holds its own copy of each version (`fake_harness.rs`). The kinds seam's and the engine's scenarios name the versions held, the bare change's version, and the first version flume does not hold. See proposal.md for why change@9 is needed.

Claims this design relies on:

- `boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`: which claims Boom holds, which Boom's proposing-claims skill says.
- `a-rule-two-tools-apply-has-one-owner`: Boom owns that rule, so the paragraph points to Boom's skill and keeps no copy of it.
- `booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills`: a stage of a flume kind names the skill its agent loads, as `boom:<skill>`.
- `a-kinds-content-matches-its-locks-hash-at-each-launch`: change@8 keeps its content, and the paragraph goes into change@9.
- `flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`: each version of change is flume's own, side by side. A repository picks one by its lock, and a launch by its name.
- `each-next-version-of-a-family-kind-is-a-statechart-kind`: change@9 is a statechart kind.
- `flumes-own-kinds-give-their-agents-full-and-one-way-to-ask` and `each-prompt-gives-its-agent-the-one-way-to-stop-short`: each stage keeps one agent in `full`, and each prompt keeps its way to stop short.
- `a-question-for-the-caller-needs-an-answer-and-found-work-is-what-a-stage-before-settles`: apply keeps change@8's question for its caller.
- `a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once`: no prompt's checks change.
- `a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`: a place launched at change@8 keeps it.
- `flume-defines-no-field-of-the-kind-format` and `code-outside-a-profile-names-no-tool`: the declaration uses weir's fields alone, and the fake's prompts name no tool.
- `an-agent-in-a-place-calls-no-git-remote-where-sluice-runs`: the paragraph names no git command.
- `open-changes-archive-cleanly`: the specs this change moves archive into a scratch copy, as propose checks.

## Goals / Non-Goals

**Goals:**

- An agent of change@9's propose or apply loads and follows Boom's proposing-claims skill before it proposes a claim to Boom, and the prompts keep no rule of their own on which claims Boom holds.
- change@8 stays byte for byte as released, and so does each version before it.

**Non-Goals:**

- No stage declares `proposes`, and flume reads no round for change@9. The skill governs what the agent proposes under its repository's instructions. It has nothing to do with flume's claims seam.
- No change to verify, to the statechart, to the checks a prompt asks for, or to any seam, schema or command.
- No change to a repository's own instructions, flume's among them.

## Decisions

### change@9 is a new version beside change@8

change@9's declaration is change@8's at `version = 9`, with a header comment of its own. Its states, transitions, agents and bounds are change@8's. Its verify prompt is change@8's byte for byte. Its propose and apply prompts are change@8's, each with one added paragraph. Its hash is recorded beside change@8's in `OWN_HASHES`. A bare change resolves to it, since it is now the newest.

Alternative: add the paragraph to change@8's prompts. That moves change@8's hash off the hash its release recorded, and every lock holding that hash would then refuse it (`a-kinds-content-matches-its-locks-hash-at-each-launch`).

### One paragraph, the same in both prompts, before the paragraph that holds `{{needs}}`

The paragraph reads, word for word:

> Before you propose a claim to Boom, load Boom's proposing-claims skill, `boom:proposing-claims`, and follow it. That skill says which claims Boom holds.

It names the skill as `boom:<skill>`, as `booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills` has a kind name a skill, and gives no rule of its own: the skill is the one place that says which claims Boom holds (`a-rule-two-tools-apply-has-one-owner`).

It goes directly before "If you cannot go on without an answer, stop short: {{needs}}" in both prompts. It comes after the work and the deliverable, so the way to stop short, apply's question for its caller and the one way to ask stay the prompts' last paragraphs. Both prompts have it at the same place, so one test can cut it out and compare what is left with change@8's prompt, as change@8's own test does against change@7's. The paragraph holds none of the words that the prompt tests rule out, such as submit, push or merge, and no git command.

Alternatives:

- Put it after the brief. That splits the brief from "Write the change", and apply has no brief.
- Hold the test of a claim in the prompt's own words. That keeps a second copy of the rule the skill holds, which drifts once Boom changes its skill (`a-rule-two-tools-apply-has-one-owner`).
- Put it in a standing instruction or a settings file. Those are a repository's or a host's, and the rule is the whole system's. Every repository that runs flume's own change should get it from the kind.

### The prompt names Boom

The brief and the decision both name Boom, and Boom is the store whose claims the paragraph is about and whose skill it names. A prompt is a kind's content, not a module. Its file lies under `profiles/`, and Boom is not among the names that `code-outside-a-profile-names-no-tool` rules out. Where a repository proposes nothing to Boom, the paragraph asks nothing of its agent.

Alternative: a `{{claims}}` part filled from the claims profile. flume's prompt vocabulary has no such part. Adding one would reach through the claims seam for one sentence, and the binding of `claims` would then decide what a prompt says.

### verify is change@8's

verify checks and archives the change. It writes no specs or design that a claim could copy, and the brief names propose and apply alone.

### A bare change's version in the other specs

`launching` and `running-through` name the bare change's version, and both now name change@9. The first version flume does not hold becomes change@10 in `launching` and in `kind-sources`: change@9 is held now, so a file of the host's sources that holds `change@9` no longer stands for a version flume lacks.

OpenSpec 1.14.3 refuses a MODIFIED requirement that drops a scenario. So a scenario that named a bare change at change@7 (`running-through`) or change@8 (`kinds-profile`) keeps its name, and now reads under a lock that records that version, the way `running-through`'s change@6 scenario already reads. Each such scenario is proved by a case that sets that lock, as `a_bare_change_runs_change_6_through` does.

Alternative: remove each such requirement and add it again under a new name. That loses the requirement's history in the specs, and it is no truer than a lock.

### The fake's change@9

The fake's change@9 is the fake's change@8 at version 9, with one line appended to its propose and apply prompts: "Before you propose a claim, load the skill that says which claims the store holds, and follow it." No conformance scenario reads the fake's prompt words beyond telling the versions apart. The line names no tool, so the no-tool check passes over it.

### This change proposes no claim

This change applies Boom's rule to itself. That rule is already the accepted decision, and Boom's skill carries it. What change@9 holds is `kinds-profile`'s requirement, which the decision says belongs in OpenSpec. The change departs from the enumeration in `flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`, which lists change@1 to change@7, by adding change@9 as change@8 was added. It proposes no new version of that claim: `kinds-profile`'s "The kinds built in" says which versions flume holds, and the claim's rule, that each version lands and keeps its content, holds as written.

## Risks / Trade-offs

- [An agent runs without Boom's plugin, and finds no `boom:proposing-claims`] → The paragraph asks only before a claim is proposed to Boom, and an agent that reaches Boom has Boom's plugin from Boom's flake (`plugins-come-from-the-tools-flake`).
- [A repository's instructions still ask that every rule or decision be proposed, as flume's CLAUDE.md and `openspec/config.yaml` do] → The skill says which claims Boom holds. Changing a repository's instructions is that repository's own change.
- [change@9's prompts are edited after its release] → `built_in::the_hashes_recorded` fails on any change to the recorded content, as it does for every version.
- [A repository that locks change@8 keeps proposing every claim] → It runs change@8 until it locks change@9. A lock is the repository's choice, and a bare change in a repository that locks nothing runs change@9.
