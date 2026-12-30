//! Reading a stage's deliverable at one head of the place's branch
//! (a-deliverable-counts-only-when-made-since-its-stage-started), an
//! agent's state from the terminal and the agent seam, and what an end
//! that read no deliverable carries. A part of the agent seam its profile
//! does not build, of started, received, asking, own work and last words,
//! is read from flume's launcher and the terminal its start recorded, and
//! the profile is asked nothing of it; one its profile
//! builds is read from the profile alone, never from the terminal
//! (flume-runs-every-program-its-terminal-can-start-under-a-profile).

use crate::machine::asks::runs::AgentsWaiting;
use crate::start::Starts;
use crate::{Bound, Engine, OWN_WORK_AFTER};
use flume_seams::limits::{List, Name};
use flume_seams::*;

/// The first of an agent's own `tasks` that an event holds, each by an id that
/// it holds, since they only tell.
pub fn fitting_tasks(tasks: Vec<OwnTask>) -> Vec<OwnTask> {
    let tasks = tasks.into_iter().map(|task| OwnTask {
        id: Name::told(&task.id).to_string(),
        ..task
    });
    List::first(tasks).into_vec()
}

/// `unsettled` with the first of its variables that an event holds, each by a
/// name that it holds.
pub fn fitting(unsettled: Unsettled) -> Unsettled {
    let names = |of: Vec<String>| {
        let told = of.iter().map(|name| Name::told(name).to_string());
        List::first(told).into_vec()
    };
    Unsettled {
        different: names(unsettled.different),
        missing: names(unsettled.missing),
        mode: unsettled.mode.map(|mode| ModeBegan {
            began: mode.began.map(|began| Name::told(&began).to_string()),
            ..mode
        }),
        ..unsettled
    }
}

/// The facts of a place read at one head.
pub(crate) struct Facts {
    pub head: Revision,
    /// Whether the stage's deliverable exists, made since its last ask, and
    /// every thing it declares it makes has a line
    /// (a-stage-records-what-it-makes-and-flume-carries-it-as-written).
    pub delivered: bool,
    /// Whether the deliverable alone exists, made since its last ask, a
    /// `commits` one on a tree that matches its head.
    pub deliverable: bool,
    /// For a `commits` deliverable with a commit past its last ask, each
    /// file that git tracks and that differs from the head, staged or not,
    /// as the place's tree read: while one does, it does not count.
    pub changed: Vec<String>,
    /// For a `commits` deliverable with a commit past its last ask, why
    /// the place's tree did not count: the place is gone, could not be
    /// read, or stands at another head. None where it was read at the head
    /// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
    pub tree: Option<String>,
    /// The report it delivered, for a report form.
    pub report: Option<String>,
    pub change: Option<ChangeRead>,
    /// Each thing the stage declares it makes that no line its run wrote
    /// since its start names: while one is, the stage is not delivered.
    pub unmade: Vec<String>,
}

/// An agent's state as flume reads it.
pub(crate) struct AgentReading {
    pub state: AgentState,
    /// Whether the agent said it started under its start's identity.
    pub started: Reading,
    pub asking: Reading,
    pub own_work: Reading,
    /// Each task of its own work that runs, as its profile names it, read
    /// only where the profile builds own work and reads it running; none
    /// otherwise.
    pub own_tasks: Vec<OwnTask>,
    /// Whether the agent under the start's identity keeps the record its
    /// start began with: no where it keeps another.
    pub own_record: Reading,
}

impl AgentReading {
    /// Neither working, asking, nor waiting on own work; anything flume
    /// cannot read is not quiet
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    pub fn quiet(&self) -> bool {
        matches!(self.state, AgentState::Waiting | AgentState::Stopped)
            && self.asking == Reading::No
            && self.own_work == Reading::No
            && self.own_record != Reading::Unknown
    }

    /// Quiet as [`AgentReading::quiet`] reads it, its state read as
    /// `state`: what its terminal reads standing under its identity.
    pub fn quiet_as(&self, state: AgentState) -> bool {
        state == AgentState::Waiting
            && self.asking == Reading::No
            && self.own_work == Reading::No
            && self.own_record != Reading::Unknown
    }

    /// Quiet but for its state, which the terminal does not read: asking
    /// no one, running no work of its own and keeping its start's record.
    /// An agent whose own record says its latest turn stopped at its usage
    /// limit is waiting by that record, and so quiet
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced,
    /// a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
    pub fn quiet_but_its_state(&self) -> bool {
        self.state == AgentState::Unknown
            && self.asking == Reading::No
            && self.own_work == Reading::No
            && self.own_record != Reading::Unknown
    }

