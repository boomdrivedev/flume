# Proposal

## Names

Each name that this change brings takes a word that developers already know:

- **Address**: where messages for an agent are sent. The agent of a place has `place/<kind>--<name>/<token>`, and a role has `<stream>/<role>`.
- **Inbox**: the list of messages and ends that wait for an address, which `flume inbox` prints.
- **Notice**: one line that tells an agent that something waits in its inbox.
- **Channel**: the way that an agent's program gives other processes to send a line into its session.
- **Post**: to send a notice through a channel.
- **Waiting, noticed, confirmed**: the three states of a message, before its first notice, after it, and once its agent says that it is dealt with.
- **Read**: said of a message whose whole text its agent was given.
- **Undelivered**: said of a message that its agent never confirmed before its place ended.
- **Place agent** (`place-agent`): the source of a recipient that a launch took from the place whose agent made it.

## Why

On 2026-12-19 three messages never reached their agents: a plugin inside Claude Code polled for them, and its flag for a running turn was wrong. A message to a place's agent was also kept on the place's own state, apart from flume's log. Boom now rules that each message to an agent is an entry of flume's log at the agent's address, that flume host posts a one-line notice through the channel the agent's program gives, and that the agent reads and confirms the message with flume (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`, `a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

## What Changes

- **The old path goes first.** The agent's deliver part and `flume hook deliver`, the messages kept on a start, the plugin's poll and the bound of a message are removed in the first commit.
- **An address for each agent.** The agent of each place has an address made from the place's own id in flume, `place/<kind>--<name>/<token>`. It is that agent's default recipient. The agent of a role's place keeps the role's address.
- **A message is a delivery at an address.** `flume message` to a place writes the message to flume's store of the host at its agent's address and returns. It is refused only where the place ended or its kind runs no agent. An answer to an agent kept open is still typed at its prompt, and a message to a hibernating stage still resumes it.
- **One notice for all that waits.** A settle posts one line through the agent program's channel: who sent the message, its first line, how many wait, and the `flume inbox` that reads them. Ends get the same notice. The channel may post while the agent works or asks.
- **The fallback.** Where the program gives no channel, or flume host cannot reach it, the terminal types the same line once the agent waits and asks nothing. Nothing is typed into a conversation's pane, where the message waits for the next session, or for a settle that reaches its channel.
- **A notice not read is posted again** after ten minutes, then after twice as long each time, up to a day. A new message or end sets the wait back to ten minutes. It goes only to an agent that waits or that ended a turn since, and never to one that asks a person, so an agent that asks a person all night finds one line in the morning. A notice posted again hands nothing over: its time stays on the host, so an unread end adds nothing more to its drive's store.
- **An end with nothing left to do is told as any other.** Only the end of a caller's drop or done goes with no notice.
- **A session's start gives what waits**, however old. Each fresh start's prompt carries what its address is owed, with its age and the command that confirms it, and a resume's carries what is unread.
- **An unconfirmed message holds off a hibernation**, but never lengthens the time that an agent is kept open for an answer. A place that ends with one has its sender told. Status still gives the message.
- **Status gives each message** waiting, noticed or confirmed, read from the log.
- **Claude Code's channel is its session inbox.** Its profile keeps the inbox's address that the session last reported, posts to it, and passes `crossSessionInbound = "accept"` with every start, so each install has it and no host configures it.
- **BREAKING (command line):** `flume message --within` goes, on the command line and over MCP, since a message waits with no bound.
- **BREAKING (agent seam):** the `notice` part takes the place of the deliver part and its take.
- **BREAKING (recipients):** a recipient's session gets one line in place of the whole batch, and reads the rest with `flume inbox`. A place that a place's agent launches with no recipient reports to that agent's address, and no longer to its terminal session.

## Capabilities

### New Capabilities

- `message-delivery`: how a message or an end that waits at an address reaches its agent: the place's address, the one notice, the channel and its fallback, when the notice is posted again and where its times are kept, what a start carries, and what the sender learns when a place ends.

### Modified Capabilities

- `agent-observation`: a message to a place whose agent exited waits for its next session.
- `agent-profile`: Claude Code's notice part over its session inbox, the setting that lets notices in, and no deliver part.
- `agent-programs`: the common profile gives no channel.
- `caller-acts`: a message to a place is recorded at its agent's address and answered at once; an answer goes by the terminal alone.
- `caller-waits`: a stall is told by a notice, and none again once it is read.
- `claude-code-plugin`: the deliver mod goes; the MCP tool `message` takes no `within`; a role's session gets its notice with its draft kept.
- `command-line`: a message takes no bound, `tell` runs as `message` does now, and a message to an address says that its notice was posted.
- `deliveries`: a message's key at a place's agent's address.
- `end-delivery`: a recipient gets one notice for all that waits, posted again while unread and never as an event, and a claim is checked against the last notice.
- `hibernation`: an unconfirmed message holds off a hibernation; a resume's prompt carries what waits.
- `launching`: a launch from a place's agent reports to its address.
- `own-settings`: a profile may pass a key of flume's own where no layer gives one.
- `place-status`: each message's state, at a role's address, at a place and at a place that ended.
- `proposing-stages`: a message that resumes a stage waiting on its round is read and confirmed as any other.
- `role-waking`: what wakes a role, what its prompt carries and when its session gets a notice.
- `seam-contracts`: the agent seam's notice part in place of its deliver part, and the host's document of a recipient's notices.
- `seam-fakes`: the fake agent scripts its channel.
- `stage-runs`: an answer to an agent kept open is handed by its terminal; the inbox gives the key, the names and the command that a report's notice held.
- `terminal-profiles`: a line sent to a recipient's session that the terminal gives no answer to is unknown, no refusal.
- `terminal-readings`: the watched send serves a prompt and an answer.
- `the-gate`: the live walkthrough posts a notice to the pinned Claude Code and reads it back.

## Impact

- `crates/flume-seams`: `agent.rs` (`Part::Notice`, `Agent::post`), `held.rs` (no messages on a start, a place's address, where a recipient came from), `store.rs` (the times of a recipient's notices), `round_trip.rs`.
- `crates/flume-core`: `message.rs`, `batch.rs`, `deliveries.rs`, `ends.rs`, `wait.rs`, `acts.rs`, `hibernate.rs`, `start.rs`, `settle.rs`, `launch.rs`, `wake.rs`, `status.rs`, `answer.rs`.
- `crates/flume`: Claude Code's profile (`mod.rs`, `settings.rs`, `record.rs`, `hook.rs`), the store of the host's documents, `commands`, the stand-in for Claude Code, and the tools and live walkthroughs.
- `crates/flume-fakes` and `crates/flume-conformance`: the fake agent's channel and each scenario of the old path.
- `plugins/claude`: `hooks/flume.ts` holds the place's line alone.
- `site/`: the pages that say how a message reaches an agent.
- No new dependency and no pin moves: Claude Code 2.1.322, the release the tree pins, gives each session an inbox.
