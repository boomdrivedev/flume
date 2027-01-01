//! The id that a caller gives a launch, so that the launch starts once
//! however often it is asked. The id is a fact of the launch in flume's
//! store: the place's launch holds it, and so does its end. flume asks
//! only whether two ids are equal.
//!
//! An ask with an id first looks for the place that holds it, in the store
//! of the launch's drive and in `local`. Where one stands or stood, the ask
//! is answered with it, how it ended among the rest, and starts nothing.
//! The host holds a lock over the id from that look until the launch is
//! made, so two asks at one moment make one place. A refusal before the
//! launch is committed leaves the id free; after any end the id is spent
//! (every-act-of-flume-is-safe-to-repeat).
//!
//! A launch with an id whose maker is gone is finished by the place's next
//! settle, since its caller asks again for the same work
//! (an-act-is-done-only-after-its-event-is-committed). So is a base
//! place's fix, whose id in the store its base's record of it names, and a
//! launch with neither whose first stage was started, since its agent may
//! work already.

use crate::drive::LOCAL_DRIVE;
use crate::machine::asks::requests::ReadinessRead;
use crate::machine::asks::runs::{MakingClaimed, PlaceLive};
use crate::machine::queue::Asks;
use crate::machine::setup::SetupStands;
use crate::machine::state::LastSetup;
use crate::said::launched_with;
use crate::{Answer, Engine};
use flume_seams::*;

/// The most characters that a launch's id has.
const LONGEST: usize = 64;

/// Why flume's store cannot hold `id` as a launch's; none where it can.
pub(crate) fn unfit(id: &str) -> Option<String> {
    let fits = (1..=LONGEST).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'));
    (!fits).then(|| {
        format!(
            "the launch's id {id:?} does not fit: an id is 1 to {LONGEST} letters, digits, _ and -"
        )
    })
}

/// The order of the places of one launch, the greatest the one that it is
/// known by: one with no end, else one that landed, else the last launched.
pub(crate) fn stands_by(facts: &PlaceFacts) -> (u8, Option<Seconds>) {
    let stands = match facts.ended.as_ref().map(|ended| ended.outcome.as_str()) {
        None => 2,
        Some("landed") => 1,
        Some(_) => 0,
    };
    (stands, rfc3339_read(&facts.launch.launched_at))
}

/// A place of a launch's id, as a store holds it.
struct Launched {
    drive: String,
    facts: PlaceFacts,
}

impl Engine {
    /// Launches `launch` once for its id `id`, or answers with the place
    /// that the id has. An id is refused where it does not fit flume's
    /// store, where a store that may hold it cannot be read, and, with no
    /// place of it, on an attached drive, whose launches come as offers
    /// with ids of their own.
    pub(crate) fn launch_once(&self, id: &str, launch: &Launch) -> Answer {
        if let Some(why) = unfit(id) {
            return Answer::refused(why);
        }
        self.settle_attended();
        // The lock's name holds a space, so it is no place's path.
        let turn = PlaceId::new(format!("launch {id}"));
        let _turn = self.host.settle_lock(&turn, true);
        match self.launched_as(id, launch) {
            Ok(Some(found)) => return self.already(id, launch, found),
            Ok(None) => {}
            Err(why) => {
                return Answer::refused(format!(
                    "whether the launch {id} started already is not known: {why}"
                ))
            }
        }
        let drive = self.drive_named(launch);
        if drive != LOCAL_DRIVE {
            return Answer::refused(format!(
                "the launch gives the id {id} on the attached drive {drive}, whose launches with an id come as its offers: give no id, or name no drive"
            ));
        }
        self.launch_now(launch)
    }

    /// The place of the launch's id `id` in the store of the drive that
    /// `launch` names or in `local`, which keeps the places of a drive that
    /// was attached later: the one with no end where one stands, else the
    /// one that landed, else the last launched. Or why a store cannot be
    /// read.
    fn launched_as(&self, id: &str, launch: &Launch) -> Result<Option<Launched>, String> {
        let named = self.drive_named(launch);
        let mut drives = vec![named];
        if drives[0] != LOCAL_DRIVE {
            drives.push(LOCAL_DRIVE.to_string());
        }
        let mut found: Vec<Launched> = vec![];
        for drive in drives {
            let store = self.drives.store(&drive);
            let places = store
                .places()
                .map_err(|why| format!("flume's store {} cannot be read: {why}", store.id()))?;
            let of_id = places
                .into_iter()
                .filter(|facts| facts.launch.launch_id.as_deref() == Some(id));
            found.extend(of_id.map(|facts| Launched {
                drive: drive.clone(),
                facts,
            }));
        }
        Ok(found.into_iter().max_by_key(|of| stands_by(&of.facts)))
    }