    /// Waiting, asking no one, with its own work running: not quiet, as
    /// the stop check holds it
    /// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said).
    pub fn on_own_work(&self) -> bool {
        self.state == AgentState::Waiting
            && self.asking != Reading::Yes
            && self.own_work == Reading::Yes
    }

    /// Not quiet only for what flume could not read of it: neither read
    /// working, asking, nor waiting on work of its own
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    pub fn unread_only(&self) -> bool {
        !self.quiet()
            && !matches!(self.state, AgentState::Working | AgentState::Asking)
            && self.asking != Reading::Yes
            && self.own_work != Reading::Yes
    }

    /// What flume could not read of the agent.
    pub fn unread(&self) -> Vec<String> {
        let mut unread = vec![];
        if self.state == AgentState::Unknown {
            unread.push("the agent's state".to_string());
        }
        if self.asking == Reading::Unknown {
            unread.push("whether the agent is asking".to_string());
        }
        if self.own_work == Reading::Unknown {
            unread.push("whether the agent's own work runs".to_string());
        }
        if self.own_record == Reading::Unknown {
            unread.push("the agent's own record".to_string());
        }
        unread
    }
}

/// Whether the change holds the repetition's group, found by its number
/// and title, with no task of it unticked; a group no longer found is not
/// delivered.
pub(crate) fn group_ticked(facts: &ChangeFacts, group: &GroupHeld) -> bool {
    find_group(facts, group).is_some_and(|at| facts.tasks_of(at).all(|task| task.ticked))
}

/// The index of the repetition's group among the change's groups, found
/// by its number and title.
pub(crate) fn find_group(facts: &ChangeFacts, group: &GroupHeld) -> Option<usize> {
    facts
        .groups
        .iter()
        .position(|found| found.number == group.number && found.title == group.title)
}

/// Whether a delivered start of the stage at `index` is a repetition with
/// a task of the change still unticked at the head its facts were read
/// at: then the stage repeats, and has not ended
/// (a-repeating-stage-works-one-task-group-at-a-time).
pub(crate) fn repeats_on(held: &HeldState, index: usize, facts: &Facts) -> bool {
    held.declared(index).repeats
        && matches!(&facts.change, Some(ChangeRead::Read { facts }) if facts.tasks.iter().any(|task| !task.ticked))
}

/// Whether a kind reads a change.
pub(crate) fn reads_change(kind: &Kind) -> bool {
    let of_change = |deliverable: &Deliverable| {
        matches!(
            deliverable,
            Deliverable::ChangeWritten | Deliverable::TasksTicked | Deliverable::ChangeArchived
        )
    };
    kind.stages
        .iter()
        .any(|stage| stage.deliverables.iter().any(of_change))
        || kind.statechart.iter().any(|statechart| {
            statechart
                .stages
                .values()
                .any(|stage| stage.deliverables.iter().any(of_change))
        })
}

impl Engine {
    /// The launcher's word of `start` in the place `id`, read from its run
    /// folder; none before a word or where it cannot be read.
    pub(crate) fn launched_word(
        &self,
        id: &PlaceId,
        start: &Identity,
    ) -> Option<crate::command::LaunchedWord> {
        let path = format!(
            "{}/{}",
            crate::command::run_folder(&self.store.folder(id), start),
            crate::command::LAUNCHED
        );
        self.store
            .read_file(id, &path)
            .and_then(|text| serde_json::from_str(&text).ok())
    }

    /// Whether `start`'s agent said it started: its profile's answer where
    /// the profile builds started. Otherwise read from flume's launcher: no
    /// where no word stands or it names a difference; else yes where the
    /// terminal reads the program running in the process the word names
    /// and, until the start's prompt is first sent, the agent waiting; no
    /// where it reads it running in no process, in another, or not yet
    /// waiting before its first prompt; and unknown where it cannot read
    /// the process (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
    /// Once its prompt is sent the agent works, and working is no sign of
    /// another agent, so a settle never reads it foreign for that.
    pub(crate) fn started(&self, agent: &dyn Agent, id: &PlaceId, start: &StartHeld) -> Reading {
        let folder = self.store.folder(id);
        if agent.parts().builds(Part::Started) {
            return agent.started(&folder, &start.identity);
        }
        let Some(word) = self.launched_word(id, &start.identity) else {
            return Reading::No;
        };
        if !word.matched {
            return Reading::No;
        }
        let Some(pid) = word.pid else {
            return Reading::Unknown;
        };
        match self.agent_on(start).program_process() {
            ProgramProcess::Unknown { .. } => Reading::Unknown,
            ProgramProcess::Runs { pid: runs } if runs == pid => {
                let prompted = !start.prompt.sendings.is_empty()
                    || start.prompt.carried
                    || start.prompt.received_at.is_some();
                if prompted || self.state_of(Some(agent), id, start) == AgentState::Waiting {
                    Reading::Yes
                } else {
                    Reading::No
                }
            }
            ProgramProcess::Runs { .. } | ProgramProcess::Nothing => Reading::No,
        }
    }

