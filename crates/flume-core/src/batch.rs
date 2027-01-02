//! What waits at an address and how its agent learns of it
//! (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice,
//! a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
//! A recipient's session is given no words of what waits: one line, the
//! notice, says what does and names the inbox that gives it. The notice
//! goes through the channel of the program of the live start of the
//! recipient's place, whatever its agent does, or else is typed by that
//! start's terminal once the agent waits; into a standing agent or any
//! other session it is typed at its wait. While it stands over anything
//! unread, what comes waits for the next one, which is posted after ten
//! minutes and then after twice as long each time, a day at most, to an
//! agent that waits or ended a turn since, and to none that asks a person.
//! The first notice that covers a delivery is its hand-over by `notice`,
//! an event of the delivery's store; a repeat hands nothing over, and the
//! host's own document keeps its times
//! (a-hosts-own-bookkeeping-stays-apart-from-every-drive). A start's prompt
//! gives what waits whole, each item with its age and its confirm.
//!
//! Every delivery is claimed at flume host before it is sent, and let go
//! of once its hand-over is committed or its send was not made, so two
//! settles at once hand it once
//! (flume-host-holds-the-claims-of-hand-overs-in-flight). A drop's or a
//! done's end is carried by no notice and no prompt.

use crate::amendments::of_message;
use crate::deliveries::{
    is_owed, last_notice, next_notice, notice_due, noticed_at, read_by, unconfirmed, unread,
    AgentRead,
};
use crate::ends::{carried_item, notice_of};
use crate::hibernate::hibernation_claimed;
use crate::machine::asks::requests::DeliveriesOwed;
use crate::message::is_message_key;
use crate::open_sessions::waits_on_answer;
use crate::parted::{Parted, MESSAGE};
use crate::standing::{Reached, Standing};
use crate::start::Starts;
use crate::Engine;
use flume_seams::*;

/// Whether `key` is the delivery of a drop's or a done's end, which no
/// notice carries. The end of a place with nothing left to do is carried by
/// one, as a stage's is.
pub(crate) fn of_an_over(key: &str) -> bool {
    !is_message_key(key)
        && key
            .splitn(3, '/')
            .nth(2)
            .is_some_and(|end| matches!(end, "over/dropped" | "over/done"))
}

/// Each delivery of `deliveries` that no claim of `claims` holds for
/// `recipient`.
fn unclaimed<'a>(
    deliveries: Vec<&'a EndDelivery>,
    claims: &[Claim],
    recipient: &str,
) -> Vec<&'a EndDelivery> {
    deliveries
        .into_iter()
        .filter(|delivery| {
            !claims
                .iter()
                .any(|claim| claim.holds(&delivery.key, recipient))
        })
        .collect()
}

/// Each recipient that has a delivery to confirm, but a drop's or a
/// done's, once each, in the order the deliveries were recorded.
fn owed_recipients(owing: &Owing) -> Vec<String> {
    let mut recipients: Vec<String> = vec![];
    for delivery in owing
        .in_order()
        .filter(|delivery| !of_an_over(&delivery.key))
    {
        for owed in &delivery.owed {
            if !recipients.contains(&owed.recipient) {
                recipients.push(owed.recipient.clone());
            }
        }
    }
    recipients
}

/// Whether `claim` still stands: its store not read, so nothing of its
/// delivery is known; or its delivery still owed to its recipient and,
/// where a notice claimed it, read by nothing and handed by no notice since
/// the claim. A start's stands while its delivery is owed, since its prompt
/// gives what an earlier session read and never confirmed.
fn stands(claim: &Claim, owing: &Owing) -> bool {
    owing.unread(&claim.drive)
        || owing.deliveries.get(&claim.key).is_some_and(|delivery| {
            is_owed(delivery, &claim.recipient)
                && (claim.start.is_some()
                    || (read_by(delivery, &claim.recipient).is_none()
                        && noticed_at(delivery, &claim.recipient)
                            .is_none_or(|noticed| noticed < claim.at)))
        })
}

