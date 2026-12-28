//! The holds that an older flume kept in a place's record, read as the waits
//! that they are now. Work has no hold: what a hold kept back waits on the
//! place's caller, with the hold's own words as what it waits for
//! (each-wait-names-whom-or-what-it-waits-on). A hold that nothing waits
//! under yet would be lost, since the place would run past it, so its record
//! is refused by a sentence that says what to do.

use crate::{HeldState, Seconds};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{json, Value};

/// The words of a hold that was put with none.
const NO_WORDS: &str = "an older flume held it back, with no words";

impl Serialize for HeldState {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        // The derived one, which `remote` makes the type's own.
        HeldState::serialize(self, to)
    }
}

impl<'de> Deserialize<'de> for HeldState {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<HeldState, D::Error> {
        let mut record = Value::deserialize(from)?;
        holds_to_waits(&mut record).map_err(serde::de::Error::custom)?;
        HeldState::deserialize(record).map_err(serde::de::Error::custom)
    }
}

/// A hold as an older flume wrote it.
#[derive(Deserialize)]
struct Hold {
    #[serde(flatten)]
    on: HoldOn,
    words: Option<String>,
    since: Seconds,
    /// When its bound passed, after which it held nothing.
    lapsed: Option<Seconds>,
}

#[derive(Deserialize)]
#[serde(tag = "on", rename_all = "snake_case")]
enum HoldOn {
    Stage { stage: String },
    Submission,
    Waiting,
}

impl Hold {
    fn words(&self) -> &str {
        self.words.as_deref().unwrap_or(NO_WORDS)
    }
}

/// Makes each hold of the place's `record` the wait that it is now. Or says
/// what to do before the place can be taken.
fn holds_to_waits(record: &mut Value) -> Result<(), String> {
    let holds = record.get_mut("holds").map(Value::take);
    let holds: Vec<Hold> = match holds {
        None | Some(Value::Null) => vec![],
        Some(holds) => serde_json::from_value(holds)
            .map_err(|why| format!("the place's holds do not read: {why}"))?,
    };
    let held_back = stages(record).iter().any(on_hold);
    if holds.is_empty() && !held_back {
        return Ok(());
    }
    let place = record["place"]["id"].as_str().unwrap_or("?").to_string();
    // Nothing waits in a place whose work is over.
    if !open(&record["phase"]) {
        for stage in stages_mut(record).iter_mut().filter(|stage| on_hold(stage)) {
            stage["state"] = json!("not_reached");
        }
        return Ok(());
    }
    if record["waiting"]["why"] == "on_hold" {
        record["waiting"] = Value::Null;
    }
    held_stages(record, &holds, &place)?;
    for hold in &holds {
        match &hold.on {
            HoldOn::Stage { .. } => {}
            HoldOn::Submission => held_submission(record, hold, &place)?,
            HoldOn::Waiting if hold.lapsed.is_some() => {}
            HoldOn::Waiting => held_move(record, hold),
        }
    }
    Ok(())
}

/// Each stage on hold waits on its caller, and the place waits on the first,
/// with its hold's words and since the hold was put.
fn held_stages(record: &mut Value, holds: &[Hold], place: &str) -> Result<(), String> {
    let of_stage =
        |stage: &Value, named: &str| stage["name"] == named || stage["session"]["stage"] == named;
    for hold in holds {
        let HoldOn::Stage { stage: named } = &hold.on else {
            continue;
        };
        let mut its = stages(record).iter().filter(|stage| of_stage(stage, named));
        let past = |stage: &Value| {
            on_hold(stage) || stage["state"] == "delivered" || stage["state"] == "finished"
        };
        let first = its.next();
        if !first.is_some_and(past) || !its.all(past) {
            return Err(format!(
                "the place {place} holds back its stage {named}, which it has not come to, so nothing could keep the hold: take the place once {named} waits on hold, or drop it"
            ));
        }
    }
    let mut waiting: Option<(String, String, Value)> = None;
    for stage in stages_mut(record).iter_mut().filter(|stage| on_hold(stage)) {
        let name = stage["name"].as_str().unwrap_or_default().to_string();
        let hold = holds.iter().find(
            |hold| matches!(&hold.on, HoldOn::Stage { stage: named } if of_stage(stage, named)),
        );
        let words = hold.map_or(NO_WORDS, Hold::words).to_string();
        let since = hold.map_or(stage["since"].clone(), |hold| json!(hold.since));
        stage["state"] = json!("waiting_on_caller");
        match &waiting {
            None => waiting = Some((name, words, since)),
            Some((_, first, _)) if *first == words => {}
            // The place waits on one move at a time.
            Some((first, ..)) => {
                return Err(format!(
                    "the place {place} holds back its stages {first} and {name}, each with words of its own, and it waits on one move at a time: start one of them with a retry that names it, then take the place"
                ))
            }
        }
    }
    if let Some((stage, words, since)) = waiting {
        record["waiting"] = json!({
            "act": "retry",
            "stage": stage,
            "why": "kind_waits",
            "since": since,
            "words": words,
            "stalled": false,
        });
    }
    Ok(())
}

/// A submission that is due and held is not made: it waits on its caller. The
/// move is read from it as the place is written.
fn held_submission(record: &mut Value, hold: &Hold, place: &str) -> Result<(), String> {
    let submission = &mut record["submission"];
    // One that waits on its caller already is made by nobody else.
    if submission["waiting"].is_string() {
        add_words(&mut submission["waiting"], hold.words());
        record["waiting"] = Value::Null;
        return Ok(());
    }
    if submission["due"] != true {
        return Err(format!(
            "the place {place} holds back its submission, which is not due yet, so nothing could keep the hold: take the place once its last stage delivered, or drop it"
        ));
    }
    submission["due"] = json!(false);
    submission["waiting"] = json!(hold.words());
    submission["waiting_since"] = json!(hold.since);
    Ok(())
}

/// The words on a move that the place waits on already go after the move's.
fn held_move(record: &mut Value, hold: &Hold) {
    if record["submission"]["waiting"].is_string() {
        add_words(&mut record["submission"]["waiting"], hold.words());
        // The place reads the move from its submission again, with them.
        record["waiting"] = Value::Null;
    } else if record["waiting"].is_object() {
        add_words(&mut record["waiting"]["words"], hold.words());
    }
}

fn add_words(to: &mut Value, words: &str) {
    *to = match to.as_str() {
        Some(said) => json!(format!("{said}\n{words}")),
        None => json!(words),
    };
}

/// Whether the place's work is not over yet, by its record's `phase`.
fn open(phase: &Value) -> bool {
    phase == "live" || phase.get("making").is_some()
}

fn on_hold(stage: &Value) -> bool {
    stage["state"] == "on_hold"
}

fn stages(record: &Value) -> &[Value] {
    record["stages"].as_array().map_or(&[], Vec::as_slice)
}

fn stages_mut(record: &mut Value) -> &mut [Value] {
    match record.get_mut("stages").and_then(Value::as_array_mut) {
        Some(stages) => stages,
        None => &mut [],
    }
}
