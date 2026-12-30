//! `flume amend`: an amendment of the unit of a place, kept with the place
//! (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session).
//! It is a whole one from a file, kept as it came, or a person's own, made
//! from the command's arguments. Either is held to the published form before
//! flume host is asked, and each refusal names the field or the argument
//! with its limit, never the value
//! (no-tool-repeats-a-secret-or-a-private-name). `--json` prints the
//! published answer alone, whose top key is `answer`; what that form has no
//! answer for is flume's own refusal, whose top key is `refused`.

use super::asked::Caller;
use super::{set_file, Outcome};
use flume_core::amendments::{Amended, AmendmentAnswer, AmendmentStatus};
use flume_core::{Answer, Engine};
use flume_seams::{AmendedClaim, Amendment, PlaceId};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// The most characters that the new words hold, and the words of what to
/// change.
const WORDS: usize = 8000;

/// The most characters of a claim's name with its version.
const CLAIM: usize = 300;

#[derive(Debug, clap::Args)]
pub(crate) struct AmendArgs {
    /// A location, or `<kind>--<name>` in the repository.
    pub(super) place: String,
    /// A whole amendment, in place of the other arguments: a file that
    /// holds its JSON, or `-` for standard input. It is kept as it is.
    #[arg(
        long,
        value_name = "FILE",
        conflicts_with_all = ["claim", "replaces", "change", "id", "words"]
    )]
    amendment: Option<PathBuf>,
    /// The newer version of a claim that the unit rests on, as
    /// `<name>@<version>`; named once for each claim.
    #[arg(
        long,
        value_name = "NAME@VERSION",
        required_unless_present = "amendment"
    )]
    claim: Vec<String>,
    /// The version that it replaces, one for each `--claim`, in their order.
    #[arg(long, value_name = "NAME@VERSION")]
    replaces: Vec<String>,
    /// What to change in the work, for the unit's agent.
    #[arg(long, value_name = "WORDS", required_unless_present = "amendment")]
    change: Option<String>,
    /// The amendment's id, 32 lowercase hexadecimal digits, as an earlier
    /// run of this command gave it: the same id again keeps nothing twice.
    #[arg(long)]
    id: Option<String>,
    /// The unit's new words, whole, in place of the words that it had.
    #[arg(required_unless_present = "amendment")]
    words: Option<String>,
}

/// What each field of an amendment is called where it is refused: a field of
/// the file, or an argument of the command.
struct Names {
    id: &'static str,
    claim: &'static str,
    replaces: &'static str,
    words: &'static str,
    change: &'static str,
}

const FIELDS: Names = Names {
    id: "the field `id`",
    claim: "the field `claim` of `claims`",
    replaces: "the field `replaces` of `claims`",
    words: "the field `words`",
    change: "the field `change`",
};

const ARGUMENTS: Names = Names {
    id: "--id",
    claim: "--claim",
    replaces: "--replaces",
    words: "<WORDS>",
    change: "--change",
};

impl AmendArgs {
    /// The file that the command reads as text, where it names one.
    pub(super) fn file(&self) -> Option<&Path> {
        self.amendment.as_deref().map(set_file)
    }

    /// The amendment that the words give, its `follows` null and its id
    /// drawn where a person's own names none; refused where the published
    /// form does not take it. `text` is what the file holds.
    pub(super) fn amendment(&self, text: Option<&str>) -> Result<Amendment, String> {
        if let Some(text) = text {
            return whole(text);
        }
        let (claims, replaces) = (self.claim.len(), self.replaces.len());
        if claims != replaces {
            return Err(format!(
                "each --claim takes the --replaces of the version that it replaces: {claims} of --claim and {replaces} of --replaces were given"
            ));
        }
        let made = Amendment {
            id: match &self.id {
                Some(id) => id.clone(),
                None => uuid::Uuid::new_v4().simple().to_string(),
            },
            follows: None,
            made_by: None,
            claims: self
                .claim
                .iter()
                .zip(&self.replaces)
                .map(|(claim, replaces)| AmendedClaim {
                    claim: claim.clone(),
                    replaces: replaces.clone(),
                })
                .collect(),
            words: self.words.clone().unwrap_or_default(),
            change: self.change.clone().unwrap_or_default(),
        };
        in_form(&made, &ARGUMENTS)?;
        Ok(made)
    }

