//! Statecharts, rounds, batches and standing roles.

use crate::atoms;
use crate::chart::{failure_words, unstarted};
use crate::machine::asks::runs::run_ended;
use crate::machine::decide::{family, Decides, Step};
use crate::round::waits_on_round;
use flume_seams::*;

family!(
    Charts: SessionStopped,
    ChartTicked,
    ChartFailed,
    NoRoundOfItsOwn,
    RoundNoted,
    RoleMade,
    CheckoutsMoved,
);

/// The session `name` at `index`, whose stage no longer works, is never
/// started: it reads stopped, while no start of it is made.
#[derive(Clone, Debug)]
pub(crate) struct SessionStopped {
    pub index: usize,
    pub name: String,
}

impl Decides for SessionStopped {
    /// Whether it was stopped now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        let Some(stage) = held
            .stages
            .get_mut(self.index)
            .filter(|stage| stage.name == self.name && unstarted(stage.state))
        else {
            return Step::Keep(false);
        };
        stage.state = StageState::Stopped;
        stage.room = None;
        Step::Write(true)
    }
}

/// The family's engine ticked the place's statechart: its next state is
/// held, with each effect that the tick planned performed. Each stage's
/// entry and its sessions are recorded; a run turned over is submitted or
/// ends the place's work; and the words of a failure or of found work go to
/// the agents that take over
/// (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition,
/// a-command-stages-failure-goes-on-only-where-its-kind-reads-it,
/// a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
#[derive(Clone, Debug)]
pub(crate) struct ChartTicked {
    /// The state that was ticked.
    pub from: ObjectHeld,
    /// The state that the tick gave.
    pub next: ObjectHeld,
    /// Whether the run is over in it.
    pub over: bool,
    /// The decisions that stand in it.
    pub decisions: Vec<DecisionHeld>,
    /// The words of a submission's failure that no transition took.
    pub untaken: Option<String>,
    /// Whether the tick took a run that was over back into a stage, on its
    /// submission's failure.
    pub sent_back_by_submission: bool,
    /// Each stage that the tick sent back, or whose failure it took, by its
    /// path, with the words of it.
    pub sent_back: Vec<(String, Option<String>)>,
    /// Whether the tick passed a command stage.
    pub command_passed: bool,
    /// The command stages, by their paths.
    pub commands: Vec<String>,
    /// Each stage whose sessions start, by its path, with its entry and the
    /// sessions of that entry.
    pub planned: Vec<(String, u32, Vec<ChartSession>)>,
    /// The head that the evidence was served at.
    pub head: Revision,
    /// The head of the branch that flume keeps of a role's run that this
    /// tick ends.
    pub kept: Option<Revision>,
}

impl Decides for ChartTicked {
    /// The index of each session to start; none where another settle's tick
    /// stands or the place is not live.
    type Told = Option<Vec<usize>>;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        let (over, next, head) = (self.over, &self.next, &self.head);
        if held.phase != Phase::Live {
            return Step::Keep(None);
        }
        // A settle beside this one ticked first: its tick stands, and
        // this one's is not taken.
        if held
            .chart
            .as_ref()
            .is_none_or(|chart| chart.state != self.from)
        {
            return Step::Keep(None);
        }
        // The merge queue's words of the conflict the newest submission
        // stands in, read before this tick makes another due.
        let conflict = held
            .submission
            .conflict_revision()
            .and_then(|_| failure_words(&held.submission));
        let Some(chart) = held.chart.as_mut() else {
            return Step::Keep(None);
        };
        // They are held only until an agent is given them.
        let untold = conflict.filter(|conflict| {
            chart
                .words
                .as_ref()
                .is_some_and(|words| words.starts_with(conflict.as_str()))
        });
        // A command that passed took the conflict in: a failure this
        // tick takes beside it stands alone.
        let untold = if self.command_passed && untold.is_some() {
            chart.words = None;
            None
        } else {
            untold
        };
        chart.state = next.clone();
        chart.decisions.clone_from(&self.decisions);
        let turned = over && !chart.over;
        chart.over = over;
        if turned && held.place.kind.lands {
            // Submitted once no session of it is live.
            held.submission.due = true;
            held.submission.cut_off = false;
            held.submission.waiting = None;
        } else if turned && held.role.is_some() {
            // A role's run is done at its run's end, with no caller's word,
            // its end committed with this write; where the store refuses
            // it, nothing of the tick is written, and the next settle ticks
            // again.
            held.ends.push(run_ended(self.kept.clone(), now));
            held.phase = Phase::Over {
                over: Over::Done,
                kept: None,
            };
        }
        if let Some(words) = &self.untaken {
            held.submission.waiting = Some(words.clone());
            held.submission.waiting_since = Some(now);
        }
        if self.sent_back_by_submission {
            held.submission.send_backs += 1;
        }
        for (path, words) in &self.sent_back {
            chart.stages.entry(path.clone()).or_default().send_backs += 1;
            if let Some(words) = words {
                chart.words = Some(match &untold {
                    Some(conflict) if self.commands.contains(path) => {
                        format!("{conflict}\n\n{words}")
                    }
                    _ => words.clone(),
                });
            }
        }
        let mut started = vec![];
        for (path, entry, sessions) in &self.planned {
            let recorded = chart.stages.entry(path.clone()).or_default();
            if recorded.entry == *entry {
                continue;
            }
            let last = std::mem::replace(&mut recorded.entry, *entry);
            if sessions.is_empty() {
                // A rule that matched no file ends its stage stopped at
                // the next tick, and status says so.
                if let Some(ChartAgents::Rule { rule, pattern }) = held
                    .place
                    .kind
                    .statechart
                    .as_ref()
                    .and_then(|statechart| statechart.stages.get(path))
                    .map(|stage| &stage.agents)
                {
                    held.failures.push(format!(
                        "the stage {path}'s rule {rule} matched no file of {} at {head}, so it gave no session (175)",
                        pattern.as_deref().unwrap_or_default()
                    ));
                }
            }
            // The words go to the first entry whose sessions run agents,
            // never to a command's run, which takes no prompt. A stage
            // entered again with no newer words, its last entry not
            // passed, keeps that entry's: the work it was sent back for
            // is not done. Each session holds them, an unready one
            // too, and each fresh agent of it gets them
            // (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
            let agents = sessions.iter().any(|session| session.command.is_empty());
            let passed = next
                .set_aside
                .get(&format!("{path}#{last}"))
                .and_then(|regions| regions.get(atoms::TEMPLATE_REGION))
                .is_some_and(|state| state == atoms::PASSED);
            let sent_back = agents
                .then(|| {
                    chart.words.take().or_else(|| {
                        held.stages
                            .iter()
                            .filter(|_| !passed)
                            .find(|stage| {
                                stage.session.as_ref().is_some_and(|session| {
                                    session.stage == *path && session.entry == last
                                })
                            })?
                            .sent_back
                            .clone()
                    })
                })
                .flatten();
            for session in sessions {
                let name = session.name();
                // A place whose readiness failed starts no session, as a
                // simple kind's first stage waits on it.
                let unready = held.readiness.failed().is_some() && !held.place.kind.starts_unready;
                if !unready {
                    started.push(held.stages.len());
                }
                held.stages.push(StageHeld {
                    name,
                    state: if unready {
                        StageState::WaitingOnReadiness
                    } else {
                        StageState::NotReached
                    },
                    starts: 0,
                    refused_part: None,
                    refused_setting: None,
                    end: None,
                    start: None,
                    since: None,
                    room: None,
                    wait_recorded: None,
                    made_from: None,
                    counts: None,
                    session: Some(session.clone()),
                    round: None,
                    sent_back: sent_back.clone(),
                    untaken: None,
                });
            }
        }
        Step::Write(Some(started))
    }
}

