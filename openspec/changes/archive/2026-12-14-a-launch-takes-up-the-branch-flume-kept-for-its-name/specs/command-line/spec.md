## ADDED Requirements

### Requirement: launch takes up a kept branch by its head

`flume launch` SHALL take `--take-up <head>`, and the launch's JSON form and the `launch` tool over MCP the field `take_up`, each passed to the core whole as the head of the kept branch that the launch takes up. The binary SHALL read no branch itself. `flume launch --help` SHALL say that the flag takes up the branch flume kept for the launch's name at that head (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A head named on the command line

- **WHEN** the command-line test `launch_passes_its_head_to_take_up_to_the_core` parses `flume launch --kind fix --name one --take-up 5598233e9f0c2b3a5598233e9f0c2b3a5598233e`
- **THEN** the launch the core is given names that head to take up, and a launch parsed with no `--take-up` names none

#### Scenario: A head named over MCP

- **WHEN** the unit test `the_launch_tools_input_takes_a_head_to_take_up` reads the `launch` tool's input of `flume mcp` and calls the tool with `take_up`
- **THEN** the input takes `take_up`, a string, and the tool turns it into `--take-up`

#### Scenario: A kept branch refused and then taken up

- **WHEN** the command-line test `a_launch_takes_up_the_branch_flume_kept_by_its_head` launches a fix with its stage held, commits on its branch, drops it and tidies it, then runs `flume launch` of the same fix with no `--take-up`, and then with `--take-up` and the branch's head
- **THEN** the tidy prints the kept branch, the first launch prints a refusal naming the branch and its head and exits non-zero with nothing made, and the second answers the place on that branch at that head
