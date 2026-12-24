# Design

## Context

See proposal.md for why. What stands today:

- A message to a role's address is a delivery of flume's store of the host, `Engine::message_address` in `crates/flume-core/src/message.rs`. A message to a place is typed by its terminal while its agent waits, within a bound, or kept as a `MessageHeld` on its start, which the agent's program takes by `flume hook deliver`.
- `hand_batch` (`crates/flume-core/src/batch.rs`) hands a recipient the whole text of all that waits, once. A delivery that anything handed over is never handed again, and `noticed` in `deliveries.rs` records a notice once. Every settle of the host runs `hand_batches(None)` over each recipient something is pending for.
- A role's run's start claims its address's batch under its identity (`claim_for_start`), carries it in its prompt, and records it handed once the prompt is received.
- Claude Code 2.1.322 opens an inbox for each session, a Unix socket that only the session's own system user can write to. It names the socket to its hooks in `CLAUDE_CODE_MESSAGING_SOCKET`. One JSON object on one line is a message: a session at rest starts a turn on it, a working one reads it between two tool calls, and an open question stays open. With no setting it may hold a message for the person's approval; the setting `crossSessionInbound` set to `accept` lets each one in.
- flume runs each agent as its own system user, so a settle can write to that socket.
- The host's own documents, `HostKey` in `crates/flume-seams/src/store.rs`, are written by compare-and-set and never sync.

## Goals / Non-Goals

**Goals:**

- One path for all that waits at an address: the log holds it, a notice points at it, the agent's confirm ends it.
- No transcript read and no hook polled to learn whether a message arrived.
- An unread delivery costs its drive's store one hand-over, however long it stays unread.
- Every install lets flume's notices in, with nothing for a host to set.

**Non-Goals:**

- A channel for another program. Codex's queue and Grok Build's leader come with their own profiles; the common profile gives no channel.
- A channel into a session flume did not start. A standing agent and a plain recipient keep the terminal's `send_to` while they wait, now with the one line.
- A message between hosts: the store of the host never syncs (`a-message-is-a-delivery-of-flumes-store-of-the-host`).
- sluice's own notices.
- An amendment of a unit. It is no message: it never expires, and it belongs to the place. This change builds none of it and leaves both ways free for it: `Agent::post` takes any one line, and the prompt of a start gives what waits as a part of its own, beside which another can stand (`an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session`).
- The end of a place whose script finds nothing left to do, `over/nothing`. It stands, and this change carries it as any other end.

## Decisions

### 1. The removal comes first, and leaves a tree that works

The first commit removes how a program takes words from flume by a hook: `Part::Deliver` and `Agent::deliver`; `Engine::take`, `take_batch`, `takes_itself` and `Answer::Taken`; `hand_by_take`; `flume hook deliver` and `FLUME_DELIVER`; `MessageHeld` and a start's `messages`; the poll in the plugin's module; `--within`, with its MCP field and the bound that the acts take; and their scenarios and tests. An answer to an agent kept open keeps the bound it has, ten minutes, as a constant of the core.

Between this commit and decision 4's, a message to a place's live agent goes by `hand`, as an answer does, and a role's batch by `send_to` while its session waits, so each commit passes its checks. The parts are fourteen until decision 6 adds the notice.

### 2. A place's agent has the address `place/<kind>--<name>/<token>`

`PlaceRecord::address()` joins the word `place`, the place's short name and its token, the eight hex characters its launch drew. A place launched again under the same name draws another token, so it never reads the messages of the one before. The address has three parts, so `is_address`, two words around one slash, never takes it for a role's. Its message keys are `message/<address>/<token>`.

The agent of a role's place has the role's address alone, so what waits for the role is in one inbox. `Engine::address_of(held)` gives the role where there is one and else the place's address, and every step below reads it.

`Engine::recipient` gives this address after `$FLUME_RECIPIENT` and the role, and before the terminal's session, where `$FLUME_PLACE` names a place that stands. So an agent's `flume inbox` reads its own messages, its messages name an address that a reply can go to, and a place it launches reports to it. `Engine::recipients_of` in `launch.rs` takes it in the same order, and status names it as from the launching place, `RecipientsFrom::PlaceAgent`. `flume message` takes the address as a target and acts as it does for that place.

A place with no token, launched by a release before tokens, has no address: a message to it is refused saying to message it once it is launched again. A base place runs no agent, so a message to it is refused saying so. This is the one refusal beside an ended place, and it follows `each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`, which gives an address to an agent.

Alternative: the place's folder as the address. Not taken: a second launch in the folder would read the first's messages.

### 3. Unread, unconfirmed, due

Three readings decide every step, each a function of `deliveries.rs` over `Owing` and, for the last, the times that decision 3a keeps:

