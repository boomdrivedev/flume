## ADDED Requirements

### Requirement: The fake host scripts the host's reading of an account

The fake host SHALL give the host's reading of an account, or why there
is none, by the path a test scripts it at, a path no test scripted
answering that the file is missing, and SHALL log each read with its
path; it reads no file (106, 184).

#### Scenario: A scripted reading

- **WHEN** a test scripts a reading at one path and a refusal at another, and the fake host is asked for those and a third
- **THEN** it gives the reading, the refusal's words and `the file is missing`, and its log gives `usage` and each path in order (106, 184)
