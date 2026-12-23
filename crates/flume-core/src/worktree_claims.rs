//! flume host as each place's one submitter
//! (a-worktree-names-its-one-submitter): the claim of a place's worktree
//! in the merge queue for flume host, made at its launch, at flume host's
//! start and again after each settle while the merge queue refuses it,
//! and released before the place is removed; and the memory of each
//! claim, which flume host holds for every engine it builds. A refused
//! claim leaves the launch whole, and is said once for each words the
//! merge queue gives. Only flume host's engine, or an engine built with
//! no submitter, makes a claim, a submit, a take or a release; an engine
//! with a submitter asks it for each act and makes no call of the merge
//! queue seam's for it. The merge queue keeps each claim in its own store, so flume
//! keeps no copy in its store.

use crate::base::base_place;
use crate::submit::refusal;
use crate::{lock, Answer, Engine};
use flume_seams::*;
use std::collections::BTreeMap;
use std::sync::Mutex;

/// What the memory holds of one place's claim.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Held {
    /// The merge queue took it: it is not asked again while flume host
    /// runs.
    Taken,
    /// The merge queue offers no claim: it is not asked again while flume
    /// host runs.
    NotOffered,
    /// The merge queue refused it with `words`, which are said once,
    /// `said` once they were.
    Refused { words: String, said: bool },
    /// It was released before its place is removed: no claim of it
    /// stands, and none is asked again.
    Released,
}

/// Each place's worktree claim as flume host holds it in its memory:
/// taken, not offered, or refused with the merge queue's words, and the
/// refusals not yet said. flume host holds one for every engine it
/// builds, since an engine lives one settle; an engine built with none
/// holds its own (a-worktree-names-its-one-submitter).
#[derive(Debug, Default)]
pub struct WorktreeClaims(Mutex<BTreeMap<PlaceId, Held>>);

impl WorktreeClaims {
    /// Whether the place's claim is to be asked: none held, or one the
    /// merge queue refused.
    pub fn wants(&self, place: &PlaceId) -> bool {
        !matches!(
            lock(&self.0).get(place),
            Some(Held::Taken | Held::NotOffered | Held::Released)
        )
    }

    /// Whether no claim of the place stands for flume host to release: the
    /// merge queue refused it or offers none, or it was released.
    pub fn none_stands(&self, place: &PlaceId) -> bool {
        matches!(
            lock(&self.0).get(place),
            Some(Held::Refused { .. } | Held::NotOffered | Held::Released)
        )
    }

    /// The place's claim released, so none of it stands.
    pub fn released(&self, place: &PlaceId) {
        lock(&self.0).insert(place.clone(), Held::Released);
    }

    /// The places whose claim the merge queue refused, in order.
    pub fn refused_places(&self) -> Vec<PlaceId> {
        lock(&self.0)
            .iter()
            .filter(|(_, held)| matches!(held, Held::Refused { .. }))
            .map(|(place, _)| place.clone())
            .collect()
    }

    /// The merge queue's answer to the place's claim kept: a refusal in
    /// the words it was last said in stays said, and one in other words
    /// waits to be said.
    pub fn record(&self, place: &PlaceId, answer: &WorktreeClaimed) {
        let mut held = lock(&self.0);
        let now = match answer {
            WorktreeClaimed::Taken => Held::Taken,
            WorktreeClaimed::NotOffered => Held::NotOffered,
            WorktreeClaimed::Refused { reason } => Held::Refused {
                words: reason.clone(),
                said: matches!(
                    held.get(place),
                    Some(Held::Refused { words, said: true }) if words == reason
                ),
            },
        };
        held.insert(place.clone(), now);
    }

    /// Each refusal not yet said, with its place, in order, marked said.
    pub fn unsaid(&self) -> Vec<(PlaceId, String)> {
        lock(&self.0)
            .iter_mut()
            .filter_map(|(place, held)| match held {
                Held::Refused { words, said } if !*said => {
                    *said = true;
                    Some((place.clone(), words.clone()))
                }
                _ => None,
            })
            .collect()
    }

    /// The place gone from the memory, with the place.
    pub fn forget(&self, place: &PlaceId) {
        lock(&self.0).remove(place);
    }
}

/// Whether the place has a worktree of its own for flume host to claim:
/// a base place and a standing role's place have none.
pub(crate) fn has_worktree(place: &PlaceRecord) -> bool {
    !base_place(&place.kind) && !place.standing_role()
}

