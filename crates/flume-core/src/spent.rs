//! A spent account. When a settle reads that a live start's agent stopped
//! at its account's usage limit, flume records the account spent in the
//! host's own documents. It stays spent until the reset that the agent's
//! record names, so no start of any flume process on the host takes it
//! before then; where the record names none, until the latest reset of a
//! window that the account's reading gives at its limit; or, where
//! neither names one, for an hour
//! (a-held-seat-takes-no-start-before-the-reset-its-reading-names). A reading
//! taken after the mark that gives the window of its reset under its
//! limit ends the pause, and the record of an agent that started after
//! that reading and reached the limit again marks the account spent from
//! then, a pause no reading ends
//! (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
//! Once the agent is quiet, flume ends it and starts its stage again with
//! flume's own words, on another usable account of the pool or waiting
//! for one (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
//! The agent's own record of its latest turn, which stopped at the limit,
//! reads it waiting where the terminal reads no state, so the move needs
//! no caller's act.
//! The new start carries the agent's conversation when its profile
//! answers that the chosen account reaches it, and starts afresh
//! otherwise. It counts toward no bound of the kind's and waits on no
//! caller. The end of a start under no account is read as any other end
//! is, and no other agent on the account is ended for it. A limit that is
//! told only once the agent's exit was judged marks the account all the
//! same, and the stage it left never begun or lost goes on then.

