//! A pool's accounts as the queue reads them under the room lock: each
//! account's agents of flume's running, its spent mark where the host's
//! own document records it spent, its reading, and the threshold that
//! reading holds it past, and the choice of an account at a start, the
//! strategy over the usable accounts in order, an account usable only
//! where its program can run the stage. Its reading is the newer of the
//! windows its agent program last reported in a session flume started,
//! as its document holds them, and the host's own reading of it in the
//! file its `usage` names
//! (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
//! A reading past its threshold holds its account until the reset its
//! window names, and a spent mark until the reset its record names, and
//! no start takes the account before then. The older of the two readings
//! holds it too, until the newer gives the window of that hold's reset
//! under the threshold. A reading taken after the mark that gives the
//! window of the mark's reset under its limit ends the pause
//! (an-account-past-its-threshold-takes-no-new-start,
//! a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another,
//! a-held-seat-takes-no-start-before-the-reset-its-reading-names).

use crate::room::Queue;
use crate::settings::{self, cannot_run, refused, RunsOn};
use crate::{Engine, Past, ReadingStatus, SpentWindow, WindowStatus};
use flume_seams::*;
use std::collections::BTreeMap;

/// The whole percentage of a window past which an account takes no new
/// start, where its pool states none: the whole window, so an account is
/// used to its limit unless its pool says less
/// (an-account-past-its-threshold-takes-no-new-start).
pub const THRESHOLD: u32 = 100;

/// How long a reading is fresh from when it was read, by the host's
/// clock.
pub const FRESH: Seconds = 15 * 60;

/// How far a window's reset may lie from a spent mark's end and still be
/// the reset of the limit the mark records: its record names the reset
/// to the minute or the hour, and a reading to the second
/// (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
pub const RESET_NEAR: Seconds = 60 * 60;

/// A window's use, in hundredths of a percent, at which the account
/// reached its limit.
pub(crate) const LIMIT: u32 = 10_000;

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
/// running on it, the time its spent mark holds it until, none where it
/// is not spent at the host's clock or a reading ended the pause, the
/// words in which flume read no reset where that mark is the hour, or the
/// window of its reading whose reset the mark holds it to, with those
/// words, where it read none in them, its reading, the older of its two
/// readings where it has both, why the host's reading its `usage` names
/// was not read, none where it names none or it was read, with the host's
/// clock and its pool's threshold, [`THRESHOLD`] where the pool states
/// none, the queue read it at.
#[derive(Clone, Debug)]
pub(crate) struct AccountRoom {
    pub account: Account,
    pub running: u32,
    pub spent: Option<Seconds>,
    pub spent_unread: Option<String>,
    pub spent_window: Option<SpentWindow>,
    pub reading: Reading,
    pub older: Option<AccountReading>,
    pub usage_unread: Option<String>,
    pub threshold: u32,
    pub now: Seconds,
}

/// An account's readings as the queue reads them: its reading, the newer
/// of the one its document keeps and the host's, the older where it has
/// both, and why the host's was not read
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started,
/// a-held-seat-takes-no-start-before-the-reset-its-reading-names).
pub(crate) struct Readings {
    pub reading: Reading,
    pub older: Option<AccountReading>,
    pub usage_unread: Option<String>,
}

impl Readings {
    /// Each reading it holds, the newer first.
    pub fn each(&self) -> impl Iterator<Item = &AccountReading> {
        self.reading.read().into_iter().chain(self.older.as_ref())
    }
}

/// An account's reading as the queue reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Reading {
    /// Neither the account's document nor the host holds one, with why:
    /// [`NO_WINDOWS`] or [`NONE_REPORTED`].
    None(String),
    /// The reading flume took from a session it started, as the account's
    /// document holds it.
    Taken(AccountReading),
    /// The host's own reading, read later than any the document holds,
    /// its agent empty and its session none.
    Host(AccountReading),
}

