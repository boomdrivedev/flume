# Spec Delta

## ADDED Requirements

### Requirement: A launch may name rules

A launch MAY name up to 100 rules that its work must keep, in an order, each as `<name>@<version>`. Its place SHALL keep them as given for as long as it stands, and nothing after the launch SHALL change them (`a-plan-and-a-brief-name-each-rule-that-their-work-must-keep`, `a-launch-fixes-what-its-place-runs`). Flume SHALL take them from the launch alone and never from the brief's words.

#### Scenario: Rules kept over a restart

- **WHEN** the engine scenario "piece rules: a place keeps its launch's rules" launches a place with the rules `b-rule@2` and `a-rule@1` and a brief that names `c-rule@3`, and reads it with a core built anew over the same stores
- **THEN** the place holds `b-rule@2` and `a-rule@1`, in that order, and no other

#### Scenario: A launch's id again with other rules

- **WHEN** the engine scenario "piece rules: a launch's id with other rules is told so" repeats a launch by its id with its rules in another order, while its place stands
- **THEN** the answer is the place that stands, with its own rules, and names `rules` among the fields that differ

### Requirement: A launch whose rules cannot stand is refused

A launch SHALL be refused before anything is made, in words that name the rule, where a rule is not one name, one `@` and one version, each of 1 to 200 letters, digits, `-`, `_`, `.`, `:` and `/` that starts with a letter or a digit, where two of its rules have one name, or where it names more than 100. A launch that names a rule SHALL be refused too where its repository names no command for one rule, naming `rules.one`. No launch SHALL wait on that command.

#### Scenario: A rule that is none

- **WHEN** the engine scenario "piece rules: a rule that is none refuses the launch" launches with `a-rule`, `a-rule@`, `--help@1`, `a rule@1`, and then `a-rule@1` with `a-rule@2`
- **THEN** each launch is refused naming the rule and what is wrong with it, and no place, branch or record is made

#### Scenario: A rule that holds a start's secret

- **WHEN** the engine scenario "piece rules: a rule that holds a start's secret refuses the launch" launches with a rule whose version is the secret of an agent's start
- **THEN** the launch is refused as one whose brief holds it is, its words do not repeat the secret, and nothing is made

#### Scenario: A repository with no command

- **WHEN** the engine scenario "piece rules: a repository with no command refuses the launch" launches with a rule in a repository whose `.config/flume.toml` has no `[rules]`
- **THEN** the launch is refused naming `rules.one`, and the same launch with no rule is taken

#### Scenario: A rule that cannot be read is no refusal

- **WHEN** the engine scenario "piece rules: a stage waits while one cannot be read" launches a fix whose rule's command fails
- **THEN** the launch is taken, and its first stage waits