    /// How `start`'s agent began otherwise than its start recorded: its
    /// profile's answer where the profile builds started; otherwise the
    /// launcher's word's differences, each variable by name alone and
    /// whether the program differed; else, with the word's process read,
    /// the terminal reading the program running in another process than
    /// the one the launcher became, as a person runs it again by hand in
    /// its pane; none before a word, or where it matched and the terminal
    /// reads the program in the word's process, in none, or cannot say
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    pub(crate) fn began_otherwise(
        &self,
        agent: &dyn Agent,
        id: &PlaceId,
        start: &StartHeld,
    ) -> Option<Unsettled> {
        let said = self.said_otherwise(agent, id, &start.identity);
        if said.is_some() || agent.parts().builds(Part::Started) {
            return said;
        }
        let pid = self.launched_word(id, &start.identity)?.pid?;
        match self.agent_on(start).program_process() {
            ProgramProcess::Runs { pid: runs } if runs != pid => Some(Unsettled {
                process: true,
                ..Unsettled::default()
            }),
            _ => None,
        }
    }

    /// How the agent under `identity` said that it began otherwise than its
    /// start recorded, as [`Engine::began_otherwise`] reads it, without the
    /// terminal: what the place's folder keeps of a start, one that is over
    /// or replaced among them.
    pub(crate) fn said_otherwise(
        &self,
        agent: &dyn Agent,
        id: &PlaceId,
        identity: &Identity,
    ) -> Option<Unsettled> {
        let unsettled = match agent.parts().builds(Part::Started) {
            true => agent.started_without(&self.store.folder(id), identity),
            false => crate::command::unsettled_of(&self.launched_word(id, identity)?),
        };
        unsettled.map(fitting)
    }
}

impl Engine {
    /// The change of `place` at `head`, read through `change`: once in a pass
    /// over the place.
    pub(crate) fn change_read(
        &self,
        change: &dyn Change,
        place: &PlaceRecord,
        head: &Revision,
    ) -> ChangeRead {
        let (repository, name) = (&place.repository, &place.name);
        self.history.change(repository, head, name, || {
            change.read_change(repository, head, name)
        })
    }

    /// The place's head, unread where its branch gives none, the deliverable of
    /// the stage at `index` and the place's change, every fact read at one head: the one that the
    /// pass over the place read, or, outside a pass, one that stands at the
    /// end of the read, else every fact is read again. A `commits`
    /// deliverable with a commit past its last ask reads the place's tree
    /// through the bound place seam in the same pass, and counts only where
    /// the tree stands at that head and no file git tracks differs from it
    /// (a-deliverable-counts-only-when-made-since-its-stages-last-ask,
    /// flumes-reads-start-no-git-process).
    pub(crate) fn facts(&self, held: &HeldState, bound: &Bound, index: Option<usize>) -> Facts {
        let place = &held.place;
        let head_now = || {
            self.history
                .head(&place.repository, &place.branch)
                .unwrap_or_else(Revision::unread)
        };
        let mut head = head_now();
        loop {
            // Where no head was read, the place is read at its base.
            let at = place.counts_from(&head);
            let change = match (&bound.change, reads_change(&place.kind)) {
                (Some(change), true) => Some(self.change_read(change.as_ref(), place, at)),
                _ => None,
            };
            let (delivered, report) = match index {
                Some(index) => self.delivered(held, bound, index, at, change.as_ref()),
                None => (false, None),
            };
            let commits = index.is_some_and(|index| {
                matches!(
                    held.declared(index).deliverables.first(),
                    Some(Deliverable::Commits)
                )
            });
            let (changed, tree) = match delivered && commits {
                true => tree_at(bound.place.read(&place.place_ref()), at),
                false => (vec![], None),
            };
            let again = head_now();
            if again == head {
                let delivered = delivered && changed.is_empty() && tree.is_none();
                let unmade = index
                    .map(|index| self.unmade(held, index))
                    .unwrap_or_default();
                return Facts {
                    head,
                    delivered: delivered && unmade.is_empty(),
                    deliverable: delivered,
                    changed,
                    tree,
                    report,
                    change,
                    unmade,
                };
            }
            head = again;
        }
    }

