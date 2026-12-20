//! What a recipient takes at its next wait
//! (a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
//! A recipient's batch is every delivery whose readers name it, owed to
//! it, handed to it by nothing and claimed for it by nothing, but a
//! drop's or a done's end, which no notice carries, in the order they
//! were recorded and by number within one store: each item the
//! delivery's message followed by the way that recipient confirms it, the
//! items joined by one blank line. It is handed only while the
//! recipient's session reads waiting, never working, asking or unknown:
//! claimed at flume host, the stores read again and each item another way
//! handed to the recipient meanwhile dropped, sent by the terminal's
//! `send_to`, and, on the send's answer, each item's hand-over committed
//! in the store of its delivery, by `notice` for an end and by `message`
//! for a message, at the claim's time, and the claims let go of; where
//! that commit fails, the claims are marked answered, and the next settle
//! records each at its time, once. A send refused or not found lets go of
//! the claims and records nothing, so the next settle hands the batch
//! again. A claim a settle ended mid-send leaves sending is recorded by no
//! other settle, and holds its items out of every later batch, the inbox,
//! a wait or the session's start still handing them; a claim whose
//! delivery another way handed is let go of by the next claim. A claim
//! does not outlive flume host
//! (flume-host-holds-the-claims-of-hand-overs-in-flight). A settle of one
//! place hands the batch of each recipient of its ends pending and, for a
//! role's run, of its own address; a settle of every place hands the batch
//! of every recipient a delivery is pending for, once each in the pass.

use crate::ends::notice_to;
use crate::message::is_message_key;
use crate::standing::{Reached, Standing};
use crate::start::Starts;
use crate::{Answer, Engine, Step};
use flume_seams::*;

/// One delivery of a recipient's batch: the drive whose store holds it,
/// its key, its message as recorded, and the way its hand-over is
/// recorded by, `notice` for an end's and `message` for a message's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Item {
    pub drive: String,
    pub key: String,
    pub message: String,
    pub by: DeliveredBy,
}

/// Whether `key` is the delivery of a drop's or a done's end, which no
/// notice carries.
fn of_an_over(key: &str) -> bool {
    !is_message_key(key)
        && key
            .splitn(3, '/')
            .nth(2)
            .is_some_and(|end| end.starts_with("over/"))
}

/// The way a hand-over of the delivery under `key` is recorded by at a
/// recipient's wait: `message` for a message's, `notice` for an end's.
fn way_of(key: &str) -> DeliveredBy {
    if is_message_key(key) {
        DeliveredBy::Message
    } else {
        DeliveredBy::Notice
    }
}

