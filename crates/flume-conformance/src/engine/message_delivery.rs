//! How a message or an end that waits at an address reaches its agent
//! (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice,
//! a-message-reaches-its-agent-or-waits-and-never-answers-its-question):
//! the address of a place's agent, the one line that says what waits, the
//! program's channel it goes through and the terminal's part where there is
//! none, when it is posted again, what a session's start carries, what an
//! unconfirmed message holds off, and what a sender learns once a place
//! ends.

use super::hibernation;
use super::messages::{from, keyed_for, messages};
use super::open_sessions::{code, stops_short, QUESTION};
use super::role_waking::{asks, configure, fix_for, planner_id, planner_run, runs};
use super::settling::deliver_fix;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{
    way_to_stop_short, Answer, MessageState, MessageWaits, MessageWaitsUntil, PendingMessage,
    Retry, UndeliveredMessage,
};
use flume_fakes::Plan;
use flume_seams::*;
use std::sync::{Arc, Mutex};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "messages: a message is an entry of the log, answered at once",
            cites: &["53", "54"],
            run: an_entry_of_the_log,
        },
        Scenario {
            name: "messages: a message to a place that ended is refused",
            cites: &["53"],
            run: to_a_place_that_ended,
        },
        Scenario {
            name: "messages: an agent's inbox is its place's address",
            cites: &["43", "53"],
            run: an_agents_own_inbox,
        },
        Scenario {
            name: "messages: a place launched again reads none of the first's messages",
            cites: &["43", "53"],
            run: a_name_launched_again,
        },
        Scenario {
            name: "caller acts: A message into a question, then into work: each is recorded at once and nothing is typed, the question still standing and the stage unchanged",
            cites: &["53", "54"],
            run: into_a_question_then_into_work,
        },
        Scenario {
            name: "caller acts: A message once the agent is let go: it is recorded and waits, the stage still waiting on its answer, and the fresh agent a retry's answer starts is given it",
            cites: &["42", "53"],
            run: once_the_agent_is_let_go,
        },
        Scenario {
            name: "caller acts: A message naming a role's place: it is a delivery at the role's address, the place having none of its own",
            cites: &["53", "214"],
            run: naming_a_roles_place,
        },
        Scenario {
            name: "caller acts: A reply to a place's agent: the address an inbox names as the sender is messaged as its place is, and that address under another token is held by no place",
            cites: &["53"],
            run: a_reply_to_a_places_agent,
        },
        Scenario {
            name: "messages: a place an agent launches reports to it",
            cites: &["43", "54"],
            run: a_place_an_agent_launches,
        },
        Scenario {
            name: "messages: one notice stands for two messages",
            cites: &["43", "54"],
            run: one_notice_for_two,
        },
        Scenario {
            name: "messages: a channel takes the notice while the agent works or asks",
            cites: &["43", "54"],
            run: while_the_agent_works_or_asks,
        },
        Scenario {
            name: "messages: no notice before the prompt is received",
            cites: &["37", "38", "54"],
            run: before_the_prompt_is_received,
        },
        Scenario {
            name: "messages: no notice while the stage waits on an answer",
            cites: &["42", "54"],
            run: while_the_stage_waits_on_an_answer,
        },
        Scenario {
            name: "messages: no notice while an answer is handed to the agent",
            cites: &["42", "54"],
            run: while_an_answer_is_handed,
        },
        Scenario {
            name: "messages: no notice once the agent's hibernation has begun",
            cites: &["54", "212"],
            run: once_its_hibernation_has_begun,
        },
        Scenario {
            name: "messages: a program with no channel is typed the notice once it waits",
            cites: &["43", "54", "95"],
            run: a_program_with_no_channel,
        },
        Scenario {
            name: "messages: a channel not reached falls back to the terminal",
            cites: &["43", "54"],
            run: a_channel_not_reached,
        },
        Scenario {
            name: "end delivery: A send with no answer: a notice typed into a fix's agent whose terminal gives no answer is handed over once and the message noticed, the next settle typing nothing and the one after ten minutes unread typing the line again with no second hand-over",
            cites: &["43", "54"],
            run: a_send_with_no_answer,
        },
        Scenario {
            name: "end delivery: A send the start's terminal refused: no hand-over is recorded and no claim left, the message still waiting, and the next settle types the line and records its one hand-over",
            cites: &["43", "54"],
            run: a_send_refused,
        },
        Scenario {
            name: "messages: a message with no watch over the host is noticed by its own act",
            cites: &["53", "54"],
            run: with_no_watch_over_the_host,
        },
        Scenario {
            name: "messages: a message while a notice stands raises none",
            cites: &["43", "54"],
            run: while_a_notice_stands,
        },
        Scenario {
            name: "messages: a message past its expiry is noticed as any other",
            cites: &["43", "54"],
            run: past_its_expiry,
        },
        Scenario {
            name: "messages: an unread notice is posted again after twice as long each time",
            cites: &["43", "54"],
            run: twice_as_long_each_time,
        },
        Scenario {
            name: "messages: a new message sets the wait back to ten minutes",
            cites: &["43", "54"],
            run: a_new_message_sets_the_wait_back,
        },
        Scenario {
            name: "messages: an agent that asks a person all night finds one notice",
            cites: &["43", "54"],
            run: an_agent_that_asks_all_night,
        },
        Scenario {
            name: "messages: an agent that asks is posted nothing again",
            cites: &["43", "54"],
            run: a_turn_that_ended_then_a_question,
        },
        Scenario {
            name: "messages: a long turn takes no second notice until it ends",
            cites: &["43", "54"],
            run: a_long_turn,
        },
        Scenario {
            name: "messages: a read message is posted no more",
            cites: &["43", "54"],
            run: read_and_not_confirmed,
        },
        Scenario {
            name: "messages: a repeated notice writes nothing to a drive's store",
            cites: &["43", "54"],
            run: a_repeat_is_no_event,
        },
        Scenario {
            name: "messages: two settles post one repeat",
            cites: &["43", "75"],
            run: two_settles_at_a_repeat,
        },
        Scenario {
            name: "end delivery: A repeat already posted: a settle that read a repeat due to ops and claims it once another settle posted it and let its claims go reads the notices' times again, sends nothing and lets its claims go",
            cites: &["43", "75"],
            run: a_repeat_already_posted,
        },
        Scenario {
            name: "messages: a message with no live agent waits for the next session",
            cites: &["28", "53"],
            run: with_no_live_agent,
        },
        Scenario {
            name: "messages: a fresh start carries what no one confirmed",
            cites: &["28", "43"],
            run: a_fresh_start_carries_what_was_read,
        },
        Scenario {
            name: "messages: a start carries an expired message and says how old it is",
            cites: &["28", "43"],
            run: a_start_carries_an_expired_message,
        },
        Scenario {
            name: "end delivery: A claim of a session that is over: a message whose notice's claim is left sending is noticed by no settle while its session lives, and the place's next start lets go of the claim, its prompt carrying the message, recorded handed once by session-start",
            cites: &["28", "43", "75"],
            run: a_claim_of_a_session_that_is_over,
        },
        Scenario {
            name: "messages: a start with nothing waiting carries nothing",
            cites: &["28"],
            run: nothing_waits,
        },
        Scenario {
            name: "messages: a conversation with no channel is typed nothing",
            cites: &["54"],
            run: a_conversations_pane,
        },
        Scenario {
            name: "hibernation: Asking, own work, a message: an unconfirmed message at its agent's address holds off talk's hibernation, read or not, until it is confirmed and talk has been quiet its hibernate time again",
            cites: &["S126", "53"],
            run: an_unconfirmed_message_holds_off,
        },
        Scenario {
            name: "hibernation: A message unconfirmed: a caller's unforced hibernate of a quiet talk agent with a message noticed and not confirmed is refused naming the message's key, and nothing changes",
            cites: &["53"],
            run: a_message_unconfirmed,
        },
        Scenario {
            name: "hibernation: Kept open for an answer: a message that comes while code's agent is kept open lengthens nothing, the settle at the end of the time hibernating it, the message waiting on the stage's answer",
            cites: &["42", "53"],
            run: kept_open_for_an_answer,
        },
        Scenario {
            name: "hibernation: A message unconfirmed while the agent is kept open: a caller's unforced hibernate of code's quiet agent kept open for its answer goes ahead over a message unconfirmed, which waits until the answer resumes code's session, whose prompt holds the question, the answer and then the message",
            cites: &["42", "212", "213"],
            run: hibernated_over_a_message_while_kept_open,
        },
        Scenario {
            name: "hibernation: A hibernated agent waiting on its answer: east/ops' talk ended short needing an answer and hibernated at the end of its keep-open time is resumed by no message for east/ops, which waits until the answer resumes the talk, whose prompt holds the question, the answer and then the message",
            cites: &["42", "214"],
            run: hibernation::a_hibernated_agent_waiting_on_its_answer,
        },
        Scenario {
            name: "hibernation: A batch the terminal could not hand: east/ops' talk, whose channel is not reached, is hibernated by no settle past its hibernate time while a message waits there, however old, and is once its inbox confirmed the message and it was quiet its time again",
            cites: &["214"],
            run: hibernation::a_batch_the_terminal_could_not_hand,
        },
        Scenario {
            name: "role waking: A run that only had a notice: a planner run posted a notice of a stop-short and dropped before it read its inbox is followed, at the host's next settle, by one run whose first prompt carries the stop-short",
            cites: &["214", "43"],
            run: a_run_that_only_had_a_notice,
        },
        Scenario {
            name: "messages: a place that ends tells the sender once",
            cites: &["43", "53"],
            run: a_place_that_ends,
        },
        Scenario {
            name: "messages: a sender whose place ended is told nothing",
            cites: &["43", "53"],
            run: a_sender_that_ended,
        },
        Scenario {
            name: "place status: status gives each message at a place's address",
            cites: &["53"],
            run: status_gives_each_message,
        },
        Scenario {
            name: "place status: status gives a message left at a place that ended",
            cites: &["53"],
            run: status_gives_what_is_undelivered,
        },
    ]
}

