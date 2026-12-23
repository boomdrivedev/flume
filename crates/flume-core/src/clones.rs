//! The host's clone of a repository as the core reads it for a caller:
//! the folder the host gives for the repository's address, through the
//! one rule of where the host keeps it, and the copies the host's fetcher
//! keeps of that folder, read once at the host's clock. Another tool
//! finds the clone through this read and keeps no rule of its own
//! (flume-hosts-clone-is-the-hosts-one-clone-of-a-repository,
//! a-rule-two-tools-apply-has-one-owner). It asks the fetcher for its
//! copies alone, never for a head or a record, so it makes no call to a
//! remote (a-host-fetches-only-for-an-act-even-under-load).

use crate::{Answer, CloneStatus, CopiesStatus, Engine};
use flume_seams::rfc3339_read;

impl Engine {
    /// The host's clone of `repository`, `<owner>/<name>`: its folder, the
    /// copies of it and when it was last fetched. A repository the host
    /// keeps no clone of, an address that is not one owner and one name
    /// among them, answers with none of them, and its fetcher is asked
    /// nothing.
    pub fn clone_of(&self, repository: &str) -> Answer {
        let folder = self.host.clone_of(repository);
        let copies = folder
            .as_deref()
            .and_then(|folder| Some(self.fetcher().ok()?.copies(folder)))
            .map(|copies| CopiesStatus::of(copies, self.host.now()));
        Answer::CloneRead(CloneStatus {
            repository: repository.to_string(),
            fetched: copies.as_ref().and_then(last_fetched),
            folder,
            copies,
        })
    }
}

/// When the newest answered fetch among `copies` began, as that copy
/// writes it, the times compared as times and not as text; none where no
/// copy's fetch was answered or the copies could not be read.
fn last_fetched(copies: &CopiesStatus) -> Option<String> {
    let CopiesStatus::Read(copies) = copies else {
        return None;
    };
    copies
        .iter()
        .filter_map(|copy| {
            let began = copy.began.as_deref()?;
            Some((rfc3339_read(began)?, began))
        })
        .max_by_key(|(at, _)| *at)
        .map(|(_, began)| began.to_string())
}
