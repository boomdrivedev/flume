//! The claims seam's scenarios: a claim of a delivery for a recipient
//! refused while one stands, marked answered, read back and let go of
//! (flume-host-holds-the-claims-of-hand-overs-in-flight; 75).

use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;
use std::sync::Arc;

pub trait ClaimsHarness {
    /// The claims as a process reaches them.
    fn seam(&self) -> Arc<dyn Claims>;
}

pub fn scenarios<H: ClaimsHarness>() -> Vec<Scenario<H>> {
    vec![Scenario {
        name: "claims: a delivery claimed for ops twice refuses the second claim, the first marked answered reads answered, and once it is let go of no claim stands",
        cites: &["43", "75"],
        run: a_claim_stands_until_it_is_let_go::<H>,
    }]
}

/// seam-contracts' "A claim through the seam".
fn a_claim_stands_until_it_is_let_go<H: ClaimsHarness>(harness: &H) -> Outcome {
    let claims = harness.seam();
    let claim = |at: Seconds| Claim {
        drive: LOCAL_DRIVE.into(),
        key: "fix--claims/0a1b2c3d/stage/code/1/delivered".into(),
        recipient: "ops".into(),
        at,
        sending: true,
        start: None,
    };
    ensure_eq!(
        claims.claim(&[claim(100)])?,
        vec![claim(100)],
        "the first claim taken"
    );
    ensure_eq!(
        claims.claim(&[claim(101)])?,
        Vec::<Claim>::new(),
        "the second claim taken"
    );
    claims.answered(&[claim(100).which()])?;
    let read = claims.read()?;
    ensure!(
        read.len() == 1 && read[0].at == 100 && !read[0].sending,
        "the claims read: {read:?}"
    );
    claims.release(&[claim(100).which()])?;
    ensure_eq!(claims.read()?, Vec::<Claim>::new(), "the claims let go of");
    Ok(())
}