/// A tick of the place's statechart could not be made, for `failure`, which
/// is recorded once among the place's failures.
#[derive(Clone, Debug)]
pub(crate) struct ChartFailed {
    pub failure: String,
}

impl Decides for ChartFailed {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        if held.failures.last() != Some(&self.failure) {
            held.failures.push(self.failure.clone());
        }
        Step::Write(())
    }
}

/// The stage at `index` waits on a round and read none of its own: it ends
/// short as `end` says, while it still waits on it
/// (a-stuck-stage-ends-short-in-flumes-words-with-one-notice,
/// every-act-of-flume-is-safe-to-repeat).
#[derive(Clone, Debug)]
pub(crate) struct NoRoundOfItsOwn {
    pub index: usize,
    pub end: StageEnd,
}

impl Decides for NoRoundOfItsOwn {
    /// Whether it was ended now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        if waits_on_round(held) != Some(self.index) {
            return Step::Keep(false);
        }
        let stage = &mut held.stages[self.index];
        stage.state = StageState::EndedShort;
        stage.end = Some(self.end.clone());
        Step::Write(true)
    }
}

/// What a read found on a round that goes on.
#[derive(Clone, Debug)]
pub(crate) enum RoundFound {
    /// The versions that wait on the person.
    Waiting(Vec<String>),
    /// Why the read could not run.
    Unread(String),
}

/// A read of the round that the stage at `index` waits on found `found`,
/// which is noted on the round where it changes it, and changes nothing
/// else.
#[derive(Clone, Debug)]
pub(crate) struct RoundNoted {
    pub index: usize,
    pub found: RoundFound,
}

impl Decides for RoundNoted {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        if waits_on_round(held) != Some(self.index) {
            return Step::Keep(());
        }
        let Some(round) = held.stages[self.index].round.as_mut() else {
            return Step::Keep(());
        };
        let before = round.clone();
        match &self.found {
            RoundFound::Waiting(versions) => {
                round.waiting.clone_from(versions);
                round.unread = None;
            }
            RoundFound::Unread(reason) => round.unread = Some(reason.clone()),
        }
        if *round == before {
            Step::Keep(())
        } else {
            Step::Write(())
        }
    }
}

/// The checkouts of the standing role's place are made, so it is live
/// (a-launch-makes-one-place-whole-or-leaves-nothing).
#[derive(Clone, Debug)]
pub(crate) struct RoleMade;

impl Decides for RoleMade {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        held.phase = Phase::Live;
        Step::Write(())
    }
}

/// Each checkout of the standing role's place was asked to move to its
/// base's tip at `at`: one moved holds its new revision and where its base
/// was read, and one not moved keeps its revision and holds why.
#[derive(Clone, Debug)]
pub(crate) struct CheckoutsMoved {
    pub at: Seconds,
    /// What each came to, in the order of the place's checkouts.
    pub outcomes: Vec<Result<(Revision, BaseFrom), Unmoved>>,
}

impl Decides for CheckoutsMoved {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        for (checkout, outcome) in held.place.checkouts.iter_mut().zip(&self.outcomes) {
            match outcome {
                Ok((revision, from)) => {
                    checkout.revision = revision.clone();
                    checkout.base_from = Some(*from);
                    checkout.moved_at = Some(self.at);
                    checkout.unmoved = None;
                }
                Err(unmoved) => checkout.unmoved = Some(unmoved.clone()),
            }
        }
        Step::Write(())
    }
}
