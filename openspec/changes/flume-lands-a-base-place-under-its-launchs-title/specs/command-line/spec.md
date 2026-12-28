# Spec Delta

## MODIFIED Requirements

### Requirement: launch takes a title

`flume launch` SHALL take `--title <title>`, and the `launch` tool over MCP the field `title`, each passed to the core as given. The help of each SHALL say that the title is the line that the work lands under, that a title with a type of its own keeps it, and that where none is given a place lands under its name in words, and a base place under the merge queue's own line (`flume-lands-a-place-under-its-title-and-its-kinds-type`).

#### Scenario: A title on the command line

- **WHEN** the unit test `launch_passes_its_title_to_the_core` parses `flume launch --kind fix --name one --title "A settle reads each place once"`
- **THEN** the launch that the core is given carries that title, and a launch parsed with no `--title` carries none

#### Scenario: A title over MCP

- **WHEN** the unit test `the_launch_tools_input_takes_a_title` reads the `launch` tool's input of `flume mcp` and calls the tool with `title`
- **THEN** the input takes `title`, a string, and the tool turns it into `--title`

#### Scenario: What the help says of a base place

- **WHEN** the unit test `a_titles_help_says_what_a_base_place_lands_under` reads the help of `--title` and the description of the `launch` tool's `title`
- **THEN** each names `chore(bolt)` as the type of a base place's title that has none, and says that a base place with no title lands under the merge queue's own line