    /// The path of `made.jsonl` in the place's own folder, which
    /// `{{made}}` renders.
    pub(crate) fn made_path(&self, place: &PlaceId) -> String {
        format!("{}/{MADE}", self.store.folder(place))
    }

    /// The lines written to `made.jsonl` since the stage's last ask, its
    /// entry or the newest answer `start` took, each as written
    /// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
    pub(crate) fn made_since(&self, place: &PlaceId, start: &StartHeld) -> Vec<Made> {
        self.store
            .made(place)
            .iter()
            .skip(start.last_ask().made_from)
            .map(|line| Made::read(line))
            .collect()
    }

    /// The ask made now of the stage at `index` of the place `held` holds:
    /// the place's branch head where it can be read, the host's time,
    /// how many lines `made.jsonl` holds and, for a stage that proposes,
    /// Boom's last log entry ([`Engine::boom_entry`])
    /// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
    pub(crate) fn ask_now(&self, held: &HeldState, index: usize) -> Ask {
        let place = &held.place;
        Ask {
            at: self.host.now(),
            head: self
                .history
                .head(&place.repository, &place.branch)
                .unwrap_or_else(Revision::unread),
            made_from: self.store.made(&place.id).len(),
            boom: self.boom_entry(held, index),
        }
    }

    /// Boom's last log entry on the place's drive at an ask of the stage
    /// at `index`, where its declaration proposes and the place's binding
    /// names a claims profile: the `last` of one read of the claim store's
    /// sends after the position the drive's notes keep for that profile,
    /// else after entry 0, which writes nothing; or the words of a read
    /// that could not run. None for any other stage, which reaches no
    /// claim store
    /// (a-reader-keeps-its-own-position,
    /// a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    pub(crate) fn boom_entry(&self, held: &HeldState, index: usize) -> Option<BoomEntry> {
        if !held.declared(index).proposes() {
            return None;
        }
        self.last_boom_entry(held)
    }

    /// Boom's last log entry on the place's drive now, or the words of a read
    /// that could not run; none where the place's binding names no claims
    /// profile.
    pub(crate) fn last_boom_entry(&self, held: &HeldState) -> Option<BoomEntry> {
        let profile = held.place.binding.claims.as_deref()?;
        let drive = crate::drive::drive_of(&held.place);
        let after = self
            .drive_notes(drive)
            .and_then(|notes| notes.reads.get(profile).and_then(|read| read.position))
            .unwrap_or(0);
        let read = match self.resolver.claims(profile) {
            Some(claims) => claims.sends(drive, after),
            None => SendsRead::CouldNotRead {
                reason: format!("no claims profile is named {profile}"),
            },
        };
        Some(match read {
            SendsRead::Read { last, .. } => BoomEntry::Read { entry: last },
            SendsRead::CouldNotRead { reason } => BoomEntry::Unread { reason },
        })
    }

    /// The lines a stage's end carries, every line written to
    /// `made.jsonl` since its stage started: from where the stage's count
    /// began, else from the start's own count; each as written
    /// (a-stage-records-what-it-makes-and-flume-carries-it-as-written).
    pub(crate) fn stage_made(&self, held: &HeldState, start: &StartHeld) -> Vec<Made> {
        let stage = held.stages.iter().find(|stage| {
            stage
                .start
                .as_ref()
                .is_some_and(|held| held.identity == start.identity)
        });
        self.store
            .made(&held.place.id)
            .iter()
            .skip(lines_from(stage, start))
            .map(|line| Made::read(line))
            .collect()
    }

    /// Each name the stage at `index` declares it makes that no line
    /// written since its last ask names.
    pub(crate) fn unmade(&self, held: &HeldState, index: usize) -> Vec<String> {
        let makes = &held.declared(index).makes;
        let Some(start) = held.stages[index].start.as_ref() else {
            return makes.clone();
        };
        if makes.is_empty() {
            return vec![];
        }
        let made = self.made_since(&held.place.id, start);
        makes
            .iter()
            .filter(|name| !made.iter().any(|line| line.name() == Some(name.as_str())))
            .cloned()
            .collect()
    }

    /// Whether the stage's deliverable exists at `head`, made since the
    /// stage's last ask, its entry or the newest answer its start took, and
    /// the report it is, for a report form
    /// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
    fn delivered(
        &self,
        held: &HeldState,
        bound: &Bound,
        index: usize,
        head: &Revision,
        change: Option<&ChangeRead>,
    ) -> (bool, Option<String>) {
        let place = &held.place;
        let stage = held.declared(index);
        let Some(start) = held.stages[index].start.as_ref() else {
            return (false, None);
        };
        let asked = start.last_ask();
        let since = place.counts_from(&asked.head);
        let facts = match change {
            Some(ChangeRead::Read { facts }) => Some(facts),
            _ => None,
        };
        let touched = || {
            bound.change.as_ref().is_some_and(|change| {
                self.history
                    .newest_touching(&place.repository, head, since, &change.path(&place.name))
                    .is_some_and(|touch| touch.since)
            })
        };
        match stage.deliverables.first() {
            None | Some(Deliverable::Unreadable { .. }) => (false, None),
            Some(Deliverable::Claims) => (
                self.proposed_since(
                    held,
                    bound,
                    start,
                    held.stages[index]
                        .round
                        .as_ref()
                        .and_then(|round| round.taken),
                ),
                None,
            ),
            Some(Deliverable::Commits) => (
                self.history.holds_since(&place.repository, head, since),
                None,
            ),
            Some(Deliverable::ChangeWritten) => (
                facts.is_some_and(|facts| facts.exists && facts.planning_complete) && touched(),
                None,
            ),
            Some(Deliverable::TasksTicked) => {
                let ticked = match start.group.as_ref().filter(|_| stage.repeats) {
                    Some(group) => facts.is_some_and(|facts| group_ticked(facts, group)),
                    None => facts.is_some_and(|facts| {
                        !facts.tasks.is_empty() && facts.tasks.iter().all(|task| task.ticked)
                    }),
                };
                (ticked && touched(), None)
            }
            Some(Deliverable::ChangeArchived) => (
                facts.is_some_and(|facts| facts.archived)
                    && self.history.holds_since(&place.repository, head, since),
                None,
            ),
            Some(Deliverable::Report { path }) => {
                let path = self.report_path(place, path);
                let written = self
                    .host
                    .write_time(&path)
                    .is_some_and(|written| written > asked.at);
                (written, written.then_some(path))
            }
            Some(Deliverable::CommittedReport { path }) => {
                let committed = self
                    .history
                    .in_commit_since(&place.repository, head, since, path);
                (committed, committed.then(|| path.clone()))
            }
        }
    }

    /// Whether the round on the place's origin holds a version proposed
    /// since the last ask of `start`: one that still waits, proposed in an
    /// entry after the ask's, or an act of the person or the author on one,
    /// in an entry after the ask's and after the last round that the stage
    /// took, `taken`. Where the ask is an answer whose read of Boom's last
    /// entry did not run, or a version's entry cannot be read, what waits is
    /// not known to be made since, and does not count. A round that ended
    /// accepted counts though the stage took it, since it can have resumed an
    /// agent that was cut off and has nothing left to propose
    /// (a-stages-end-takes-the-policy-auto-or-manual,
    /// a-deliverable-counts-only-when-made-since-its-stages-last-ask).
    fn proposed_since(
        &self,
        held: &HeldState,
        bound: &Bound,
        start: &StartHeld,
        taken: Option<u64>,
    ) -> bool {
        let asked = start.last_ask();
        match self.round_of(held, bound) {
            RoundRead::Waiting { versions } => match (&asked.boom, &bound.claims) {
                (Some(BoomEntry::Read { entry }), Some(claims)) => {
                    // The newest is the likeliest made since, so it is read first.
                    versions.iter().rev().any(|version| {
                        claims
                            .proposed_in(version, &held.place.drive)
                            .is_ok_and(|proposed| proposed > *entry)
                    })
                }
                _ => start.asked.is_none() && !versions.is_empty(),
            },
            RoundRead::Ended { end, acts } => acts.iter().any(|act| {
                (end == RoundEnd::Accepted || taken.is_none_or(|taken| act.entry > taken))
                    && match &asked.boom {
                        Some(BoomEntry::Read { entry }) => act.entry > *entry,
                        _ => act.at >= asked.at,
                    }
            }),
            RoundRead::CouldNotRead { .. } => false,
        }
    }

    /// Whether the agent of `start`, whose stage at `index` proposes, was
    /// lost in the middle of its turn, so what it proposed may be half of
    /// its work and opens no round: its record says that a failed call or a
    /// usage limit broke the turn off, or, where the agent is `gone`, does
    /// not say that the turn ended. A live agent's quiet is its terminal's
    /// to say. False for a stage that does not propose, whose agent is asked
    /// nothing (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    pub(crate) fn lost_in_turn(
        &self,
        held: &HeldState,
        index: usize,
        start: &StartHeld,
        gone: bool,
    ) -> bool {
        if !held.declared(index).proposes() {
            return false;
        }
        let folder = self.store.folder(&held.place.id);
        let turn = self
            .agent(&start.program)
            .map_or(TurnRead::Unknown, |agent| {
                agent.turn(&folder, &start.identity)
            });
        match turn {
            TurnRead::Ended => false,
            TurnRead::BrokenOff => true,
            TurnRead::UnderWay | TurnRead::Unknown => gone,
        }
    }

    /// The person's round on what the place `held` proposed, by the origin
    /// that it keeps and its correlation id, read once through the claims profile its binding names, or why it
    /// cannot be read.
    pub(crate) fn round_of(&self, held: &HeldState, bound: &Bound) -> RoundRead {
        let place = &held.place;
        match (&place.claims_origin, &bound.claims) {
            (None, _) => RoundRead::CouldNotRead {
                reason: "the place keeps no origin of its claims".into(),
            },
            (Some(_), Some(claims)) => crate::proposed::round_on(claims.as_ref(), held)
                .unwrap_or(RoundRead::Waiting { versions: vec![] }),
            (Some(_), None) => RoundRead::CouldNotRead {
                reason: format!(
                    "{} binds no claims profile to read the round through",
                    place.repository
                ),
            },
        }
    }

    /// The agent of a place's start, as the terminal and the agent seam
    /// read it, the agent's record read in the place's own folder
    /// (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
    pub(crate) fn read_agent(&self, place: &PlaceId, start: &StartHeld) -> AgentReading {
        let agent = self.agent(&start.program);
        let folder = self.store.folder(place);
        let state = self.state_of(agent.as_deref(), place, start);
        let own_record = own_record(agent.as_deref(), &folder, start);
        match agent {
            Some(agent) => {
                let own_work = self.read_own_work(agent.as_ref(), &folder, start, state);
                AgentReading {
                    state,
                    started: self.started(agent.as_ref(), place, start),
                    asking: if agent.parts().builds(Part::Asking) {
                        agent.asking(&folder, &start.identity)
                    } else {
                        asking_of(state)
                    },
                    own_tasks: self.read_own_tasks(agent.as_ref(), &folder, start, own_work),
                    own_work,
                    own_record,
                }
            }
            None => AgentReading {
                state,
                started: Reading::Unknown,
                asking: Reading::Unknown,
                own_work: Reading::Unknown,
                own_tasks: vec![],
                own_record,
            },
        }
    }

    /// The agent's state: the reading of the terminal its start opened it
    /// in, but asking only where the agent profile's mark says it asks, or
    /// where its profile does not build asking, so the terminal's reading
    /// is its asking, and unknown otherwise, never waiting, so nothing is
    /// typed into a dialog flume cannot name. It reads stopped only where
    /// the agent's observation is exited, and unknown while it comes up or
    /// its watch's sender is out of reach; a terminal's reading of it
    /// stopped while its watch heard no exit reads unknown, so it is not
    /// quiet. Nothing of the agent's own record says whether it ended: its
    /// exit is its terminal's watch's
    /// (one-observation-says-whether-a-starts-agent-lives).
    pub(crate) fn state_of(
        &self,
        agent: Option<&dyn Agent>,
        id: &PlaceId,
        start: &StartHeld,
    ) -> AgentState {
        match self.observe(id, start, crate::Look::Life) {
            Observation::Exited { .. } => AgentState::Stopped,
            Observation::ComingUp | Observation::Unknown { .. } => AgentState::Unknown,
            Observation::Lives { .. } => {
                match self.terminal_state(agent, &self.store.folder(id), start) {
                    AgentState::Stopped => AgentState::Unknown,
                    state => state,
                }
            }
        }
    }

    /// The agent's state as its terminal reads it, asking taken only where
    /// the agent profile's mark says it asks or its profile does not build
    /// asking, and unknown otherwise.
    pub(crate) fn terminal_state(
        &self,
        agent: Option<&dyn Agent>,
        folder: &str,
        start: &StartHeld,
    ) -> AgentState {
        let identity = &start.identity;
        let state = match (self.agent_on(start).state(), agent) {
            (AgentState::Asking, Some(agent))
                if !agent.parts().builds(Part::Asking)
                    || agent.asking(folder, identity) == Reading::Yes =>
            {
                AgentState::Asking
            }
            (AgentState::Asking, _) => AgentState::Unknown,
            (state, _) => state,
        };
        self.watches.note(start, state);
        state
    }

    /// Whether the agent of `start` waits on a question it put to a
    /// person: its profile's answer from its own record where it builds
    /// asking; otherwise the terminal's reading, asking as yes, working,
    /// waiting and stopped as no and unknown as unknown, the profile asked
    /// nothing. Every reading of an agent's asking is this one, so a
    /// settle, a message and the stop check read it alike.
    pub(crate) fn read_asking(
        &self,
        agent: &dyn Agent,
        folder: &str,
        start: &StartHeld,
    ) -> Reading {
        if agent.parts().builds(Part::Asking) {
            return agent.asking(folder, &start.identity);
        }
        let state = self.agent_on(start).state();
        self.watches.note(start, state);
        asking_of(state)
    }

    /// Whether own work the agent of `start` started still runs: its
    /// profile's answer from its own record where it builds own work;
    /// otherwise from `state`, the agent's state as the core read it, and
    /// the settles' readings of it waiting its start holds: none where it
    /// is read stopped, or waiting with the last settle's reading a minute
    /// or more after the first; running where it is read working, asking,
    /// or waiting short of that; unknown where its state is unknown, the
    /// profile asked nothing
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced). Every
    /// reading of an agent's own work is this one, so a settle, status and
    /// the stop check read it alike, and only a settle writes what it
    /// reads.
    pub(crate) fn read_own_work(
        &self,
        agent: &dyn Agent,
        folder: &str,
        start: &StartHeld,
        state: AgentState,
    ) -> Reading {
        if agent.parts().builds(Part::OwnWork) {
            return agent.own_work(folder, &start.identity);
        }
        match state {
            AgentState::Stopped => Reading::No,
            AgentState::Waiting => match start.waiting_read {
                Some(WaitingRead { since, at }) if at.saturating_sub(since) >= OWN_WORK_AFTER => {
                    Reading::No
                }
                _ => Reading::Yes,
            },
            AgentState::Working | AgentState::Asking => Reading::Yes,
            AgentState::Unknown => Reading::Unknown,
        }
    }

    /// Each task of the own work of the agent of `start`, as its profile
    /// names it, asked only where the profile builds own work and `own_work`
    /// reads it running; none otherwise, the profile asked nothing
    /// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said).
    pub(crate) fn read_own_tasks(
        &self,
        agent: &dyn Agent,
        folder: &str,
        start: &StartHeld,
        own_work: Reading,
    ) -> Vec<OwnTask> {
        if own_work == Reading::Yes && agent.parts().builds(Part::OwnWork) {
            fitting_tasks(agent.own_tasks(folder, &start.identity))
        } else {
            vec![]
        }
    }

    /// A settle's reading of each live start of the place whose agent's
    /// profile does not build own work: where its agent is read waiting,
    /// when a settle first read it so, kept, or now where none did, and now
    /// as the last; any other reading clears it; nothing is written where
    /// nothing changed, and a start whose profile builds own work is not
    /// read. Run by a settle alone, so status, the list and a wait write
    /// nothing of it
    /// (status-reads-each-fact-where-it-lives-and-changes-nothing).
    pub(crate) fn read_waiting(&self, id: &PlaceId) {
        let Some(read) = self.store.read(id) else {
            return;
        };
        let readings: Vec<(Identity, bool)> = read
            .state
            .live_starts()
            .filter_map(|(_, start)| {
                let agent = self.agent(&start.program)?;
                if agent.parts().builds(Part::OwnWork) {
                    return None;
                }
                let waiting = self.state_of(Some(agent.as_ref()), id, start) == AgentState::Waiting;
                Some((start.identity.clone(), waiting))
            })
            .collect();
        if readings.is_empty() {
            return;
        }
        self.ask(id, AgentsWaiting { readings });
    }

    /// The agent's last words: its profile's answer from its own record
    /// where it builds last words; otherwise what the terminal shows of
    /// the agent, trimmed as a dialog's words are, none where it shows
    /// nothing, the profile asked nothing. Every reading of an agent's last
    /// words is this one, so an end and status read them alike.
    pub(crate) fn read_last_words(
        &self,
        agent: &dyn Agent,
        folder: &str,
        start: &StartHeld,
    ) -> Option<String> {
        if agent.parts().builds(Part::LastWords) {
            return agent.last_words(folder, &start.identity);
        }
        self.agent_on(start)
            .screen()
            .map(|screen| shown(&screen))
            .filter(|words| !words.is_empty())
    }

    /// The last words of the start's agent, as its own record holds them.
    pub(crate) fn last_said(&self, held: &HeldState, start: &StartHeld) -> Option<String> {
        let folder = self.store.folder(&held.place.id);
        let agent = self.agent(&start.program)?;
        self.read_last_words(agent.as_ref(), &folder, start)
    }

    /// What a stuck, lost or never-begun end carries: the agent's last
    /// words, the newest commits on the place's branch since the start with
    /// the count of all of them, for a prompt never begun what the terminal
    /// shows of the agent, and a repetition's task group. A head that cannot
    /// be read is none, never the start's.
    pub(crate) fn read_out(
        &self,
        held: &HeldState,
        start: &StartHeld,
        never_begun: bool,
    ) -> StageEnd {
        let place = &held.place;
        let head = self.history.head(&place.repository, &place.branch);
        let since = place.counts_from(&start.start_head);
        let commits = head.as_ref().map_or_else(Vec::new, |head| {
            self.history.commits_since(&place.repository, head, since)
        });
        let commit_count = u32::try_from(commits.len()).unwrap_or(u32::MAX);
        StageEnd {
            commits: crate::doors::commits(commits),
            commit_count,
            head,
            last_words: self.last_said(held, start),
            screen: never_begun.then(|| self.agent_on(start).screen()).flatten(),
            made: self.stage_made(held, start),
            group: start.group.clone().map(Box::new),
            ..StageEnd::default()
        }
    }
}