/// A minute of the fake clock.
const MINUTE: Seconds = 60;

/// A world a caller keeps watch over, so each act settles nothing itself,
/// whose agents' program gives a channel.
fn watched_with_a_channel() -> World {
    let world = World::new();
    world.keep_watch();
    world.agent.give_channel();
    world
}

/// The message under `key` as the place's status gives it.
fn message_of(world: &World, id: &PlaceId, key: &str) -> Result<PendingMessage, String> {
    world
        .status(id)?
        .messages
        .into_iter()
        .find(|message| message.key == key)
        .ok_or_else(|| format!("status gives no message {key}"))
}

/// A message `words` from `by` recorded at `address` with no act around it;
/// its key.
fn recorded(world: &World, address: &str, by: &str, words: &str) -> Result<String, String> {
    let key = flume_core::message::message_key(address, "0a1b2c3d");
    let message = flume_core::message::stored_words(Some(by), words);
    world.record(HOST_STORE, &key, &message, &[address])?;
    Ok(key)
}

/// The agent reads `state`, asking a person where that is what it does.
fn does(world: &World, agent: &Identity, state: AgentState) {
    world.terminal.set_state(agent, state);
    let asks = match state {
        AgentState::Asking => Reading::Yes,
        _ => Reading::No,
    };
    world.agent.set_asking(agent, asks);
}

/// Settles the place each minute for `minutes` from the minute `from`, and
/// gives each minute at which its agent was posted a notice; `then` runs
/// at each minute before its settle.
fn posts_over(
    world: &World,
    id: &PlaceId,
    agent: &Identity,
    minutes: std::ops::RangeInclusive<u64>,
    mut then: impl FnMut(u64) -> Outcome,
) -> Result<Vec<u64>, String> {
    let mut at = vec![];
    let mut posted = world.agent.posted(agent).len();
    for minute in minutes {
        world.host.advance(MINUTE);
        then(minute)?;
        world.settle(id);
        let now = world.agent.posted(agent).len();
        if now > posted {
            at.push(minute);
        }
        ensure!(now <= posted + 1, "two notices posted by one settle");
        posted = now;
    }
    Ok(at)
}

/// The waits between the minutes `at`, the first counted from minute 0.
fn between(at: &[u64]) -> Vec<u64> {
    at.iter()
        .scan(0, |last, at| {
            let wait = at - *last;
            *last = *at;
            Some(wait)
        })
        .collect()
}

/// The prompt the place's stage `stage` holds.
fn prompt_of(world: &World, id: &PlaceId, stage: &str) -> Result<String, String> {
    Ok(hibernation::start_now(world, id, stage)?.prompt.text)
}

fn an_entry_of_the_log(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let id = fix_for(&world, "one", &["ops"])?;
    let agent = code("one", 1);
    does(&world, &agent, AgentState::Working);
    let sends = world.terminal.log.count("send");
    let key = world.message(&id, "ops", "commit lock.rs")?;
    let address = world.address(&id)?;
    ensure!(
        address.starts_with("place/fix--one/") && keyed_for(&key, &address),
        "the message's key {key} at {address}"
    );
    let recorded = messages(&world)?;
    ensure_eq!(
        recorded
            .iter()
            .map(|message| (message.key.clone(), message.readers.clone()))
            .collect::<Vec<_>>(),
        vec![(key.clone(), vec![address])],
        "the messages of the store of the host"
    );
    ensure_eq!(
        (
            world.terminal.log.count("send"),
            world.agent.posted(&agent).len()
        ),
        (sends, 0),
        "the sends and the posts of the act"
    );
    let message = message_of(&world, &id, &key)?;
    ensure_eq!(
        (message.state, message.waits),
        (MessageState::Waiting, Some(MessageWaits::NextSettle)),
        "the message's state"
    );
    Ok(())
}

fn to_a_place_that_ended(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_for(&world, "one", &["ops"])?;
    deliver_fix(&world, &id);
    for _ in 0..3 {
        world.settle(&id);
    }
    let landed = refused(
        &world
            .engine()
            .message_answering(&id, "too late", &from(Some("ops"))),
    )?;
    ensure!(
        landed.contains("over") && landed.contains("nothing was recorded"),
        "a message to a landed fix: {landed}"
    );
    let base = super::base_places::spring(&world)?;
    let none = refused(
        &world
            .engine()
            .message_answering(&base, "hello", &from(Some("ops"))),
    )?;
    ensure!(
        none.contains("runs no agent"),
        "a message to a base place: {none}"
    );
    ensure_eq!(messages(&world)?.len(), 0, "the messages recorded");
    Ok(())
}

fn an_agents_own_inbox(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let id = fix_for(&world, "one", &["ops"])?;
    let key = world.message(&id, "ops", "commit lock.rs")?;
    world.host.set_recipient(None);
    let me = world.engine().recipient(Some(&id))?;
    let address = world.address(&id)?;
    ensure_eq!(me.as_ref(), Some(&address), "whom the inbox acts as");
    match world.engine().inbox(&address, None, false) {
        Answer::Inbox { messages, .. } => ensure_eq!(
            messages
                .iter()
                .map(|message| (
                    message.key.as_str(),
                    message.from.as_deref(),
                    message.words.as_str()
                ))
                .collect::<Vec<_>>(),
            vec![(key.as_str(), Some("ops"), "commit lock.rs")],
            "the messages the inbox gave"
        ),
        other => return Err(format!("the inbox answered {other:?}")),
    }
    Ok(())
}

