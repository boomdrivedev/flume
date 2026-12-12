//! A pool's accounts as the queue reads them under the room lock: each
//! account's agents of flume's running and when the latest of them
//! started, its spent mark where the host's own document records it
//! spent, its reading as that document holds it, the windows its agent
//! program last reported in a session flume started, and the threshold
//! that reading holds it past, and the choice of an account at a start,
//! the strategy over the usable accounts in order, an account usable only
//! where its program can run the stage. A [`Hold`] decides until when a
//! reading past its threshold, or a spent mark, holds its account: until
//! its reset, or for an hour from its mark, whichever comes first, and
//! then while the one start that tries it runs with nothing renewed
//! (an-account-past-its-threshold-takes-no-new-start,
//! a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).

use crate::room::Queue;
use crate::settings::{cannot_run, refused, RunsOn};
use crate::{Engine, Past, ReadingStatus, WindowStatus};
use flume_seams::*;
use std::collections::BTreeMap;

/// The whole percentage of a window past which an account takes no new
/// start, where its pool states none: the whole window, so an account is
/// used to its limit unless its pool says less
/// (an-account-past-its-threshold-takes-no-new-start).
pub const THRESHOLD: u32 = 100;

/// How long a hold stands from its mark, a reading's `taken_at` or a
/// spent mark's `recorded_at`, before flume may start one agent on its
/// account, whose report or record renews it
/// (an-account-past-its-threshold-takes-no-new-start,
/// a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
pub const TRIED_AFTER: Seconds = 60 * 60;

/// How long a reading is fresh from when flume took it, by the host's
/// clock.
pub const FRESH: Seconds = 15 * 60;

/// Why an account whose program's profile builds no windows, or that no
/// profile binds, has no reading.
pub const NO_WINDOWS: &str = "its program's profile gives no windows";

/// Why an account of a program whose profile builds windows has no
/// reading: no session flume started has reported them for it
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
pub const NONE_REPORTED: &str = "no session flume started has reported its windows";

/// A pool as the queue reads it: its strategy, its threshold,
/// [`THRESHOLD`] where it states none, and its accounts in order.
#[derive(Clone, Debug)]
pub(crate) struct PoolRoom {
    pub strategy: Strategy,
    pub threshold: u32,
    pub accounts: Vec<AccountRoom>,
}

/// An account of a pool: as the configuration declares it, flume's agents
/// running on it and when the latest of them started, none where none
/// runs, its spent mark, none where it is not spent at the host's clock,
/// the words in which flume read no reset where that mark is the hour,
/// and its reading, with the host's clock and its pool's threshold,
/// [`THRESHOLD`] where the pool states none, the queue read it at.
#[derive(Clone, Debug)]
pub(crate) struct AccountRoom {
    pub account: Account,
    pub running: u32,
    pub latest: Option<Seconds>,
    pub spent: Option<Hold>,
    pub spent_unread: Option<String>,
    pub reading: Reading,
    pub threshold: u32,
    pub now: Seconds,
}

/// An account's reading as the queue reads it from the account's own
/// document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Reading {
    /// The document holds none, with why: [`NO_WINDOWS`] or
    /// [`NONE_REPORTED`].
    None(String),
    /// The reading flume took from a session it started, as the document
    /// holds it.
    Taken(AccountReading),
}

/// Whether the window's reset has passed at `now`: it names one at `now`
/// or before. Its use then reads as none until a newer reading gives it
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
pub(crate) fn reset_passed(window: &UsageWindow, now: Seconds) -> bool {
    window.resets_at.is_some_and(|resets_at| resets_at <= now)
}

/// The window's use now in hundredths of a percent: none where its reset
/// has passed at `now`, its `used` otherwise.
pub(crate) fn used_now(window: &UsageWindow, now: Seconds) -> u32 {
    if reset_passed(window, now) {
        0
    } else {
        window.used
    }
}

/// When flume took the reading, a time later than `now` read as `now`.
fn taken_at(reading: &AccountReading, now: Seconds) -> Seconds {
    reading.taken_at.min(now)
}

/// Whether the reading is fresh at `now`: less than [`FRESH`] past when
/// flume took it.
pub(crate) fn fresh(reading: &AccountReading, now: Seconds) -> bool {
    now < taken_at(reading, now).saturating_add(FRESH)
}

/// A hold on an account, a reading past its threshold or a spent mark:
/// when it ends, and when its one start is due, [`TRIED_AFTER`] from its
/// mark, where that comes before its end. It holds before that, and from
/// then while the one start that tries it runs and has renewed nothing.
/// The choice, the soonest time, a move and status each read it, so one
/// rule says until when an account is held
/// (an-account-past-its-threshold-takes-no-new-start,
/// a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Hold {
    pub until: Seconds,
    pub due: Option<Seconds>,
}

impl Hold {
    /// The hold until `until` of a mark made at `mark`, a mark later than
    /// `now` read as `now`.
    pub fn of(mark: Seconds, until: Seconds, now: Seconds) -> Hold {
        let due = mark.min(now).saturating_add(TRIED_AFTER);
        Hold {
            until,
            due: (due < until).then_some(due),
        }
    }

    /// When its one start went: `latest`, when the latest of flume's
    /// agents running on its account started, where its one start is due
    /// at `now` and `latest` came at or after that time. Nothing renewed
    /// the hold since: a renewal marks it after that start, so its due
    /// time is after it.
    pub fn tried(&self, now: Seconds, latest: Option<Seconds>) -> Option<Seconds> {
        let due = self.due.filter(|due| *due <= now)?;
        latest.filter(|latest| *latest >= due)
    }

    /// Whether it holds its account at `now`: before its end, and before
    /// its one start is due or while that start is out.
    pub fn holds(&self, now: Seconds, latest: Option<Seconds>) -> bool {
        now < self.until
            && (self.due.is_none_or(|due| now < due) || self.tried(now, latest).is_some())
    }

