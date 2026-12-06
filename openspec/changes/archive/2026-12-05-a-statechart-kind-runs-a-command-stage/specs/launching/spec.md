## ADDED Requirements

### Requirement: A launch carries parameters

A launch MAY give parameters, a caller's text. flume SHALL keep them whole in the place's own folder as `params` before its first stage starts, read and rewrite no word of them, and let them go with the folder at the tidy. A kind with no command stage SHALL be launched with parameters or without (`a-launch-carries-parameters-that-flume-never-reads`, `a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`).

#### Scenario: Parameters kept whole

- **WHEN** update@1 is launched with parameters that hold quotes, `{{brief}}`, `$HOME` and a line that is not JSON
- **THEN** the fake store holds the place's `params` file with that text byte for byte, and the held document holds none of it

#### Scenario: A kind with no command stage

- **WHEN** fix@1 is launched with no parameters, and again under another name with parameters
- **THEN** both launches are taken, and only the second place's folder holds `params`

#### Scenario: A launch refused after its parameters were read

- **WHEN** update@1 is launched with parameters on a repository whose binding names no merge queue
- **THEN** the launch is refused, and the fake store holds no `params` file and no folder of the place

### Requirement: A launch whose command stage asks for parameters it does not give is refused

A launch SHALL be refused, naming the command stage and the parameters and making nothing, where a command stage of its kind names `{{params}}` and the launch gives no parameters (`a-launch-makes-one-place-whole-or-leaves-nothing`, `a-prompt-is-filled-whole-and-never-sent-with-a-blank`).

#### Scenario: No parameters for a command that asks for them

- **WHEN** update@1's move runs `bin/move {{params}}`, and the launch gives no parameters
- **THEN** the launch is refused naming `main.move` and the parameters, and the fakes record no make and no held state