- **Unconfirmed**: owed to the recipient, whatever its age. No reading here asks the expiry, which only labels a delivery as expired (`a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown@2b19422319e1`).
- **Unread**: unconfirmed, and handed to the recipient by nothing but notices. An inbox, a wait, a session's start and a hand-over that an earlier release recorded by `message` are reads.
- **Due**: something is unread, and either none of it was noticed, or the wait since the last notice has passed, nothing reads the agent asking a person, and the agent waits now or ended a turn since that notice.

The wait is ten minutes after a notice that covered something new, and twice as long after each one posted again, a day at most: 10, 20, 40, 80, 160, 320, 640 and 1,280 minutes, then a day. A delivery left unread for a week draws about 14 lines. A notice covers everything unread when it is posted.

A new delivery sets the wait back to ten minutes, counted from the last notice. So one that comes within ten minutes of a notice is told when they pass, and one that comes later is told at the next settle that finds the agent at rest. The notice that covers it starts the doubling again. However many come, one line is posted in ten minutes at most, and a new message never waits out a day behind a notice that was lost.

So one notice stands at a time, and what comes while it stands waits for the next one. Once the agent reads its inbox nothing noticed is unread, the count starts again, and the next delivery is noticed at once.

An agent that asks a person is posted nothing again, whatever came and whether or not it ended a turn before it asked, so one line stands until morning. An agent on a long turn gets no second line before the turn ends.

`of_an_over` names the two ends that no notice carries by their keys, `over/dropped` and `over/done`, a caller's own acts. Every other end is told and wakes a role, `over/nothing` among them (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it@fdd3edb4ad56`).

Alternatives:

- One notice for each delivery. Not taken: `a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch` rules one notice for all.
- The ten minutes counted from the new delivery. Not taken: it holds a message back for no reason where the last notice is hours old.

### 3a. The times of the repeats stay on the host

The first notice that covers a delivery is its one hand-over by `notice`, an event of the delivery's store. A notice posted again hands nothing over: it only reminds the agent, and is no event of any store. An end's delivery is in the store of its drive, which syncs, so a repeat recorded there would go to the cloud each time.

`HostKey::Notices { recipient }` names a document of the host, `NoticeTimes { at, again, turn_ended }`: when the last notice was posted, how often it was posted again since one covered something new, and when the agent last ended a turn since. It is written by compare-and-set after each post, and removed by the settle that reads nothing noticed unread, or that finds the address's place ended.

`turn_ended` is set by the settle that the agent's on-quiet hook runs, and by a settle that reads the agent waiting, each only while a notice stands and once for each notice. No timer is added: `settle_host` already runs `hand_batches(None)` at each settle of the watch.

With no document, or one older than the newest hand-over by `notice` of something unread, the last notice is that hand-over, posted again no time. So a lost document costs one early line and no silence.

A settle claims each delivery of a repeat at flume host as it does for a first notice, then reads the store and the document again, and posts only where the notice is still due. So two settles post one. A crash between the post and the write costs one extra line.

