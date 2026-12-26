//! The one rule for every limit: a value from outside is made into one that
//! its event's form holds where it enters, before anything is decided from
//! it, so the state, the event and the answer hold one value. Outside is a
//! caller, a person, a setting, a kind, an agent, another tool and the clock.
//!
//! Each type here is a value that a form holds, and one function makes it for
//! each way that a value comes in:
//!
//! | what comes in | made by | where it does not fit |
//! |---|---|---|
//! | words for a reader | [`Words::of`] | cleaned and cut, with how much was left out; empty words are none |
//! | a name that a caller, a setting or a kind gives | `asked` | refused, naming the field and the limit |
//! | a name that another tool gives in the middle of work | `told` | cleaned and shortened, with a digest of the whole |
//! | the name of a place | [`PlaceName::asked`], [`PlaceName::made`] | refused, or shortened where flume makes it |
//! | an id that a tool is called back with | [`EntryId::id`], [`RequestId::id`], [`SessionId::id`] | nothing rests on it, and status says so |
//! | a list that decides something, from a caller, a setting or a kind | [`List::whole`] | refused |
//! | a list that decides something, from another tool | [`List::read`] | counts as not read |
//! | a list that only tells | [`List::first`] | the first ones are kept |
//! | a number or a span of time | `asked`, `told` | refused, or held at the bound |
//!
//! No value here is made of a raw one in any other way. A `&'static str` is
//! flume's own word, and one that does not fit is a fault of flume's.
//!
//! The limits are read from the forms ([`flume_events::v10::SCHEMA`]) and
//! written nowhere else. Two are the rule's own, [`PATH_IN_A_CHART`] and
//! [`LONGEST_SPAN`].

use crate::Seconds;
use flume_events::v10;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fmt;
use std::sync::LazyLock;
use weir_words::{Folder, Held};

/// The most characters of a stage's, a region's or a state's path in a chart,
/// so that its entry and its number still fit behind it.
pub const PATH_IN_A_CHART: usize = 300;

/// The longest span of time that a caller or a setting gives.
pub const LONGEST_SPAN: Seconds = 365 * 24 * 60 * 60;

/// The last second that an event's time can say, that of the year 9999.
pub const LAST_TIME: Seconds = 253_402_300_799;

/// What an event holds in place of empty words that it must hold.
const NOTHING_SAID: &str = "nothing was said";

/// What an event holds in place of an empty name of a tool's.
const UNNAMED: &str = "unnamed";

/// The bounds of the forms.
struct Forms {
    shared: Value,
    items: usize,
}

static FORMS: LazyLock<Forms> = LazyLock::new(|| {
    let read = |text: &str| serde_json::from_str::<Value>(text).expect("a form is JSON");
    let shared = v10::SCHEMA.shared.map(read).unwrap_or_default();
    let mut files = v10::SCHEMA.files.iter();
    let launched = files.find(|(event, _)| *event == "PlaceLaunched");
    let launched = launched.map(|(_, file)| read(file)).unwrap_or_default();
    let items = launched["properties"]["recipients"]["maxItems"].as_u64();
    Forms {
        shared,
        items: size(items.expect("a form bounds its lists")),
    }
});

fn size(n: u64) -> usize {
    usize::try_from(n).expect("a bound of a form")
}

/// The most characters of a text of the type `definition`.
fn longest(definition: &str) -> usize {
    let most = FORMS.shared["$defs"][definition]["maxLength"].as_u64();
    size(most.unwrap_or_else(|| panic!("the forms bound no {definition}")))
}

/// The bound `side`, `minimum` or `maximum`, of a number of the type
/// `definition`.
fn number(definition: &str, side: &str) -> i64 {
    let bound = FORMS.shared["$defs"][definition][side].as_i64();
    bound.unwrap_or_else(|| panic!("the forms give no {side} of {definition}"))
}

/// The first 8 hexadecimal digits of the SHA-256 of `whole`.
fn digest(whole: &str) -> String {
    let digest = Sha256::digest(whole.as_bytes());
    digest[..4].iter().map(|b| format!("{b:02x}")).collect()
}

