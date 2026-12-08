## REMOVED Requirements

### Requirement: A plain sending counts from its taking

**Reason**: It holds 826 characters, past the 500 a requirement holds, so `root:specs` refuses it (`the-gate-validates-specs-strictly`). A MODIFIED block keeps every scenario it had, so its scenarios move with its words into two requirements of their own.

**Migration**: "A sending the terminal answers counts from its answer" holds the sending the terminal took and the one it refused, and "A sending its terminal leaves unanswered waits for its receipt" the one whose outcome is unknown, each scenario in its words.

## ADDED Requirements

### Requirement: A sending the terminal answers counts from its answer

Where the agent's profile builds received, the core SHALL hold a sending at the time the terminal answered that it took the prompt, and SHALL read its receipt within 60 seconds of then. A sending the terminal refused SHALL read the stage never begun at once. A sending by the send that watches its turn SHALL keep the time it was made (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: A prompt herdr takes late

- **WHEN** the unit test `a_stage_whose_plain_prompt_herdr_reads_not_ready_once_begins_from_its_taking` settles a fix's code stage through the core with the herdr profile handing its prompt off to herdr's recorded answers, which answer the first `agent prompt` `agent_not_ready` while 90 seconds pass on the host's clock and take the second
- **THEN** code begins on one sending, held at the time herdr took it, 90 seconds after it was made

#### Scenario: A prompt herdr refuses

- **WHEN** the unit test `a_stage_whose_plain_prompt_herdr_refuses_is_never_begun` settles the same stage with herdr's recorded answers refusing `agent prompt` with `agent_pane_busy`
- **THEN** code is never begun at once, its one failure naming herdr's refusal in herdr's words

### Requirement: A sending its terminal leaves unanswered waits for its receipt

Where the agent's profile builds received, a sending the terminal gave no answer within its bound once handed the prompt SHALL be held at the time the core stopped waiting on it, and its receipt read within 60 seconds of then, before the prompt is sent again or the stage read never begun; the core SHALL record no failure and no end for it (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`, `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: A prompt herdr answers past its bound

- **WHEN** the unit test `a_stage_whose_plain_prompt_herdr_answers_late_begins_on_its_receipt` settles a fix's code stage through the core with the herdr profile handing its prompt off to herdr's recorded answers, which give `agent prompt` no answer within its bound 47 seconds after the sending was made, and the agent records the prompt 20 seconds after that
- **THEN** code begins on one sending, held at the late answer, its receipt read 67 seconds after the sending was made, with no never-begun end recorded or delivered and no failure