/// The claim of `delivery` for `recipient` at `at`, `start` the start
/// whose prompt carries it.
fn claim_of(delivery: &EndDelivery, recipient: &str, at: Seconds, start: Option<&str>) -> Claim {
    Claim {
        drive: delivery.drive.clone(),
        key: delivery.key.clone(),
        recipient: recipient.to_string(),
        at,
        sending: true,
        start: start.map(str::to_string),
    }
}

/// `item`, what a prompt carries of `delivery`, where the words of a message
/// at the address of a place's agent are a part of their own.
fn carried_parts(delivery: &EndDelivery, item: String) -> Parted {
    let (_, words) = crate::message::sent(&delivery.message);
    let said = is_message_key(&delivery.key)
        .then(|| item.split_once(words.as_str()))
        .flatten();
    match said {
        Some((before, after)) => {
            let mut parted = Parted::flumes(before);
            parted.push(Parted::of(MESSAGE, None, words.as_str()));
            parted.push(Parted::flumes(after));
            parted
        }
        None => Parted::flumes(item),
    }
}

/// A start's batch: the start, and the words its prompt carries.
pub(crate) struct StartBatch {
    pub identity: Identity,
    pub words: Parted,
}

/// What a start's prompt carries of what its address is owed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Carries {
    /// Everything unconfirmed, read or not: a fresh session has read none
    /// of it.
    Unconfirmed,
    /// What is unread: the session the start goes on with has the rest.
    Unread,
}

/// The stage's state and the start of `documents` whose identity is
/// `identity`, as a claim names it.
fn start_of<'a>(held: &'a HeldState, identity: &str) -> Option<(StageState, &'a StartHeld)> {
    held.stages.iter().find_map(|stage| {
        stage
            .start
            .as_ref()
            .filter(|start| start.identity.to_string() == identity)
            .map(|start| (stage.state, start))
    })
}

/// What a settle reads once of its host for the notices it posts: the
/// standing agents, and every place.
#[derive(Default)]
pub(crate) struct Told {
    standing: Option<Standing>,
}

/// The agent of a place's live start as one settle tells it, read once and
/// only where something asks.
struct AgentAt<'a> {
    engine: &'a Engine,
    held: &'a HeldState,
    start: &'a StartHeld,
    read: std::cell::OnceCell<AgentRead>,
}

impl AgentAt<'_> {
    /// What the settle reads of the agent.
    fn read(&self) -> AgentRead {
        *self
            .read
            .get_or_init(|| self.engine.agent_read(&self.held.place.id, self.start))
    }
}

/// Where one notice goes: through the start of the recipient's place, or
/// into the session a terminal reads waiting.
enum Through<'a> {
    Start(&'a AgentAt<'a>),
    Session(Reached),
}

/// Whom a settle of one place tells of what waits for them.
pub(crate) struct Recipients {
    /// The address of the place's own agent.
    pub own: Option<String>,
    /// Each other recipient that a notice carries an end of the place to.
    pub others: Vec<String>,
    /// Whether an end of the place stands pending for anyone but its own
    /// agent, whom a notice, a resume or a wake can reach.
    pub reaches: bool,
}

impl Engine {
    /// The claims that stand at flume host, or none, its failure logged,
    /// where they cannot be reached.
    fn claims_read(&self) -> Vec<Claim> {
        self.claims.read().unwrap_or_else(|why| {
            self.log(&format!(
                "the claims of the hand-overs in flight were not read: {why}"
            ));
            vec![]
        })
    }

    /// Lets go of each claim `which` names, its failure logged.
    fn release_claims(&self, which: &[Claimed]) {
        if which.is_empty() {
            return;
        }
        if let Err(why) = self.claims.release(which) {
            self.log(&format!(
                "the claims of the hand-overs in flight were not let go of: {why}"
            ));
        }
    }