use crate::accounts::{full_until, spent_until, Reading, Readings};
use crate::machine::asks::runs::WaitsAgain;
use crate::reading::AgentReading;
use crate::start::StartReason;
use crate::Engine;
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
    /// Records the account `account` spent until `until`, or, when its
    /// profile read no reset in the words, until the latest reset of a
    /// window its readings give at its limit, naming that window, else for
    /// an hour from now, by the record of a start that began at `began`.
    /// The hour is marked so that status gives the words
    /// (a-held-seat-takes-no-start-before-the-reset-its-reading-names). It
    /// writes by compare-and-set: a later time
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
            let read = match self.store.read_host_or_why(&key) {
                Ok(read) => read,
                Err(why) => return self.log(&format!("{key} was not recorded spent: {why}")),
            };
            let document = account_document(read.as_ref());
            let marked = document.spent.as_ref().filter(|spent| spent.until > now);
            let standing = marked.map(|spent| spent.until);
            let again = marked.is_some_and(|spent| began > spent.recorded_at);
            let (until, window) = match until {
                Some(until) => (Some(until), None),
                None => match self.full_until(account, &document, now) {
                    Some((until, window)) => (Some(until), Some(window)),
                    None => (None, None),
                },
            };
            let (until, unread, window) = match (until, standing) {
                (Some(until), Some(_)) if again => (until, false, window),
                // The time that stands keeps where it came from.
                (None, Some(standing)) if again => (
                    standing,
                    marked.is_some_and(|spent| spent.unread),
                    marked.and_then(|spent| spent.window.clone()),
                ),
                (Some(until), Some(standing)) if standing >= until => return,
                (Some(until), _) => (until, false, window),
                (None, Some(_)) => return,
                (None, None) => (now + SPENT_FOR, true, None),
            };
            let next = HostDocument::Account(AccountDocument {
                spent: Some(AccountSpent {
                    until,
                    words: Some(words.to_string()),
                    recorded_at: now,
                    unread,
                    again,
                    window,
                }),
                reading: document.reading,
            });
            let at = read.map(|read| read.version);
            match self.store.write_host_or_why(&key, at, Some(&next)) {
                Ok(Written::Written { .. }) => return,
                Ok(Written::Moved) => {}
                Err(why) => return self.log(&format!("{key} was not recorded spent: {why}")),
            }
        }
        self.log(&format!(
            "{key} was not recorded spent: its version moved {TRIES} times"
        ));
    }

    /// The reset that the readings of `account`, whose document is
    /// `document`, give a spent mark at `now`: of their windows at their
    /// limit, with a reset to come, the one that resets latest, with its
    /// window's name; the host's reading read where the pool declares the
    /// account with a `usage`; none where none gives one
    /// (a-held-seat-takes-no-start-before-the-reset-its-reading-names).
    fn full_until(
        &self,
        account: &AccountHeld,
        document: &AccountDocument,
        now: Seconds,
    ) -> Option<(Seconds, String)> {
        let readings = match self.declared(account) {
            Some(declared) => self.account_reading(&declared, document.reading.clone()),
            None => Readings {
                reading: document
                    .reading
                    .clone()
                    .map_or_else(|| Reading::None(String::new()), Reading::Taken),
                older: None,
                usage_unread: None,
            },
        };
        full_until(readings.each(), now)
    }

    /// The account `account` as the host's configuration declares it in
    /// its pool now, none where it does not.
    fn declared(&self, account: &AccountHeld) -> Option<Account> {
        self.host.pool(&account.pool).and_then(|pool| {
            pool.accounts
                .into_iter()
                .find(|declared| declared.name == account.name)
        })
    }

    /// Whether the host's documents hold the account `account` spent now,
    /// as a settle of any flume process on the host recorded it, and no
    /// reading of it, as the queue reads one, ended the pause. Or why the
    /// account's document cannot be read, which says neither.
    pub(crate) fn spent_now(&self, account: &AccountHeld) -> Result<bool, String> {
        let key = HostKey::Account {
            pool: account.pool.clone(),
            account: account.name.clone(),
        };
        let document = account_document(self.store.read_host_or_why(&key)?.as_ref());
        let Some(spent) = document.spent else {
            return Ok(false);
        };
        let reading = match self.declared(account) {
            Some(declared) => self.account_reading(&declared, document.reading).reading,
            None => document
                .reading
                .map_or_else(|| Reading::None(String::new()), Reading::Taken),
        };
        Ok(spent_until(&spent, &reading, self.host.now()).is_some())
    }

    /// Reads the live start `start` of the stage at `index` as spent, and
    /// answers true when it was. It records the start's account spent.
    /// Once the agent is quiet and the stage has not delivered, it ends the
    /// agent and starts the stage again with [`StartReason::Spent`]'s
    /// words, then the words `start` was given and each answer it took in
    /// its session. A start that carries its conversation leaves those
    /// out. The stage's wait names `start`, so the next start may carry
    /// its conversation. Quiet is read as [`AgentReading::quiet`] reads it,
    /// or, where the terminal reads no state, by the record of the limit
    /// ([`AgentReading::quiet_but_its_state`]). A start under no account,
    /// or whose agent's record shows no usage limit, is left to the reading
    /// of its end.
    pub(crate) fn read_spent(
        &self,
        id: &PlaceId,
        index: usize,
        start: &StartHeld,
        reading: &AgentReading,
        delivered: impl FnOnce() -> bool,
    ) -> bool {
        if !self.record_limit(id, start) {
            return false;
        }
        // The agent's own record says its latest turn stopped at the limit,
        // so where the terminal reads no state that record reads it waiting
        // (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
        if !(reading.quiet() || reading.quiet_but_its_state()) || delivered() {
            return false;
        }
        if reading.state != AgentState::Stopped && self.close_agent(id, start).is_err() {
            return false;
        }
        self.goes_on(id, index, start);
        true
    }

    /// Records the account of `start` spent where its agent's record says
    /// that it reached a usage limit, and answers whether it says so. A
    /// start under no account says it of none.
    pub(crate) fn record_limit(&self, id: &PlaceId, start: &StartHeld) -> bool {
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
        true
    }

    /// The step of the stage at `index`, closed never begun or lost by its
    /// agent's exit, whose agent's record says since that it stopped at its
    /// account's usage limit: what the agent left of it came after the
    /// exit was judged. The stage goes on as it would have, had it come
    /// first. One that delivered, whose caller asked to stop it, whose
    /// agent began without its settings, or whose pane holds an agent left
    /// for a person waits for its caller. True when the stage went on.
    pub(crate) fn limit_after(&self, id: &PlaceId, index: usize) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        let stage = &held.stages[index];
        if !matches!(stage.state, StageState::NeverBegun | StageState::Lost)
            || stage.end.as_ref().is_some_and(|end| end.left_in_pane)
        {
            return false;
        }
        let Some(start) = stage.start.clone().filter(|start| {
            start.exited() && !start.command && !start.stop_asked && !unsettled(&held, start)
        }) else {
            return false;
        };
        let Ok(bound) = self.bound(&held.place) else {
            return false;
        };
        let delivered =
            || !held.declared(index).talk() && self.facts(&held, &bound, Some(index)).delivered;
        if !self.says_limit(id, &start) || delivered() {
            return false;
        }
        self.record_limit(id, &start);
        self.goes_on(id, index, &start);
        true
    }

    /// Whether the record of `start`'s agent, which ran under an account,
    /// says that it stopped at a usage limit.
    fn says_limit(&self, id: &PlaceId, start: &StartHeld) -> bool {
        start.account.is_some()
            && self.agent(&start.program).is_some_and(|agent| {
                let folder = self.store.folder(id);
                matches!(agent.spent(&folder, &start.identity), Spent::Yes { .. })
            })
    }

    /// The place's own folder, where the start under `identity`, which is
    /// over, kept its record: for what its agent left there that comes
    /// after its end. Refused where the folder holds no record of such a
    /// start.
    pub fn folder_after(&self, place: &PlaceId, identity: &str) -> Result<String, String> {
        self.record_after(place, identity)
            .map(|_| self.store.folder(place))
            .ok_or_else(|| format!("no start of {place} is {identity}"))
    }

    /// The identity that `identity` gives and the record that its start
    /// left in the place's folder, none where none stands.
    fn record_after(&self, place: &PlaceId, identity: &str) -> Option<(Identity, StartRecord)> {
        let identity = Identity::read(identity)?;
        let path = crate::record_path(&self.store.folder(place), &identity);
        let text = self.store.read_file(place, &path)?;
        Some((identity, serde_json::from_str(&text).ok()?))
    }

    /// Marks the account that the start under `identity`, which is over,
    /// ran under spent, where its agent's record says that it reached its
    /// limit. A limit is the account's, whatever became of the start: it
    /// can be told after the start's exit was judged, and after another
    /// start took its stage. The next settle moves its stage on where it
    /// still waits ([`Engine::limit_after`]).
    pub fn limit_told(&self, place: &PlaceId, identity: &str) {
        let Some((identity, record)) = self.record_after(place, identity) else {
            return;
        };
        let Some(held) = self.store.read(place).map(|read| read.state) else {
            return;
        };
        let mut starts = held.stages.iter().filter_map(|stage| stage.start.as_ref());
        if let Some(start) = starts.clone().find(|start| start.identity == identity) {
            if !unsettled(&held, start) {
                self.record_limit(place, start);
            }
            return;
        }
        // A later start took its place: its own record names its account,
        // and the place's starts the pool that declares it.
        let account = starts.find_map(|start| {
            let account = AccountHeld {
                name: record.account.clone()?,
                ..start.account.clone()?
            };
            self.declared(&account).map(|_| account)
        });
        let Some((account, agent)) = account.zip(self.agent(&record.program)) else {
            return;
        };
        let folder = self.store.folder(place);
        if let Spent::Yes { until, words } = agent.spent(&folder, &identity) {
            // When it began is no longer held, so it renews no pause.
            self.record_spent(&account, until, &words, 0);
        }
    }

    /// Starts the stage at `index` again, whose agent of `start` stopped at
    /// its account's limit and ended.
    fn goes_on(&self, id: &PlaceId, index: usize, start: &StartHeld) {
        let identity = &start.identity;
        let words = self.store.read(id).map_or_else(
            || StartReason::Spent.words(),
            |read| StartReason::Spent.after(&read.state, start),
        );
        {
            let _room = self.host.room();
            let order = self.queue().next_order();
            self.ask(
                id,
                WaitsAgain {
                    identity: identity.clone(),
                    limit_over: true,
                    order,
                    words: Some(words.clone()),
                    carry: Some(CarryFrom {
                        start: identity.clone(),
                        cause: CarryCause::Spent,
                        carry: true,
                        why: None,
                        resumed_by: None,
                    }),
                },
            );
        }
        // The ended agent's exit its watch heard is written once its stage
        // no longer runs it, so it holds no room and no place.
        self.record_of(id, Some(identity));
        self.start_stage(id, index, Some(words));
    }
}

/// Whether the agent of `start` was read begun without its settings, so
/// what it says of a limit is not of the start's account.
fn unsettled(held: &HeldState, start: &StartHeld) -> bool {
    let of = |read: &UnsettledStart| read.stage == start.identity.stage && read.start == start.n;
    held.unsettled.iter().any(of)
}