This document is no record of a hand-over: it says when flume host repeated itself, and nothing reads from it what a recipient was given (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`, `flume-host-holds-the-claims-of-hand-overs-in-flight`).

Alternatives:

- flume host's memory. Not taken: each restart would begin the repeats at ten minutes again.
- An event of the store of the host. Not taken: it needs a new version of the store's schema for a fact that only the next repeat reads.

### 4. The act writes to the log and answers

`message_answering` keeps its two exceptions. An answer to an agent kept open is typed at its prompt by `hand`, whose command says whether the stage goes on, as a retry's does; the rule that no sender waits for a receipt is about a message that waits in the log. A hibernating stage's answer resumes it.

Any other message is recorded by `record_message` at `address_of` the place, whatever its agent does: working, asking, exited, between two stages, or waiting on an answer with its agent let go, where status names the retry that answers. A hibernating stage is then resumed by `message`. The answer is `Acted` with the place's status, and gains the message's key. Then flume host settles the place, or the act settles where no watch keeps the host, as now. `--within` and its MCP field go.

### 5. The notice

`notice_of(recipient, unread)` in `ends.rs` writes one line:

    flume: 3 wait for east/ops. ops: "the nightly job failed". Read them: flume inbox --recipient east/ops

It names the oldest unread delivery: a message by its sender and its first line, an end by the place, its brief's first line and the end's words. Line breaks and control characters become spaces and the first line is cut at 60 characters, so a sender's words stay one quoted line. The end's words are those of its delivery's message before its key, so a question's `kept open until` and an agent left in its pane stay in the line, and the key and any command are the inbox's to give. `flume inbox` gives each delivery whole, with the command that confirms it, as now.

### 6. The channel is a part of the agent seam

`Part::Notice` makes the parts fifteen, with `Agent::post(folder, agent, line) -> Posted`, one of `Posted` and `NotReached { why }`. The default is not reached, its program giving no channel. A degraded notice part reads as: the terminal types the notice once the agent waits.

`hand_batch` finds the live start of the recipient's place, a role's or a place's address, and posts where the recipient is due and the start is ready: its observation is living, its prompt is received, its hibernation has not begun, no answer is being handed to it and its place waits on no answer, so a notice is never taken for the prompt or the answer and none goes to an agent that is ending. Whether the agent works or asks does not matter to a channel. The deliveries are claimed at flume host first, and those noticed for the first time recorded handed on `Posted`, as a send's are (`flume-host-holds-the-claims-of-hand-overs-in-flight`).

On `NotReached`, flume's log says why, and the same settle falls back: the start's terminal types the line by `send`, only while it reads the agent waiting and nothing says the agent asks, and never where the stage is a conversation, whose pane is a person's. There, with no channel, the message waits for the next session, and status says so. Where a conversation's channel is not reached, each settle tries it again and status says that the message waits on the next settle; where it is never reached, the next session is given the message. The hand-over is recorded on `Sent` and on a send with no answer, since the line may stand in the pane already and typing it at each settle could repeat it again and again on a busy computer, where counting it sent costs ten minutes at the most; a refused send records nothing. A repeat falls back by the same rule. `send` clears what the pane's input holds, as it does before a prompt; that pane is the agent's own.

A role held by a standing agent and a plain recipient get the line by `send_to` while they wait. A send there with no answer counts as sent too, for the same reason: `ToSession` gains `Unknown { why }`, which herdr's profile gives where its prompt got no answer within its bound, and Rex's where the text or its Enter got none. A clearing with no answer typed nothing of the line and stays a refusal.

Alternative: a new seam for channels. Not taken: the channel is a fact of the agent's program, and its address is in that program's own record.

### 7. Claude Code's channel

The profile's `SessionStart` and `UserPromptSubmit` hooks, after the secret check they make now, keep the socket that `CLAUDE_CODE_MESSAGING_SOCKET` names in the start's record, `inbox: {address, at}`, the last report standing. The token beside it is not kept: the release asks for it on Windows alone.

`post` connects to the socket and writes one line, within two seconds in all:

    {"type":"user","message":{"role":"user","content":"<line>"},"from":"flume","priority":"next"}

A write taken whole is `Posted`. No address, no socket, a refusal or the bound passed is `NotReached`. The socket answers nothing, so flume never knows from it that the agent read the line; the agent's `flume inbox` says that.

Each start's `own-settings.json` holds `crossSessionInbound` as `accept` with the agent's resolved keys, and `--settings` always names the file. The key joins the profile's reserved keys, owned by flume's notices, so no layer can hold them back. `a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key@5775c8cd4155` has the profile reserve this one key and flume give it at each start, where no layer gives a key too. Two settings stand over flume's `accept` in the pinned release: its managed policy's, which comes first, and a repository's own, in `.claude/settings.json` or `.claude/settings.local.json`, which may only be stricter. Either may hold or refuse the notice; then it is never read, is posted again as decision 3 gives, and status shows it unread.

The variable's name, the setting's schema and the frame's fields are fragments that the `check-tools` layer finds in the pinned release.

### 8. What a prompt carries

`claim_for_start` serves each start by `address_of` its place, not a role's run alone. A fresh start's prompt carries each unconfirmed delivery at the address, read or not and however old, since the session that read it is gone. A resume's carries what is unread, since its session has the rest: after the question and its answer, after the words of a caller's bare resume, or alone where a message or a delivery resumes it.

Each item says when it was recorded and how long ago, and gives the command that confirms it, so an agent can judge a message of last week for what it is. What waits is a part of its own in the prompt, so the answer above it is never mixed with it. Each is recorded handed by `session-start` once the prompt is received, so it counts as read and no notice follows.

### 9. Hibernation, and waking

No settle hibernates an idle stage, or one that waits on its round, while its live agent's address has an unread delivery or an unconfirmed message, and `flume hibernate` unforced is refused over either, an unread end as an unconfirmed message, naming its key. An agent kept open for its answer is excepted from that refusal: it is told of nothing and takes its answer alone, so it can read and confirm nothing before it ends. A caller's finish of a conversation that proposes is held off by neither, as it is the caller's own act: the stage waits on its round, and what is unread resumes it. A message never lengthens the time that an agent is kept open for an answer, since nothing is posted to that agent. At the end of that time it hibernates where its kind hibernates the stage, and is otherwise let go, and the stage's next session is given the message in its prompt (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice@e83ce2b78f33`).

A hibernating stage that waits on no answer is resumed by a settle that reads something unread at its address, and a role with no run is woken then, whether or not a notice covered it before. The new session's prompt reads it, so this runs once. A delivery that a run read and never confirmed wakes nothing.

