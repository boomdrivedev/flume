//! The table of the homes, held to the types of a place's state and to the
//! document it strips.

use super::*;
use crate::round_trip::{filling_of, held};
use crate::{read_document, HeldDocument, HeldState};
use serde_json::json;
use std::collections::BTreeSet;

/// The fields of a place's state that hold other types' facts, or a list of
/// them, and are no fact of their own.
const HOLDING: [&str; 17] = [
    "HeldState.chart",
    "HeldState.ends",
    "HeldState.place",
    "HeldState.stages",
    "HeldState.start_holds",
    "HeldState.submission",
    "HeldState.take",
    "HeldState.trace",
    "HeldState.waits",
    "PlaceRecord.checkouts",
    "ChartHeld.answers",
    "ChartHeld.stages",
    "ChartHeld.state",
    "EndHeld.of",
    "StageHeld.end",
    "StageHeld.session",
    "StageHeld.start",
];

/// The fields whose own fields the document writes in their holder's place.
const SPREAD: [&str; 3] = ["Waiting.on", "BaseFix.ended", "UnsettledStart.unsettled"];

/// Each field of each type of `held.rs` that the table has facts of, as the
/// source declares it: a struct's, and a variant's after its enum's name.
fn fields_of_a_state(types: &BTreeSet<&str>) -> BTreeSet<String> {
    let mut fields = BTreeSet::new();
    let (mut of, mut variant) = (None::<String>, None::<String>);
    for line in include_str!("../held.rs").lines() {
        let word = |at: &str| {
            let rest = line.strip_prefix(at)?;
            let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_')?;
            Some((rest[..end].to_string(), rest[end..].trim_end().to_string()))
        };
        if let Some((name, rest)) = word("pub struct ").or_else(|| word("pub enum ")) {
            (of, variant) = ((rest == " {").then_some(name), None);
        } else if line == "}" {
            of = None;
        } else if line == "    }," {
            variant = None;
        } else if let Some(of) = &of {
            let named = match &variant {
                None => word("    pub ")
                    .filter(|(_, rest)| rest.starts_with(':'))
                    .map(|(field, _)| (of.clone(), field)),
                Some(variant) => word("        ")
                    .filter(|(_, rest)| rest.starts_with(':'))
                    .map(|(field, _)| (format!("{of}.{variant}"), field)),
            };
            if let Some((of, field)) = named {
                if types.contains(of.as_str()) {
                    fields.insert(format!("{of}.{field}"));
                }
            } else if let Some((name, rest)) = word("    ") {
                if rest == " {" {
                    variant = Some(name);
                }
            }
        }
    }
    fields
}

#[test]
fn each_fact_of_a_place_has_one_home() {
    // Each field of a place's state has one row, each row names a field but
    // the eight that no state holds yet, and each names what gives it, the
    // change that moves it and the test that reads it back.
    let named: BTreeSet<String> = HOMES.iter().map(Fact::name).collect();
    assert_eq!(named.len(), HOMES.len(), "a fact with two rows");
    let numbers: BTreeSet<u32> = HOMES.iter().map(|fact| fact.number).collect();
    assert_eq!(numbers.len(), HOMES.len(), "a number with two rows");

    let types: BTreeSet<&str> = HOMES.iter().map(|fact| fact.of).collect();
    let mut fields = fields_of_a_state(&types);
    for holding in HOLDING {
        assert!(fields.remove(holding), "{holding} is no field");
    }
    let to_come: BTreeSet<String> = HOMES
        .iter()
        .filter(|fact| fact.moved == Moved::ToCome)
        .map(Fact::name)
        .collect();
    assert_eq!(to_come.len(), 8, "{to_come:?}");
    let of_today: BTreeSet<String> = named.difference(&to_come).cloned().collect();
    assert_eq!(of_today.len(), 317);
    let rowless: Vec<_> = fields.difference(&of_today).collect();
    let fieldless: Vec<_> = of_today.difference(&fields).collect();
    assert!(
        rowless.is_empty() && fieldless.is_empty(),
        "fields with no row: {rowless:?}; rows with no field: {fieldless:?}"
    );
    assert!(
        to_come.is_disjoint(&fields),
        "a state holds one of {to_come:?}"
    );

    for fact in HOMES {
        let name = fact.name();
        assert!(!fact.given_by.is_empty(), "{name} names no source");
        assert!(!fact.test.is_empty(), "{name} names no test");
        let whole = matches!(fact.moved, Moved::Whole | Moved::Names);
        let state = name == "EndOf.Stage.state";
        assert_eq!(
            fact.moved_by.is_empty(),
            whole || state,
            "{name} and the change that moves it"
        );
    }
}

/// `into` with each field of `more` set, the fields of an object each in
/// turn.
fn set(into: &mut Value, more: Value) {
    match (into, more) {
        (Value::Object(fields), Value::Object(more)) => {
            for (name, value) in more {
                set(fields.entry(name).or_insert(Value::Null), value);
            }
        }
        (into, more) => *into = more,
    }
}

