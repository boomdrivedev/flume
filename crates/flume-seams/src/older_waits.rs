//! The waits on its caller that an older flume wrote in a place's record, read
//! as this flume writes them: with their own words, and since when
//! (each-wait-names-whom-or-what-it-waits-on). One at what the place has not
//! come to would be lost, since the place would run past it, so its record is
//! refused by a sentence that says what to do.

use crate::{HeldState, Seconds};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{json, Value};

/// The key of these waits in an older record. It is read here alone.
pub const OLDER_WAITS: &str = "holds";

/// What an older record says of a stage, and of the place, that waits so. It
/// is read here alone.
pub const OLDER_WAITING: &str = "on_hold";

/// The words of a wait that was written with none.
const NO_WORDS: &str = "an older flume had it wait for its caller, with no words";

impl Serialize for HeldState {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        // The derived one, which `remote` makes the type's own.
        HeldState::serialize(self, to)
    }
}

impl<'de> Deserialize<'de> for HeldState {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<HeldState, D::Error> {
        let mut record = Value::deserialize(from)?;
        read_waits(&mut record).map_err(serde::de::Error::custom)?;
        HeldState::deserialize(record).map_err(serde::de::Error::custom)
    }
}

/// A wait as an older flume wrote it.
#[derive(Deserialize)]
struct OlderWait {
    #[serde(flatten)]
    on: WaitsAt,
    words: Option<String>,
    since: Seconds,
    /// When its bound passed, after which nothing waited on it.
    lapsed: Option<Seconds>,
}

#[derive(Deserialize)]
#[serde(tag = "on", rename_all = "snake_case")]
enum WaitsAt {
    Stage { stage: String },
    Submission,
    Waiting,
}

impl OlderWait {
    fn words(&self) -> &str {
        self.words.as_deref().unwrap_or(NO_WORDS)
    }
}

/// Makes each older wait of the place's `record` the wait that it is now. Or
/// says what to do before the place can be taken.
fn read_waits(record: &mut Value) -> Result<(), String> {
    let waits = record.get_mut(OLDER_WAITS).map(Value::take);
    let waits: Vec<OlderWait> = match waits {
        None | Some(Value::Null) => vec![],
        Some(waits) => serde_json::from_value(waits)
            .map_err(|why| format!("the place's waits on its caller do not read: {why}"))?,
    };
    let any = stages(record).iter().any(waits_so);
    if waits.is_empty() && !any {
        return Ok(());
    }
    let place = record["place"]["id"].as_str().unwrap_or("?").to_string();
    // Nothing waits in a place whose work is over.
    if !open(&record["phase"]) {
        for stage in stages_mut(record)
            .iter_mut()
            .filter(|stage| waits_so(stage))
        {
            stage["state"] = json!("not_reached");
        }
        return Ok(());
    }
    if record["waiting"]["why"] == OLDER_WAITING {
        record["waiting"] = Value::Null;
    }
    waiting_stages(record, &waits, &place)?;
    for wait in &waits {
        match &wait.on {
            WaitsAt::Stage { .. } => {}
            WaitsAt::Submission => waiting_submission(record, wait, &place)?,
            WaitsAt::Waiting if wait.lapsed.is_some() => {}
            WaitsAt::Waiting => waiting_move(record, wait),
        }
    }
    Ok(())
}

/// Each stage that waits so waits on its caller, and the place waits on the
/// first, with the words of its wait and since when it was written.
fn waiting_stages(record: &mut Value, waits: &[OlderWait], place: &str) -> Result<(), String> {
    let of_stage =
        |stage: &Value, named: &str| stage["name"] == named || stage["session"]["stage"] == named;
    for wait in waits {
        let WaitsAt::Stage { stage: named } = &wait.on else {
            continue;
        };
        let mut its = stages(record).iter().filter(|stage| of_stage(stage, named));
        let past = |stage: &Value| {
            waits_so(stage) || stage["state"] == "delivered" || stage["state"] == "finished"
        };
        let first = its.next();
        if !first.is_some_and(past) || !its.all(past) {
            return Err(format!(
                "the stage {named} of the place {place} is to wait for its caller, and the place has not come to it, so nothing could keep that wait: take the place once {named} waits, or drop it"
            ));
        }
    }
    let mut waiting: Option<(String, String, Value)> = None;
    for stage in stages_mut(record)
        .iter_mut()
        .filter(|stage| waits_so(stage))
    {
        let name = stage["name"].as_str().unwrap_or_default().to_string();
        let wait = waits.iter().find(
            |wait| matches!(&wait.on, WaitsAt::Stage { stage: named } if of_stage(stage, named)),
        );
        let words = wait.map_or(NO_WORDS, OlderWait::words).to_string();
        let since = wait.map_or(stage["since"].clone(), |wait| json!(wait.since));
        stage["state"] = json!("waiting_on_caller");
        match &waiting {
            None => waiting = Some((name, words, since)),
            Some((_, first, _)) if *first == words => {}
            // The place waits on one move at a time.
            Some((first, ..)) => {
                return Err(format!(
                    "the stages {first} and {name} of the place {place} each wait for its caller with words of their own, and it waits on one move at a time: start one of them with a retry that names it, then take the place"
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

/// A submission that is due and waits so is not made: it waits on its caller.
/// The move is read from it as the place is written.
fn waiting_submission(record: &mut Value, wait: &OlderWait, place: &str) -> Result<(), String> {
    let submission = &mut record["submission"];
    // One that waits on its caller already is made by nobody else.
    if submission["waiting"].is_string() {
        add_words(&mut submission["waiting"], wait.words());
        record["waiting"] = Value::Null;
        return Ok(());
    }
    if submission["due"] != true {
        return Err(format!(
            "the submission of the place {place} is to wait for its caller, and it is not due yet, so nothing could keep that wait: take the place once its last stage delivered, or drop it"
        ));
    }
    submission["due"] = json!(false);
    submission["waiting"] = json!(wait.words());
    submission["waiting_since"] = json!(wait.since);
    Ok(())
}

/// The words on a move that the place waits on already go after the move's.
fn waiting_move(record: &mut Value, wait: &OlderWait) {
    if record["submission"]["waiting"].is_string() {
        add_words(&mut record["submission"]["waiting"], wait.words());
        // The place reads the move from its submission again, with them.
        record["waiting"] = Value::Null;
    } else if record["waiting"].is_object() {
        add_words(&mut record["waiting"]["words"], wait.words());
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

fn waits_so(stage: &Value) -> bool {
    stage["state"] == OLDER_WAITING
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
