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
//! | words whose form has no file | [`Words::of`] | cleaned and cut, with how much was left out; empty words are none |
//! | words whose form has a file, those that an agent works from among them | [`KeptWords::of`] | the same, and their whole is kept beside them |
//! | a member's signed answer, pick or asking back | [`KeptWords::given`], [`Words::given`] | cut, with where their whole stands; cleaned until [`FORMS_KEEP_WHAT_A_PERSON_GAVE`] |
//! | a name that a caller, a setting or a kind gives | `asked` | refused, naming the field and the limit |
//! | a name that another tool gives in the middle of work, or that only says who asked | `told` | cleaned and shortened, with a digest of the whole |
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
use flume_events::{host, v10};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fmt;
use std::sync::LazyLock;
use weir_words::{Folder, Held};

/// The most characters of a stage's, a region's or a state's path in a chart
/// that comes in, so that its entry and its number still fit behind it.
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
    repositories: usize,
}

static FORMS: LazyLock<Forms> = LazyLock::new(|| {
    let read = |text: &str| serde_json::from_str::<Value>(text).expect("a form is JSON");
    let shared = v10::SCHEMA.shared.map(read).unwrap_or_default();
    let items = |files: &[(&str, &str)], event: &str, list: &str| {
        let form = files.iter().find(|(name, _)| *name == event);
        let form = form.map(|(_, file)| read(file)).unwrap_or_default();
        let most = form["properties"][list]["maxItems"].as_u64();
        size(most.expect("a form bounds its lists"))
    };
    Forms {
        shared,
        items: items(v10::SCHEMA.files, "PlaceLaunched", "recipients"),
        repositories: items(
            host::v1::SCHEMA.files,
            "RepositoriesChanged",
            "repositories",
        ),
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

/// The SHA-256 of `whole`, by which the file of a text is named.
fn fingerprint(whole: &str) -> String {
    let digest = Sha256::digest(whole.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// The first 8 hexadecimal digits of the SHA-256 of `whole`.
fn digest(whole: &str) -> String {
    fingerprint(whole)[..8].to_string()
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

/// Whether the words of a member's signed answer, of what they had picked and
/// of what they asked back stand in their event as they were given, each path
/// among them. They do not yet: words stand only where a look stood before they
/// were taken, and the page does not yet ask a member about a word that looks
/// like a password before they sign. Once it does, the published forms say that
/// these words stand, and the commit that takes those forms turns this one
/// value. What [`Words::given`] and [`KeptWords::given`] make, and the fields of
/// a drive's store in which a path may stand, turn with it. What a person types
/// in a terminal stays cleaned.
pub const FORMS_KEEP_WHAT_A_PERSON_GAVE: bool = false;

/// Whether `words` hold a sure secret: one of `known`'s, or one that weir
/// knows by its form, and never a run that only looks like one. This is the
/// one call that asks weir for a sure secret alone: the pin of weir that tells
/// a sure find from a guess changes it here.
pub fn sure_secret(words: &str, known: &Known) -> bool {
    let own = |secret: &String| !secret.is_empty() && words.contains(secret.as_str());
    known.secrets.iter().any(own) || weir_words::holds(words, Held::Secret)
}

/// The words `said` of a person as their event holds them, where the forms
/// `keep` them as they were given or not. A sure secret that was taken before
/// it was refused stays out of the event all the same.
fn standing(said: &str, known: &Known, keep: bool) -> String {
    match keep && !sure_secret(said, known) {
        true => said.to_string(),
        false => cleaned(said, known),
    }
}

/// `said` with what stands for each secret and each path of the computer.
fn cleaned(said: &str, known: &Known) -> String {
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
    weir_words::clean(said, &known).words
}

/// Words as an event holds them: no secret and no path of the computer is in
/// them, and where they were cut, how much was left out stands at their end.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Words(String);

impl Words {
    /// `said` as an event holds it, none where it says nothing.
    pub fn of(said: &str, known: &Known) -> Option<Words> {
        if said.is_empty() {
            return None;
        }
        Some(Words(cut(&cleaned(said, known), longest("words"), "")))
    }

    /// The words `said` of a member for one part of a question, as an event
    /// holds them beside the one text of the whole answer.
    pub fn given(said: &str, known: &Known) -> Words {
        let stands = standing(said, known, FORMS_KEEP_WHAT_A_PERSON_GAVE);
        Words(cut(&stands, longest("words"), ""))
    }

    /// `said` as [`Words::of`] gives it, for a form that takes no null.
    pub fn or_nothing(said: &str, known: &Known) -> Words {
        Words::of(said, known).unwrap_or_else(|| Words(NOTHING_SAID.into()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// What keeps `words` out of the form.
    fn fault(words: &str) -> Option<String> {
        let (length, most) = (words.chars().count(), longest("words"));
        if length > most {
            return Some(format!(
                "have {length} characters, and they have at most {most}"
            ));
        }
        weir_words::find(words).map(|held| match held {
            Held::Path => "hold a path of a computer".into(),
            Held::Secret | Held::MixedRun => "hold what looks like a secret".into(),
        })
    }
}

impl TryFrom<&v10::Words> for Words {
    type Error = String;

    fn try_from(held: &v10::Words) -> Result<Words, String> {
        match Words::fault(&held.0) {
            None => Ok(Words(held.0.clone())),
            Some(fault) => Err(format!("the words {fault}")),
        }
    }
}

impl From<Words> for v10::Words {
    fn from(words: Words) -> v10::Words {
        v10::Words(words.0)
    }
}

impl<'de> Deserialize<'de> for Words {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Words, D::Error> {
        let words = v10::Words(String::deserialize(from)?);
        Words::try_from(&words).map_err(serde::de::Error::custom)
    }
}

/// Words whose form names a file with their whole: the words that the event
/// shows and, where they are not all that was said, the whole beside them. The
/// whole is the value: it goes into the file, whoever works from the words
/// gets it, and two are the same where their wholes are.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeptWords {
    words: Words,
    /// The SHA-256 of the whole, by which its file is named. None where the
    /// words are the whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    file: Option<String>,
    /// The whole itself, where this computer has it at hand.
    #[serde(skip)]
    whole: Option<String>,
}

impl PartialEq for KeptWords {
    fn eq(&self, other: &KeptWords) -> bool {
        self.file == other.file && (self.file.is_some() || self.words == other.words)
    }
}

impl Eq for KeptWords {}

impl KeptWords {
    /// `said` as an event holds it with its whole beside it, none where it
    /// says nothing.
    pub fn of(said: &str, known: &Known) -> Option<KeptWords> {
        Some(KeptWords::beside(said, Words::of(said, known)?))
    }

    /// The words `said` of a member, as [`KeptWords::of`] gives an agent's or
    /// a tool's. Where they are longer than an event holds, they say at their
    /// end that they are cut and where their whole stands.
    pub fn given(said: &str, known: &Known) -> Option<KeptWords> {
        if said.is_empty() {
            return None;
        }
        let stands = standing(said, known, FORMS_KEEP_WHAT_A_PERSON_GAVE);
        let words = Words(cut(&stands, longest("words"), WHOLE_IN_ITS_FILE));
        Some(KeptWords::beside(said, words))
    }

    /// `words`, which an event holds of `said`, with the whole where they
    /// differ.
    fn beside(said: &str, words: Words) -> KeptWords {
        let differ = words.as_str() != said;
        KeptWords {
            words,
            file: differ.then(|| fingerprint(said)),
            whole: differ.then(|| said.to_string()),
        }
    }

    /// The words that an event held and the file that it names, with the
    /// text of that file where this computer has it. Or why no form holds
    /// them, or the text is not the one that the file is named by.
    pub fn held(
        words: &v10::Words,
        file: &v10::FileOrNone,
        whole: Option<String>,
    ) -> Result<KeptWords, String> {
        let hex = |b: u8| matches!(b, b'0'..=b'9' | b'a'..=b'f');
        if let Some(file) = &file.0 {
            if file.len() != 64 || !file.bytes().all(hex) {
                return Err("the file of a text is named by no fingerprint".into());
            }
        }
        if let (Some(file), Some(whole)) = (&file.0, &whole) {
            if fingerprint(whole) != *file {
                return Err(format!("the text of the file {file} is another"));
            }
        }
        Ok(KeptWords {
            words: Words::try_from(words)?,
            whole: whole.filter(|_| file.0.is_some()),
            file: file.0.clone(),
        })
    }

    /// The words that the event shows.
    pub fn shown(&self) -> &Words {
        &self.words
    }

    /// The name of the file of the whole. None where the words are the whole.
    pub fn file(&self) -> Option<&str> {
        self.file.as_deref()
    }

    /// All that was said. None where this computer lacks the file of it.
    pub fn whole(&self) -> Option<&str> {
        match &self.file {
            Some(_) => self.whole.as_deref(),
            None => Some(self.words.as_str()),
        }
    }
}

impl From<&KeptWords> for v10::Text {
    fn from(kept: &KeptWords) -> v10::Text {
        v10::Text {
            text: kept.words.clone().into(),
            full_text_file: v10::FileOrNone(kept.file.clone()),
        }
    }
}

/// What the words of a person that are cut say of where their whole stands.
const WHOLE_IN_ITS_FILE: &str = "cut here, and whole in the file that `full_text_file` names: ";

/// `words` in at most `most` characters, with how many were left out at the
/// end, behind `note`.
fn cut(words: &str, most: usize, note: &str) -> String {
    let count = words.chars().count();
    if count <= most {
        return words.to_string();
    }
    let left = |kept: usize| format!(" [{note}{} characters left out]", count - kept);
    // The count itself takes room, at most as much as that of them all.
    let kept = most - left(0).chars().count();
    format!("{}{}", first(words, kept), left(kept))
}

// ---- names ----

/// What a form asks of one kind of name.
struct Form {
    /// The forms' type of the name. One that they give no type is bounded by
    /// `most` alone.
    definition: Option<&'static str>,
    /// The most characters of one that is asked for, where the rule says fewer
    /// than the form.
    most: Option<usize>,
    /// Whether it holds letters, digits, `_` and `-` alone.
    plain: bool,
    /// Whether it is a name out of a repository, in which a path of a computer
    /// is only what [`weir_words::name_holds_path`] finds.
    repository: bool,
    /// Whether it may begin with `/`, as the label `//web:test` does.
    rooted: bool,
}

impl Form {
    /// The most characters that an event holds.
    fn holds(&self) -> usize {
        let most = self.definition.map(longest).or(self.most);
        most.expect("a name has a limit")
    }

    /// The most characters of one that comes in.
    fn most(&self) -> usize {
        let holds = self.holds();
        self.most.map_or(holds, |own| own.min(holds))
    }

    /// What keeps `name` out of the form, in words that go on from the field.
    fn fault(&self, name: &str) -> Option<String> {
        self.fault_in(name, self.most())
    }

    /// As [`Form::fault`], in at most `most` characters. A long run of letters
    /// and digits is no secret here, since a name with capitals and a digit
    /// can look like it.
    fn fault_in(&self, name: &str, most: usize) -> Option<String> {
        let length = name.chars().count();
        Some(if name.is_empty() {
            format!("is empty, and it has 1 to {most} characters")
        } else if length > most {
            format!("has {length} characters, and it has at most {most}")
        } else if name.contains(['\r', '\n']) {
            "has a line break, and it is one line".into()
        } else if name.starts_with('/') && !self.rooted {
            "begins with `/`, which it may not".into()
        } else if self.holds_path(name) {
            "holds a path of a computer, which it may not".into()
        } else if weir_words::holds(name, Held::Secret) {
            "holds what looks like a secret, which it may not".into()
        } else if self.plain && name.contains(|c: char| !plain(c)) {
            "holds a character other than a letter, a digit, `_` and `-`".into()
        } else {
            return None;
        })
    }

    /// Whether `name` holds a path of a computer.
    fn holds_path(&self, name: &str) -> bool {
        match self.repository {
            true => weir_words::name_holds_path(name),
            false => weir_words::holds(name, Held::Path),
        }
    }

    fn told(&self, name: &str) -> String {
        self.told_in(name, self.most(), " ")
    }

    /// `name` in at most `most` characters, `space` in place of a line break
    /// and before the digest of the whole.
    fn told_in(&self, name: &str, most: usize, space: &str) -> String {
        if name.is_empty() {
            return UNNAMED.into();
        }
        if self.fault_in(name, most).is_none() {
            return name.into();
        }
        // Cleaned whole before anything else of it changes, since a secret
        // that lost a part is not found any more.
        let clean = match self.repository {
            true => weir_words::clean_name(name, &weir_words::Known::default()).words,
            false => without_secret_or_path(name),
        };
        let clean = clean.replace("\r\n", space).replace(['\r', '\n'], space);
        let clean = match self.rooted {
            true => &clean,
            false => clean.trim_start_matches('/'),
        };
        let shown = if clean.is_empty() { UNNAMED } else { clean };
        let digest = digest(name);
        let room = most.saturating_sub(digest.len() + 1);
        format!("{}{space}{digest}", first(shown, room))
    }
}

fn plain(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// `name` with a stand-in for each path and each secret, and all else as it
/// is: only a word of it that holds one is cleaned, and the whole where one
/// spans words.
fn without_secret_or_path(name: &str) -> String {
    let unfit = |of: &str| [Held::Path, Held::Secret].map(|held| weir_words::holds(of, held));
    let cleaned = |of: &str| match unfit(of) {
        [false, false] => of.to_string(),
        _ => weir_words::clean(of, &weir_words::Known::default()).words,
    };
    let words: Vec<String> = name.split(' ').map(cleaned).collect();
    cleaned(&words.join(" "))
}

/// Makes the type `$name`, a name of the forms' type `$definition`, with the
/// ways that it comes in and the types of the events that hold it.
macro_rules! name {
    ($(#[$doc:meta])* $name:ident: $form:expr; $($way:ident),+ => $($event:ident),*) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            const FORM: Form = $form;

            $(name!(@$way $name);)+

            /// One that an event held. It may be longer than one that comes
            /// in, never longer than the form.
            fn read(name: &str) -> Result<$name, String> {
                match $name::FORM.fault_in(name, $name::FORM.holds()) {
                    None => Ok($name(name.into())),
                    Some(fault) => Err(format!("a name of an event {fault}")),
                }
            }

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
                $name::read(&String::deserialize(from)?).map_err(serde::de::Error::custom)
            }
        }

        $(
            impl From<$name> for v10::$event {
                fn from(name: $name) -> v10::$event {
                    v10::$event(name.0)
                }
            }

            impl TryFrom<&v10::$event> for $name {
                type Error = String;

                fn try_from(held: &v10::$event) -> Result<$name, String> {
                    $name::read(&held.0)
                }
            }
        )*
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
        /// `name`, which another tool gives in the middle of work or which
        /// only says who asked: as it is where the form holds it, else
        /// cleaned and shortened, with the digest of the whole behind it. One
        /// that this gave comes out unchanged.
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

/// A form's own bound for the type `definition`.
const fn form(definition: &'static str) -> Form {
    Form {
        definition: Some(definition),
        most: None,
        plain: false,
        repository: false,
        rooted: false,
    }
}

name!(
    /// A name on one line.
    Name: form("name"); asked, told => Name
);
name!(
    /// The address of a person, a role or another recipient.
    Address: form("address"); asked, told => Address
);
name!(
    /// A git branch's name.
    Branch: Form { repository: true, ..form("branch") }; asked, told => Branch
);
name!(
    /// A kind's own name, as a launch names it.
    KindName: form("name"); asked => Name
);
name!(
    /// A kind by its identity, its version among it.
    KindId: form("kind"); asked => Kind
);
name!(
    /// A simple kind's stage, or the path of a stage, a region or a state in
    /// a chart. An event holds more of it than one that comes in may have,
    /// so that its entry and its number still fit behind it.
    ChartPath: Form { most: Some(PATH_IN_A_CHART), ..form("stage") }; asked => Stage
);
name!(
    /// A transition of a chart, by the path and the event that flume makes it
    /// of.
    TransitionId: form("transition_id"); asked => TransitionId
);
name!(
    /// The key of a question, which flume makes of a stage and its run.
    QuestionKey: form("question_key"); asked => QuestionKey
);
name!(
    /// A launch's id, which its caller may give.
    LaunchId: Form { plain: true, ..form("launch_id") }; asked, id => LaunchId
);
name!(
    /// A claim that waits for an answer, by its name and its version.
    ClaimName: Form {
        definition: None,
        most: Some(CLAIM),
        plain: false,
        repository: false,
        rooted: false,
    }; told =>
);
name!(
    /// A step of a place's setup, which may be a command.
    StepName: Form { repository: true, ..form("name") }; told => Name
);
name!(
    /// A check, as a repository's settings name it.
    CheckName: Form {
        definition: None,
        most: Some(CHECK),
        plain: false,
        repository: true,
        rooted: true,
    }; told =>
);
name!(
    /// A merge queue's id of an entry.
    EntryId: form("entry_id"); id => EntryId
);
name!(
    /// A merge queue's id of a request.
    RequestId: form("name"); id => Name
);
name!(
    /// A program's id of a session.
    SessionId: form("name"); id => Name
);

impl From<ClaimName> for String {
    fn from(name: ClaimName) -> String {
        name.0
    }
}

impl From<Name> for String {
    fn from(name: Name) -> String {
        name.0
    }
}

/// The most characters of a claim's name in the list of those that wait, for
/// which the forms have no type of its own.
const CLAIM: usize = 300;

/// The most characters of a check's name, for which the forms have no type of
/// its own.
const CHECK: usize = 200;

/// The name of a place, which its folder and its branch hold as well. It is
/// short enough that the address of the place's agent,
/// `place/<kind>--<name>/<token>`, is one that a delivery takes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct PlaceName(Name);

impl PlaceName {
    /// The most characters of the name of a place of `kind`. Or why no name
    /// fits behind so long a kind.
    fn most(kind: &str) -> Result<usize, String> {
        let around = "place/".len() + "--".len() + "/".len() + TOKEN;
        let (kind, holds) = (kind.chars().count(), Address::FORM.holds());
        let most = holds.saturating_sub(around + kind);
        if most <= TOKEN {
            return Err(format!(
                "the kind's name has {kind} characters, which leaves no room for a place's name"
            ));
        }
        Ok(most)
    }

    /// `name`, which a caller gives a place of `kind` as `field`, as it is.
    /// Or why it cannot stand.
    pub fn asked(field: &str, kind: &str, name: &str) -> Result<PlaceName, String> {
        match Name::FORM.fault_in(name, PlaceName::most(kind)?) {
            None => Ok(PlaceName(Name(name.into()))),
            Some(fault) => Err(format!("{field} {fault}")),
        }
    }

    /// `name`, which flume makes for a place of `kind` from others' names, as
    /// it is where it fits, else shortened, with `-` and the digest of the
    /// whole behind it. A space, which no branch holds, becomes `-`. One that
    /// this gave comes out unchanged. Or why no name fits.
    pub fn made(kind: &str, name: &str) -> Result<PlaceName, String> {
        let made = Name::FORM.told_in(name, PlaceName::most(kind)?, "-");
        Ok(PlaceName(Name(made.replace(' ', "-"))))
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
        List::whole_of(field, items, FORMS.items)
    }

    /// As [`List::whole`], for a list that its form bounds at `most`.
    fn whole_of(field: &str, items: Vec<T>, most: usize) -> Result<List<T>, String> {
        let count = items.len();
        if count > most {
            return Err(format!(
                "{field} has {count} entries, and it has at most {most}"
            ));
        }
        Ok(List(items))
    }

    /// The repositories of a computer, which their form bounds by itself.
    pub fn repositories(field: &str, items: Vec<T>) -> Result<List<T>, String> {
        List::whole_of(field, items, FORMS.repositories)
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
        self.0.len() >= FORMS.items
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
