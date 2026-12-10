use crate::{lock, Log};
use flume_seams::{Submitter, SubmitterAct};
use std::sync::Mutex;

/// The submitter seam: each act it is asked recorded in order, with its
/// place and whether a submit is a retry, and answered made unless a test
/// scripts its words. It makes no act: a test reads what an engine with a
/// submitter asked flume host for (a-worktree-names-its-one-submitter).
/// Each act is logged as `<act> <place>`, a retried submit with
/// ` retried` after it.
#[derive(Default)]
pub struct FakeSubmitter {
    acts: Mutex<Vec<SubmitterAct>>,
    /// The words every act is answered with from now on, none while each
    /// is answered made.
    refused: Mutex<Option<String>>,
    pub log: Log,
}

impl FakeSubmitter {
    /// Each act asked, in order.
    pub fn acts(&self) -> Vec<SubmitterAct> {
        lock(&self.acts).clone()
    }

    /// Every act answered with `words` from now on; none answers each
    /// made again.
    pub fn refuse(&self, words: Option<&str>) {
        *lock(&self.refused) = words.map(str::to_string);
    }
}

impl Submitter for FakeSubmitter {
    fn act(&self, act: &SubmitterAct) -> Result<(), String> {
        let retried = matches!(act, SubmitterAct::Submit { retried: true, .. });
        self.log.push(format!(
            "{} {}{}",
            act.word(),
            act.place(),
            if retried { " retried" } else { "" }
        ));
        lock(&self.acts).push(act.clone());
        match lock(&self.refused).clone() {
            Some(words) => Err(words),
            None => Ok(()),
        }
    }
}
