use crate::{lock, Log};
use flume_seams::{Claim, Claimed, Claims, HeldClaims};
use std::sync::Mutex;

/// The claims seam: one list in memory, which every engine a test builds
/// over the same fakes shares through one `Arc`, refusing a claim of a
/// delivery and recipient that stands, as flume host's claims do; each
/// call logged. A test clears them as flume host's restart does (75;
/// flume-host-holds-the-claims-of-hand-overs-in-flight).
#[derive(Default)]
pub struct FakeClaims {
    held: HeldClaims,
    /// What runs once just before the next claim is decided, where a test
    /// gave it.
    before_claim: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
    pub log: Log,
}

impl FakeClaims {
    /// `act` runs once, just before the next claim is decided, so a test
    /// meets a claim with another act.
    pub fn before_next_claim(&self, act: impl FnOnce() + Send + 'static) {
        lock(&self.before_claim).push(Box::new(act));
    }

    /// Lets go of every claim, as flume host's restart does: no claim
    /// outlives flume host.
    pub fn restart(&self) {
        self.log.push("restart");
        self.held.clear();
    }
}

impl Claims for FakeClaims {
    fn claim(&self, claims: &[Claim]) -> Result<Vec<Claim>, String> {
        let acts: Vec<Box<dyn FnOnce() + Send>> = lock(&self.before_claim).drain(..).collect();
        for act in acts {
            act();
        }
        let keys: Vec<String> = claims
            .iter()
            .map(|claim| format!("{}:{}", claim.key, claim.recipient))
            .collect();
        self.log.push(format!("claim {}", keys.join(" ")));
        self.held.claim(claims)
    }

    fn read(&self) -> Result<Vec<Claim>, String> {
        self.log.push("read");
        self.held.read()
    }

    fn answered(&self, which: &[Claimed]) -> Result<(), String> {
        self.log.push(format!("answered {}", which.len()));
        self.held.answered(which)
    }

    fn release(&self, which: &[Claimed]) -> Result<(), String> {
        self.log.push(format!("release {}", which.len()));
        self.held.release(which)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// seam-fakes' "Two engines over one fake": a claim one engine took
    /// refuses the same claim to a second engine over the same fakes, and
    /// once the first lets it go the second's is taken; a restart lets go
    /// of every claim.
    #[test]
    fn the_fake_claims_refuse_a_claim_that_stands() {
        let fakes = Arc::new(FakeClaims::default());
        let (first, second): (Arc<dyn Claims>, Arc<dyn Claims>) = (fakes.clone(), fakes.clone());
        let claim = |at| Claim {
            drive: "local".into(),
            key: "fix--a/0a1b2c3d/stage/code/1/delivered".into(),
            recipient: "ops".into(),
            at,
            sending: true,
            start: None,
        };
        assert_eq!(first.claim(&[claim(10)]), Ok(vec![claim(10)]));
        assert_eq!(second.claim(&[claim(11)]), Ok(vec![]), "refused");
        first.release(&[claim(10).which()]).expect("let go");
        assert_eq!(second.claim(&[claim(11)]), Ok(vec![claim(11)]), "taken");
        fakes.restart();
        assert_eq!(first.read(), Ok(vec![]), "no claim outlives a restart");
        assert_eq!(fakes.log.count("claim"), 3);
    }
}
