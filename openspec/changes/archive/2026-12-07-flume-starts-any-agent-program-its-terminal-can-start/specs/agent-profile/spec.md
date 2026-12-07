## ADDED Requirements

### Requirement: Claude Code's profile builds every part

Claude Code's profile SHALL build every part of the agent seam that a profile may degrade, each from Claude Code's own record or its plugin's hooks. So status SHALL name no part of a Claude Code agent degraded, and the core SHALL read none of its parts from its terminal or from flume's launcher (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: Claude Code's parts

- **WHEN** the profile test `claude_code_builds_every_part` asks Claude Code's profile for its parts
- **THEN** each of the sixteen is built and none is degraded, and it offers send-back, on-quiet and deliver, reports windows and reads its mode back

#### Scenario: The seam's parts scenarios

- **WHEN** the agent seam's scenarios run against Claude Code's profile in `the_profile_passes_the_agent_scenarios`
- **THEN** the parts scenarios pass, each of its answers agreeing with its parts

### Requirement: Claude Code takes every model name

Claude Code's profile SHALL take every name as its model, since its release's model names are open, and its command SHALL pass the agent's entry by `--model` as written. Its program's kind SHALL be `claude` (`a-model-and-an-effort-are-the-programs-own-words-passed-as-written`).

#### Scenario: A table's entry passed by --model

- **WHEN** the profile test `the_command_passes_a_models_entry` asks the profile of `opus` and of `claude-opus-4-5[1m]`, and for the command of a stage whose settings hand it the entry `opus` of `{ claude = "opus", codex = "gpt-5.5" }`
- **THEN** it takes each name, and runs `claude` with `--model opus` and no other model
