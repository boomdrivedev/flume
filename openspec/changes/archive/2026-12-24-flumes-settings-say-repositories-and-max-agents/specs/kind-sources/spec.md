# Spec Delta

## ADDED Requirements

### Requirement: A source file's unknown key is refused with the closest

Where a source's file gives keys that flume does not know, the refusal
of a launch that names the source SHALL give each of them, and the
closest key that a source's file takes where one is close
(`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused`).

#### Scenario: A misspelled kinds_dir

- **WHEN** the test `a_sources_unknown_key_names_the_closest` reads a sources directory whose `acme.toml` gives `kind_dir = "/opt/kinds/acme"` and `colour = 3`
- **THEN** the source's fault names `kind_dir`, with `kinds_dir` as the closest, and `colour`
