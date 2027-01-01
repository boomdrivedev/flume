//! The door that each value comes in by. A case past what a form holds sends
//! its value through the same function that the program calls where it reads
//! one, so a door that lets it pass unchecked fails the table (core rule 50h).

use flume_core::machine::words::{check_name, unsayable, Known};
use flume_seams::doors;
use flume_seams::limits::{Address, List, Name, PlaceName};
use flume_seams::{Contester, QuestionSet, UsageWindow, Windows};
use serde_json::json;

/// What a door does with a value that no form holds.
pub enum Door {
    /// It refuses the value, with words. The number is the most characters
    /// that it takes, which can be fewer than the form's.
    Refuses(usize, fn(&str) -> Result<(), String>),
    /// It makes the value fit.
    Fits(fn(&str) -> String),
    /// As [`Door::Fits`], for a value that it keeps as it is up to a length
    /// shorter than the form's, since the value stands in a longer one too.
    Makes(usize, fn(&str) -> String),
    /// It takes a list of so many items as one of the number it gives, or
    /// refuses it.
    Counts(fn(usize) -> Result<usize, String>),
}

use Door::{Counts, Fits, Makes, Refuses};

/// The longest path in a chart that a kind may have.
const PATH: usize = 300;

fn path(path: &str) -> Result<(), String> {
    doors::chart_path("a path", path).map(drop)
}

/// The id of an answer is its region's path with `#1`.
fn answer(id: &str) -> Result<(), String> {
    path(&id[..id.len() - 2])
}

fn configured(name: &str) -> Result<(), String> {
    doors::configured("a name", name).map(drop)
}

fn role(address: &str) -> Result<(), String> {
    doors::declared("a role", address).map(drop)
}

fn entry_id(id: &str) -> Result<(), String> {
    doors::entry("the merge queue", id, None).map(drop)
}

fn session(id: &str) -> Result<(), String> {
    doors::session_id(id).map(drop)
}

fn branch(from: &str) -> String {
    let entry = doors::entry("the merge queue", "1", Some(from));
    entry.expect("its entry").from
}

fn giver(name: &str) -> String {
    Address::told(name).to_string()
}

pub fn told(name: &str) -> String {
    Name::told(name).to_string()
}

/// The longest name of a place of the kind `fix`: its agent's address, of 200
/// characters, holds the kind, the name and a token.
const MADE: usize = 200 - "place/fix--/0a1b2c3d".len();

fn made(name: &str) -> String {
    let made = PlaceName::made("fix", name).expect("a kind with a short name");
    made.as_str().to_string()
}

fn first(count: usize) -> Result<usize, String> {
    Ok(List::first(0..count).len())
}

fn whole(count: usize) -> Result<usize, String> {
    List::whole("a list", vec![0; count]).map(|list| list.len())
}

fn entries(count: usize) -> Result<usize, String> {
    let entry = |n| Contester {
        id: format!("e{n}"),
        from: String::new(),
    };
    let read = doors::entries("the merge queue", (0..count).map(entry).collect());
    read.map(|entries| entries.len())
}

fn windows(count: usize) -> Result<usize, String> {
    let window = |n| UsageWindow {
        name: format!("w{n}"),
        used: 1,
        resets_at: None,
    };
    let read = doors::usage(Windows::Reported {
        taken_at: 1,
        windows: (0..count).map(window).collect(),
        session: None,
    });
    match read {
        Windows::Reported { windows, .. } => Ok(windows.len()),
        _ => Err("the reading is dropped".into()),
    }
}

/// A set with a part of each kind, and each place of the form in one of them.
const SET: &str = r#"{
  "view": "the-pages",
  "questions": [
    { "id": "who", "text": "Who may give a refund?", "answer": "one",
      "options": [
        { "id": "second", "label": "A second person", "detail": "Anyone else says yes first.",
          "writes": [{ "claim": "a-claim", "context": "a-context", "paragraph": 1,
                       "words": "A second person says yes." }] },
        { "id": "lead", "label": "The lead", "detail": "The lead says yes first." }
      ],
      "advice": { "option": "second", "why": "One is there on each shift." } },
    { "id": "days", "text": "Within how many days?", "answer": "number",
      "least": 1, "most": 90, "unit": "days", "start": 30,
      "only_if": { "question": "who", "option": "second" },
      "writes": [{ "claim": "a-claim", "context": "a-context", "paragraph": 2,
                   "words": "Within {number} days." }] },
    { "id": "told", "text": "Who is told?", "answer": "several", "least": 1, "most": 2,
      "options": [
        { "id": "buyer", "label": "The buyer", "detail": "By email." },
        { "id": "shop", "label": "The shop", "detail": "In the morning." }
      ] },
    { "id": "from", "text": "From which address?", "answer": "words", "takes": "email",
      "suggestions": [{ "text": "help@example.com", "from": "The page's footer" }] },
    { "id": "mail", "text": "What does the mail say?", "answer": "words", "long": true,
      "optional": true, "draft": "Your refund is on its way." }
  ]
}"#;

