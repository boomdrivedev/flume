use crate::{lock, Log};
use flume_seams::{NotMade, Submitter, SubmitterAct};
use std::sync::Mutex;

/// The submitter seam: each act it is asked recorded in order, with its
/// place and whether a submit is a retry, and answered made unless a test
/// scripts it refused or unanswered with words. It makes no act: a test reads what an engine with a
/// submitter asked flume host for (a-worktree-names-its-one-submitter).
/// Each act is logged as `<act> <place>`, a retried submit with
/// ` retried` after it.
#[derive(Default)]
pub struct FakeSubmitter {
    acts: Mutex<Vec<SubmitterAct>>,
    /// What every act is answered with from now on, none while each is
    /// answered made.
    not_made: Mutex<Option<NotMade>>,
    pub log: Log,
}

impl FakeSubmitter {
    /// Each act asked, in order.
    pub fn acts(&self) -> Vec<SubmitterAct> {
        lock(&self.acts).clone()
    }

    /// Every act refused with `words` from now on; none answers each made
    /// again.
    pub fn refuse(&self, words: Option<&str>) {
        *lock(&self.not_made) = words.map(|words| NotMade::Refused(words.into()));
    }

    /// Every act given no answer from now on, with `words`; none answers
    /// each made again.
    pub fn leave_unanswered(&self, words: Option<&str>) {
        *lock(&self.not_made) = words.map(|words| NotMade::Unanswered(words.into()));
    }
}

impl Submitter for FakeSubmitter {
    fn act(&self, act: &SubmitterAct) -> Result<(), NotMade> {
        let retried = matches!(act, SubmitterAct::Submit { retried: true, .. });
        self.log.push(format!(
            "{} {}{}",
            act.word(),
            act.place(),
            if retried { " retried" } else { "" }
        ));
        lock(&self.acts).push(act.clone());
        match lock(&self.not_made).clone() {
            Some(not_made) => Err(not_made),
            None => Ok(()),
        }
    }
}