impl Engine {
    /// `act` made by this engine as flume host's, with the checks that
    /// the core makes for it, whatever submitter it holds: the answer
    /// flume host's `submitter` ask gives, `Ok` once it is made, or the
    /// words why it was not (a-worktree-names-its-one-submitter). A place
    /// this host holds no place for is refused naming it.
    pub fn act_as_submitter(&self, act: &SubmitterAct) -> Result<(), String> {
        let place = act.place();
        if self.store.read(place).is_none() {
            return Err(format!("no place {place} stands on this host"));
        }
        match act {
            SubmitterAct::Claim { place } => match self.claim_here(place) {
                Some(WorktreeClaimed::Refused { reason }) => Err(reason),
                _ => Ok(()),
            },
            SubmitterAct::Submit { place, retried } => {
                self.submit_here(place, *retried)?;
                // A caller waits on a retry's answer, so the merge queue's
                // refusal is one; a settle's own submit was made, and its
                // refusal is the place's verdict.
                match self.store.read(place) {
                    Some(read) if *retried => refusal(&read.state).map_or(Ok(()), Err),
                    _ => Ok(()),
                }
            }
            SubmitterAct::Take { place } => match self.take_here(place) {
                Answer::Refused { refusal } => Err(refusal.reason),
                _ => Ok(()),
            },
            SubmitterAct::Release { place } => match self.release_here(place) {
                Some(words) => Err(words),
                None => Ok(()),
            },
        }
    }

    /// `act` asked of the engine's submitter, where it holds one: its
    /// answer, the words of a refusal logged, and those of no answer as an
    /// act not known yet; none where it holds no submitter, and makes the
    /// act itself (flume-confirms-an-outcome-only-once-it-acted-on-it).
    pub(crate) fn ask_submitter(&self, act: SubmitterAct) -> Option<Result<(), NotMade>> {
        let submitter = self.submitter.as_ref()?;
        let answer = submitter.act(&act);
        match &answer {
            Ok(()) => {}
            Err(NotMade::Refused(words)) => self.log(&format!(
                "flume host did not {} {}: {words}",
                act.word(),
                act.place()
            )),
            Err(NotMade::Unanswered(words)) => self.log(&format!(
                "flume host gave no answer to the {} of {}, so whether it was made is not known yet: {words}",
                act.word(),
                act.place()
            )),
        }
        Some(answer)
    }

    /// The place's worktree claimed for flume host, by flume host: asked
    /// of the submitter where the engine holds one, else made here.
    pub(crate) fn claim_worktree(&self, id: &PlaceId) {
        if self
            .ask_submitter(SubmitterAct::Claim { place: id.clone() })
            .is_none()
        {
            self.claim_here(id);
        }
    }

    /// The place's worktree claimed through the merge queue seam, where it
    /// has one, and the answer kept in the memory: a place with no merge
    /// queue bound is offered none. None where the place is gone, which
    /// leaves the memory, or has no worktree.
    fn claim_here(&self, id: &PlaceId) -> Option<WorktreeClaimed> {
        let Some(read) = self.store.read(id) else {
            self.worktree_claims.forget(id);
            return None;
        };
        let place = read.state.place;
        if !has_worktree(&place) {
            return None;
        }
        let answer = match self.bound(&place).ok().and_then(|bound| bound.merge_queue) {
            Some(queue) => queue.claim_worktree(&place.place_ref()),
            None => WorktreeClaimed::NotOffered,
        };
        self.worktree_claims.record(id, &answer);
        Some(answer)
    }

    /// Claims the worktree of every live place with one whose claim the
    /// memory does not hold taken or not offered, as flume host does once
    /// its stores are open, so a place made before flume host started is
    /// claimed (a-worktree-names-its-one-submitter).
    pub fn claim_live_worktrees(&self) {
        let live: Vec<PlaceId> = self
            .store
            .read_every()
            .into_iter()
            .filter(|read| read.state.phase == Phase::Live && has_worktree(&read.state.place))
            .map(|read| read.state.place.id)
            .filter(|id| self.worktree_claims.wants(id))
            .collect();
        for id in live {
            self.claim_worktree(&id);
        }
    }

