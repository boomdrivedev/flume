//! The one function that decides each change of a place: what an ask makes
//! of the place's state
//! (the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it).
//!
//! What flume reads outside, it reads before it asks, and the ask holds what
//! was read. So a decision makes no call, and gives one answer for one state,
//! ask and time (a-call-that-can-wait-never-holds-a-queue). What the asks of
//! one family decide stands in that family's module of [`super::asks`].

use super::asks::{charts, merges, requests, runs};
use flume_seams::{HeldState, Seconds};
use std::any::Any;

/// What a decision makes of the state that it was given.
#[derive(Debug, PartialEq, Eq)]
pub enum Step<T> {
    /// The state as the decision left it is the place's next, and the asker
    /// is told `T`.
    Write(T),
    /// Nothing changes, and the asker is told `T`.
    Keep(T),
}

impl<T> Step<T> {
    pub fn told(self) -> T {
        match self {
            Step::Write(told) | Step::Keep(told) => told,
        }
    }

    pub fn map<U>(self, tell: impl FnOnce(T) -> U) -> Step<U> {
        match self {
            Step::Write(told) => Step::Write(tell(told)),
            Step::Keep(told) => Step::Keep(tell(told)),
        }
    }
}

/// One ask of a place, with what flume read outside for it.
pub(crate) trait Decides: Into<Ask> {
    /// What its asker is told.
    type Told: Send + 'static;

    /// Decides it on `held` at `now`, and leaves in `held` what becomes of
    /// the place. Where it answers [`Step::Keep`], `held` counts for nothing.
    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told>;
}

/// What an asker is told, whatever it asked.
pub(crate) type Told = Box<dyn Any + Send>;

/// Makes the enum of a family's asks, one variant for each of its types.
macro_rules! family {
    ($family:ident: $($name:ident),* $(,)?) => {
        /// The asks of this family.
        #[derive(Clone, Debug)]
        pub(crate) enum Ask { $($name(Box<$name>)),* }

        impl Ask {
            pub(crate) fn decide(
                &self,
                held: &mut flume_seams::HeldState,
                now: flume_seams::Seconds,
            ) -> $crate::machine::decide::Step<$crate::machine::decide::Told> {
                use $crate::machine::decide::{Decides, Told};
                match self {
                    $(Ask::$name(ask) => ask.decide(held, now).map(|told| Box::new(told) as Told)),*
                }
            }
        }

        $(impl From<$name> for $crate::machine::decide::Ask {
            fn from(ask: $name) -> Self {
                $crate::machine::decide::Ask::$family(Ask::$name(Box::new(ask)))
            }
        })*
    };
}
pub(crate) use family;

/// Everything that is asked of a place, by family.
#[derive(Clone, Debug)]
pub(crate) enum Ask {
    /// A caller's, an agent's or a member's requests.
    Requests(requests::Ask),
    /// What becomes of a place's making, stages, starts and agents.
    Runs(runs::Ask),
    /// Submissions, takes, forecasts and the fixes of a base place.
    Merges(merges::Ask),
    /// Statecharts, rounds, batches and standing roles.
    Charts(charts::Ask),
}

/// Decides `ask` on `held` at `now`: the place's next state in `held`, and
/// what the asker is told.
pub(crate) fn decide(held: &mut HeldState, ask: &Ask, now: Seconds) -> Step<Told> {
    match ask {
        Ask::Requests(ask) => ask.decide(held, now),
        Ask::Runs(ask) => ask.decide(held, now),
        Ask::Merges(ask) => ask.decide(held, now),
        Ask::Charts(ask) => ask.decide(held, now),
    }
}