    /// When it next lets a start take its account: when its one start is
    /// due while that start is not out, its end otherwise.
    pub fn back(&self, now: Seconds, latest: Option<Seconds>) -> Seconds {
        match self.due {
            Some(due) if self.tried(now, latest).is_none() => due,
            _ => self.until,
        }
    }
}

/// The hold of `window` of `reading` past `threshold`, a whole
/// percentage, at `now`, where its use now is at the threshold or past
/// it: until its reset, its one start due when the reading is an hour
/// old where that comes first, or, where it names no reset, until the
/// reading stops being fresh, while it is; none otherwise
/// (an-account-past-its-threshold-takes-no-new-start).
pub(crate) fn hold_of(
    reading: &AccountReading,
    window: &UsageWindow,
    threshold: u32,
    now: Seconds,
) -> Option<Hold> {
    if used_now(window, now) < threshold.saturating_mul(100) {
        return None;
    }
    let taken = taken_at(reading, now);
    let until = match window.resets_at {
        Some(resets_at) => resets_at,
        None if fresh(reading, now) => taken.saturating_add(FRESH),
        None => return None,
    };
    Some(Hold::of(taken, until, now))
}

/// The hold of what holds an account past its threshold.
pub(crate) fn past_hold(past: &Past) -> Hold {
    Hold {
        until: past.until,
        due: past.due,
    }
}

/// What holds the account whose reading is `reading` past `threshold` at
/// `now` by that reading, whether or not its one start is due: of the
/// windows that hold it, the one that holds it latest, equals in the
/// reading's order, with when its one start is due; none where none
/// holds it.
pub(crate) fn past(reading: &AccountReading, threshold: u32, now: Seconds) -> Option<Past> {
    reading
        .windows
        .iter()
        .filter_map(|window| {
            hold_of(reading, window, threshold, now).map(|hold| Past {
                window: window.name.clone(),
                until: hold.until,
                due: hold.due,
            })
        })
        .fold(None, |latest: Option<Past>, past| match latest {
            Some(latest) if latest.until >= past.until => Some(latest),
            _ => Some(past),
        })
}

/// What the account whose reading is `reading` has left at `now`, in
/// hundredths of a percent: 10000 less the most use now of its windows,
/// for a fresh reading with a window; none otherwise.
pub(crate) fn left(reading: &AccountReading, now: Seconds) -> Option<u32> {
    if !fresh(reading, now) {
        return None;
    }
    reading
        .windows
        .iter()
        .map(|window| used_now(window, now))
        .max()
        .map(|most| 10_000u32.saturating_sub(most))
}

impl AccountRoom {
    /// What holds it past its threshold by its reading, whether or not
    /// its one start is due, none where nothing does.
    pub fn past(&self) -> Option<Past> {
        match &self.reading {
            Reading::Taken(reading) => past(reading, self.threshold, self.now),
            Reading::None(_) => None,
        }
    }

    /// Whether its spent mark holds it now.
    fn spent_holds(&self) -> bool {
        self.spent
            .is_some_and(|spent| spent.holds(self.now, self.latest))
    }

    /// What holds it past its threshold now, none where nothing does or
    /// its one start is due and not out.
    fn past_holds(&self) -> Option<Hold> {
        self.past()
            .map(|past| past_hold(&past))
            .filter(|hold| hold.holds(self.now, self.latest))
    }

    /// When its spent mark's one start is due, where that comes before
    /// the time it is spent until.
    pub fn spent_due(&self) -> Option<Seconds> {
        self.spent.and_then(|spent| spent.due)
    }

    /// When the one start that tries it went, where that start's agent
    /// runs and has renewed neither its reading past its threshold nor
    /// its spent mark; none otherwise.
    pub fn tried(&self) -> Option<Seconds> {
        self.spent
            .into_iter()
            .chain(self.past().map(|past| past_hold(&past)))
            .find_map(|hold| hold.tried(self.now, self.latest))
    }

    /// Its reading as status gives it: when flume took it and how old it
    /// is, from which agent and session, whether it is fresh, and each
    /// window with its
    /// use now, whether its reset has passed and whether it holds the
    /// account past its threshold, as the choice reads it; or why it has
    /// none.
    pub fn reading_status(&self) -> Option<ReadingStatus> {
        Some(match &self.reading {
            Reading::None(why) => ReadingStatus::Unread {
                unread: why.clone(),
            },
            Reading::Taken(reading) => ReadingStatus::Read {
                read_at: reading.taken_at,
                age: self.now - taken_at(reading, self.now),
                agent: reading.agent.clone(),
                session: reading.session.clone(),
                fresh: fresh(reading, self.now),
                windows: reading
                    .windows
                    .iter()
                    .map(|window| WindowStatus {
                        name: window.name.clone(),
                        used: used_now(window, self.now),
                        resets_at: window.resets_at,
                        reset: reset_passed(window, self.now),
                        past: hold_of(reading, window, self.threshold, self.now).is_some(),
                    })
                    .collect(),
            },
        })
    }

    /// What it has left by a fresh reading, none where it has none.
    pub fn left(&self) -> Option<u32> {
        match &self.reading {
            Reading::Taken(reading) => left(reading, self.now),
            Reading::None(_) => None,
        }
    }

    /// Why the account cannot take a start now, none where it can: spent,
    /// past its threshold, or at its own bound. A spent mark or a reading
    /// past its threshold an hour old lets one start take it, and none
    /// other while that start's agent runs and has renewed nothing.
    pub fn short(&self) -> Option<MoveWhy> {
        if self.spent_holds() {
            return Some(MoveWhy::Spent);
        }
        if self.past_holds().is_some() {
            return Some(MoveWhy::Threshold);
        }
        self.account
            .agents
            .is_some_and(|bound| self.running >= bound)
            .then_some(MoveWhy::Full)
    }

