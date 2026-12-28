//! Every rule of a repository, which each stage whose kind asks for them
//! starts with
//! (a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository).
//! The repository prints them by a command that its default branch names, and
//! flume knows nothing else of where a rule is kept
//! (code-outside-a-profile-names-no-tool). Nothing is read for a stage that
//! does not ask.

use crate::settings::{with_drive, Resolved};
use crate::{lock, Engine};
use flume_seams::{Answered, Given, Layer, PlaceId, PlaceRecord, RulesRead, Seconds};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

/// The name that a start's settings give what it was given of its
/// repository's rules under
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
pub(crate) const SETTING: &str = "repository_rules";

/// A stage: its place and its index there.
pub(crate) type StageOf = (PlaceId, usize);

/// What a start wants before its claim: its repository's rules, printed in
/// the place under `env`.
#[derive(Debug)]
pub(crate) struct RulesWanted {
    pub place: PlaceRecord,
    /// The stage's drive variables, each set to the place's drive, and no
    /// variable of an account
    /// (an-agents-settings-give-it-its-places-drive).
    pub env: BTreeMap<String, String>,
}

impl RulesWanted {
    /// What a start of `stage` wants in `place`, whose settings are
    /// `resolved`.
    pub(crate) fn of(
        place: &PlaceRecord,
        stage: &str,
        resolved: &Resolved,
    ) -> Result<RulesWanted, String> {
        let mut env = BTreeMap::new();
        with_drive(&mut env, resolved, None, place, stage)?;
        Ok(RulesWanted {
            place: place.clone(),
            env,
        })
    }
}

/// The rules that a start is given: `every`, the text as the command printed
/// it, none where the repository names no command; and `given`, what status
/// says of it, which holds nothing of the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StartRules {
    pub every: Option<String>,
    pub given: Given,
}

/// Why the rules of a repository could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RuleUnread {
    pub why: String,
}

/// What status says of a start's rules, from the repository.
pub(crate) fn given(value: impl Into<String>) -> Given {
    Given {
        layer: Layer::Repository,
        value: value.into(),
        file: None,
    }
}

/// How long after a read that failed a stage's rules are not read again.
const AGAIN: Seconds = 60;

/// Each stage that waits since its repository's rules could not be read, and
/// each whose rules are read now: flume host's one memory, which it gives
/// every engine it builds, since an engine lives one settle. No event holds
/// it, so after a restart the next settle reads the rules again.
#[derive(Debug, Default)]
pub struct RulesUnread(Mutex<Remembered>);

#[derive(Debug, Default)]
struct Remembered {
    waits: BTreeMap<StageOf, RulesWait>,
    reads: BTreeSet<StageOf>,
}

/// A stage's wait on its repository's rules, since the read that failed
/// `at`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RulesWait {
    pub unread: RuleUnread,
    pub at: Seconds,
}

impl RulesWait {
    /// Whether its stage's rules may be read again at `now`.
    pub(crate) fn due(&self, now: Seconds) -> bool {
        now >= self.at + AGAIN
    }
}

/// A read of a stage's rules that runs, over once this is dropped.
pub(crate) struct ReadingRules<'a> {
    memory: &'a RulesUnread,
    of: StageOf,
}

impl Drop for ReadingRules<'_> {
    fn drop(&mut self) {
        lock(&self.memory.0).reads.remove(&self.of);
    }
}

impl RulesUnread {
    /// Begins a read of the rules of the stage `of`; none where one runs, so
    /// a command that hangs holds one worker of flume host.
    pub(crate) fn begin(&self, of: &StageOf) -> Option<ReadingRules<'_>> {
        lock(&self.0)
            .reads
            .insert(of.clone())
            .then(|| ReadingRules {
                memory: self,
                of: of.clone(),
            })
    }

    /// Whether the rules of the stage `of` are read now.
    pub(crate) fn reads(&self, of: &StageOf) -> bool {
        lock(&self.0).reads.contains(of)
    }

    /// The wait of the stage `of` on its rules, none where they were not
    /// unread.
    pub(crate) fn wait_of(&self, of: &StageOf) -> Option<RulesWait> {
        lock(&self.0).waits.get(of).cloned()
    }

    /// Keeps `wait` of the stage `of`, or lets go of the one kept.
    pub(crate) fn keep(&self, of: &StageOf, wait: Option<RulesWait>) {
        let waits = &mut lock(&self.0).waits;
        match wait {
            Some(wait) => waits.insert(of.clone(), wait),
            None => waits.remove(of),
        };
    }

    /// Lets go of the wait of each stage that is not among `waiting`. One
    /// whose start is made now comes to wait only after its read, so its
    /// wait stays.
    pub(crate) fn keep_only(&self, waiting: &BTreeSet<StageOf>) {
        let Remembered { waits, reads } = &mut *lock(&self.0);
        waits.retain(|of, _| waiting.contains(of) || reads.contains(of));
    }

    /// How long after `now` the soonest rules may be read again; none for a
    /// moment that has passed, so a stage short of room makes no loop of
    /// settles.
    pub(crate) fn next(&self, now: Seconds) -> Option<Seconds> {
        lock(&self.0)
            .waits
            .values()
            .filter_map(|wait| (wait.at + AGAIN).checked_sub(now))
            .filter(|left| *left > 0)
            .min()
    }
}

