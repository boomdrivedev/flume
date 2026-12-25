## ADDED Requirements

### Requirement: No layer holds flume's notices back

Claude Code's profile SHALL reserve the key `crossSessionInbound` for flume's notices: a table's `settings` or a launch that gives it SHALL be refused naming that owner, and a named file's SHALL be left out, so a notice gets in with nothing for a host to set (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`, `a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key`).

#### Scenario: The key reserved

- **WHEN** the profile test `claude_code_reserves_the_setting_that_lets_notices_in` asks Claude Code's profile for its reserved keys, and for the command of a start whose layers give none
- **THEN** `crossSessionInbound` is among them, owned by flume's notices, and the command's file holds it as `accept`

### Requirement: A stricter setting leaves a notice unread

A `crossSessionInbound` of the program's managed policy, or a stricter one of a repository's own Claude Code settings, stands over flume's `accept`. A notice such a setting holds or refuses SHALL be treated as any that no one read: posted again at its times, status giving the message noticed and read by nothing (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A notice taken and never read

- **WHEN** the engine scenario `messages: an unread notice is posted again after twice as long each time` has the channel take each notice of a message that no inbox, wait or start reads
- **THEN** each repeat is posted at its time, and the message stays owed to the agent's address

### Requirement: Claude Code's record keeps the inbox its session last reported

The profile's `SessionStart` and `UserPromptSubmit` hooks SHALL keep, in the start's record, the address that `CLAUDE_CODE_MESSAGING_SOCKET` gives them, with when, the last report standing, only where `FLUME_SECRET` is the start's secret. They SHALL keep nothing of `CLAUDE_CODE_MESSAGING_TOKEN`, in no file and no log (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: Two reports

- **WHEN** the hooks test `the_hooks_keep_the_inbox_the_session_last_reported` runs the session's start hook with one address and a token, then the prompt's hook with another address
- **THEN** the record gives the second address with its time, and no file under the scratch state directory holds the token

#### Scenario: Another start's secret

- **WHEN** the same test runs the session's start hook with a secret that is not the start's
- **THEN** the record keeps the address it had

### Requirement: Claude Code's channel is its session inbox

The profile SHALL post a notice as one line of JSON, a user's message from `flume`, to the inbox its start last reported, within two seconds, and answer posted once the line is written whole. Where no address was reported, or the inbox is gone, refuses or takes longer, it SHALL answer not reached, saying why and naming no path (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: Posted

- **WHEN** the profile test `claude_code_posts_a_notice_to_its_sessions_inbox` listens on a Unix socket of its own, reports it as a start's inbox and posts a notice
- **THEN** the listener reads one line, the JSON of a user's message whose content is the notice and whose `from` is `flume`, and the profile answers posted

#### Scenario: Not reached

- **WHEN** the profile test `claude_code_says_why_its_inbox_is_not_reached` posts with no address reported, to an address whose socket is gone, and to a listener that reads nothing
- **THEN** each is answered not reached within its bound, with words that name no path

### Requirement: The inbox is pinned to the release the tree holds

A `check-tools` test SHALL find in the pinned Claude Code, byte for byte, the variable that names a session's inbox, the fields of the line it reads and the `crossSessionInbound` setting as its schema names it with its three values, naming any it does not find (core.22, C.4).

#### Scenario: The pinned release's inbox read

- **WHEN** the test reads the program devenv.nix pins
- **THEN** each fragment the profile's channel rests on stands in it

## MODIFIED Requirements

### Requirement: Claude Code's own settings passed by --settings

The agent profile SHALL write the agent's resolved keys for `claude`, with flume's own `crossSessionInbound` set to `accept`, as one JSON object to `own-settings.json` in the start's folder, and start `claude` with `--settings` naming that file, where no layer gives a key too. It SHALL never pass a file a layer named. The release lays them over the user's, the project's and the local settings (88, 195, 196, C.4; `each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: The command for a stage with own settings

- **WHEN** the profile gives the command for a stage whose resolved keys for `claude` give `tui = "fullscreen"` from a named file and `statusLine` from a table's `settings`
- **THEN** it runs `claude` with `--settings <folder>/claude/<identity>/own-settings.json` after `--plugin-dir`, its files hold that path with both keys and `crossSessionInbound` `accept` as JSON, and its line names no path of the named file (S100, 196)

#### Scenario: The command for a stage with none

- **WHEN** the profile gives the command for a stage whose settings give `claude` no key
- **THEN** it runs `claude` with `--settings` naming its `own-settings.json`, which holds `crossSessionInbound` `accept` alone (195)

### Requirement: Claude Code's profile builds every part

Claude Code's profile SHALL build every part of the agent seam that a profile may degrade, each from Claude Code's own record or its plugin's hooks. So status SHALL name no part of a Claude Code agent degraded, and the core SHALL read none of its parts from its terminal or from flume's launcher (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: Claude Code's parts

- **WHEN** the profile test `claude_code_builds_every_part` asks Claude Code's profile for its parts
- **THEN** each of the fifteen is built and none is degraded, and it offers send-back and on-quiet and gives a channel for notices, reports windows and reads its mode back

#### Scenario: The seam's parts scenarios

- **WHEN** the agent seam's scenarios run against Claude Code's profile in `the_profile_passes_the_agent_scenarios`
- **THEN** the parts scenarios pass, each of its answers agreeing with its parts

## REMOVED Requirements

### Requirement: Claude Code's deliver part at the pinned release

**Reason**: Claude Code's session takes a notice by its own inbox, and the agent reads the message with `flume inbox`, so no program takes words from flume by a hook (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

**Migration**: The requirement "Claude Code's channel is its session inbox" holds how a notice reaches the session, and no command sets `FLUME_DELIVER`.

### Requirement: flume hook deliver prints what the take answers

**Reason**: Claude Code's session takes a notice by its own inbox, and the agent reads the message with `flume inbox`, so no program takes words from flume by a hook (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

**Migration**: None. `flume hook deliver` goes, and `flume inbox` gives what waits.

### Requirement: The take answers its own agent alone

**Reason**: Claude Code's session takes a notice by its own inbox, and the agent reads the message with `flume inbox`, so no program takes words from flume by a hook (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

**Migration**: None. No take stands; an inbox acts as its recipient.