    /// The answer to an ask of `launch` whose id `id` the place `found`
    /// has.
    fn already(&self, id: &str, launch: &Launch, found: Launched) -> Answer {
        let Launched { drive, facts } = found;
        let held = match self.held_here(&drive, &facts.id) {
            // One that was tidied is gone, though it is kept for its ends.
            Ok(held) => held.filter(|held| !matches!(held.phase, Phase::Tidied { .. })),
            Err(why) => {
                return Answer::refused(format!(
                    "the launch {id} started already, as the place {} of the drive {drive}: {why}",
                    facts.id
                ))
            }
        };
        let mismatched_fields = self.mismatched(launch, &facts.launch, held.as_deref());
        Answer::AlreadyLaunched {
            launch_id: id.to_string(),
            place: facts.id,
            drive,
            launch: facts.launch,
            end: facts.ended,
            status: held.as_ref().map(|held| self.place_status(held)),
            mismatched_fields,
            brief_compared: held.is_some(),
        }
    }

    /// The names of the fields in which `launch` asks for another work than
    /// the launch `stands`: the repository, the kind in what the ask names
    /// of it, the name, the base, and the brief and the rules while this
    /// host holds the place, `held`.
    fn mismatched(
        &self,
        launch: &Launch,
        stands: &LaunchFacts,
        held: Option<&HeldState>,
    ) -> Vec<String> {
        let place = held.map(|held| &held.place);
        let repository = match place {
            Some(place) => place.repository == launch.repository,
            None => {
                let named = self.repository_name(&launch.repository).address;
                stands.repository == named.and_then(crate::address::recorded)
            }
        };
        let name = place.map_or(&stands.name, |place| &place.name);
        let same = [
            ("repository", repository),
            ("kind", self.names_kind(&launch.kind, &stands.kind)),
            ("name", *name == launch.name),
            ("base", stands.base == launch.base),
            (
                "brief",
                place.is_none_or(|place| {
                    let words = place.brief.as_deref().and_then(launched_with);
                    words == launch.brief.as_deref()
                }),
            ),
            (
                "rules",
                place.is_none_or(|place| place.rules == launch.rules),
            ),
        ];
        same.into_iter()
            .filter(|(_, same)| !same)
            .map(|(field, _)| field.to_string())
            .collect()
    }

    /// Whether the kind that `asked` names is `stands`, a kind's identity,
    /// in each part that `asked` gives.
    fn names_kind(&self, asked: &str, stands: &str) -> bool {
        let kinds = self.resolver.kinds();
        let (Ok(asked), Ok(stands)) = (kinds.read_named(asked), kinds.read_named(stands)) else {
            return asked == stands;
        };
        asked.name == stands.name
            && (asked.source.is_none() || asked.source == stands.source)
            && (asked.version.is_none() || asked.version == stands.version)
    }

    /// Whether the making of `held`, whose maker is gone, is finished and
    /// not undone. It was not refused, and either its first stage is past
    /// not reached, so all before it was made and an agent may work there,
    /// or its launch has an id, or it is a base place's fix, whose number
    /// gives one id in the store, and it is no standing role and no base
    /// place, whose making is one ask that cannot be read back, but for a
    /// base place that took its branch up, which asks nothing.
    pub(crate) fn finishes(&self, held: &HeldState) -> bool {
        let place = &held.place;
        let goes_on = (place.launch_id.is_some() || place.fix_of.is_some())
            && (!crate::base::base_place(&place.kind) || place.take_up.is_some())
            && !place.standing_role();
        (goes_on || first_stage_reached(held))
            && !self
                .store
                .place_state(&place.id)
                .is_some_and(|state| state.refused)
    }

