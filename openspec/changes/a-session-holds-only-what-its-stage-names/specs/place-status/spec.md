# Spec Delta

## ADDED Requirements

### Requirement: Status gives what a session was started with

Status SHALL give with an agent what its session was started with, as its start recorded it: the skills, tools, sub-agents, plugins and servers, each with the layer that named it, each name that was not found, and each server dropped for another of its name; or `account` where it holds its person's setup. The JSON form SHALL hold it as `session_contents`, and the person's form SHALL say it in a few lines.

#### Scenario: A name not found

- **WHEN** status is asked of a place whose code agent was started with the skill `one`, while the skill `two` was named by the repository and not found
- **THEN** `session_contents` gives `one` from `kind` and `two` as not found, and the person's form names both

#### Scenario: A server dropped

- **WHEN** the repository gives a server of the name of flume's own
- **THEN** `session_contents` gives flume's server and names the repository's as dropped

#### Scenario: A start of an older flume

- **WHEN** status is asked of an agent whose start recorded nothing of this
- **THEN** its JSON holds no `session_contents`

### Requirement: Status gives an agent's memories

Status SHALL give with an agent its `memories` and the layer that gave it, in both forms. Where its program saves no such notes, or flume knows no way to turn them on and off for it, status SHALL say which.

#### Scenario: Off by default

- **WHEN** status is asked of a place whose code agent was started where no layer gives `memories`
- **THEN** it gives `memories` `"off"` from `default`

#### Scenario: A program that flume knows no way for

- **WHEN** `memories` is `"off"`, and the agent's profile knows no way to turn its program's notes off
- **THEN** status says that the session may use its program's notes, since flume cannot turn them off