/// A place whose every field is set and which has an end of each kind, in
/// each phase that holds a fact.
fn every_field_set() -> Vec<HeldState> {
    let mut state = serde_json::to_value(held()).expect("a state writes as JSON");
    let identity = state["stages"][0]["start"]["identity"].clone();
    let declared = state["place"]["kind"]["stages"][0].clone();
    let kind_from = state["place"]["kind_from"].clone();
    let conversation = json!({"from": 1, "cause": "lost", "carried": false, "why": "it is gone"});
    let conflict = json!({"conflict": {"files": ["a.rs"], "words": "a.rs conflicts"}});
    set(
        &mut state["place"],
        json!({
            "params": "[x]",
            "claims_origin": "boom:round",
            "token": "7e3c",
            "fixes_as": {"identity": kind_from["identity"], "from": kind_from},
            "fix_of": {"place": "/r/places/train--a", "number": 1, "cause": {"failed": {"submission": "7"}}},
            "notes_of": {"place": "/r/places/plan--a", "origin": "boom", "entry": 7, "notes": 2, "stem": "a"},
            "checkouts": [{
                "repository": "/r", "address": "acme/acme", "folder": "r", "base": "main",
                "binding": {}, "revision": "c1", "base_from": "origin", "moved_at": 9,
                "unmoved": {"at": 10, "tip": "c2", "reason": "would be overwritten"},
            }],
        }),
    );
    set(
        &mut state["stages"][0],
        json!({
            "round": {"began": 3, "since": 4, "waiting": ["a-claim"], "unread": "no answer", "taken": 41},
            "session": {
                "stage": "stages.test", "entry": 1, "n": 1, "file": "a.md", "declared": declared,
                "command": ["sh", "a.sh"],
            },
            "room": {
                "live": [{"pid": 7, "started": 3}], "live_unread": "no list", "left": identity,
                "carry": {"cause": "lost", "why": "it is gone", "resumed_by": "caller"},
            },
            "end": {
                "ran": {"exit": 3, "output": "/s/out.txt"}, "left_in_pane": true, "open_until": 60,
                "closed": {"at": 61, "by": "time"}, "no_round_on": "nothing was proposed",
            },
            "start": {
                "command": true, "stream": "work", "answered": 1, "handing": 12, "span": "a1b2",
                "hibernated": {"since": 13, "why": "idle", "account": "work-2"},
                "resumes": [{"at": 14, "by": "caller", "identity": identity, "words": "go on",
                    "conversation": conversation}],
                "asking_since": 15, "waiting_read": {"since": 16, "at": 17}, "unread_since": 18,
                "own_work_since": 19, "named": true, "unanswered": "no answer",
                "observed": {"observation": {"is": "coming_up"}, "at": 20}, "outlives_since": 21,
                "ended_quiet_at": 22,
            },
        }),
    );
    set(
        &mut state["submission"],
        json!({
            "landing_refused": true,
            "earlier": [{"submit": 1, "id": "3", "replaced": true, "verdict": "withdrawn"}],
        }),
    );
    for moved in state["moves"].as_array_mut().expect("the moves") {
        set(moved, json!({"window": "week", "until": 900}));
    }
    set(
        &mut state["waiting"],
        json!({"open_until": 60, "closed": {"at": 61, "by": "time"}}),
    );
    let claim = json!({"at": 30, "until": 40, "by": "operator"});
    let answer = json!({"words": "the second", "act": "retry", "at": 31});
    let ends = state["ends"].as_array_mut().expect("the ends");
    set(
        &mut ends[0],
        json!({"answered": 1, "claim": claim, "answer": answer}),
    );
    for end in [
        json!({"of": "stage", "stage": "code", "start": 2, "state": "stuck", "quiet_from": 100, "end": {}}),
        json!({"of": "submission", "submit": 1, "verdict": "withdrawn", "earlier": true}),
        json!({"of": "take", "take": 1, "verdict": conflict}),
        json!({"of": "unread", "stage": "code", "start": 2, "since": 5, "unread": ["the first"]}),
        json!({"of": "own_work", "stage": "code", "start": 2, "since": 5, "tasks": [{"id": "t1"}]}),
        json!({"of": "outlives", "stage": "code", "start": 2, "since": 5}),
        json!({"of": "branch_held", "branch": "main", "check": "root:format", "file": "a.rs", "since": 5}),
        json!({"of": "over", "over": {"landed": {"commit": "c9"}}, "words": "no need of it"}),
        json!({"of": "nothing", "words": "nothing to submit", "head": "c3"}),
    ] {
        let mut end = end;
        set(&mut end, json!({"read_at": 150}));
        ends.push(end);
    }
    set(
        &mut state,
        json!({
            "trace": {"trace": "0af7", "span": "b7ad", "from": 4, "ended": 90},
            "waits": [{"span": "c1d2", "on": "caller", "move": "answer", "stage": "code", "since": 6,
                "stalled": true}],
            "forecast": {"at": 7, "forecast": {"clear": {"head": "c3", "onto": "m2"}}},
            "fixes": [{"number": 1, "name": "a-1", "place": "/r/places/fix--a-1",
                "cause": {"forecast": {"head": "c3", "onto": "m2"}}, "launched": 8, "onto": "m2",
                "ended": "live"}],
            "contested": {"cause": {"failed": {"submission": "7"}}, "queue": "main",
                "with": [{"id": "8", "from": "bolt/x"}], "onto": "m2", "files": ["a.rs"],
                "words": "a.rs conflicts", "since": 9},
            "chart": {
                "state": {"regions": {"stages": "test"}, "entered_at": {"stages": 3},
                    "counters": {"tries": 1}, "applied": ["stages#1"],
                    "set_aside": {"stages.test#1": {"run": "sent-back"}}},
                "template": "[kinds.stage]", "words": "the second fails", "over": true,
                "answers": [{"id": "stages#1", "region": "stages", "answer": "retry",
                    "by": "operator", "at": 5}],
                "stages": {"stages.test": {"entry": 2, "send_backs": 1}},
                "decisions": [{"region": "stages", "state": "stopped", "kind": "stalled",
                    "answers": ["retry"], "shows": ["what failed"], "since": 6}],
            },
            "done_moves": [{"id": "m1", "taken": false, "words": "it is over"}],
            "done_controls": [{"id": "c1", "words": "done"}],
            "take": {"takes": 2, "asking": true, "revision": "d0", "asked": 5, "id": "9",
                "request": "57", "before": "4", "verdict": conflict, "held": "a person must allow it",
                "follows": true, "fix_waits": true, "failed_at": "c3", "cut_off": true},
            "start_holds": [{"identity": identity, "secret": "s3cret", "scope": "a.scope",
                "unscoped": "no scope", "ended_at": 95}],
        }),
    );
    let over = json!({"landed": {"commit": "c9"}});
    [
        state["phase"].clone(),
        json!({"making": {"by": "4242"}}),
        json!({"gone": {"over": over, "at": 91}}),
        json!({"tidied": {"over": over, "at": 92, "pending_for": ["operator"]}}),
    ]
    .into_iter()
    .map(|phase| {
        let mut state = state.clone();
        if phase.get("making").is_some() {
            let ends = state["ends"].as_array_mut().expect("the ends");
            ends.retain(|end| end["of"] != "over");
        }
        state["phase"] = phase;
        serde_json::from_value(state).expect("a place whose every field is set")
    })
    .collect()
}