    /// Whether a start of a stage that `programs` can run may take it:
    /// not spent, not past its threshold, under its own bound, and running
    /// one of them.
    pub fn usable(&self, programs: &[String]) -> bool {
        programs.contains(&self.account.program) && self.short().is_none()
    }

    /// The move of `on` off it to `to` at `at`, where it cannot take a
    /// start now, with why, `carried` as a stage's move after its agent
    /// stopped at the usage limit gives it, and, off an account past its
    /// threshold, the window that holds it and when that window stops
    /// holding it; none where it can take a start.
    pub fn move_off(
        &self,
        on: MoveOn,
        to: &str,
        at: Seconds,
        carried: Option<bool>,
    ) -> Option<AccountMove> {
        let why = self.short()?;
        let past = match why {
            MoveWhy::Threshold => self.past(),
            MoveWhy::Spent | MoveWhy::Full => None,
        };
        let (window, until) =
            past.map_or((None, None), |past| (Some(past.window), Some(past.until)));
        Some(AccountMove {
            on,
            from: self.account.name.clone(),
            to: to.to_string(),
            why,
            at,
            carried,
            window,
            until,
        })
    }

    /// The account as a stream that states `threshold` on its pool's
    /// accounts reads it: a copy held past `threshold` by the same rule
    /// as past its pool's
    /// (a-stream-may-hold-its-own-threshold-below-its-pools).
    pub fn held_at(&self, threshold: u32) -> AccountRoom {
        AccountRoom {
            threshold,
            ..self.clone()
        }
    }

    /// When it is back: the latest of the times its spent mark and what
    /// holds it past its threshold next let a start take it, each while it
    /// holds; none where it is only full.
    pub fn back(&self) -> Option<Seconds> {
        self.spent
            .filter(|_| self.spent_holds())
            .into_iter()
            .chain(self.past_holds())
            .map(|hold| hold.back(self.now, self.latest))
            .max()
    }
}

/// What a start of a pool's stage may take.
pub(crate) enum Usable {
    /// An account of the pool runs a program that can run the stage and
    /// may take it.
    Some,
    /// No account of the pool runs a program that can run the stage.
    NoProgram,
    /// Every account of the pool that runs a program that can run the
    /// stage is spent, past its threshold or full; the soonest time one is
    /// back, none where each is only full.
    None(Option<Seconds>),
}

impl PoolRoom {
    /// The pool's accounts that run one of `programs`.
    fn running_any<'a>(&'a self, programs: &'a [String]) -> impl Iterator<Item = &'a AccountRoom> {
        self.accounts
            .iter()
            .filter(move |room| programs.contains(&room.account.program))
    }

    /// Whether the pool holds an account that runs one of `programs`, the
    /// programs that can run a stage, spent, full or neither.
    pub fn runs(&self, programs: &[String]) -> bool {
        self.running_any(programs).next().is_some()
    }

    /// Whether a start of a stage that `programs` can run may take an
    /// account of the pool, the soonest time one is back counting only
    /// accounts of them.
    pub fn usable(&self, programs: &[String]) -> Usable {
        if !self.runs(programs) {
            return Usable::NoProgram;
        }
        if self.accounts.iter().any(|room| room.usable(programs)) {
            return Usable::Some;
        }
        Usable::None(
            self.running_any(programs)
                .filter_map(AccountRoom::back)
                .min(),
        )
    }

    /// The account the strategy chooses for a start of a stage that
    /// `programs` can run, over every usable account of any of them in
    /// the pool's order: under fill-first the first usable in order; under
    /// least-busy the usable one with fewest of flume's agents, equals in
    /// order; under most-left the usable one with the most left by a fresh
    /// reading, then each with no fresh reading, equals in either by
    /// fewest of flume's agents and then in order, so that with no fresh
    /// reading anywhere it chooses as least-busy does.
    pub fn strategy(&self, programs: &[String]) -> Option<&AccountRoom> {
        let mut usable = self.accounts.iter().filter(|room| room.usable(programs));
        match self.strategy {
            Strategy::FillFirst => usable.next(),
            Strategy::LeastBusy => {
                usable.fold(None, |least: Option<&AccountRoom>, room| match least {
                    Some(least) if least.running <= room.running => Some(least),
                    _ => Some(room),
                })
            }
            Strategy::MostLeft => {
                let rank = |room: &AccountRoom| {
                    let left = room.left();
                    (left.is_some(), left, std::cmp::Reverse(room.running))
                };
                usable.fold(None, |most: Option<&AccountRoom>, room| match most {
                    Some(most) if rank(most) >= rank(room) => Some(most),
                    _ => Some(room),
                })
            }
        }
    }

    pub fn account(&self, name: &str) -> Option<&AccountRoom> {
        self.accounts.iter().find(|room| room.account.name == name)
    }

    /// The pool as a stream that states `threshold` on its accounts reads
    /// it: a copy whose threshold, and every account's, is `threshold`,
    /// so one rule holds an account past either
    /// (a-stream-may-hold-its-own-threshold-below-its-pools).
    pub fn held_at(&self, threshold: u32) -> PoolRoom {
        PoolRoom {
            strategy: self.strategy,
            threshold,
            accounts: self
                .accounts
                .iter()
                .map(|room| room.held_at(threshold))
                .collect(),
        }
    }

    pub fn account_mut(&mut self, name: &str) -> Option<&mut AccountRoom> {
        self.accounts
            .iter_mut()
            .find(|room| room.account.name == name)
    }
}

/// The account a start takes, as the queue under the room lock finds its
/// pool (flume-chooses-an-account-at-each-start-under-the-room-lock).
pub(crate) enum Choice {
    /// Neither the stream nor the host names a pool: the agent runs under
    /// no account
    /// (accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one).
    NoPool,
    /// The account chosen, and how.
    Chose { held: AccountHeld, account: Account },
    /// No account of the pool is usable: the stage waits for room.
    Wait,
    /// The pool named is not declared, naming it.
    Undeclared(String),
    /// The pool holds no account that runs the stage's program, in
    /// [`no_account`]'s words: the stage is refused, since no room the
    /// pool gives could start it.
    NoAccount(String),
}

