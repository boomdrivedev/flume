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
//! same, and the stage it left never begun or lost waits for room from
//! then, so the host's next settle starts it whatever else is pending. The
//! limit of an agent that began without its start's settings is no limit of
//! the start's account, and a stage whose caller stopped its agent goes on
//! for none (a-stop-ends-the-agent-and-nothing-else).

use crate::accounts::{full_until, spent_until, Reading, Readings};
use crate::joined::SharedState;
use crate::machine::asks::runs::WaitsAgain;
use crate::reading::AgentReading;
use crate::start::{StartReason, Starts};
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
    /// whose agent's record shows no usage limit, or that its caller asked
    /// to stop, is left to the reading of its end.
    pub(crate) fn read_spent(
        &self,
        id: &PlaceId,
        held: &HeldState,
        index: usize,
        start: &StartHeld,
        reading: &AgentReading,
        delivered: impl FnOnce() -> bool,
    ) -> bool {
        if !self.record_limit(id, held, start) || start.stop_asked {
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
        self.goes_on(id, index, start)
    }

    /// Records the account of `start` spent where its agent's record says
    /// that it reached a usage limit ([`Engine::limit_reached`]), and answers
    /// whether it says so.
    pub(crate) fn record_limit(&self, id: &PlaceId, held: &HeldState, start: &StartHeld) -> bool {
        let Some((account, until, words)) = self.limit_reached(id, held, start) else {
            return false;
        };
        self.record_spent(account, until, &words, start.started_at);
        true
    }

    /// The usage limit that the record of `start`'s agent says it reached:
    /// the start's account, its reset where the record names one, and the
    /// words. None of a start under no account, and none where the agent
    /// began without its start's settings, since it can have run under
    /// another account
    /// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
    fn limit_reached<'a>(
        &self,
        id: &PlaceId,
        held: &HeldState,
        start: &'a StartHeld,
    ) -> Option<(&'a AccountHeld, Option<Seconds>, String)> {
        let account = start.account.as_ref()?;
        let (until, words) = self.limit_under(id, held, &start.identity, &start.program)?;
        Some((account, until, words))
    }

    /// The reset and the words of the usage limit that the agent of the
    /// start `identity`, of the program `program`, says it reached under
    /// that start's settings; none where it began without them, as the place
    /// holds it or as the agent's own record says, which can come later than
    /// the place's reading of its exit.
    fn limit_under(
        &self,
        id: &PlaceId,
        held: &HeldState,
        identity: &Identity,
        program: &str,
    ) -> Option<(Option<Seconds>, String)> {
        let agent = self.agent(program)?;
        let Spent::Yes { until, words } = agent.spent(&self.store.folder(id), identity) else {
            return None;
        };
        let of =
            |read: &UnsettledStart| read.stage == identity.stage && read.start == identity.start;
        let otherwise = held.unsettled.iter().any(of)
            || self.said_otherwise(agent.as_ref(), id, identity).is_some();
        (!otherwise).then_some((until, words))
    }

    /// The step of the stage at `index`, closed never begun or lost by its
    /// agent's exit, whose agent's record says since that it stopped at its
    /// account's usage limit ([`Engine::limit_left`]). The stage goes on as
    /// it would have, had the limit come first. True when it went on.
    pub(crate) fn limit_after(&self, id: &PlaceId, index: usize) -> bool {
        self.limit_left(id, index).is_some_and(|(held, start)| {
            self.record_limit(id, &held, &start);
            self.goes_on(id, index, &start)
        })
    }

    /// The state of the place and the start of its stage at `index`, closed
    /// never begun or lost by its agent's exit, where that agent's record
    /// says that it stopped at its account's usage limit and the stage may go
    /// on for it. One that delivered, whose caller asked to stop it, whose
    /// agent began without its settings, or whose pane holds an agent left
    /// for a person waits for its caller.
    fn limit_left(&self, id: &PlaceId, index: usize) -> Option<(SharedState, StartHeld)> {
        let held = self.store.read(id)?.state;
        let stage = &held.stages[index];
        if held.phase != Phase::Live
            || !crate::chart::works(&held, index)
            || !matches!(stage.state, StageState::NeverBegun | StageState::Lost)
            || stage.end.as_ref().is_some_and(|end| end.left_in_pane)
        {
            return None;
        }
        let start = stage
            .start
            .clone()
            .filter(|start| start.exited() && !start.command && !start.stop_asked)?;
        self.limit_reached(id, &held, &start)?;
        let bound = self.bound(&held.place).ok()?;
        let delivered = !held.declared(index).talk()
            && self.facts(&held, &bound, Some(index)).delivered
            && !self.lost_in_turn(&held, index, &start, true);
        (!delivered).then_some((held, start))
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

    /// Marks the account that the start under `identity` ran under spent,
    /// where its agent's record says that it reached its limit. A limit is
    /// the account's, whatever became of the start: it can be told after its
    /// caller stopped it, after its exit was judged, and after another start
    /// took its stage. A stage that the start left never begun or lost
    /// ([`Engine::limit_left`]) waits for room from now on, in the place's own
    /// events. So the host's next settle starts it under another account,
    /// also where nobody asks for a settle of the place and nothing else of
    /// it is pending. Or why the store refused that wait, and the limit is to
    /// be told again.
    pub fn limit_told(&self, place: &PlaceId, identity: &str) -> Result<(), String> {
        let Some((identity, record)) = self.record_after(place, identity) else {
            return Ok(());
        };
        let Some(held) = self.store.read(place).map(|read| read.state) else {
            return Ok(());
        };
        if let Some(index) = held.index_of(&identity) {
            if let Some(start) = &held.stages[index].start {
                self.record_limit(place, &held, start);
            }
            return match self.limit_left(place, index) {
                Some((held, start)) => self.waits_after(place, &held, &start).map(drop),
                None => Ok(()),
            };
        }
        // A later start took its place: its own record names its account,
        // and the place's starts the pool that declares it.
        let mut starts = held.stages.iter().filter_map(|stage| stage.start.as_ref());
        let account = starts.find_map(|start| {
            let account = AccountHeld {
                name: record.account.clone()?,
                ..start.account.clone()?
            };
            self.declared(&account).map(|_| account)
        });
        let limit = self.limit_under(place, &held, &identity, &record.program);
        if let Some((account, (until, words))) = account.zip(limit) {
            // When it began is no longer held, so it renews no pause.
            self.record_spent(&account, until, &words, 0);
        }
        Ok(())
    }

    /// Has the stage of `start`, whose agent stopped at its account's limit
    /// and ended, wait for room with [`StartReason::Spent`]'s words, to carry
    /// that agent's conversation. It answers whether the stage waits so, or
    /// why the store refused it.
    fn waits_after(
        &self,
        id: &PlaceId,
        held: &HeldState,
        start: &StartHeld,
    ) -> Result<bool, String> {
        let identity = &start.identity;
        let _room = self.host.room();
        let order = self.queue().next_order();
        let waits = WaitsAgain {
            identity: identity.clone(),
            limit_over: true,
            order,
            words: Some(StartReason::Spent.after(held, start)),
            carry: Some(CarryFrom {
                start: identity.clone(),
                cause: CarryCause::Spent,
                carry: true,
                why: None,
                resumed_by: None,
            }),
        };
        Ok(self.ask_or_why(id, waits)?.unwrap_or(false))
    }

    /// Starts the stage at `index` again, whose agent of `start` stopped at
    /// its account's limit and ended. True when the stage moved.
    fn goes_on(&self, id: &PlaceId, index: usize, start: &StartHeld) -> bool {
        let Some(held) = self.store.read(id).map(|read| read.state) else {
            return false;
        };
        match self.waits_after(id, &held, start) {
            Ok(true) => {}
            Ok(false) => return false,
            Err(why) => self.log(&why),
        }
        // The ended agent's exit its watch heard is written once its stage
        // no longer runs it, so it holds no room and no place.
        self.record_of(id, Some(&start.identity));
        let words = StartReason::Spent.after(&held, start);
        self.start_stage(id, index, Some(words));
        true
    }
}