fn a_name_launched_again(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let id = fix_for(&world, "one", &["ops"])?;
    let first = world.address(&id)?;
    world.message(&id, "ops", "commit lock.rs")?;
    let dropped = world.engine().drop_place(&id, true);
    ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    world.confirm_every("ops");
    world.settle(&id);
    let again = fix_for(&world, "one", &["ops"])?;
    let second = world.address(&again)?;
    ensure!(first != second, "both launches' address is {first}");
    ensure!(
        !prompt_of(&world, &again, "code")?.contains("commit lock.rs"),
        "the second fix's prompt carries the first's message"
    );
    match world.engine().inbox(&second, None, false) {
        Answer::Inbox { messages, .. } => ensure_eq!(messages.len(), 0, "the second's messages"),
        other => return Err(format!("the inbox answered {other:?}")),
    }
    Ok(())
}

fn into_a_question_then_into_work(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_for(&world, "one", &["ops"])?;
    let agent = code("one", 1);
    does(&world, &agent, AgentState::Asking);
    let before = world.stage_state(&id, "code");
    let first = world.message(&id, "ops", "the first")?;
    does(&world, &agent, AgentState::Working);
    let second = world.message(&id, "ops", "the second")?;
    ensure_eq!(
        messages(&world)?
            .into_iter()
            .map(|message| message.key)
            .collect::<Vec<_>>(),
        vec![first, second],
        "the messages recorded"
    );
    ensure_eq!(world.typed(&agent), Vec::<String>::new(), "what was typed");
    ensure_eq!(world.stage_state(&id, "code"), before, "code");
    Ok(())
}

fn once_the_agent_is_let_go(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = super::open_sessions::asking(&world, "one")?;
    world.host.advance(60 * MINUTE);
    world.settle(&id);
    let key = world.message(&id, "ops", "use notes.md")?;
    let status = world.status(&id)?;
    ensure_eq!(
        status.waiting_on.map(|waiting| (waiting.act, waiting.why)),
        Some((Act::Retry, Waits::Answer)),
        "what the place waits on"
    );
    ensure_eq!(
        message_of(&world, &id, &key)?.waits,
        Some(MessageWaits::Answer),
        "what the message waits on"
    );
    let retried = world.engine().retry(
        &id,
        Retry::Stage("code".into()),
        Some("the parser".into()),
        false,
    );
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    let prompt = prompt_of(&world, &id, "code")?;
    ensure!(
        prompt.contains("the parser") && prompt.contains("use notes.md") && prompt.contains(&key),
        "the fresh agent's prompt: {prompt}"
    );
    Ok(())
}

/// The run of `east/planner`, woken and begun.
fn planner_begun(world: &World) -> Result<PlaceId, String> {
    configure(
        world,
        "Read what is pending for you.",
        planner_run(None, None),
    );
    let woken = world.engine().wake("east/planner");
    ensure!(woken.refusal().is_none(), "the wake: {woken:?}");
    world.settle(&planner_id());
    ensure_eq!(
        world.stage_state(&planner_id(), "plan"),
        Some(StageState::Begun),
        "the run's plan"
    );
    Ok(planner_id())
}

fn naming_a_roles_place(_: &()) -> Outcome {
    let world = World::new();
    let run = planner_begun(&world)?;
    let agent = World::identity("turn", "east-planner", "plan", 1);
    does(&world, &agent, AgentState::Working);
    let key = world.message(&run, "ops", "look at the queue")?;
    ensure!(keyed_for(&key, "east/planner"), "the message's key {key}");
    ensure_eq!(world.address(&run)?, "east/planner", "the run's address");
    Ok(())
}

fn a_reply_to_a_places_agent(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let one = fix_for(&world, "one", &["ops"])?;
    let two = fix_for(&world, "two", &["ops"])?;
    let sender = world.address(&two)?;
    world.message(&one, &sender, "which file?")?;
    let named = match world.engine().inbox(&world.address(&one)?, None, false) {
        Answer::Inbox { messages, .. } => messages.into_iter().find_map(|message| message.from),
        other => return Err(format!("the inbox answered {other:?}")),
    }
    .ok_or("the inbox names no sender")?;
    let by = from(Some(&world.address(&one)?));
    match world.engine().message_agent(&named, "lock.rs", &by) {
        Answer::Acted {
            place,
            key: Some(key),
            ..
        } => {
            ensure_eq!(place, two, "the place messaged");
            ensure!(keyed_for(&key, &sender), "the reply's key {key}");
        }
        other => return Err(format!("the reply answered {other:?}")),
    }
    let gone = refused(
        &world
            .engine()
            .message_agent("place/fix--two/00000000", "lock.rs", &by),
    )?;
    ensure!(
        gone.contains("no place") && gone.contains("place/fix--two/00000000"),
        "a message to another token: {gone}"
    );
    ensure_eq!(messages(&world)?.len(), 2, "the messages recorded");
    Ok(())
}

fn a_place_an_agent_launches(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let one = fix_for(&world, "one", &["ops"])?;
    let address = world.address(&one)?;
    world.host.set_recipient(None);
    world.terminal.set_session(Some("work"));
    let mut chore = launch("chore", "two", Some("sweep"));
    chore.from_place = Some(one.clone());
    launched(&world.engine().launch(&chore))?;
    let two = World::id("chore", "two");
    let status = world.status(&two)?;
    ensure_eq!(
        status.recipients,
        vec![address.clone()],
        "the chore's recipients"
    );
    ensure!(
        matches!(status.recipients_from, Some(RecipientsFrom::PlaceAgent)),
        "where they came from: {:?}",
        status.recipients_from
    );
    world.settle(&two);
    world.queue.plan_submits(vec![Plan::Hold]);
    world.commit("chore/two", &["sweep.rs"]);
    world.settle(&two);
    let key = world
        .deliveries()
        .into_iter()
        .find_map(|event| match event {
            weir_delivery::Event::Delivery(delivery)
                if delivery.key().as_str().starts_with("chore--two/") =>
            {
                Some(delivery.key().to_string())
            }
            _ => None,
        })
        .ok_or("no end of the chore was recorded")?;
    ensure_eq!(
        world.agent.posted(&code("one", 1)),
        vec![world.notice(&address, &[&key])?],
        "the notices the fix's agent was posted"
    );
    Ok(())
}

fn one_notice_for_two(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let id = fix_for(&world, "one", &["ops"])?;
    let address = world.address(&id)?;
    let first = world.message(&id, "ops", "the first")?;
    let second = recorded(&world, &address, "planner", "the second")?;
    world.settle(&id);
    let posted = world.agent.posted(&code("one", 1));
    ensure_eq!(
        posted,
        vec![world.notice(&address, &[&first, &second])?],
        "the notices posted"
    );
    ensure!(
        posted[0].contains("the first") && posted[0].contains("2 wait"),
        "the notice: {}",
        posted[0]
    );
    for key in [&first, &second] {
        ensure_eq!(
            world.handovers(key),
            vec![(address.clone(), DeliveredBy::Notice)],
            format!("the hand-overs of {key}")
        );
    }
    Ok(())
}

fn while_the_agent_works_or_asks(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    for (name, state) in [("one", AgentState::Working), ("two", AgentState::Asking)] {
        let id = fix_for(&world, name, &["ops"])?;
        does(&world, &code(name, 1), state);
        world.message(&id, "ops", "commit lock.rs")?;
        let sends = world.terminal.log.count("send");
        world.settle(&id);
        ensure_eq!(
            (
                world.agent.posted(&code(name, 1)).len(),
                world.terminal.log.count("send") - sends
            ),
            (1, 0),
            format!("the posts to {name} and the terminal's sends")
        );
        let agent = world.status(&id)?.agent.ok_or("no agent")?;
        ensure_eq!(agent.state, state, format!("what {name}'s agent does"));
    }
    Ok(())
}

fn before_the_prompt_is_received(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let agent = code("one", 1);
    world.agent.set_started(&agent, Reading::No);
    launched(&world.engine().launch(&launch("fix", "one", Some("x"))))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    let key = world.message(&id, "ops", "commit lock.rs")?;
    world.settle(&id);
    ensure_eq!(world.agent.posted(&agent).len(), 0, "posts before");
    ensure_eq!(
        message_of(&world, &id, &key)?.waits,
        Some(MessageWaits::Prompt),
        "what the message waits on"
    );
    world.agent.set_started(&agent, Reading::Yes);
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(world.agent.posted(&agent).len(), 1, "posts after");
    Ok(())
}

