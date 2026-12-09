//! The claims seam: the hand-overs in flight. A settle claims each
//! delivery of a batch for its recipient before it sends, so two settles
//! at once hand it once, and lets go of the claim once the hand-over is
//! committed or the send was not made (75; core.4). flume host holds every
//! claim in its memory alone, and every other process reaches them
//! through flume host's socket: no host keeps a document of claims, and
//! no claim outlives flume host
//! (flume-host-holds-the-claims-of-hand-overs-in-flight,
//! each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
//! It names no tool.

use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::Seconds;

/// A delivery claimed for a recipient before it is handed: the drive whose
/// store holds the delivery, its key, the recipient, when it was claimed,
/// whether its send is still unanswered, and, where a start of a role's
/// run claimed it for its prompt, that start's identity. A claim holds its
/// delivery out of every later batch to its recipient.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    pub drive: String,
    pub key: String,
    pub recipient: String,
    pub at: Seconds,
    /// True from the claim until the send is answered. A claim a settle
    /// ended mid-send leaves sending is recorded by no other settle, since
    /// the terminal may have typed it, and its delivery waits for the
    /// recipient's inbox, a wait or its session's start.
    pub sending: bool,
    /// The start of a role's run whose prompt carries the delivery, read
    /// received before its hand-over is committed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<String>,
}

/// Which claim: its delivery's key, its recipient and when it was claimed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claimed {
    pub key: String,
    pub recipient: String,
    pub at: Seconds,
}

impl Claim {
    /// Which claim it is.
    pub fn which(&self) -> Claimed {
        Claimed {
            key: self.key.clone(),
            recipient: self.recipient.clone(),
            at: self.at,
        }
    }

    /// Whether it is the claim `which` names.
    pub fn is(&self, which: &Claimed) -> bool {
        self.key == which.key && self.recipient == which.recipient && self.at == which.at
    }

    /// Whether it claims the delivery under `key` for `recipient`.
    pub fn holds(&self, key: &str, recipient: &str) -> bool {
        self.key == key && self.recipient == recipient
    }
}

/// The claims seam. flume host implements it in its memory, the socket's
/// client asks flume host for each call, and the fakes hold their claims
/// in memory
/// (flume-host-holds-the-claims-of-hand-overs-in-flight,
/// each-command-of-flume-asks-flume-host).
pub trait Claims: Send + Sync {
    /// Takes each of `claims`, in order, each refused where a claim of its
    /// delivery's key and its recipient stands, one this call took before
    /// it among them; the claims taken, in order. It answers why where the
    /// claims cannot be reached, and takes none then.
    fn claim(&self, claims: &[Claim]) -> Result<Vec<Claim>, String>;

    /// Each claim that stands, in the order they were taken.
    fn read(&self) -> Result<Vec<Claim>, String>;

    /// Marks each claim that `which` names answered: its send no longer
    /// unanswered. A claim that does not stand is passed over.
    fn answered(&self, which: &[Claimed]) -> Result<(), String>;

    /// Lets go of each claim that `which` names. A claim that does not
    /// stand is passed over.
    fn release(&self, which: &[Claimed]) -> Result<(), String>;
}

/// Claims held in one process's memory, behind a mutex: flume host's, and
/// an engine's own where it is built with no other. They go with the
/// process.
#[derive(Debug, Default)]
pub struct HeldClaims {
    claims: Mutex<Vec<Claim>>,
}

impl HeldClaims {
    fn held(&self) -> std::sync::MutexGuard<'_, Vec<Claim>> {
        self.claims
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Lets go of every claim, as flume host's restart does.
    pub fn clear(&self) {
        self.held().clear();
    }
}

impl Claims for HeldClaims {
    fn claim(&self, claims: &[Claim]) -> Result<Vec<Claim>, String> {
        let mut held = self.held();
        let mut taken = vec![];
        for claim in claims {
            if held
                .iter()
                .any(|standing| standing.holds(&claim.key, &claim.recipient))
            {
                continue;
            }
            held.push(claim.clone());
            taken.push(claim.clone());
        }
        Ok(taken)
    }

    fn read(&self) -> Result<Vec<Claim>, String> {
        Ok(self.held().clone())
    }

    fn answered(&self, which: &[Claimed]) -> Result<(), String> {
        for claim in self.held().iter_mut() {
            if which.iter().any(|which| claim.is(which)) {
                claim.sending = false;
            }
        }
        Ok(())
    }

    fn release(&self, which: &[Claimed]) -> Result<(), String> {
        self.held()
            .retain(|claim| !which.iter().any(|which| claim.is(which)));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim(key: &str, at: Seconds) -> Claim {
        Claim {
            drive: "local".into(),
            key: key.into(),
            recipient: "ops".into(),
            at,
            sending: true,
            start: None,
        }
    }

    /// A claim of a delivery for a recipient that stands refuses a second,
    /// marked answered it reads so, and let go of none stands
    /// (flume-host-holds-the-claims-of-hand-overs-in-flight).
    #[test]
    fn held_claims_refuse_a_claim_that_stands() {
        let claims = HeldClaims::default();
        let first = claim("message/east/ops/0a1b2c3d", 10);
        assert_eq!(
            claims.claim(std::slice::from_ref(&first)),
            Ok(vec![first.clone()])
        );
        assert_eq!(
            claims.claim(&[claim("message/east/ops/0a1b2c3d", 11)]),
            Ok(vec![])
        );
        claims.answered(&[first.which()]).unwrap();
        let read = claims.read().unwrap();
        assert_eq!(read.len(), 1);
        assert!(!read[0].sending);
        claims.release(&[first.which()]).unwrap();
        assert_eq!(claims.read(), Ok(vec![]));
        let both = [claim("a", 12), claim("b", 12)];
        assert_eq!(claims.claim(&both), Ok(both.to_vec()));
        claims.clear();
        assert_eq!(claims.read(), Ok(vec![]));
    }

    /// A claim reads and writes back as its JSON, `start` only where one
    /// is named.
    #[test]
    fn a_claim_round_trips() {
        let mut claim = claim("message/east/planner/0a1b2c3d", 1_794_150_180);
        let json = serde_json::to_value(&claim).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "drive": "local",
                "key": "message/east/planner/0a1b2c3d",
                "recipient": "ops",
                "at": 1_794_150_180,
                "sending": true,
            })
        );
        claim.start = Some("acme-ops--east-ops-turn-1".into());
        let back: Claim = serde_json::from_value(serde_json::to_value(&claim).unwrap()).unwrap();
        assert_eq!(back, claim);
        let which: Claimed =
            serde_json::from_value(serde_json::to_value(claim.which()).unwrap()).unwrap();
        assert!(claim.is(&which));
    }
}