### 10. A place that ends

`settle_host` reads each unconfirmed message at a place's address whose place no longer stands live, and records a message to its sender, from `flume`, naming the place, how it ended, the message's first line and key. Its key is `message/<sender>/<token>`, the token the first message's, so it is recorded once however many settles read it. A message with no sender, one from flume, and one from a place that ended too tell no one, and flume's log says so.

The ended place's document is not kept for a message: it goes once its ends are confirmed, and the store keeps the rest (`flumes-store-keeps-each-place-after-its-document-goes`). Status reads such messages from the log: `HostStatus` gains `undelivered`, each unconfirmed message at the address of a place that ended, an expired one marked so, each with the `flume confirm` that ends it, which any caller may run once it has dealt with the message.

### 11. Status

`PendingMessage` gains `state`, `waiting`, `noticed` or `confirmed`, `since`, `noticed_at`, when the last notice was posted, from decision 3a's document or else the log, `read`, when and by what, and `waits`, what a waiting message waits on, the next notice and when it is due among them, worked out at the ask from the held state and the agent's readings. A message read with no notice before it is `noticed`. A place's status gains `messages`, those at its agent's address in the order recorded, the confirmed among them; a role's address keeps its own list. An agent's list of messages goes with the start's.

### Claims this design relies on

Each stands accepted, these three at the version cited:

- `each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice@e83ce2b78f33`
- `a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key@5775c8cd4155`
- `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it@fdd3edb4ad56`

And these: `a-message-reaches-its-agent-or-waits-and-never-answers-its-question`, `a-message-is-a-delivery-of-flumes-store-of-the-host`, `a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown`, `a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch`, `a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares`, `a-launch-carries-its-callers-settings-holds-recipients-and-mark`, `flume-host-holds-the-claims-of-hand-overs-in-flight`, `a-hosts-own-bookkeeping-stays-apart-from-every-drive`, `flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`, `a-settle-reads-only-the-places-where-something-is-pending`, `a-place-moves-on-as-soon-as-a-settle-reads-that-it-may`, `a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume`, `a-resume-goes-on-with-the-hibernating-stages-own-session`, `flumes-store-keeps-each-place-after-its-document-goes`, `flume-runs-every-program-its-terminal-can-start-under-a-profile`, `code-outside-a-profile-names-no-tool`, `an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment`, `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`, `status-gives-each-fact-of-each-place-with-where-it-came-from`, `no-terminal-settles-a-place` and `a-fake-is-proved-by-its-seams-suite-alone`.

## Risks / Trade-offs

- [Claude Code's docs give the inbox and not the full form of a post, so a release may change it] → The live walkthrough posts one notice to the pinned release and reads it back, and a `check-tools` test finds each fragment the post rests on, so a moved pin that breaks it fails.
- [A session holds or drops the notice, and the socket says nothing] → It stays unread, is posted again, and status says when the last was.
- [A message that comes while the agent asks a person, or in a long turn after a notice, waits until the question or the turn ends] → The standing line already names the inbox that gives it, and status says what the message waits on.
- [An agent never reads its inbox] → About 14 lines in the first week and one a day after, and one event for each delivery.
- [A place's agent launches a place and ends before it does] → The launched place's ends stay owed to an address no agent reads, as they did to a session that was gone. Status gives them, and `flume confirm --recipient <address>` ends them.
- [An address with a long unconfirmed backlog makes a long first prompt] → Each item says its age and its confirm, and one confirm of the last ends them all.
- [A conversation whose program gives no channel gets no notice, and its unread message holds off its hibernation] → Status says that the message waits for the next session, and `flume hibernate --force` begins one.
- [In a place whose kind runs sessions side by side, one session that waits on its answer holds back the notices of the others and lifts the refusal of a hibernate for them, and a second fresh start does not carry what the first has claimed] → No message is lost, since each waits in the log until it is confirmed; a later change takes this limit up.
- [A sender's words sit in a line another agent reads] → They are quoted, cut and stripped of control characters, and Claude Code marks the line as from another session.
- [An agent started before this change reported no inbox] → Its next prompt's hook keeps none, since it runs the plugin of its start; the terminal types its notice, and its next start has the channel.

## Migration Plan

No event of flume's stores changes: a first notice is a hand-over that weir's events already hold. The host gains one kind of document, which an earlier release never reads. A start's `messages` in a document written before is read past and dropped at the next write; such a message lived only while its sender's command waited.

An end that an earlier release handed by `notice` and no one confirmed is unread now, so its recipient gets one line for all of them at the first settle.

Rolling back leaves the deliveries in the log, and an earlier release reads each as handed. It cannot read a place whose recipients came from the launching place, `place-agent`, so such a place ends before a host goes back.