/// The programs that can run a stage, as the choice of its account reads
/// them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Programs {
    /// The one a layer names, none where its settings name none; or, where
    /// no layer above flume's default names one, each program of its
    /// pool's accounts that can run it, in the pool's order.
    pub able: Vec<String>,
    /// Whether a layer above flume's default names the program, or, before
    /// a stage reads its pool, the program its settings resolve.
    pub named: bool,
    /// Where no layer names one, each program of its pool's accounts that
    /// cannot run it, with the words that refuse it.
    pub refused: Vec<(String, String)>,
}

impl Programs {
    /// The program a layer names, none where the settings name none.
    pub fn named(program: Option<&str>) -> Programs {
        Programs {
            able: program.map(str::to_string).into_iter().collect(),
            named: true,
            refused: vec![],
        }
    }

    /// The programs of a pool, as `runs` read each of them, for a stage
    /// whose layers name none.
    pub fn of_pool(runs: &RunsOn) -> Programs {
        Programs {
            able: runs
                .iter()
                .filter(|(_, resolution)| resolution.is_ok())
                .map(|(program, _)| program.clone())
                .collect(),
            named: false,
            refused: refused(runs),
        }
    }
}

/// Why a stage whose agent runs `program` cannot start on the pool `pool`,
/// which holds no account of that program: the words a launch and a start
/// refuse it in.
pub(crate) fn no_account(stage: &str, pool: &str, program: &str) -> String {
    format!(
        "the stage {stage}'s agent runs {program}, and the pool {pool} holds no account of {program}, so no room it gives could start it (145)"
    )
}

impl Engine {
    /// The account a start of `place`'s stage `stage` takes, among the
    /// accounts whose program is one of `programs`, those that can run it:
    /// the intent's affinity's for its program while it is usable, else
    /// the strategy's choice over its pool's usable accounts of any of
    /// them, in order; and, where the strategy chose an account of that
    /// program because the affinity's was spent, past its threshold or
    /// full, the intent's move to it for that program, off a threshold
    /// with the window and its end, unless it is an account the affinity
    /// for that program once left. The program is the one a layer names,
    /// or, where no layer above flume's default names one, the program the
    /// intent's last agent ran while it can run the stage. A program the
    /// affinity keeps no account for moves nothing, a start on another
    /// program moves nothing, and a pool that holds no account of any of
    /// `programs` refuses the stage, in [`no_account`]'s words for a named
    /// program and [`cannot_run`]'s for none
    /// (flume-chooses-an-account-at-each-start-under-the-room-lock). A start that carries a conversation lost with its
    /// terminal or its host takes `conversation`, the account its lost
    /// start ran under, first, where the pool declares it under the same
    /// pool, of one of `programs` and usable, moving no intent's affinity
    /// by it.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn choose_account(
        &self,
        place: &PlaceRecord,
        stage: &str,
        programs: &Programs,
        affinity: Option<&Affinity>,
        conversation: Option<&AccountHeld>,
        queue: &Queue,
        now: Seconds,
    ) -> (Choice, Option<AccountMove>) {
        let stream = &place.stream.name;
        let Some((pool, room)) = queue.stream_pool(stream) else {
            return (Choice::NoPool, None);
        };
        let Some(room) = room else {
            return (
                Choice::Undeclared(format!(
                    "the pool {pool} the stream {stream} takes its accounts from is not declared by the host's configuration"
                )),
                None,
            );
        };
        let able = &programs.able;
        let last = if programs.named {
            let Some(program) = able.first() else {
                return (Choice::Wait, None);
            };
            if !room.runs(able) {
                return (Choice::NoAccount(no_account(stage, pool, program)), None);
            }
            Some(program.clone())
        } else {
            if !room.runs(able) {
                return (
                    Choice::NoAccount(cannot_run(stage, pool, &programs.refused)),
                    None,
                );
            }
            affinity
                .and_then(|affinity| affinity.last.clone())
                .filter(|last| able.contains(last))
        };
        let room = room.as_ref();
        let kept = last
            .as_ref()
            .zip(affinity)
            .and_then(|(last, affinity)| affinity.accounts.get(last))
            .filter(|kept| kept.pool == pool)
            .and_then(|kept| room.account(&kept.account));
        let chose = |chosen: &AccountRoom, from| Choice::Chose {
            held: AccountHeld {
                pool: pool.to_string(),
                name: chosen.account.name.clone(),
                from,
            },
            account: chosen.account.clone(),
        };
        let holds = conversation
            .filter(|held| held.pool == pool)
            .and_then(|held| room.account(&held.name))
            .filter(|holds| holds.usable(able));
        if let Some(holds) = holds {
            return (chose(holds, AccountFrom::Conversation), None);
        }
        let of_last = |room: &AccountRoom| last.as_ref() == Some(&room.account.program);
        if let Some(kept) = kept.filter(|kept| of_last(kept) && kept.usable(able)) {
            return (chose(kept, AccountFrom::Affinity), None);
        }
        let Some(chosen) = room.strategy(able) else {
            return (Choice::Wait, None);
        };
        let moved = kept
            .zip(affinity)
            .zip(last.as_ref())
            .filter(|_| of_last(chosen))
            .and_then(|((kept, affinity), last)| {
                if affinity.left(last, &chosen.account.name) {
                    return None;
                }
                kept.move_off(
                    MoveOn::Intent {
                        program: Some(last.clone()),
                    },
                    &chosen.account.name,
                    now,
                    None,
                )
            });
        (chose(chosen, AccountFrom::Strategy), moved)
    }

    /// The intent's affinity after a start of `place` whose agent runs
    /// `program` under `account`: written at the intent's first start
    /// with a pool, its account for `program` kept at the first start on
    /// `program` and moved by `moved`, every other program's as it stands,
    /// its last program `program`, and no longer gone.
    pub(crate) fn affinity_after(
        &self,
        place: &PlaceRecord,
        program: &str,
        account: &AccountHeld,
        moved: Option<&AccountMove>,
    ) {
        let kept = AffinityAccount {
            pool: account.pool.clone(),
            account: account.name.clone(),
        };
        self.write_affinity(&place.intent, |standing| {
            let mut affinity = standing.unwrap_or_else(|| Affinity {
                stream: place.stream.name.clone(),
                accounts: BTreeMap::new(),
                moves: vec![],
                gone: None,
                pool: None,
                account: None,
                last: None,
            });
            if let Some(moved) = moved {
                affinity.stream = place.stream.name.clone();
                affinity.accounts.insert(
                    program.to_string(),
                    AffinityAccount {
                        account: moved.to.clone(),
                        ..kept.clone()
                    },
                );
                affinity.moves.push(moved.clone());
            }
            affinity
                .accounts
                .entry(program.to_string())
                .or_insert_with(|| kept.clone());
            affinity.last = Some(program.to_string());
            affinity.gone = None;
            Some(affinity)
        });
    }
}

