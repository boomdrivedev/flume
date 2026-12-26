//! Where a value of a tool, a kind or a setting comes in: one function for
//! each door, which makes what the door gives fit the forms of the events, or
//! says why it is not taken (core rule 50). A profile, the core and the host's
//! configuration call these where they read a value, so nothing past them
//! holds one that an event could not. The table of the events sends the values
//! that no form holds through the same functions.

use crate::limits::{
    Address, Branch, ChartPath, ClaimName, EntryId, List, Name, Priority, SessionId, Span,
};
use crate::{Contester, Kind, RoundRead, Seconds, UsageWindow, Windows};
use std::collections::{BTreeMap, BTreeSet};
use weir_engine::{Region, Statechart};

/// A name of the host's configuration: of a stream, a session, a pool or an
/// account.
pub fn configured(field: &str, name: &str) -> Result<String, String> {
    Name::asked(field, name).map(String::from)
}

/// The name of a label of the host's, as each start of it, its selectors and
/// the shares of its streams have it, so a share is found by a start's label.
pub fn label(name: &str) -> String {
    Name::told(name).to_string()
}

/// The address of a role, as a source of the host's declares it.
pub fn declared(field: &str, address: &str) -> Result<String, String> {
    Address::asked(field, address).map(|address| address.to_string())
}

/// The path of a stage, a region or a state of a kind.
pub fn chart_path(field: &str, path: &str) -> Result<String, String> {
    ChartPath::asked(field, path).map(|path| path.to_string())
}

/// A priority that a caller, a setting or a control gives.
pub fn priority(field: &str, priority: i64) -> Result<i64, String> {
    Priority::asked(field, priority.into()).map(Priority::get)
}

/// A span of time that a caller or a setting gives.
pub fn span(field: &str, seconds: Seconds) -> Result<Seconds, String> {
    Span::asked(field, seconds).map(Span::seconds)
}

/// Whether a place of the kind `kind` can be written: its name, its label and
/// its stages, the state's path of each among them. Or why not, naming the
/// field and the limit.
pub fn kind(kind: &Kind) -> Result<(), String> {
    let at = format!("kinds.{}", kind.name);
    configured(&format!("{at}, the kind's name,"), &kind.name)?;
    if let Some(label) = &kind.label {
        configured(&format!("{at}.label"), label)?;
    }
    let paths = kind.statechart.iter().flat_map(|of| of.stages.keys());
    let stages: Vec<&String> = kind
        .stages
        .iter()
        .map(|stage| &stage.name)
        .chain(paths)
        .collect();
    for stage in &stages {
        chart_path(&format!("{at}, the name of a stage,"), stage)?;
    }
    List::whole(&format!("{at}.stages"), stages).map(drop)
}

/// Whether a place that runs `chart` can be written: the path of each region
/// and each state, each counter and each answer of a decision, and how many
/// regions and counters there are. Or why not, naming the field and the limit.
pub fn chart(chart: &Statechart) -> Result<(), String> {
    let at = format!("kinds.{}", chart.name);
    let mut found = Found::default();
    regions(&at, "", &chart.regions, &mut found)?;
    // A state that is returned to is kept by its region, so there are no more
    // of them than regions.
    List::whole(&format!("{at}, its regions,"), found.regions)?;
    List::whole(
        &format!("{at}, its counters,"),
        found.counters.into_iter().collect(),
    )
    .map(drop)
}

/// What a chart holds of what an event lists.
#[derive(Default)]
struct Found {
    regions: Vec<String>,
    counters: BTreeSet<String>,
}

/// Adds each region of `of` under `above`, and each counter in it, to `found`.
fn regions(
    at: &str,
    above: &str,
    of: &BTreeMap<String, Region>,
    found: &mut Found,
) -> Result<(), String> {
    for (name, region) in of {
        let path = match above.is_empty() {
            true => name.clone(),
            false => format!("{above}.{name}"),
        };
        chart_path(&format!("{at}, the path of a region,"), &path)?;
        for (name, state) in &region.states {
            let state_path = format!("{path}.{name}");
            chart_path(&format!("{at}, the path of a state,"), &state_path)?;
            for answer in state.decision.iter().flat_map(|of| &of.answers) {
                configured(&format!("{at}, an answer of a decision,"), answer)?;
            }
            for counter in state.transitions.iter().filter_map(|of| of.bump.as_ref()) {
                configured(&format!("{at}, the name of a counter,"), counter)?;
                found.counters.insert(counter.clone());
            }
            regions(at, &state_path, &state.regions, found)?;
        }
        found.regions.push(path);
    }
    Ok(())
}

/// The entry of a merge queue that `call` names: its id whole, and its branch
/// as an event holds it.
pub fn entry(call: &str, id: &str, from: Option<&str>) -> Result<Contester, String> {
    let from = from.filter(|from| !from.is_empty());
    Ok(Contester {
        id: EntryId::id(call, id)?.to_string(),
        from: from.map_or(String::new(), |from| Branch::told(from).to_string()),
    })
}

/// The entries that `call` of a merge queue names, all of them. Or why they
/// count as not read.
pub fn entries(call: &str, entries: Vec<Contester>) -> Result<Vec<Contester>, String> {
    List::read(call, entries).map(List::into_vec)
}

/// The name of a usage window that an agent's program reports.
pub fn window(name: &str) -> String {
    Name::told(name).to_string()
}

/// The usage that an agent's program reported, each window by a name that an
/// event holds. One of more windows than an event holds, or from a session
/// that none holds, is dropped, and a later reading follows it.
pub fn usage(read: Windows) -> Windows {
    let Windows::Reported {
        taken_at,
        windows,
        session,
    } = read
    else {
        return read;
    };
    if session.as_ref().is_some_and(|id| session_id(id).is_err()) {
        return Windows::Unknown;
    }
    let windows = windows.into_iter().map(|of| UsageWindow {
        name: window(&of.name),
        ..of
    });
    match List::read("the program", windows.collect()) {
        Ok(windows) => Windows::Reported {
            taken_at,
            windows: windows.into_vec(),
            session,
        },
        Err(_) => Windows::Unknown,
    }
}

/// The id of a session that an agent's program names.
pub fn session_id(id: &str) -> Result<String, String> {
    SessionId::id("the program", id).map(|id| id.to_string())
}

/// The name of a claim that waits for an answer.
pub fn claim(name: &str) -> String {
    ClaimName::told(name).into()
}

/// A person's round as the store of the claims gave it, each claim by a name
/// that an event holds.
pub fn round(read: RoundRead) -> RoundRead {
    match read {
        RoundRead::Waiting { versions } => RoundRead::Waiting {
            versions: versions.iter().map(|name| claim(name)).collect(),
        },
        read => read,
    }
}

/// Who wrote notes, as the store of the claims names them.
pub fn person(name: &str) -> String {
    Name::told(name).to_string()
}

/// The number of a task group, as a change writes it.
pub fn group_number(number: &str) -> String {
    Name::told(number).to_string()
}

#[cfg(test)]
#[path = "tests/doors.rs"]
mod tests;
