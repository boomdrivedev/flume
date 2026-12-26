# Spec Delta

## ADDED Requirements

### Requirement: launch takes a title

`flume launch` SHALL take `--title <title>`, and the `launch` tool over MCP the field `title`, each passed to the core as given. `flume launch --help` SHALL say that the title is the line that the work lands under, that it is the place's name in words where none is given, and that a title with a type of its own keeps it (`flume-lands-a-place-under-its-title-and-its-kinds-type`).

#### Scenario: A title on the command line

- **WHEN** the unit test `launch_passes_its_title_to_the_core` parses `flume launch --kind fix --name one --title "A settle reads each place once"`
- **THEN** the launch that the core is given carries that title, and a launch parsed with no `--title` carries none

#### Scenario: A title over MCP

- **WHEN** the unit test `the_launch_tools_input_takes_a_title` reads the `launch` tool's input of `flume mcp` and calls the tool with `title`
- **THEN** the input takes `title`, a string, and the tool turns it into `--title`
