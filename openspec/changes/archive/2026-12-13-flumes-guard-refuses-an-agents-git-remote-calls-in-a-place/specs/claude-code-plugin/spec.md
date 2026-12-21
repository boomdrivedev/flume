## ADDED Requirements

### Requirement: No file of the plugin tells an agent to call a remote

No file that the binary writes into the plugin, the `setting-up-flume` skill among them, SHALL name `git fetch`, `git pull`, `git ls-remote` or `git remote update`. Where the skill reads `origin` as the host's copy last fetched it, it SHALL tell the agent to run the merge queue's refresh, `sluice refresh`, to bring the copy up (`an-agent-in-a-place-calls-no-git-remote-where-sluice-runs`).

#### Scenario: The plugin's files read

- **WHEN** the unit test `no_file_of_the_plugin_tells_an_agent_to_call_a_remote` reads each file that the binary writes into the plugin
- **THEN** none names `git fetch`, `git pull`, `git ls-remote` or `git remote update`, and the skill names `sluice refresh`
