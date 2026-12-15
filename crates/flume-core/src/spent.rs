//! A spent account. When a settle reads that a live start's agent stopped
//! at its account's usage limit, flume records the account spent in the
//! host's own documents. It stays spent until the reset that the agent's
//! record names, so no start of any flume process on the host takes it
//! before then; or, where the record names none, for an hour. A reading
//! taken after the mark that gives the window of its reset under its
//! limit ends the pause, and the record of an agent that started after
//! that reading and reached the limit again marks the account spent from
//! then, a pause no reading ends
//! (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
//! Once the agent is quiet, flume ends it and starts its stage again with
//! flume's own words, on another usable account of the pool or waiting
//! for one (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
//! The new start carries the agent's conversation when its profile
//! answers that the chosen account reaches it, and starts afresh
//! otherwise. It counts toward no bound of the kind's and waits on no
//! caller. The end of a start under no account is read as any other end
//! is, and no other agent on the account is ended for it.

use crate::accounts::{spent_until, Reading};
use crate::reading::AgentReading;
use crate::start::{StartReason, Starts};
use crate::{Engine, Step};
use flume_seams::*;

/// How long an account stays spent when its agent's record names no
/// reset.
pub const SPENT_FOR: Seconds = 60 * 60;

/// How often a write of an account's document reads it again when its
/// version moved under it.
pub(crate) const TRIES: usize = 8;

/// The account's document as `read` holds it. When none was read, or a
/// document of another kind lies under its key, it reads as an empty one,
/// with no spent time and no reading.
pub(crate) fn account_document(read: Option<&HostVersioned>) -> AccountDocument {
    match read {
        Some(HostVersioned {
            document: HostDocument::Account(document),
            ..
        }) => document.clone(),
        _ => AccountDocument::default(),
    }
}

impl Engine {
    /// Records the account `account` spent until `until`, or for an hour
    /// from now when its profile read no reset in the words, by the record
    /// of a start that began at `began`. The record is marked so that
    /// status gives the words. It writes by compare-and-set: a later time
    /// already recorded is kept, a pause that stands with no reset read is
    /// not lengthened by reading the same limit again, and the reading
    /// that the account's document holds is kept as it stood. The record
    /// of a start that began after the standing mark was recorded, which
    /// only a reading that ended the pause let take the account, marks it
    /// spent again from now, until the reset it names or the one that
    /// stands, and marks that no reading ends the new pause.
    pub(crate) fn record_spent(
        &self,
        account: &AccountHeld,
        until: Option<Seconds>,
        words: &str,
        began: Seconds,
    ) {
        let key = HostKey::Account {
            pool: account.pool.clone(),
            account: account.name.clone(),
        };
        for _ in 0..TRIES {
            let now = self.host.now();
            let read = self.store.read_host(&key);
            let document = account_document(read.as_ref());
            let marked = document.spent.as_ref().filter(|spent| spent.until > now);
            let standing = marked.map(|spent| spent.until);
            let again = marked.is_some_and(|spent| began > spent.recorded_at);
            let (until, unread) = match (until, standing) {
                (until, Some(standing)) if again => (until.unwrap_or(standing), false),
                (Some(until), Some(standing)) if standing >= until => return,
                (Some(until), _) => (until, false),
                (None, Some(_)) => return,
                (None, None) => (now + SPENT_FOR, true),
            };
            let next = HostDocument::Account(AccountDocument {
                spent: Some(AccountSpent {
                    until,
                    words: Some(words.to_string()),
                    recorded_at: now,
                    unread,
                    again,
                }),
                reading: document.reading,
            });
            let at = read.map(|read| read.version);
            if let Written::Written { .. } = self.store.write_host(&key, at, Some(&next)) {
                return;
            }
        }
    }

    /// Whether the host's documents hold the account `account` spent now,
    /// as a settle of any flume process on the host recorded it, and no
    /// reading of it, as the queue reads one, ended the pause.
    pub(crate) fn spent_now(&self, account: &AccountHeld) -> bool {
        let key = HostKey::Account {
            pool: account.pool.clone(),
            account: account.name.clone(),
        };
        let document = account_document(self.store.read_host(&key).as_ref());
        let Some(spent) = document.spent else {
            return false;
        };
        let declared = self.host.pool(&account.pool).and_then(|pool| {
            pool.accounts
                .into_iter()
                .find(|declared| declared.name == account.name)
        });
        let reading = match declared {
            Some(declared) => self.account_reading(&declared, document.reading).0,
            None => document
                .reading
                .map_or_else(|| Reading::None(String::new()), Reading::Taken),
        };
        spent_until(&spent, &reading, self.host.now()).is_some()
    }

    /// Reads the live start `start` of the stage at `index` as spent, and
    /// answers true when it was. It records the start's account spent.
    /// Once the agent is quiet and the stage has not delivered, it ends the
    /// agent and starts the stage again with [`StartReason::Spent`]'s
    /// words, then the words `start` was given and each answer it took in
    /// its session. A start that carries its conversation leaves those
    /// out. The stage's wait names `start`, so the next start may carry
    /// its conversation. A start under no account, or whose agent's record
    /// shows no usage limit, is left to the reading of its end.
    pub(crate) fn read_spent(
        &self,
        id: &PlaceId,
        index: usize,
        start: &StartHeld,
        reading: &AgentReading,
        delivered: impl FnOnce() -> bool,
    ) -> bool {
        let Some(account) = &start.account else {
            return false;
        };
        let Some(agent) = self.agent(&start.program) else {
            return false;
        };
        let folder = self.store.folder(id);
        let Spent::Yes { until, words } = agent.spent(&folder, &start.identity) else {
            return false;
        };
        self.record_spent(account, until, &words, start.started_at);
        if !reading.quiet() || delivered() {
            return false;
        }
        let identity = &start.identity;
        if reading.state != AgentState::Stopped {
            if let Closed::Refused { reason } = self.agent_on(start).close() {
                self.failed_end(id, identity, &reason);
                return false;
            }
        }
        let words = self.store.read(id).map_or_else(
            || StartReason::Spent.words(),
            |read| StartReason::Spent.after(&read.state, start),
        );
        {
            let _room = self.host.room();
            let order = self.queue().next_order();
            self.update(id, |held| {
                let Some(at) = held.index_of(identity) else {
                    return Step::Keep(());
                };
                let stage = &mut held.stages[at];
                if let Some(start) = stage.start.as_mut() {
                    start.live = false;
                    start.first_quiet = None;
                    start.past_limit = false;
                }
                stage.state = StageState::WaitingForRoom;
                stage.end = None;
                stage.room = Some(RoomWait {
                    order,
                    words: Some(words.clone()),
                    carry: Some(CarryFrom {
                        start: identity.clone(),
                        cause: CarryCause::Spent,
                        carry: true,
                        why: None,
                        resumed_by: None,
                    }),
                    ..RoomWait::default()
                });
                Step::Write(())
            });
        }
        self.start_stage(id, index, Some(words));
        true
    }
}
