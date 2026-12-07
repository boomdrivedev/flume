## ADDED Requirements

### Requirement: A plain sending counts from its taking

Where the agent's profile builds received, the core SHALL hold a sending at the time the terminal answered that it took the prompt, and SHALL read its receipt within 60 seconds of then. A sending by the send that watches its turn SHALL keep the time it was made (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: A prompt herdr takes late

- **WHEN** the unit test `a_stage_whose_plain_prompt_herdr_reads_not_ready_once_begins_from_its_taking` settles a fix's code stage through the core with the herdr profile handing its prompt off to herdr's recorded answers, which answer the first `agent prompt` `agent_not_ready` while 90 seconds pass on the host's clock and take the second
- **THEN** code begins on one sending, held at the time herdr took it, 90 seconds after it was made
