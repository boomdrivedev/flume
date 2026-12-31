# message-delivery Specification

## Purpose
How a message or an end that waits at an address reaches its agent: the address of a place's agent, the one notice that says what waits, the channel it goes through and the terminal's part where there is none, when the notice is posted again, what a session's start carries, and what a sender learns when a place ends.

## Requirements

### Requirement: Each place's agent has an address

The agent of a place SHALL have the address `place/<kind>--<name>/<token>`, the token its launch drew, and the agent of a role's place the role's address alone. A command that an agent of the place runs naming no recipient SHALL act as that address, after `$FLUME_RECIPIENT` and before the terminal's session; so a place it launches reports to it (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: An agent's own inbox

- **WHEN** the engine scenario `messages: an agent's inbox is its place's address` records a message to a begun fix, and an inbox naming no recipient runs with `$FLUME_PLACE` naming the fix
- **THEN** the inbox acts as `place/fix--one/<token>` and gives the message, with the key that confirms it

#### Scenario: A name launched again

- **WHEN** the engine scenario `messages: a place launched again reads none of the first's messages` records a message to a fix, drops the fix and launches it again under the same name
- **THEN** the second fix's address differs from the first's, and its inbox gives no message

#### Scenario: A place an agent launches

- **WHEN** the engine scenario `messages: a place an agent launches reports to it` launches a chore naming no recipient, `$FLUME_PLACE` naming a begun fix, and the chore delivers
- **THEN** the chore's end is owed to the fix's address, and the fix's agent gets a notice of it

### Requirement: A message to a place is recorded at its agent's address

