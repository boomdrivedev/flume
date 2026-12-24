## MODIFIED Requirements

### Requirement: The sluice fetcher refuses a sluice host it cannot ask

The sluice fetcher SHALL refuse a head and a record, with no ask, where sluice host's hello names a version before 0.129.0, by SemVer precedence with a prerelease below its release, or names no version, naming what it named and 0.129.0; and SHALL refuse them in the socket's words where no sluice host answers, it sends an `error` line, or no line comes within the bound of each line. It SHALL start no sluice host and no `sluice` command.

#### Scenario: A sluice host too old for the head ask

- **WHEN** the unit test `a_sluice_host_before_0_129_0_is_asked_no_head` has a stand-in sluice host whose hello names, in turn, `0.126.0` and `0.129.0-pre.1`, and the head of `main` on `origin` is read
- **THEN** each is refused naming what the stand-in named and `0.129.0`, and the stand-in logged no ask

#### Scenario: A prerelease past the head ask

- **WHEN** the unit test `a_sluice_host_of_a_prerelease_past_0_129_0_is_asked_the_head` has a stand-in sluice host whose hello names `0.130.0-pre.1`, and the head of `main` on `origin` is read
- **THEN** the stand-in is asked the head, and the head is its answer's revision

#### Scenario: No sluice host answers

- **WHEN** the unit test `no_sluice_host_refuses_the_head` reads a head where no sluice host answers on the socket, and the profile's `sluice` is no program
- **THEN** it is refused in the socket's words, and no program ran
