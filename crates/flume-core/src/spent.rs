//! A spent account (146, 151, 153; core.32): where a settle reads a live
//! start's agent stopped at its account's usage limit, the account is
//! recorded spent in the host's own documents until the reset the
//! agent's record names, or for an hour, so no start of any flume process
//! on the host takes it before then; once the agent is quiet it is ended
//! and its stage started again with flume's own words, on another usable
//! account of the pool or waiting for one, carrying the agent's
//! conversation where its profile answers that the account chosen reaches
//! it and afresh otherwise, counted toward no bound of the kind's and
//! waiting on no caller (31, 112, 179). A start under no account is read
//! as clause 43 reads it, and no other agent on the account is ended for
//! it.

use crate::reading::AgentReading;
use crate::start::StartReason;
use crate::{Commit, Engine};
use flume_seams::*;

/// How long an account stays spent where its agent's record names no
/// reset (146).
pub const SPENT_FOR: Seconds = 60 * 60;

/// How often a write of an account's document reads it again when its
/// version moved under it (103).
pub(crate) const TRIES: usize = 8;

/// The account's document as `read` holds it: none read, or a document
/// of another kind under its key, read as an empty one, no spent time and
/// no reading (153).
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
    /// from now where the words gave none its profile read, marked so
    /// status gives the words (56), by compare-and-set: a later time
    /// already recorded is kept, a pause standing with no reset read is
    /// not lengthened by reading the same limit again, and the reading the
    /// account's document holds is kept as it stood (146, 153, 185).
    pub(crate) fn record_spent(&self, account: &AccountHeld, until: Option<Seconds>, words: &str) {
        let key = HostKey::Account {
            pool: account.pool.clone(),
            account: account.name.clone(),
        };
        for _ in 0..TRIES {
            let now = self.host.now();
            let read = self.store.read_host(&key);
            let document = account_document(read.as_ref());
            let standing = document
                .spent
                .as_ref()
                .map(|spent| spent.until)
                .filter(|until| *until > now);
            let (until, unread) = match (until, standing) {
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
    /// as a settle of any flume process on the host recorded it (146,
    /// core.32).
    pub(crate) fn spent_now(&self, account: &AccountHeld) -> bool {
        let key = HostKey::Account {
            pool: account.pool.clone(),
            account: account.name.clone(),
        };
        account_document(self.store.read_host(&key).as_ref())
            .spent
            .is_some_and(|spent| spent.until > self.host.now())
    }

    /// The live start `start` of the stage at `index` read spent: its
    /// account recorded spent, and, once its agent is quiet and the stage
    /// has not delivered, the agent ended and the stage started again with
    /// [`StartReason::Spent`]'s words, then the words `start` was given and
    /// each answer it took in its session, which a start that carries its
    /// conversation leaves out, its wait naming `start` so the next start
    /// may carry its conversation; true when it was (42). A start under
    /// no account, or whose agent's record shows no usage limit, is left
    /// to the reading of its end (43, 146, 179).
    pub(crate) fn read_spent(
        &self,
        id: &PlaceId,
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
        let folder = self.folder(id);
        let Spent::Yes { until, words } = agent.spent(&folder, &start.identity) else {
            return false;
        };
        self.record_spent(account, until, &words);
        if !reading.quiet() || delivered() {
            return false;
        }
        if reading.state != AgentState::Stopped {
            return self.close_for(id, start, CloseFor::Spent).is_ok();
        }
        self.spent_closed(id, start);
        true
    }

    /// The start `start` read spent, its agent closed or read stopped: the
    /// stage started again with [`StartReason::Spent`]'s words, its wait
    /// naming `start` so the next start may carry its conversation (42,
    /// 146, 179).
    pub(crate) fn spent_closed(&self, id: &PlaceId, start: &StartHeld) {
        let identity = &start.identity;
        let Some(index) = self
            .held(id)
            .and_then(|held| crate::start::Starts::index_of(&held, identity))
        else {
            return;
        };
        let words = self.held(id).map_or_else(
            || StartReason::Spent.words(),
            |read| StartReason::Spent.after(&read, start),
        );
        {
            let _room = self.host.room();
            let order = self.queue().next_order();
            self.on_start(id, identity, |held, at| {
                vec![Commit::of("v1.AccountMoved").of_start(held, at).with(
                    "room",
                    RoomWait {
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
                    },
                )]
            });
        }
        self.start_stage(id, index, Some(words));
    }
}