impl Engine {
    /// Why the account `account` has no reading: its program's profile
    /// gives no windows, or no profile binds its program, else no session
    /// flume started has reported them; nothing is asked of the program.
    pub(crate) fn no_reading(&self, account: &Account) -> String {
        match self.agent(&account.program) {
            Some(agent) if agent.reports_windows() == Offered::Offered => NONE_REPORTED.into(),
            _ => NO_WINDOWS.into(),
        }
    }
}

impl Engine {
    /// Refuses a launch's stage `stage` of a place in `stream` whose
    /// agent runs `program` where the pool the host's configuration names
    /// for the stream, as it stands now, declares no account of that
    /// program; a stream with no pool, or with one the host does not
    /// declare, is refused nothing here.
    pub(crate) fn pool_runs(
        &self,
        stream: &str,
        stage: &str,
        program: Option<&str>,
    ) -> Result<(), String> {
        let (Some(named), Some(program)) = (self.host.pool_for(stream), program) else {
            return Ok(());
        };
        let Some(pool) = self.host.pool(&named.name) else {
            return Ok(());
        };
        if pool
            .accounts
            .iter()
            .any(|account| account.program == program)
        {
            return Ok(());
        }
        Err(no_account(stage, &named.name, program))
    }
}

impl Engine {
    /// The move of the stage at `index` from the account its last start
    /// ran under to `to`, in the same pool, where that account is spent,
    /// past its threshold or at its own bound now, off a threshold with
    /// the window and its end, with whether its conversation went with
    /// it, `carried`, where its agent stopped at its account's usage
    /// limit; none otherwise.
    pub(crate) fn stage_moved(
        &self,
        held: &HeldState,
        index: usize,
        to: Option<&AccountHeld>,
        carried: Option<bool>,
        queue: &Queue,
        now: Seconds,
    ) -> Option<AccountMove> {
        let to = to?;
        let stage = &held.stages[index];
        let from = stage.start.as_ref()?.account.as_ref()?;
        if from.pool != to.pool || from.name == to.name {
            return None;
        }
        queue
            .stream_account(&held.place.stream.name, &from.pool, &from.name)?
            .move_off(
                MoveOn::Stage {
                    stage: stage.name.clone(),
                },
                &to.name,
                now,
                carried,
            )
    }
}

/// How long an intent's affinity outlives its last place.
pub const AFFINITY_KEPT: Seconds = 60 * 60;

/// How often a write of an intent's affinity reads it again when its
/// version moved under it.
const TRIES: usize = 8;

impl Engine {
    fn intent_key(intent: &IntentKey) -> HostKey {
        HostKey::Intent {
            digest: intent.digest().to_string(),
        }
    }

    /// The intent's affinity and the version it was read at, none where
    /// it has none; one whose last place went an hour ago or more is
    /// removed by compare-and-set and read as none. A document written
    /// before an intent kept an account per program reads as the affinity
    /// for its account's program, as the host's configuration declares
    /// that account now, and with its stream alone where it declares it
    /// no more; it is written in the new shape at its next change.
    pub(crate) fn affinity(&self, intent: &IntentKey) -> Option<(u64, Affinity)> {
        let key = Self::intent_key(intent);
        let read = self.store.read_host(&key)?;
        let HostDocument::Intent(affinity) = read.document else {
            return None;
        };
        if let Some(gone) = affinity.gone {
            if self.host.now() >= gone.saturating_add(AFFINITY_KEPT) {
                self.store.write_host(&key, Some(read.version), None);
                return None;
            }
        }
        Some((read.version, self.folded(affinity)))
    }

    /// The intent's affinity as [`Engine::affinity`] reads it, one whose
    /// last place went an hour ago or more read as none and left as it
    /// stands, for a reader that writes nothing.
    pub(crate) fn affinity_unwritten(&self, intent: &IntentKey) -> Option<Affinity> {
        let read = self.store.read_host(&Self::intent_key(intent))?;
        let HostDocument::Intent(affinity) = read.document else {
            return None;
        };
        let expired = affinity
            .gone
            .is_some_and(|gone| self.host.now() >= gone.saturating_add(AFFINITY_KEPT));
        (!expired).then(|| self.folded(affinity))
    }

    /// A document written before an intent kept an account per program,
    /// its one account given its program, as the host's configuration
    /// declares the account in its pool now: the account kept for that
    /// program unless one is kept for it already, and every intent move
    /// with no program given it; the account dropped where the pool no
    /// longer declares it.
    fn folded(&self, mut affinity: Affinity) -> Affinity {
        let (Some(pool), Some(account)) = (affinity.pool.take(), affinity.account.take()) else {
            return affinity;
        };
        let program = self.host.pool(&pool).and_then(|declared| {
            declared
                .accounts
                .into_iter()
                .find(|declared| declared.name == account)
                .map(|declared| declared.program)
        });
        let Some(program) = program else {
            return affinity;
        };
        for moved in &mut affinity.moves {
            if let MoveOn::Intent {
                program: none @ None,
            } = &mut moved.on
            {
                *none = Some(program.clone());
            }
        }
        affinity
            .accounts
            .entry(program)
            .or_insert(AffinityAccount { pool, account });
        affinity
    }