    /// Claims again each place whose claim the memory holds refused, as
    /// flume host does after each settle; a place no longer live leaves
    /// the memory.
    pub fn claim_refused_worktrees(&self) {
        for id in self.worktree_claims.refused_places() {
            match self.store.read(&id) {
                Some(read) if read.state.phase == Phase::Live => self.claim_worktree(&id),
                Some(_) => {}
                None => self.worktree_claims.forget(&id),
            }
        }
    }

    /// Each refusal of a claim the memory holds not yet said, with its
    /// place, marked said: flume host says each in one line.
    pub fn unsaid_worktree_refusals(&self) -> Vec<(PlaceId, String)> {
        self.worktree_claims.unsaid()
    }

    /// The claim of the place's worktree released, before the place is
    /// removed: asked of the submitter where the engine holds one, else
    /// made here. The words of a refused release, none where it was
    /// released or none was asked: the place is removed all the same,
    /// since the merge queue drops the claim of a worktree that is gone.
    pub(crate) fn release_worktree(&self, id: &PlaceId) -> Option<String> {
        match self.ask_submitter(SubmitterAct::Release { place: id.clone() }) {
            Some(answer) => answer.err().map(|not_made| not_made.to_string()),
            None => self.release_here(id),
        }
    }

    /// The release made through the merge queue seam, where the place has
    /// a worktree and the memory holds a claim of it that may stand: the
    /// merge queue's words where it refused it. A release taken is kept,
    /// so a place kept after it asks none again.
    fn release_here(&self, id: &PlaceId) -> Option<String> {
        let read = self.store.read(id)?;
        let place = read.state.place;
        if !has_worktree(&place) || self.worktree_claims.none_stands(id) {
            return None;
        }
        let queue = self
            .bound(&place)
            .ok()
            .and_then(|bound| bound.merge_queue)?;
        match queue.release_worktree(&place.place_ref()) {
            WorktreeReleased::Refused { reason } => Some(reason),
            WorktreeReleased::Released | WorktreeReleased::NotOffered => {
                self.worktree_claims.released(id);
                None
            }
        }
    }

    /// The place gone from the memory, once it is removed.
    pub(crate) fn forget_worktree(&self, id: &PlaceId) {
        self.worktree_claims.forget(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refused(words: &str) -> WorktreeClaimed {
        WorktreeClaimed::Refused {
            reason: words.into(),
        }
    }

    #[test]
    fn a_worktree_claims_memory_says_each_refusal_once() {
        let memory = WorktreeClaims::default();
        let (one, two, three) = (
            PlaceId::new("/r/places/fix--one"),
            PlaceId::new("/r/places/fix--two"),
            PlaceId::new("/r/places/fix--three"),
        );
        assert!(memory.wants(&one), "a place it holds nothing of");
        memory.record(&one, &WorktreeClaimed::Taken);
        memory.record(&two, &WorktreeClaimed::NotOffered);
        assert!(!memory.wants(&one), "a taken claim is never asked again");
        assert!(!memory.wants(&two), "nor one not offered");
        assert!(memory.unsaid().is_empty(), "nothing refused");

        memory.record(&three, &refused("the merge queue is down"));
        assert!(memory.wants(&three), "a refused claim is asked again");
        assert_eq!(memory.refused_places(), vec![three.clone()]);
        assert_eq!(
            memory.unsaid(),
            vec![(three.clone(), "the merge queue is down".to_string())]
        );
        assert!(memory.unsaid().is_empty(), "said once");
        memory.record(&three, &refused("the merge queue is down"));
        memory.record(&three, &refused("the merge queue is down"));
        assert!(
            memory.unsaid().is_empty(),
            "the same words are not said again"
        );
        memory.record(&three, &refused("it is claimed for /tmp/other.sock"));
        assert_eq!(
            memory.unsaid(),
            vec![(
                three.clone(),
                "it is claimed for /tmp/other.sock".to_string()
            )],
            "said again once its words change"
        );
        memory.record(&three, &WorktreeClaimed::Taken);
        assert!(!memory.wants(&three) && memory.refused_places().is_empty());

        assert!(
            memory.none_stands(&two),
            "no claim offered stands to release"
        );
        assert!(!memory.none_stands(&one));
        memory.released(&one);
        assert!(memory.none_stands(&one) && !memory.wants(&one), "released");
        memory.forget(&one);
        assert!(memory.wants(&one), "gone with its place");
    }
}