/// The words a recipient is handed: each item's message and the way that
/// recipient confirms it, joined by one blank line, with nothing before
/// or after them.
pub(crate) fn batch_words(items: &[Item], recipient: &str) -> String {
    items
        .iter()
        .map(|item| notice_to(&item.message, &item.key, recipient))
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Whether the delivery `delivery` is owed to `recipient` and handed to
/// it by nothing.
fn unhanded(delivery: &EndDelivery, recipient: &str) -> bool {
    delivery.owed.iter().any(|owed| owed.recipient == recipient)
        && !delivery
            .handovers
            .iter()
            .any(|handover| handover.recipient == recipient)
}

/// `recipient`'s batch as `owing` and `claims` read it, in the order the
/// deliveries were recorded.
pub(crate) fn batch(owing: &Owing, claims: &[Claim], recipient: &str) -> Vec<Item> {
    owing
        .in_order()
        .filter(|delivery| !of_an_over(&delivery.key))
        .filter(|delivery| unhanded(delivery, recipient))
        .filter(|delivery| {
            !claims
                .iter()
                .any(|claim| claim.holds(&delivery.key, recipient))
        })
        .map(|delivery| Item {
            drive: delivery.drive.clone(),
            key: delivery.key.clone(),
            message: delivery.message.clone(),
            by: way_of(&delivery.key),
        })
        .collect()
}

/// Each recipient a delivery of `owing` is pending for and handed to by
/// nothing, but a drop's or a done's, once each, in the order the
/// deliveries were recorded.
fn pending_recipients(owing: &Owing) -> Vec<String> {
    let mut recipients: Vec<String> = vec![];
    for delivery in owing
        .in_order()
        .filter(|delivery| !of_an_over(&delivery.key))
    {
        for owed in &delivery.owed {
            if unhanded(delivery, &owed.recipient) && !recipients.contains(&owed.recipient) {
                recipients.push(owed.recipient.clone());
            }
        }
    }
    recipients
}

/// Whether `claim` still stands: its delivery owed to its recipient and
/// handed to it by nothing, or its store not read, so nothing of it is
/// known.
fn stands(claim: &Claim, owing: &Owing) -> bool {
    owing.unread(&claim.drive)
        || owing
            .deliveries
            .get(&claim.key)
            .is_some_and(|delivery| unhanded(delivery, &claim.recipient))
}

/// The claim of `item` for `recipient` at `at`, `start` the start of a
/// role's run whose prompt carries it.
fn claim_of(item: &Item, recipient: &str, at: Seconds, start: Option<&str>) -> Claim {
    Claim {
        drive: item.drive.clone(),
        key: item.key.clone(),
        recipient: recipient.to_string(),
        at,
        sending: true,
        start: start.map(str::to_string),
    }
}

/// Which claims `items` for `recipient` at `at` are.
fn claimed_as(items: &[Item], recipient: &str, at: Seconds) -> Vec<Claimed> {
    items
        .iter()
        .map(|item| Claimed {
            key: item.key.clone(),
            recipient: recipient.to_string(),
            at,
        })
        .collect()
}

/// A role's run's start's batch: the start, and the words its prompt
/// carries.
pub(crate) struct StartBatch {
    pub identity: Identity,
    pub words: String,
}

/// The stage's state and the start of `documents` whose identity is
/// `identity`, as a claim names it.
fn start_of<'a>(documents: &'a [HeldState], identity: &str) -> Option<(StageState, &'a StartHeld)> {
    documents.iter().find_map(|held| {
        held.stages.iter().find_map(|stage| {
            stage
                .start
                .as_ref()
                .filter(|start| start.identity.to_string() == identity)
                .map(|start| (stage.state, start))
        })
    })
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

    /// Claims `address`'s batch for the start `identity` of its run,
    /// whose prompt carries it, every start's claims settled first; none
    /// where nothing is pending at the address.
    pub(crate) fn claim_for_start(&self, address: &str, identity: &Identity) -> Option<StartBatch> {
        let documents = self.documents();
        self.settle_start_claims(&documents);
        let items = self.claim_batch(address, self.host.now(), Some(&identity.to_string()))?;
        Some(StartBatch {
            identity: identity.clone(),
            words: batch_words(&items, address),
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

    /// Every place's document on the host, as one read gives them.
    fn documents(&self) -> Vec<HeldState> {
        self.store
            .read_every()
            .into_iter()
            .map(|read| read.state)
            .collect()
    }

    /// Settles each claim a start of a role's run holds for its prompt:
    /// recorded handed, at its receipt, once the start's prompt is read
    /// received, by `notice` for an end and by `message` for a message,
    /// where the claim still stands, and let go of; kept while the start
    /// is live and its prompt not yet received; and otherwise let go of,
    /// recording nothing, as for a start read never begun or ended before
    /// its prompt was received, so the next start or the next wait takes
    /// them, or for a claim that no longer stands, its delivery handed to
    /// its recipient another way meanwhile, as by its inbox while a caller
    /// keeps watch.
    fn settle_start_claims(&self, documents: &[HeldState]) {
        let claims = self.claims_read();
        if claims.iter().all(|claim| claim.start.is_none()) {
            return;
        }
        let owing = self.owing();
        let mut let_go: Vec<Claimed> = vec![];
        for claim in claims.iter().filter(|claim| claim.start.is_some()) {
            let start = claim.start.as_deref().unwrap_or_default();
            match start_of(documents, start) {
                Some((_, start)) if start.prompt.received_at.is_some() => {
                    if stands(claim, &owing) && !owing.unread(&claim.drive) {
                        let at = start.prompt.received_at.unwrap_or(claim.at);
                        let recorded = self.hand_over_each(
                            &[(claim.key.clone(), way_of(&claim.key))],
                            &claim.recipient,
                            at,
                            false,
                        );
                        if let Some(Err(why)) = recorded.first() {
                            self.log(&format!(
                                "a delivery a run's prompt carried was not recorded: {why}"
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

    /// Settles the claims of the starts of roles' runs, where any stands.
    fn settle_any_start_claims(&self) {
        if self.claims_read().iter().any(|claim| claim.start.is_some()) {
            self.settle_start_claims(&self.documents());
        }
    }

    /// Writes the place `id` where an end of it has a delivery to record,
    /// so its delivery is committed with that write
    /// (an-ends-delivery-is-committed-with-the-write-that-records-the-end).
    pub(crate) fn record_owed_deliveries(&self, id: &PlaceId) {
        let owes = self
            .store
            .read(id)
            .is_some_and(|read| self.owes_deliveries(&read.state));
        if owes {
            self.update(id, |_| Step::Write(()));
        }
    }

    /// Hands each batch a settle reads: of one place, each recipient of
    /// its ends pending and, for a role's run, its own address; of every
    /// place, every recipient a delivery is pending for, once each.
    pub(crate) fn hand_batches(&self, place: Option<&PlaceId>) {
        let recipients: Vec<String> = match place {
            Some(id) => {
                self.record_owed_deliveries(id);
                let Some(held) = self.store.read(id).map(|read| read.state) else {
                    return;
                };
                let owing = self.owing();
                let mut recipients: Vec<String> = vec![];
                for end in held.ends.iter().filter(|end| end.noticed()) {
                    for recipient in end.pending(&held.place, &owing) {
                        if !recipients.contains(&recipient) {
                            recipients.push(recipient);
                        }
                    }
                }
                if let Some(address) = held.role.clone() {
                    if !recipients.contains(&address) {
                        recipients.push(address);
                    }
                }
                recipients
            }
            None => pending_recipients(&self.owing()),
        };
        self.record_answered();
        self.settle_any_start_claims();
        if recipients.is_empty() {
            return;
        }
        let mut standing = None;
        for recipient in recipients {
            self.hand_batch(&recipient, &mut standing);
        }
    }

    /// Whether a batch is pending for `recipient`: a delivery owed to it,
    /// but a drop's or a done's, handed to it and claimed for it by
    /// nothing.
    pub(crate) fn batch_pending(&self, recipient: &str) -> bool {
        !batch(&self.owing(), &self.claims_read(), recipient).is_empty()
    }

    /// Hands `recipient` its batch alone, as a settle would, where its
    /// session reads waiting.
    pub(crate) fn hand_batch_to(&self, recipient: &str) {
        self.hand_batch(recipient, &mut None);
    }

    /// Hands `recipient` its batch where it has one and its session reads
    /// waiting: claimed, read again, sent, and recorded handed on the
    /// send's answer, or let go of where the send was not made; and, for
    /// a role's address whose run's stage hibernates, which has no
    /// session, resumes that stage by its delivery in place of a send
    /// (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    fn hand_batch(&self, recipient: &str, standing: &mut Option<Standing>) {
        let now = self.host.now();
        if batch(&self.owing(), &self.claims_read(), recipient).is_empty() {
            return;
        }
        if self.takes_itself(recipient) {
            return;
        }
        if is_address(recipient) && self.resume_by_delivery(recipient).is_some() {
            return;
        }
        let standing = standing.get_or_insert_with(|| self.standing());
        let Some(Reached {
            terminal,
            state: AgentState::Waiting,
            at,
        }) = self.reached(standing, recipient)
        else {
            return;
        };
        let Some(items) = self.claim_batch(recipient, now, None) else {
            return;
        };
        // An inbox, a wait or a session's start that handed an item over
        // between the read and the claim is read now, after the claim,
        // and that item not sent.
        let read = self.owing();
        let (items, gone): (Vec<Item>, Vec<Item>) = items.into_iter().partition(|item| {
            read.deliveries
                .get(&item.key)
                .is_some_and(|delivery| unhanded(delivery, recipient))
        });
        if !gone.is_empty() {
            self.release(recipient, now, &gone);
        }
        if items.is_empty() {
            return;
        }
        let why = match terminal.send_to(&at, &batch_words(&items, recipient)) {
            ToSession::Sent => {
                self.handed(recipient, now, &items);
                return;
            }
            ToSession::NotFound => format!("no session is named {at}"),
            ToSession::Refused { reason } => reason,
        };
        self.log(&format!(
            "the deliveries {} were not handed to {recipient}: {why}",
            items
                .iter()
                .map(|item| item.key.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
        self.release(recipient, now, &items);
    }

    /// Claims `recipient`'s batch at flume host, `start` the start of a
    /// role's run whose prompt carries it, every claim that no longer
    /// stands let go of first; the items claimed, none where there were
    /// none or the claims could not be reached. An item another claim
    /// holds meanwhile is not claimed, so two settles hand it once (75).
    pub(crate) fn claim_batch(
        &self,
        recipient: &str,
        now: Seconds,
        start: Option<&str>,
    ) -> Option<Vec<Item>> {
        let owing = self.owing();
        let claims = self.claims_read();
        let (kept, gone): (Vec<Claim>, Vec<Claim>) =
            claims.into_iter().partition(|claim| stands(claim, &owing));
        self.release_claims(&gone.iter().map(Claim::which).collect::<Vec<_>>());
        let items = batch(&owing, &kept, recipient);
        if items.is_empty() {
            return None;
        }
        let wanted: Vec<Claim> = items
            .iter()
            .map(|item| claim_of(item, recipient, now, start))
            .collect();
        let taken = match self.claims.claim(&wanted) {
            Ok(taken) => taken,
            Err(why) => {
                self.log(&format!(
                    "the deliveries for {recipient} were not claimed: {why}"
                ));
                return None;
            }
        };
        let claimed: Vec<Item> = items
            .into_iter()
            .filter(|item| taken.iter().any(|claim| claim.holds(&item.key, recipient)))
            .collect();
        (!claimed.is_empty()).then_some(claimed)
    }

    /// Lets go of the claims of `items` for `recipient` made at `at`,
    /// recording nothing, so the next wait takes them.
    pub(crate) fn release(&self, recipient: &str, at: Seconds, items: &[Item]) {
        self.release_claims(&claimed_as(items, recipient, at));
    }

    /// Records each of `items` handed to `recipient` by its way at `at`,
    /// the claim's time, through weir's `deliver`, in the store of its
    /// delivery, one commit for each store, and lets go of its claim; an
    /// item its recipient confirmed meanwhile adds nothing, and flume's
    /// log names each hand-over refused. Where a store refused the commit,
    /// the send was answered: those claims are marked so, and the next
    /// settle records their hand-overs at the claim's time, once.
    pub(crate) fn handed(&self, recipient: &str, at: Seconds, items: &[Item]) {
        let wanted: Vec<(String, DeliveredBy)> = items
            .iter()
            .map(|item| (item.key.clone(), item.by))
            .collect();
        let answers = self.hand_over_each(&wanted, recipient, at, false);
        let (mut done, mut answered): (Vec<Item>, Vec<Item>) = (vec![], vec![]);
        for (item, answer) in items.iter().zip(answers) {
            match answer {
                Ok(_) => done.push(item.clone()),
                Err(why) => {
                    self.log(&format!(
                        "a delivery handed to {recipient} was not recorded: {why}"
                    ));
                    answered.push(item.clone());
                }
            }
        }
        self.release(recipient, at, &done);
        if answered.is_empty() {
            return;
        }
        if let Err(why) = self.claims.answered(&claimed_as(&answered, recipient, at)) {
            self.log(&format!(
                "the deliveries handed to {recipient} were not marked answered: {why}"
            ));
        }
    }

    /// Records, at the claim's time, the hand-over of each claim answered
    /// sent whose hand-over its store lacks, by `notice` for an end and by
    /// `message` for a message, in the store of its delivery, and lets go
    /// of it; a claim still sending is recorded by none, since its send
    /// may never have typed, and one whose store cannot be read stays.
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
            if stands(claim, &owing) {
                let recorded = self.hand_over_each(
                    &[(claim.key.clone(), way_of(&claim.key))],
                    &claim.recipient,
                    claim.at,
                    false,
                );
                if let Some(Err(why)) = recorded.first() {
                    self.host
                        .log(&format!("a claim answered sent was not recorded: {why}"));
                    continue;
                }
            }
            let_go.push(claim.which());
        }
        self.release_claims(&let_go);
    }
}

impl Engine {
    /// The deliver part's take: refused unless `identity` names the live
    /// agent of the place's current stage, `secret` is its start's and
    /// its profile offers deliver; nothing while its asking mark stands,
    /// its prompt is not received or its stage waits on an answer;
    /// otherwise the oldest message waiting on its start, alone, marked
    /// taken, and else, for a role's run, its address's batch, recorded
    /// handed in one write with no send between; the words, or nothing
    /// (a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
    pub fn take(&self, place: &PlaceId, identity: &str, secret: &str) -> Answer {
        let none = Answer::Taken { words: None };
        let Some(read) = self.store.read(place) else {
            return Answer::refused(format!("no place {place} stands on this host"));
        };
        let held = read.state;
        let Some((index, start)) = held
            .current
            .and_then(|index| {
                held.stages[index]
                    .start
                    .as_ref()
                    .map(|start| (index, start))
            })
            .filter(|(_, start)| !start.exited() && start.identity.to_string() == identity)
        else {
            return Answer::refused(format!(
                "no live agent of {place}'s current stage is {identity}"
            ));
        };
        if start.secret.0 != secret {
            return Answer::refused(format!("the secret is not {identity}'s start's"));
        }
        let Some(agent) = self.agent(&start.program) else {
            return Answer::refused(format!(
                "no agent profile runs the program {}",
                start.program
            ));
        };
        if agent.deliver() != Offered::Offered {
            return Answer::refused(format!(
                "the profile of {}, which {identity} runs, offers no deliver part",
                start.program
            ));
        }
        let folder = self.store.folder(place);
        if start.prompt.received_at.is_none()
            || self.read_asking(agent.as_ref(), &folder, start) == Reading::Yes
        {
            return none;
        }
        // While the stage waits on an answer, the one message its start
        // holds is that answer, handed to the agent kept open; nothing
        // else is taken for it.
        let waits = crate::open_sessions::waits_on_answer(&held).is_some();
        let at = self.host.now();
        let start_identity = start.identity.clone();
        let taken = self
            .update(place, |held| {
                let Some(start) = held.stages[index]
                    .start
                    .as_mut()
                    .filter(|start| !start.exited() && start.identity == start_identity)
                else {
                    return Step::Keep(None);
                };
                match start
                    .messages
                    .iter_mut()
                    .find(|message| message.taken_at.is_none())
                {
                    Some(message) => {
                        message.taken_at = Some(at);
                        Step::Write(Some(message.words.clone()))
                    }
                    None => Step::Keep(None),
                }
            })
            .flatten();
        if let Some(words) = taken {
            return Answer::Taken { words: Some(words) };
        }
        let Some(address) = held.role.as_deref().filter(|_| !waits) else {
            return none;
        };
        let items = self.take_batch(address, at);
        if items.is_empty() {
            return none;
        }
        Answer::Taken {
            words: Some(batch_words(&items, address)),
        }
    }

    /// `recipient`'s batch taken by its agent's deliver part: claimed at
    /// flume host and recorded handed, each by its way at `at`, in the
    /// store of its delivery, one commit for each store, with no send
    /// between, and its claims let go of; the items taken.
    fn take_batch(&self, recipient: &str, at: Seconds) -> Vec<Item> {
        let Some(items) = self.claim_batch(recipient, at, None) else {
            return vec![];
        };
        let wanted: Vec<(String, DeliveredBy)> = items
            .iter()
            .map(|item| (item.key.clone(), item.by))
            .collect();
        let answers = self.hand_over_each(&wanted, recipient, at, false);
        self.release(recipient, at, &items);
        items
            .into_iter()
            .zip(answers)
            .filter_map(|(item, answer)| match answer {
                Ok(true) => Some(item),
                Ok(false) => None,
                Err(why) => {
                    self.log(&format!(
                        "a delivery {recipient}'s agent took was not recorded: {why}"
                    ));
                    None
                }
            })
            .collect()
    }

    /// Whether `recipient` is a role's address whose run's live agent's
    /// profile offers deliver, so its agent takes its batch itself and a
    /// settle hands it nothing by the terminal.
    fn takes_itself(&self, recipient: &str) -> bool {
        is_address(recipient)
            && self.documents().iter().any(|held| {
                held.role.as_deref() == Some(recipient)
                    && !matches!(held.phase, Phase::Tidied { .. })
                    && held.live_start().is_some_and(|(_, start)| {
                        self.agent(&start.program)
                            .is_some_and(|agent| agent.deliver() == Offered::Offered)
                    })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drops_or_a_dones_end_is_carried_by_no_notice() {
        assert!(of_an_over("fix--one/0a1b2c3d/over/dropped"));
        assert!(of_an_over("fix--one/0a1b2c3d/over/done"));
        assert!(!of_an_over("fix--one/0a1b2c3d/stage/code/1/delivered"));
        assert!(!of_an_over("message/east/over/0a1b2c3d"));
    }

    #[test]
    fn items_are_joined_by_one_blank_line() {
        let items = vec![
            Item {
                drive: "local".into(),
                key: "message/east/ops/0a1b2c3d".into(),
                message: "ops messages east/ops:\nlook".into(),
                by: DeliveredBy::Message,
            },
            Item {
                drive: "local".into(),
                key: "fix--one/0a1b2c3d/stage/code/1/delivered".into(),
                message: "flume: fix--one code delivered".into(),
                by: DeliveredBy::Notice,
            },
        ];
        assert_eq!(
            batch_words(&items, "east/ops"),
            "ops messages east/ops:\nlook; confirm: flume confirm --recipient east/ops message/east/ops/0a1b2c3d\n\nflume: fix--one code delivered; confirm: flume confirm --recipient east/ops fix--one/0a1b2c3d/stage/code/1/delivered"
        );
    }
}
