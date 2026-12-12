## MODIFIED Requirements

### Requirement: A launch naming no base is cut from the default branch

`flume launch` with no `--base` SHALL take the repository's default
branch as its base, the remote's as the host's copy names it, recorded
by the launch's fetch where the copy names none, and SHALL be refused,
naming why and the command that records it, where the repository names
no default branch and none can be recorded (2, 20).

#### Scenario: A bare repository's HEAD on a branch never made

- **WHEN** a repository made by `git init --bare`, its `HEAD` naming `master`, a branch never made, with `origin` fetched and no `origin/HEAD` set, launches fix twice naming no base
- **THEN** each place's base is `main` and its branch is cut from `origin`'s `main`

#### Scenario: A repository made by git init and a push

- **WHEN** `flume launch` runs fix naming no base in a repository made by `git init`, its `main` pushed to `origin`, with no `origin/HEAD`
- **THEN** the place's base is `main`, its branch is cut from `origin`'s `main`, and `origin/HEAD` names `origin/main` (2, 20)

#### Scenario: A default branch that cannot be recorded

- **WHEN** `flume launch` runs fix naming no base in such a repository whose `origin` is out of reach
- **THEN** the launch is refused naming git's words and `git -C <its git directory> remote set-head origin <branch>`, and nothing is made (2, 20)
