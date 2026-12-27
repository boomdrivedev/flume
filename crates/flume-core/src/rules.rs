//! The rules that a launch names for the work of its place, each as
//! `<name>@<version>`. The caller names them, and flume takes none from the
//! brief's words
//! (a-plan-and-a-brief-name-each-rule-that-their-work-must-keep). The
//! repository prints the text of each by a command that its default branch
//! names, and flume knows nothing else of where a rule is kept
//! (code-outside-a-profile-names-no-tool). Only a stage whose kind asks for
//! them gets them, and nothing is read for another
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).

use crate::prompt::{rules_text, RuleText};
use crate::settings::{with_drive, Resolved};
use crate::{lock, Engine};
use flume_seams::{Answered, PlaceId, PlaceRecord, RulesRead, Seconds};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

/// The most rules that one launch names.
const MOST: usize = 100;

/// The most characters of a rule's name, and of its version.
const LONGEST: usize = 200;

/// What a fresh start wants before its claim: the text of each rule that its
/// place names, printed in the place under `env`.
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

/// A rule of a place that could not be read, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RuleUnread {
    pub rule: String,
    pub why: String,
}

/// How long after a read that failed a stage's rules are not read again.
const AGAIN: Seconds = 60;

/// Each stage that waits since a rule of its place could not be read, and
/// each whose rules are read now, by its place and its index there: flume
/// host's one memory, which it gives every engine it builds, since an engine
/// lives one settle. No event holds it, so after a restart the next settle
/// reads the rules again.
#[derive(Debug, Default)]
pub struct RulesUnread(Mutex<Remembered>);

#[derive(Debug, Default)]
struct Remembered {
    waits: BTreeMap<(PlaceId, usize), RuleWait>,
    reads: BTreeSet<(PlaceId, usize)>,
}

/// A stage's wait on a rule, since the read that failed `at`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RuleWait {
    pub unread: RuleUnread,
    pub at: Seconds,
}

impl RuleWait {
    /// Whether its stage's rules may be read again at `now`.
    pub(crate) fn due(&self, now: Seconds) -> bool {
        now >= self.at + AGAIN
    }
}

/// A read of a stage's rules that runs, over once this is dropped.
pub(crate) struct ReadingRules<'a> {
    memory: &'a RulesUnread,
    of: (PlaceId, usize),
}

impl Drop for ReadingRules<'_> {
    fn drop(&mut self) {
        lock(&self.memory.0).reads.remove(&self.of);
    }
}

impl RulesUnread {
    /// Begins a read of the rules of the stage `of`; none where one runs, so
    /// a command that hangs holds one worker of flume host.
    pub(crate) fn begin(&self, of: &(PlaceId, usize)) -> Option<ReadingRules<'_>> {
        lock(&self.0)
            .reads
            .insert(of.clone())
            .then(|| ReadingRules {
                memory: self,
                of: of.clone(),
            })
    }

    /// Whether the rules of the stage `of` are read now.
    pub(crate) fn reads(&self, of: &(PlaceId, usize)) -> bool {
        lock(&self.0).reads.contains(of)
    }

    /// The wait of the stage `of` on a rule, none where none was unread.
    pub(crate) fn wait_of(&self, of: &(PlaceId, usize)) -> Option<RuleWait> {
        lock(&self.0).waits.get(of).cloned()
    }

    /// Keeps `wait` of the stage `of`, or lets go of the one kept.
    pub(crate) fn keep(&self, of: &(PlaceId, usize), wait: Option<RuleWait>) {
        let waits = &mut lock(&self.0).waits;
        match wait {
            Some(wait) => waits.insert(of.clone(), wait),
            None => waits.remove(of),
        };
    }
}