    /// The text of the command's file, as `caller` reads it.
    pub(super) fn text(&self, caller: &Caller<'_>) -> Result<Option<String>, String> {
        let read = self.file().map(|file| {
            caller
                .text(file)
                .map_err(|error| format!("the amendment {}: {error}", file.display()))
        });
        read.transpose()
    }

    /// Keeps the amendment with `place` over `core`, and gives what the
    /// command prints and its exit. A person's own follows the newest one
    /// that the place keeps.
    pub(super) fn keep(
        &self,
        core: &Engine,
        place: &PlaceId,
        text: Option<&str>,
        json: bool,
    ) -> Result<(Amended, Outcome), String> {
        let mut amendment = self.amendment(text)?;
        let id = amendment.id.clone();
        if text.is_none() {
            let kept = core.amendments_of(place);
            let before = kept.iter().rev().find(|of| of.amendment_id != id);
            amendment.follows = before.map(|of| of.amendment_id.clone());
        }
        let told = core
            .amend(place, &amendment)
            .map_err(|why| why.words().to_string())?;
        let text = match json {
            true => serde_json::to_string(&told.answer).expect("an answer is always written"),
            false => {
                let kept = core.amendments_of(place);
                person(&id, &told, kept.iter().find(|of| of.amendment_id == id))
            }
        };
        let kept = matches!(told.answer, AmendmentAnswer::Kept { .. });
        let outcome = Outcome {
            text,
            usage: false,
            code: u8::from(!kept),
        };
        Ok((told, outcome))
    }
}

/// The answer for a person: the amendment's id, that it is kept, and which
/// agent gets it next, or why it is not kept.
fn person(id: &str, told: &Amended, held: Option<&AmendmentStatus>) -> String {
    let why = told.why.as_deref().unwrap_or_default();
    match told.answer {
        AmendmentAnswer::Refused { .. } => format!("refused: {why}"),
        AmendmentAnswer::NotKept { .. } => format!("not kept: {why}"),
        AmendmentAnswer::Kept { .. } => {
            let next = match held {
                Some(held) => super::print::amendment_goes(held),
                None => "no agent has it".into(),
            };
            format!("kept the amendment {id}: {next}")
        }
    }
}

/// The whole amendment that `text` holds as JSON, unchanged.
fn whole(text: &str) -> Result<Amendment, String> {
    let of = |why: String| format!("the amendment is not in its published form: {why}");
    let value: Value = serde_json::from_str(text).map_err(|error| {
        of(format!(
            "it is no JSON at line {}, column {}",
            error.line(),
            error.column()
        ))
    })?;
    let top = ["id", "follows", "made_by", "claims", "words", "change"];
    let fields = fields(&value, "the amendment", &top).map_err(of)?;
    let string = |field: &str| match &fields[field] {
        Value::String(text) => Ok(text.clone()),
        _ => Err(of(format!("the field `{field}` is no string"))),
    };
    let string_or_none = |field: &str| match &fields[field] {
        Value::Null => Ok(None),
        _ => string(field).map(Some),
    };
    let Value::Array(claims) = &fields["claims"] else {
        return Err(of("the field `claims` is no list".into()));
    };
    let claim = |value: &Value| {
        let held = self::fields(value, "an entry of `claims`", &["claim", "replaces"])?;
        let name = |field: &str| {
            let text = held[field].as_str().map(str::to_string);
            text.ok_or_else(|| format!("the field `{field}` of `claims` is no string"))
        };
        Ok(AmendedClaim {
            claim: name("claim")?,
            replaces: name("replaces")?,
        })
    };
    let amendment = Amendment {
        id: string("id")?,
        follows: string_or_none("follows")?,
        made_by: string_or_none("made_by")?,
        claims: claims
            .iter()
            .map(claim)
            .collect::<Result<_, String>>()
            .map_err(of)?,
        words: string("words")?,
        change: string("change")?,
    };
    in_form(&amendment, &FIELDS).map_err(of)?;
    Ok(amendment)
}