/// What the place's tree, as `read` gives it, holds against `head`: each
/// file git tracks that differs from it, staged or not, an untracked file
/// holding nothing; or why the tree does not count, where the place is
/// gone, could not be read, or stands at another head
/// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
pub(crate) fn tree_at(read: PlaceRead, head: &Revision) -> (Vec<String>, Option<String>) {
    match read {
        PlaceRead::Live {
            head: at, holds, ..
        } if at == *head => (holds.uncommitted, None),
        PlaceRead::Live { head: at, .. } => (
            vec![],
            Some(format!(
                "the place's tree stands at {at}, not at the branch's head {head}"
            )),
        ),
        PlaceRead::Gone => (vec![], Some("the place is gone".into())),
        PlaceRead::CouldNotRead { reason } => (
            vec![],
            Some(format!("the place's tree could not be read: {reason}")),
        ),
    }
}

/// How many lines of `made.jsonl` a stage's end passes over: the stage's
/// own `made_from` where it holds one, else where the stage's count began,
/// else where the start's began, so the end carries every line since the stage started.
pub(crate) fn lines_from(stage: Option<&StageHeld>, start: &StartHeld) -> usize {
    stage
        .and_then(|stage| {
            stage
                .made_from
                .or_else(|| stage.counts.as_ref().map(|counts| counts.made_from))
        })
        .unwrap_or_else(|| start.counted().made_from)
}