impl Reading {
    /// The windows and when they were read, none where there is none.
    pub fn read(&self) -> Option<&AccountReading> {
        match self {
            Reading::Taken(reading) | Reading::Host(reading) => Some(reading),
            Reading::None(_) => None,
        }
    }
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

/// When the reading was read, a time later than `now` read as `now`.
fn taken_at(reading: &AccountReading, now: Seconds) -> Seconds {
    reading.taken_at.min(now)
}

/// Whether the reading is fresh at `now`: less than [`FRESH`] past when
/// it was read.
pub(crate) fn fresh(reading: &AccountReading, now: Seconds) -> bool {
    now < taken_at(reading, now).saturating_add(FRESH)
}

/// Until when `window` of `reading` holds its account past `threshold`,
/// a whole percentage, at `now`, where its use now is at the threshold or
/// past it: until its reset, however old the reading, or, where it names
/// no reset, until the reading stops being fresh, while it is; none
/// otherwise. No start takes the account before then
/// (an-account-past-its-threshold-takes-no-new-start).
pub(crate) fn hold_of(
    reading: &AccountReading,
    window: &UsageWindow,
    threshold: u32,
    now: Seconds,
) -> Option<Seconds> {
    if used_now(window, now) < threshold.saturating_mul(100) {
        return None;
    }
    match window.resets_at {
        Some(resets_at) => Some(resets_at),
        None if fresh(reading, now) => Some(taken_at(reading, now).saturating_add(FRESH)),
        None => None,
    }
}

/// Each window of `reading` that holds its account past `threshold` at
/// `now`, with until when, in the reading's order.
fn holds(
    reading: &AccountReading,
    threshold: u32,
    now: Seconds,
) -> impl Iterator<Item = Past> + '_ {
    reading.windows.iter().filter_map(move |window| {
        hold_of(reading, window, threshold, now).map(|until| Past {
            window: window.name.clone(),
            until,
        })
    })
}

/// Of `holds`, the one that holds latest, equals in their order; none
/// where there is none.
fn latest(holds: impl Iterator<Item = Past>) -> Option<Past> {
    holds.fold(None, |latest: Option<Past>, past| match latest {
        Some(latest) if latest.until >= past.until => Some(latest),
        _ => Some(past),
    })
}

/// What holds the account whose reading is `reading` past `threshold` at
/// `now`: of the windows that hold it, the one that holds it latest,
/// equals in the reading's order; none where none holds it.
#[cfg(test)]
pub(crate) fn past(reading: &AccountReading, threshold: u32, now: Seconds) -> Option<Past> {
    latest(holds(reading, threshold, now))
}

/// Whether `newer` ends the hold of an older reading taken at `older_at`
/// that lasts until `until`: it was taken later, and gives at least one
/// window resetting within [`RESET_NEAR`] of `until`, each such window
/// under `threshold` now. A reading that gives no window of that reset
/// leaves the hold
/// (a-held-seat-takes-no-start-before-the-reset-its-reading-names).
fn ends_hold(
    newer: &AccountReading,
    older_at: Seconds,
    until: Seconds,
    threshold: u32,
    now: Seconds,
) -> bool {
    if taken_at(newer, now) <= older_at {
        return false;
    }
    let mut near = newer.windows.iter().filter(|window| {
        window
            .resets_at
            .is_some_and(|resets_at| resets_at.abs_diff(until) <= RESET_NEAR)
    });
    let first = near.next();
    first.is_some_and(|first| {
        std::iter::once(first)
            .chain(near)
            .all(|window| used_now(window, now) < threshold.saturating_mul(100))
    })
}

/// What holds an account past `threshold` at `now` by its two readings:
/// the latest of what holds it by `newer`, and of each hold of `older`
/// that `newer` does not end; none where nothing does
/// (an-account-past-its-threshold-takes-no-new-start,
/// a-held-seat-takes-no-start-before-the-reset-its-reading-names).
pub(crate) fn past_of_both(
    newer: Option<&AccountReading>,
    older: Option<&AccountReading>,
    threshold: u32,
    now: Seconds,
) -> Option<Past> {
    let by_newer = newer
        .into_iter()
        .flat_map(|reading| holds(reading, threshold, now));
    let by_older = older.into_iter().flat_map(|older| {
        let older_at = taken_at(older, now);
        holds(older, threshold, now).filter(move |held| {
            !newer.is_some_and(|newer| ends_hold(newer, older_at, held.until, threshold, now))
        })
    });
    latest(by_newer.chain(by_older))
}

/// The reset a spent mark takes from an account's readings where its
/// agent's words named none: of the windows of `readings` at their limit
/// now, with a reset to come, the one that resets latest, equals in
/// their order, with its window's name; none where no reading gives one
/// (a-held-seat-takes-no-start-before-the-reset-its-reading-names).
pub(crate) fn full_until<'a>(
    readings: impl Iterator<Item = &'a AccountReading>,
    now: Seconds,
) -> Option<(Seconds, String)> {
    readings
        .flat_map(|reading| reading.windows.iter())
        .filter(|window| used_now(window, now) >= LIMIT)
        .filter_map(|window| {
            window
                .resets_at
                .filter(|resets_at| *resets_at > now)
                .map(|resets_at| (resets_at, window.name.clone()))
        })
        .fold(
            None,
            |latest: Option<(Seconds, String)>, full| match latest {
                Some(latest) if latest.0 >= full.0 => Some(latest),
                _ => Some(full),
            },
        )
}