/// The fields of the object `value`, which are exactly `names`.
fn fields<'a>(
    value: &'a Value,
    what: &str,
    names: &[&str],
) -> Result<&'a Map<String, Value>, String> {
    let Value::Object(fields) = value else {
        return Err(format!("{what} is no JSON object"));
    };
    if let Some(name) = names.iter().find(|name| !fields.contains_key(**name)) {
        return Err(format!("{what} has no field `{name}`"));
    }
    match fields.keys().find(|name| !names.contains(&name.as_str())) {
        Some(name) => {
            // A name can hold anything, so a long one is not repeated.
            let plain = name.len() <= 40 && name.chars().all(|c| c.is_alphanumeric() || c == '_');
            Err(match plain {
                true => format!("{what} takes no field `{name}`"),
                false => format!("{what} takes no field but {}", names.join(", ")),
            })
        }
        None => Ok(fields),
    }
}

/// Holds `amendment` to the limits of the published form, naming what is
/// past them by `names`.
fn in_form(amendment: &Amendment, names: &Names) -> Result<(), String> {
    let hex = |text: &str, digits: usize| {
        text.len() == digits
            && text
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    };
    let ids = [
        (names.id, Some(&amendment.id)),
        ("the field `follows`", amendment.follows.as_ref()),
        ("the field `made_by`", amendment.made_by.as_ref()),
    ];
    for (name, id) in ids {
        if id.is_some_and(|id| !hex(id, 32)) {
            return Err(format!("{name} is not 32 lowercase hexadecimal digits"));
        }
    }
    let kebab = |name: &str| {
        name.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'z'))
        })
    };
    let versioned = |text: &str| {
        text.len() <= CLAIM
            && text
                .split_once('@')
                .is_some_and(|(name, version)| kebab(name) && hex(version, 12))
    };
    if amendment.claims.is_empty() {
        return Err("the field `claims` holds no claim, and it takes at least one".into());
    }
    for of in &amendment.claims {
        for (name, text) in [(names.claim, &of.claim), (names.replaces, &of.replaces)] {
            if !versioned(text) {
                return Err(format!(
                    "{name} is no claim's name in kebab case, `@` and its version of 12 lowercase hexadecimal digits, of at most {CLAIM} characters"
                ));
            }
        }
    }
    for (name, text) in [
        (names.words, &amendment.words),
        (names.change, &amendment.change),
    ] {
        let long = text.chars().count();
        if long == 0 || long > WORDS {
            return Err(format!(
                "{name} takes 1 to {WORDS} characters, and {long} were given"
            ));
        }
    }
    // The published schema has the last word.
    let args = json!({
        "amendment": amendment,
        "at": "2026-01-01T00:00:00Z",
        "cause": "0".repeat(32),
        "launch_id": null,
        "lease_number": null,
        "place_id": "0".repeat(32),
    });
    flume_events::check("v10.AmendmentKept", &args).map_err(|refused| refused.to_string())
}

