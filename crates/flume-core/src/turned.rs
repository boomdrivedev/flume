//! One turn of a place that a test decides, by the writer that every ask of
//! the place goes through: the state is stamped as a decision's is, its
//! events are made from the difference, and the place's stores take them.

use crate::held::Step;
use crate::machine::queue::Standing;
use crate::machine::words::Known;
use crate::Engine;
use flume_seams::{
    rfc3339_of, HeldState, LeaseFacts, OfferFacts, OfferedFacts, PlaceId, Written, LOCAL_DRIVE,
};

/// The words of a take whose entry the merge queue no longer holds, by which
/// its end says that there is no record of it.
pub const TAKE_GONE: &str = crate::machine::asks::merges::GONE;

impl Engine {
    /// Has one turn of the place at `place` decide `change`, for a test that
    /// holds an event to what a decision can leave, beside [`Engine::put`],
    /// which launches a place as it is given. Or why no event says the
    /// change, or a store refused the events, and nothing of it stands.
    pub fn turned(
        &self,
        place: &PlaceId,
        change: impl FnOnce(&mut HeldState),
    ) -> Result<(), String> {
        let at = self.store.at(place)?;
        let standing = Standing {
            at: at.ok_or_else(|| format!("no place stands at {place}"))?,
            now: self.host.now(),
            random: self.host.secret().0,
            known: Known {
                home: self.host.login("HOME"),
                ..Known::default()
            },
            on_branch: None,
            begun: Default::default(),
            deliveries: None,
        };
        let decided = standing.decided(&self.new_id(32), |held, _| {
            change(held);
            Step::Write(())
        })?;
        let Some(change) = decided.change else {
            return Err("the change changes nothing".into());
        };
        match self
            .store
            .write(&standing.at, change.changed, change.with)?
        {
            Written::Written { .. } => Ok(()),
            Written::Moved => Err(format!("the place {place} moved meanwhile")),
        }
    }

    /// Ends the launch of the place at `place` as refused, for `why`, and
    /// lets go of it, as a launch does whose place could not be made.
    pub fn let_go_as_refused(&self, place: &PlaceId, why: &str) -> Result<(), String> {
        let standing = self.store.registered_at(place)?;
        let (id, _) = standing.ok_or_else(|| format!("no place stands at {place}"))?;
        self.end_launch(place, &id, why)?;
        self.let_go_of(place)
    }

    /// Commits the end of the place `place`, which a take of the launch
    /// `launch` in `repository` never made, as a refused offer's is.
    pub fn refused_offer(
        &self,
        repository: &str,
        place: &str,
        launch: &str,
        words: &str,
    ) -> Result<(), String> {
        let offer = OfferFacts {
            launch: launch.into(),
            offer: OfferedFacts {
                lease: 1,
                expires_at: rfc3339_of(self.host.now()),
                repository: repository.into(),
                kind: "fix".into(),
                name: "one".into(),
                brief: "Mend it.".into(),
                base: None,
                stream: None,
                priority: 0,
                intent: None,
                hold_submission: false,
                parameters: None,
                planned_work: None,
                saved: None,
                elaboration: None,
                host: None,
            },
            lease: 1,
            leases: vec![],
        };
        let lease = LeaseFacts {
            launch: launch.into(),
            number: 1,
        };
        let ended = self.refused_take(&offer, place, &lease, words);
        self.drives.store(LOCAL_DRIVE).commit(&[ended]).map(drop)
    }
}
