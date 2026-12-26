//! The setup of a place, decided in its queue: one runs at a time, nothing of
//! the place starts beside it, and one that a stop cut off runs again, whole,
//! since a repeat of its steps changes nothing
//! (a-failed-readiness-holds-the-first-stage-unless-its-kind-goes-on,
//! an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).

use super::asks::{requests, runs};
use super::decide::{Ask, Told};
use super::queue::{Decided, Standing};
use super::state::LastSetup;
use flume_seams::Phase;

/// The kind of the act that sets a place up.
pub(crate) const SETUP: &str = "run_setup";

/// What a place's settle finds of its last setup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SetupStands {
    /// Its end is on record, or none began.
    Settled,
    /// Whoever began it still runs it.
    Runs,
    /// It was cut off, and begins again for this settle to run.
    Begun,
    /// It ended past its limit, with these words.
    PastLimit(String),
}

impl Standing {
    /// Why `ask` is refused while the place's setup runs: another setup, a
    /// retry, or the start of a stage.
    pub(crate) fn beside_setup(&self, ask: &Ask) -> Result<(), String> {
        let state = self.at.state();
        let refused = matches!(
            ask,
            Ask::Requests(requests::Ask::SetupBegins(_) | requests::Ask::RetryTaken(_))
                | Ask::Runs(runs::Ask::StageClaimed(_) | runs::Ask::RunClaimed(_))
        );
        match refused && self.sets_up() {
            false => Ok(()),
            true => Err(format!(
                "the setup of the place {} runs, and nothing of the place starts or is retried before it ends",
                state.held.place.id
            )),
        }
    }

    /// Whether this process runs the place's setup.
    fn sets_up(&self) -> bool {
        let mut acts = self.at.state().acts.iter();
        acts.any(|act| act.kind == SETUP && self.runs(act))
    }

    /// Begins the setup that a stop cut off, or says what stands of the last
    /// one.
    pub(crate) fn setup_goes_on(&self, cause: &str) -> Result<Decided<Told>, String> {
        let state = self.at.state();
        let told = |stands: SetupStands| Decided {
            told: Box::new(stands) as Told,
            change: None,
        };
        if state.held.phase != Phase::Live {
            return Ok(told(SetupStands::Settled));
        }
        Ok(match &state.setup {
            LastSetup::None | LastSetup::Ended => told(SetupStands::Settled),
            LastSetup::PastLimit(words) => told(SetupStands::PastLimit(words.clone())),
            LastSetup::Runs { .. } if self.sets_up() => told(SetupStands::Runs),
            LastSetup::Runs { .. } | LastSetup::CutOff => {
                let begins = Ask::from(requests::SetupBegins);
                let begun =
                    self.decided(cause, |held, now| super::decide::decide(held, &begins, now))?;
                Decided {
                    told: Box::new(SetupStands::Begun),
                    change: begun.change,
                }
            }
        })
    }
}