/// A refusal that the published answer has no form for, in flume's own.
pub(super) fn refused(words: String, json: bool) -> Outcome {
    super::answered(&Answer::refused(words), json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::run_asking;

    fn an_amendment() -> Value {
        json!({
            "id": "a".repeat(32),
            "follows": null,
            "made_by": "b".repeat(32),
            "claims": [{
                "claim": "a-lock-is-one-files@5ae0c91b7d24",
                "replaces": "a-lock-is-one-files@4f0d6b7c8a91",
            }],
            "words": "Lock the file, and not its folder.",
            "change": "Take the lock on the file.",
        })
    }

    /// What the command `words` prints, where flume host is asked nothing.
    fn refuses(words: &[&str]) -> String {
        let folder = Err("no folder".to_string());
        let outcome = run_asking(
            ["flume", "amend", "fix--one"].iter().chain(words),
            &Caller::at(&|_| None, folder),
            &|| panic!("the core is built"),
            &|_| panic!("flume host is asked"),
        );
        assert_ne!(outcome.code, 0, "{}", outcome.text);
        outcome.text
    }

    #[test]
    fn an_amendment_past_its_form_is_refused_at_the_command() {
        // Each refusal names the field or the argument with its limit, and
        // repeats no value. flume host is asked nothing.
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("amendment.json");
        let long = "z".repeat(8001);
        let with = |field: &str, value: Value| {
            let mut given = an_amendment();
            given[field] = value;
            given
        };
        let mut lacking = an_amendment();
        lacking.as_object_mut().expect("it").remove("follows");
        let claimed = |claim: &str| json!([{"claim": claim, "replaces": "a@4f0d6b7c8a91"}]);
        for (given, named, value) in [
            (with("signed", json!("yes")), "`signed`", "yes"),
            (lacking, "no field `follows`", "Lock the file"),
            (
                with("words", json!("")),
                "`words` takes 1 to 8000",
                "Take the",
            ),
            (
                with("change", json!(long)),
                "`change` takes 1 to 8000",
                &long,
            ),
            (
                with("claims", json!([])),
                "`claims` holds no claim",
                "Lock the",
            ),
            (
                with("claims", claimed("quietname")),
                "`claim` of `claims`",
                "quietname",
            ),
            (with("id", json!("QUIET")), "`id` is not 32", "QUIET"),
            (
                with("words", json!(["quiet"])),
                "`words` is no string",
                "quiet",
            ),
            (json!("quiet"), "no JSON object", "quiet"),
        ] {
            std::fs::write(&file, given.to_string()).expect("the file");
            let said = refuses(&["--amendment", &file.to_string_lossy(), "--json"]);
            assert!(said.contains(named), "{said}");
            assert!(!said.contains(value), "{said}");
            let answer: Value = serde_json::from_str(&said).expect("its JSON");
            assert!(answer["refused"].is_object(), "{said}");
        }

        let (new, old) = ("a-rule@5ae0c91b7d24", "a-rule@4f0d6b7c8a91");
        let claim = ["--claim", new, "--replaces", old];
        let given = |more: &[&str]| {
            let words: Vec<&str> = claim.iter().chain(more).copied().collect();
            refuses(&words)
        };
        let said = given(&["--change", "Change it.", ""]);
        assert!(said.contains("<WORDS> takes 1 to 8000"), "{said}");
        let said = given(&["--change", &long, "New words."]);
        assert!(said.contains("--change takes 1 to 8000"), "{said}");
        assert!(!said.contains(&long), "{said}");
        let said = given(&["--id", "QUIET", "--change", "Change it.", "New words."]);
        assert!(said.contains("--id is not 32"), "{said}");
        assert!(!said.contains("QUIET"), "{said}");
        let said = given(&["--claim", new, "--change", "Change it.", "New words."]);
        assert!(said.contains("2 of --claim and 1 of --replaces"), "{said}");
        let said = refuses(&[
            "--claim",
            "a-rule",
            "--replaces",
            old,
            "--change",
            "Change it.",
            "New words.",
        ]);
        assert!(said.contains("--claim is no claim's name"), "{said}");
        let said = refuses(&["--change", "Change it.", "New words."]);
        assert!(said.contains("--claim"), "{said}");
        let said = given(&["--amendment", "-", "--change", "Change it.", "New words."]);
        assert!(said.contains("--amendment"), "{said}");
    }

    #[test]
    fn an_amendment_of_a_file_is_the_one_that_it_holds() {
        let given = an_amendment();
        let read = whole(&given.to_string()).expect("the amendment");
        assert_eq!(serde_json::to_value(read).expect("its JSON"), given);
    }
}