/// Why `rules` are no rules of a launch, naming the one at fault and what is
/// wrong with it; none where each can stand. A rule starts with a letter or
/// a digit, so the command that prints it never reads one as an option.
pub(crate) fn refused_rules(rules: &[String]) -> Option<String> {
    if rules.len() > MOST {
        return Some(format!(
            "the launch names {} rules, from {:?} on past the {MOST} that one launch may name",
            rules.len(),
            rules[MOST]
        ));
    }
    let mut names = BTreeSet::new();
    rules.iter().find_map(|rule| {
        let wrong = match rule.split_once('@') {
            None => "names no version".to_string(),
            Some((name, version)) => match wrong_part("name", name)
                .or_else(|| wrong_part("version", version))
            {
                Some(wrong) => wrong,
                None if !names.insert(name) => {
                    format!("is the second rule of the name {name}")
                }
                None => return None,
            },
        };
        Some(format!(
            "the launch's rule {rule:?} {wrong}: a rule is <name>@<version>, and a launch names each once"
        ))
    })
}

/// What is wrong with `part` as the `what` of a rule, none where nothing is.
fn wrong_part(what: &str, part: &str) -> Option<String> {
    let length = part.chars().count();
    let other = part
        .chars()
        .find(|of| !of.is_ascii_alphanumeric() && !"-_.:/".contains(*of));
    if length == 0 {
        Some(format!("has an empty {what}"))
    } else if let Some(other) = other {
        Some(format!("has {other:?} in its {what}"))
    } else if !part.starts_with(|of: char| of.is_ascii_alphanumeric()) {
        Some(format!("has a {what} that starts with no letter or digit"))
    } else if length > LONGEST {
        Some(format!(
            "has a {what} of {length} characters, over {LONGEST}"
        ))
    } else {
        None
    }
}

impl Engine {
    /// The rules of the stage `of` as [`Engine::read_rules`] reads them, the
    /// one that could not be read kept in flume host's memory, by which the
    /// queue gives why the stage waits
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from).
    pub(crate) fn rules_of(
        &self,
        of: &(PlaceId, usize),
        wanted: &RulesWanted,
    ) -> Result<String, RuleUnread> {
        let read = self.read_rules(wanted);
        let wait = read.as_ref().err().map(|unread| RuleWait {
            unread: unread.clone(),
            at: self.host.now(),
        });
        self.unread_rules.keep(of, wait);
        read
    }

    /// The rules that `wanted`'s place names, as its agent's prompt gives
    /// them, each printed in the place by the repository's command as its
    /// default branch names it now; or the first that could not be read. It
    /// is called under no lock of the host's room, since a command may take
    /// its whole bound.
    pub(crate) fn read_rules(&self, wanted: &RulesWanted) -> Result<String, RuleUnread> {
        let place = &wanted.place;
        let unread = |rule: &str, why: String| RuleUnread {
            rule: rule.into(),
            why,
        };
        let first = place.rules.first().map(String::as_str).unwrap_or_default();
        let command = self
            .rule_command(&place.repository)
            .map_err(|why| unread(first, why))?;
        let seam = self.bound(place).map_err(|why| unread(first, why))?.place;
        let at = place.place_ref();
        let texts = place
            .rules
            .iter()
            .map(|rule| {
                let words: Vec<String> = command.iter().chain([rule]).cloned().collect();
                match seam.answer(&at, &words, &wanted.env) {
                    Answered::Printed { text } if text.trim().is_empty() => Err(unread(
                        rule,
                        "the command printed nothing for the rule".into(),
                    )),
                    Answered::Printed { text } => Ok(RuleText {
                        rule: rule.clone(),
                        text,
                    }),
                    Answered::Not { why } => Err(unread(rule, why)),
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rules_text(&command, &texts))
    }

    /// The words of the command by which `repository` prints one rule, as
    /// its default branch names it now; or why there is none.
    pub(crate) fn rule_command(&self, repository: &str) -> Result<Vec<String>, String> {
        match self.resolver.kinds().read_rules(repository) {
            RulesRead::Read { one: Some(words) } if !words.is_empty() => Ok(words),
            RulesRead::Read { .. } => Err(format!(
                "the default branch of {repository} names no command that prints one rule, `rules.one`"
            )),
            RulesRead::CouldNotRead { reason } => Err(format!(
                "the command of {repository} that prints one rule, `rules.one`, could not be read: {reason}"
            )),
        }
    }
}