/// Whether the agent under the start's identity keeps the record its
/// start began with: an agent the terminal resumed is the stage's only
/// when both its identity and its own record are its start's, and a
/// record the agent seam cannot read is unknown, never taken as the
/// start's
/// (the-agent-seam-answers-from-the-programs-own-record-or-says-unknown).
/// A start whose prompt no reading has named received keeps no record
/// yet, and has none to differ from.
fn own_record(agent: Option<&dyn Agent>, folder: &str, start: &StartHeld) -> Reading {
    let Some(kept) = &start.record else {
        return Reading::Yes;
    };
    let Some(agent) = agent else {
        return Reading::Unknown;
    };
    // A profile that does not build received keeps no record of its
    // agent's, so the start's is read its own, and the profile is asked
    // nothing.
    if !agent.parts().builds(Part::Received) {
        return Reading::Yes;
    }
    match agent.received(folder, &start.identity, &start.prompt.text) {
        Received::Received { record } | Received::NotReceived { record } if &record == kept => {
            Reading::Yes
        }
        Received::Received { .. } | Received::NotReceived { .. } => Reading::No,
        Received::Unknown => Reading::Unknown,
    }
}

/// Whether an agent the terminal reads in `state` asks a person, for a
/// profile that does not build asking.
fn asking_of(state: AgentState) -> Reading {
    match state {
        AgentState::Asking => Reading::Yes,
        AgentState::Working | AgentState::Waiting | AgentState::Stopped => Reading::No,
        AgentState::Unknown => Reading::Unknown,
    }
}

/// What a terminal shows, each line's trailing blanks and the blank lines
/// around it taken off, so a dialog's words and an agent's last words read
/// as it draws them.
pub(crate) fn shown(screen: &str) -> String {
    screen
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim_matches('\n')
        .to_string()
}