    /// Writes the intent's affinity as `change` makes it of what stands,
    /// none where none stands, by compare-and-set, reading it again where
    /// its version moved; `change` keeping it as it is writes nothing.
    pub(crate) fn write_affinity(
        &self,
        intent: &IntentKey,
        change: impl Fn(Option<Affinity>) -> Option<Affinity>,
    ) {
        let key = Self::intent_key(intent);
        for _ in 0..TRIES {
            let (at, standing) = match self.affinity(intent) {
                Some((version, affinity)) => (Some(version), Some(affinity)),
                None => (None, None),
            };
            let Some(next) = change(standing.clone()) else {
                return;
            };
            if standing.as_ref() == Some(&next) {
                return;
            }
            let at = at.or_else(|| self.store.read_host(&key).map(|read| read.version));
            if let Written::Written { .. } =
                self.store
                    .write_host(&key, at, Some(&HostDocument::Intent(next)))
            {
                return;
            }
        }
    }

    /// Marks the intent's affinity gone at the host's clock where no
    /// place of the intent but `leaving` still stands.
    pub(crate) fn intent_left(&self, intent: &IntentKey, leaving: &PlaceId) {
        let stands = self.store.read_every().iter().any(|read| {
            let held = &read.state;
            &held.place.id != leaving
                && held.place.intent.digest() == intent.digest()
                && !matches!(held.phase, Phase::Gone { .. } | Phase::Tidied { .. })
        });
        if stands {
            return;
        }
        let now = self.host.now();
        self.write_affinity(intent, |standing| {
            standing.map(|affinity| Affinity {
                gone: affinity.gone.or(Some(now)),
                ..affinity
            })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: Seconds = 1_000_000;

    fn window(name: &str, used: u32, resets_at: Option<Seconds>) -> UsageWindow {
        UsageWindow {
            name: name.into(),
            used,
            resets_at,
        }
    }

    /// A reading flume took at `taken_at` from a fix's code agent.
    fn taken(taken_at: Seconds, windows: Vec<UsageWindow>) -> AccountReading {
        AccountReading {
            taken_at,
            agent: "flume:r:fix--one:code:1".into(),
            session: Some("s-1".into()),
            windows,
        }
    }

    #[test]
    fn a_window_past_its_reset_reads_as_nothing_used() {
        let passed = window("5-hour", 9_500, Some(NOW - 3600));
        assert_eq!(used_now(&passed, NOW), 0);
        assert!(reset_passed(&passed, NOW));
        assert_eq!(used_now(&window("5-hour", 9_500, Some(NOW)), NOW), 0);
        assert!(reset_passed(&window("5-hour", 9_500, Some(NOW)), NOW));
        assert_eq!(
            used_now(&window("5-hour", 9_500, Some(NOW + 1)), NOW),
            9_500
        );
        assert!(!reset_passed(&window("5-hour", 9_500, Some(NOW + 1)), NOW));
        assert_eq!(used_now(&window("7-day", 9_500, None), NOW), 9_500);
        assert!(!reset_passed(&window("7-day", 9_500, None), NOW));
        let read = taken(NOW - 2 * 3600, vec![passed]);
        assert_eq!(past(&read, 90, NOW), None);
    }

    #[test]
    fn a_reading_is_fresh_for_fifteen_minutes_from_when_flume_took_it() {
        assert!(fresh(&taken(NOW - 120, vec![]), NOW));
        assert!(fresh(&taken(NOW - FRESH + 1, vec![]), NOW));
        assert!(!fresh(&taken(NOW - FRESH, vec![]), NOW));
        assert!(!fresh(&taken(NOW - 20 * 60, vec![]), NOW));
        assert!(fresh(&taken(NOW + 3600, vec![]), NOW), "a taken_at to come");
    }

    #[test]
    fn a_window_with_a_reset_holds_until_it_or_for_an_hour() {
        let monday = NOW + 3 * 24 * 3600;
        let read = taken(NOW, vec![window("7-day", 9_500, Some(monday))]);
        let held = Past {
            window: "7-day".into(),
            until: monday,
            due: Some(NOW + TRIED_AFTER),
        };
        assert_eq!(past(&read, 90, NOW), Some(held.clone()));
        assert_eq!(
            past(&read, 90, NOW + 3 * 3600),
            Some(held.clone()),
            "an old reading"
        );
        assert_eq!(past(&read, 90, monday), None);
        let hold = past_hold(&held);
        assert!(hold.holds(NOW + TRIED_AFTER - 1, None));
        assert!(!hold.holds(NOW + TRIED_AFTER, None), "its one start due");
        assert!(
            !hold.holds(NOW + TRIED_AFTER, Some(NOW + TRIED_AFTER - 1)),
            "an agent started before its one start was due"
        );
        assert!(
            hold.holds(NOW + TRIED_AFTER + 60, Some(NOW + TRIED_AFTER)),
            "its one start out"
        );
        assert_eq!(hold.back(NOW, None), NOW + TRIED_AFTER);
        assert_eq!(
            hold.back(NOW + TRIED_AFTER + 60, Some(NOW + TRIED_AFTER)),
            monday
        );
        let soon = taken(NOW, vec![window("5-hour", 9_500, Some(NOW + 1800))]);
        assert_eq!(
            past(&soon, 90, NOW),
            Some(Past {
                window: "5-hour".into(),
                until: NOW + 1800,
                due: None,
            }),
            "a reset before the hour"
        );
    }

    #[test]
    fn a_window_with_no_reset_holds_while_the_reading_is_fresh() {
        let read = taken(NOW, vec![window("weekly", 9_500, None)]);
        assert_eq!(
            past(&read, 90, NOW + 60),
            Some(Past {
                window: "weekly".into(),
                until: NOW + FRESH,
                due: None,
            })
        );
        assert_eq!(past(&read, 90, NOW + FRESH), None);
    }

    #[test]
    fn a_spent_mark_holds_until_its_reset_or_for_an_hour() {
        let monday = NOW + 3 * 24 * 3600;
        assert_eq!(
            Hold::of(NOW, monday, NOW),
            Hold {
                until: monday,
                due: Some(NOW + TRIED_AFTER),
            }
        );
        assert_eq!(
            Hold::of(NOW, NOW + TRIED_AFTER, NOW),
            Hold {
                until: NOW + TRIED_AFTER,
                due: None,
            },
            "the hour with no reset read"
        );
        assert_eq!(
            Hold::of(NOW + 600, monday, NOW).due,
            Some(NOW + TRIED_AFTER),
            "a mark to come"
        );
    }

    #[test]
    fn the_threshold_is_held_at_its_own_share() {
        let at = |used| taken(NOW, vec![window("5-hour", used, Some(NOW + 3600))]);
        assert_eq!(THRESHOLD, 100, "where a pool states none");
        assert!(past(&at(9_000), 90, NOW).is_some(), "90% at 90");
        assert!(past(&at(8_999), 90, NOW).is_none(), "89.99% at 90");
        assert!(past(&at(9_900), 100, NOW).is_none(), "99% at 100");
        assert!(past(&at(10_000), 100, NOW).is_some(), "100% at 100");
        assert!(past(&at(5_000), 50, NOW).is_some(), "50% at 50");
        assert!(past(&at(4_999), 50, NOW).is_none(), "49.99% at 50");
    }

    #[test]
    fn the_window_that_holds_latest_is_named() {
        let read = taken(
            NOW,
            vec![
                window("5-hour", 9_200, Some(NOW + 3600)),
                window("7-day", 9_600, Some(NOW + 3 * 24 * 3600)),
                window("other", 9_900, Some(NOW + 3 * 24 * 3600)),
                window("under", 1_000, Some(NOW + 9 * 24 * 3600)),
            ],
        );
        assert_eq!(
            past(&read, 90, NOW),
            Some(Past {
                window: "7-day".into(),
                until: NOW + 3 * 24 * 3600,
                due: Some(NOW + TRIED_AFTER),
            })
        );
    }

    #[test]
    fn what_a_fresh_reading_leaves() {
        let read = |taken_at| {
            taken(
                taken_at,
                vec![
                    window("5-hour", 4_000, Some(NOW + 3600)),
                    window("7-day", 8_000, Some(NOW + 3 * 24 * 3600)),
                ],
            )
        };
        assert_eq!(left(&read(NOW - 120), NOW), Some(2_000), "20 left");
        assert_eq!(left(&read(NOW - 20 * 60), NOW), None, "stale");
        assert_eq!(left(&taken(NOW, vec![]), NOW), None, "no window");
        let reset = taken(NOW, vec![window("5-hour", 9_000, Some(NOW))]);
        assert_eq!(left(&reset, NOW), Some(10_000), "a window reset");
    }

    /// A spent mark made now until `until`.
    fn spent_until(until: Seconds) -> Hold {
        Hold::of(NOW, until, NOW)
    }

    fn room(spent_until: Option<Seconds>, reading: Reading, agents: Option<u32>) -> AccountRoom {
        AccountRoom {
            account: Account {
                name: "work-1".into(),
                program: "agent".into(),
                env: BTreeMap::new(),
                agents,
            },
            running: 1,
            latest: Some(NOW - 600),
            spent: spent_until.map(self::tests::spent_until),
            spent_unread: None,
            reading,
            threshold: 90,
            now: NOW,
        }
    }

    /// A pool under `strategy` of agent-1 of `agent`, running two agents,
    /// other-1 of `other`, running one, and agent-2 of `agent`, running
    /// none, in that order, none with a reading.
    fn two_programs(strategy: Strategy) -> PoolRoom {
        let account = |name: &str, program: &str, running| AccountRoom {
            account: Account {
                name: name.into(),
                program: program.into(),
                env: BTreeMap::new(),
                agents: None,
            },
            running,
            ..room(None, Reading::None(NONE_REPORTED.into()), None)
        };
        PoolRoom {
            strategy,
            threshold: 90,
            accounts: vec![
                account("agent-1", "agent", 2),
                account("other-1", "other", 1),
                account("agent-2", "agent", 0),
            ],
        }
    }

    fn programs(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    #[test]
    fn an_account_of_a_program_that_cannot_run_it_is_not_usable() {
        // Only `other` can run the stage: agent-1 and agent-2 are usable
        // for no start of it under any strategy, and spent other-1 leaves
        // the pool none, its back time counting only other-1.
        for strategy in [Strategy::FillFirst, Strategy::LeastBusy, Strategy::MostLeft] {
            let mut pool = two_programs(strategy);
            let other = programs(&["other"]);
            assert!(!pool.accounts[0].usable(&other));
            assert!(pool.accounts[1].usable(&other));
            assert!(!pool.accounts[2].usable(&other));
            assert_eq!(
                pool.strategy(&other).map(|room| room.account.name.as_str()),
                Some("other-1")
            );
            assert!(pool.runs(&other));
            assert!(!pool.runs(&programs(&["nothing-here"])));
            assert!(!pool.runs(&[]));
            assert!(matches!(
                pool.usable(&programs(&["nothing-here"])),
                Usable::NoProgram
            ));
            pool.accounts[1].spent = Some(spent_until(NOW + 600));
            pool.accounts[0].spent = Some(spent_until(NOW + 60));
            assert!(pool.strategy(&other).is_none());
            assert!(matches!(
                pool.usable(&other),
                Usable::None(Some(until)) if until == NOW + 600
            ));
            assert!(matches!(pool.usable(&programs(&["agent"])), Usable::Some));
        }
    }

    #[test]
    fn the_strategy_over_every_program_that_can_run_it() {
        // Both programs can run the stage, so each strategy chooses over
        // every usable account of either, in the pool's order: fill-first
        // agent-1, least-busy agent-2, with fewest agents, and most-left,
        // with no fresh reading anywhere, as least-busy; with only `agent`
        // able, the same but for other-1.
        let both = programs(&["agent", "other"]);
        let chosen = |strategy, able: &[String]| {
            two_programs(strategy)
                .strategy(able)
                .map(|room| room.account.name.clone())
        };
        assert_eq!(
            chosen(Strategy::FillFirst, &both).as_deref(),
            Some("agent-1")
        );
        assert_eq!(
            chosen(Strategy::LeastBusy, &both).as_deref(),
            Some("agent-2")
        );
        assert_eq!(
            chosen(Strategy::MostLeft, &both).as_deref(),
            Some("agent-2")
        );
        let mut pool = two_programs(Strategy::FillFirst);
        pool.accounts[0].spent = Some(spent_until(NOW + 600));
        assert_eq!(
            pool.strategy(&both).map(|room| room.account.name.as_str()),
            Some("other-1")
        );
        let mut pool = two_programs(Strategy::LeastBusy);
        pool.accounts[2].running = 3;
        assert_eq!(
            pool.strategy(&both).map(|room| room.account.name.as_str()),
            Some("other-1")
        );
        assert_eq!(
            pool.strategy(&programs(&["agent"]))
                .map(|room| room.account.name.as_str()),
            Some("agent-1")
        );
        let mut pool = two_programs(Strategy::MostLeft);
        pool.accounts[1].reading =
            Reading::Taken(taken(NOW, vec![window("5-hour", 1_000, Some(NOW + 3600))]));
        assert_eq!(
            pool.strategy(&both).map(|room| room.account.name.as_str()),
            Some("other-1")
        );
        assert_eq!(
            pool.strategy(&programs(&["agent"]))
                .map(|room| room.account.name.as_str()),
            Some("agent-2")
        );
    }

    #[test]
    fn short_answers_spent_then_threshold_then_full() {
        let past = Reading::Taken(taken(NOW, vec![window("5-hour", 9_200, Some(NOW + 3600))]));
        let under = Reading::Taken(taken(NOW, vec![window("5-hour", 4_000, Some(NOW + 3600))]));
        let spent = Some(NOW + 600);
        assert_eq!(
            room(spent, past.clone(), Some(1)).short(),
            Some(MoveWhy::Spent)
        );
        assert_eq!(
            room(None, past.clone(), Some(1)).short(),
            Some(MoveWhy::Threshold)
        );
        assert_eq!(
            room(None, under.clone(), Some(1)).short(),
            Some(MoveWhy::Full)
        );
        assert_eq!(room(None, under, None).short(), None);
        assert_eq!(
            room(None, Reading::None(NONE_REPORTED.into()), None).short(),
            None
        );
        assert_eq!(room(spent, past.clone(), None).back(), Some(NOW + 3600));
        assert_eq!(
            room(Some(NOW + 7200), past.clone(), None).back(),
            Some(NOW + TRIED_AFTER),
            "spent until 7200, its one start due at the hour"
        );
        let mut tried = room(Some(NOW + 7200), past, None);
        tried.now = NOW + TRIED_AFTER + 60;
        tried.latest = Some(NOW + TRIED_AFTER);
        assert_eq!(
            (tried.short(), tried.back(), tried.tried()),
            (
                Some(MoveWhy::Spent),
                Some(NOW + 7200),
                Some(NOW + TRIED_AFTER)
            ),
            "its one start out"
        );
        tried.latest = Some(NOW - 600);
        assert_eq!(
            (tried.short(), tried.tried()),
            (None, None),
            "its one start due"
        );
        assert_eq!(
            room(None, Reading::None(NO_WINDOWS.into()), Some(1)).back(),
            None
        );
    }

    #[test]
    fn status_gives_the_reading_with_its_agent_or_why_it_has_none() {
        let read = taken(
            NOW - 120,
            vec![
                window("five_hour", 4_200, Some(NOW + 3600)),
                window("seven_day", 9_100, Some(NOW - 60)),
            ],
        );
        assert_eq!(
            room(None, Reading::Taken(read), None).reading_status(),
            Some(ReadingStatus::Read {
                read_at: NOW - 120,
                age: 120,
                agent: "flume:r:fix--one:code:1".into(),
                session: Some("s-1".into()),
                fresh: true,
                windows: vec![
                    WindowStatus {
                        name: "five_hour".into(),
                        used: 4_200,
                        resets_at: Some(NOW + 3600),
                        reset: false,
                        past: false,
                    },
                    WindowStatus {
                        name: "seven_day".into(),
                        used: 0,
                        resets_at: Some(NOW - 60),
                        reset: true,
                        past: false,
                    },
                ],
            })
        );
        let stale = taken(NOW - 20 * 60, vec![]);
        assert!(matches!(
            room(None, Reading::Taken(stale), None).reading_status(),
            Some(ReadingStatus::Read { fresh: false, .. })
        ));
        assert_eq!(
            room(None, Reading::None(NONE_REPORTED.into()), None).reading_status(),
            Some(ReadingStatus::Unread {
                unread: "no session flume started has reported its windows".into(),
            })
        );
        let json = serde_json::to_value(
            room(
                None,
                Reading::Taken(AccountReading {
                    session: None,
                    ..taken(NOW, vec![])
                }),
                None,
            )
            .reading_status(),
        )
        .unwrap();
        assert!(json.get("session").is_none(), "{json}");
        assert_eq!(json["agent"], "flume:r:fix--one:code:1");
    }
}