/// Whether one of `fields` holds `fact`, whole or, where a part of it moved,
/// that part.
fn holds(fact: &Fact, fields: &Map<String, Value>) -> bool {
    match (fields.get(fact.key()), fact.moved) {
        (Some(value), Moved::Part(path)) => path
            .iter()
            .try_fold(value, |at, name| at.get(*name))
            .is_some(),
        (value, _) => value.is_some(),
    }
}

#[test]
fn the_document_holds_no_fact_that_moved() {
    // The document of a place whose every field is set holds each fact that
    // lives in it as the state does, none that moved but the names by which
    // a read finds the store's rows, and its fill gives the state again.
    let mut never_set: BTreeSet<String> = HOMES
        .iter()
        .filter(|fact| fact.moved != Moved::ToCome && !SPREAD.contains(&fact.name().as_str()))
        .map(Fact::name)
        .collect();
    let mut names = BTreeSet::new();
    for state in every_field_set() {
        let mut whole = serde_json::to_value(&state).expect("a state writes as JSON");
        let document = HeldDocument::of(&state);
        let mut kept = serde_json::to_value(&document).expect("a document writes as JSON");
        for fact in HOMES {
            let name = fact.name();
            let before = holders(&mut whole, fact.of);
            let after = holders(&mut kept, fact.of);
            assert_eq!(before.len(), after.len(), "the values that hold {name}");
            for (before, after) in before.iter().zip(&after) {
                if !holds(fact, before) {
                    continue;
                }
                never_set.remove(&name);
                let of_a_run = crate::held::ends_a_run(before);
                match fact.moved {
                    Moved::Whole | Moved::Part(_) => {
                        assert!(!holds(fact, after), "the document holds {name}");
                    }
                    Moved::OfARun => assert_eq!(holds(fact, after), !of_a_run, "{name}"),
                    Moved::Names => {
                        names.insert(name.clone());
                        assert_eq!(before.get(fact.key()), after.get(fact.key()), "{name}");
                    }
                    Moved::No => assert!(holds(fact, after), "the document lacks {name}"),
                    Moved::ToCome => panic!("a state holds {name}"),
                }
            }
        }
        let read = read_document(kept).expect("the document reads");
        assert_eq!(read, document);
        assert_eq!(read.joined(&filling_of(&state)), Ok(state));
    }
    assert!(never_set.is_empty(), "no state sets {never_set:?}");
    assert_eq!(
        names.iter().map(String::as_str).collect::<Vec<_>>(),
        [
            "EndOf.Stage.stage",
            "EndOf.Stage.start",
            "StartHeld.n",
            "TraceHeld.trace"
        ]
    );
}
