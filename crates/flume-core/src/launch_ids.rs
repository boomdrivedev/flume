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
use crate::machine::asks::runs::{MakingClaimed, PlaceLive};
use crate::{Answer, Engine};
use flume_seams::*;

/// The most characters that a launch's id has.
const LONGEST: usize = 64;

/// Why flume's store cannot hold `id` as a launch's; none where it can.
fn unfit(id: &str) -> Option<String> {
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
        Ok(found.into_iter().max_by_key(|of| {
            let ended = of.facts.ended.as_ref();
            let stands = match ended.map(|ended| ended.outcome.as_str()) {
                None => 2,
                Some("landed") => 1,
                Some(_) => 0,
            };
            (stands, rfc3339_read(&of.facts.launch.launched_at))
        }))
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
    /// of it, the name, the base, and the brief while this host holds the
    /// place, `held`.
    fn mismatched(
        &self,
        launch: &Launch,
        stands: &LaunchFacts,
        held: Option<&HeldState>,
    ) -> Vec<String> {
        let place = held.map(|held| &held.place);
        let repository = match place {
            Some(place) => place.repository == launch.repository,
            None => stands.repository == self.repository_name(&launch.repository).address,
        };
        let name = place.map_or(&stands.name, |place| &place.name);
        let same = [
            ("repository", repository),
            ("kind", self.names_kind(&launch.kind, &stands.kind)),
            ("name", *name == launch.name),
            ("base", stands.base == launch.base),
            (
                "brief",
                place.is_none_or(|place| place.brief == launch.brief),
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
    /// gives one id in the store, and it is no base place and no standing
    /// role, whose making is one ask that cannot be read back.
    pub(crate) fn finishes(&self, held: &HeldState) -> bool {
        let place = &held.place;
        let goes_on = (place.launch_id.is_some() || place.fix_of.is_some())
            && !crate::base::base_place(&place.kind)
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
    /// readiness and the first stage as a launch gives them. A worktree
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
        let seam = match self.bound(place) {
            Ok(bound) => bound.place,
            Err(why) => return left(&why),
        };
        if let Err(why) = self.make_folder(id) {
            return left(&why);
        }
        match self.stand_worktree(place, seam.as_ref()) {
            Stood::Stands => {}
            Stood::Unread(why) => return left(&why),
            Stood::Refused(why) => return self.undo(held, &why),
        }
        if place.take_up.is_some() {
            self.forget_kept(place);
        }
        if let Err(why) = self.stands_made(id) {
            return left(&why);
        }
        self.claim_worktree(id);
        let by = self.host.command();
        if self.ask(id, MakingClaimed { by }) != Some(true) {
            return false;
        }
        if let Err(why) = self.make_ready(id, &place.base_revision, seam.as_ref()) {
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
                return match self.stood_made(&place.id) || !holds.any() && head == *new {
                    true => Stood::Stands,
                    false => Stood::Refused(format!(
                        "something already stands at {location}, with work that this launch did not make"
                    )),
                };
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

/// What became of a worktree that a settle finishes.
enum Stood {
    Stands,
    Unread(String),
    Refused(String),
}
