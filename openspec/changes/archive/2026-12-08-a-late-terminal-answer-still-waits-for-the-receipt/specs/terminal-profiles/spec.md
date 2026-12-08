## ADDED Requirements

### Requirement: herdr's send reads a prompt it does not answer as unknown

herdr's send SHALL answer unknown, in words naming the bound, where herdr gave its `agent prompt` no answer within its bound, as herdr may have typed the prompt; its watched send SHALL answer the turn not seen in those words. Neither SHALL make the prompt again for that answer (`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`, `flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: A prompt herdr does not answer

- **WHEN** the unit test `a_prompt_herdr_does_not_answer_within_its_bound_is_unknown_naming_it` hands `go` off by the send, and then by the watched send, to herdr's recorded answers, which give `agent prompt` no answer within its bound
- **THEN** the send answers unknown naming 10 seconds and the watched send the turn not seen naming 70, each with the prompt made once

### Requirement: herdr refuses a hand-off that ends before its prompt

herdr's send SHALL refuse, in its words, a hand-off that ends before its prompt: its pane not found, its held input's clearing refused or not answered within its bound, or herdr not run for its prompt, as nothing of the prompt was typed (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: A hand-off that ends before its prompt

- **WHEN** the unit test `a_hand_off_that_ends_before_its_prompt_is_refused` sends `go` to herdr's recorded answers, which give the clearing no answer within its bound, and then to answers whose `agent prompt` herdr could not be run for
- **THEN** each send is refused in its words, the first with no prompt made

## MODIFIED Requirements

### Requirement: The terminal through herdr

The herdr profile SHALL open, send to, read and close agents through
herdr, and keep no watch (94 to 98, 122, C.5). Every herdr command,
state name, error code and field it reads SHALL be checked against the
pinned herdr, and every herdr call SHALL run under a bound, ten seconds
where the call states none, with the caller's `HERDR_*` stripped and
the recorded server's socket passed; a call past its bound SHALL read
unknown or refused in herdr's words (98, core.29; record 0016).

#### Scenario: Seam scenarios against herdr

- **WHEN** the terminal seam's scenarios run against the profile on a herdr server the test starts
- **THEN** each passes: no second agent under a live identity, and no close reported that did not happen (98)

#### Scenario: A herdr call that never answers

- **WHEN** herdr's server answers no call of a send within its bound
- **THEN** the send is refused in words naming the bound, and nothing waits on herdr (98, core.29)

#### Scenario: A quiet pane with nothing delivered

- **WHEN** a stage's agent under herdr goes idle with no deliverable and no stop-short
- **THEN** no settle ends the stage or its agent (39, I1)

### Requirement: herdr reads the turn from its answer

herdr's watched send SHALL answer the turn seen on herdr's answer; the turn not seen, in herdr's words, on `agent_prompt_stalled` or `timeout`, or on no answer to its prompt within its bound, naming the bound; its call made again on `agent_not_ready`, as herdr's hand-off makes it while its agent is not ready; and a refusal, in herdr's words, on any other refusal, on a pane gone, or on a hand-off that ends before its prompt (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: No turn seen

- **WHEN** the tools test `herdrs_watched_send_reads_no_turn` sends `go` by the watched send to a stand-in reported to herdr as `amp` that reads a line and tells herdr nothing, and then `again`
- **THEN** each answers the turn not seen, naming `agent_prompt_stalled`, the held input is cleared before the second, and nothing is left typed

#### Scenario: Every other answer as before

- **WHEN** the unit test `every_other_answer_of_the_hand_off_reads_as_before` hands `go` off by the watched send to herdr's recorded answers, which answer the prompt `agent_prompt_stalled`, `timeout` or `agent_pane_busy`
- **THEN** the first two answer the turn not seen and the third a refusal, each in herdr's words, with the prompt made once