/// The first `most` characters of `text`.
fn first(text: &str, most: usize) -> &str {
    let end = text.char_indices().nth(most);
    end.map_or(text, |(end, _)| &text[..end])
}

// ---- words ----

/// What a computer knows of the words that it cleans: the folders of a place
/// and its user, and the secrets that none may hold.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Known {
    pub place: Option<String>,
    pub repository: Option<String>,
    pub home: Option<String>,
    /// Each live start's secret.
    pub secrets: Vec<String>,
}

/// Words for a reader, as an event holds them: no secret and no path of the
/// computer is in them, and where they were cut, how much was left out stands
/// at their end. What was said whole stays beside them where they differ, for
/// the file on this computer that the event names and for the agent that is
/// given it. Two are the same where all that was said is the same.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Words {
    words: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    whole: Option<String>,
}

impl Words {
    /// `said` as an event holds it, none where it says nothing.
    pub fn of(said: &str, known: &Known) -> Option<Words> {
        if said.is_empty() {
            return None;
        }
        let folders: Vec<(&str, Folder)> = [
            (&known.place, Folder::Place),
            (&known.repository, Folder::Repository),
            (&known.home, Folder::Home),
        ]
        .into_iter()
        .filter_map(|(folder, stands)| Some((folder.as_deref()?, stands)))
        .collect();
        let secrets: Vec<&str> = known.secrets.iter().map(String::as_str).collect();
        let known = weir_words::Known {
            folders: &folders,
            secrets: &secrets,
        };
        let words = cut(&weir_words::clean(said, &known).words, longest("words"));
        let whole = (words != said).then(|| said.to_string());
        Some(Words { words, whole })
    }

    /// `said` as [`Words::of`] gives it, for a form that takes no null.
    pub fn or_nothing(said: &str, known: &Known) -> Words {
        Words::of(said, known).unwrap_or_else(|| Words {
            words: NOTHING_SAID.into(),
            whole: None,
        })
    }

    /// The words that an event held, with their whole where this computer has
    /// it.
    pub fn held(words: &v10::Words, whole: Option<String>) -> Words {
        Words {
            words: words.0.clone(),
            whole,
        }
    }

    pub fn as_str(&self) -> &str {
        &self.words
    }

    /// All that was said, as far as this computer knows it.
    pub fn whole(&self) -> &str {
        self.whole.as_deref().unwrap_or(&self.words)
    }

    /// Whether the words are not all that was said.
    pub fn differ(&self) -> bool {
        self.whole.is_some()
    }
}

impl PartialEq for Words {
    fn eq(&self, other: &Words) -> bool {
        self.whole() == other.whole()
    }
}

impl Eq for Words {}

/// `words` in at most `most` characters, with how many were left out at the
/// end.
fn cut(words: &str, most: usize) -> String {
    let count = words.chars().count();
    if count <= most {
        return words.to_string();
    }
    let left = |kept: usize| format!(" [{} characters left out]", count - kept);
    // The count itself takes room, at most as much as that of them all.
    let kept = most - left(0).chars().count();
    format!("{}{}", first(words, kept), left(kept))
}

// ---- names ----

/// What a form asks of one kind of name.
struct Form {
    definition: &'static str,
    /// The most characters, where the rule and not the form says it.
    most: Option<usize>,
    /// Whether a store's check takes a long run of letters and digits in it
    /// for a secret.
    runs: bool,
}

impl Form {
    fn most(&self) -> usize {
        let most = longest(self.definition);
        self.most.map_or(most, |own| own.min(most))
    }

    /// What keeps `name` out of the form, in words that go on from the field.
    fn fault(&self, name: &str) -> Option<String> {
        self.fault_in(name, self.most())
    }

