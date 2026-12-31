//! The table of the homes, held to the types of a place's state.

use super::*;
use std::collections::BTreeSet;

/// The fields of a place's state that hold other types' facts, or a list of
/// them, and are no fact of their own; and what callers asked in the change
/// that is being decided, which no state that is read holds.
const HOLDING: [&str; 22] = [
    "HeldState.amendments",
    "HeldState.asks",
    "HeldState.chart",
    "HeldState.closed",
    "HeldState.ends",
    "HeldState.place",
    "HeldState.stages",
    "HeldState.start_holds",
    "HeldState.submission",
    "HeldState.take",
    "HeldState.trace",
    "HeldState.waits",
    "PlaceRecord.checkouts",
    "AmendmentHeld.receipts",
    "ChartHeld.answers",
    "ChartHeld.stages",
    "ChartHeld.state",
    "EndHeld.of",
    "StageHeld.end",
    "StageHeld.session",
    "StageHeld.start",
    "SubmissionHeld.unanswered",
];

/// The facts that events say and no state holds.
const TO_COME: [&str; 8] = [
    "HeldState.named_work",
    "NamedWork.work",
    "NamedWork.question",
    "NamedWork.since",
    "NamedWork.unread",
    "NamedWork.end",
    "NamedWork.answer",
    "StageHeld.stopped_by",
];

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
    // the eight that no state holds, and each names what gives it and the
    // change that moves it.
    let named: BTreeSet<String> = HOMES.iter().map(Fact::name).collect();
    assert_eq!(named.len(), HOMES.len(), "a fact with two rows");
    let numbers: BTreeSet<u32> = HOMES.iter().map(|fact| fact.number).collect();
    assert_eq!(numbers.len(), HOMES.len(), "a number with two rows");

    let types: BTreeSet<&str> = HOMES.iter().map(|fact| fact.of).collect();
    let mut fields = fields_of_a_state(&types);
    for holding in HOLDING {
        assert!(fields.remove(holding), "{holding} is no field");
    }
    let to_come: BTreeSet<String> = TO_COME.map(String::from).into();
    let of_today: BTreeSet<String> = named.difference(&to_come).cloned().collect();
    assert_eq!(of_today.len(), 352);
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
    }
}