/// The value of [`SET`] that stands at `field` of `QuestionAsked`, and at each
/// place that names the same thing.
fn stands(field: &str) -> Option<&'static str> {
    let of = field.strip_prefix("/question_set/")?;
    Some(match of.rsplit('/').next()? {
        "view" => "the-pages",
        "claim" => "a-claim",
        "context" => "a-context",
        "option" => "second",
        "id" if of.contains("/options/") => "second",
        "id" | "question" => "who",
        _ => return None,
    })
}

/// [`SET`] with `text` for its value `value`, as `flume needs` reads it.
fn read_with(value: &str, text: &str) -> Result<QuestionSet, String> {
    QuestionSet::read(&SET.replace(&json!(value).to_string(), &json!(text).to_string()))
}

/// The whole set.
pub fn whole_set() -> QuestionSet {
    QuestionSet::read(SET).expect("a set")
}

/// The whole set with `text` at `field`.
pub fn set_with(field: &str, text: &str) -> QuestionSet {
    let value = stands(field).expect("a field of the set");
    read_with(value, text).expect("a set")
}

/// The two that `flume needs` holds a set to before it asks it.
fn asked(value: &str, text: &str) -> Result<(), String> {
    let set = read_with(value, text)?;
    unsayable(&set, &Known::default()).map_or(Ok(()), Err)
}

/// The door of `field` of `event`, whose form is of the type `definition`.
/// None where a value past the form goes into the state as it is, for words
/// that their event cuts.
pub fn of(event: &str, field: &str, definition: &str) -> Option<Door> {
    let last = field
        .trim_end_matches("/*")
        .rsplit('/')
        .next()
        .unwrap_or_default();
    if event == "QuestionAsked" {
        if let Some(value) = stands(field) {
            return Some(match value {
                "the-pages" => Refuses(400, |view| asked("the-pages", view)),
                "a-claim" => Refuses(200, |claim| asked("a-claim", claim)),
                "a-context" => Refuses(200, |context| asked("a-context", context)),
                "second" => Refuses(64, |option| asked("second", option)),
                _ => Refuses(64, |part| asked("who", part)),
            });
        }
    }
    Some(match (event, field) {
        ("DecisionAnswered", "/answer_id") | ("TransitionApplied", "/transition") => {
            Refuses(PATH + 2, answer)
        }
        // A kind's own (kinds/weir, `doors::chart` and `doors::kind`).
        _ if definition == "stage" => Refuses(PATH, path),
        ("DecisionAnswered", "/answer") | ("TransitionApplied", "/counters/*/name") => {
            Refuses(200, configured)
        }
        ("TransitionApplied", "/regions" | "/counters" | "/returnable_states") => Counts(whole),
        // The host's configuration and its sources' roles.
        (_, "/pool" | "/account" | "/from_account" | "/to_account" | "/session_name") => {
            Refuses(200, configured)
        }
        ("PlaceStreamChanged" | "StreamPaused" | "StreamDrained" | "StreamResumed", "/stream") => {
            Refuses(200, configured)
        }
        ("StageStarted", "/label") => Fits(doors::label),
        ("StageStarted", "/setting_sources" | "/allowed_addressees") => Counts(first),
        ("StageStarted", "/allowed_addressees/*")
        | ("RoleWakeFailed", "/role")
        | ("WaitOverdue", "/answerer") => Refuses(200, role),
        // A caller, who only says who asked.
        (_, "/answered_by" | "/asked_by" | "/requested_by") => Fits(giver),
        // The merge queue.
        _ if last == "merge_queue_number"
            || last == "previous_merge_queue_number"
            || field.ends_with("conflicting_submissions/*/id") =>
        {
            Refuses(64, entry_id)
        }
        _ if last == "conflicting_submissions" && !field.ends_with('*') => Counts(entries),
        _ if field.ends_with("conflicting_submissions/*/branch") => Fits(branch),
        ("WaitStarted", "/blocked_branch/check") => Fits(check_name),
        // An agent and its program.
        ("AccountRead", "/session") => Refuses(200, session),
        ("AccountRead", "/windows") => Counts(windows),
        ("AccountRead", "/windows/*/name") | (_, "/usage_window" | "/window") => {
            Fits(doors::window)
        }
        ("ConversationProcessesRead", "/processes") | ("WaitStarted", "/agent_tasks") => {
            Counts(first)
        }
        ("StageEnded", "/undelivered_commits") => Counts(first),
        // The prompts that an agent names, and its computer's own name.
        ("AnswerReceived", "/typed/prompts") => Counts(whole),
        ("AnswerReceived", "/typed/host") => Fits(told),
        _ if field.ends_with("/missing_variables") || field.ends_with("/differing_variables") => {
            Counts(first)
        }
        _ if field.contains("_variables/*") || last == "actual_mode" => Fits(told),
        ("WaitStarted", "/agent_tasks/*/id") | ("SetupStepFinished", "/step") => Fits(told),
        (_, "/task_group/written_number") => Fits(doors::group_number),
        // The store of the claims, and the names that flume makes.
        ("WaitChanged", "/unanswered_claims/*") => Fits(doors::claim),
        ("NotesLaunchOwed", "/person") => Fits(doors::person),
        ("NotesLaunchOwed", "/name") | ("FixLaunched", "/fix_place_name") => Makes(MADE, made),
        _ => return None,
    })
}