    /// As [`Form::fault`], in at most `most` characters.
    fn fault_in(&self, name: &str, most: usize) -> Option<String> {
        let length = name.chars().count();
        let held = |what| weir_words::holds(name, what);
        Some(if name.is_empty() {
            format!("is empty, and it has 1 to {most} characters")
        } else if length > most {
            format!("has {length} characters, and it has at most {most}")
        } else if name.contains(['\r', '\n']) {
            "has a line break, and it is one line".into()
        } else if name.starts_with('/') {
            "begins with `/`, which it may not".into()
        } else if held(Held::Path) {
            "holds a path of a computer, which it may not".into()
        } else if held(Held::Secret) || self.runs && held(Held::MixedRun) {
            "holds what looks like a secret, which it may not".into()
        } else {
            return None;
        })
    }

    fn told(&self, name: &str) -> String {
        self.told_in(name, self.most(), ' ')
    }

    /// `name` in at most `most` characters, `between` before the digest of
    /// the whole.
    fn told_in(&self, name: &str, most: usize, between: char) -> String {
        if name.is_empty() {
            return UNNAMED.into();
        }
        if self.fault_in(name, most).is_none() {
            return name.into();
        }
        let line = name.replace("\r\n", " ").replace(['\r', '\n'], " ");
        let clean = weir_words::clean(&line, &weir_words::Known::default()).words;
        let clean = clean.trim_start_matches('/');
        let shown = if clean.is_empty() { UNNAMED } else { clean };
        let digest = digest(name);
        let room = most.saturating_sub(digest.len() + 1);
        format!("{}{between}{digest}", first(shown, room))
    }
}