    /// Finishes the making of a place whose maker is gone, from what
    /// stands: the place live where its first stage was started or waits on
    /// the readiness read, its worktree left as its agent has it and
    /// claimed; else the worktree made, taken up or found on the place's branch, then the
    /// readiness and the first stage as a launch gives them. A setup with
    /// no recorded end runs again, whole, since a repeat of its steps
    /// changes nothing. One with a recorded end never runs again, and one
    /// that ended past its limit waits as a failed one does
    /// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
    /// A worktree
    /// that cannot stand ends the launch as refused, with its reason, and
    /// what was made is removed. What cannot be read is left to the next
    /// settle. True when it changed something.
    pub(crate) fn finish_launch(&self, held: &HeldState) -> bool {
        let place = &held.place;
        let id = &place.id;
        if first_stage_reached(held) {
            let live = self.ask(id, PlaceLive).is_some();
            if live {
                self.claim_worktree(id);
            }
            return live;
        }
        let left = |why: &str| {
            self.log(&format!(
                "the place {id}, whose maker is gone, was not finished yet: {why}"
            ));
            false
        };
        let bound = match self.bound(place) {
            Ok(bound) => bound,
            Err(why) => return left(&why),
        };
        if let (true, Some(queue)) = (crate::base::base_place(&place.kind), &bound.merge_queue) {
            return match self.open_base_place(held, queue.as_ref()) {
                Ok(_) => true,
                Err(why) => left(&why),
            };
        }
        let seam = bound.place;
        if let Err(why) = self.make_folder(id) {
            return left(&why);
        }
        match self.stand_worktree(place, seam.as_ref()) {
            Stood::Stands => {}
            Stood::Unread(why) => return left(&why),
            // Somebody else's work can stand there since the launch was
            // recorded, so nothing of it is taken for made.
            Stood::Refused(why) => {
                if let Some(id) = crate::drive::store_id(held.trace.as_ref()) {
                    self.store.keep_unmade(&id);
                }
                return self.undo(held, &why);
            }
        }
        if place.take_up.is_some() {
            self.forget_kept(place);
        }
        if let Err(why) = self.stands_made(id) {
            return left(&why);
        }
        self.claim_worktree(id);
        let state = self.store.place_state(id);
        let Some(setup) = state.map(|state| state.setup.clone()) else {
            return left("it could not be read");
        };
        let by = self.host.command();
        if self.ask(id, MakingClaimed { by }) != Some(true) {
            return false;
        }
        let made = match setup {
            LastSetup::Ended => {
                self.start_first(id);
                return true;
            }
            LastSetup::PastLimit(words) => self.conclude_ready(id, setup_failed(words)),
            LastSetup::None | LastSetup::Runs { .. } | LastSetup::CutOff => {
                self.make_ready(id, &place.base_revision, seam.as_ref())
            }
        };
        if let Err(why) = made {
            // A making that the store refused is this settle's no more: the
            // next one goes on with it.
            self.log(&why);
            return false;
        }
        true
    }

    /// Whether the store says that what the place `id` stands on was made.
    pub(crate) fn stood_made(&self, id: &PlaceId) -> bool {
        let state = self.store.place_state(id);
        state.is_some_and(|state| state.made.is_some())
    }

    /// The setup of a live place that a retry asked for and a stop cut off,
    /// before anything of the place starts: run again, whole. One that ended
    /// past its limit is written as a failed step. None where nothing of it is
    /// left to do, else whether something changed
    /// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
    pub(crate) fn setup_goes_on(&self, id: &PlaceId, held: &HeldState) -> Option<bool> {
        held.readiness.failed()?;
        // A setup that cannot run does not begin.
        self.bound(&held.place).ok()?;
        let waits = |stage: &StageHeld| stage.state == StageState::WaitingOnReadiness;
        let waiting = held.stages.iter().position(waits);
        let index = waiting.or(held.current).unwrap_or(0);
        let unwritten = |why: String| {
            self.log(&format!("the place {id} was not set up again: {why}"));
            Some(false)
        };
        let stands = match self.told(id, Asks::SetupGoesOn) {
            Ok(Some(told)) => *told.downcast().expect("what stands of the setup"),
            Ok(None) => return None,
            Err(why) => return unwritten(why),
        };
        match stands {
            SetupStands::Settled | SetupStands::Runs => None,
            SetupStands::PastLimit(words) => {
                let read = ReadinessRead {
                    stage: index,
                    readiness: setup_failed(words),
                };
                match self.ask_or_why(id, read) {
                    Ok(_) => Some(true),
                    Err(why) => unwritten(why),
                }
            }
            // It runs beside the place's task under flume host, as a
            // launch's does (a-readiness-runs-beside-its-places-task).
            SetupStands::Begun => {
                if let Some(beside) = &self.beside {
                    let id = id.clone();
                    beside(Box::new(move |core: &Engine| {
                        let Some(read) = core.store.read(&id) else {
                            return;
                        };
                        match core.set_up_again(&id, &read.state, index) {
                            Ok(_) => drop(core.settle_place(&id)),
                            Err(why) => core.log(&why),
                        }
                    }));
                } else if let Err(why) = self.set_up_again(id, held, index) {
                    return unwritten(why);
                }
                Some(true)
            }
        }
    }