    /// Claims what `address` is owed, as `carries` gives it, for the start
    /// `identity`, whose prompt carries it, every start's claims settled
    /// first and a notice's claims at the address let go of, since the
    /// session it went to is over; none where nothing waits. Each item says
    /// when it was recorded, how long ago and how it is confirmed
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
    pub(crate) fn claim_for_start(
        &self,
        address: &str,
        identity: &Identity,
        carries: Carries,
    ) -> Option<StartBatch> {
        self.settle_start_claims();
        let ended: Vec<Claimed> = self
            .claims_read()
            .iter()
            .filter(|claim| claim.recipient == address && claim.start.is_none())
            .map(Claim::which)
            .collect();
        self.release_claims(&ended);
        let now = self.host.now();
        let owing = self.owing();
        let waits = match carries {
            Carries::Unconfirmed => unconfirmed(&owing, address),
            // The session has not said that it has an amendment whose message
            // it read alone, so its prompt gives the way to confirm that too.
            Carries::Unread => {
                let mut waits = unconfirmed(&owing, address);
                waits.retain(|of| of_message(&of.key).is_some() || read_by(of, address).is_none());
                waits
            }
        };
        let claimed = self.claim_each(waits, address, now, Some(&identity.to_string()));
        if claimed.is_empty() {
            return None;
        }
        let items = claimed
            .iter()
            .map(|delivery| carried_parts(delivery, carried_item(delivery, address, now)));
        Some(StartBatch {
            identity: identity.clone(),
            words: Parted::joined(items, "\n\n")?,
        })
    }

    /// Lets go of every claim the start `identity` holds, recording
    /// nothing.
    pub(crate) fn release_start(&self, identity: &Identity) {
        let start = identity.to_string();
        let which: Vec<Claimed> = self
            .claims_read()
            .iter()
            .filter(|claim| claim.start.as_deref() == Some(start.as_str()))
            .map(Claim::which)
            .collect();
        self.release_claims(&which);
    }

    /// Settles each claim a start holds for its prompt: recorded handed, at
    /// its receipt, by `session-start`, once the start's prompt is read
    /// received, where the claim still stands, and let go of; kept while
    /// the start is live and its prompt not yet received; and otherwise let
    /// go of, recording nothing, as for a start read never begun or ended
    /// before its prompt was received, so the next start carries them, or
    /// for a claim whose delivery was confirmed meanwhile. It reads the place
    /// of each such start and no other.
    fn settle_start_claims(&self) {
        let claims = self.claims_read();
        if claims.iter().all(|claim| claim.start.is_none()) {
            return;
        }
        let owing = self.owing();
        let mut let_go: Vec<Claimed> = vec![];
        for claim in claims.iter().filter(|claim| claim.start.is_some()) {
            let start = claim.start.as_deref().unwrap_or_default();
            let held = self.place_where(|held| start_of(held, start).is_some());
            match held.as_deref().and_then(|held| start_of(held, start)) {
                Some((_, start)) if start.prompt.received_at.is_some() => {
                    if stands(claim, &owing) && !owing.unread(&claim.drive) {
                        let at = start.prompt.received_at.unwrap_or(claim.at);
                        let recorded = self.hand_over(
                            std::slice::from_ref(&claim.key),
                            &claim.recipient,
                            DeliveredBy::SessionStart,
                            at,
                            false,
                        );
                        if let Some(Err(why)) = recorded.first() {
                            self.log(&format!(
                                "a delivery a start's prompt carried was not recorded: {why}"
                            ));
                            continue;
                        }
                    }
                    let_go.push(claim.which());
                }
                Some((StageState::Starting | StageState::Started, start)) if !start.exited() => {}
                _ => let_go.push(claim.which()),
            }
        }
        self.release_claims(&let_go);
    }

    /// Writes the place `id` where an end of it has a delivery to record,
    /// so its delivery is committed with that write
    /// (an-ends-delivery-is-committed-with-the-write-that-records-the-end).
    pub(crate) fn record_owed_deliveries(&self, id: &PlaceId) {
        let owes = self
            .store
            .read(id)
            .is_some_and(|read| crate::deliveries::owes(&read.state));
        if owes {
            self.ask(id, DeliveriesOwed);
        }
    }

    /// Tells each recipient a settle reads of what waits for it: of one
    /// place, each recipient of its ends pending and its agent's own
    /// address; of every place, every recipient with anything to confirm,
    /// once each.
    pub(crate) fn hand_batches(&self, place: Option<&PlaceId>) {
        let recipients: Vec<String> = match place {
            Some(id) => match self.told_by_settle(id) {
                Some(of) => of.others.into_iter().chain(of.own).collect(),
                None => return,
            },
            None => owed_recipients(&self.owing()),
        };
        self.hand_batches_to(recipients);
    }