fn while_the_stage_waits_on_an_answer(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let run = planner_begun(&world)?;
    let agent = World::identity("turn", "east-planner", "plan", 1);
    stops_short(
        &world,
        &run,
        0,
        &agent,
        "Which queue?",
        StopKind::NeedsAnswer,
    )?;
    world.settle(&run);
    let answered =
        world
            .engine()
            .message_address("east/planner", "a note", &from(Some("operator")));
    let key = match answered {
        Answer::Messaged { key, .. } => key,
        other => return Err(format!("the message answered {other:?}")),
    };
    world.settle(&run);
    ensure_eq!(
        (
            world.agent.posted(&agent).len(),
            world.typed(&agent).len(),
            world.handovers(&key)
        ),
        (0, 0, vec![]),
        "the posts, the lines typed and the hand-overs before the answer"
    );
    let retried = world.engine().retry(
        &run,
        Retry::Stage("plan".into()),
        Some("the main queue".into()),
        false,
    );
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    world.settle(&run);
    ensure_eq!(
        world.agent.posted(&agent),
        vec![
            "The question: Which queue?\n\nThe answer: the main queue".to_string(),
            world.notice("east/planner", &[&key])?,
        ],
        "the answer, then the notices once answered"
    );
    Ok(())
}

fn while_an_answer_is_handed(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let run = planner_begun(&world)?;
    let agent = World::identity("turn", "east-planner", "plan", 1);
    stops_short(
        &world,
        &run,
        0,
        &agent,
        "Which queue?",
        StopKind::NeedsAnswer,
    )?;
    world.settle(&run);
    // The agent works as the answer comes, and its channel is not reached, so
    // the act waits to type with the start marked; the message and a settle
    // come meanwhile, once the channel would take a notice again.
    does(&world, &agent, AgentState::Working);
    world
        .agent
        .channel_not_reached(&agent, Some("its socket is gone"));
    let key = recorded(&world, "east/planner", "operator", "a note")?;
    let met = Arc::new(Mutex::new(None));
    let seen = met.clone();
    let (engine, store) = (world.engine(), world.store.clone());
    let (terminal, posts) = (world.terminal.clone(), world.agent.clone());
    let (place, who) = (run.clone(), agent.clone());
    world.host.at_next_sleep(move || {
        posts.channel_not_reached(&who, None);
        drop(engine.settle(Some(&place)));
        let marked = store.held(&place).is_some_and(|held| {
            held.stages
                .iter()
                .filter_map(|stage| stage.start.as_ref())
                .any(|start| start.handing.is_some())
        });
        *seen.lock().expect("what the settle met") = Some((marked, posts.posted(&who).len()));
        terminal.set_state(&who, AgentState::Waiting);
    });
    let retried = world.engine().retry(
        &run,
        Retry::Stage("plan".into()),
        Some("the main queue".into()),
        false,
    );
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    ensure_eq!(
        met.lock().expect("what the settle met").take(),
        Some((true, 0)),
        "the start marked handing, and the posts of the settle meanwhile"
    );
    world.settle(&run);
    ensure_eq!(
        world.agent.posted(&agent),
        vec![world.notice("east/planner", &[&key])?],
        "the notices once the answer was handed"
    );
    Ok(())
}

