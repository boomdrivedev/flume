# agent-model Specification

## Purpose
An agent's model: its program's own name, or a table of programs given in any layer and taken whole, the agent's entry its program's. Its profile takes or refuses the model at the launch and at each start, and nothing is passed where no layer gives one.

## Requirements

### Requirement: A model is its program's own name or a table of programs

An agent's model SHALL be its program's own name, kept as written, or a table of programs, each entry its program's own name kept as written. flume SHALL map no model's name from one program to another. A table that names no program SHALL be refused where it is read (`a-model-and-an-effort-are-the-programs-own-words-passed-as-written`).

#### Scenario: A name kept as written

- **WHEN** the kind's agents table gives `model = "large"` and a fix's agent runs the fake program `agent`
- **THEN** the agent's command passes `large` as written, and status gives the model `large` from `kind`

#### Scenario: A table of programs

- **WHEN** the launch gives `--agent model.agent=large --agent model.other=small` and a fix's agent runs the fake program `agent`
- **THEN** its command passes `large`, and status gives the model as the table was written, from `launch`, its entry `agent` and `large` passed

### Requirement: A model's table entry is the agent's program's, never a later layer's

The agent's entry of a model's table SHALL be the entry for its program's name. A table that names no entry for the agent's program SHALL refuse the launch, or the stage at a later start, naming the table as written, the program, the stage and the layer. It SHALL never pass to a later layer's model (`an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order`).

#### Scenario: No entry for the agent's program

- **WHEN** the kind's declaration gives `model = "large"` and the launch gives `--agent model.other=small`
- **THEN** the launch is refused naming `{ other = "small" }`, the program `agent`, the stage and `launch`; the kind's `large` is not taken; and nothing is made

### Requirement: A profile takes a model or refuses it

The core SHALL ask the agent's profile of its model's entry before any command is built, at the launch and at each start. A profile that names no way to give its program a model SHALL refuse every name. Where no layer gives a model, nothing SHALL be asked and the command SHALL pass none, so the account's own configuration decides (`a-model-and-an-effort-are-the-programs-own-words-passed-as-written`).

#### Scenario: A profile with no way to give a model

- **WHEN** the fake agent is scripted to take no model, and a fix launches with `--agent model=large`
- **THEN** the launch is refused naming `large`, `agent`, the stage and `launch`, in the profile's words that it names no way to give a model, and nothing is made

#### Scenario: No model in any layer

- **WHEN** a fix launches with no model in any layer
- **THEN** the fake's log shows no `model` asked, its command passes none, and status gives the agent no model

### Requirement: A model refused at a later start refuses the stage

A model that the agent's profile refuses at a later start, read from the host's tables as they stand then, SHALL leave the stage refused in the profile's words, starting no agent, until a retry (`an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order`, `flume-refuses-a-launch-that-asks-for-more-than-it-runs`).

#### Scenario: A refusal at a later start

- **WHEN** the host's `[kinds.change.agents]` gives no model at a change's launch, and gives `model = { other = "small" }` before its code starts
- **THEN** code is refused naming the table, `agent`, the stage and `host-kind`, no agent starts, and a retry after the host's table is put right starts it