    /// Whom a settle of the place `id` tells of what waits for them, each
    /// delivery of its ends recorded first; none where no such place stands.
    pub(crate) fn told_by_settle(&self, id: &PlaceId) -> Option<Recipients> {
        self.record_owed_deliveries(id);
        self.settle_amendments(id);
        let held = self.store.read(id)?.state;
        let own = Self::address_of(&held);
        let owing = self.owing();
        let (mut others, mut reaches) = (vec![], false);
        for end in &held.ends {
            for recipient in end.pending(&held.place, &owing) {
                if own.as_ref() == Some(&recipient) {
                    continue;
                }
                reaches = true;
                if end.noticed() && !others.contains(&recipient) {
                    others.push(recipient);
                }
            }
        }
        Some(Recipients {
            own,
            others,
            reaches,
        })
    }

    /// Tells each of `recipients` of what waits for it, in order.
    pub(crate) fn hand_batches_to(&self, recipients: Vec<String>) {
        self.record_answered();
        self.settle_start_claims();
        let mut told = Told::default();
        for recipient in recipients {
            self.hand_batch(&recipient, &mut told);
        }
    }

    /// Whether anything unread at `recipient`, but a message of an amendment,
    /// is claimed for it by nothing.
    pub(crate) fn batch_pending(&self, recipient: &str) -> bool {
        let owing = self.owing();
        let mut waits = unread(&owing, recipient);
        waits.retain(|of| of_message(&of.key).is_none());
        !unclaimed(waits, &self.claims_read(), recipient).is_empty()
    }

    /// Tells `recipient` alone of what waits for it, as a settle would.
    pub(crate) fn hand_batch_to(&self, recipient: &str) {
        self.hand_batch(recipient, &mut Told::default());
    }

