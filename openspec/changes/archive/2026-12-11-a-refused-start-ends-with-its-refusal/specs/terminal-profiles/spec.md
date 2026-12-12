## MODIFIED Requirements

### Requirement: herdr types only into flume's pane shell

The herdr profile's pane shell SHALL mark its start in the start's own folder before it runs the shell. Where the pane shows its first output and there is no mark, herdr ran a shell of its own choosing. The profile SHALL then close the pane and refuse the open or the run, typing nothing. Its words SHALL name `[terminal] shell_mode = "login"` and `herdr server reload-config` (`a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path`).

#### Scenario: A shell herdr chose that asks a question as it starts

- **WHEN** the tools test `a_shell_herdr_chose_is_refused_with_nothing_typed` opens an agent, and then a run, on a herdr server in herdr's non-login mode whose own `SHELL` asks a question as it starts and takes one key
- **THEN** each is refused in words naming `shell_mode = "login"` and `herdr server reload-config`, the shell took no key, and no pane of the start is kept

#### Scenario: The same server in herdr's login mode

- **WHEN** the same test opens an agent on a server whose own `SHELL` is that shell, in herdr's login mode
- **THEN** the agent opens and comes up waiting

#### Scenario: A refusal over herdr's answers

- **WHEN** the unit test `a_pane_herdr_ran_its_own_shell_in_is_refused` opens an agent and a run where herdr answers every call but runs no shell of flume's, and `pane process-info` names `/bin/zsh`
- **THEN** each is refused naming `/bin/zsh`, `shell_mode = "login"` and `herdr server reload-config`, no `agent start` and no `pane run` is called, and each pane is closed