/// Whether `reading` ends the pause of the spent mark `spent` at `now`:
/// the mark's reset was read and no agent marked it again while an
/// earlier pause stood, the reading was read after flume recorded the
/// mark, and it gives at least one window that resets within
/// [`RESET_NEAR`] of the mark's end, each such window under its limit
/// now. A reading that gives no window of that reset leaves the pause
/// as it stands
/// (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
pub(crate) fn ends_pause(reading: &AccountReading, spent: &AccountSpent, now: Seconds) -> bool {
    if spent.unread || spent.again || taken_at(reading, now) <= spent.recorded_at {
        return false;
    }
    let mut near = reading.windows.iter().filter(|window| {
        window
            .resets_at
            .is_some_and(|resets_at| resets_at.abs_diff(spent.until) <= RESET_NEAR)
    });
    let first = near.next();
    first.is_some_and(|first| {
        std::iter::once(first)
            .chain(near)
            .all(|window| used_now(window, now) < LIMIT)
    })
}

/// The time the spent mark `spent` holds its account until at `now`,
/// none where it has passed or `reading` ends its pause.
pub(crate) fn spent_until(
    spent: &AccountSpent,
    reading: &Reading,
    now: Seconds,
) -> Option<Seconds> {
    if spent.until <= now {
        return None;
    }
    if reading
        .read()
        .is_some_and(|reading| ends_pause(reading, spent, now))
    {
        return None;
    }
    Some(spent.until)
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
        .map(|most| LIMIT.saturating_sub(most))
}

impl AccountRoom {
    /// What holds it past its threshold by its readings, the older's
    /// holds that the newer does not end among them, none where nothing
    /// does.
    pub fn past(&self) -> Option<Past> {
        past_of_both(
            self.reading.read(),
            self.older.as_ref(),
            self.threshold,
            self.now,
        )
    }

    /// Its reading as status gives it: when it was read and how old it
    /// is, from which agent and session, or from the host's reading,
    /// whether it is fresh, and each window with its use now, whether its
    /// reset has passed and whether it holds the account past its
    /// threshold, as the choice reads it; or why it has none.
    pub fn reading_status(&self) -> Option<ReadingStatus> {
        let (reading, host) = match &self.reading {
            Reading::None(why) => {
                return Some(ReadingStatus::Unread {
                    unread: why.clone(),
                })
            }
            Reading::Taken(reading) => (reading, false),
            Reading::Host(reading) => (reading, true),
        };
        Some(ReadingStatus::Read {
            read_at: reading.taken_at,
            age: self.now - taken_at(reading, self.now),
            agent: reading.agent.clone(),
            session: reading.session.clone(),
            host,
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
        })
    }

    /// What it has left by a fresh reading, none where it has none.
    pub fn left(&self) -> Option<u32> {
        self.reading
            .read()
            .and_then(|reading| left(reading, self.now))
    }

