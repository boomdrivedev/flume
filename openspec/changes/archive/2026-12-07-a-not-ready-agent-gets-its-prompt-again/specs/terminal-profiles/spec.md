## ADDED Requirements

### Requirement: herdr hands a prompt off again while its agent is not ready

herdr's send and watched send SHALL read herdr's `agent_not_ready`, to the `agent send-keys` that clears the held input or to the `agent prompt`, as no sending, nothing typed. While the agent still runs in its pane, found again first, each SHALL make that call again a second later, within the start's bound from the hand-off's first call. Each SHALL clear the held input once in a hand-off (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: Not ready once

- **WHEN** the unit test `a_prompt_herdr_reads_not_ready_once_is_handed_off_again_and_taken` hands `go` off by the watched send, and then by the send, to herdr's recorded answers, which answer the first `agent prompt` `agent_not_ready` and take the second
- **THEN** the watched send answers the turn seen and the send answers sent, each having made the prompt twice and cleared the held input once

#### Scenario: The clearing not ready once

- **WHEN** the unit test `a_clearing_herdr_reads_not_ready_is_made_again_before_the_prompt` sends `go` to herdr's recorded answers, which answer the first `agent send-keys` `agent_not_ready`
- **THEN** the send answers sent, having made the clearing twice and the prompt once

#### Scenario: A stage begins after a not-ready answer

- **WHEN** the unit test `a_stage_whose_prompt_herdr_reads_not_ready_once_begins` settles a fix's code stage through the core, its agent reading received from its terminal, with the herdr profile handing its prompt off to herdr's recorded answers, which answer the first `agent prompt` `agent_not_ready` and take the second
- **THEN** code begins on one sending, and herdr was given the prompt twice

### Requirement: herdr refuses a not-ready hand-off past its bound or once its agent ended

Past the start's bound from the hand-off's first call, the time a start gives its agent to come up, or once the agent has ended, herdr's send and watched send SHALL refuse a hand-off that herdr answers `agent_not_ready` in herdr's words, naming which (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`, `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: Not ready past the bound

- **WHEN** the unit test `a_prompt_herdr_reads_not_ready_past_the_start_bound_is_refused_in_its_words` hands `go` off by the watched send and by the send to herdr's recorded answers, which answer every `agent prompt` `agent_not_ready`, with the start's bound cut to 10 milliseconds
- **THEN** each is refused, its words herdr's refusal in herdr's words and the bound, `10ms`

#### Scenario: The agent ends while not ready

- **WHEN** the unit test `a_prompt_to_an_agent_that_ended_while_not_ready_is_refused_naming_it` hands `go` off by the watched send to herdr's recorded answers, which answer the prompt `agent_not_ready` and then find neither the pane nor the agent
- **THEN** it is refused in herdr's words, naming that the agent has since ended, with the prompt made once

#### Scenario: A stage not ready past the bound

- **WHEN** the unit test `a_stage_whose_prompt_herdr_reads_not_ready_past_the_start_bound_is_never_begun` settles the same stage with herdr's recorded answers answering every `agent prompt` `agent_not_ready`, and the start's bound cut to 10 milliseconds
- **THEN** code is never begun, its failure naming herdr's refusal in herdr's words, and nothing is typed

## MODIFIED Requirements

### Requirement: herdr reads the turn from its answer

herdr's watched send SHALL answer the turn seen on herdr's answer; the turn not seen, in herdr's words, on `agent_prompt_stalled` or `timeout`; its call made again on `agent_not_ready`, as herdr's hand-off makes it while its agent is not ready; and a refusal, in herdr's words, on any other refusal, on a pane gone, or on no answer within its bound (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: No turn seen

- **WHEN** the tools test `herdrs_watched_send_reads_no_turn` sends `go` by the watched send to a stand-in reported to herdr as `amp` that reads a line and tells herdr nothing, and then `again`
- **THEN** each answers the turn not seen, naming `agent_prompt_stalled`, the held input is cleared before the second, and nothing is left typed

#### Scenario: Every other answer as before

- **WHEN** the unit test `every_other_answer_of_the_hand_off_reads_as_before` hands `go` off by the watched send to herdr's recorded answers, which answer the prompt `agent_prompt_stalled`, `timeout` or `agent_pane_busy`
- **THEN** the first two answer the turn not seen and the third a refusal, each in herdr's words, with the prompt made once