/// Makes the type `$name`, a name of the forms' type `$definition`, with the
/// ways that it comes in.
macro_rules! name {
    ($(#[$doc:meta])* $name:ident: $definition:literal
        $(, at most $most:expr)? $(, runs $runs:literal)?; $($way:ident),+ => $($event:ident),+) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            #[allow(unused_mut, unused_assignments)]
            const FORM: Form = {
                let (mut most, mut runs) = (None, false);
                $(most = Some($most);)?
                $(runs = $runs;)?
                Form { definition: $definition, most, runs }
            };

            $(name!(@$way $name);)+

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::ops::Deref for $name {
            type Target = str;
            fn deref(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl PartialEq<str> for $name {
            fn eq(&self, other: &str) -> bool {
                self.0 == other
            }
        }

        impl PartialEq<&str> for $name {
            fn eq(&self, other: &&str) -> bool {
                self.0 == *other
            }
        }

        /// A word of flume's own.
        impl From<&'static str> for $name {
            fn from(own: &'static str) -> $name {
                if let Some(fault) = $name::FORM.fault(own) {
                    panic!("flume's own word {own:?} {fault}");
                }
                $name(own.into())
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(from: D) -> Result<$name, D::Error> {
                let name = String::deserialize(from)?;
                match $name::FORM.fault(&name) {
                    None => Ok($name(name)),
                    Some(fault) => Err(serde::de::Error::custom(format!("a name {fault}"))),
                }
            }
        }

        $(
            impl From<$name> for v10::$event {
                fn from(name: $name) -> v10::$event {
                    v10::$event(name.0)
                }
            }

            /// What an event held, which a store took by its form.
            impl From<&v10::$event> for $name {
                fn from(held: &v10::$event) -> $name {
                    $name(held.0.clone())
                }
            }
        )+
    };
    (@asked $name:ident) => {
        /// `name`, which a caller, a setting or a kind gives as `field`, as
        /// it is. Or why the form cannot hold it.
        pub fn asked(field: &str, name: &str) -> Result<$name, String> {
            match $name::FORM.fault(name) {
                None => Ok($name(name.into())),
                Some(fault) => Err(format!("{field} {fault}")),
            }
        }
    };
    (@told $name:ident) => {
        /// `name`, which another tool gives in the middle of work: as it is
        /// where the form holds it, else cleaned and shortened, with the
        /// digest of the whole behind it. One that this gave comes out
        /// unchanged.
        pub fn told(name: &str) -> $name {
            $name($name::FORM.told(name))
        }
    };
    (@id $name:ident) => {
        /// The id that `call` gave, whole, since a changed one reaches
        /// nothing. Or why nothing may rest on it, for the place's status:
        /// what came of a call that may have acted is unknown then.
        pub fn id(call: &str, id: &str) -> Result<$name, String> {
            match $name::FORM.fault(id) {
                None => Ok($name(id.into())),
                Some(fault) => Err(format!("{call} gave an id that {fault}")),
            }
        }
    };
}

name!(
    /// A name on one line.
    Name: "name"; asked, told => Name
);
name!(
    /// The address of a person, a role or another recipient.
    Address: "address", runs true; asked, told => Address
);
name!(
    /// A git branch's name.
    Branch: "branch"; asked, told => Branch
);
name!(
    /// A kind as a launch or a setting names it, or by its identity.
    KindName: "kind"; asked => Kind
);
name!(
    /// A simple kind's stage, or the path of a stage, a region or a state in
    /// a chart.
    ChartPath: "stage", at most PATH_IN_A_CHART; asked => Stage
);
name!(
    /// A merge queue's id of an entry.
    EntryId: "entry_id"; id => EntryId
);
name!(
    /// A merge queue's id of a request.
    RequestId: "name"; id => Name
);
name!(
    /// A program's id of a session.
    SessionId: "name"; id => Name
);

/// The name of a place, which its folder and its branch hold as well. It is
/// short enough that the address of the place's agent,
/// `place/<kind>--<name>/<token>`, is one that a delivery takes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct PlaceName(Name);

impl PlaceName {
    /// The most characters of the name of a place of `kind`.
    fn most(kind: &str) -> usize {
        let around = "place/".len() + "--".len() + "/".len() + TOKEN;
        let kind = kind.chars().count();
        Address::FORM.most().saturating_sub(around + kind)
    }

    /// `name`, which a caller gives a place of `kind` as `field`, as it is.
    /// Or why it cannot stand.
    pub fn asked(field: &str, kind: &str, name: &str) -> Result<PlaceName, String> {
        match Name::FORM.fault_in(name, PlaceName::most(kind)) {
            None => Ok(PlaceName(Name(name.into()))),
            Some(fault) => Err(format!("{field} {fault}")),
        }
    }

    /// `name`, which flume makes for a place of `kind` from others' names, as
    /// it is where it fits, else shortened, with `-` and the digest of the
    /// whole behind it. One that this gave comes out unchanged.
    pub fn made(kind: &str, name: &str) -> PlaceName {
        let made = Name::FORM.told_in(name, PlaceName::most(kind), '-');
        PlaceName(Name(made))
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl From<PlaceName> for Name {
    fn from(name: PlaceName) -> Name {
        name.0
    }
}

/// How many characters the token of a place has in its agent's address.
const TOKEN: usize = 8;

// ---- lists ----

/// A list that an event holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct List<T>(Vec<T>);

impl<T> List<T> {
    /// `items`, which decide something, given as `field`: all of them. Or why
    /// the form cannot hold them.
    pub fn whole(field: &str, items: Vec<T>) -> Result<List<T>, String> {
        let (count, most) = (items.len(), FORMS.items);
        if count > most {
            return Err(format!(
                "{field} has {count} entries, and it has at most {most}"
            ));
        }
        Ok(List(items))
    }

    /// `items`, which decide something, as the call `call` of another tool
    /// gave them: all of them. Or why they count as not read, so that what
    /// stood before stays.
    pub fn read(call: &str, items: Vec<T>) -> Result<List<T>, String> {
        let (count, most) = (items.len(), FORMS.items);
        if count > most {
            return Err(format!(
                "{call} gave {count} entries, which counts as not read, since one list has at \
                 most {most}"
            ));
        }
        Ok(List(items))
    }

    /// `items`, which only tell: the first ones that the form holds, in the
    /// order in which they come. Of commits the newest come first.
    pub fn first(items: impl IntoIterator<Item = T>) -> List<T> {
        List(items.into_iter().take(FORMS.items).collect())
    }

    /// Whether the list is full, so that more may have been left out, which
    /// a reader is shown as `or more`.
    pub fn is_full(&self) -> bool {
        self.0.len() == FORMS.items
    }

    pub fn into_vec(self) -> Vec<T> {
        self.0
    }
}

impl<T> Default for List<T> {
    fn default() -> List<T> {
        List(vec![])
    }
}

impl<T> std::ops::Deref for List<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.0
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for List<T> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<List<T>, D::Error> {
        List::whole("a list", Vec::deserialize(from)?).map_err(serde::de::Error::custom)
    }
}

// ---- numbers and times ----

/// Makes the type `$name`, a number of the forms' type `$definition`.
macro_rules! number {
    ($(#[$doc:meta])* $name:ident: $definition:literal) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
        #[serde(transparent)]
        pub struct $name(i64);

        impl $name {
            fn bounds() -> (i64, i64) {
                (number($definition, "minimum"), number($definition, "maximum"))
            }

            /// `n`, which a caller or a setting gives as `field`. Or why the
            /// form cannot hold it.
            pub fn asked(field: &str, n: i128) -> Result<$name, String> {
                let (least, most) = $name::bounds();
                let held = i64::try_from(n).ok();
                held.filter(|n| (least..=most).contains(n))
                    .map($name)
                    .ok_or_else(|| format!("{field} is {n}, and it is {least} to {most}"))
            }

            /// `n`, which another tool gives, held at the form's bound.
            pub fn told(n: i128) -> $name {
                let (least, most) = $name::bounds();
                let held = n.clamp(least.into(), most.into());
                $name(i64::try_from(held).expect("a number within a form's bounds"))
            }

            pub fn get(self) -> i64 {
                self.0
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(from: D) -> Result<$name, D::Error> {
                let n = i64::deserialize(from)?;
                $name::asked("a number", n.into()).map_err(serde::de::Error::custom)
            }
        }

        impl From<$name> for v10::$name {
            fn from(n: $name) -> v10::$name {
                v10::$name(n.0)
            }
        }
    };
}

number!(
    /// A whole number from 0.
    Int: "int"
);
number!(
    /// A place's priority, which may be below zero.
    Priority: "priority"
);

/// A span of time, at most [`LONGEST_SPAN`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct Span(Seconds);

impl Span {
    /// `seconds`, which a caller or a setting gives as `field`. Or why it is
    /// too long.
    pub fn asked(field: &str, seconds: Seconds) -> Result<Span, String> {
        if seconds > LONGEST_SPAN {
            let days = LONGEST_SPAN / (24 * 60 * 60);
            return Err(format!(
                "{field} is {seconds} seconds, and it is at most {days} days"
            ));
        }
        Ok(Span(seconds))
    }

    pub fn seconds(self) -> Seconds {
        self.0
    }
}

impl<'de> Deserialize<'de> for Span {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Span, D::Error> {
        let seconds = Seconds::deserialize(from)?;
        Span::asked("a span", seconds).map_err(serde::de::Error::custom)
    }
}

/// A moment that an event's time can say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct Time(Seconds);

impl Time {
    /// A moment by the clock or by another tool, held at [`LAST_TIME`].
    pub fn told(seconds: Seconds) -> Time {
        Time(seconds.min(LAST_TIME))
    }

    /// The moment `span` after this one.
    pub fn after(self, span: Span) -> Time {
        Time::told(self.0.saturating_add(span.0))
    }

    pub fn seconds(self) -> Seconds {
        self.0
    }
}

impl<'de> Deserialize<'de> for Time {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Time, D::Error> {
        Seconds::deserialize(from).map(Time::told)
    }
}

impl From<Time> for v10::Time {
    fn from(time: Time) -> v10::Time {
        v10::Time(crate::rfc3339_of(time.0))
    }
}

#[cfg(test)]
#[path = "tests/limits.rs"]
mod tests;
