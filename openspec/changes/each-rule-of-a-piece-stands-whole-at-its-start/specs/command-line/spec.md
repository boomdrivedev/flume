# Spec Delta

## ADDED Requirements

### Requirement: launch takes the rules of the work

`flume launch` SHALL take `--rule <name>@<version>`, once for each rule, and the `launch` tool over MCP the field `rule`, a list of them, each passed to the core as given and in the order given. The help of each SHALL say that Flume hands the names to the command of each source that a stage's `context` asks, and that the stage waits while a command fails.

#### Scenario: Rules on the command line

- **WHEN** the unit test `launch_passes_its_rules_to_the_core` parses `flume launch --kind fix --name one --rule b-rule@2 --rule a-rule@1`
- **THEN** the launch that the core is given names `b-rule@2` and `a-rule@1`, in that order, and a launch parsed with no `--rule` names none

#### Scenario: Rules over MCP

- **WHEN** the unit test `the_launch_tools_input_takes_rules` reads the `launch` tool's input of `flume mcp` and calls the tool with `rule` as a list of two
- **THEN** the input takes `rule`, a list of strings, and the tool turns it into two `--rule`, in order

#### Scenario: What the help says of a rule

- **WHEN** the unit test `a_rules_help_says_who_gets_its_name` reads the help of `--rule` and the description of the `launch` tool's `rule`
- **THEN** each says that the names go to the command of each source that a stage's `context` asks, and that the stage waits while a command fails