A message to a place, but one that is its stage's answer, SHALL be recorded as one delivery at its agent's address and answered at once with its key and the place's status, whatever the agent does and whether or not one is live. It SHALL be refused, recording nothing, only where the place ended or its agent has no address, as a base place's. It SHALL wait at the address until its agent confirms it (`a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: While the agent works

- **WHEN** the engine scenario `messages: a message is an entry of the log, answered at once` messages "commit lock.rs" to a begun fix whose fake agent works, while a watch keeps the host
- **THEN** the act answers at once with a key `message/place/fix--one/<token>/<token>`, the store of the host holds one delivery under it whose one reader is the fix's address, and nothing is typed or posted by the act

#### Scenario: Between two stages

- **WHEN** the engine scenario `messages: a message with no live agent waits for the next session` messages a place whose code delivered and whose verify waits for room
- **THEN** the message is recorded and waits, and verify's first prompt carries it with its confirm

#### Scenario: A place that ended

- **WHEN** the engine scenario `messages: a message to a place that ended is refused` messages a fix that landed, and then a base place
- **THEN** each is refused, the first naming that the fix's work is over and the second that a base place runs no agent, and the store of the host holds no new delivery

### Requirement: One notice stands for all that waits

A settle that reads a delivery unread at an address, with nothing unread there noticed before, SHALL post one notice for everything unread, however old. A delivery is unread until its recipient confirms it, or an inbox, a wait or a session's start hands it over. While a notice stands over anything unread, what comes SHALL wait for the next one (`a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch`).

#### Scenario: Two messages at once

- **WHEN** the engine scenario `messages: one notice stands for two messages` records two messages to a begun fix whose fake agent gives a channel, and its place settles
- **THEN** the fake agent's log holds one post, which names the first message and that two wait, and each is recorded handed by `notice` at that time

#### Scenario: A message while a notice stands

- **WHEN** the engine scenario `messages: a message while a notice stands raises none` records a third message a minute after that notice, settles, and then the agent's inbox reads all three without confirming and a fourth message comes and the place settles
- **THEN** the settle before the inbox posts nothing and the third message waits; the settle after the fourth posts one notice, naming the fourth alone

#### Scenario: A message past its expiry

- **WHEN** the engine scenario `messages: a message past its expiry is noticed as any other` leaves a noticed message unread by a fix's agent that asks a person past the host's `ends_expire`, a second message comes, and the agent then ends its turn
- **THEN** the next settle posts one notice, which names the expired message and that two wait

### Requirement: A notice with no read after it is posted again

While anything a notice covered is unread, a settle SHALL post one notice again for all that is unread: ten minutes after the last, then after twice as long each time, a day at most. A new delivery SHALL set that wait back to ten minutes. It SHALL post again only to an agent that waits, or that ended a turn since the last notice, and never to one that asks a person (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: Each repeat waits twice as long

- **WHEN** the engine scenario `messages: an unread notice is posted again after twice as long each time` leaves a message unread by an agent that waits, and settles each minute for a week of the fake clock
- **THEN** the posts come at once, then 10, 20, 40, 80, 160, 320, 640 and 1,280 minutes after the one before, and then a day after the one before

#### Scenario: A new message sets the wait back

- **WHEN** the engine scenario `messages: a new message sets the wait back to ten minutes` leaves a message unread by an agent that waits until the wait is 320 minutes, records a second message a minute after the last notice, and a third 30 minutes after a notice whose wait is 80 minutes
- **THEN** the second is noticed ten minutes after that last notice and the waits after it are 10, 20 and 40 minutes, and the third is noticed at the settle that follows it, with ten minutes to the next

#### Scenario: An agent that asks all night

- **WHEN** the engine scenario `messages: an agent that asks a person all night finds one notice` messages a begun fix whose fake agent gives a channel and asks a person, settles each minute for ten hours, a second message coming in the third, and then the person answers and the agent ends its turn
- **THEN** the fake agent's log holds one post through the ten hours, and the next settle posts one more, which says that two wait

#### Scenario: A turn that ended since

- **WHEN** the engine scenario `messages: a long turn takes no second notice until it ends` posts a notice to an agent that works for an hour, and the agent then ends that turn, reads nothing and works again
- **THEN** nothing is posted in the hour, and the first settle after the turn's end posts one notice while the agent works

#### Scenario: A turn that ended, then a question

- **WHEN** the engine scenario `messages: an agent that asks is posted nothing again` posts a notice to an agent that ends a turn, reads nothing, works again and asks a person, and settles for an hour
- **THEN** nothing is posted while it asks, and the first settle that reads the question answered posts one notice

#### Scenario: Read and not confirmed

- **WHEN** the engine scenario `messages: a read message is posted no more` has the agent's inbox read a noticed message without confirming it, settles eleven minutes on, and then a second message comes
- **THEN** nothing is posted for the first, status gives it noticed, read and not confirmed, and the second is noticed at once

### Requirement: The notice is one line that names what waits

A notice SHALL be one line that names the oldest unread delivery, a message by its sender and its first line, an end by its place, its brief's first line and its words, then how many wait, and the `flume inbox --recipient <recipient>` that reads them. A first line SHALL be cut at 60 characters, and each line break and control character in it SHALL become a space (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A message and an end

- **WHEN** the unit test `a_notice_is_one_line_naming_what_waits` writes the notice for `east/ops` of a message from `ops` whose first line holds 80 characters and an escape character, and a fix's code end after it
- **THEN** it is one line, naming `ops`, the first 60 characters with the escape a space, that two wait, and `flume inbox --recipient east/ops`

#### Scenario: An end first

- **WHEN** the same test writes the notice of a fix's code end alone
- **THEN** it names the fix, its brief's first line, `code delivered`, that one waits, and the inbox

### Requirement: The program's channel takes the notice

Where a recipient's place has a live start whose profile builds the notice part, a settle SHALL post the notice through it while the agent works, waits or asks, once its observation is living and its prompt is received, as "No notice goes to an agent that takes an answer or is ending" gives. The terminal SHALL be typed nothing, and each delivery it covers first SHALL be recorded handed by `notice` once the channel took it (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: While the agent works, and while it asks

- **WHEN** the engine scenario `messages: a channel takes the notice while the agent works or asks` messages one begun fix whose fake agent works and another whose fake agent asks, each giving a channel, and settles
- **THEN** each agent's log holds one post, the fake terminal's log holds no send, and the asking agent still asks

#### Scenario: Before the prompt is received

- **WHEN** the engine scenario `messages: no notice before the prompt is received` records a message after a fix's prompt was filled and settles before and after its receipt
- **THEN** nothing is posted before the receipt, and the settle after it posts one notice

### Requirement: No notice goes to an agent that takes an answer or is ending

A settle SHALL post and type no notice to an agent while its place waits on an answer or an answer is being handed to the agent, so a notice is never taken for the answer, nor once the agent's hibernation has begun, since it is ending. What waits SHALL go to it once it has the answer, or to the stage's next session (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: While the stage waits on an answer

- **WHEN** the engine scenario `messages: no notice while the stage waits on an answer` has a message come for `east/planner`, whose run's code ended short needing an answer with its agent kept open, settles, and then a retry answers it and the place settles
- **THEN** nothing is posted before the answer, and the settle after the answer is received posts one notice

#### Scenario: While an answer is handed

- **WHEN** the engine scenario `messages: no notice while an answer is handed to the agent` has a message wait for `east/planner`, whose run's stage ended short needing an answer with its agent kept open and at work, a retry answers it while the agent's channel is not reached, and the place settles while the retry waits to type the answer, the channel reached again, and once more when the answer is received
- **THEN** nothing is posted while the answer is being handed, and the settle after it posts one notice

#### Scenario: Once its hibernation has begun

- **WHEN** the engine scenario `messages: no notice once the agent's hibernation has begun` has a message come for a talk's agent whose hibernation began and which has not ended, the place settles, and the agent then goes quiet and the host settles
- **THEN** nothing is posted to that agent, and the talk's resume by `delivery` carries the message in its prompt

### Requirement: The terminal types the notice where no channel takes it

Where the profile gives no channel, or the channel is not reached, the start's terminal SHALL type the notice only while it reads the agent waiting and nothing reads it asking, in the same settle, and flume's log SHALL say why the channel was not reached. In a conversation's pane nothing SHALL be typed (`a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: A program with no channel

- **WHEN** the engine scenario `messages: a program with no channel is typed the notice once it waits` messages a begun fix whose fake agent gives no channel, and settles while it works, while it asks and once it waits
- **THEN** nothing is typed at the first two, and the third types the one line once, recorded handed by `notice`

#### Scenario: A channel not reached

- **WHEN** the engine scenario `messages: a channel not reached falls back to the terminal` scripts the fake agent's channel to be not reached, saying why, messages its fix while it waits, and settles
- **THEN** one settle asks the channel and types the line, and flume's log holds why it was not reached

### Requirement: What waits for a conversation with no channel reached

What waits for a conversation whose program gives no channel SHALL wait for its next session. Where the channel is not reached, each settle that finds the notice due SHALL try it again, status saying that a waiting message waits on the next settle, and the next session SHALL be given what the channel never took (`a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: A conversation's pane

- **WHEN** the engine scenario `messages: a conversation with no channel is typed nothing` messages a place whose talk's fake agent waits and gives no channel, settles, and then the talk is hibernated by force and the host settles
- **THEN** nothing is typed, status says that the message waits for the next session, and the resumed talk's prompt carries the message

### Requirement: A session's start carries what waits

Each fresh start's prompt SHALL carry, between its kind's template and the way to stop short, each unconfirmed delivery its address is owed, read or not and however old, but a caller's drop's or done's end and what another start has claimed: each with its age and the command that confirms it. Each SHALL be recorded handed by `session-start` once the prompt is received, and none where the start never began (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A session that ended before it confirmed

- **WHEN** the engine scenario `messages: a fresh start carries what no one confirmed` has a code agent's inbox read a message without confirming it, the agent stop, and code be retried
- **THEN** the second start's prompt holds the message with its confirm, and once received status gives it read at the session's start

#### Scenario: A message past its expiry

- **WHEN** the engine scenario `messages: a start carries an expired message and says how old it is` retries code nine days after a message was recorded on a host whose `ends_expire` is a week, unconfirmed
- **THEN** the start's prompt holds the message, that it was recorded 9 days ago, and its confirm

#### Scenario: Nothing waits

- **WHEN** the engine scenario `messages: a start with nothing waiting carries nothing` starts a fix with no message
- **THEN** its prompt is the template and the way to stop short alone

### Requirement: A place that ends tells the sender of an unconfirmed message

Where a place ends with a message at its agent's address unconfirmed, a role's address aside, which outlives the place, a settle SHALL record one message to its sender, from `flume`, naming the place, how it ended, the message's first line and its key, once however many settles read it. A message that names no sender, that flume sent, or whose sender's own place ended SHALL tell no one, and flume's log SHALL say so (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A fix that lands

- **WHEN** the engine scenario `messages: a place that ends tells the sender once` has `ops` message a fix that lands with the message unconfirmed, and the host settles twice
- **THEN** `ops`'s inbox gives one message from `flume` naming the fix, that it landed, and the message's first line and key, and the second settle records none

#### Scenario: A sender that ended

- **WHEN** the engine scenario `messages: a sender whose place ended is told nothing` has a fix's agent message a second fix, and both be dropped with the message unconfirmed
- **THEN** no message is recorded, and flume's log says that the sender's place ended

### Requirement: A message's command has its place settled

Once a message to a place is recorded, `flume message` SHALL ask flume host to settle the place where a watch keeps the host, and answer whether or not flume host takes the ask. Where no watch keeps the host, the act SHALL settle the place itself (`a-place-moves-on-as-soon-as-a-settle-reads-that-it-may`).

#### Scenario: No watch over the host

- **WHEN** the engine scenario `messages: a message with no watch over the host is noticed by its own act` messages a begun fix whose fake agent gives a channel, with no watch over the host
- **THEN** the act's answer gives the message noticed, and the fake agent's log holds one post

#### Scenario: flume host asked

- **WHEN** the end-to-end test `a_message_asks_flume_host_to_settle_its_place` in `crates/flume/tests/end_to_end/commands.rs` runs `flume message` to a place under a caller's watch over the host, a listener of the test's at the socket the command reaches
- **THEN** the listener reads one ask to settle the place, and the command exits 0 with the message's key and the message waiting in the status it gives

### Requirement: A message waits for no settle and for no claim store

Where a watch keeps the host, a message that is not an answer SHALL be recorded and answered with no wait for a settle of its place and with no ask of the claim store, and the place's status in the answer SHALL say that the store was not asked. What the message moves SHALL go on behind it, in a settle of the place (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: A message while the claim store stays silent

- **WHEN** the unit test `a_silent_claim_store_holds_no_message_and_no_other_place` messages a place whose settle the fake claim store holds, and then lets the store answer
- **THEN** the message is answered while the settle is held, and stands once at the place's address

### Requirement: A notice posted again is no hand-over

The first notice that covers a delivery SHALL be its one hand-over by `notice`, an event of the delivery's store. A notice posted again SHALL hand over nothing and be no event of any store. `flume host` SHALL hold in memory alone when a recipient's last notice was posted, how often again, and when its agent last ended a turn since (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`).

#### Scenario: An end unread for a week

- **WHEN** the engine scenario `messages: a repeated notice writes nothing to a drive's store` leaves a fix's code end unread by `ops`, which waits, and settles each minute for a week of the fake clock
- **THEN** the fake store of the fix's drive holds one hand-over of the end to `ops`, status gives the end's last notice with the time of the last post, and once `ops`'s inbox reads the end flume host holds no times of its notices

#### Scenario: Two settles at a repeat

- **WHEN** the engine scenario `messages: two settles post one repeat` has two settles read one repeat due at once
- **THEN** one claims it and posts, and the other posts nothing

#### Scenario: A start of flume host

- **WHEN** the unit test `a_notice_is_due_after_twice_as_long_each_time` reads a noticed delivery with no times held
- **THEN** the next notice is due ten minutes after the hand-over the log holds