fn once_its_hibernation_has_begun(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let talk = hibernation::talk_of("one", 1);
    world.agent.set_session(&talk, "s-1");
    world.agent.carry_to(
        flume_fakes::FakeAgent::LOGIN,
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    let id = hibernation::research(&world, "one")?;
    // The hibernation is left begun, as by a command stopped before it
    // ended the agent.
    let read = world.store.versioned(&id).ok_or("no place")?;
    let mut held = read.state;
    let start = held
        .stages
        .iter_mut()
        .find_map(|stage| stage.start.as_mut())
        .ok_or("talk holds no start")?;
    start.hibernated = Some(HibernationHeld {
        since: world.host.now(),
        why: HibernatedBy::Caller,
        account: None,
    });
    ensure!(
        matches!(
            world.store.write(&id, Some(read.version), Some(&held)),
            Written::Written { .. }
        ),
        "the hibernation begun was not written"
    );
    let key = recorded(&world, &world.address(&id)?, "ops", "commit lock.rs")?;
    // Working, the agent is ended by no settle, so its hibernation stays
    // begun while the message waits.
    does(&world, &talk, AgentState::Working);
    world.settle(&id);
    ensure_eq!(
        (world.agent.posted(&talk).len(), world.handovers(&key)),
        (0, vec![]),
        "the posts and the hand-overs once the hibernation began"
    );
    does(&world, &talk, AgentState::Waiting);
    world.engine().settle(None);
    world.engine().settle(None);
    let start = hibernation::start_now(&world, &id, "talk")?;
    ensure_eq!(
        start.resumes.last().map(|resume| resume.by),
        Some(ResumedBy::Delivery),
        "what resumed talk"
    );
    let item = world.carried(&key, &world.address(&id)?)?;
    ensure!(
        start.prompt.text.contains(&item),
        "the resumed talk's prompt: {}",
        start.prompt.text
    );
    ensure_eq!(world.agent.posted(&talk).len(), 0, "the posts to the first");
    Ok(())
}

fn a_program_with_no_channel(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let id = fix_for(&world, "one", &["ops"])?;
    let agent = code("one", 1);
    let key = world.message(&id, "ops", "commit lock.rs")?;
    for (state, waits) in [
        (AgentState::Working, MessageWaits::Work),
        (AgentState::Asking, MessageWaits::Question),
    ] {
        does(&world, &agent, state);
        world.settle(&id);
        ensure_eq!(world.typed(&agent).len(), 0, format!("typed at {state:?}"));
        ensure_eq!(
            message_of(&world, &id, &key)?.waits,
            Some(waits),
            format!("what the message waits on at {state:?}")
        );
    }
    does(&world, &agent, AgentState::Waiting);
    world.settle(&id);
    world.settle(&id);
    let address = world.address(&id)?;
    ensure_eq!(
        world.typed(&agent),
        vec![world.notice(&address, &[&key])?],
        "the lines typed"
    );
    ensure_eq!(
        world.handovers(&key),
        vec![(address, DeliveredBy::Notice)],
        "the hand-overs"
    );
    Ok(())
}

fn a_channel_not_reached(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let id = fix_for(&world, "one", &["ops"])?;
    let agent = code("one", 1);
    world
        .agent
        .channel_not_reached(&agent, Some("no socket is there"));
    let key = world.message(&id, "ops", "commit lock.rs")?;
    world.settle(&id);
    let address = world.address(&id)?;
    ensure_eq!(
        (world.agent.posted(&agent).len(), world.typed(&agent)),
        (0, vec![world.notice(&address, &[&key])?]),
        "the posts taken and the lines typed"
    );
    ensure!(
        world
            .host
            .logged
            .calls()
            .iter()
            .any(|line| line.contains("no socket is there")),
        "flume's log says not why the channel was not reached"
    );
    Ok(())
}

fn a_send_with_no_answer(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let id = fix_for(&world, "one", &["ops"])?;
    let agent = code("one", 1);
    let address = world.address(&id)?;
    let key = world.message(&id, "ops", "commit lock.rs")?;
    let line = world.notice(&address, &[&key])?;
    let handed = vec![(address, DeliveredBy::Notice)];
    world.terminal.answer_sends(Some(Sent::Unknown {
        why: "no answer within its bound".into(),
    }));
    world.settle(&id);
    world.terminal.answer_sends(None);
    let noticed = world.host.now();
    ensure_eq!(world.typed(&agent), vec![line.clone()], "the line typed");
    ensure_eq!(world.handovers(&key), handed, "the hand-overs");
    let message = message_of(&world, &id, &key)?;
    ensure_eq!(
        (message.state, message.noticed_at),
        (MessageState::Noticed, Some(noticed)),
        "the message once its send had no answer"
    );
    world.host.advance(MINUTE);
    world.settle(&id);
    ensure_eq!(world.typed(&agent).len(), 1, "typed a minute later");
    world.host.advance(9 * MINUTE);
    world.settle(&id);
    ensure_eq!(
        world.typed(&agent),
        vec![line.clone(), line],
        "typed after ten minutes unread"
    );
    ensure_eq!(world.handovers(&key), handed, "the hand-overs at the end");
    Ok(())
}

fn a_send_refused(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let id = fix_for(&world, "one", &["ops"])?;
    let agent = code("one", 1);
    let address = world.address(&id)?;
    let key = world.message(&id, "ops", "commit lock.rs")?;
    world.terminal.answer_sends(Some(Sent::Refused {
        reason: "the pane takes no input".into(),
    }));
    world.settle(&id);
    ensure_eq!(world.typed(&agent).len(), 0, "typed by the refused send");
    ensure_eq!(world.handovers(&key), vec![], "the refused hand-overs");
    ensure!(
        Claims::read(&*world.claims)?.is_empty(),
        "a claim of the refused send stands"
    );
    ensure_eq!(
        message_of(&world, &id, &key)?.state,
        MessageState::Waiting,
        "the message once its send was refused"
    );
    world.terminal.answer_sends(None);
    world.settle(&id);
    ensure_eq!(
        world.typed(&agent),
        vec![world.notice(&address, &[&key])?],
        "typed by the next settle"
    );
    ensure_eq!(
        world.handovers(&key),
        vec![(address, DeliveredBy::Notice)],
        "the hand-overs"
    );
    Ok(())
}

fn with_no_watch_over_the_host(_: &()) -> Outcome {
    let world = World::new();
    world.agent.give_channel();
    let id = fix_for(&world, "one", &["ops"])?;
    let answer = world
        .engine()
        .message_answering(&id, "commit lock.rs", &from(Some("ops")));
    let Answer::Acted {
        status: Some(status),
        ..
    } = answer
    else {
        return Err(format!("the message answered {answer:?}"));
    };
    ensure_eq!(
        status
            .messages
            .iter()
            .map(|message| message.state)
            .collect::<Vec<_>>(),
        vec![MessageState::Noticed],
        "the messages the act's answer gave"
    );
    ensure_eq!(world.agent.posted(&code("one", 1)).len(), 1, "the posts");
    Ok(())
}

fn while_a_notice_stands(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let id = fix_for(&world, "one", &["ops"])?;
    let agent = code("one", 1);
    let address = world.address(&id)?;
    world.message(&id, "ops", "the first")?;
    world.message(&id, "ops", "the second")?;
    world.settle(&id);
    let noticed = world.host.now();
    world.host.advance(MINUTE);
    let third = world.message(&id, "ops", "the third")?;
    world.settle(&id);
    ensure_eq!(world.agent.posted(&agent).len(), 1, "posts while it stands");
    let message = message_of(&world, &id, &third)?;
    ensure_eq!(
        (message.state, message.waits),
        (
            MessageState::Waiting,
            Some(MessageWaits::NextNotice {
                at: noticed + 10 * MINUTE
            })
        ),
        "the third message"
    );
    world.engine().inbox(&address, None, false);
    let fourth = world.message(&id, "ops", "the fourth")?;
    world.settle(&id);
    ensure_eq!(
        world.agent.posted(&agent).split_off(1),
        vec![world.notice(&address, &[&fourth])?],
        "the notices after the inbox"
    );
    Ok(())
}

fn past_its_expiry(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    world.host.set_ends_expire(60 * MINUTE);
    let id = fix_for(&world, "one", &["ops"])?;
    let agent = code("one", 1);
    does(&world, &agent, AgentState::Asking);
    let first = world.message(&id, "ops", "the first")?;
    world.settle(&id);
    world.host.advance(120 * MINUTE);
    let second = world.message(&id, "ops", "the second")?;
    world.settle(&id);
    ensure_eq!(world.agent.posted(&agent).len(), 1, "posts while it asks");
    ensure!(
        message_of(&world, &id, &first)?.expired,
        "the first is not expired"
    );
    does(&world, &agent, AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(
        world.agent.posted(&agent).split_off(1),
        vec![world.notice(&world.address(&id)?, &[&first, &second])?],
        "the notices once its turn ended"
    );
    Ok(())
}

/// A conversation place whose agent waits and gives a channel, a caller
/// keeping watch, and that agent: a stage no quiet limit ends.
fn a_waiting_conversation() -> Result<(World, PlaceId, Identity), String> {
    let world = watched_with_a_channel();
    let id = world.begun("chat", None, "one")?;
    let agent = World::identity("chat", "one", "work", 1);
    Ok((world, id, agent))
}

fn twice_as_long_each_time(_: &()) -> Outcome {
    let (world, id, agent) = a_waiting_conversation()?;
    world.message(&id, "ops", "commit lock.rs")?;
    world.settle(&id);
    ensure_eq!(world.agent.posted(&agent).len(), 1, "posts at once");
    let week = 7 * 24 * 60;
    let at = posts_over(&world, &id, &agent, 1..=week, |_| Ok(()))?;
    ensure_eq!(
        between(&at),
        vec![10, 20, 40, 80, 160, 320, 640, 1280, 1440, 1440, 1440, 1440, 1440],
        "the minutes between the posts"
    );
    Ok(())
}

fn a_new_message_sets_the_wait_back(_: &()) -> Outcome {
    let (world, id, agent) = a_waiting_conversation()?;
    world.message(&id, "ops", "the first")?;
    world.settle(&id);
    let at = posts_over(&world, &id, &agent, 1..=440, |minute| {
        match minute {
            311 => drop(world.message(&id, "ops", "the second")?),
            420 => drop(world.message(&id, "ops", "the third")?),
            _ => {}
        }
        Ok(())
    })?;
    ensure_eq!(
        at,
        vec![10, 30, 70, 150, 310, 320, 330, 350, 390, 420, 430],
        "the minutes of the posts"
    );
    Ok(())
}

fn an_agent_that_asks_all_night(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let id = fix_for(&world, "one", &["ops"])?;
    let agent = code("one", 1);
    does(&world, &agent, AgentState::Asking);
    world.message(&id, "ops", "the first")?;
    world.settle(&id);
    let at = posts_over(&world, &id, &agent, 1..=600, |minute| {
        if minute == 150 {
            world.message(&id, "ops", "the second")?;
        }
        Ok(())
    })?;
    ensure_eq!(
        (world.agent.posted(&agent).len(), at),
        (1, vec![]),
        "the posts through the night"
    );
    does(&world, &agent, AgentState::Waiting);
    world.engine().settle_on_quiet(&id);
    let posted = world.agent.posted(&agent);
    ensure!(
        posted.len() == 2 && posted[1].contains("2 wait"),
        "the posts in the morning: {posted:?}"
    );
    Ok(())
}

fn a_turn_that_ended_then_a_question(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let id = fix_for(&world, "one", &["ops"])?;
    let agent = code("one", 1);
    does(&world, &agent, AgentState::Working);
    world.message(&id, "ops", "commit lock.rs")?;
    world.settle(&id);
    world.host.advance(MINUTE);
    world.engine().settle_on_quiet(&id);
    does(&world, &agent, AgentState::Asking);
    ensure_eq!(
        posts_over(&world, &id, &agent, 1..=60, |_| Ok(()))?,
        Vec::<u64>::new(),
        "the posts while it asks"
    );
    does(&world, &agent, AgentState::Working);
    world.settle(&id);
    ensure_eq!(
        world.agent.posted(&agent).len(),
        2,
        "the posts once answered"
    );
    Ok(())
}

fn a_long_turn(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let id = fix_for(&world, "one", &["ops"])?;
    let agent = code("one", 1);
    does(&world, &agent, AgentState::Working);
    world.message(&id, "ops", "commit lock.rs")?;
    world.settle(&id);
    ensure_eq!(world.agent.posted(&agent).len(), 1, "posts at once");
    ensure_eq!(
        posts_over(&world, &id, &agent, 1..=60, |_| Ok(()))?,
        Vec::<u64>::new(),
        "the posts in the long turn"
    );
    // Its turn ends and it works again before the settle its end asks.
    world.engine().settle_on_quiet(&id);
    ensure_eq!(world.agent.posted(&agent).len(), 2, "posts once it ended");
    world.settle(&id);
    ensure_eq!(world.agent.posted(&agent).len(), 2, "posts after that");
    Ok(())
}

fn read_and_not_confirmed(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let id = fix_for(&world, "one", &["ops"])?;
    let agent = code("one", 1);
    let address = world.address(&id)?;
    let first = world.message(&id, "ops", "the first")?;
    world.settle(&id);
    world.engine().inbox(&address, None, false);
    world.host.advance(11 * MINUTE);
    world.settle(&id);
    ensure_eq!(world.agent.posted(&agent).len(), 1, "posts once read");
    let message = message_of(&world, &id, &first)?;
    ensure_eq!(
        (message.state, message.read.map(|read| read.by)),
        (MessageState::Noticed, Some(DeliveredBy::Inbox)),
        "the message as status gives it"
    );
    let second = world.message(&id, "ops", "the second")?;
    world.settle(&id);
    ensure_eq!(
        world.agent.posted(&agent).split_off(1),
        vec![world.notice(&address, &[&second])?],
        "the notices of the second"
    );
    Ok(())
}

/// A fix for `ops`, whose session waits, its code delivered and its
/// submission held, settled once: the place and the key of its code's end.
fn a_code_end_for_ops(world: &World) -> Result<(PlaceId, String), String> {
    world.terminal.add_session("ops", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for(world, "one", &["ops"])?;
    deliver_fix(world, &id);
    world.settle(&id);
    let key = world
        .delivery_key("fix--one", "stage/code/1/delivered")
        .ok_or("no delivery of code's end")?;
    ensure_eq!(
        world.terminal.notices("ops"),
        vec![world.notice("ops", &[&key])?],
        "the first notice"
    );
    Ok((id, key))
}

fn a_repeat_is_no_event(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let (id, key) = a_code_end_for_ops(&world)?;
    let mut last = world.host.now();
    let mut sent = 1;
    for _ in 0..7 * 24 * 60 {
        world.host.advance(MINUTE);
        world.settle(&id);
        if world.terminal.notices("ops").len() > sent {
            sent += 1;
            last = world.host.now();
        }
    }
    ensure_eq!(sent, 14, "the notices in a week");
    ensure_eq!(
        world.handovers(&key),
        vec![("ops".to_string(), DeliveredBy::Notice)],
        "the end's hand-overs"
    );
    let end = world
        .status(&id)?
        .ends
        .into_iter()
        .find(|end| end.delivery.as_ref() == Some(&key))
        .ok_or("status gives no code end")?;
    ensure_eq!(
        end.owed
            .iter()
            .map(|owed| owed.noticed_at)
            .collect::<Vec<_>>(),
        vec![Some(last)],
        "the end's last notice"
    );
    let kept = HostKey::Notices {
        recipient: "ops".into(),
    };
    ensure!(
        world.store.read_host(&kept).is_some(),
        "the host keeps nothing of the notices"
    );
    world.engine().inbox("ops", None, false);
    ensure!(
        world.store.read_host(&kept).is_none(),
        "the host keeps the notices of what was read"
    );
    Ok(())
}

fn two_settles_at_a_repeat(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let (id, key) = a_code_end_for_ops(&world)?;
    world.host.advance(10 * MINUTE);
    let engine = world.engine();
    let other = id.clone();
    world.terminal.during_next_send(move || {
        drop(engine.settle(Some(&other)));
    });
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(world.terminal.notices("ops").len(), 2, "the notices");
    ensure_eq!(world.handovers(&key).len(), 1, "the hand-overs");
    ensure!(
        Claims::read(&*world.claims)?.is_empty(),
        "a claim of the repeat stands"
    );
    Ok(())
}

fn a_repeat_already_posted(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let (id, key) = a_code_end_for_ops(&world)?;
    world.host.advance(10 * MINUTE);
    let claimed = world.claims.log.count("claim");
    let (engine, other) = (world.engine(), id.clone());
    let (terminal, claims) = (world.terminal.clone(), world.claims.clone());
    let met = Arc::new(Mutex::new(None));
    let seen = met.clone();
    // The first settle has read the repeat due; the other's whole settle
    // runs before its claim is decided.
    world.claims.before_next_claim(move || {
        drop(engine.settle(Some(&other)));
        let left = claims.read().map(|claims| claims.len());
        *seen.lock().expect("what the claim met") = Some((terminal.notices("ops").len(), left));
    });
    world.settle(&id);
    ensure_eq!(
        met.lock().expect("what the claim met").take(),
        Some((2, Ok(0))),
        "the notices and the claims once the other settle posted the repeat"
    );
    ensure_eq!(
        world.claims.log.count("claim"),
        claimed + 2,
        "the claims of the two settles"
    );
    ensure_eq!(world.terminal.notices("ops").len(), 2, "the notices");
    ensure_eq!(world.handovers(&key).len(), 1, "the hand-overs");
    ensure!(
        Claims::read(&*world.claims)?.is_empty(),
        "a claim of the repeat stands"
    );
    Ok(())
}

fn with_no_live_agent(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let check = stage(
        "verify",
        Some(Deliverable::Report {
            path: "{{state}}/verify.md".into(),
        }),
        "Check {{name}}; write {{report}}.\n\n{{needs}}",
    );
    let work = stage("code", Some(Deliverable::Commits), "Build {{name}}.");
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("build", false, vec![work, check])]);
    launched(&world.engine().launch(&launch("build", "one", Some("x"))))?;
    let id = World::id("build", "one");
    world.settle(&id);
    world.host.set_bound(Some(0));
    world.commit("build/one", &["lock.rs"]);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "verify"),
        Some(StageState::WaitingForRoom),
        "verify on a full host"
    );
    let key = world.message(&id, "ops", "check lock.rs too")?;
    ensure_eq!(
        message_of(&world, &id, &key)?.waits,
        Some(MessageWaits::NextSession),
        "what the message waits on"
    );
    world.host.set_bound(None);
    world.settle(&id);
    let prompt = prompt_of(&world, &id, "verify")?;
    let item = world.carried(&key, &world.address(&id)?)?;
    ensure!(prompt.contains(&item), "verify's first prompt: {prompt}");
    world.settle(&id);
    ensure_eq!(
        world.handovers(&key),
        vec![(world.address(&id)?, DeliveredBy::SessionStart)],
        "the message's hand-overs"
    );
    Ok(())
}