    /// Tells `recipient` of what it has not read by one notice, where one
    /// is due: a stage that hibernates at the address is resumed by what is
    /// unread in place of a notice; a standing agent and any other session
    /// is typed the line while it waits; and the agent of a place is told
    /// through its live start, once its observation is living, its prompt
    /// is received and its stage waits on no answer
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice,
    /// flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    fn hand_batch(&self, recipient: &str, told: &mut Told) {
        let now = self.host.now();
        let owing = self.owing();
        let every = unread(&owing, recipient);
        let times = self.notice_times(recipient);
        if times.is_some()
            && owing.unread.is_empty()
            && last_notice(&every, recipient, None).is_none()
        {
            self.forget_notices(recipient);
        }
        let waits = unclaimed(every, &self.claims_read(), recipient);
        if waits.is_empty() {
            return;
        }
        let of_a_place = place_of(recipient).is_some();
        let addressed = of_a_place || is_address(recipient);
        if addressed && self.resume_by_delivery(recipient).is_some() {
            return;
        }
        let last = last_notice(&waits, recipient, times.as_ref());
        let passed = last
            .as_ref()
            .is_none_or(|last| now >= next_notice(&waits, recipient, last));
        if is_address(recipient) {
            let standing = told.standing.get_or_insert_with(|| self.standing());
            if standing.holds(recipient) {
                if let Some(reached) = passed
                    .then(|| self.reached(standing, recipient))
                    .flatten()
                    .filter(|reached| reached.state == AgentState::Waiting)
                {
                    self.tell(recipient, now, Through::Session(reached));
                }
                return;
            }
        }
        if addressed {
            if let Some(held) = self.place_at(recipient) {
                self.tell_place(&held, recipient, now, last.as_ref(), passed);
                return;
            }
            if of_a_place {
                self.forget_notices(recipient);
                return;
            }
        }
        if !passed {
            return;
        }
        if let Some((terminal, AgentState::Waiting)) = self.recipient_terminal(recipient) {
            self.tell(
                recipient,
                now,
                Through::Session(Reached {
                    terminal,
                    state: AgentState::Waiting,
                    at: recipient.to_string(),
                }),
            );
        }
    }

    /// Tells the agent of the place `held`, whose address is `recipient`,
    /// through its live start, `last` the last notice that stands and
    /// `passed` whether its wait has. A settle that reads the agent waiting
    /// records that its turn ended since the notice, so a repeat reaches an
    /// agent that has begun another turn by then.
    fn tell_place(
        &self,
        held: &HeldState,
        recipient: &str,
        now: Seconds,
        last: Option<&NoticeTimes>,
        passed: bool,
    ) {
        // Several agents can run at the address: an amendment's message is
        // for one of them, and any other for the first.
        let told = self.told_run(held, recipient);
        let mut live = held.live_starts();
        let Some((index, start)) = live
            .find(|(index, _)| told == Some(*index))
            .or_else(|| held.live_start())
        else {
            return;
        };
        // What came after a prompt was filled waits for its receipt, since
        // the agent would take a line before it as its prompt; an agent
        // kept open takes its answer alone; and one being hibernated is
        // ending.
        let ready = held.phase == Phase::Live
            && start.prompt.received_at.is_some()
            && waits_on_answer(held).is_none()
            && !hibernation_claimed(held, index)
            && start.handing.is_none_or(|until| now >= until);
        let known = last.is_some_and(|last| last.turn_ended.is_some());
        if !ready || (!passed && known) {
            return;
        }
        let agent = AgentAt {
            engine: self,
            held,
            start,
            read: std::cell::OnceCell::new(),
        };
        if last.is_some() {
            let read = agent.read();
            // The turn a notice begins is read from the next second on.
            if read.waits && !known && last.is_some_and(|last| now > last.at) {
                self.turn_ended(recipient);
            }
            if !passed || read.asks {
                return;
            }
        }
        self.tell(recipient, now, Through::Start(&agent));
    }

    /// What a settle reads of the agent of `start` for its notice.
    pub(crate) fn agent_read(&self, id: &PlaceId, start: &StartHeld) -> AgentRead {
        let Some(agent) = self.agent(&start.program) else {
            return AgentRead::default();
        };
        let state = self.state_of(Some(agent.as_ref()), id, start);
        let asking = self.read_asking(agent.as_ref(), &self.store.folder(id), start);
        AgentRead {
            waits: state == AgentState::Waiting && asking == Reading::No,
            asks: state == AgentState::Asking || asking == Reading::Yes,
        }
    }

    /// Claims everything unread at `recipient`, reads the store and the
    /// times of its notices again, and where a notice is still due posts
    /// one line for it `through` its channel or its session. Each delivery
    /// noticed for the first time is recorded handed by `notice`, and the
    /// notice's times kept; a line not sent lets go of the claims and
    /// records nothing
    /// (flume-host-holds-the-claims-of-hand-overs-in-flight).
    fn tell(&self, recipient: &str, now: Seconds, through: Through) {
        if let Through::Start(agent) = &through {
            if !self.may_tell(agent) {
                return;
            }
        }
        let owing = self.owing();
        let claimed = self.claim_each(unread(&owing, recipient), recipient, now, None);
        if claimed.is_empty() {
            return;
        }
        // An inbox, a wait or a session's start that gave an item, or a
        // settle that told the recipient, between the read and the claim is
        // read now, after the claim.
        let owing = self.owing();
        let (waits, gone): (Vec<&EndDelivery>, Vec<&EndDelivery>) = claimed
            .iter()
            .map(|delivery| owing.deliveries.get(&delivery.key).unwrap_or(delivery))
            .partition(|delivery| {
                is_owed(delivery, recipient) && read_by(delivery, recipient).is_none()
            });
        self.release(recipient, now, &gone);
        let last = last_notice(&waits, recipient, self.notice_times(recipient).as_ref());
        // The agent is read where a notice stands, since the first goes to
        // it whatever it does.
        let agent = match (&last, &through) {
            (Some(_), Through::Start(agent)) => agent.read(),
            _ => AgentRead {
                waits: true,
                asks: false,
            },
        };
        if !notice_due(&waits, recipient, last.as_ref(), agent, now) {
            self.release(recipient, now, &waits);
            return;
        }
        let line = notice_of(recipient, &waits);
        let sent = match through {
            Through::Start(agent) => self.post(agent, &line),
            // As for an agent's own terminal, a send with no answer may have
            // typed the line, so it stands as sent.
            Through::Session(Reached { terminal, at, .. }) => match terminal.send_to(&at, &line) {
                ToSession::Sent | ToSession::Unknown { .. } => Ok(()),
                ToSession::NotFound => Err(format!("no session is named {at}")),
                ToSession::Refused { reason } => Err(reason),
            },
        };
        if let Err(why) = sent {
            self.log(&format!(
                "the notice of {} was not handed to {recipient}: {why}",
                waits
                    .iter()
                    .map(|delivery| delivery.key.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            self.release(recipient, now, &waits);
            return;
        }
        let (new, again): (Vec<&EndDelivery>, Vec<&EndDelivery>) = waits
            .iter()
            .partition(|delivery| noticed_at(delivery, recipient).is_none());
        self.noticed(
            recipient,
            NoticeTimes {
                at: now,
                again: match last {
                    Some(last) if new.is_empty() => last.again.saturating_add(1),
                    _ => 0,
                },
                turn_ended: None,
            },
        );
        self.handed(recipient, now, &new);
        self.release(recipient, now, &again);
    }

    /// Whether a notice can go to the agent of `start` now: through its
    /// program's channel whatever it does, and otherwise only where its
    /// terminal may type ([`Engine::types`]).
    fn may_tell(&self, at: &AgentAt) -> bool {
        let AgentAt { held, start, .. } = at;
        let id = &held.place.id;
        if !matches!(
            self.observe(id, start, crate::Look::Life),
            Observation::Lives { .. }
        ) {
            return false;
        }
        let Some(agent) = self.agent(&start.program) else {
            return false;
        };
        agent.parts().builds(Part::Notice) || self.types(at)
    }

    /// Whether the terminal of `start` may type a line into its agent: it
    /// waits, said it started and asks nothing, and its stage is no
    /// conversation, whose pane is a person's
    /// (a-message-reaches-its-agent-or-waits-and-never-answers-its-question).
    fn types(&self, at: &AgentAt) -> bool {
        let AgentAt { held, start, .. } = at;
        let conversation = held
            .index_of(&start.identity)
            .is_none_or(|index| held.declared(index).talk());
        !conversation
            && at.read().waits
            && self.agent(&start.program).is_some_and(|agent| {
                self.started(agent.as_ref(), &held.place.id, start) == Reading::Yes
            })
    }

    /// Posts `line` to the agent of `start` through its program's channel,
    /// or, where that is not reached, flume's log saying why, types it by
    /// the start's terminal where it may; why where neither took it.
    fn post(&self, at: &AgentAt, line: &str) -> Result<(), String> {
        let AgentAt { held, start, .. } = at;
        let id = &held.place.id;
        let Some(agent) = self.agent(&start.program) else {
            return Err(format!(
                "no agent profile runs the program {}",
                start.program
            ));
        };
        if agent.parts().builds(Part::Notice) {
            match agent.post(&self.store.folder(id), &start.identity, line) {
                Posted::Posted => return Ok(()),
                Posted::NotReached { why } if self.types(at) => {
                    self.log(&format!(
                        "the channel of the agent {} was not reached, so its terminal types the \
                         notice: {why}",
                        start.identity
                    ));
                }
                Posted::NotReached { why } => {
                    return Err(format!(
                        "the channel of the agent {} was not reached, and its terminal types \
                         nothing into it now: {why}",
                        start.identity
                    ))
                }
            }
        }
        // The line reads as typed by whoever sits there, so flume keeps that
        // it is its own.
        self.note_sent(id, start, line);
        // A send with no answer may have typed the line, so it stands as
        // sent, and a repeat covers one that did not.
        match self.agent_on(start).send(line) {
            Sent::Sent | Sent::Unknown { .. } => Ok(()),
            Sent::Refused { reason } => Err(reason),
        }
    }

    /// Claims each of `deliveries` for `recipient` at `now`, `start` the
    /// start whose prompt carries it, every claim that no longer stands let
    /// go of first; those claimed, in order, none where the claims could
    /// not be reached. One another claim holds is not claimed, so two
    /// settles hand it once (75).
    fn claim_each(
        &self,
        deliveries: Vec<&EndDelivery>,
        recipient: &str,
        now: Seconds,
        start: Option<&str>,
    ) -> Vec<EndDelivery> {
        let owing = self.owing();
        let (kept, gone): (Vec<Claim>, Vec<Claim>) = self
            .claims_read()
            .into_iter()
            .partition(|claim| stands(claim, &owing));
        self.release_claims(&gone.iter().map(Claim::which).collect::<Vec<_>>());
        let wanted = unclaimed(deliveries, &kept, recipient);
        if wanted.is_empty() {
            return vec![];
        }
        let claims: Vec<Claim> = wanted
            .iter()
            .map(|delivery| claim_of(delivery, recipient, now, start))
            .collect();
        match self.claims.claim(&claims) {
            Ok(taken) => wanted
                .into_iter()
                .filter(|delivery| {
                    taken
                        .iter()
                        .any(|claim| claim.holds(&delivery.key, recipient))
                })
                .cloned()
                .collect(),
            Err(why) => {
                self.log(&format!(
                    "the deliveries for {recipient} were not claimed: {why}"
                ));
                vec![]
            }
        }
    }

    /// Lets go of the claims of `deliveries` for `recipient` made at `at`,
    /// recording nothing, so the next notice covers them.
    fn release(&self, recipient: &str, at: Seconds, deliveries: &[&EndDelivery]) {
        let which: Vec<Claimed> = deliveries
            .iter()
            .map(|delivery| Claimed {
                key: delivery.key.clone(),
                recipient: recipient.to_string(),
                at,
            })
            .collect();
        self.release_claims(&which);
    }

    /// Records each of `deliveries` handed to `recipient` by `notice` at
    /// `at`, the claim's time, through weir's `deliver`, in the store of
    /// its delivery, one commit for each store, and lets go of its claim;
    /// one its recipient confirmed meanwhile adds nothing, and flume's log
    /// names each hand-over refused. Where a store refused the commit, the
    /// send was answered: those claims are marked so, and the next settle
    /// records their hand-overs at the claim's time, once.
    fn handed(&self, recipient: &str, at: Seconds, deliveries: &[&EndDelivery]) {
        let keys: Vec<String> = deliveries
            .iter()
            .map(|delivery| delivery.key.clone())
            .collect();
        let answers = self.hand_over(&keys, recipient, DeliveredBy::Notice, at, false);
        let (mut done, mut answered): (Vec<&EndDelivery>, Vec<Claimed>) = (vec![], vec![]);
        for (delivery, answer) in deliveries.iter().zip(answers) {
            match answer {
                Ok(_) => done.push(delivery),
                Err(why) => {
                    self.log(&format!(
                        "a delivery handed to {recipient} was not recorded: {why}"
                    ));
                    let of = unrecorded(&delivery.key, recipient);
                    self.store.tried_again().refused(&of, self.host.now());
                    answered.push(Claimed {
                        key: delivery.key.clone(),
                        recipient: recipient.to_string(),
                        at,
                    });
                }
            }
        }
        self.release(recipient, at, &done);
        if answered.is_empty() {
            return;
        }
        if let Err(why) = self.claims.answered(&answered) {
            self.log(&format!(
                "the deliveries handed to {recipient} were not marked answered: {why}"
            ));
        }
    }

    /// Records, at the claim's time, the hand-over by `notice` of each
    /// claim answered sent whose hand-over its store lacks, in the store of
    /// its delivery, and lets go of it; a claim still sending is recorded
    /// by none, since its send may never have typed, and one whose store
    /// cannot be read stays. One whose record a store refused is not sent
    /// again: its record alone is tried again, each time after a longer
    /// wait.
    fn record_answered(&self) {
        let claims = self.claims_read();
        if claims.iter().all(|claim| claim.sending) {
            return;
        }
        let owing = self.owing();
        let mut let_go: Vec<Claimed> = vec![];
        for claim in claims.iter().filter(|claim| !claim.sending) {
            if owing.unread(&claim.drive) {
                continue;
            }
            let of = unrecorded(&claim.key, &claim.recipient);
            if stands(claim, &owing) {
                if !self.store.tried_again().due(&of, self.host.now()) {
                    continue;
                }
                let recorded = self.hand_over(
                    std::slice::from_ref(&claim.key),
                    &claim.recipient,
                    DeliveredBy::Notice,
                    claim.at,
                    false,
                );
                if let Some(Err(why)) = recorded.first() {
                    self.host
                        .log(&format!("a claim answered sent was not recorded: {why}"));
                    self.store.tried_again().refused(&of, self.host.now());
                    continue;
                }
            }
            self.store.tried_again().over(&of);
            let_go.push(claim.which());
        }
        self.release_claims(&let_go);
    }
}

/// What the hand-over by notice of the delivery under `key` to `recipient`
/// is called while a store refuses its record.
fn unrecorded(key: &str, recipient: &str) -> String {
    format!("{key}\n{recipient}")
}

/// How many times a write of a recipient's notices reads again where its
/// version moved.
const TRIES: usize = 8;

/// The times of a recipient's notices, which this process keeps in its
/// memory alone, as [`crate::machine::computer::Documents`] holds them: no
/// store has an event of them, so after a restart one notice may come twice
/// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
impl Engine {
    /// The times of `recipient`'s notices as this process keeps them; none
    /// where it keeps none.
    pub(crate) fn notice_times(&self, recipient: &str) -> Option<NoticeTimes> {
        match self.store.read_host(&notices_key(recipient))?.document {
            HostDocument::Notices(times) => Some(times),
            _ => None,
        }
    }

    /// Writes what `next` gives of the times of `recipient`'s notices, by
    /// compare-and-set, over the times that stand, a write that changes
    /// nothing made none.
    fn write_notices(
        &self,
        recipient: &str,
        next: impl Fn(Option<&NoticeTimes>) -> Option<NoticeTimes>,
    ) {
        let key = notices_key(recipient);
        for _ in 0..TRIES {
            let read = self.store.read_host(&key);
            let (at, times) = match &read {
                Some(read) => (
                    Some(read.version),
                    match &read.document {
                        HostDocument::Notices(times) => Some(times),
                        _ => None,
                    },
                ),
                None => (None, None),
            };
            let next = next(times);
            if next.as_ref() == times {
                return;
            }
            let document = next.map(HostDocument::Notices);
            if let Written::Written { .. } = self.store.write_host(&key, at, document.as_ref()) {
                return;
            }
        }
        self.log(&format!(
            "the times of the notices of {recipient} were not kept"
        ));
    }

    /// Keeps that a notice was posted to `recipient`, as `times` gives it.
    fn noticed(&self, recipient: &str, times: NoticeTimes) {
        self.write_notices(recipient, |_| Some(times.clone()));
    }

    /// Removes the times of `recipient`'s notices, where any stand.
    pub(crate) fn forget_notices(&self, recipient: &str) {
        if self.notice_times(recipient).is_some() {
            self.write_notices(recipient, |_| None);
        }
    }

    /// Removes the times of `recipient`'s notices where nothing a notice
    /// covered is unread any more, as once its inbox gave it all.
    pub(crate) fn forget_read_notices(&self, recipient: &str) {
        if self.notice_times(recipient).is_none() {
            return;
        }
        let owing = self.owing();
        if owing.unread.is_empty()
            && last_notice(&unread(&owing, recipient), recipient, None).is_none()
        {
            self.forget_notices(recipient);
        }
    }

    /// Keeps that the agent of `recipient` ended a turn now, where a notice
    /// stands over anything it has not read, once for each notice.
    pub(crate) fn turn_ended(&self, recipient: &str) {
        let owing = self.owing();
        let every = unread(&owing, recipient);
        let now = self.host.now();
        self.write_notices(recipient, |times| {
            let Some(mut last) = last_notice(&every, recipient, times) else {
                return times.cloned();
            };
            last.turn_ended.get_or_insert(now);
            Some(last)
        });
    }
}

/// The key of the times of `recipient`'s notices.
fn notices_key(recipient: &str) -> HostKey {
    HostKey::Notices {
        recipient: recipient.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drops_or_a_dones_end_is_carried_by_no_notice() {
        assert!(of_an_over("fix--one/0a1b2c3d/over/dropped"));
        assert!(of_an_over("fix--one/0a1b2c3d/over/done"));
        assert!(!of_an_over("fix--one/0a1b2c3d/over/nothing"));
        assert!(!of_an_over("fix--one/0a1b2c3d/stage/code/1/delivered"));
        assert!(!of_an_over("message/east/over/0a1b2c3d"));
    }
}
