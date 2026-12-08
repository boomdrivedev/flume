## MODIFIED Requirements

### Requirement: A plain sending counts from its taking

Where the agent's profile builds received, the core SHALL hold a sending at the time the terminal answered that it took the prompt, and SHALL read its receipt within 60 seconds of then. A sending whose terminal gave no answer within its bound once it was handed the prompt has an unknown outcome: the core SHALL hold it at the time it stopped waiting on the terminal and read its receipt within 60 seconds of then, before it sends the prompt again or reads the stage never begun, and SHALL record no failure and no end for it. A sending the terminal refused SHALL read the stage never begun at once. A sending by the send that watches its turn SHALL keep the time it was made (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`, `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: A prompt herdr takes late

- **WHEN** the unit test `a_stage_whose_plain_prompt_herdr_reads_not_ready_once_begins_from_its_taking` settles a fix's code stage through the core with the herdr profile handing its prompt off to herdr's recorded answers, which answer the first `agent prompt` `agent_not_ready` while 90 seconds pass on the host's clock and take the second
- **THEN** code begins on one sending, held at the time herdr took it, 90 seconds after it was made

#### Scenario: A prompt herdr answers past its bound

- **WHEN** the unit test `a_stage_whose_plain_prompt_herdr_answers_late_begins_on_its_receipt` settles a fix's code stage through the core with the herdr profile handing its prompt off to herdr's recorded answers, which give `agent prompt` no answer within its bound 47 seconds after the sending was made, and the agent records the prompt 20 seconds after that
- **THEN** code begins on one sending, held at the late answer, its receipt read 67 seconds after the sending was made, with no never-begun end recorded or delivered and no failure

#### Scenario: A prompt herdr refuses

- **WHEN** the unit test `a_stage_whose_plain_prompt_herdr_refuses_is_never_begun` settles the same stage with herdr's recorded answers refusing `agent prompt` with `agent_pane_busy`
- **THEN** code is never begun at once, its one failure naming herdr's refusal in herdr's words