/// The fix's code agent stops with nothing delivered, and code is retried.
fn code_afresh(world: &World, id: &PlaceId) -> Outcome {
    world.terminal.kill(&code("one", 1));
    world.settle(id);
    let retried = world
        .engine()
        .retry(id, Retry::Stage("code".into()), None, true);
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    ensure_eq!(
        hibernation::start_now(world, id, "code")?.identity,
        code("one", 2),
        "code's second start"
    );
    Ok(())
}

fn a_fresh_start_carries_what_was_read(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let id = fix_for(&world, "one", &["ops"])?;
    let address = world.address(&id)?;
    let key = world.message(&id, "ops", "commit lock.rs")?;
    world.engine().inbox(&address, None, false);
    code_afresh(&world, &id)?;
    let prompt = prompt_of(&world, &id, "code")?;
    let item = world.carried(&key, &address)?;
    let way = way_to_stop_short(&*world.agent, &code("one", 2));
    ensure!(
        prompt.contains(&format!("{item}\n\n{way}")),
        "the second start's prompt: {prompt}"
    );
    world.settle(&id);
    let read = message_of(&world, &id, &key)?
        .handovers
        .into_iter()
        .map(|handover| handover.by)
        .collect::<Vec<_>>();
    ensure_eq!(
        read,
        vec![DeliveredBy::Inbox, DeliveredBy::SessionStart],
        "how the message was read"
    );
    Ok(())
}

