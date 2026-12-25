# Spec Delta

## MODIFIED Requirements

### Requirement: The MCP tools take the command line's words

`flume mcp`'s `message` SHALL take `target`, `words`, `within` and
`answers`; its `launch`, `kind`, `name`, `brief` and the command's other
words and switches by their long names, `base`, `recipient`, `mark`, `priority`, `stall_after`, `agent`, `stream`
and `intent`, arrays where the flag repeats; its `wake`, `address`; its
`hibernate`, `place` and `force`; its `resume`, `place`; and `status`
alone SHALL be read-only (7, 53, 60, 132, 212, 213).

#### Scenario: The tools listed

- **WHEN** a scripted MCP session lists `flume mcp`'s tools
- **THEN** it lists `status`, `message`, `launch`, `wake`, `hibernate` and `resume`, each with its input schema, `status` alone read-only
