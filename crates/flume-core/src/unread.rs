//! A place whose events do not read here. Whether its work stands is said by
//! its drive's own facts alone. A person ends it by one event, and nothing
//! else of it is touched, since nothing here knows what it holds
//! (a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over).

use crate::answer::{and_list, KeptPlace, Tidied};
use crate::machine::words::{clean, Known};
use crate::{Act, Answer, Engine};
use flume_events::v10;
use flume_seams::*;

/// A place that does not read here, as its drive's facts give it.
pub(crate) struct UnreadPlace {
    pub drive: String,
    pub facts: PlaceFacts,
}

impl UnreadPlace {
    /// Its short name, `<kind>--<name>`, by which a command names it.
    pub fn short(&self) -> String {
        short_of(&self.facts.launch)
    }
}

/// The short name, `<kind>--<name>`, of the place that `launch` launched.
pub(crate) fn short_of(launch: &LaunchFacts) -> String {
    let kind = &launch.kind;
    let kind = kind.rsplit('/').next().unwrap_or(kind);
    let kind = kind.split('@').next().unwrap_or(kind);
    format!("{kind}--{}", launch.name)
}

impl Engine {
    /// The words that say, of a base place's refused act, which places on its
    /// branch do not read, and how a person ends each; empty where each reads.
    pub(crate) fn unread_words(&self, place: &PlaceRecord) -> String {
        let unread = self.store.unread_on(&place.repository, &place.branch);
        if unread.is_empty() {
            return String::new();
        }
        let names: Vec<String> = unread.iter().map(ToString::to_string).collect();
        let drops: Vec<String> = names
            .iter()
            .map(|name| format!("`flume drop {name} --force`"))
            .collect();
        format!(
            "; {} cannot be read, and {} records its end",
            and_list(&names),
            and_list(&drops)
        )
    }

    /// The drop of the place at `place`, which cannot be read for `why`.
    /// Forced, it commits the place's end alone to its drive, `dropped`, from
    /// the drive's facts; its agent, its worktree and its branch stay as they
    /// are, which the answer says.
    pub(crate) fn drop_unread(&self, place: &PlaceId, force: bool) -> Answer {
        let why = self.no_place(place);
        if !force {
            return Answer::refused(format!(
                "{why}; `flume drop {place} --force` records its end alone and touches nothing else of it"
            ));
        }
        let _settling = self.settling(place, true);
        let unread = match self.store.unread_at(place) {
            Ok(unread) => unread,
            Err(facts) => return Answer::refused(format!("{why}; {facts}")),
        };
        let launch = &unread.facts.launch;
        if unread.facts.ended.is_some() {
            return Answer::refused(format!("{why}; its work is over already"));
        }
        let known = Known {
            home: self.host.login("HOME"),
            ..Known::default()
        };
        // A standing role has no branch.
        let branch = (!launch.branch.is_empty()).then_some(&launch.branch);
        let kept = branch.map(|branch| format!("; its branch {branch} is kept"));
        let words = format!(
            "its caller dropped it: flume could not read it{}",
            kept.unwrap_or_default()
        );
        let lease = unread.facts.lease.as_ref();
        let launch_id = launch.launch_id.clone();
        let ended = v10::PlaceEnded {
            at: rfc3339_of(self.host.now()).into(),
            cause: self.new_id(32).into(),
            landed_revision: None::<String>.into(),
            branch_head: None::<String>.into(),
            is_branch_kept: branch.is_some().into(),
            had_nothing_to_land: false.into(),
            launch_id: launch_id
                .or_else(|| lease.map(|lease| lease.launch.clone()))
                .into(),
            lease: lease
                .map(|lease| v10::LeaseOrNoneInner {
                    launch_id: lease.launch.clone().into(),
                    lease_number: lease.number.into(),
                })
                .into(),
            outcome: v10::Ended::Dropped,
            place_id: unread.facts.id.clone().into(),
            reason: Some(v10::TextOrNoneInner {
                full_text_file: None::<String>.into(),
                text: clean(&words, &known).words.into(),
            })
            .into(),
        };
        let drive = self.drives.store(&unread.drive);
        if let Err(refused) = drive.commit(&[ended.into()]) {
            return Answer::refused(format!(
                "{why}; flume's store {} refused its end: {refused}",
                drive.id()
            ));
        }
        self.log(&format!(
            "recorded that the place {place} was dropped, which cannot be read"
        ));
        let stands = match branch {
            Some(branch) => format!("its worktree at {place} and its branch {branch} stand"),
            None => format!("its folder at {place} stands"),
        };
        let reason = format!(
            "{why}; its end is recorded, and nothing else of it was touched: {stands}, an agent may still run there, a submission of it in the merge queue may still land, and its folder's path stays taken"
        );
        Answer::Acted {
            act: Act::Drop,
            place: place.clone(),
            status: None,
            tidy: Some(Tidied {
                kept: vec![KeptPlace {
                    place: place.clone(),
                    why: Kept::Unreadable { reason },
                }],
                ..Tidied::default()
            }),
            key: None,
        }
    }
}
