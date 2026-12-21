## MODIFIED Requirements

### Requirement: The fakes script sessions, labels and the layers

The fake host SHALL script each stream's session and labels' shares,
its selectors, read in the host's one order, and its configuration's
values with their layers; the fake kinds SHALL script a kind's label;
and the fake terminal SHALL log where each agent was asked to open;
none SHALL read a configuration file of the host's (106).

#### Scenario: A scripted session

- **WHEN** a test scripts the fake host's `work` with the session `office` and a fix is launched on `work`
- **THEN** the fake terminal's log names the fix's agent opened in `office` (107)

#### Scenario: A scripted label

- **WHEN** a test scripts the fake kinds' `deploy` with the label `operation`
- **THEN** a deploy place's label is `operation` from `kind` where the fake host gives none (180)

#### Scenario: Scripted selectors in the host's order

- **WHEN** the fakes test `the_fake_hosts_selectors_in_the_hosts_order` scripts selectors giving `personal` for the kind `chore`, `work` and the label `planning` for the repository `/r`, and the label `construction` for `/r`'s `fix`
- **THEN** the fake host gives a chore of `/r` `personal` from `host-kind` and `planning` from `host-repository`, and a fix of `/r` `work` from `host-repository` and `construction` from `host-repository-kind`, each with the selector that gave it (180)