    /// Runs the setup of the place again, whose act began, for its stage at
    /// `index`, and writes what came of it. It gives the failed step where
    /// the stage waits on it. Or why there is none: its seams do not bind, or
    /// the store refused the end of the setup. Nobody runs it then, and the
    /// place's next settle runs it again. The setup of a kind that the host's
    /// settings do not take is not run, and is written as failed with their
    /// words.
    pub(crate) fn set_up_again(
        &self,
        id: &PlaceId,
        held: &HeldState,
        index: usize,
    ) -> Result<Option<String>, String> {
        let place = &held.place;
        let read = self.bound(place).and_then(|bound| {
            let readiness = match self.untaken_here(place) {
                Some(words) => setup_failed(words),
                None => crate::set_up::readied(bound.place.as_ref(), place, &place.base_revision),
            };
            let readiness = crate::launch::named_steps(readiness);
            let failed = readiness
                .failed()
                .map(|step| format!("{}: {}", step.step, step.words))
                .filter(|_| !place.kind.starts_unready);
            let read = ReadinessRead {
                stage: index,
                readiness,
            };
            match self.ask_or_why(id, read)? {
                Some(()) => Ok(failed),
                None => Err(format!("the place {id} did not take it")),
            }
        });
        read.map_err(|why| {
            self.store.leave_setup(id);
            format!("the setup of the place {id} has no end on record, so its next settle runs it again: {why}")
        })
    }

    /// The worktree of `place` on its branch, as the maker left it or made
    /// now.
    fn stand_worktree(&self, place: &PlaceRecord, seam: &dyn Place) -> Stood {
        let (branch, location) = (&place.branch, &place.location);
        match seam.read(&place.place_ref()) {
            // One that no act of this launch is known to have made is taken
            // for its own only as a make leaves it, with no work in it.
            PlaceRead::Live {
                branch: on,
                head,
                holds,
            } if on == *branch => {
                let new = place.take_up.as_ref().unwrap_or(&place.base_revision);
                if self.stood_made(&place.id) || !holds.any() && head == *new {
                    return Stood::Stands;
                }
                if seam.cut_off(&place.place_ref()).is_none() {
                    return Stood::Refused(format!(
                        "something already stands at {location}, with work that this launch did not make"
                    ));
                }
                // What a cut off make left on the place's own branch goes, and
                // the worktree is made anew.
                if let Removed::Refused { words, .. } = self.removed(seam, place) {
                    let stands = crate::launch::already_stands(seam, place);
                    return Stood::Refused(format!("{stands}; flume could not clear it: {words}"));
                }
            }
            PlaceRead::Live { branch: on, .. } => {
                return Stood::Refused(format!(
                    "the worktree at {location} is on {on}, not on {branch}"
                ))
            }
            PlaceRead::CouldNotRead { reason } => return Stood::Unread(reason),
            PlaceRead::Gone => {}
        }
        // The maker may have cut the branch, which then stands where it was
        // cut.
        let cut = self
            .history
            .head(&place.repository, branch)
            .map(|_| &place.base_revision);
        let at = place.take_up.as_ref().or(cut);
        match crate::launch::worktree_refused(seam, place, at) {
            None => Stood::Stands,
            Some(why) => Stood::Refused(why),
        }
    }
}

/// Whether the first stage of a place in the making was started, or waits.
fn first_stage_reached(held: &HeldState) -> bool {
    let first = held.stages.first();
    first.is_some_and(|stage| stage.state != StageState::NotReached)
}

/// The step that a setup which did not run to its end is written as.
pub(crate) const NOT_SET_UP: &str = "setup";

/// The readiness of a setup that did not run to its end: one failed step,
/// with `words` saying why.
fn setup_failed(words: String) -> Readiness {
    Readiness {
        steps: vec![ReadyStep {
            step: NOT_SET_UP.into(),
            passed: false,
            words,
        }],
    }
}

/// What became of a worktree that a settle finishes.
enum Stood {
    Stands,
    Unread(String),
    Refused(String),
}
