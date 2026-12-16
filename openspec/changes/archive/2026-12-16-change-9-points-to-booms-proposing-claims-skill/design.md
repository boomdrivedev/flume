# Design

## Context

change@9 sits at `crates/flume/src/profiles/kinds/weir/own/change@9/`, change@8's statechart at version 9 with one paragraph added to its propose and apply prompts, directly before the paragraph that holds `{{needs}}`. It is on the bolt and in no release, so its content can still change. Its hash is recorded in `tests/profiles/built_in.rs`, the tests in `tests/profiles/kinds_weir.rs` hold its prompts to that paragraph byte for byte, and the conformance fake (`fake_harness.rs`) adds a line of its own to its change@9. See proposal.md for why the paragraph changes.

Claims this design relies on:

- `a-rule-two-tools-apply-has-one-owner`: Boom owns which claims it holds, so change@9 points to Boom's skill and keeps no copy of the rule.
- `booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills`: a stage of a flume kind names the skills its agent loads, as `boom:<skill>`, and `proposing-claims` is the skill that teaches proposing a claim.
- `boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`: the rule the skill carries, which boom's unit `booms-proposing-claims-skill-proposes-only-what-guides-other-work` writes into it.
- `a-kinds-content-matches-its-locks-hash-at-each-launch`: change@8 and each version before it keep their content. change@9's hash moves because no release holds it.
- `flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands`: change@9 stays a version of flume's own change.
- `each-prompt-gives-its-agent-the-one-way-to-stop-short` and `flumes-own-kinds-give-their-agents-full-and-one-way-to-ask`: each prompt keeps its way to stop short and its one way to ask.
- `code-outside-a-profile-names-no-tool`: the prompts lie under `profiles/`, and the fake's line names no tool.
- `open-changes-archive-cleanly`: the spec this change moves archives into a scratch copy.

## Goals / Non-Goals

**Goals:**

- change@9's propose and apply send the agent to Boom's proposing-claims skill before it proposes a claim, and say nothing of their own on which claims Boom holds.
- change@9 stays change@8 with one paragraph added in the same place, and its verify stays change@8's.

**Non-Goals:**

- No change to change@9's statechart, its verify prompt, or any other version.
- No change to flume's `CLAUDE.md` or `openspec/config.yaml`. The skill unit's follow-up changes them.
- No stage declares `proposes` or a field that names a skill. Weir's kind format has no such field, and flume defines none (`flume-defines-no-field-of-the-kind-format`).

## Decisions

### change@9 changes in place, with no change@10

change@9 is on the bolt and in no release, and no lock records its hash. So its prompts change in place, and `OWN_HASHES` records its new hash. A new version is needed only once a release holds a version's content.

Alternative: add change@10 with the new paragraph. That leaves an unreleased change@9 that no release needs, and a version whose rule the family has already dropped.

### The paragraph

The paragraph reads, word for word:

> Before you propose a claim to Boom, load Boom's proposing-claims skill, `boom:proposing-claims`, and follow it. That skill says which claims Boom holds.

It names the skill as `boom:<skill>`, the way `booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills` has a kind name a skill. Its second sentence says why the agent loads it and gives no rule. The paragraph holds no word that a prompt test rules out, such as submit, push or merge, and no git command.

Alternatives:

- Keep the test of a claim in the prompt beside the pointer. That keeps two copies of one rule, which drift once Boom changes its skill (`a-rule-two-tools-apply-has-one-owner`).
- Say that the skill wins over the repository's instructions. That is a rule of precedence the prompt would own. The repository's instructions are the repository's to change.

### The fake's line

The fake's change@9 appends one line to its propose and apply prompts: "Before you propose a claim, load the skill that says which claims the store holds, and follow it." It names no tool, as the fake's prompts since change@5 name none. No conformance scenario reads the fake's prompt words beyond telling the versions apart.

### The archived design of change@9

The design of `flumes-change-kind-proposes-a-claim-only-where-it-guides-other-work` quotes change@9's paragraph and the fake's line. Both quotes, and the goals and risks that rest on them, now give change@9 as it is, so the design of change@9 reads as change@9. That change's proposal, tasks, spec delta and verify record what that change did, and stay as they are.

### The scenarios keep their names

OpenSpec 1.14.3 refuses a MODIFIED requirement that drops a scenario, and a scenario renamed reads to it as one dropped. So the requirement is renamed, and its scenarios "propose proposes only a claim that guides other work" and "apply proposes only a claim that guides other work" keep their names, which still say what the skill has the agent do, while their words give the pointer. The scenario of change@8's requirement that says change@8's propose and apply hold none of change@9's paragraph now names the pointer.

Alternative: remove the requirement and add it again under a new name. That loses the requirement's history in the specs.

### This change proposes no claim

The rule it relies on, that one tool owns a rule two tools apply, is accepted. What change@9 holds is `kinds-profile`'s requirement, which belongs in OpenSpec (`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).

## Risks / Trade-offs

- [An agent runs without Boom's plugin, and finds no `boom:proposing-claims`] → The paragraph asks only before a claim is proposed to Boom. An agent that can reach Boom has Boom's plugin from Boom's flake (`plugins-come-from-the-tools-flake`).
- [Boom's skill does not yet say which claims Boom holds] → boom's unit `booms-proposing-claims-skill-proposes-only-what-guides-other-work` writes it there. Until it lands, the skill teaches proposing a claim without that test.
- [flume's `CLAUDE.md` still holds its own words on which claims to propose] → The skill unit's follow-up changes it.
- [change@9's prompts are edited after its release] → `built_in::the_hashes_recorded` fails on any change to the recorded content, as it does for every version.