fn a_start_carries_an_expired_message(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    world.host.set_ends_expire(7 * 24 * 60 * MINUTE);
    let id = fix_for(&world, "one", &["ops"])?;
    does(&world, &code("one", 1), AgentState::Working);
    let key = world.message(&id, "ops", "commit lock.rs")?;
    world.host.advance(9 * 24 * 60 * MINUTE);
    code_afresh(&world, &id)?;
    let prompt = prompt_of(&world, &id, "code")?;
    let confirm = flume_core::confirm_command(&world.address(&id)?, &[&key]);
    ensure!(
        prompt.contains("commit lock.rs")
            && prompt.contains("9 days ago")
            && prompt.contains(&confirm),
        "the start's prompt: {prompt}"
    );
    Ok(())
}

fn a_claim_of_a_session_that_is_over(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let id = fix_for(&world, "one", &["ops"])?;
    let address = world.address(&id)?;
    let key = world.message(&id, "ops", "commit lock.rs")?;
    Claims::claim(
        &*world.claims,
        &[Claim {
            drive: HOST_STORE.into(),
            key: key.clone(),
            recipient: address.clone(),
            at: world.host.now(),
            sending: true,
            start: None,
        }],
    )?;
    world.settle(&id);
    ensure_eq!(
        (
            world.agent.posted(&code("one", 1)).len(),
            world.handovers(&key),
            Claims::read(&*world.claims)?.len()
        ),
        (0, vec![], 1),
        "the posts, the hand-overs and the claims while the session lives"
    );
    code_afresh(&world, &id)?;
    let prompt = prompt_of(&world, &id, "code")?;
    let item = world.carried(&key, &address)?;
    ensure!(
        prompt.contains(&item),
        "the second start's prompt: {prompt}"
    );
    world.settle(&id);
    ensure_eq!(
        world.handovers(&key),
        vec![(address, DeliveredBy::SessionStart)],
        "the hand-overs"
    );
    ensure!(
        Claims::read(&*world.claims)?.is_empty(),
        "a claim of the message stands"
    );
    Ok(())
}

fn nothing_waits(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_for(&world, "one", &["ops"])?;
    let prompt = prompt_of(&world, &id, "code")?;
    let way = way_to_stop_short(&*world.agent, &code("one", 1));
    ensure!(
        prompt.contains(&way) && !prompt.contains("flume confirm") && !prompt.contains("Recorded "),
        "the prompt: {prompt}"
    );
    Ok(())
}