    /// Why the account cannot take a start now, none where it can: spent,
    /// past its threshold, or at its own bound.
    pub fn short(&self) -> Option<MoveWhy> {
        if self.spent.is_some() {
            return Some(MoveWhy::Spent);
        }
        if self.past().is_some() {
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

    /// When it is back: the latest of the time it is spent until and the
    /// time its reading stops holding it past its threshold; none where it
    /// is only full.
    pub fn back(&self) -> Option<Seconds> {
        self.spent
            .into_iter()
            .chain(self.past().map(|past| past.until))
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

    /// The account `account`'s readings, of `kept`, the one a session
    /// flume started reported, as its document holds it, and the host's
    /// own reading in the file its `usage` names, read now: its reading,
    /// the host's where it was read later than `kept`, `kept` otherwise,
    /// the other as the older where it has both; and why the host's was
    /// not read, where its `usage` names one. Its `usage` is read with
    /// its `~` and `$VAR` against the host user's login environment, and
    /// nothing of the host's reading is written or kept; nothing is asked
    /// of the program
    /// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started,
    /// a-held-seat-takes-no-start-before-the-reset-its-reading-names).
    pub(crate) fn account_reading(
        &self,
        account: &Account,
        kept: Option<AccountReading>,
    ) -> Readings {
        let (host, usage_unread) = match account
            .usage
            .as_deref()
            .map(|usage| self.host_reading(usage))
        {
            None => (None, None),
            Some(Ok(host)) => (Some(host), None),
            Some(Err(why)) => (None, Some(why)),
        };
        let host = host.map(|host| AccountReading {
            taken_at: host.read_at,
            agent: String::new(),
            session: None,
            windows: host.windows,
        });
        let (reading, older) = match (kept, host) {
            (Some(kept), Some(host)) if host.taken_at <= kept.taken_at => {
                (Reading::Taken(kept), Some(host))
            }
            (Some(kept), Some(host)) => (Reading::Host(host), Some(kept)),
            (None, Some(host)) => (Reading::Host(host), None),
            (Some(kept), None) => (Reading::Taken(kept), None),
            (None, None) => (Reading::None(self.no_reading(account)), None),
        };
        Readings {
            reading,
            older,
            usage_unread,
        }
    }

    /// The host's reading in the file `usage` names, its `~` and `$VAR`
    /// read against the host user's login environment; or why there is
    /// none, in words that name no path.
    fn host_reading(&self, usage: &str) -> Result<HostUsage, String> {
        let path =
            settings::expand(usage, |variable| self.host.login(variable)).map_err(|variable| {
                format!(
                    "its usage names ${variable}, which the host user's login environment lacks"
                )
            })?;
        self.host.usage(&path)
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
    fn a_window_with_a_reset_holds_until_it_however_old_the_reading() {
        let monday = NOW + 3 * 24 * 3600;
        let read = taken(NOW, vec![window("7-day", 9_500, Some(monday))]);
        let held = Past {
            window: "7-day".into(),
            until: monday,
        };
        assert_eq!(past(&read, 90, NOW), Some(held.clone()));
        assert_eq!(
            past(&read, 90, NOW + 3 * 3600),
            Some(held.clone()),
            "a reading three hours old"
        );
        assert_eq!(
            past(&read, 90, monday - 1),
            Some(held),
            "a reading days old, the second before its reset"
        );
        assert_eq!(past(&read, 90, monday), None);
    }

    #[test]
    fn a_window_with_no_reset_holds_while_the_reading_is_fresh() {
        let read = taken(NOW, vec![window("weekly", 9_500, None)]);
        assert_eq!(
            past(&read, 90, NOW + 60),
            Some(Past {
                window: "weekly".into(),
                until: NOW + FRESH,
            })
        );
        assert_eq!(past(&read, 90, NOW + FRESH), None);
    }

    /// A spent mark recorded now until `until`, its reset read.
    fn mark(until: Seconds) -> AccountSpent {
        AccountSpent {
            until,
            words: Some("a usage limit".into()),
            recorded_at: NOW,
            unread: false,
            again: false,
            window: None,
        }
    }

    #[test]
    fn a_spent_mark_holds_until_its_reset() {
        let monday = NOW + 3 * 24 * 3600;
        let none = Reading::None(NONE_REPORTED.into());
        assert_eq!(spent_until(&mark(monday), &none, NOW), Some(monday));
        assert_eq!(
            spent_until(&mark(monday), &none, NOW + 3600),
            Some(monday),
            "an hour on, no start"
        );
        assert_eq!(spent_until(&mark(monday), &none, monday), None);
    }

    #[test]
    fn a_later_reading_of_the_marks_window_under_its_limit_ends_the_pause() {
        let monday = NOW + 3 * 24 * 3600;
        let at = |taken_at, used, resets_at| {
            Reading::Host(AccountReading {
                taken_at,
                agent: String::new(),
                session: None,
                windows: vec![window("7-day", used, Some(resets_at))],
            })
        };
        let later = NOW + 300;
        assert_eq!(
            spent_until(&mark(monday), &at(later, 0, monday), later),
            None,
            "reset by hand, read after the mark"
        );
        assert_eq!(
            spent_until(&mark(monday), &at(later, 0, monday + 1800), later),
            None,
            "a reset read to the second, within the hour"
        );
        assert_eq!(
            spent_until(&mark(monday), &at(later, LIMIT, monday), later),
            Some(monday),
            "still at its limit"
        );
        assert_eq!(
            spent_until(&mark(monday), &at(NOW, 0, monday), later),
            Some(monday),
            "read no later than the mark"
        );
        assert_eq!(
            spent_until(&mark(monday), &at(later, 0, NOW + 4 * 3600), later),
            Some(monday),
            "no window of the mark's reset"
        );
        let two = Reading::Taken(AccountReading {
            windows: vec![
                window("five_hour", 1_000, Some(monday - 600)),
                window("seven_day", LIMIT, Some(monday)),
            ],
            ..taken(later, vec![])
        });
        assert_eq!(
            spent_until(&mark(monday), &two, later),
            Some(monday),
            "one window of that reset still at its limit"
        );
        let again = AccountSpent {
            again: true,
            ..mark(monday)
        };
        assert_eq!(
            spent_until(&again, &at(later, 0, monday), later),
            Some(monday),
            "marked again after a reading ended a pause"
        );
        let unread = AccountSpent {
            unread: true,
            until: NOW + 3600,
            ..mark(monday)
        };
        assert_eq!(
            spent_until(&unread, &at(later, 0, NOW + 3600), later),
            Some(NOW + 3600),
            "the hour with no reset read"
        );
    }

    #[test]
    fn an_older_reading_holds_until_a_newer_reading_of_its_window() {
        // The host read a full week five minutes ago; a session's report a
        // minute ago gives only its five-hour window
        // (a-held-seat-takes-no-start-before-the-reset-its-reading-names).
        let monday = NOW + 3 * 24 * 3600;
        let host = AccountReading {
            taken_at: NOW - 300,
            agent: String::new(),
            session: None,
            windows: vec![window("7-day", LIMIT, Some(monday))],
        };
        let full = Past {
            window: "7-day".into(),
            until: monday,
        };
        let five = taken(NOW - 60, vec![window("five_hour", 1_000, Some(NOW + 3600))]);
        assert_eq!(
            past_of_both(Some(&five), Some(&host), 100, NOW),
            Some(full.clone()),
            "a newer report of another window"
        );
        let none = taken(NOW - 60, vec![]);
        assert_eq!(
            past_of_both(Some(&none), Some(&host), 100, NOW),
            Some(full.clone()),
            "a newer report of no window"
        );
        let reset = taken(
            NOW - 60,
            vec![window("seven_day", 3_000, Some(monday + 600))],
        );
        assert_eq!(
            past_of_both(Some(&reset), Some(&host), 100, NOW),
            None,
            "a newer report of that window under the threshold"
        );
        let still = taken(NOW - 60, vec![window("seven_day", LIMIT, Some(monday))]);
        assert_eq!(
            past_of_both(Some(&still), Some(&host), 100, NOW),
            Some(Past {
                window: "seven_day".into(),
                until: monday,
            }),
            "a newer report of that window still full, equals in the newer's favour"
        );
        let same_second = taken(NOW - 300, vec![window("seven_day", 3_000, Some(monday))]);
        assert_eq!(
            past_of_both(Some(&same_second), Some(&host), 100, NOW),
            Some(full),
            "a report taken no later than the hold's reading"
        );
        let mut room = room(None, Reading::Taken(five), None);
        room.threshold = 100;
        room.older = Some(host);
        assert_eq!(room.short(), Some(MoveWhy::Threshold));
        assert!(!room.usable(&["agent".to_string()]));
        assert_eq!(room.back(), Some(monday));
    }

    #[test]
    fn a_full_windows_reset_names_a_spent_marks_end() {
        let monday = NOW + 3 * 24 * 3600;
        let host = AccountReading {
            taken_at: NOW - 300,
            agent: String::new(),
            session: None,
            windows: vec![
                window("5-hour", 4_000, Some(NOW + 3600)),
                window("7-day", LIMIT, Some(monday)),
            ],
        };
        assert_eq!(
            full_until([&host].into_iter(), NOW),
            Some((monday, "7-day".to_string()))
        );
        let both = taken(
            NOW,
            vec![
                window("five_hour", LIMIT, Some(NOW + 3600)),
                window("seven_day", 9_900, Some(monday + 3600)),
            ],
        );
        assert_eq!(
            full_until([&both, &host].into_iter(), NOW),
            Some((monday, "7-day".to_string())),
            "the latest reset of a full window, of either reading"
        );
        let passed = taken(NOW, vec![window("seven_day", LIMIT, Some(NOW - 60))]);
        let open = taken(NOW, vec![window("weekly", LIMIT, None)]);
        assert_eq!(
            full_until([&passed, &open].into_iter(), NOW),
            None,
            "a reset passed, and a window with none"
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

    fn room(spent_until: Option<Seconds>, reading: Reading, agents: Option<u32>) -> AccountRoom {
        AccountRoom {
            account: Account {
                name: "work-1".into(),
                program: "agent".into(),
                env: BTreeMap::new(),
                agents,
                usage: None,
            },
            running: 1,
            spent: spent_until,
            spent_unread: None,
            spent_window: None,
            reading,
            older: None,
            usage_unread: None,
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
                usage: None,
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
            pool.accounts[1].spent = Some(NOW + 600);
            pool.accounts[0].spent = Some(NOW + 60);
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
        pool.accounts[0].spent = Some(NOW + 600);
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
            room(Some(NOW + 7200), past, None).back(),
            Some(NOW + 7200),
            "spent until 7200, past until 3600"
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
                host: false,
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