impl Engine {
    /// The rules of the stage `of` as [`Engine::read_rules`] reads them. Why
    /// they could not be read is kept in flume host's memory, by which the
    /// queue says what the stage waits on
    /// (each-wait-names-whom-or-what-it-waits-on).
    pub(crate) fn rules_of(
        &self,
        of: &StageOf,
        wanted: &RulesWanted,
    ) -> Result<StartRules, RuleUnread> {
        let read = self.read_rules(wanted);
        let wait = read.as_ref().err().map(|unread| RulesWait {
            unread: unread.clone(),
            at: self.host.now(),
        });
        self.unread_rules.keep(of, wait);
        read
    }

    /// The rules of the repository of `wanted`'s place, printed in the place
    /// by the repository's command as its default branch names it now; or
    /// why they could not be read. It is called under no lock of the host's
    /// room, since a command may take its whole bound.
    pub(crate) fn read_rules(&self, wanted: &RulesWanted) -> Result<StartRules, RuleUnread> {
        let place = &wanted.place;
        let unread = |why: String| RuleUnread { why };
        let words = match self.resolver.kinds().read_rules(&place.repository) {
            RulesRead::Read {
                command: Some(words),
            } => words,
            RulesRead::Read { command: None } => {
                return Ok(StartRules {
                    every: None,
                    given: given("none: the default branch names no command, rules.command"),
                })
            }
            RulesRead::CouldNotRead { reason } => {
                return Err(unread(format!(
                    "the command that prints them, rules.command, could not be read: {reason}"
                )))
            }
        };
        let seam = self.bound(place).map_err(unread)?.place;
        // A standing role's place is no repository itself: its first
        // checkout is the one of the place's own repository.
        let at = match place.checkouts.first() {
            Some(checkout) => checkout.place_ref(&place.location),
            None => place.place_ref(),
        };
        match seam.answer(&at, &words, &wanted.env) {
            Answered::Printed { text } if text.trim().is_empty() => {
                Err(unread("the command printed nothing".into()))
            }
            Answered::Printed { text } => Ok(StartRules {
                given: given(format!(
                    "{}, {} characters, sha256:{}",
                    words.join(" "),
                    text.chars().count(),
                    crate::launch::sha256(&text)
                )),
                every: Some(text),
            }),
            Answered::Not { why } => Err(unread(why)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// repository-rules' "When the next settle is due": the time left to the
    /// minute's end, and none once it has passed.
    #[test]
    fn a_wait_on_rules_is_due_a_minute_after_its_read() {
        let memory = RulesUnread::default();
        assert_eq!(memory.next(1000), None, "no wait");
        let of = (PlaceId::new("/r/places/fix--one"), 0);
        let wait = RulesWait {
            unread: RuleUnread {
                why: "no store".into(),
            },
            at: 1000,
        };
        memory.keep(&of, Some(wait.clone()));
        assert_eq!(memory.next(1045), Some(15), "45 seconds after");
        assert!(!wait.due(1045));
        assert_eq!(memory.next(1075), None, "75 seconds after");
        assert!(wait.due(1075));
        let later = (PlaceId::new("/r/places/fix--two"), 0);
        memory.keep(&later, Some(RulesWait { at: 1040, ..wait }));
        assert_eq!(memory.next(1045), Some(15), "the soonest of two");
        assert_eq!(memory.next(1075), Some(25), "the one still to come");
        memory.keep_only(&BTreeSet::from([of]));
        assert_eq!(memory.next(1075), None, "a stage that waits no longer");
    }
}