fn a_conversations_pane(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let talk = hibernation::talk_of("one", 1);
    world.agent.set_session(&talk, "s-1");
    world.agent.carry_to(
        flume_fakes::FakeAgent::LOGIN,
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    let id = hibernation::research(&world, "one")?;
    let key = world.message(&id, "ops", "commit lock.rs")?;
    world.settle(&id);
    ensure_eq!(world.typed(&talk).len(), 0, "the lines typed");
    ensure_eq!(
        message_of(&world, &id, &key)?.waits,
        Some(MessageWaits::NextSession),
        "what the message waits on"
    );
    hibernation::taken(&world.engine().hibernate(&id, true))?;
    world.engine().settle(None);
    let start = hibernation::start_now(&world, &id, "talk")?;
    ensure_eq!(
        start.resumes.last().map(|resume| resume.by),
        Some(ResumedBy::Delivery),
        "what resumed talk"
    );
    let item = world.carried(&key, &world.address(&id)?)?;
    ensure!(
        start.prompt.text.contains(&item),
        "the resumed talk's prompt: {}",
        start.prompt.text
    );
    Ok(())
}

fn an_unconfirmed_message_holds_off(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let id = hibernation::research(&world, "one")?;
    let address = world.address(&id)?;
    let key = world.message(&id, "ops", "commit lock.rs")?;
    let settled = |minutes: u64| {
        for _ in 0..minutes / 10 {
            world.host.advance(10 * MINUTE);
            world.settle(&id);
        }
        world.stage_state(&id, "talk")
    };
    ensure_eq!(settled(120), Some(StageState::Begun), "talk while unread");
    world.engine().inbox(&address, None, false);
    ensure_eq!(settled(120), Some(StageState::Begun), "talk while read");
    let confirmed = world.engine().confirm(&address, &[key]);
    ensure!(confirmed.refusal().is_none(), "the confirm: {confirmed:?}");
    ensure_eq!(settled(50), Some(StageState::Begun), "talk within its hour");
    ensure_eq!(
        settled(30),
        Some(StageState::Hibernating),
        "talk quiet its hour again"
    );
    Ok(())
}

fn a_message_unconfirmed(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let id = hibernation::research(&world, "one")?;
    let key = world.message(&id, "ops", "commit lock.rs")?;
    world.settle(&id);
    world.engine().inbox(&world.address(&id)?, None, false);
    let before = world.held(&id);
    let why = refused(&world.engine().hibernate(&id, false))?;
    ensure!(why.contains(&key), "the refusal: {why}");
    ensure_eq!(world.held(&id), before, "the place");
    Ok(())
}

fn kept_open_for_an_answer(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let (id, at) = hibernation::patch_asking(&world, "one")?;
    let until = |world: &World| -> Result<Option<Seconds>, String> {
        Ok(hibernation::stage_of(world, &id, "code")?
            .end
            .and_then(|end| end.open_until))
    };
    let before = until(&world)?;
    ensure!(
        before.is_some_and(|until| until > at),
        "kept open {before:?}"
    );
    let address = world.address(&id)?;
    let key = recorded(&world, &address, "ops", "a note")?;
    world.settle(&id);
    ensure_eq!(until(&world)?, before, "kept open until");
    world
        .host
        .advance(before.unwrap_or_default() - world.host.now());
    world.settle(&id);
    ensure_eq!(
        hibernation::hibernation(&world, &id, "code")?.map(|held| held.why),
        Some(HibernatedBy::KeptOpen),
        "code's hibernation"
    );
    let message = message_of(&world, &id, &key)?;
    ensure_eq!(
        (message.state, message.waits),
        (MessageState::Waiting, Some(MessageWaits::Answer)),
        "the message"
    );
    Ok(())
}

fn hibernated_over_a_message_while_kept_open(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let first = hibernation::patch_code("one", 1);
    world.agent.set_session(&first, "s-1");
    world.agent.carry_to(
        flume_fakes::FakeAgent::LOGIN,
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    let (id, at) = hibernation::patch_asking(&world, "one")?;
    let address = world.address(&id)?;
    let key = recorded(&world, &address, "ops", "a note")?;
    hibernation::taken(&world.engine().hibernate(&id, false))?;
    world.engine().settle(None);
    ensure_eq!(
        hibernation::hibernation(&world, &id, "code")?.map(|held| held.why),
        Some(HibernatedBy::Caller),
        "code's hibernation"
    );
    ensure!(
        hibernation::start_now(&world, &id, "code")?.exited(),
        "code's agent still runs"
    );
    hibernation::waits_on_its_answer(&world, &id, "code", at)?;
    let message = message_of(&world, &id, &key)?;
    ensure_eq!(
        (message.state, message.waits),
        (MessageState::Waiting, Some(MessageWaits::Answer)),
        "the message once code hibernated"
    );
    hibernation::taken(&world.engine().message(&id, "use notes.md"))?;
    // Its resume starts behind the message, by flume host.
    world.engine().start_waiting();
    let start = hibernation::start_now(&world, &id, "code")?;
    ensure_eq!(
        (
            start.resumes.last().map(|resume| resume.by),
            start.start_record.session.as_deref()
        ),
        (Some(ResumedBy::Answer), Some("s-1")),
        "what resumed code, and the session it resumes"
    );
    let words = format!(
        "The question: {}\n\nThe answer: use notes.md\n\n{}",
        QUESTION,
        world.carried(&key, &address)?
    );
    ensure_eq!(
        start.prompt.text,
        hibernation::resume_prompt(&world, &start.identity, &words),
        "the resume's prompt"
    );
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        world.handovers(&key),
        vec![(address, DeliveredBy::SessionStart)],
        "the message's hand-overs"
    );
    Ok(())
}

fn a_run_that_only_had_a_notice(_: &()) -> Outcome {
    let world = watched_with_a_channel();
    let run = planner_begun(&world)?;
    let one = fix_for(&world, "one", &["east/planner"])?;
    asks(&world, &one)?;
    let agent = World::identity("turn", "east-planner", "plan", 1);
    ensure_eq!(world.agent.posted(&agent).len(), 1, "the run's notices");
    let dropped = world.engine().drop_place(&run, true);
    ensure!(dropped.refusal().is_none(), "the run's drop: {dropped:?}");
    world.engine().settle(None);
    world.engine().settle(None);
    ensure_eq!(runs(&world), vec![run.clone()], "the runs that stand");
    let key = world
        .delivery_key("fix--one", "stage/code/1/ended-short")
        .ok_or("no delivery of the stop-short")?;
    let prompt = prompt_of(&world, &run, "plan")?;
    ensure!(prompt.contains(&key), "the next run's prompt: {prompt}");
    Ok(())
}

/// The messages of `recipient`'s inbox: the sender and the words of each.
fn told(world: &World, recipient: &str) -> Result<Vec<(Option<String>, String)>, String> {
    match world.engine().inbox(recipient, None, false) {
        Answer::Inbox { messages, .. } => Ok(messages
            .into_iter()
            .map(|message| (message.from, message.words))
            .collect()),
        other => Err(format!("the inbox answered {other:?}")),
    }
}

fn a_place_that_ends(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let id = fix_for(&world, "one", &["caller"])?;
    does(&world, &code("one", 1), AgentState::Working);
    let key = world.message(&id, "ops", "commit lock.rs\nand the rest")?;
    does(&world, &code("one", 1), AgentState::Waiting);
    deliver_fix(&world, &id);
    for _ in 0..3 {
        world.settle(&id);
    }
    world.engine().settle(None);
    world.engine().settle(None);
    ensure_eq!(messages(&world)?.len(), 2, "the messages recorded");
    let told = told(&world, "ops")?;
    ensure_eq!(told.len(), 1, "the messages ops's inbox gave");
    let (by, words) = &told[0];
    ensure!(
        by.as_deref() == Some("flume")
            && words.contains("fix--one landed")
            && words.contains("\"commit lock.rs\"")
            && words.contains(&key),
        "what ops was told: {told:?}"
    );
    Ok(())
}

fn a_sender_that_ended(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let one = fix_for(&world, "one", &["caller"])?;
    let two = fix_for(&world, "two", &["caller"])?;
    let sender = world.address(&one)?;
    world.message(&two, &sender, "which file?")?;
    for id in [&one, &two] {
        let dropped = world.engine().drop_place(id, true);
        ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    }
    world.engine().settle(None);
    ensure_eq!(messages(&world)?.len(), 1, "the messages recorded");
    ensure!(
        world
            .host
            .logged
            .calls()
            .iter()
            .any(|line| line.contains("its sender's place ended")),
        "flume's log says not that the sender's place ended"
    );
    Ok(())
}

fn status_gives_each_message(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let id = fix_for(&world, "one", &["ops"])?;
    let agent = code("one", 1);
    let address = world.address(&id)?;
    let sent = world.host.now();
    let first = world.message(&id, "ops", "the first")?;
    let confirmed = world
        .engine()
        .confirm(&address, std::slice::from_ref(&first));
    ensure!(confirmed.refusal().is_none(), "the confirm: {confirmed:?}");
    let second = world.message(&id, "ops", "the second")?;
    world.settle(&id);
    let noticed = world.host.now();
    world.host.advance(10 * MINUTE);
    world.settle(&id);
    let again = world.host.now();
    ensure_eq!(world.typed(&agent).len(), 2, "the second's notices");
    does(&world, &agent, AgentState::Working);
    world.host.advance(11 * MINUTE);
    let third = world.message(&id, "ops", "the third")?;
    let given = world.status(&id)?;
    ensure_eq!(given.agent_address, Some(address), "the agent's address");
    ensure_eq!(
        given
            .messages
            .iter()
            .map(|message| (message.at, message.waits_until))
            .collect::<Vec<_>>(),
        vec![
            (sent, None),
            (sent, Some(MessageWaitsUntil::Confirmed)),
            (world.host.now(), Some(MessageWaitsUntil::Confirmed)),
        ],
        "when each was sent, and until when it waits"
    );
    ensure_eq!(
        given
            .messages
            .into_iter()
            .map(|message| (
                message.key,
                message.line,
                message.state,
                message.noticed_at,
                message.waits
            ))
            .collect::<Vec<_>>(),
        vec![
            (
                first,
                "the first".to_string(),
                MessageState::Confirmed,
                None,
                None
            ),
            (
                second.clone(),
                "the second".to_string(),
                MessageState::Noticed,
                Some(again),
                None
            ),
            (
                third,
                "the third".to_string(),
                MessageState::Waiting,
                None,
                Some(MessageWaits::Work)
            ),
        ],
        "the messages status gives"
    );
    ensure_eq!(
        message_of(&world, &id, &second)?.since,
        noticed,
        "since when the second is noticed"
    );
    does(&world, &agent, AgentState::Waiting);
    world.settle(&id);
    let stands = world.host.now();
    let fourth = world.message(&id, "ops", "the fourth")?;
    ensure_eq!(
        message_of(&world, &id, &fourth)?.waits,
        Some(MessageWaits::NextNotice {
            at: stands + 10 * MINUTE
        }),
        "what the fourth waits on"
    );
    Ok(())
}

/// The messages left at places that ended, as status of the host gives
/// them.
fn undelivered(world: &World) -> Result<Vec<UndeliveredMessage>, String> {
    match world.engine().status(None) {
        Answer::Status { host, .. } => Ok(host.undelivered),
        other => Err(format!("status answered {other:?}")),
    }
}

fn status_gives_what_is_undelivered(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let id = fix_for(&world, "one", &["caller"])?;
    let address = world.address(&id)?;
    let key = world.message(&id, "ops", "commit lock.rs")?;
    deliver_fix(&world, &id);
    for _ in 0..3 {
        world.settle(&id);
    }
    world.confirm_every("caller");
    world.engine().settle(None);
    world.engine().settle(None);
    ensure!(world.held(&id).is_none(), "the fix's document stands");
    let left = undelivered(&world)?;
    ensure_eq!(
        left.iter()
            .map(|message| (
                message.address.as_str(),
                message.key.as_str(),
                message.from.as_deref(),
                message.line.as_str(),
                message.told
            ))
            .collect::<Vec<_>>(),
        vec![(
            address.as_str(),
            key.as_str(),
            Some("ops"),
            "commit lock.rs",
            true
        )],
        "what is undelivered"
    );
    ensure_eq!(
        left[0].confirm,
        format!("flume confirm --recipient {address} {key}"),
        "the command that confirms it"
    );
    let confirmed = world.engine().confirm(&address, &[key]);
    ensure!(confirmed.refusal().is_none(), "the confirm: {confirmed:?}");
    ensure_eq!(undelivered(&world)?, vec![], "undelivered once confirmed");
    Ok(())
}
