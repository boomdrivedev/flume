//! The core's answer printed for a person: every fact the JSON holds that
//! a person reads, in lines, and nothing the answer does not hold
//! (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
//! A word of the answer's own, a state or a layer, is printed as the JSON
//! spells it.

use flume_core::amendments::AmendmentStatus;
use flume_core::{
    group_name, percentage, to_role, AgentStatus, Answer, AnswerTake, CallerWait, ChartStatus,
    ContextSourceStatus, CopiesStatus, DriveNotesStatus, Found, HoldingStart, HostStatus,
    LastReadStatus, LaunchOrEnd, Listed, MessageKind, MessageState, MessageWaits,
    MessageWaitsUntil, OwnStatus, OwnTaskStatus, PlaceStatus, PoolStatus, Queued, ReadingStatus,
    RelayEnded, RepositoryStatus, Reserves, SessionAnswer, SessionWait, SourceStatus, StageStatus,
    StageWait, StandingFound, StandingStatus, StartGiven, StreamControls, StreamOpened,
    StreamStatus, TakeState, Tidied, TitleFrom, UnreadPlace, WaitingPlace, WindowOutcome, Woke,
    SECRETS_HIDDEN,
};
use flume_seams::{
    AccountFrom, Act, AgentState, Amendment, AmendmentBy, AnswerHeld, BaseFrom, BindingHeld,
    CarryCause, ClosedBy, ConfigLayer, ConfigValue, Contester, ControlMark, Conversation, EndOf,
    EndedFacts, FixEnded, Forecast, Given, Held, HeldFrom, HostConfiguration, HostWatch, IntentKey,
    Kept, KindFrom, LabelHeld, Layer, LeftOut, LiveProcess, LocalFault, LocalLayer, Made, Memories,
    MemoriesWay, MergeRequestFacts, Named, NamedBy, NamedSession, Observation, PartHeld, Phase,
    PlaceRead, PoolFrom, PriorityFrom, PriorityHeld, ProfileHeld, PromptKind, Ran, Readiness,
    Reading, RecipientsFrom, Seconds, SelectorMatch, Servers, SessionFrom, SessionHeld, StopKind,
    StreamAnswerer, StreamFrom, StreamHeld, SubmissionRead, SubmissionState, TextFrom,
    UncarriedStart, UnsettledStart, WaitingOn, Waits, Why, LAUNCH_SOURCE, OWN_SOURCE, REPO_SOURCE,
};
use serde_json::{json, Value};

/// The end of a place as a person reads it: its outcome, the commit that
/// landed, the head of the branch that flume keeps, and why it ended.
fn end_words(end: &EndedFacts) -> String {
    let commit = end
        .commit
        .as_deref()
        .map_or("no commit".to_string(), |commit| format!("commit {commit}"));
    let head = end
        .head
        .as_deref()
        .map_or(String::new(), |head| format!(", its branch kept at {head}"));
    let reason = end
        .reason
        .as_deref()
        .map_or(String::new(), |reason| format!(": {reason}"));
    format!("{}, {commit}{head}{reason}", end.outcome)
}

/// The id of a launch as it follows what is said of its place.
fn of_launch(id: Option<&str>) -> String {
    id.map_or(String::new(), |id| format!(" (launch {id})"))
}

/// The answer as a person reads it, on lines of any width.
pub fn person(answer: &Answer) -> String {
    person_in(answer, None)
}

/// The answer as a person reads it on a terminal `width` characters wide,
/// or on lines of any width where there is none.
pub(crate) fn person_in(answer: &Answer, width: Option<usize>) -> String {
    let mut lines = vec![];
    match answer {
        Answer::Status {
            places,
            host,
            repositories,
        } => {
            // Before all else, so whoever wrote the file sees it at once.
            if let Some(left_out) = &host.configuration.left_out {
                lines.extend(left_out_lines(left_out));
            }
            if places.is_empty() {
                lines.push("no place stands on this host".to_string());
            }
            for place in places {
                lines.extend(place_lines(place));
            }
            lines.extend(host_lines(host));
            for repository in repositories {
                lines.extend(repository_lines(repository));
            }
        }
        Answer::Launched { place } => {
            lines.push(format!("launched {}", place.place));
            lines.extend(place_lines(place));
        }
        Answer::AlreadyLaunched {
            launch_id,
            place,
            drive,
            launch,
            end,
            status,
            mismatched_fields,
            brief_compared,
        } => {
            lines.push(format!(
                "the launch {launch_id} started already, at {}, as the place {place} of the \
                 drive {drive}; nothing was started",
                launch.launched_at
            ));
            lines.push(format!(
                "  {} {} from {}",
                launch.kind, launch.name, launch.base
            ));
            if let Some(end) = end {
                lines.push(format!("  ended {}", end_words(end)));
            }
            if !mismatched_fields.is_empty() {
                lines.push(format!(
                    "  this ask differs from it in: {}",
                    mismatched_fields.join(", ")
                ));
            }
            if !brief_compared {
                lines.push("  the briefs were not compared".to_string());
            }
            if let Some(status) = status {
                lines.extend(place_lines(status));
            }
        }
        Answer::Intent {
            place,
            name,
            words,
            claims,
            claims_unread,
        } => {
            match words {
                Some(words) => {
                    let from = text_from_words(words.from, words.version.as_deref());
                    lines.push(format!(
                        "the intent {name}, which {place} serves, its words {from}:"
                    ));
                    lines.push(words.text.clone());
                }
                None => lines.push(format!(
                    "the intent {name}, which {place} serves; nobody gave its words"
                )),
            }
            match (claims_unread, claims.is_empty()) {
                (Some(why), _) => lines.push(format!(
                    "the claims accepted under it cannot be given: {why}"
                )),
                (None, true) => lines.push("no claim is accepted under it".to_string()),
                (None, false) => {
                    lines.push("the claims accepted under it:".to_string());
                    lines.extend(claims.iter().map(|claim| format!("  {claim}")));
                }
            }
        }
        Answer::Prompt {
            place,
            stage,
            text,
            standing,
        } => {
            if let Some(standing) = standing {
                lines.push(format!(
                    "the standing prompt {place}'s {stage} would start with:"
                ));
                lines.push(standing.clone());
            }
            lines.push(format!("the prompt {place}'s {stage} would be sent:"));
            lines.push(text.clone());
        }
        Answer::Given(given) => lines.extend(start_given_lines(given)),
        Answer::Acted {
            act,
            place,
            status,
            tidy,
            key,
            left,
        } => {
            // Who drops sees first what the drop takes back of the claim store.
            let taken = tidy.iter().flat_map(|tidy| &tidy.taken_back);
            lines.extend(taken.map(taken_back_words));
            lines.push(format!("{} {place}", word(json!(act))));
            if let Some(key) = key {
                lines.push(format!("  recorded as {key}, for its agent's address"));
            }
            if let Some(left) = left {
                lines.push(session_left_line(left, place));
            }
            if let Some(status) = status {
                lines.extend(place_lines(status));
            }
            if let Some(tidy) = tidy {
                lines.extend(tidy_lines(tidy));
            }
        }
        Answer::Settled { places, tidy } => {
            if places.is_empty() {
                lines.push("settled no place".to_string());
            }
            for place in places {
                lines.push(format!("settled {place}"));
            }
            lines.extend(tidy_lines(tidy));
        }
        Answer::Tidied { tidy } => {
            lines.extend(tidy_lines(tidy));
            if lines.is_empty() {
                lines.push("nothing to tidy".to_string());
            }
        }
        Answer::StopCheck { words } => lines.push(match words {
            Some(words) => words.clone(),
            None => "the agent may go quiet".to_string(),
        }),
        Answer::Refused { refusal } => lines.push(format!("refused: {}", refusal.reason)),
        Answer::Relayed {
            place,
            agent,
            ended,
        } => lines.push(match ended {
            RelayEnded::Caller => {
                format!("relayed {place}'s agent {agent} until its caller closed it")
            }
            RelayEnded::Gone => format!("relayed {place}'s agent {agent} until its terminal went"),
        }),
        Answer::Waited {
            place,
            recipient,
            end,
            delivered,
            left_owed,
        } => lines.push(match end {
            None => format!("still waiting on {place} as {recipient}"),
            Some(end) => {
                let confirmed = end
                    .confirmed
                    .iter()
                    .any(|confirmed| confirmed.recipient == *recipient);
                let how = match (*delivered, confirmed) {
                    (true, true) => "handed over and confirmed by this wait".to_string(),
                    (true, false) if !left_owed.is_empty() => format!(
                        "handed over by this wait and left owed, since a delivery owed to \
                         {recipient} before it was not given; pending until {recipient} confirms it{}",
                        confirm_words(end, recipient)
                    ),
                    (true, false) => format!(
                        "handed over by this wait; pending until {recipient} confirms it{}",
                        confirm_words(end, recipient)
                    ),
                    (false, _) => "read; confirmed before".to_string(),
                };
                format!(
                    "{place} {} for {recipient}: {how}",
                    flume_core::what_ended(&end.end.of)
                )
            }
        }),
        Answer::Inbox {
            recipient,
            ends,
            waiting,
            messages,
            left_owed,
            not_handed,
            cannot_read,
        } => {
            // Only an inbox that read every store can say that nothing is
            // owed.
            let unread = flume_core::unread_lines(recipient, not_handed, cannot_read);
            if ends.is_empty() && messages.is_empty() && unread.is_empty() {
                lines.push(format!("nothing pending for {recipient}"));
            }
            for collected in ends {
                let state = match (collected.confirmed, collected.expired) {
                    (true, _) => "; confirmed".to_string(),
                    (false, true) => {
                        format!("; expired{}", confirm_words(&collected.end, recipient))
                    }
                    (false, false) => confirm_words(&collected.end, recipient),
                };
                lines.push(format!(
                    "{}--{} {} [{}]; read: flume status {}{state}",
                    collected.kind,
                    collected.name,
                    flume_core::end_words(&collected.end.end.of),
                    collected.end.key,
                    collected.place
                ));
            }
            for message in messages {
                let state = match (message.confirmed, message.expired) {
                    (true, _) => "; confirmed".to_string(),
                    (false, expired) => format!(
                        "{}; confirm: {}",
                        if expired { "; expired" } else { "" },
                        flume_core::confirm_command(recipient, &[message.key.as_str()])
                    ),
                };
                lines.push(format!(
                    "message from {} at {} [{}]{state}",
                    message.from.as_deref().unwrap_or("no one named"),
                    message.at,
                    message.key
                ));
                for line in message.words.lines() {
                    lines.push(format!("  {line}"));
                }
            }
            if !left_owed.is_empty() {
                lines.push(format!(
                    "left owed to {recipient}, each past a delivery owed to it that this inbox \
                     did not give: {}",
                    left_owed.join(", ")
                ));
            }
            lines.extend(unread);
            for place in waiting {
                lines.extend(waiting_place_lines(recipient, place));
            }
        }
        Answer::ReadAfter {
            recipient,
            drive,
            after,
            deliveries,
            last,
        } => {
            if deliveries.is_empty() {
                lines.push(format!(
                    "nothing for {recipient} past {after} in the store of {drive}"
                ));
            }
            for delivery in deliveries {
                lines.push(format!("{} [{}]", delivery.number, delivery.key));
                for line in delivery.message.lines() {
                    lines.push(format!("  {line}"));
                }
            }
            lines.push(format!(
                "the last number of the store of {drive}: {last}; save it with {drive} as \
                 {recipient}'s position"
            ));
        }
        Answer::Merge { drive, request } => lines.push(merge_line(drive, request)),
        Answer::Launches {
            drive,
            after,
            launches,
            last,
        } => {
            if launches.is_empty() {
                lines.push(format!(
                    "no launch or end past {after} in the store of {drive}"
                ));
            }
            for read in launches {
                lines.push(match &read.facts {
                    LaunchOrEnd::Launch(launch) => format!(
                        "{} launched {} {} from {}{}",
                        read.number,
                        read.place,
                        launch.branch,
                        launch.base,
                        of_launch(launch.launch_id.as_deref())
                    ),
                    LaunchOrEnd::End(end) => format!(
                        "{} ended {} {}{}",
                        read.number,
                        read.place,
                        end_words(end),
                        of_launch(end.launch_id.as_deref())
                    ),
                });
            }
            lines.push(format!(
                "the last number of the store of {drive}: {last}; save it with {drive} as the \
                 reader's position"
            ));
        }
        Answer::Confirmed {
            recipient,
            confirmed,
            position,
        } => {
            for key in confirmed {
                lines.push(if key.moved {
                    format!(
                        "{} confirmed by {recipient} at {}, moving its position",
                        key.key, key.at
                    )
                } else {
                    format!(
                        "{} at or before {recipient}'s position; nothing written",
                        key.key
                    )
                });
            }
            if let Some(position) = position {
                lines.push(format!(
                    "{recipient}'s position: {}, {}, since {}",
                    position.number, position.key, position.at
                ));
            }
        }
        Answer::Woken {
            address,
            woke,
            place,
        } => {
            lines.push(match woke {
                Woke::Launched => format!("woke {address}: launched {}", place.place),
                Woke::Live => format!("{address}'s run {} is live; nothing made", place.place),
                Woke::Waiting => format!("{address}'s run {} waits; nothing made", place.place),
            });
            lines.extend(place_lines(place));
        }
        Answer::Messaged {
            key,
            address,
            found,
            run,
            why,
        } => {
            let run = run
                .as_ref()
                .map(|run| format!(" {run}"))
                .unwrap_or_default();
            lines.push(format!("messaged {address}: {key}"));
            lines.push(match found {
                Found::Woken => format!("  its run{run} was woken to take it"),
                Found::Live => format!("  its run{run} is live, and takes it at its next wait"),
                Found::Waiting => format!("  its run{run} waits, and takes it once its prompt is received"),
                Found::Unwoken => format!(
                    "  its run was not woken: {}; the message waits at the address",
                    why.as_deref().unwrap_or("no reason was read")
                ),
                Found::Standing => {
                    "  its standing agent takes it at its next wait".to_string()
                }
                Found::Carried => {
                    "  it is carried to another host, its message pending for the tool that carries it"
                        .to_string()
                }
                Found::Handed => format!("  handed into its session{run}"),
            });
        }
        Answer::Held {
            address,
            standing,
            pending,
        } => {
            lines.push(format!(
                "{address} is held by {}, so nothing was launched; {}",
                standing_words(standing),
                pending_words(pending.len())
            ));
            for end in pending {
                lines.push(format!("  {}: {}", end.place, end.what));
            }
        }
        Answer::Locked {
            lock_file,
            recorded,
            removed,
        } => {
            for locked in recorded {
                lines.push(format!(
                    "recorded {} at {} in {lock_file}",
                    locked.kind, locked.hash
                ));
            }
            for kind in removed {
                lines.push(format!("removed {kind} from {lock_file}"));
            }
            if lines.is_empty() {
                lines.push(format!("{lock_file} is as it was"));
            }
        }
        Answer::Checked { kinds } => {
            lines.extend(kinds.iter().map(|kind| format!("{kind} reads")));
            if lines.is_empty() {
                lines.push("the settings read, and no kind is declared".to_string());
            }
        }
        Answer::Lines { lines: places } => {
            lines.extend(places.iter().map(|line| line.full.clone()));
        }
        Answer::Opened(opened) => lines.extend(opened_lines(opened)),
        Answer::List { places, streams } => {
            if places.is_empty() {
                lines.push("no places".to_string());
            }
            let mut repository = None;
            for place in places {
                if repository != Some(&place.repository) {
                    repository = Some(&place.repository);
                    lines.push(place.repository.clone());
                }
                lines.push(listed_line(place, width));
            }
            lines.push("streams".to_string());
            lines.extend(streams.iter().map(|stream| format!("  {}", stream.line)));
        }
        Answer::Attached {
            host,
            account,
            cloud,
            drives,
            file,
            name,
            same_name,
        } => {
            let named = name
                .as_ref()
                .map(|name| format!(" as {name}"))
                .unwrap_or_default();
            lines.push(format!("attached {host} to {account} at {cloud}{named}"));
            if drives.is_empty() {
                lines.push("  no drive".to_string());
            }
            for drive in drives {
                lines.push(match &drive.name {
                    Some(name) => format!("  drive {name} ({})", drive.id),
                    None => format!("  drive {}", drive.id),
                });
            }
            lines.push(format!("wrote {file}"));
            if let (Some(name), Some(earlier)) = (name, same_name) {
                lines.push(format!(
                    "the account {account} holds the name {name} twice, for {earlier} too, which this computer was until now: remove {earlier} on the account's page"
                ));
            }
        }
        Answer::CloneRead(clone) => match &clone.folder {
            Some(folder) => {
                lines.push(format!("{}: {folder}", clone.repository));
                lines.extend(copies_lines(clone.copies.as_ref(), "  "));
            }
            None => lines.push(format!("{}: no clone on this host", clone.repository)),
        },
    }
    lines.join("\n")
}

/// An open's lines: what showed the stream's session, with its title, its
/// session, its multiplexer, its view and its terminal app, each with
/// where it came from, and the command by its program, its arguments and
/// its variables' names. The printed window's line stands on a line of
/// its own, `run: <line>`. Each variable is named by its name alone, and
/// its value is never printed
/// (a-person-opens-a-streams-session-by-its-name-and-the-window-is-the-persons).
fn opened_lines(opened: &StreamOpened) -> Vec<String> {
    let multiplexer = &opened.multiplexer.profile;
    let (session, its) = match &opened.session.name {
        Some(name) => {
            let from = session_from(opened.session.from);
            (
                format!("the session {name} ({from})"),
                format!("{multiplexer}'s session {name} ({from})"),
            )
        }
        None => (
            "its own session".to_string(),
            format!("{multiplexer}'s own session"),
        ),
    };
    let title = opened
        .title
        .as_ref()
        .map(|title| format!(" titled \"{}\" ({})", title.title, title_from(title.from)))
        .unwrap_or_default();
    let app = opened
        .terminal_app
        .as_ref()
        .map_or("no", |app| app.profile.as_str());
    let mut lines = vec![match &opened.window {
        WindowOutcome::Opened => format!("opened a {app} window{title} on {its}"),
        WindowOutcome::Printed { .. } => {
            format!("the terminal app {app} opens no window; run this line to show {its}{title}:")
        }
        WindowOutcome::App => format!("{multiplexer}'s app showed {session}"),
    }];
    let mut facts = vec![
        format!("stream {}", opened.stream),
        format!("multiplexer {}", profile_words(&opened.multiplexer)),
        format!(
            "view {} ({})",
            opened.view.view.name(),
            named_by(opened.view.from)
        ),
    ];
    if let Some(app) = &opened.terminal_app {
        facts.push(format!("terminal app {}", profile_words(app)));
    }
    lines.push(format!("  {}", facts.join(", ")));
    if let Some(named) = &opened.named {
        lines.push(format!(
            "  the stream names the session {} for {}",
            named.name,
            named_for(named)
        ));
    }
    if let Some(command) = &opened.command {
        let mut words = vec![command.program.clone()];
        words.extend(command.arguments.iter().cloned());
        let needs = match command.environment.as_slice() {
            [] => String::new(),
            names => format!(", needing {}", names.join(", ")),
        };
        lines.push(format!("  its command {}{needs}", words.join(" ")));
    }
    if let WindowOutcome::Printed { line } = &opened.window {
        lines.push(format!("run: {line}"));
    }
    lines
}

/// A word of the answer's own as its JSON spells it.
fn word(value: Value) -> String {
    match value {
        Value::String(word) => word,
        Value::Object(map) if map.len() == 1 => {
            let (name, inner) = map.into_iter().next().expect("one entry");
            match inner {
                Value::Object(fields) if fields.is_empty() => name,
                inner => format!("{name} {inner}"),
            }
        }
        other => other.to_string(),
    }
}

/// The fewest characters of a title that the list cuts it to: fewer say
/// nothing of the work.
const SHORTEST_TITLE: usize = 12;

/// A place's line in the list, its title after its name: whole where the
/// line fits `width`, else cut to the room there, and left out where that is
/// too little. The name and every other part always stand whole.
fn listed_line(place: &Listed, width: Option<usize>) -> String {
    let bare = format!("  {}", place.line);
    let (Some(title), Some(rest)) = (&place.title, place.line.strip_prefix(&place.name)) else {
        return bare;
    };
    let with = |title: &str| format!("  {} · {title}{rest}", place.name);
    let room = width.map_or(usize::MAX, |width| {
        width.saturating_sub(with("").chars().count())
    });
    if title.chars().count() <= room {
        with(title)
    } else if room >= SHORTEST_TITLE {
        let cut: String = title.chars().take(room - 1).collect();
        with(&format!("{}…", cut.trim_end()))
    } else {
        bare
    }
}

/// What the place's work lands under: its title, with the type before it as
/// its landing shows it, or what stands in for one; none for a place that
/// lands nothing and has no title
/// (flume-lands-a-place-under-its-title-and-its-kinds-type).
fn title_line(place: &PlaceStatus) -> Option<String> {
    match (&place.title, &place.subject) {
        (Some(title), subject) => Some(format!("  Title: {}", subject.as_ref().unwrap_or(title))),
        (None, Some(subject)) => Some(format!("  No title: lands under its name, as {subject}")),
        (None, None) if place.lands => {
            Some("  No title: lands under the merge queue's own words".to_string())
        }
        (None, None) => None,
    }
}

/// A place's facts under its heading, its one line first
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
fn place_lines(place: &PlaceStatus) -> Vec<String> {
    let mut lines = vec![
        format!(
            "{}: {}@{} ({}), {}",
            place.place,
            place.kind,
            place.version,
            word(json!(place.declared)),
            word(json!(place.phase))
        ),
        format!("  {}", place.line.full),
    ];
    let now = chrono::Local::now();
    lines.extend(place.read_at.map(|at| read_at_line(at, &now)));
    lines.extend(title_line(place));
    // A standing role's place has no branch: its checkouts stand in its
    // branch's line's place.
    let mut facts = if place.checkouts.is_empty() {
        vec![format!(
            "branch {} from {}",
            place.branch,
            base_words(&place.base, place.base_from)
        )]
    } else {
        vec![]
    };
    lines.extend(kind_line(place.kind_from.as_ref()));
    if let Some(mark) = &place.mark {
        facts.push(format!("mark {mark}"));
    }
    if place.priority != 0 || place.priority_from.from != PriorityFrom::Launch {
        facts.push(format!(
            "priority {} ({})",
            place.priority,
            priority_from_words(&place.priority_from)
        ));
    }
    if let Some(head) = &place.head {
        facts.push(format!("head {head}"));
    }
    if !facts.is_empty() {
        lines.push(format!("  {}", facts.join(", ")));
    }
    // Its input: the brief's first line, which status gives whole, and the
    // file of its parameters, which flume never reads
    // (a-launch-carries-parameters-that-flume-never-reads).
    if let Some(brief) = &place.brief {
        lines.push(format!(
            "  brief: {}",
            brief.lines().next().unwrap_or_default()
        ));
    }
    lines.extend(given_lines(place));
    if let Some(params) = &place.params {
        lines.push(format!("  parameters: {params}"));
    }
    // The rules that its launch named for the work
    // (a-plan-and-a-brief-name-each-rule-that-their-work-must-keep).
    if !place.rules.is_empty() {
        lines.push(format!("  rules: {}", place.rules.join(", ")));
    }
    // Each entry of a stage's context that nobody gives, none in silence
    // (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    let left_out = place.context_left_out.iter();
    lines.extend(left_out.map(|entry| format!("  starts without {entry}")));
    lines.extend(place.context_sources.iter().map(context_source_line));
    lines.extend(copies_lines(place.copies.as_ref(), "  "));
    lines.extend(last_read_line(place.last_read.as_ref(), "  "));
    // The origin its stages that propose name each claim with
    // (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    if let Some(origin) = &place.claims_origin {
        lines.push(format!("  proposes under {origin}"));
    }
    // The elaboration that it runs
    // (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it).
    if let Some(of) = &place.elaboration {
        lines.extend(elaboration_lines(of));
    }
    // The notes it was launched for, beside the stage its line names
    // (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
    if let Some(of) = &place.notes_of {
        lines.push(format!(
            "  launched for the {} sent in entry {} on what {} proposed under {}",
            notes_count(of.notes),
            of.entry,
            folder_of(&of.place.to_string()),
            of.origin
        ));
    }
    for checkout in &place.checkouts {
        lines.extend(checkout_lines(checkout));
    }
    if let Phase::Over {
        kept: Some(kept), ..
    } = &place.phase
    {
        lines.extend(session_runs_words(kept).map(|words| format!("  kept {words}")));
    }
    if let Phase::Gone {
        stopped: Some(why), ..
    } = &place.phase
    {
        lines.push(format!("  not yet tidied: {why}"));
    }
    lines.push(stream_line(
        &place.stream,
        place.label.as_ref(),
        &place.intent,
    ));
    lines.extend(readiness_lines(&place.readiness));
    lines.extend(place.not_set_up.iter().map(|words| format!("  {words}")));
    if let Some(chart) = &place.statechart {
        lines.extend(chart_lines(chart));
    }
    for stage in &place.stages {
        lines.extend(stage_lines(stage));
    }
    // A statechart place's every live session has its agent; a simple
    // kind's place has its one
    // (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
    if place.agents.is_empty() {
        if let Some(agent) = &place.agent {
            lines.extend(agent_lines(agent, &place.stream.name, &place.kind));
        }
    }
    for agent in &place.agents {
        lines.extend(agent_lines(agent, &place.stream.name, &place.kind));
    }
    for moved in &place.moves {
        lines.push(format!("  moved: {}", moved.words()));
    }
    for unsettled in &place.unsettled {
        lines.push(unsettled_line(unsettled));
    }
    for uncarried in &place.uncarried {
        lines.push(uncarried_line(uncarried));
    }
    lines.extend(amendment_lines(place));
    if let Some(delivered) = place.delivered {
        lines.push(format!(
            "  the deliverable {}",
            if delivered { "exists" } else { "is missing" }
        ));
    }
    if let Some(tasks) = &place.tasks {
        let ticked = tasks.iter().filter(|task| task.ticked).count();
        lines.push(format!("  tasks: {ticked} of {} ticked", tasks.len()));
    }
    if let Some(submission) = &place.submission {
        lines.push(format!(
            "  submission: {}, submitted {} times, sent back {} times",
            word(json!(submission.read)),
            submission.submits,
            submission.send_backs
        ));
        if let Some(request) = &submission.request {
            lines.push(match submission.read {
                SubmissionRead::None => {
                    format!("    pull request #{request}, not yet taken in by the merge queue")
                }
                _ => format!("    from pull request #{request}"),
            });
        }
        lines.extend(sent_lines(place, &submission.read));
        lines.extend(branch_hold_line(&submission.read));
        if let Some(waiting) = &submission.waiting {
            lines.push(format!("    waiting: {waiting}"));
        }
        if let (Some(unanswered), Some(at)) = (&submission.unanswered, submission.again_at) {
            lines.push(format!(
                "    no answer to {} submits: {}; flume asks again at {at}",
                unanswered.times, unanswered.words
            ));
        }
    }
    if place.worktree == Some(false) {
        lines.push(base_place_line(
            place.on_branch.as_deref().unwrap_or_default(),
        ));
    }
    lines.extend(fix_lines(place));
    lines.extend(take_line(place));
    if let Some(waiting) = &place.waiting_on {
        lines.push(waiting_line(waiting, place.stalled));
        lines.extend(kept_open_line(waiting));
    }
    if let Some(taken) = &place.answer_take {
        lines.push(answer_take_line(taken));
    }
    if let Some(wait) = &place.waits_on_session {
        lines.push(session_wait_line(wait));
    }
    if let Some(since) = place.merge_queue_unreached_since {
        lines.push(format!(
            "  waits on the merge queue, which cannot be reached since {since}"
        ));
    }
    if let Some(role) = &place.role {
        lines.push(format!("  the run of {role}"));
    }
    if !place.recipients.is_empty() {
        let from = place
            .recipients_from
            .as_ref()
            .map(|from| format!(", {}", recipients_from_words(from)))
            .unwrap_or_default();
        lines.push(format!(
            "  recipients: {}{from}",
            place.recipients.join(", ")
        ));
    }
    for end in &place.ends {
        let mut line = format!(
            "  ended {}: {}",
            end.key,
            flume_core::what_ended(&end.end.of)
        );
        line.push_str(&stall_words(&end.end.of));
        line.push_str(&stall_taken_words(&end.end.of, place.answer_take.as_ref()));
        if let Some(number) = end.number {
            line.push_str(&format!("; number {number}"));
        }
        if let Some(answer) = &end.end.answer {
            line.push_str(&format!("; {}", answered_words(answer)));
        }
        let mut handed: Vec<&str> = vec![];
        for delivery in &end.deliveries {
            if !handed.contains(&delivery.recipient.as_str()) {
                handed.push(&delivery.recipient);
            }
        }
        if !handed.is_empty() {
            line.push_str(&format!("; handed to {}", handed.join(", ")));
        }
        if !end.pending_for.is_empty() {
            line.push_str(&format!("; pending for {}", end.pending_for.join(", ")));
        }
        lines.push(line);
        lines.extend(recipient_lines(end));
    }
    if let (Some(address), false) = (&place.agent_address, place.messages.is_empty()) {
        lines.push(format!("  messages at {address}:"));
        for message in &place.messages {
            lines.push(format!("    {}", message_line(message)));
        }
    }
    for (name, list) in [
        ("refused act", &place.refused_acts),
        ("cannot read", &place.cannot_read),
        ("failure", &place.failures),
    ] {
        for item in list {
            lines.push(format!("  {name}: {item}"));
        }
    }
    lines
}

/// The kind's line: its identity, where it came from, its hash and the
/// lock that recorded it, as the launch read them
/// (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them). None
/// for a place whose held state keeps no `kind_from`: its first line gives
/// the source from `declared` alone.
fn kind_line(from: Option<&KindFrom>) -> Option<String> {
    let from = from?;
    let mut line = format!("  kind {}", from.identity.spelled);
    let at = |words: &str, given: Option<&String>| {
        given
            .map(|given| format!("{words}{given}"))
            .unwrap_or_default()
    };
    match from.source.as_str() {
        OWN_SOURCE => line.push_str(", flume's own"),
        REPO_SOURCE => line.push_str(&format!(
            " from the repository{}",
            at(" at ", from.revision.as_ref().map(|revision| &revision.0))
        )),
        LAUNCH_SOURCE => line.push_str(&match &from.declaration_file {
            Some(file) => format!(" from {file}"),
            None => " from the launch's declaration".to_string(),
        }),
        source => line.push_str(&format!(
            " from the source {source}{}{}",
            from.source_file
                .as_ref()
                .map(|file| format!(" ({file})"))
                .unwrap_or_default(),
            at(" at ", from.kind_dir.as_ref())
        )),
    }
    if let Some(hash) = &from.hash {
        line.push_str(&format!(", its hash {hash}"));
    }
    if let Some(lock) = &from.lock_file {
        line.push_str(&format!(", locked in {lock}"));
    }
    Some(line)
}

/// A source the host declares: its file and its directory, then the
/// kinds it holds by identity, or why the file or the directory cannot be
/// read (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing).
/// Beneath it, its roles file with the addresses it declares, or why it
/// cannot be read, and each entry that declares nothing with why.
fn source_lines(source: &SourceStatus) -> Vec<String> {
    let mut line = format!("  source {} ({})", source.name, source.source_file);
    if let Some(kinds_dir) = &source.kinds_dir {
        line.push_str(&format!(" at {kinds_dir}"));
    }
    match &source.cannot_read {
        Some(fault) => line.push_str(&format!(": cannot be read: {fault}")),
        None if source.kinds.is_empty() => line.push_str(": holds no kind"),
        None => line.push_str(&format!(": {}", source.kinds.join(", "))),
    }
    let mut lines = vec![line];
    let file = source
        .roles_file
        .as_ref()
        .map(|file| format!(" ({file})"))
        .unwrap_or_default();
    match &source.roles_cannot_read {
        Some(fault) => lines.push(format!("    its roles{file}: cannot be read: {fault}")),
        None if !source.roles.is_empty() => {
            lines.push(format!("    its roles{file}: {}", source.roles.join(", ")))
        }
        None if source.roles_file.is_some() => {
            lines.push(format!("    its roles{file}: declares none"))
        }
        None => {}
    }
    for refused in &source.roles_refused {
        lines.push(format!(
            "    declares nothing for {}: {}",
            refused.address, refused.reason
        ));
    }
    lines
}

/// Where a launch took a place's recipients from, as the person's form
/// gives it (a-launch-carries-its-callers-settings-holds-recipients-and-mark).
fn recipients_from_words(from: &RecipientsFrom) -> String {
    match from {
        RecipientsFrom::Launch => "from the launch".into(),
        RecipientsFrom::Environment => "from $FLUME_RECIPIENT".into(),
        RecipientsFrom::Session => "from the session that launched it".into(),
        RecipientsFrom::Answerer { source } => {
            format!("from the stream's answerer, declared by {source}")
        }
        RecipientsFrom::BasePlace => "from the base place it fixes".into(),
        RecipientsFrom::RoleRun => "from the role's run that launched it".into(),
        RecipientsFrom::PlaceAgent => "from the place whose agent launched it".into(),
        RecipientsFrom::Standing { agent, source } => {
            format!("from the standing agent {agent} that launched it, declared by {source}")
        }
    }
}

/// Who stands behind a stream, the one role with its source or the roles
/// that each declare to; none where no role does
/// (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
fn answerer_line(answerer: &StreamAnswerer) -> String {
    match answerer {
        StreamAnswerer::Stands(by) => {
            format!(
                "    its answerer: {}, declared by {}",
                by.address, by.source
            )
        }
        StreamAnswerer::Contested { roles } => format!(
            "    no one answerer: {} each stand behind it",
            roles
                .iter()
                .map(|by| format!("{}, declared by {}", by.address, by.source))
                .collect::<Vec<_>>()
                .join(" and ")
        ),
    }
}

/// The commit that the submission holds and, once it landed, the one that the
/// merge queue made of it; and, where the landing did not end the place's work,
/// what of its branch comes yet
/// (a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done).
fn sent_lines(place: &PlaceStatus, read: &SubmissionRead) -> Vec<String> {
    let SubmissionRead::Found { submission } = read else {
        return vec![];
    };
    let Some(sent) = &submission.head else {
        return vec![];
    };
    let SubmissionState::Landed { commit } = &submission.state else {
        return vec![format!("    sent at {sent}")];
    };
    let mut lines = vec![format!("    sent at {sent}, landed as {commit}")];
    if place.phase == Phase::Live {
        let then = match place.worktree {
            Some(false) => "once its caller submits it again",
            _ => "once its stages are over",
        };
        lines.push(match place.head.as_ref().filter(|head| *head != sent) {
            Some(head) => {
                format!("    the branch stands at {head}, which has not landed: it is sent {then}")
            }
            None => format!("    the work goes on: what is committed past that is sent {then}"),
        });
    }
    lines
}

/// The line of the hold that a submission as the merge queue gives it
/// waits on: the branch, the check and the file; none where it waits on
/// none (a-key-the-tree-does-not-bear-out-holds-the-branch).
fn branch_hold_line(read: &SubmissionRead) -> Option<String> {
    let SubmissionRead::Found { submission } = read else {
        return None;
    };
    let hold = submission.branch_hold.as_ref()?;
    Some(format!(
        "    {} is held since {}: the check {} read {}, and the tested files do not hold it as the check read it",
        submission.target, hold.since, hold.check, hold.file
    ))
}

/// A base place's line: it has no worktree, and the places live on its
/// branch, which it waits on while any is
/// (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live).
fn base_place_line(on_branch: &[flume_seams::PlaceId]) -> String {
    if on_branch.is_empty() {
        return "  no worktree; no place on its branch is live".into();
    }
    format!(
        "  no worktree; waits on the places on its branch: {}",
        on_branch
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    )
}

/// A base place's fixes in the person's form: the kind they run as, with
/// where it came from, and how many of its bound were launched against the
/// revision of the base the newest fix was launched against; the newest
/// forecast a settle held; its wait on the entries its conflict named;
/// and each fix with its cause and how it ended; and, for a fix, the base
/// place flume launched it for
/// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
fn fix_lines(place: &PlaceStatus) -> Vec<String> {
    let mut lines = vec![];
    if let Some(fix_kind) = &place.fix_kind {
        let kind = kind_line(Some(&fix_kind.from))
            .and_then(|line| line.strip_prefix("  kind ").map(str::to_string))
            .unwrap_or_else(|| fix_kind.identity.spelled.clone());
        let at = place.fixes.last().and_then(|fix| fix.onto.as_ref());
        let counted = place
            .fixes
            .iter()
            .filter(|fix| at.is_none() || fix.onto.as_ref() == at)
            .count();
        let bound = place
            .fix_limit
            .map(|limit| {
                let at = at.map(|at| format!(" at {at}")).unwrap_or_default();
                format!(", {counted} of {limit} fixes{at}")
            })
            .unwrap_or_default();
        lines.push(format!("  fix kind {kind}{bound}"));
    }
    if let Some(held) = &place.forecast {
        let forecast = match &held.forecast {
            Forecast::Clear { onto, .. } => format!("forecast clear at {onto}"),
            Forecast::Conflict {
                onto, files, with, ..
            } if with.is_empty() => format!(
                "forecast conflicts on {} with {} at {onto}",
                files.join(", "),
                place.base
            ),
            Forecast::Conflict {
                onto, files, with, ..
            } => format!(
                "forecast conflicts on {} with {} queued ahead, {} at {onto}",
                files.join(", "),
                with.join(", "),
                place.base
            ),
            Forecast::CouldNotRead { reason } => format!("forecast unread: {reason}"),
        };
        lines.push(format!("  {forecast}, read at {}", held.at));
    }
    if let Some(wait) = &place.contested {
        let entries: Vec<String> = wait.with.iter().map(Contester::named).collect();
        lines.push(format!(
            "  waits on {}, queued on {}, since {}",
            and_list(&entries),
            wait.queue,
            wait.since
        ));
    }
    let kind = place
        .fix_kind
        .as_ref()
        .map(|fix_kind| fix_kind.identity.name.as_str());
    for fix in &place.fixes {
        let name = kind.map_or_else(
            || fix.place.to_string(),
            |kind| format!("{kind}--{}", fix.name),
        );
        let ended = match &fix.ended {
            FixEnded::Live => "live".to_string(),
            FixEnded::Landed { commit } => format!("landed as {commit}"),
            FixEnded::Dropped => "dropped".to_string(),
            FixEnded::Refused { reason } => format!("not launched: {reason}"),
        };
        lines.push(format!(
            "  fix {} {name}, for {}, launched at {}: {ended}",
            fix.number,
            flume_core::cause_words(&fix.cause),
            fix.launched
        ));
    }
    if let Some(of) = &place.fix_of {
        let base = folder_of(&of.place.to_string());
        lines.push(format!(
            "  launched by flume for {base} (fix {}, {})",
            of.number,
            flume_core::cause_words(&of.cause)
        ));
    }
    lines
}

/// The last part of a place's location, its folder's name,
/// `<kind>--<name>`.
fn folder_of(place: &str) -> String {
    std::path::Path::new(place).file_name().map_or_else(
        || place.to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// `count` notes in words: `1 note`, `2 notes`.
fn notes_count(count: u64) -> String {
    match count {
        1 => "1 note".into(),
        count => format!("{count} notes"),
    }
}

/// A drive's notes in status's words: its read of the sends through each
/// claims profile, with its position and the words of a read that could
/// not run, then each launch owed or refused for the notes of a send
/// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
fn notes_lines(notes: &DriveNotesStatus) -> Vec<String> {
    let mut lines = vec![format!("  notes sent on the drive {}", notes.drive)];
    for read in &notes.reads {
        let at = match read.position {
            Some(position) => format!("read to entry {position}"),
            None => "not yet read".into(),
        };
        lines.push(match &read.unread {
            Some(words) => format!(
                "    through {}: {at}; its last read could not run: {words}",
                read.profile
            ),
            None => format!("    through {}: {at}", read.profile),
        });
    }
    for launch in &notes.launches {
        let what = format!(
            "{}, for the {} sent in entry {} on what {} proposed",
            launch.name,
            notes_count(launch.notes),
            launch.entry,
            folder_of(&launch.place.to_string())
        );
        lines.push(match &launch.refused {
            Some(words) => format!("    refused: {what}: {words}"),
            None => format!("    owed: {what}"),
        });
    }
    lines
}

/// A base place's newest take in the person's form, `take <n> of <base>
/// <state>`: open, held with the forge's words, landed as its commit,
/// failed or refused with the first line of the merge queue's words, in
/// conflict on the files contested, or withdrawn; none for a place asked
/// no take (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
fn take_line(place: &PlaceStatus) -> Option<String> {
    let take = place.take.as_ref()?;
    let first = |words: &str| {
        words
            .lines()
            .find(|line| !line.trim().is_empty())
            .map(|line| format!(": {}", line.trim()))
            .unwrap_or_default()
    };
    let state = match &take.state {
        TakeState::Open => "open".to_string(),
        TakeState::Held { words } => format!("held{}", first(words)),
        TakeState::Landed { commit } => format!("landed as {commit}"),
        TakeState::Failed { words } => format!("failed{}", first(words)),
        TakeState::Conflict { files, .. } => format!("in conflict on {}", files.join(", ")),
        TakeState::Refused { words } => format!("refused{}", first(words)),
        TakeState::Withdrawn => "withdrawn".to_string(),
    };
    Some(format!("  take {} of {} {state}", take.number, place.base))
}

/// A statechart place's run: whether it is over, each live region with
/// its state, since when and whether final, each counter, each decision
/// standing with its answers and what it shows, each answer given with
/// who gave it, when and whether it was applied, and each stage entered
/// with its entry, join, send-backs and sessions
/// (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
fn chart_lines(chart: &ChartStatus) -> Vec<String> {
    let mut lines = vec![format!(
        "  statechart: {}",
        if chart.over { "over" } else { "running" }
    )];
    for region in &chart.regions {
        let mut line = format!("    region {} at {}", region.region, region.state);
        if region.is_final {
            line.push_str(", final");
        }
        if let Some(since) = region.since {
            line.push_str(&format!(" since {since}"));
        }
        lines.push(line);
    }
    for (counter, count) in &chart.counters {
        lines.push(format!("    counter {counter}: {count}"));
    }
    for decision in &chart.decisions {
        let mut line = format!(
            "    decision at {} ({}), answered by flume answer: {}",
            decision.region,
            decision.kind,
            if decision.answers.is_empty() {
                "any words".to_string()
            } else {
                decision.answers.join(", ")
            }
        );
        if !decision.shows.is_empty() {
            line.push_str(&format!("; shows {}", decision.shows.join(", ")));
        }
        lines.push(line);
    }
    for answer in &chart.answers {
        lines.push(format!(
            "    answer {}: {} by {} at {}, {}",
            answer.given.id,
            answer.given.answer,
            answer.given.by,
            answer.given.at,
            if answer.applied {
                "applied"
            } else {
                "not yet applied"
            }
        ));
    }
    for stage in &chart.stages {
        lines.push(format!(
            "    stage {}: entry {}, joined by {}, sent back {} times{}",
            stage.stage,
            stage.entry,
            stage.join,
            stage.send_backs,
            if stage.sessions.is_empty() {
                ", no session".to_string()
            } else {
                format!(": {}", stage.sessions.join(", "))
            }
        ));
    }
    lines
}

/// What a place waits on its caller for, since when, and its words
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
/// A place that waits on its readiness has no words here, since its
/// readiness lines give the failed step and the last of its words. A
/// place that waits on a person to answer its agent's dialog has the
/// dialog's lines beneath, as the terminal draws them.
fn waiting_line(waiting: &WaitingOn, stalled: bool) -> String {
    let mut line = match waiting.act {
        Act::Decide => format!(
            "  waits on its caller to answer the decision at {} ({})",
            waiting.stage.as_deref().unwrap_or("its region"),
            word(json!(waiting.why))
        ),
        Act::Answer => format!(
            "  waits on a person to answer the dialog its agent shows{} ({})",
            waiting
                .stage
                .as_ref()
                .map(|stage| format!(" in {stage}"))
                .unwrap_or_default(),
            word(json!(waiting.why))
        ),
        _ => format!(
            "  waits on its caller to {}{} ({})",
            word(json!(waiting.act)),
            waiting
                .stage
                .as_ref()
                .map(|stage| format!(" {stage}"))
                .unwrap_or_default(),
            word(json!(waiting.why))
        ),
    };
    if let Some(since) = waiting.since {
        line.push_str(&format!(" since {since}"));
    }
    if stalled {
        line.push_str(", stalled");
    }
    match &waiting.words {
        Some(words) if waiting.act == Act::Answer => {
            line.push(':');
            for drawn in plain(words).lines() {
                line.push_str(&format!("\n    {drawn}"));
            }
        }
        Some(words) if waiting.why != Waits::Unready => line.push_str(&format!(": {words}")),
        _ => {}
    }
    line
}

/// A place the inbox gives as waiting on `recipient`: the place, its
/// brief's first line and its stream, then the move it waits on and since
/// when, the stop-short the move answers by its key, whether it needs an
/// answer or found work and the address it named, its agent kept open or
/// let go, and the hold on the move.
fn waiting_place_lines(recipient: &str, place: &WaitingPlace) -> Vec<String> {
    let brief = place
        .brief
        .as_ref()
        .map(|brief| format!(" ({brief})"))
        .unwrap_or_default();
    let mut lines = vec![
        format!(
            "{}--{}{brief}, in {}, waits on {recipient}; read: flume status {}",
            place.kind, place.name, place.stream, place.place
        ),
        waiting_line(&place.waiting_on, false),
    ];
    if let Some(stop_short) = &place.stop_short {
        let needs = match stop_short.needs {
            Some(StopKind::FoundWork) => "found work",
            _ => "needs an answer",
        };
        let mut line = format!("  its stop-short {} {needs}", stop_short.key);
        if let Some(addressee) = &stop_short.addressee {
            line.push_str(&format!(", {}", to_role(stop_short.needs, addressee)));
        }
        match &stop_short.words {
            Some(words) if place.waiting_on.words.as_ref() != Some(words) => {
                line.push_str(&format!(": {words}"));
            }
            _ => {}
        }
        lines.push(line);
    }
    lines.extend(kept_open_line(&place.waiting_on));
    lines
}

/// What a stall carries beside the move, for its line: the stop-short
/// the place waits on, whether it needs an answer or found work, the role it named and its
/// words; nothing for any other end.
fn stall_words(of: &EndOf) -> String {
    let EndOf::Stall { stop_short, .. } = of else {
        return String::new();
    };
    let mut words = String::new();
    if let Some(stop_short) = stop_short {
        let needs = match stop_short.needs {
            Some(StopKind::FoundWork) => "found work",
            _ => "needs an answer",
        };
        words.push_str(&format!("; its stop-short {needs}"));
        if let Some(addressee) = &stop_short.addressee {
            words.push_str(&format!(", {}", to_role(stop_short.needs, addressee)));
        }
        if let Some(said) = &stop_short.words {
            words.push_str(&format!(", saying: {said}"));
        }
    }
    words
}

/// The take on the answer to the stop-short a place waits on, while it
/// holds: who gives the answer and since when, the command and host that
/// took it, and when it lapses; the place waits on no move of its
/// caller's meanwhile
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
fn answer_take_line(taken: &AnswerTake) -> String {
    format!(
        "  an answer to {} is being taken, {}",
        taken.stop_short,
        flume_core::take_words(&taken.take)
    )
}

/// For a stall of the stop-short whose answer is being taken, that it is,
/// by whom, since when and until when; nothing for any other end, or
/// while no take holds.
fn stall_taken_words(of: &EndOf, taken: Option<&AnswerTake>) -> String {
    let (
        EndOf::Stall {
            stop_short: Some(stop_short),
            ..
        },
        Some(taken),
    ) = (of, taken)
    else {
        return String::new();
    };
    if stop_short.key != taken.stop_short {
        return String::new();
    }
    format!(
        "; its answer is being taken, {}",
        flume_core::take_words(&taken.take)
    )
}

/// The session that a retry of `place` left, and what would have gone on with
/// it.
fn session_left_line(left: &flume_core::SessionLeft, place: &flume_seams::PlaceId) -> String {
    let session = left.session.as_deref().map(|id| format!(" {id}"));
    let session = session.unwrap_or_default();
    let instead = match left.waited_for_room {
        true => "its resume waited for room, and with no retry it would have gone on".to_string(),
        false => format!("it slept, and flume resume {place} would have gone on with it"),
    };
    format!(
        "  left the session{session} of {}, whose transcript is kept: {instead}",
        left.stage
    )
}

/// For a place waiting on an answer, its agent kept open for it and until
/// when, or when and why it was let go and whether it is ended, left in
/// its pane or to be ended once quiet; none for any other move, and for
/// an answer whose agent was never kept open
/// (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
fn kept_open_line(waiting: &WaitingOn) -> Option<String> {
    if let Some(until) = waiting.open_until {
        return Some(format!(
            "    its agent kept open for the answer until {until}: retry with --words, or message it"
        ));
    }
    let closed = waiting.closed?;
    let why = match closed.by {
        ClosedBy::Time => "its time passed",
        ClosedBy::AgentEnded => "its agent ended",
        ClosedBy::AccountSpent => "its account spent",
        ClosedBy::Stopped => "its caller stopped it",
        ClosedBy::Hibernated => {
            let ended = match closed.ended_at {
                Some(at) => format!("ended at {at}"),
                None => "to be ended once quiet".to_string(),
            };
            return Some(format!(
                "    its agent hibernated at {}, its time passed, {ended}: its answer resumes its session, by a message or a retry with --words",
                closed.at
            ));
        }
    };
    let ended = match (closed.ended_at, closed.left_in_pane) {
        (Some(at), _) => format!("and ended at {at}"),
        (None, true) => "and left in its pane".to_string(),
        (None, false) => "and ended once quiet".to_string(),
    };
    Some(format!(
        "    its agent let go at {}, {why}, {ended}: retry with --words",
        closed.at
    ))
}

/// A stage waiting for room while a process runs the conversation its
/// start would carry, since when, and each process by its id and start,
/// or what flume could not read.
fn session_wait_line(wait: &SessionWait) -> String {
    let mut line = format!("  {} waits for its conversation to end", wait.stage);
    if let Some(since) = wait.since {
        line.push_str(&format!(" since {since}"));
    }
    format!(
        "{line}: {}",
        live_words(&wait.processes, wait.unread.as_deref())
    )
}

/// Each process that runs a conversation, by its id and when it started,
/// and what flume could not read of whether one does, naming no path.
fn live_words(processes: &[LiveProcess], unread: Option<&str>) -> String {
    let mut words: Vec<String> = processes
        .iter()
        .map(|process| format!("process {}, started {}", process.pid, process.started))
        .collect();
    if let Some(unread) = unread {
        words.push(format!(
            "flume cannot read whether a process runs it: {unread}"
        ));
    }
    words.join("; ")
}

/// A place whose work is over kept while a process runs its last
/// conversation start's session: each process, or what flume could not
/// read; none for a place kept otherwise
/// (flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them).
fn session_runs_words(kept: &Kept) -> Option<String> {
    match kept {
        Kept::SessionRuns { processes, unread } => Some(format!(
            "while its session runs: {}",
            live_words(processes, unread.as_deref())
        )),
        _ => None,
    }
}

/// The last lines of a failed readiness step's words a person is shown.
const FAILED_LINES: usize = 10;

/// Each readiness step's outcome in one line, and under a failed step
/// the last lines of its words as a terminal leaves them to read; the
/// JSON keeps every word
/// (a-failed-readiness-holds-the-first-stage-unless-its-kind-goes-on).
fn readiness_lines(readiness: &Readiness) -> Vec<String> {
    let mut lines = vec![];
    for step in &readiness.steps {
        if step.passed {
            lines.push(format!("  readiness {}: passed", step.step));
            continue;
        }
        lines.push(format!("  readiness {}: failed", step.step));
        let words = plain(&step.words);
        let printed: Vec<&str> = words
            .lines()
            .filter_map(|line| {
                line.split('\r')
                    .map(str::trim_end)
                    .rfind(|part| !part.is_empty())
            })
            .collect();
        for line in &printed[printed.len().saturating_sub(FAILED_LINES)..] {
            lines.push(format!("    {line}"));
        }
    }
    lines
}

/// Words with every escape sequence and every control character but a
/// line's end, a carriage return and a tab taken out, as a terminal
/// would draw them.
fn plain(words: &str) -> String {
    let mut plain = String::with_capacity(words.len());
    let mut chars = words.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\u{1b}' => match chars.next() {
                // A control sequence, up to its final byte.
                Some('[') => {
                    for c in chars.by_ref() {
                        if ('\u{40}'..='\u{7e}').contains(&c) {
                            break;
                        }
                    }
                }
                // A string, up to its bell or its string terminator.
                Some(']' | 'P' | 'X' | '^' | '_') => {
                    while let Some(c) = chars.next() {
                        if c == '\u{7}' {
                            break;
                        }
                        if c == '\u{1b}' {
                            chars.next_if_eq(&'\\');
                            break;
                        }
                    }
                }
                // Intermediate bytes, then a final one.
                Some(c) if ('\u{20}'..='\u{2f}').contains(&c) => {
                    for c in chars.by_ref() {
                        if !('\u{20}'..='\u{2f}').contains(&c) {
                            break;
                        }
                    }
                }
                _ => {}
            },
            '\n' | '\r' | '\t' => plain.push(c),
            c if c.is_control() => {}
            c => plain.push(c),
        }
    }
    plain
}

/// A standing role's checkout as a person reads it: its folder, its
/// repository, its revision, its base and where it was read, and when it
/// was moved; its last move not made, with when, the tip and the words;
/// and what it holds, or why it could not be read.
fn checkout_lines(checkout: &flume_core::CheckoutStatus) -> Vec<String> {
    let moved = match checkout.moved_at {
        Some(at) => format!("moved at {at}"),
        None => "not moved since it was made".to_string(),
    };
    let mut lines = vec![format!(
        "  checkout {}: {} at {}, from {}, {moved}",
        checkout.folder,
        checkout.repository,
        checkout.revision,
        base_words(&checkout.base, checkout.base_from)
    )];
    lines.extend(copies_lines(checkout.copies.as_ref(), "    "));
    lines.extend(last_read_line(checkout.last_read.as_ref(), "    "));
    if let Some(unmoved) = &checkout.unmoved {
        let tip = unmoved
            .tip
            .as_ref()
            .map(|tip| format!(" to {tip}"))
            .unwrap_or_default();
        lines.push(format!(
            "    not moved{tip} at {}: {}",
            unmoved.at, unmoved.reason
        ));
    }
    match &checkout.read {
        PlaceRead::Live { holds, .. } => {
            if !holds.uncommitted.is_empty() {
                lines.push(format!(
                    "    holds uncommitted: {}",
                    holds.uncommitted.join(", ")
                ));
            }
            if !holds.untracked.is_empty() {
                lines.push(format!(
                    "    holds neither committed nor ignored: {}",
                    holds.untracked.join(", ")
                ));
            }
            if let Some(lock) = &holds.lock {
                lines.push(format!("    locked: {lock}"));
            }
        }
        PlaceRead::Gone => lines.push("    gone: no checkout stands there".to_string()),
        PlaceRead::CouldNotRead { reason } => {
            lines.push(format!("    could not be read: {reason}"));
        }
    }
    lines
}

/// The base a place was cut from, with where the launch read its revision
/// (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin).
fn base_words(base: &str, from: Option<BaseFrom>) -> String {
    let from = match from {
        None => return base.to_string(),
        Some(BaseFrom::MergeQueue) => "where its merge queue lands it",
        Some(BaseFrom::Origin) => "at origin",
        Some(BaseFrom::NoOrigin) => "the host's own, the repository having no origin",
        Some(BaseFrom::OriginLacks) => "the host's own, origin holding none",
    };
    format!("{base} ({from})")
}

/// A place's stream, its label where it has one, each with where it came
/// from, the selector that gave it as TOML writes its match where one did,
/// or the live control whose move gave the stream, and its intent
/// (status-gives-each-fact-of-each-place-with-where-it-came-from,
/// the-hosts-selectors-give-a-places-stream-and-label-in-one-order,
/// a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
fn stream_line(stream: &StreamHeld, label: Option<&LabelHeld>, intent: &IntentKey) -> String {
    let from = |selector: Option<&SelectorMatch>, from: serde_json::Value| match selector {
        Some(selector) => format!("the selector {selector}"),
        None => word(from),
    };
    let label = label
        .map(|label| {
            format!(
                ", label {} (from {})",
                label.name,
                from(label.selector.as_ref(), json!(label.from))
            )
        })
        .unwrap_or_default();
    let stream_from = match (stream.from, &stream.control) {
        (StreamFrom::Move, Some(control)) => format!("the move {control}"),
        _ => from(stream.selector.as_ref(), json!(stream.from)),
    };
    format!(
        "  stream {} (from {stream_from}){label}, {}",
        stream.name,
        intent_words(intent)
    )
}

/// Where a text that a place's agents start with came from, as a person
/// reads it. Words of an intent that the claims store gave are said to be
/// the words alone, since the store holds no signals of an intent
/// (an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
fn text_from_words(from: TextFrom, version: Option<&str>) -> String {
    match from {
        TextFrom::Launch => "from the launch".to_string(),
        TextFrom::Repository => "from the repository".to_string(),
        TextFrom::Claims => format!(
            "from the claims store{}, without the intent's signals, which it does not hold",
            version.map_or(String::new(), |version| format!(" at {version}"))
        ),
    }
}

/// Where the goals and the intent's words that the place's agents start
/// with came from, a line each; and that there are no words of its intent
/// where the place serves a named one and holds none.
fn given_lines(place: &PlaceStatus) -> Vec<String> {
    let mut lines = vec![];
    if let Some(goals) = &place.goals {
        lines.push(format!(
            "  goals {}",
            text_from_words(goals.from, goals.version.as_deref())
        ));
    }
    match (&place.intent_brief, &place.intent) {
        (Some(words), _) => lines.push(format!(
            "  words of its intent {}",
            text_from_words(words.from, words.version.as_deref())
        )),
        (None, IntentKey::Launch { .. }) => lines.push("  no words of its intent".to_string()),
        (None, IntentKey::Base { .. }) => {}
    }
    lines
}

/// The intent a place serves, as a person reads it.
fn intent_words(intent: &IntentKey) -> String {
    match intent {
        IntentKey::Launch { name, .. } => format!("intent {name} (from the launch)"),
        IntentKey::Base {
            repository, base, ..
        } => format!("intent of {repository} on {base}"),
    }
}

/// The current agent of a place of `kind` in `stream`: its line, where
/// it opened, its terminal, each setting with its layer, its own
/// settings' files and how they were passed, and what its record says
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
fn agent_lines(agent: &AgentStatus, stream: &str, kind: &str) -> Vec<String> {
    let mut lines = vec![agent_line(agent), observation_line(agent)];
    // An agent of a start closed never begun that a settle read not quiet
    // holds its room until it exits
    // (a-start-holds-room-only-while-its-agent-lives).
    if let Some(since) = agent.outlives_since {
        lines.push(format!(
            "    holds room past its close since {}",
            clock(since)
        ));
    }
    lines.extend(where_line(agent, stream, kind));
    lines.push(terminal_line(agent));
    for (setting, given) in &agent.settings.from {
        lines.push(setting_line(setting, given));
    }
    lines.extend(agent.own_tasks.iter().map(own_task_line));
    if let Some(own) = &agent.own {
        lines.extend(own_lines(own));
    }
    if let Some(held) = &agent.session_contents {
        lines.extend(contents_lines(held, agent.settings.settings.memories));
    }
    if let Some(conversation) = &agent.conversation {
        lines.push(conversation_line(conversation));
    }
    if agent.left_in_pane {
        lines.push(LEFT_IN_PANE.to_string());
    }
    if let Some(printed) = &agent.printed {
        lines.push(format!("    run: {printed}"));
    }
    if let Some(words) = &agent.last_words {
        lines.push(format!("    last words: {words}"));
    }
    for note in &agent.notes {
        lines.push(format!("    note: {note}"));
    }
    for degraded in &agent.degraded {
        lines.push(format!(
            "    {} degraded: {}",
            degraded.part.name(),
            degraded.read
        ));
    }
    lines.extend(agent.unscoped.as_deref().map(unscoped_line));
    lines
}

/// An agent the host could hold in no scope of its own: it runs in its
/// terminal's cgroup, which a memory kill shares, and why
/// (a-memory-kill-ends-only-the-work-it-kills-in).
fn unscoped_line(why: &str) -> String {
    format!("    no scope, so it runs in its terminal's cgroup: {why}")
}

/// A task of the agent's own work: `own work: the task <id>
/// (<description>), running <age>`, the description and the age each left
/// out where there is none
/// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said).
fn own_task_line(task: &OwnTaskStatus) -> String {
    let mut line = format!("    own work: the task {}", task.id);
    if let Some(description) = &task.description {
        line.push_str(&format!(" ({description})"));
    }
    if let Some(running) = task.running {
        line.push_str(&format!(", running {}", age(running)));
    }
    line
}

/// The widest line an own setting's value is printed whole on in the
/// person's form; past it a table prints as `{…}` and a list as `[…]`,
/// and the JSON form gives every value whole.
const SETTING_LINE: usize = 100;

/// A setting with its value as written, its layer, and the file it came
/// from where it came from one. An own setting's table or list that runs
/// past [`SETTING_LINE`] prints as `{…}` or `[…]`.
fn setting_line(setting: &str, given: &Given) -> String {
    let layer = word(json!(given.layer));
    let from = match &given.file {
        Some(file) => format!("from {layer}, the file {file}"),
        None => format!("from {layer}"),
    };
    let line = format!("    {setting} = {} ({from})", given.value);
    let elided = match given.value.chars().next() {
        Some('{') => "{…}",
        Some('[') => "[…]",
        _ => return line,
    };
    if !setting.starts_with("programs.") || line.chars().count() <= SETTING_LINE {
        return line;
    }
    format!("    {setting} = {elided} ({from})")
}

/// What an agent's session was started with: each list that holds a name,
/// each name with the layer that gave it, what was named and not got with
/// why, or that it holds its person's own setup; and what its program does
/// with its own notes where flume does not switch them
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
fn contents_lines(held: &Held, memories: Option<Memories>) -> Vec<String> {
    let named = |named: &Named| format!("{} (from {})", named.name, word(json!(named.from)));
    let mut lines = vec![];
    if held.from == Servers::Account {
        lines.push("    its session holds its person's own setup (account)".to_string());
    }
    let plugins: Vec<Named> = held
        .plugins
        .iter()
        .map(|plugin| plugin.named.clone())
        .collect();
    for (what, names) in [
        ("skills", &held.skills),
        ("tools", &held.tools),
        ("sub-agents", &held.subagents),
        ("plugins", &plugins),
        ("servers", &held.servers),
    ] {
        if !names.is_empty() {
            let names: Vec<String> = names.iter().map(named).collect();
            lines.push(format!("    {what}: {}", names.join(", ")));
        }
    }
    for missing in &held.missing {
        let why = match &missing.why {
            Why::NotFound { looked_in } => format!("not found in {}", looked_in.join(", ")),
            Why::NotPassed => "not passed, since flume gives its program no list".to_string(),
            Why::Dropped => "dropped for another of its name".to_string(),
            Why::NotTakenIn => "not taken in from the person's instruction file".to_string(),
        };
        lines.push(format!(
            "    the {} {}: {why}",
            missing.what.word(),
            named(&missing.named)
        ));
    }
    match (held.memories, memories.unwrap_or_default()) {
        (Some(MemoriesWay::SavesNone), _) => {
            lines.push("    memories: its program saves none".to_string())
        }
        (Some(MemoriesWay::NotPassed), Memories::Off) => lines.push(
            "    memories: the session may use its program's notes, since flume cannot turn them off"
                .to_string(),
        ),
        (Some(MemoriesWay::NotPassed), Memories::Program) => lines.push(
            "    memories: not passed, since flume cannot turn its program's notes on".to_string(),
        ),
        (Some(MemoriesWay::Switched) | None, _) => {}
    }
    lines
}

/// An agent's own settings beyond their keys: each file a layer named for
/// its program with the keys left out of it and their owners, how they
/// were passed, and that they were not read back
/// (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
fn own_lines(own: &OwnStatus) -> Vec<String> {
    let mut lines = vec![];
    for file in &own.files {
        lines.push(format!(
            "    the file {} (from {})",
            file.read,
            word(json!(file.layer))
        ));
        for left in &file.left_out {
            lines.push(format!(
                "      {} left out, owned by {}",
                left.key, left.owner
            ));
        }
    }
    if let Some(passed) = &own.passed {
        lines.push(format!("    own settings passed as {passed}"));
    }
    if !own.read_back {
        lines.push("    own settings not read back".to_string());
    }
    lines
}

/// The agent's observation, `lives, working` or `exited with code 3`,
/// since when the record holds an unknown, and the record beside it where
/// it differs, with its time of day
/// (one-observation-says-whether-a-starts-agent-lives,
/// flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now).
fn observation_line(agent: &AgentStatus) -> String {
    let mut line = format!("    observed: {}", agent.observation.words());
    if let Some(since) = agent.since {
        line.push_str(&format!(", since {}", clock(since)));
    }
    if let Some(recorded) = &agent.recorded {
        let held = match &recorded.observation {
            Observation::Lives { .. } => "living".to_string(),
            other => other.words(),
        };
        line.push_str(&format!("; recorded {held} at {}", clock(recorded.at)));
    }
    line
}

/// A time by the clock's seconds as its time of day, `09:41`, in UTC.
fn clock(at: Seconds) -> String {
    i64::try_from(at)
        .ok()
        .and_then(|at| chrono::DateTime::from_timestamp(at, 0))
        .map_or_else(|| at.to_string(), |at| at.format("%H:%M").to_string())
}

/// The day and time of day, `2026-12-24 09:41`, at which a message was sent,
/// in `zone`.
fn sent_at<Z: chrono::TimeZone>(at: Seconds, zone: &Z) -> String
where
    Z::Offset: std::fmt::Display,
{
    in_zone(at, zone, "%Y-%m-%d %H:%M")
}

/// `at` in `zone`, in the form `form`.
fn in_zone<Z: chrono::TimeZone>(at: Seconds, zone: &Z, form: &str) -> String
where
    Z::Offset: std::fmt::Display,
{
    i64::try_from(at)
        .ok()
        .and_then(|at| chrono::DateTime::from_timestamp(at, 0))
        .map_or_else(
            || at.to_string(),
            |at| at.with_timezone(zone).format(form).to_string(),
        )
}

/// The current agent's line: its identity, program, said to come from its
/// account where its account named it, account and state,
/// the account from the strategy, or the account a lost or hibernated
/// conversation's start ran under, its conversation's, or, where the
/// start's event names it, from the intent's affinity for the agent's
/// program, its mode as written with its layer, the entry it took of
/// a table and the value passed, where a layer gave one, its model as
/// written with its layer, and for a table the entry it took and the name
/// passed, where a layer gave one, and its effort as written with its
/// layer, the entry it took of a table, the value passed and the
/// account's variable that outranks it, by its name alone, where a layer
/// gave one
/// (a-model-and-an-effort-are-the-programs-own-words-passed-as-written).
fn agent_line(agent: &AgentStatus) -> String {
    let named_by_account = agent
        .settings
        .from
        .get("program")
        .is_some_and(|given| given.layer == Layer::Account);
    let mut line = if named_by_account {
        format!(
            "  agent {} ({}, from its account)",
            agent.identity, agent.program
        )
    } else {
        format!("  agent {} ({})", agent.identity, agent.program)
    };
    if let Some(account) = &agent.account {
        let from = match account.from {
            AccountFrom::Affinity => format!("from the affinity for {}", agent.program),
            AccountFrom::Strategy => "from the strategy".to_string(),
            AccountFrom::Conversation => "its conversation's".to_string(),
        };
        // Its pool with where it came from, the stream's or the host's,
        // and by its name alone where the start names no source
        // (status-gives-each-fact-of-each-place-with-where-it-came-from).
        let pool = match account.pool_from {
            Some(PoolFrom::Stream) => format!("the stream's pool {}", account.pool),
            Some(PoolFrom::Host) => format!("the host's pool {}", account.pool),
            None => account.pool.clone(),
        };
        line.push_str(&format!(
            " on the account {} of {pool} ({from})",
            account.name,
        ));
    }
    line.push_str(&format!(": {}", word(json!(agent.state))));
    if agent.state == AgentState::Waiting && agent.own_work == Reading::Yes {
        line.push_str(", its own work running");
    }
    if agent.past_limit {
        line.push_str(", past its limit");
    }
    if let Some(model) = &agent.model {
        line.push_str(&format!(
            ", on the model {} (from {})",
            model.name,
            word(json!(model.layer))
        ));
        if let Some(entry) = &model.entry {
            line.push_str(&format!(", the entry {entry}, passed as {}", model.passed));
        }
    }
    if let (Some(mode), Some(given)) = (&agent.mode, agent.settings.from.get("mode")) {
        line.push_str(&format!(
            ", in the mode {} (from {})",
            given.value,
            word(json!(given.layer))
        ));
        if let Some(entry) = &mode.entry {
            line.push_str(&format!(", its entry for {entry}"));
        }
        line.push_str(&format!(" passed as {}", mode.passed));
        if !mode.read_back {
            line.push_str(", not read back");
        }
    }
    if let Some(effort) = &agent.effort {
        line.push_str(&format!(
            ", at the effort {} (from {})",
            effort.word,
            word(json!(effort.layer)),
        ));
        match &effort.entry {
            Some(entry) => line.push_str(&format!(", the entry {entry}, passed as ")),
            None => line.push_str(" passed as "),
        }
        line.push_str(&effort.passed);
        if !effort.read_back {
            line.push_str(", not read back");
        }
        if let Some(variable) = &effort.outranked_by {
            line.push_str(&format!("; the account's {variable} outranks it"));
        }
    }
    line
}

/// Where the agent of a place of `kind` in `stream` opened: the session
/// with where it came from, its stream's word for its kind or its stage
/// naming the stream it opened in, its own, else the place's, and the kind
/// or the `<kind>.<stage>`, or the pane it opened beside; none where its
/// start names neither. Where the agent opened in a stream other than the
/// place's, as after a live control's move, the line ends naming the
/// stream it opened in
/// (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place,
/// each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened).
fn where_line(agent: &AgentStatus, stream: &str, kind: &str) -> Option<String> {
    let place_stream = stream;
    let stream = agent.stream.as_deref().unwrap_or(place_stream);
    let named_for = |session: &SessionHeld| {
        let name = session.name.as_deref()?;
        let named_for = match session.from {
            SessionFrom::StreamKind => format!("kind {kind}"),
            SessionFrom::StreamStage => format!("stage {kind}.{}", agent.stage),
            _ => return None,
        };
        Some(format!(
            "    in the session {name} (stream {stream}, {named_for})"
        ))
    };
    let line = match (&agent.session, &agent.settings.settings.beside) {
        (Some(session), _) => {
            named_for(session).or_else(|| Some(format!("    in {}", session_words(session))))
        }
        (None, Some(pane)) => Some(format!("    beside the pane {pane}")),
        (None, None) => None,
    }?;
    if stream == place_stream {
        return Some(line);
    }
    Some(format!("{line}, opened in the stream {stream}"))
}

/// The terminal the agent opened in, with where it came from; the host's
/// for a start that records none
/// (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened).
fn terminal_line(agent: &AgentStatus) -> String {
    match &agent.terminal {
        Some(terminal) => format!(
            "    its terminal {}, {}",
            terminal.profile,
            named_by(terminal.from)
        ),
        None => "    its terminal the host's".into(),
    }
}

/// Where a stream's multiplexer, view or terminal app came from.
fn named_by(from: NamedBy) -> &'static str {
    match from {
        NamedBy::Stream => "the stream's",
        NamedBy::Host => "the host's",
        NamedBy::Neither => "the default",
    }
}

/// A profile with where it came from: `printed (the host's)`.
fn profile_words(held: &ProfileHeld) -> String {
    format!("{} ({})", held.profile, named_by(held.from))
}

/// Where a stream's title came from.
fn title_from(from: TitleFrom) -> &'static str {
    match from {
        TitleFrom::Stream => "the stream's title",
        TitleFrom::StreamName => "the stream's name",
        TitleFrom::Session => "the session's name",
    }
}

/// A stream's display: its multiplexer, view, terminal app and title,
/// each with where it came from.
fn display_line(stream: &StreamStatus) -> String {
    format!(
        "    multiplexer {}, view {} ({}), terminal app {}, title \"{}\" ({})",
        profile_words(&stream.multiplexer),
        stream.view.view.name(),
        named_by(stream.view.from),
        profile_words(&stream.terminal_app),
        stream.title.title,
        title_from(stream.title.from)
    )
}

/// A session with where it came from: `the session work, the stream's
/// name`, or the terminal's own.
fn session_words(session: &SessionHeld) -> String {
    let Some(name) = &session.name else {
        return "the terminal's own session".into();
    };
    format!("the session {name}, {}", session_from(session.from))
}

/// Each session a stream names for its kinds and their stages, with each
/// kind and `<kind>.<stage>` it names it for and the layer naming it, then
/// each fault of those tables with the refusal it causes the starts that
/// read it (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place).
fn named_lines(stream: &StreamStatus) -> Vec<String> {
    let mut lines: Vec<String> = stream
        .sessions
        .iter()
        .map(|session| {
            format!(
                "    it names the session {} for {}",
                session.name,
                named_for(session)
            )
        })
        .collect();
    for fault in &stream.faults {
        lines.push(format!(
            "    it starts no stage that reads {}: {}",
            fault.table, fault.refused
        ));
    }
    lines
}

/// The kinds and stages a stream names a session for, each with its
/// layer: `the kind research (from managed) and the stage
/// release.review (from local)`.
fn named_for(session: &NamedSession) -> String {
    let kinds = session
        .kinds
        .iter()
        .map(|kind| format!("the kind {} (from {})", kind.name, word(json!(kind.layer))));
    let stages = session.stages.iter().map(|stage| {
        format!(
            "the stage {} (from {})",
            stage.name,
            word(json!(stage.layer))
        )
    });
    let named: Vec<String> = kinds.chain(stages).collect();
    and_list(&named)
}

/// `items` as a person reads a list: `a`, `a and b`, `a, b and c`.
fn and_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Where a standing agent lives and what its stream's terminal found of
/// it: `the standing agent madswan-planner in the session madswan (the
/// entry's), found waiting`; none of its name there, several, or why the
/// terminal could not read.
fn standing_words(standing: &StandingStatus) -> String {
    let session = match &standing.session.name {
        Some(name) => {
            let from = match standing.session.from {
                SessionFrom::Role => "the entry's".to_string(),
                SessionFrom::Stream => format!("the stream {}'s", standing.stream),
                SessionFrom::StreamName => format!("the stream {}'s name", standing.stream),
                from => session_from(from).to_string(),
            };
            format!("the session {name} ({from})")
        }
        None => format!(
            "the terminal's own session (the stream {}'s)",
            standing.stream
        ),
    };
    let found = match &standing.found {
        StandingFound::One { state, .. } => format!("found {}", word(json!(state))),
        StandingFound::None => "none of that name there".to_string(),
        StandingFound::Several { count } => {
            format!("{count} of that name there, so none takes a notice")
        }
        StandingFound::Unread { reason } => format!("not read: {reason}"),
    };
    format!(
        "the standing agent {} in {session}, {found}",
        standing.agent
    )
}

/// How many ends stand pending for an address: `nothing pending`, `1 end
/// pending`, `3 ends pending`.
fn pending_words(count: usize) -> String {
    match count {
        0 => "nothing pending".to_string(),
        1 => "1 end pending".to_string(),
        count => format!("{count} ends pending"),
    }
}

/// Where a session's name came from.
fn session_from(from: SessionFrom) -> &'static str {
    match from {
        SessionFrom::Launch => "the launch's",
        SessionFrom::StreamStage => "the stream's for its stage",
        SessionFrom::StreamKind => "the stream's for its kind",
        SessionFrom::Stream => "the stream's",
        SessionFrom::StreamName => "the stream's name",
        SessionFrom::Own => "the terminal's own",
        SessionFrom::Role => "the entry's",
    }
}

/// A stream's threshold on its pool's accounts and, under it, each
/// account of the pool it holds past, with the window and until when;
/// where the stream has no pool, that its agents run under no account;
/// nothing where it states no threshold
/// (a-stream-may-hold-its-own-threshold-below-its-pools).
fn threshold_lines(stream: &StreamStatus) -> Vec<String> {
    let Some(threshold) = stream.threshold else {
        return vec![];
    };
    let mut lines = vec![match &stream.pool {
        Some(pool) => format!("    threshold {threshold}% on the pool {pool}"),
        None => format!("    threshold {threshold}%, its agents under no account"),
    }];
    for past in &stream.past {
        lines.push(format!(
            "      {} past it in {} until {}",
            past.account, past.window, past.until
        ));
    }
    lines
}

/// A pool's lines: its strategy and threshold, then each account's
/// program, agents running, bound and the time it is spent until, under
/// it its configuration home, or why it cannot be read, the words in
/// which no reset was read where that time is the hour, or the window of
/// its reading whose reset that time is, with those words, its reading, why
/// the host's reading was not read, and what holds it past its threshold
/// and until when. The home is the one path it gives, and never a
/// reading's (status-names-each-accounts-configuration-home,
/// an-account-past-its-threshold-takes-no-new-start,
/// a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another,
/// a-held-seat-takes-no-start-before-the-reset-its-reading-names).
fn pool_lines(pool: &PoolStatus) -> Vec<String> {
    let mut lines = vec![format!(
        "  pool {}, {}, threshold {}%:",
        pool.name,
        pool.strategy.name(),
        pool.threshold
    )];
    for account in &pool.accounts {
        let mut line = match account.bound {
            Some(bound) => format!(
                "    {} ({}): {} agents running of {bound}",
                account.name, account.program, account.running
            ),
            None => format!(
                "    {} ({}): {} agents running, no bound of its own",
                account.name, account.program, account.running
            ),
        };
        if let Some(until) = account.spent_until {
            line.push_str(&format!(", spent until {until}"));
        }
        lines.push(line);
        // The starts behind its agents running, by place and stage
        // (a-start-holds-room-only-while-its-agent-lives).
        if !account.holding.is_empty() {
            let holding: Vec<String> = account
                .holding
                .iter()
                .map(|start| format!("{} {}", folder_of(&start.place.0), start.stage))
                .collect();
            lines.push(format!("      holding {}", holding.join(", ")));
        }
        if let Some(home) = &account.home {
            lines.push(format!("      configuration home {home}"));
        }
        if let Some(words) = &account.home_unread {
            lines.push(format!("      no configuration home: {words}"));
        }
        if let Some(words) = &account.spent_unread {
            lines.push(format!("      spent an hour: no reset read in \"{words}\""));
        }
        if let Some(held) = &account.spent_window {
            lines.push(format!(
                "      spent until its reading's reset in {}: no reset read in \"{}\"",
                held.window, held.words
            ));
        }
        if let Some(reading) = &account.reading {
            lines.push(format!("      {}", reading_line(reading)));
        }
        if let Some(words) = &account.usage_unread {
            lines.push(format!("      the host's reading not read: {words}"));
        }
        if let Some(past) = &account.past {
            lines.push(format!(
                "      past its threshold in {} until {}",
                past.window, past.until
            ));
        }
    }
    lines
}

/// A reading's age in its largest whole unit and the next: `40s`, `20m`,
/// `1h 5m`, `2d 3h`.
fn age(seconds: Seconds) -> String {
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60);
    match seconds {
        0..60 => format!("{seconds}s"),
        60..3600 => format!("{minutes}m"),
        3600..86_400 if minutes == 0 => format!("{hours}h"),
        3600..86_400 => format!("{hours}h {minutes}m"),
        _ if hours == 0 => format!("{days}d"),
        _ => format!("{days}d {hours}h"),
    }
}

/// An account's reading as a person reads it: each window's use and
/// reset, or, where its reset has passed, when it reset and that no
/// reading has come since, then when it was taken, from which agent or
/// from the host's reading, and how long ago, stale where it is not
/// fresh; or why there is none
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
fn reading_line(reading: &ReadingStatus) -> String {
    match reading {
        ReadingStatus::Read {
            read_at,
            age: old,
            agent,
            host,
            fresh,
            windows,
            ..
        } => {
            let from = if *host {
                "the host's reading".to_string()
            } else {
                agent.clone()
            };
            let mut parts: Vec<String> = windows
                .iter()
                .map(|window| match window.resets_at {
                    Some(resets_at) if window.reset => {
                        format!("{} reset at {resets_at}, no reading since", window.name)
                    }
                    Some(resets_at) => format!(
                        "{} {}% (resets {resets_at})",
                        window.name,
                        percentage(window.used)
                    ),
                    None => format!("{} {}%", window.name, percentage(window.used)),
                })
                .collect();
            parts.push(if *fresh {
                format!("taken at {read_at} from {from}, {} ago", age(*old))
            } else {
                format!("stale, taken at {read_at} from {from}, {} ago", age(*old))
            });
            parts.join(" · ")
        }
        ReadingStatus::Unread { unread } => format!("no reading: {unread}"),
    }
}

/// A stage's line, a repeating one named with its group's place among
/// the change's groups, `code 2/3`, and the group it names; then each
/// line its end carries of what it made
/// (a-stage-records-what-it-makes-and-flume-carries-it-as-written).
fn stage_lines(stage: &StageStatus) -> Vec<String> {
    // An exit that its kind took reads as the exit and where it went, never
    // as a failure
    // (a-command-stages-failure-goes-on-only-where-its-kind-reads-it).
    let ran = stage.end.as_ref().and_then(|end| end.ran.as_ref());
    let mut line = format!(
        "  stage {}: {}, started {} times",
        stage.label(),
        ran.and_then(Ran::taken)
            .unwrap_or_else(|| word(json!(stage.state))),
        stage.starts
    );
    if let Some(group) = &stage.group {
        line.push_str(&format!(
            ", on {}",
            group_name(group.number.as_deref(), group.title.as_deref())
        ));
    }
    if let Some(end) = &stage.end {
        if let Some(head) = &end.head {
            line.push_str(&format!(", ended at {head}"));
        }
        if let Some(addressee) = &end.addressee {
            line.push_str(&format!(", {}", to_role(end.needs, addressee)));
        }
        if let Some(words) = &end.words {
            line.push_str(&format!(", saying: {words}"));
        }
    }
    if let Some(part) = &stage.refused_part {
        line.push_str(&format!(", refused for want of {part}"));
    }
    if let Some(setting) = &stage.refused_setting {
        line.push_str(&format!(", refused: {setting}"));
    }
    let mut lines = vec![line];
    if let Some(waits) = &stage.waits {
        lines.push(format!("    waits: {}", wait_words(waits)));
    }
    lines.extend(hibernation_lines(stage));
    lines.extend(round_lines(stage));
    for answer in &stage.answers {
        lines.push(answer_line(answer));
    }
    for made in stage.end.iter().flat_map(|end| &end.made) {
        let line = match made {
            Made::Thing(thing) => json!(thing).to_string(),
            Made::Text(text) => text.clone(),
        };
        lines.push(format!("    made: {line}"));
    }
    lines
}

/// Where a place's priority came from, as a person reads it
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
fn priority_from_words(from: &PriorityHeld) -> String {
    match (from.from, &from.control) {
        (PriorityFrom::Launch, _) => "from its launch".into(),
        (PriorityFrom::Offer, _) => "from an offer".into(),
        (PriorityFrom::Origin, _) => "from the place it was launched for".into(),
        (PriorityFrom::Role, _) => "from its role's entry".into(),
        (PriorityFrom::Caller, _) => "from a caller's change".into(),
        (PriorityFrom::Control, Some(id)) => format!("from the live control {id}"),
        (PriorityFrom::Control, None) => "from a live control".into(),
    }
}

/// The one reason that holds a stage that waits to start, as a person
/// reads it: its caller's retry, as its kind says; its place's readiness, with the step
/// that failed; or the host's, as its entry in the queue words it
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
fn wait_words(waits: &StageWait) -> String {
    let with = |head: &str, words: &Option<String>| match words {
        Some(words) => format!("{head}: {words}"),
        None => head.to_string(),
    };
    match waits {
        StageWait::Caller { .. } => "its caller's retry, as its kind says".into(),
        StageWait::Readiness { words, .. } => with("its readiness, on its caller's retry", words),
        StageWait::Context { words, .. } => format!("its caller: {words}"),
        StageWait::Host { wants, .. } => wants.words(),
    }
}

/// The elaboration that a place runs, in the person's form: its id and how it
/// stands, the versions that wait on the person, each answer that its agent was
/// not told of yet, and why its rounds could not be read
/// (an-elaboration-stays-open-until-it-is-closed).
fn elaboration_lines(of: &flume_core::ElaborationStatus) -> Vec<String> {
    let mut line = format!("  runs the elaboration {}: {}", of.id, of.words());
    if !of.waiting.is_empty() {
        line.push_str(&format!(", with {} waiting", of.waiting.join(", ")));
    }
    if let (flume_core::ElaborationStands::Closed, Some(at)) = (of.stands, of.since) {
        line.push_str(&format!(" at {}", flume_seams::rfc3339_of(at)));
    }
    let mut lines = vec![line];
    if !of.passed_over.is_empty() {
        lines.push(format!(
            "    passed over at the close: {}",
            of.passed_over.join(", ")
        ));
    }
    if let Some(owed) = &of.owed {
        lines.push(format!("    {owed}"));
    }
    for act in &of.untold {
        let by = act.person.as_deref().unwrap_or("its author");
        lines.push(format!(
            "    not told yet: {} {} by {by}",
            act.versions.join(", "),
            act.act.replace('_', " "),
        ));
    }
    if let Some(unread) = &of.unread {
        lines.push(format!("    its rounds could not be read: {unread}"));
    }
    lines
}

/// The person's round a stage waits on, in the person's form: its origin
/// and since when, the versions that wait, and the words of the last read
/// that could not run
/// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
fn round_lines(stage: &StageStatus) -> Vec<String> {
    let Some(round) = &stage.round else {
        return vec![];
    };
    let waiting = match round.waiting.as_slice() {
        [] => String::new(),
        [one] => format!(": {one} waits"),
        many => format!(": {} wait", many.join(", ")),
    };
    let mut lines = vec![match round.ended {
        Some(ended) => format!(
            "    idle since {ended}, the round on {} answered",
            round.origin
        ),
        None => format!(
            "    waits on the person's round on {} since {}{waiting}",
            round.origin, round.since
        ),
    }];
    if let Some(unread) = &round.unread {
        lines.push(format!("    the round's last read could not run: {unread}"));
    }
    lines
}

/// A stage's hibernation in the person's form: its hibernate time with its
/// layer where its kind hibernates it, since when it hibernates and why,
/// with the account it ran under, and each resume of its current start,
/// when, by what, its agent and whether it carried its conversation
/// (a-resume-goes-on-with-the-hibernating-stages-own-session).
fn hibernation_lines(stage: &StageStatus) -> Vec<String> {
    let mut lines = vec![];
    if stage.hibernates {
        lines.push(match &stage.hibernate_after {
            Some(given) => format!(
                "    hibernates once idle {} (from {})",
                given.value,
                word(json!(given.layer))
            ),
            None => "    hibernates".to_string(),
        });
    }
    if let Some(held) = &stage.hibernated {
        let account = held
            .account
            .as_ref()
            .map(|account| format!(", its session kept under {account}"))
            .unwrap_or_default();
        lines.push(format!(
            "    hibernating since {}, {}{account}",
            held.since,
            word(json!(held.why))
        ));
    }
    for resume in &stage.resumes {
        let carried = match (&resume.conversation.why, resume.conversation.carried) {
            (None, true) => format!(
                "carries the conversation of start {}",
                resume.conversation.from
            ),
            (why, _) => format!(
                "starts afresh after start {}: {}",
                resume.conversation.from,
                why.as_deref().unwrap_or("its conversation stayed behind")
            ),
        };
        let words = resume
            .words
            .as_ref()
            .map(|words| format!(", given: {words}"))
            .unwrap_or_default();
        lines.push(format!(
            "    resumed at {} by {} as {}: {carried}{words}",
            resume.at,
            word(json!(resume.by)),
            resume.identity
        ));
    }
    lines
}

/// An answer a stage's start took in its session: the act it came by,
/// who gave it where it named one, when it was received, and the question
/// then the answer.
fn answer_line(answer: &SessionAnswer) -> String {
    let from = given_by(&answer.answer, "from");
    let received = answer
        .answer
        .session
        .map(|handed| format!(", received at {}", handed.received_at))
        .unwrap_or_default();
    if answer.answer.asks_back() {
        return format!(
            "    asked back{from}{received}: asked {}; asked back {}",
            answer.question.as_deref().unwrap_or_default(),
            answer.answer.words
        );
    }
    format!(
        "    answered by {}{from}{received}: asked {}; answered {}",
        word(json!(answer.answer.act)),
        answer.question.as_deref().unwrap_or_default(),
        answer.answer.words
    )
}

/// Who gave `answer`, after `word`, where it named one; where it was typed,
/// for one that the agent recorded; and nothing else.
fn given_by(answer: &AnswerHeld, word: &str) -> String {
    match (&answer.typed, &answer.by) {
        (Some(_), _) => format!(" {word} {}", answer.giver()),
        (None, Some(by)) => format!(" {word} {by}"),
        (None, None) => String::new(),
    }
}

/// A stop-short's answer on its end's line: when it was taken, who gave
/// it where it named one, the act it came by, whether it named the key,
/// and its words.
fn answered_words(answer: &AnswerHeld) -> String {
    let by = given_by(answer, "by");
    if answer.asks_back() {
        return format!("asked back at {}{by}: {}", answer.at, answer.words);
    }
    let keyed = if answer.key.is_some() {
        " naming its key"
    } else {
        ""
    };
    format!(
        "answered at {}{by}, by a {}{keyed}: {}",
        answer.at,
        word(json!(answer.act)),
        answer.words
    )
}

/// A repository's binding, its merge queue and each kind flume would run
/// there, as status reads them
/// (status-reads-a-repositorys-binding-as-it-holds-its-default-branch-and-fetches-nothing).
fn repository_lines(status: &RepositoryStatus) -> Vec<String> {
    let mut lines = vec![format!("repository {}", status.repository)];
    match &status.binding {
        BindingHeld::Read {
            branch,
            revision,
            from,
            declaration,
            binding,
        } => {
            let from = match from {
                HeldFrom::Origin => "origin as last fetched",
                HeldFrom::Local => "its own branch",
            };
            let declaration = declaration.as_deref().unwrap_or("no declaration");
            lines.push(format!(
                "  binding: read at {branch} ({revision}, {from}) from {declaration}"
            ));
            let named = |seam: &str, profile: &Option<String>| match profile {
                Some(profile) => format!("    {seam}: {profile}"),
                None => format!("    {seam}: none"),
            };
            lines.push(named("place", &binding.place));
            lines.push(named("change", &binding.change));
            lines.push(named("merge_queue", &binding.merge_queue));
        }
        BindingHeld::CouldNotRead { reason } => {
            lines.push(format!("  binding: could not be read: {reason}"));
        }
    }
    lines.extend(copies_lines(status.copies.as_ref(), "  "));
    lines.extend(last_read_line(status.last_read.as_ref(), "  "));
    let queue = &status.merge_queue;
    lines.push(match (&queue.profile, queue.ready, &queue.words) {
        (Some(profile), true, _) => format!("  merge queue: {profile}, ready"),
        (_, _, Some(words)) => format!("  merge queue: not ready: {words}"),
        (_, _, None) => "  merge queue: not ready".to_string(),
    });
    lines.extend(status.context.iter().map(context_source_line));
    if let Some(why) = &status.context_unread {
        lines.push(format!("  context: could not be read: {why}"));
    }
    lines.push("  kinds:".to_string());
    for kind in &status.kinds {
        let lands = match kind.lands {
            Some(true) => "lands",
            Some(false) => "does not land",
            None => "unread",
        };
        lines.push(match &kind.refused {
            Some(words) => format!("    {} {lands}; refused: {words}", kind.kind),
            None => format!("    {} {lands}", kind.kind),
        });
    }
    lines
}

/// A source of context: what gives it, the program that its name finds, the
/// file that sets it, and the host's file that it stands over
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
fn context_source_line(source: &ContextSourceStatus) -> String {
    let gives = match (&source.file, source.run.first(), &source.program) {
        (Some(file), ..) => format!("the file {file}"),
        (None, Some(_), Some(program)) => format!("{}, running {program}", source.run.join(" ")),
        (None, Some(name), None) => format!(
            "{}, and no program {name} is found in the login environment",
            source.run.join(" ")
        ),
        (None, None, _) => "nothing".to_string(),
    };
    let set = source.set_in.as_deref().unwrap_or("an unknown file");
    let over = source.over.as_ref();
    let over = over.map_or(String::new(), |file| {
        format!(", over the one set in {file}")
    });
    format!("  context {}: {gives}; set in {set}{over}", source.name)
}

/// The host's facts, with what its terminal's configuration lacks for
/// flume's plugin under the line naming the watch.
fn host_lines(host: &HostStatus) -> Vec<String> {
    let mut lines = vec![match (host.bound, host.room) {
        (Some(bound), Some(room)) => format!(
            "host: {} agents running of {bound}, room for {room}",
            host.running
        ),
        _ => format!("host: {} agents running, no bound", host.running),
    }];
    for queued in &host.queue {
        lines.push(format!("  {}", queued_line(queued)));
    }
    for UnreadPlace { place, reason } in &host.unread_places {
        lines.push(format!("  the place {place} cannot be read: {reason}"));
    }
    for offer in &host.waiting_offers {
        lines.push(format!(
            "  lease {} of the launch {} waits, looked at again {}: {}",
            offer.lease,
            offer.launch_id,
            flume_core::looks_again(),
            offer.reason
        ));
    }
    // Each drive's notes, after the host's queue
    // (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
    for notes in &host.notes {
        lines.extend(notes_lines(notes));
    }
    for stream in &host.streams {
        let room = match (stream.bound, stream.room) {
            (Some(bound), Some(room)) => format!(
                "{} agents running of {bound}, room for {room}",
                stream.running
            ),
            _ => format!("{} agents running, no bound of its own", stream.running),
        };
        lines.push(format!(
            "  stream {}, priority {}: {room}",
            stream.name, stream.priority
        ));
        let known_as = stream
            .known_as
            .as_ref()
            .map(|name| {
                let terminal = &stream.multiplexer.profile;
                format!(", which {terminal} knows as {name}")
            })
            .unwrap_or_default();
        lines.push(format!(
            "    its agents open in {}{known_as}",
            session_words(&stream.session)
        ));
        lines.extend(named_lines(stream));
        lines.push(display_line(stream));
        lines.extend(stream.answerer.as_ref().map(answerer_line));
        lines.extend(threshold_lines(stream));
        lines.extend(stream.controls.iter().map(controls_line));
        lines.extend(label_lines(stream));
        for queued in &stream.queue {
            lines.push(format!("    {}", queued_line(queued)));
        }
        for waiting in &stream.waiting_on_caller {
            lines.push(format!("    {}", caller_wait_line(&stream.name, waiting)));
        }
    }
    for pool in &host.pools {
        lines.extend(pool_lines(pool));
    }
    lines.extend(
        flume_core::computer_lines(host.computer.as_ref(), host.kinds_taken.as_deref())
            .iter()
            .map(|words| format!("  {words}")),
    );
    for source in &host.sources {
        lines.extend(source_lines(source));
    }
    lines.extend(configuration_lines(&host.configuration));
    for kept in &host.terminal_kept {
        lines.push(format!("  the terminal keeps {kept}"));
    }
    for terminal in host.terminals.iter().skip(1) {
        let name = terminal.profile.as_deref().unwrap_or("the host's own");
        for kept in &terminal.kept {
            lines.push(format!("  the terminal {name} keeps {kept}"));
        }
    }
    for address in &host.addresses {
        if let Some(standing) = &address.standing {
            lines.push(format!(
                "  {}: {}; {}",
                address.address,
                standing_words(standing),
                pending_words(address.pending.len())
            ));
            for end in &address.pending {
                lines.push(format!("    {}: {}", end.place, end.what));
            }
            lines.extend(address_messages_lines(address));
            continue;
        }
        let run = match (&address.run, &address.role, &address.carried) {
            (Some(run), _, _) => format!("its run {run}"),
            (None, Some(role), _) => {
                format!(
                    "no run; it wakes {} in {}",
                    role.run.kind, role.run.repository
                )
            }
            (None, None, Some(carried)) => format!(
                "no run; {} declares it carried, its run on another host",
                carried.source
            ),
            (None, None, None) => match &address.wakes_nothing {
                Some(why) => format!("no run; it wakes nothing: {why}"),
                None => "no run; no source declares it".to_string(),
            },
        };
        lines.push(format!(
            "  {} ends pending for {}, {run}",
            address.pending.len(),
            address.address
        ));
        if let Some(role) = &address.standing_role {
            let since = role
                .hibernating_since
                .map(|since| format!(", hibernating since {since}"))
                .unwrap_or_default();
            lines.push(format!(
                "    its standing role's place {}{since}",
                role.place
            ));
        }
        for end in &address.pending {
            lines.push(format!("    {}: {}", end.place, end.what));
        }
        if let Some(unwoken) = &address.unwoken {
            lines.push(format!("    not woken: {unwoken}"));
        }
        if let Some(stall) = &address.stalled {
            lines.push(format!(
                "    its run {} {}, which reached no one",
                stall.place, stall.what
            ));
        }
        lines.extend(address_messages_lines(address));
    }
    lines.push(watch_line(host));
    for setup in &host.terminal_setup {
        lines.push(format!("    {setup}"));
    }
    for end in &host.expired {
        let never = if end.known { "" } else { ", never confirmed" };
        lines.push(format!(
            "  expired: {} {} for {} since {}{never}; confirm: {}",
            end.place,
            end.key,
            end.recipient,
            end.expires_at,
            flume_core::confirm_command(&end.recipient, &[end.delivery.as_str()])
        ));
    }
    for message in &host.undelivered {
        let told = if message.told {
            "its sender told"
        } else {
            "its sender not told"
        };
        let expired = if message.expired { ", expired" } else { "" };
        lines.push(format!(
            "  undelivered at {}: {} from {}: {}; {told}{expired}; confirm: {}",
            message.address,
            message.key,
            message.from.as_deref().unwrap_or("no one named"),
            message.line,
            message.confirm
        ));
    }
    lines
}

/// A message at an agent's address: its key, who sent it, its first line,
/// and its state: when one that waits was sent and that it waits until its
/// agent confirms it, what it waits on, when its last notice was posted,
/// when and by what its agent read it, when it was confirmed, and whether
/// it is expired. Each time is in the reader's own zone
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
fn message_line(message: &flume_core::PendingMessage) -> String {
    message_line_in(message, &chrono::Local)
}

/// [`message_line`], with its times in `zone`.
fn message_line_in<Z: chrono::TimeZone>(message: &flume_core::PendingMessage, zone: &Z) -> String
where
    Z::Offset: std::fmt::Display,
{
    let clock = |at: Seconds| in_zone(at, zone, "%H:%M");
    let mut state: Vec<String> = vec![];
    if let Some(until) = message.waits_until {
        state.push(format!("sent at {}", sent_at(message.at, zone)));
        state.push(match until {
            MessageWaitsUntil::Confirmed => "waits until its agent confirms it".to_string(),
        });
    }
    if message.state == MessageState::Waiting {
        state.push(match message.waits {
            Some(waits) => format!("waiting: {}", message_waits_words(waits, clock)),
            None => "waiting".to_string(),
        });
    }
    if let Some(at) = message.noticed_at {
        state.push(format!("noticed at {}", clock(at)));
    }
    if let Some(read) = &message.read {
        state.push(format!(
            "read at {} by {}",
            clock(read.at),
            word(json!(read.by))
        ));
    }
    if message.state == MessageState::Confirmed {
        state.push(format!("confirmed at {}", clock(message.since)));
    }
    if message.expired {
        state.push("expired".to_string());
    }
    format!(
        "{} from {}: {}; {}",
        message.key,
        message.from.as_deref().unwrap_or("no one named"),
        message.line,
        state.join(", ")
    )
}

/// What a message that no notice covered waits on, in words, its time as
/// `clock` gives it.
fn message_waits_words(waits: MessageWaits, clock: impl Fn(Seconds) -> String) -> String {
    match waits {
        MessageWaits::NextSettle => "the next settle gives the notice".to_string(),
        MessageWaits::NextNotice { at } => format!("the next notice is due at {}", clock(at)),
        MessageWaits::NextSession => "its agent's next session is given it".to_string(),
        MessageWaits::Prompt => "its agent has yet to receive its prompt".to_string(),
        MessageWaits::Answer => "its stage waits on an answer".to_string(),
        MessageWaits::Work => "its agent works".to_string(),
        MessageWaits::Question => "its agent asks a person".to_string(),
    }
}

/// Under a role's address, each message pending at it, with its key, who
/// sent it, its first line and its state, and each place whose work is not over that reports to it, by `<kind>--<name>`
/// (a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
fn address_messages_lines(address: &flume_core::AddressStatus) -> Vec<String> {
    let mut lines = vec![];
    if !address.messages.is_empty() {
        lines.push("    messages:".to_string());
    }
    for message in &address.messages {
        lines.push(format!("      {}", message_line(message)));
    }
    if !address.reporting.is_empty() {
        let places: Vec<String> = address
            .reporting
            .iter()
            .map(|place| {
                std::path::Path::new(&place.0).file_name().map_or_else(
                    || place.0.clone(),
                    |name| name.to_string_lossy().into_owned(),
                )
            })
            .collect();
        lines.push(format!("    reporting: {}", places.join(", ")));
    }
    lines
}

/// Under an end, each of its recipients: pending, when its last notice was
/// posted, and expired since when
/// where its span passed; delivered by its position and when the position
/// passed it; or keeping its own position
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
/// A name that no recipient ever confirmed under is said so
/// (an-answer-of-what-is-pending-says-whether-the-readers-name-is-known).
fn recipient_lines(end: &flume_core::EndStatus) -> Vec<String> {
    let mut lines = vec![];
    for owed in &end.owed {
        let expired = match (owed.expired, end.expires_at) {
            (true, Some(at)) => format!(", expired since {at}"),
            (true, None) => ", expired".to_string(),
            (false, _) => String::new(),
        };
        let never = if owed.known { "" } else { ", never confirmed" };
        let noticed = owed
            .noticed_at
            .map(|at| format!(", noticed at {}", clock(at)))
            .unwrap_or_default();
        lines.push(format!(
            "    {}: pending{noticed}{expired}{never}",
            owed.recipient
        ));
    }
    for confirmed in &end.confirmed {
        lines.push(format!(
            "    {}: delivered by its position at {}",
            confirmed.recipient, confirmed.at
        ));
    }
    for own in &end.own {
        lines.push(format!("    {own}: keeps its own position"));
    }
    lines
}

/// How `recipient` confirms the end: `; confirm: flume confirm
/// --recipient <recipient> <key>`, none where the end has no delivery
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
fn confirm_words(end: &flume_core::EndStatus, recipient: &str) -> String {
    end.delivery
        .as_ref()
        .map(|key| {
            format!(
                "; confirm: {}",
                flume_core::confirm_command(recipient, &[key.as_str()])
            )
        })
        .unwrap_or_default()
}

/// Whether a caller keeps watch over the host, with its bound and when
/// its newest settle began, or since when none has, each saying which
/// places settle: the places where something is pending
/// (a-settle-reads-only-the-places-where-something-is-pending).
fn watch_line(host: &HostStatus) -> String {
    match (host.watch, host.watch_lapsed) {
        (HostWatch::Bound { seconds }, _) => format!(
            "  a caller keeps watch: the places where something is pending settle every {}, last at {}",
            duration(seconds),
            host.watch_settled
                .map_or_else(|| "an unknown time".to_string(), |at| at.to_string())
        ),
        (HostWatch::None, Some(lapsed)) => format!(
            "  no caller keeps watch since {lapsed}: the places where something is pending settle at each command of flume's that acts"
        ),
        (HostWatch::None, None) => {
            "  no caller keeps watch: the places where something is pending settle at each command of flume's that acts"
                .into()
        }
    }
}

/// The copies of a repository beside a base, a head or a binding, a line
/// each at `indent`: its remote, how long ago its last answered fetch
/// began, or that none was, and a refusal that stands; or why they could
/// not be read; nothing where no merge queue keeps them
/// (a-host-fetches-only-for-an-act-even-under-load). The guard's refusal
/// of a call to a remote prints them alike
/// (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs).
pub(crate) fn copies_lines(copies: Option<&CopiesStatus>, indent: &str) -> Vec<String> {
    match copies {
        None => vec![],
        Some(CopiesStatus::CouldNotRead(words)) => {
            vec![format!("{indent}copies: could not be read: {words}")]
        }
        Some(CopiesStatus::Read(copies)) => copies
            .iter()
            .map(|copy| {
                let fetched = match (&copy.began, copy.age) {
                    (Some(began), Some(age)) => {
                        format!("fetched {} ago, at {began}", age_words(age))
                    }
                    (Some(began), None) => format!("fetched at {began}"),
                    (None, _) => "never fetched".to_string(),
                };
                let refused = copy
                    .refused
                    .as_ref()
                    .map(|words| format!("; refused since: {words}"))
                    .unwrap_or_default();
                format!("{indent}copy of {}: {fetched}{refused}", copy.remote)
            })
            .collect(),
    }
}

/// The line, at `indent`, that says the merge queue's part of a place, a
/// checkout or a repository is as last read, how long ago, and why none is
/// newer; none where it was read for the ask
/// (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).
fn last_read_line(last_read: Option<&LastReadStatus>, indent: &str) -> Option<String> {
    let read = last_read?;
    Some(format!(
        "{indent}the merge queue's part is as last read {} ago: {}",
        age_words(read.age),
        read.words
    ))
}

/// The line that says when the facts of a place whose work is over were read,
/// `as read at 2:10 PM` in the zone of `now`, and the day too where that was
/// another one, so nobody takes them for the present
/// (flume-host-answers-status-from-the-status-it-keeps).
fn read_at_line<Z: chrono::TimeZone>(at: Seconds, now: &chrono::DateTime<Z>) -> String
where
    Z::Offset: std::fmt::Display,
{
    const DAY: &str = "%Y-%m-%d";
    let zone = now.timezone();
    let time = in_zone(at, &zone, "%-I:%M %p");
    let day = in_zone(at, &zone, DAY);
    if day == now.format(DAY).to_string() {
        format!("  as read at {time}")
    } else {
        format!("  as read at {time} on {day}")
    }
}

/// An age in a whole unit a reader takes in at a glance: seconds under
/// two minutes, minutes under two hours, and hours after.
fn age_words(seconds: Seconds) -> String {
    match seconds {
        0..120 => format!("{seconds}s"),
        120..7200 => format!("{}m", seconds / 60),
        _ => format!("{}h", seconds / 3600),
    }
}

/// A duration in its largest whole unit, as `flume wait --timeout` and
/// `flume settle --every` take one: `2m`, `1h`, `90s`.
fn duration(seconds: Seconds) -> String {
    match seconds {
        0 => "0s".into(),
        _ if seconds.is_multiple_of(3600) => format!("{}h", seconds / 3600),
        _ if seconds.is_multiple_of(60) => format!("{}m", seconds / 60),
        _ => format!("{seconds}s"),
    }
}

/// A start whose agent began without its settings, each variable by its
/// name alone, and a mode that differed by the mode asked and the mode
/// begun (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
fn unsettled_line(unsettled: &UnsettledStart) -> String {
    format!(
        "  without its settings: {}'s start {} began at {} {}, and was not taken as its stage's agent",
        unsettled.stage,
        unsettled.start,
        unsettled.at,
        unsettled.unsettled.words()
    )
}

/// Whether the current agent carries the conversation of its stage's
/// start whose agent stopped at its account's usage limit, was lost or
/// hibernated, the last two said, or why not, naming no path.
fn conversation_line(conversation: &Conversation) -> String {
    let lost = match conversation.cause {
        CarryCause::Lost => ", lost",
        CarryCause::Hibernated => ", hibernated",
        CarryCause::Spent => "",
    };
    match &conversation.why {
        None if conversation.carried => {
            format!(
                "    carries the conversation of start {}{lost}",
                conversation.from
            )
        }
        why => format!(
            "    starts afresh after start {}{lost}: {}",
            conversation.from,
            why.as_deref().unwrap_or("its conversation stayed behind")
        ),
    }
}

/// The agent of a conversation's stage read lost that the terminal
/// brought back in its last start's pane, left there
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
const LEFT_IN_PANE: &str = "    brought back by the terminal in its start's pane after its stage was lost, and left there: flume sends it nothing, and only its caller's stop, drop or done ends it";

/// The agents that have the amendment, or that none has it and what it waits
/// for.
pub(super) fn amendment_goes(held: &AmendmentStatus) -> String {
    let agents = held.agents.iter().map(|agent| {
        let by = match agent.by {
            AmendmentBy::Message => "a message",
            AmendmentBy::Prompt => "its prompt",
        };
        format!("{} {} by {by}", agent.stage, agent.run)
    });
    let agents: Vec<String> = agents.collect();
    match (agents.is_empty(), &held.waits_for) {
        (false, _) => format!("had by {}", agents.join(", ")),
        (true, Some(waits)) => format!("no agent has it: {}", waits.words()),
        (true, None) => "no agent has it".into(),
    }
}

/// Each amendment of the place in the order kept: its id, the first line of
/// the unit's new words, and the agents that have it or what it waits for
/// (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session).
fn amendment_lines(place: &PlaceStatus) -> Vec<String> {
    let line = |(of, held): (&Amendment, &AmendmentStatus)| {
        let first = of.words.lines().find(|line| !line.trim().is_empty());
        format!(
            "  amendment {}: {}; {}",
            of.id,
            first.unwrap_or_default().trim(),
            amendment_goes(held)
        )
    };
    place
        .amendments
        .iter()
        .zip(&place.amendments_held)
        .map(line)
        .collect()
}

/// A start that carried its stage's conversation and did not begin, with
/// what happened, and its stage started afresh
/// (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
fn uncarried_line(uncarried: &UncarriedStart) -> String {
    format!(
        "  carried and not begun: {}'s start {} at {}: {}, and its stage started afresh",
        uncarried.stage, uncarried.start, uncarried.at, uncarried.words
    )
}

/// A stage waiting for room, with its stream, its label where it has
/// one, its priority and the one reason that holds it
/// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it,
/// status-gives-each-fact-of-each-place-with-where-it-came-from).
fn queued_line(queued: &Queued) -> String {
    let label = queued
        .label
        .as_ref()
        .map(|label| format!(" as {label}"))
        .unwrap_or_default();
    format!(
        "waiting for room: {}'s {} in {}{label}, priority {}, waits: {}",
        queued.place,
        queued.stage,
        queued.stream,
        queued.priority,
        queued.wants.words()
    )
}

/// A stage of the stream `stream` that waits on its caller's word, with
/// its label where it has one, its priority and the one reason that holds
/// it (status-gives-each-fact-of-each-place-with-where-it-came-from).
fn caller_wait_line(stream: &str, waiting: &CallerWait) -> String {
    let label = waiting
        .label
        .as_ref()
        .map(|label| format!(" as {label}"))
        .unwrap_or_default();
    format!(
        "waiting on its caller: {}'s {} in {stream}{label}, priority {}, waits: {}",
        waiting.place,
        waiting.stage,
        waiting.priority,
        wait_words(&waiting.waits)
    )
}

/// A request to merge a base place's branch as a person reads it: its launch
/// and number, its newest status and the reason, or that none is said yet.
fn merge_line(drive: &str, request: &MergeRequestFacts) -> String {
    let (launch, number) = (&request.launch, request.request_number);
    let says = match request.status() {
        Some(newest) => match &newest.reason {
            Some(reason) => format!("{}: {reason}", newest.status.word()),
            None => newest.status.word().to_string(),
        },
        None => format!("no status yet; the store of {drive} holds it, and flume host does it"),
    };
    format!("{launch} {number} {says}")
}

/// A stream's marks for one drive's places: paused, draining, or both,
/// each by its live control and since when
/// (a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place).
fn controls_line(controls: &StreamControls) -> String {
    let drive = &controls.drive;
    let by =
        |mark: &ControlMark| format!("by the live control {}, since {}", mark.control, mark.at);
    match (&controls.paused, &controls.draining) {
        (Some(paused), Some(draining)) => format!(
            "    paused for the drive {drive}'s places {}, and draining {}: none of their agents starts in it, and it takes no new place of the drive",
            by(paused),
            by(draining)
        ),
        (Some(paused), None) => format!(
            "    paused for the drive {drive}'s places {}: none of their agents starts in it",
            by(paused)
        ),
        (None, Some(draining)) => format!(
            "    draining for the drive {drive}'s places {}: it takes no new place of the drive",
            by(draining)
        ),
        (None, None) => format!("    neither paused nor draining for the drive {drive}'s places"),
    }
}

/// A stream's labels, each as `label <name>: owed <n>, reserved <m>, <r>
/// agents running, <w> waiting` with the starts behind its agents under
/// it; each label a start ran under that the stream gives no share, as
/// `label <name>, which the stream gives no share: <n> agents running`,
/// and `no label: <n> agents running`, each with its starts, where any
/// does; `what its labels are owed is passed over: it states no bound`
/// where it states none; and what it refuses. Every start its agents
/// running counts is named once, so the stream's number comes with as
/// many names
/// (a-label-is-a-share-of-its-streams-agents-and-nothing-more,
/// how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it,
/// a-start-holds-room-only-while-its-agent-lives).
fn label_lines(stream: &StreamStatus) -> Vec<String> {
    let under = |label: Option<&str>| -> Vec<String> {
        stream
            .holding
            .iter()
            .filter(|start| start.label.as_deref() == label)
            .map(holding_line)
            .collect()
    };
    let mut lines: Vec<String> = vec![];
    for label in &stream.labels {
        lines.push(format!(
            "    label {}: owed {}, reserved {}, {} agents running, {} waiting",
            label.name, label.owed, label.reserved, label.running, label.waiting
        ));
        lines.extend(label.holding.iter().map(holding_line));
    }
    let unshared: std::collections::BTreeSet<&str> = stream
        .holding
        .iter()
        .filter_map(|start| start.label.as_deref())
        .filter(|name| stream.labels.iter().all(|label| label.name != *name))
        .collect();
    for name in unshared {
        let starts = under(Some(name));
        lines.push(format!(
            "    label {name}, which the stream gives no share: {} agents running",
            starts.len()
        ));
        lines.extend(starts);
    }
    let unlabelled = under(None);
    if !unlabelled.is_empty() {
        lines.push(format!("    no label: {} agents running", unlabelled.len()));
        lines.extend(unlabelled);
    }
    if stream.reserves == Reserves::PassedOver {
        lines.push("    what its labels are owed is passed over: it states no bound".into());
    }
    let view = stream.view_refused.as_deref();
    let stages = match (stream.refused.as_deref(), view) {
        (Some(refused), Some(view)) => refused
            .strip_suffix(view)
            .map(|rest| rest.trim_end_matches("; "))
            .filter(|rest| !rest.is_empty()),
        (refused, _) => refused,
    };
    if let Some(stages) = stages {
        lines.push(format!("    it starts no stage: {stages}"));
    }
    if let Some(view) = view {
        lines.push(format!("    it opens no view: {view}"));
    }
    lines
}

/// A start that holds room, as `<place> <stage> on <pool>/<account>:
/// <observation>`, or `on no account`, under its label's line
/// (a-start-holds-room-only-while-its-agent-lives).
fn holding_line(start: &HoldingStart) -> String {
    let account = match &start.account {
        Some(account) => format!("on {}/{}", account.pool, account.name),
        None => "on no account".to_string(),
    };
    format!(
        "      {} {} {account}: {}",
        folder_of(&start.place.0),
        start.stage,
        start.observation.words()
    )
}

/// A local layer that is not taken: what flume runs by meanwhile and the
/// file, then each fault with its line, its key and what would be right
/// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
pub fn left_out_lines(left_out: &LeftOut) -> Vec<String> {
    let file = left_out.file.as_deref().unwrap_or("config.local.toml");
    let mut lines = vec![format!(
        "The host's local layer is not taken: flume runs by the managed layer alone until {file} is right"
    )];
    for LocalFault { line, key, words } in &left_out.faults {
        let at = match (line, key) {
            (Some(line), Some(key)) => format!("Line {line}, {key}: "),
            (Some(line), None) => format!("Line {line}: "),
            (None, Some(key)) => format!("{key}: "),
            (None, None) => String::new(),
        };
        lines.push(format!("  {at}{words}"));
    }
    lines
}

/// The host's local layer: taken, with each value it set and each key
/// passed over with its pin, or not taken, naming each key or its fault,
/// where [`left_out_lines`] does not say it at the top;
/// nothing where the host has no local file. A value is as status gives
/// it, an account's variable `<set>`
/// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
fn configuration_lines(configuration: &HostConfiguration) -> Vec<String> {
    match &configuration.local {
        LocalLayer::NoFile => vec![],
        LocalLayer::Taken => {
            let set: Vec<&ConfigValue> = configuration
                .values
                .iter()
                .filter(|value| value.layer == ConfigLayer::Local)
                .collect();
            let mut lines = vec![if set.is_empty() {
                "  the host's local layer is taken, setting nothing".to_string()
            } else {
                "  the host's local layer is taken, setting:".to_string()
            }];
            for value in set {
                lines.push(format!("    {} = {}", value.key, value.value));
            }
            for passed in &configuration.passed_over {
                lines.push(format!(
                    "    {} passed over: the managed layer pins {}",
                    passed.key, passed.pin
                ));
            }
            lines
        }
        LocalLayer::NotTaken { .. } if configuration.left_out.is_some() => vec![],
        LocalLayer::NotTaken { keys, fault } => {
            let mut lines = vec![];
            if !keys.is_empty() {
                lines.push(format!(
                    "  the host's local layer is not taken: it sets {}, which the local layer may not set",
                    keys.join(", ")
                ));
            }
            if let Some(fault) = fault {
                lines.push(format!("  the host's local layer is not taken: {fault}"));
            }
            lines
        }
    }
}

/// What one start was given, each text whole under a line that says what it
/// is, with one line first where a secret is hidden in any.
fn start_given_lines(given: &StartGiven) -> Vec<String> {
    let time = flume_seams::rfc3339_of;
    // What a text is made of, in its order, each source once.
    let made_of = |parts: &[PartHeld], kind: PromptKind| -> Option<String> {
        let mut sources: Vec<String> = vec![];
        for part in parts.iter().filter(|part| part.of == kind) {
            let source = match &part.version {
                Some(version) => format!("{} {version}", part.source),
                None => part.source.clone(),
            };
            if !sources.contains(&source) {
                sources.push(source);
            }
        }
        (!sources.is_empty()).then(|| format!("(made of: {})", sources.join(", ")))
    };
    let mut lines = vec![];
    if given.secrets_hidden {
        lines.push(SECRETS_HIDDEN.to_string());
    }
    let (place, stage, start) = (&given.place, &given.stage, given.start);
    for session in &given.sessions {
        let at = time(session.started_at);
        lines.push(match session.resume {
            0 => format!("start {start} of {place}'s {stage}, {at}"),
            resume => format!("resume {resume} of start {start}, {at}"),
        });
        if session.standing_not_kept {
            lines.push("an older Flume started it and kept no standing prompt of it".into());
        }
        if let Some(standing) = &session.standing {
            lines.push("its standing prompt:".into());
            lines.extend(made_of(&session.parts, PromptKind::Standing));
            lines.push(standing.clone());
        }
        lines.push(match session.sent_at {
            Some(sent) => format!("its first prompt, sent {}:", time(sent)),
            None => "its first prompt, never sent:".into(),
        });
        lines.extend(made_of(&session.parts, PromptKind::Prompt));
        lines.push(session.text.clone());
    }
    for message in &given.messages {
        let what = match message.kind {
            MessageKind::Message => "a message",
            MessageKind::Amendment => "an amendment",
            MessageKind::Answer => "the answer to its question",
            MessageKind::Typed => "typed in its terminal",
        };
        let from = message.from.as_ref();
        let from = from.map_or(String::new(), |from| format!(" from {from}"));
        let read = match message.read_at {
            Some(read) => format!("read {}", time(read)),
            None => "which the agent has not read".into(),
        };
        lines.push(format!("{what}{from}, {}, {read}:", time(message.at)));
        lines.push(message.words.clone());
    }
    lines
}

/// What a drop took back of `count` versions that waited.
fn taken_back_words(taken: &flume_core::TakenBack) -> String {
    match taken.versions.len() {
        1 if taken.drafts => "Its 1 draft is taken back.".to_string(),
        count if taken.drafts => format!("Its {count} drafts are taken back."),
        1 => "Its 1 rule that waits is taken back.".to_string(),
        count => format!("Its {count} rules that wait are taken back."),
    }
}

fn tidy_lines(tidy: &Tidied) -> Vec<String> {
    let mut lines = vec![];
    for landed in &tidy.landed {
        lines.push(format!(
            "{} landed as {} before the drop: its work is in, and the place is over because it landed",
            landed.place, landed.commit
        ));
    }
    for place in &tidy.removed {
        lines.push(format!("removed {place}"));
    }
    for kept in &tidy.kept {
        lines.push(match session_runs_words(&kept.why) {
            Some(words) => format!("kept {} {words}", kept.place),
            None => format!("kept {}: {}", kept.place, word(json!(kept.why))),
        });
    }
    for branch in &tidy.branches_kept {
        lines.push(match &branch.reason {
            Some(reason) => format!(
                "kept the branch {} of {}, the merge queue keeping it: {reason}",
                branch.branch, branch.place
            ),
            None => format!(
                "kept the branch {} of {}, {} commits not landed",
                branch.branch,
                branch.place,
                branch.commits.len()
            ),
        });
    }
    for kept in &tidy.worktree_claims_kept {
        lines.push(format!(
            "removed {} with its worktree's claim not released: {}",
            kept.place, kept.words
        ));
    }
    for place in &tidy.not_over {
        lines.push(format!("{place}'s work is not over"));
    }
    for terminal in &tidy.terminal {
        let within = match &terminal.profile {
            Some(profile) => format!("in the terminal {profile}"),
            None => "in the host's own terminal".into(),
        };
        for closed in &terminal.closed {
            lines.push(format!("closed {closed} of {} {within}", terminal.place));
        }
        for kept in &terminal.kept {
            lines.push(format!("kept {kept} of {} {within}", terminal.place));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_core::amendments::{AmendedAgent, AwaitedBy};
    use flume_core::EndStatus;
    use flume_core::{
        AccountStatus, AddressStatus, AgentSettings, AnswerStatus, ChartStageStatus, EffortStatus,
        Listed, ModeStatus, MoveStatus, OwnFileStatus, OwnStatus, Past, PendingEnd, PlaceLine,
        RegionStatus, RoomWanted, SpentWindow, StreamListed, StreamStatus, TitleFrom, TitleHeld,
        WindowStatus,
    };
    use flume_core::{CopyStatus, KindLands, MergeQueueBound, TakeStatus};
    use flume_core::{DegradedPart, ModelStatus};
    use flume_core::{NotHanded, StoreUnread};
    use flume_seams::{
        AccountFrom, AccountHeld, AccountMove, AgentState, AnswerGiven, AnswerHeld, BaseFix,
        DecisionHeld, Declared, EndHeld, EndOf, FixCause, FixKind, FixOf, ForecastHeld, Given,
        Handed, Join, Layer, ModeBegan, MoveOn, MoveWhy, NamedBy, Phase, PlaceId, ProfileHeld,
        Reading, ReadyStep, Reserved, SessionClosed, SessionRuns, StageEnd, StageState,
        StopShortWaited, Strategy, StreamFrom, StreamHeld, TypedHeld, TypedPrompt, Unsettled, View,
        ViewHeld,
    };
    use flume_seams::{Binding, Part, Revision};
    use std::collections::BTreeMap;

    /// streams' "A paused stream in status" in the person's form: a line
    /// under the stream for each drive whose marks it holds, its pause and
    /// its drain each by its control and since when, and none for a stream
    /// that holds no mark
    /// (a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place).
    #[test]
    fn a_streams_pauses_and_drains() {
        let mark = |control: &str, at| ControlMark {
            control: control.into(),
            at,
        };
        let lines: Vec<String> = [
            StreamControls {
                drive: "drv-a".into(),
                paused: Some(mark("ctl-1", 1_796_641_200)),
                draining: Some(mark("ctl-2", 1_796_641_260)),
            },
            StreamControls {
                drive: "drv-b".into(),
                paused: None,
                draining: Some(mark("ctl-3", 1_796_641_320)),
            },
            StreamControls {
                drive: "local".into(),
                paused: Some(mark("ctl-4", 1_796_641_380)),
                draining: None,
            },
        ]
        .iter()
        .map(controls_line)
        .collect();
        assert_eq!(
            lines,
            [
                "    paused for the drive drv-a's places by the live control ctl-1, since 1796641200, and draining by the live control ctl-2, since 1796641260: none of their agents starts in it, and it takes no new place of the drive",
                "    draining for the drive drv-b's places by the live control ctl-3, since 1796641320: it takes no new place of the drive",
                "    paused for the drive local's places by the live control ctl-4, since 1796641380: none of their agents starts in it",
            ]
        );
        let stream = StreamStatus {
            name: "work".into(),
            multiplexer: ProfileHeld {
                profile: "printed".into(),
                from: NamedBy::Host,
            },
            view: ViewHeld {
                view: View::Terminal,
                from: NamedBy::Neither,
            },
            terminal_app: ProfileHeld {
                profile: "printed".into(),
                from: NamedBy::Neither,
            },
            title: TitleHeld {
                title: "work".into(),
                from: TitleFrom::StreamName,
            },
            session: SessionHeld {
                name: Some("work".into()),
                from: SessionFrom::StreamName,
            },
            sessions: vec![],
            faults: vec![],
            priority: 0,
            running: 0,
            starts: vec![],
            bound: None,
            room: None,
            queue: vec![],
            labels: vec![],
            reserves: Reserves::None,
            refused: None,
            view_refused: None,
            known_as: None,
            answerer: None,
            pool: None,
            threshold: None,
            past: vec![],
            controls: vec![StreamControls {
                drive: "local".into(),
                paused: Some(mark("ctl-4", 1_796_641_380)),
                draining: None,
            }],
            waiting_on_caller: vec![],
            pool_from: None,
            holding: vec![],
        };
        let personal = StreamStatus {
            name: "personal".into(),
            controls: vec![],
            ..stream.clone()
        };
        let host = HostStatus {
            streams: vec![stream, personal],
            ..HostStatus::default()
        };
        let printed = host_lines(&host);
        let at = printed
            .iter()
            .position(|line| line.starts_with("  stream work,"))
            .expect("work's line");
        assert_eq!(
            printed[at + 3],
            "    paused for the drive local's places by the live control ctl-4, since 1796641380: none of their agents starts in it"
        );
        let personal = printed
            .iter()
            .position(|line| line.starts_with("  stream personal,"))
            .expect("personal's line");
        assert!(
            printed[personal..]
                .iter()
                .all(|line| !line.contains("live control")),
            "{printed:?}"
        );
    }

    /// place-status's "The pool's source in the person's form": an agent's
    /// account named in the stream's pool or the host's, and in its pool by
    /// its name alone where the start recorded no source.
    #[test]
    fn an_agents_pool_with_its_source() {
        let agent = AgentStatus {
            session_contents: None,
            left_in_pane: false,
            identity: "flume:r:fix--one:code:2".into(),
            stage: "code".into(),
            program: "agent".into(),
            settings: AgentSettings::default(),
            account: Some(AccountHeld {
                pool: "work".into(),
                name: "work-2".into(),
                from: AccountFrom::Strategy,
                pool_from: None,
            }),
            state: AgentState::Working,
            started: Reading::Yes,
            asking: Reading::No,
            own_work: Reading::No,
            own_tasks: vec![],
            past_limit: false,
            screen: None,
            dialog: None,
            printed: None,
            last_words: None,
            notes: vec![],
            mode: None,
            conversation: None,
            session: None,
            terminal: None,
            stream: None,
            own: None,
            effort: None,
            model: None,
            degraded: vec![],
            unscoped: None,
            observation: Observation::lives(),
            recorded: None,
            since: None,
            outlives_since: None,
        };
        let on = |pool: &str, name: &str, pool_from| AgentStatus {
            account: Some(AccountHeld {
                pool: pool.into(),
                name: name.into(),
                from: AccountFrom::Strategy,
                pool_from,
            }),
            ..agent.clone()
        };
        let lines = [
            agent_line(&on("work", "work-2", Some(PoolFrom::Stream))),
            agent_line(&on("personal", "personal-1", Some(PoolFrom::Host))),
            agent_line(&on("work", "work-3", None)),
        ];
        for (line, account) in lines.iter().zip([
            "on the account work-2 of the stream's pool work (from the strategy)",
            "on the account personal-1 of the host's pool personal (from the strategy)",
            "on the account work-3 of work (from the strategy)",
        ]) {
            assert!(line.contains(account), "{line}");
        }
    }

    /// An agent's account from the strategy, and one from the affinity.
    /// The place-status spec's scenario "An observation in both forms".
    #[test]
    fn status_gives_an_agents_observation() {
        use flume_seams::{Doing, Exit, Observed, Said};
        let agent = AgentStatus {
            session_contents: None,
            left_in_pane: false,
            identity: "flume:r:fix--one:code:1".into(),
            stage: "code".into(),
            program: "agent".into(),
            settings: AgentSettings::default(),
            account: None,
            state: AgentState::Working,
            started: Reading::Yes,
            asking: Reading::No,
            own_work: Reading::No,
            own_tasks: vec![],
            past_limit: false,
            screen: None,
            dialog: None,
            printed: None,
            last_words: None,
            notes: vec![],
            mode: None,
            conversation: None,
            session: None,
            terminal: None,
            stream: None,
            own: None,
            effort: None,
            model: None,
            degraded: vec![],
            unscoped: None,
            observation: Observation::Lives {
                doing: Some(Doing::Working),
                said: Some(Said {
                    started: Reading::Yes,
                    received: Reading::Yes,
                    asking: Reading::No,
                }),
            },
            recorded: None,
            since: None,
            outlives_since: None,
        };
        let at_0941 = 9 * 3600 + 41 * 60;
        let exited = AgentStatus {
            state: AgentState::Stopped,
            observation: Observation::Exited {
                exit: Exit::Code { code: 3 },
            },
            recorded: Some(Observed {
                observation: Observation::lives(),
                at: at_0941,
            }),
            ..agent.clone()
        };
        let living = serde_json::to_value(&agent).unwrap();
        assert_eq!(living["observation"]["is"], "lives", "{living}");
        assert_eq!(living["observation"]["doing"], "working", "{living}");
        assert!(living.get("recorded").is_none(), "{living}");
        let json = serde_json::to_value(&exited).unwrap();
        assert_eq!(
            json["observation"],
            json!({"is": "exited", "exit": {"why": "code", "code": 3}})
        );
        assert_eq!(
            json["recorded"],
            json!({"observation": {"is": "lives"}, "at": at_0941})
        );
        assert_eq!(observation_line(&agent), "    observed: lives, working");
        assert_eq!(
            observation_line(&exited),
            "    observed: exited with code 3; recorded living at 09:41"
        );
        assert!(
            agent_lines(&exited, "default", "fix").contains(
                &"    observed: exited with code 3; recorded living at 09:41".to_string()
            ),
            "the person's form gives it with the agent"
        );
    }

    /// The agent-observation spec's scenario "Reported once while it
    /// works", as the person's form gives it.
    #[test]
    fn an_agent_that_outlives_its_close_is_said_so() {
        use flume_seams::{Doing, Said};
        let at_1012 = 10 * 3600 + 12 * 60;
        let agent = AgentStatus {
            session_contents: None,
            left_in_pane: false,
            identity: "flume:r:fix--one:code:1".into(),
            stage: "code".into(),
            program: "agent".into(),
            settings: AgentSettings::default(),
            account: None,
            state: AgentState::Working,
            started: Reading::Yes,
            asking: Reading::No,
            own_work: Reading::No,
            own_tasks: vec![],
            past_limit: false,
            screen: None,
            dialog: None,
            printed: None,
            last_words: None,
            notes: vec![],
            mode: None,
            conversation: None,
            session: None,
            terminal: None,
            stream: None,
            own: None,
            effort: None,
            model: None,
            degraded: vec![],
            unscoped: None,
            observation: Observation::Lives {
                doing: Some(Doing::Working),
                said: Some(Said {
                    started: Reading::Yes,
                    received: Reading::No,
                    asking: Reading::No,
                }),
            },
            recorded: None,
            since: None,
            outlives_since: Some(at_1012),
        };
        let lines = agent_lines(&agent, "default", "fix");
        let observed = lines
            .iter()
            .position(|line| line == "    observed: lives, working")
            .expect("the agent's observation");
        assert_eq!(
            lines.get(observed + 1).map(String::as_str),
            Some("    holds room past its close since 10:12"),
            "{lines:#?}"
        );
        let json = serde_json::to_value(&agent).unwrap();
        assert_eq!(json["outlives_since"], json!(at_1012));
        let closed = AgentStatus {
            outlives_since: None,
            ..agent
        };
        assert!(
            !agent_lines(&closed, "default", "fix")
                .iter()
                .any(|line| line.contains("past its close")),
            "said only while it holds room past its close"
        );
        assert!(serde_json::to_value(&closed)
            .unwrap()
            .get("outlives_since")
            .is_none());
    }

    #[test]
    fn an_agents_account() {
        let agent = AgentStatus {
            session_contents: None,
            left_in_pane: false,
            identity: "flume:r:fix--one:code:2".into(),
            stage: "code".into(),
            program: "agent".into(),
            settings: AgentSettings::default(),
            account: Some(AccountHeld {
                pool: "work".into(),
                name: "work-2".into(),
                from: AccountFrom::Strategy,
                pool_from: None,
            }),
            state: AgentState::Working,
            started: Reading::Yes,
            asking: Reading::No,
            own_work: Reading::No,
            own_tasks: vec![],
            past_limit: false,
            screen: None,
            dialog: None,
            printed: None,
            last_words: None,
            notes: vec![],
            mode: None,
            conversation: None,
            session: None,
            terminal: None,
            own: None,
            effort: None,
            model: None,
            degraded: vec![],
            unscoped: None,
            stream: None,
            observation: Observation::lives(),
            recorded: None,
            since: None,
            outlives_since: None,
        };
        assert_eq!(
            agent_line(&agent),
            "  agent flume:r:fix--one:code:2 (agent) on the account work-2 of work (from the strategy): working"
        );
        let kept = AgentStatus {
            program: "other".into(),
            account: Some(AccountHeld {
                pool: "work".into(),
                name: "other-1".into(),
                from: AccountFrom::Affinity,
                pool_from: None,
            }),
            ..agent.clone()
        };
        assert_eq!(
            agent_line(&kept),
            "  agent flume:r:fix--one:code:2 (other) on the account other-1 of work (from the affinity for other): working"
        );
        let none = AgentStatus {
            account: None,
            ..agent
        };
        assert_eq!(
            agent_line(&none),
            "  agent flume:r:fix--one:code:2 (agent): working"
        );
    }

    /// place-status's scenarios "An agent waiting on a background task"
    /// and "An agent with no own work", in the person's form.
    #[test]
    fn an_agent_waiting_on_its_own_work_in_the_persons_form() {
        let agent = AgentStatus {
            session_contents: None,
            left_in_pane: false,
            identity: "flume:r:fix--one:code:1".into(),
            stage: "code".into(),
            program: "agent".into(),
            settings: AgentSettings::default(),
            account: None,
            state: AgentState::Waiting,
            started: Reading::Yes,
            asking: Reading::No,
            own_work: Reading::Yes,
            own_tasks: vec![
                OwnTaskStatus {
                    id: "b1".into(),
                    description: Some("run the suite".into()),
                    since: Some(1_000),
                    running: Some(16 * 3600 + 8 * 60),
                },
                OwnTaskStatus {
                    id: "b2".into(),
                    description: None,
                    since: None,
                    running: None,
                },
            ],
            past_limit: false,
            screen: None,
            dialog: None,
            printed: None,
            last_words: None,
            notes: vec![],
            mode: None,
            conversation: None,
            session: None,
            terminal: None,
            own: None,
            effort: None,
            model: None,
            degraded: vec![],
            unscoped: None,
            stream: None,
            observation: Observation::lives(),
            recorded: None,
            since: None,
            outlives_since: None,
        };
        let lines = agent_lines(&agent, "work", "fix");
        assert_eq!(
            lines[0],
            "  agent flume:r:fix--one:code:1 (agent): waiting, its own work running"
        );
        let own: Vec<&String> = lines
            .iter()
            .filter(|line| line.starts_with("    own work:"))
            .collect();
        assert_eq!(
            own,
            [
                "    own work: the task b1 (run the suite), running 16h 8m",
                "    own work: the task b2",
            ],
            "{lines:#?}"
        );
        let none = AgentStatus {
            own_work: Reading::No,
            own_tasks: vec![],
            ..agent
        };
        let lines = agent_lines(&none, "work", "fix");
        assert_eq!(lines[0], "  agent flume:r:fix--one:code:1 (agent): waiting");
        assert!(
            !lines.iter().any(|line| line.contains("own work")),
            "{lines:#?}"
        );
    }

    /// place-status's scenarios "An agent the host held in no scope" and
    /// "An agent held in its scope", in the person's form.
    #[test]
    fn an_agent_held_in_no_scope_in_the_persons_form() {
        let held = AgentStatus {
            session_contents: None,
            left_in_pane: false,
            identity: "flume:r:fix--one:code:1".into(),
            stage: "code".into(),
            program: "agent".into(),
            settings: AgentSettings::default(),
            account: None,
            state: AgentState::Working,
            started: Reading::Yes,
            asking: Reading::No,
            own_work: Reading::No,
            own_tasks: vec![],
            past_limit: false,
            screen: None,
            dialog: None,
            printed: None,
            last_words: None,
            notes: vec![],
            mode: None,
            conversation: None,
            session: None,
            terminal: None,
            own: None,
            effort: None,
            model: None,
            degraded: vec![],
            unscoped: None,
            stream: None,
            observation: Observation::lives(),
            recorded: None,
            since: None,
            outlives_since: None,
        };
        assert!(
            !agent_lines(&held, "work", "fix")
                .iter()
                .any(|line| line.contains("no scope")),
            "an agent in its scope is named in none"
        );
        let unscoped = AgentStatus {
            unscoped: Some("systemd-run is not on the login environment's PATH".into()),
            ..held
        };
        assert_eq!(
            agent_lines(&unscoped, "work", "fix").last().map(String::as_str),
            Some(
                "    no scope, so it runs in its terminal's cgroup: systemd-run is not on the login environment's PATH"
            )
        );
    }

    #[test]
    fn each_agents_session() {
        // Where each agent opened: a session its stream names for its kind
        // or its stage reads `in the session <name> (stream <stream>, kind
        // <kind>)` or `(stream <stream>, stage <kind>.<stage>)`.
        let agent = |session: Option<SessionHeld>, beside: Option<&str>| AgentStatus {
            stage: "review".into(),
            settings: AgentSettings {
                settings: flume_seams::Settings {
                    beside: beside.map(str::to_string),
                    ..flume_seams::Settings::default()
                },
                ..AgentSettings::default()
            },
            session,
            ..in_mode(
                "edits",
                Layer::Launch,
                ModeStatus {
                    passed: "edits".into(),
                    entry: None,
                    read_back: true,
                },
            )
        };
        let named = |name: &str, from| {
            Some(SessionHeld {
                name: Some(name.into()),
                from,
            })
        };
        let own = Some(SessionHeld {
            name: None,
            from: SessionFrom::Own,
        });
        for (session, beside, line) in [
            (
                named("review", SessionFrom::Launch),
                None,
                Some("    in the session review, the launch's"),
            ),
            (
                named("office", SessionFrom::Stream),
                None,
                Some("    in the session office, the stream's"),
            ),
            (
                named("work", SessionFrom::StreamName),
                None,
                Some("    in the session work, the stream's name"),
            ),
            (
                named("work-design", SessionFrom::StreamKind),
                None,
                Some("    in the session work-design (stream work, kind release)"),
            ),
            (
                named("work-design", SessionFrom::StreamStage),
                None,
                Some("    in the session work-design (stream work, stage release.review)"),
            ),
            (own, None, Some("    in the terminal's own session")),
            (None, Some("operator"), Some("    beside the pane operator")),
            (None, None, None),
        ] {
            assert_eq!(
                where_line(&agent(session, beside), "work", "release").as_deref(),
                line,
                "{line:?}"
            );
        }
    }

    /// A profile `name` from `from`.
    fn held(name: &str, from: NamedBy) -> ProfileHeld {
        ProfileHeld {
            profile: name.into(),
            from,
        }
    }

    /// The open of `work` under the multiplexer `mux`, its window as
    /// `window` came to, in `view`.
    fn opened(window: WindowOutcome, view: View) -> StreamOpened {
        let terminal = view == View::Terminal;
        StreamOpened {
            stream: "work".into(),
            multiplexer: held("mux", NamedBy::Host),
            session: SessionHeld {
                name: Some("work".into()),
                from: SessionFrom::StreamName,
            },
            named: None,
            view: ViewHeld {
                view,
                from: if terminal {
                    NamedBy::Neither
                } else {
                    NamedBy::Stream
                },
            },
            title: terminal.then(|| TitleHeld {
                title: "Work Agents".into(),
                from: TitleFrom::Stream,
            }),
            terminal_app: terminal.then(|| held("app-window", NamedBy::Stream)),
            command: terminal.then(|| flume_core::ViewCommandStatus {
                program: "/bin/mux".into(),
                arguments: vec!["session".into(), "attach".into(), "work".into()],
                environment: vec!["XDG_CONFIG_HOME".into()],
            }),
            window,
        }
    }

    #[test]
    fn the_opened_printed_and_app_lines() {
        // What showed the session, each setting with where it came from,
        // the command's variables by name alone, and the printed window's
        // line on a line of its own.
        assert_eq!(
            opened_lines(&opened(WindowOutcome::Opened, View::Terminal)),
            [
                "opened a app-window window titled \"Work Agents\" (the stream's title) on mux's session work (the stream's name)",
                "  stream work, multiplexer mux (the host's), view terminal (the default), terminal app app-window (the stream's)",
                "  its command /bin/mux session attach work, needing XDG_CONFIG_HOME",
            ]
        );
        let line = "XDG_CONFIG_HOME=<set> /bin/mux session attach work";
        let printed = person(&Answer::Opened(opened(
            WindowOutcome::Printed { line: line.into() },
            View::Terminal,
        )));
        assert_eq!(
            printed.lines().last(),
            Some(format!("run: {line}").as_str())
        );
        assert!(
            printed.starts_with("the terminal app app-window opens no window; run this line to show mux's session work (the stream's name) titled \"Work Agents\" (the stream's title):"),
            "{printed}"
        );
        assert_eq!(
            opened_lines(&opened(WindowOutcome::App, View::App)),
            [
                "mux's app showed the session work (the stream's name)",
                "  stream work, multiplexer mux (the host's), view app (the stream's)",
            ]
        );
    }

    #[test]
    fn the_opened_lines_of_a_session_named_for_a_kind_and_a_stage() {
        // A session the stream names for a kind and a stage, shown under
        // its own name, with the kinds and stages it is named for, each
        // with its layer.
        let named = StreamOpened {
            session: SessionHeld {
                name: Some("work-design".into()),
                from: SessionFrom::StreamKind,
            },
            named: Some(NamedSession {
                name: "work-design".into(),
                kinds: vec![flume_seams::NamedFor {
                    name: "research".into(),
                    layer: ConfigLayer::Managed,
                }],
                stages: vec![flume_seams::NamedFor {
                    name: "release.review".into(),
                    layer: ConfigLayer::Local,
                }],
            }),
            title: Some(TitleHeld {
                title: "work-design".into(),
                from: TitleFrom::Session,
            }),
            ..opened(WindowOutcome::Opened, View::Terminal)
        };
        assert_eq!(
            opened_lines(&named)[..3],
            [
                "opened a app-window window titled \"work-design\" (the session's name) on mux's session work-design (the stream's for its kind)",
                "  stream work, multiplexer mux (the host's), view terminal (the default), terminal app app-window (the stream's)",
                "  the stream names the session work-design for the kind research (from managed) and the stage release.review (from local)",
            ]
        );
    }

    #[test]
    fn a_streams_display_and_a_terminal_app_refused() {
        // The display with where each came from; a terminal app's refusal
        // said of the view alone, beside a label's fault that starts no
        // stage.
        let stream = |refused: Option<&str>, view_refused: Option<&str>| StreamStatus {
            name: "office".into(),
            session: SessionHeld {
                name: Some("office".into()),
                from: SessionFrom::StreamName,
            },
            multiplexer: held("mux", NamedBy::Host),
            view: ViewHeld {
                view: View::Terminal,
                from: NamedBy::Host,
            },
            terminal_app: held("kitty", NamedBy::Stream),
            title: TitleHeld {
                title: "Office Agents".into(),
                from: TitleFrom::Stream,
            },
            sessions: vec![],
            faults: vec![],
            priority: 0,
            running: 0,
            starts: vec![],
            bound: None,
            room: None,
            queue: vec![],
            labels: vec![],
            reserves: Reserves::None,
            refused: refused.map(str::to_string),
            view_refused: view_refused.map(str::to_string),
            known_as: None,
            answerer: None,
            pool: None,
            threshold: None,
            past: vec![],
            controls: vec![],
            waiting_on_caller: vec![],
            pool_from: None,
            holding: vec![],
        };
        let kitty = "the stream office names the terminal app kitty, and no window profile is named kitty; the window profiles there are: printed";
        let fault = "the label ops of the stream office holds pool, which no label takes";
        assert_eq!(
            display_line(&stream(None, None)),
            "    multiplexer mux (the host's), view terminal (the host's), terminal app kitty (the stream's), title \"Office Agents\" (the stream's title)"
        );
        assert_eq!(
            label_lines(&stream(Some(kitty), Some(kitty))),
            [format!("    it opens no view: {kitty}")]
        );
        assert_eq!(
            label_lines(&stream(Some(&format!("{fault}; {kitty}")), Some(kitty))),
            [
                format!("    it starts no stage: {fault}"),
                format!("    it opens no view: {kitty}"),
            ]
        );
        assert_eq!(
            label_lines(&stream(Some(fault), None)),
            [format!("    it starts no stage: {fault}")]
        );
    }

    #[test]
    fn a_streams_named_sessions_and_its_tables_at_fault() {
        // Each session a stream names for its kinds and stages, under its
        // own, with each kind and stage it names it for and the layer
        // naming it; then each table at fault with the refusal it causes
        // the starts that read it.
        let named_for = |name: &str, layer| flume_seams::NamedFor {
            name: name.into(),
            layer,
        };
        let stream = |sessions, faults| StreamStatus {
            name: "work".into(),
            session: SessionHeld {
                name: Some("work".into()),
                from: SessionFrom::StreamName,
            },
            sessions,
            faults,
            multiplexer: held("mux", NamedBy::Host),
            view: ViewHeld {
                view: View::Terminal,
                from: NamedBy::Neither,
            },
            terminal_app: held("printed", NamedBy::Neither),
            title: TitleHeld {
                title: "work".into(),
                from: TitleFrom::StreamName,
            },
            priority: 0,
            running: 0,
            starts: vec![],
            bound: None,
            room: None,
            queue: vec![],
            labels: vec![],
            reserves: Reserves::None,
            refused: None,
            view_refused: None,
            known_as: None,
            answerer: None,
            pool: None,
            threshold: None,
            past: vec![],
            controls: vec![],
            waiting_on_caller: vec![],
            pool_from: None,
            holding: vec![],
        };
        let two = stream(
            vec![
                flume_seams::NamedSession {
                    name: "work-design".into(),
                    kinds: vec![
                        named_for("inquiry", ConfigLayer::Managed),
                        named_for("research", ConfigLayer::Managed),
                    ],
                    stages: vec![named_for("release.review", ConfigLayer::Local)],
                },
                flume_seams::NamedSession {
                    name: "work-review".into(),
                    kinds: vec![],
                    stages: vec![named_for("change.verify", ConfigLayer::Managed)],
                },
            ],
            vec![],
        );
        let lines = host_lines(&HostStatus {
            streams: vec![two],
            ..HostStatus::default()
        });
        assert_eq!(
            lines[1..5],
            [
                "  stream work, priority 0: 0 agents running, no bound of its own",
                "    its agents open in the session work, the stream's name",
                "    it names the session work-design for the kind inquiry (from managed), the kind research (from managed) and the stage release.review (from local)",
                "    it names the session work-review for the stage change.verify (from managed)",
            ]
        );
        let known = host_lines(&HostStatus {
            streams: vec![StreamStatus {
                known_as: Some("work-1".into()),
                ..stream(vec![], vec![])
            }],
            ..HostStatus::default()
        });
        assert_eq!(
            known[2],
            "    its agents open in the session work, the stream's name, which mux knows as work-1"
        );
        let other = "streams.work.kinds.research.pool: a stream's table for a kind holds the session its agents open in and its stages' tables alone";
        let theirs = "streams.work.kinds.release.stages.review.session: the session office the stream work names for the stage release.review is the stream personal's, its own session, and a session a stream names for a kind or a stage is that stream's alone";
        let at_fault = stream(
            vec![flume_seams::NamedSession {
                name: "office".into(),
                kinds: vec![],
                stages: vec![named_for("release.review", ConfigLayer::Managed)],
            }],
            vec![
                flume_seams::TableFault {
                    table: "streams.work.kinds.research".into(),
                    refused: other.into(),
                },
                flume_seams::TableFault {
                    table: "streams.work.kinds.release.stages.review".into(),
                    refused: theirs.into(),
                },
            ],
        );
        assert_eq!(
            named_lines(&at_fault),
            [
                "    it names the session office for the stage release.review (from managed)"
                    .to_string(),
                format!("    it starts no stage that reads streams.work.kinds.research: {other}"),
                format!(
                    "    it starts no stage that reads streams.work.kinds.release.stages.review: {theirs}"
                ),
            ]
        );
        assert!(named_lines(&stream(vec![], vec![])).is_empty());
    }

    #[test]
    fn each_starts_terminal() {
        // The terminal with where it came from, and the host's for a start
        // that records none.
        let agent = |terminal| AgentStatus {
            terminal,
            ..in_mode(
                "edits",
                Layer::Launch,
                ModeStatus {
                    passed: "edits".into(),
                    entry: None,
                    read_back: true,
                },
            )
        };
        assert_eq!(
            terminal_line(&agent(Some(held("mux", NamedBy::Stream)))),
            "    its terminal mux, the stream's"
        );
        assert_eq!(
            terminal_line(&agent(Some(held("printed", NamedBy::Neither)))),
            "    its terminal printed, the default"
        );
        assert_eq!(terminal_line(&agent(None)), "    its terminal the host's");
    }

    #[test]
    fn a_command_that_needs_a_variable() {
        // The conformance suite's open that needs a variable, in the
        // person's form: the variable by its name alone, its value
        // nowhere, and the printed line on a line of its own.
        use flume_conformance::engine::open::{a_variables_open, VARIABLES_LINE, VARIABLES_VALUE};
        let printed = person(&a_variables_open());
        assert!(
            printed
                .contains("  its command /bin/fake-terminal attach work, needing XDG_CONFIG_HOME"),
            "{printed}"
        );
        assert!(!printed.contains(VARIABLES_VALUE), "{printed}");
        assert_eq!(
            printed.lines().last(),
            Some(format!("run: {VARIABLES_LINE}").as_str()),
            "{printed}"
        );
    }

    #[test]
    fn each_terminal_a_tidy_closed_in() {
        // What each terminal closed and kept of a place, named by its
        // profile, the host's own where no profile gives it
        // (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
        let place = flume_seams::PlaceId::new("/r/places/pair--one");
        let tidy = Tidied {
            terminal: vec![
                flume_core::TerminalTidied {
                    place: place.clone(),
                    profile: Some("other".into()),
                    closed: vec!["the tab pair--one".into()],
                    kept: vec![],
                },
                flume_core::TerminalTidied {
                    place,
                    profile: None,
                    closed: vec![],
                    kept: vec!["the workspace r main, held by the pane w1:p3".into()],
                },
            ],
            ..Tidied::default()
        };
        assert_eq!(
            tidy_lines(&tidy),
            vec![
                "closed the tab pair--one of /r/places/pair--one in the terminal other",
                "kept the workspace r main, held by the pane w1:p3 of /r/places/pair--one in the host's own terminal",
            ]
        );
    }

    /// The place-status spec's person's form of "A review on the
    /// account's program": the program `other`, from the layer `account`,
    /// said to come from its account.
    #[test]
    fn an_agent_whose_account_names_its_program() {
        let mut agent = in_mode(
            "edits",
            Layer::Launch,
            ModeStatus {
                passed: "edit-files".into(),
                entry: None,
                read_back: true,
            },
        );
        agent.settings.from = BTreeMap::from([(
            "program".to_string(),
            Given {
                layer: Layer::Account,
                value: "other".into(),
                file: None,
            },
        )]);
        agent.program = "other".into();
        agent.mode = None;
        agent.account = Some(AccountHeld {
            pool: "work".into(),
            name: "other-1".into(),
            from: AccountFrom::Strategy,
            pool_from: None,
        });
        assert_eq!(
            agent_line(&agent),
            "  agent flume:r:fix--one:code:1 (other, from its account) on the account other-1 of work (from the strategy): working"
        );
        assert_eq!(
            setting_line("program", &agent.settings.from["program"]),
            "    program = other (from account)"
        );
    }

    /// The place-status spec's "Status gives an agent's drive variables
    /// with their layer" in the person's form: the names as written, in
    /// their order, with their layer, as `keep_open` is printed, and
    /// nothing for an agent whose layers give none
    /// (an-agents-settings-give-it-its-places-drive).
    #[test]
    fn an_agents_drive_variables_with_their_layer() {
        let mut agent = in_mode(
            "edits",
            Layer::Launch,
            ModeStatus {
                passed: "edit-files".into(),
                entry: None,
                read_back: true,
            },
        );
        agent.settings.from.insert(
            "drive_variables".to_string(),
            Given {
                layer: Layer::HostKind,
                value: r#"["TOOL_DRIVE","OTHER_DRIVE"]"#.into(),
                file: None,
            },
        );
        agent.settings.from.insert(
            "keep_open".to_string(),
            Given {
                layer: Layer::HostKind,
                value: "10m".into(),
                file: None,
            },
        );
        let lines = agent_lines(&agent, "default", "fix");
        assert!(
            lines.contains(
                &r#"    drive_variables = ["TOOL_DRIVE","OTHER_DRIVE"] (from host-kind)"#
                    .to_string()
            ),
            "{lines:#?}"
        );
        assert!(
            lines.contains(&"    keep_open = 10m (from host-kind)".to_string()),
            "{lines:#?}"
        );
        agent.settings.from.remove("drive_variables");
        let lines = agent_lines(&agent, "default", "fix");
        assert!(
            !lines.iter().any(|line| line.contains("drive_variables")),
            "{lines:#?}"
        );
    }

    /// The place-status spec's "Status gives what a session was started
    /// with" and "Status gives an agent's memories" in the person's form:
    /// each name with its layer, one not found and a server dropped, a
    /// person's own setup as `account`, a program whose notes flume cannot
    /// switch, and nothing for a start that recorded nothing.
    #[test]
    fn what_a_session_was_started_with_in_the_persons_form() {
        use flume_seams::{Missing, What};
        let mut agent = in_mode(
            "edits",
            Layer::Launch,
            ModeStatus {
                passed: "edit-files".into(),
                entry: None,
                read_back: true,
            },
        );
        let bare = agent_lines(&agent, "default", "fix");
        agent.session_contents = Some(Held {
            skills: vec![Named::new("one", Layer::Kind)],
            servers: vec![Named::new("own", Layer::Default)],
            missing: vec![
                Missing {
                    what: What::Skill,
                    named: Named::new("two", Layer::Repository),
                    why: Why::NotFound {
                        looked_in: vec!["the repository".into()],
                    },
                },
                Missing {
                    what: What::Server,
                    named: Named::new("own", Layer::Repository),
                    why: Why::Dropped,
                },
            ],
            memories: Some(MemoriesWay::NotPassed),
            ..Held::default()
        });
        let lines = agent_lines(&agent, "default", "fix");
        for line in [
            "    skills: one (from kind)",
            "    servers: own (from default)",
            "    the skill two (from repository): not found in the repository",
            "    the server own (from repository): dropped for another of its name",
            "    memories: the session may use its program's notes, since flume cannot turn them off",
        ] {
            assert!(lines.contains(&line.to_string()), "{line}: {lines:#?}");
        }
        assert_eq!(lines.len(), bare.len() + 5, "{lines:#?}");
        agent.session_contents = Some(Held {
            from: Servers::Account,
            memories: Some(MemoriesWay::SavesNone),
            ..Held::default()
        });
        let lines = agent_lines(&agent, "default", "fix");
        for line in [
            "    its session holds its person's own setup (account)",
            "    memories: its program saves none",
        ] {
            assert!(lines.contains(&line.to_string()), "{line}: {lines:#?}");
        }
    }

    /// The place-status spec's "A model's table entry" and "An effort's
    /// table entry" in the person's form: the table as written with its
    /// layer, the entry taken and the name passed; a model given whole
    /// with its layer alone.
    #[test]
    fn a_models_table_entry_is_printed_with_its_entry() {
        let mut agent = in_mode(
            "edits",
            Layer::Launch,
            ModeStatus {
                passed: "edit-files".into(),
                entry: None,
                read_back: true,
            },
        );
        agent.settings.from.clear();
        agent.model = Some(ModelStatus {
            name: r#"{ agent = "large", other = "small" }"#.into(),
            layer: Layer::HostKind,
            entry: Some("agent".into()),
            passed: "large".into(),
        });
        agent.effort = Some(EffortStatus {
            word: r#"{ agent = "high" }"#.into(),
            layer: Layer::Kind,
            entry: Some("agent".into()),
            passed: "high".into(),
            read_back: false,
            outranked_by: None,
        });
        assert_eq!(
            agent_line(&agent),
            r#"  agent flume:r:fix--one:code:1 (agent): working, on the model { agent = "large", other = "small" } (from host-kind), the entry agent, passed as large, at the effort { agent = "high" } (from kind), the entry agent, passed as high, not read back"#
        );
        agent.model = Some(ModelStatus {
            name: "large".into(),
            layer: Layer::Launch,
            entry: None,
            passed: "large".into(),
        });
        agent.effort = None;
        assert_eq!(
            agent_line(&agent),
            "  agent flume:r:fix--one:code:1 (agent): working, on the model large (from launch)"
        );
    }

    /// The place-status spec's "A profile that offers no hooks" and "A
    /// profile that builds every part" in the person's form: a line for
    /// each degraded part after the agent's notes, and none where none is.
    #[test]
    fn a_degraded_part_is_printed_on_its_own_line() {
        let mut agent = in_mode(
            "edits",
            Layer::Launch,
            ModeStatus {
                passed: "edit-files".into(),
                entry: None,
                read_back: true,
            },
        );
        agent.notes = vec!["the agent's plugin is of another revision".into()];
        agent.degraded = vec![DegradedPart {
            part: Part::SendBack,
            read: Part::SendBack.read().into(),
        }];
        let lines = agent_lines(&agent, "work", "fix");
        assert_eq!(
            lines[lines.len() - 2..],
            [
                "    note: the agent's plugin is of another revision",
                "    send-back degraded: not offered, so it may go quiet with its deliverable missing",
            ]
        );
        agent.degraded = vec![];
        assert!(
            !agent_lines(&agent, "work", "fix")
                .iter()
                .any(|line| line.contains("degraded")),
            "a line names a part degraded"
        );
    }

    /// An agent at work under `mode`, as `layer` wrote it, its start's
    /// mode as `status` gives it.
    fn in_mode(written: &str, layer: Layer, status: ModeStatus) -> AgentStatus {
        AgentStatus {
            session_contents: None,
            left_in_pane: false,
            identity: "flume:r:fix--one:code:1".into(),
            stage: "code".into(),
            program: "agent".into(),
            settings: AgentSettings {
                from: BTreeMap::from([(
                    "mode".to_string(),
                    Given {
                        layer,
                        value: written.into(),
                        file: None,
                    },
                )]),
                ..AgentSettings::default()
            },
            account: None,
            state: AgentState::Working,
            started: Reading::Yes,
            asking: Reading::No,
            own_work: Reading::No,
            own_tasks: vec![],
            past_limit: false,
            screen: None,
            dialog: None,
            printed: None,
            last_words: None,
            notes: vec![],
            mode: Some(status),
            conversation: None,
            session: None,
            terminal: None,
            stream: None,
            own: None,
            effort: None,
            model: None,
            degraded: vec![],
            unscoped: None,
            observation: Observation::lives(),
            recorded: None,
            since: None,
            outlives_since: None,
        }
    }

    /// An agent whose settings give `from`, each own setting's among them,
    /// and its own settings beyond their keys as `own` gives them: its
    /// lines are its agent's line, its terminal's, then its settings'.
    fn with_own(from: &[(&str, Layer, &str, Option<&str>)], own: Option<OwnStatus>) -> AgentStatus {
        AgentStatus {
            settings: AgentSettings {
                from: from
                    .iter()
                    .map(|(setting, layer, value, file)| {
                        (
                            setting.to_string(),
                            Given {
                                layer: *layer,
                                value: value.to_string(),
                                file: file.map(str::to_string),
                            },
                        )
                    })
                    .collect(),
                ..AgentSettings::default()
            },
            mode: None,
            own,
            ..in_mode(
                "edits",
                Layer::Launch,
                ModeStatus {
                    passed: "edits".into(),
                    entry: None,
                    read_back: true,
                },
            )
        }
    }

    #[test]
    fn an_agent_with_own_settings_from_a_file_and_inline() {
        let agent = with_own(
            &[
                (
                    "programs.agent.settings.line",
                    Layer::HostStream,
                    r#""work""#,
                    None,
                ),
                (
                    "programs.agent.settings.tui",
                    Layer::Host,
                    r#""fullscreen""#,
                    Some("/home/user/agent.json"),
                ),
            ],
            Some(OwnStatus {
                passed: Some("--own /state/fix--one/agent/own.json".into()),
                read_back: false,
                files: vec![OwnFileStatus {
                    layer: Layer::Host,
                    written: "agent.json".into(),
                    read: "/home/user/agent.json".into(),
                    left_out: vec![
                        Reserved {
                            key: "env".into(),
                            owner: "the account".into(),
                        },
                        Reserved {
                            key: "perms.mode".into(),
                            owner: "flume's mode".into(),
                        },
                    ],
                }],
            }),
        );
        assert_eq!(
            agent_lines(&agent, "work", "fix")[3..],
            [
                r#"    programs.agent.settings.line = "work" (from host-stream)"#,
                r#"    programs.agent.settings.tui = "fullscreen" (from host, the file /home/user/agent.json)"#,
                "    the file /home/user/agent.json (from host)",
                "      env left out, owned by the account",
                "      perms.mode left out, owned by flume's mode",
                "    own settings passed as --own /state/fix--one/agent/own.json",
                "    own settings not read back",
            ]
        );
    }

    #[test]
    fn a_long_own_setting_is_elided() {
        let hooks = format!(r#"{{"Stop":[{{"command":"{}"}}]}}"#, "x".repeat(80));
        let list = format!(r#"["{}"]"#, "y".repeat(90));
        let short = r#"{"command":"line"}"#;
        let agent = with_own(
            &[
                ("programs.agent.settings.allow", Layer::Kind, &list, None),
                (
                    "programs.agent.settings.hooks",
                    Layer::Host,
                    &hooks,
                    Some("/home/user/agent.json"),
                ),
                ("programs.agent.settings.status", Layer::Host, short, None),
            ],
            None,
        );
        assert_eq!(
            agent_lines(&agent, "work", "fix")[3..],
            [
                "    programs.agent.settings.allow = […] (from kind)".to_string(),
                "    programs.agent.settings.hooks = {…} (from host, the file /home/user/agent.json)"
                    .to_string(),
                format!("    programs.agent.settings.status = {short} (from host)"),
            ]
        );
    }

    #[test]
    fn an_agent_with_no_own_settings() {
        let agent = with_own(&[("model", Layer::Launch, "large", None)], None);
        assert_eq!(
            agent_lines(&agent, "work", "fix")[3..],
            ["    model = large (from launch)"]
        );
        let none_passed = with_own(
            &[],
            Some(OwnStatus {
                passed: None,
                read_back: false,
                files: vec![OwnFileStatus {
                    layer: Layer::Host,
                    written: "agent.json".into(),
                    read: "/home/user/agent.json".into(),
                    left_out: vec![],
                }],
            }),
        );
        assert_eq!(
            agent_lines(&none_passed, "work", "fix")[3..],
            [
                "    the file /home/user/agent.json (from host)",
                "    own settings not read back",
            ]
        );
    }

    #[test]
    fn a_mode_from_the_hosts_table() {
        let agent = in_mode(
            "edits",
            Layer::HostKind,
            ModeStatus {
                passed: "edit-files".into(),
                entry: None,
                read_back: true,
            },
        );
        assert_eq!(
            agent_line(&agent),
            "  agent flume:r:fix--one:code:1 (agent): working, in the mode edits (from host-kind) passed as edit-files"
        );
    }

    #[test]
    fn a_tables_entry() {
        let agent = in_mode(
            r#"{ agent = "careful", other = "edits" }"#,
            Layer::Launch,
            ModeStatus {
                passed: "careful".into(),
                entry: Some("agent".into()),
                read_back: true,
            },
        );
        assert_eq!(
            agent_line(&agent),
            r#"  agent flume:r:fix--one:code:1 (agent): working, in the mode { agent = "careful", other = "edits" } (from launch), its entry for agent passed as careful"#
        );
    }

    #[test]
    fn a_mode_not_read_back() {
        let agent = in_mode(
            "edits",
            Layer::Kind,
            ModeStatus {
                passed: "edit-files".into(),
                entry: None,
                read_back: false,
            },
        );
        assert_eq!(
            agent_line(&agent),
            "  agent flume:r:fix--one:code:1 (agent): working, in the mode edits (from kind) passed as edit-files, not read back"
        );
    }

    /// An agent whose layer `layer` gave the effort `word`, none where it
    /// is none, on an account whose `env` names `CLAUDE_CODE_EFFORT_LEVEL`
    /// where `outranked`, as the core gives it: the variable by its name
    /// alone.
    fn with_effort(word: Option<&str>, layer: Layer, outranked: bool) -> AgentStatus {
        let variable = "CLAUDE_CODE_EFFORT_LEVEL";
        let mut from = BTreeMap::new();
        let mut env = BTreeMap::new();
        if outranked {
            env.insert(variable.to_string(), flume_seams::SET.to_string());
            from.insert(
                format!("env.{variable}"),
                Given {
                    layer: Layer::Account,
                    value: flume_seams::SET.into(),
                    file: None,
                },
            );
        }
        if let Some(word) = word {
            from.insert(
                "effort".to_string(),
                Given {
                    layer,
                    value: word.into(),
                    file: None,
                },
            );
        }
        AgentStatus {
            settings: AgentSettings {
                settings: flume_seams::Settings {
                    effort: word.map(Into::into),
                    ..flume_seams::Settings::default()
                },
                env,
                from,
            },
            mode: None,
            effort: word.map(|word| EffortStatus {
                word: word.into(),
                layer,
                entry: None,
                passed: word.into(),
                read_back: false,
                outranked_by: outranked.then(|| variable.to_string()),
            }),
            ..in_mode(
                "edits",
                Layer::Kind,
                ModeStatus {
                    passed: "edit-files".into(),
                    entry: None,
                    read_back: false,
                },
            )
        }
    }

    #[test]
    fn an_effort_from_the_launch() {
        // The launch's `xhigh`, on the agent's line with its layer, passed
        // and not read back, and among its settings
        // (a-model-and-an-effort-are-the-programs-own-words-passed-as-written).
        let agent = with_effort(Some("xhigh"), Layer::Launch, false);
        assert_eq!(
            agent_line(&agent),
            "  agent flume:r:fix--one:code:1 (agent): working, at the effort xhigh (from launch) passed as xhigh, not read back"
        );
        assert_eq!(
            agent_lines(&agent, "work", "fix")[3..],
            ["    effort = xhigh (from launch)"]
        );
    }

    #[test]
    fn an_effort_the_accounts_variable_outranks() {
        // The account's variable named as outranking the effort, by its
        // name, its value never in the answer.
        let agent = with_effort(Some("high"), Layer::HostKind, true);
        assert_eq!(
            agent_line(&agent),
            "  agent flume:r:fix--one:code:1 (agent): working, at the effort high (from host-kind) passed as high, not read back; the account's CLAUDE_CODE_EFFORT_LEVEL outranks it"
        );
        assert_eq!(
            agent_lines(&agent, "work", "fix")[3..],
            [
                "    effort = high (from host-kind)",
                "    env.CLAUDE_CODE_EFFORT_LEVEL = <set> (from account)",
            ]
        );
    }

    #[test]
    fn no_effort() {
        // No layer gave an effort: the line names none, and the account's
        // variable is a variable like any other.
        let agent = with_effort(None, Layer::Launch, true);
        assert_eq!(
            agent_line(&agent),
            "  agent flume:r:fix--one:code:1 (agent): working"
        );
        assert_eq!(
            agent_lines(&agent, "work", "fix")[3..],
            ["    env.CLAUDE_CODE_EFFORT_LEVEL = <set> (from account)"]
        );
    }

    #[test]
    fn a_start_without_its_settings() {
        let unsettled = UnsettledStart {
            stage: "code".into(),
            start: 1,
            at: 54_000,
            unsettled: Unsettled {
                missing: vec!["AGENT_HOME".into()],
                ..Unsettled::default()
            },
        };
        assert_eq!(
            unsettled_line(&unsettled),
            "  without its settings: code's start 1 began at 54000 without AGENT_HOME, and was not taken as its stage's agent"
        );
    }

    #[test]
    fn a_start_in_another_mode() {
        // A start that asked `all` and began in `ask-each`, named on its
        // own line with both modes and no variable
        // (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
        let unsettled = UnsettledStart {
            stage: "code".into(),
            start: 2,
            at: 54_000,
            unsettled: Unsettled {
                mode: Some(ModeBegan {
                    asked: "all".into(),
                    began: Some("ask-each".into()),
                }),
                ..Unsettled::default()
            },
        };
        assert_eq!(
            unsettled_line(&unsettled),
            "  without its settings: code's start 2 began at 54000 in the mode `ask-each`, where its start asked `all`, and was not taken as its stage's agent"
        );
    }

    #[test]
    fn a_carried_conversation() {
        assert_eq!(
            conversation_line(&Conversation {
                from: 1,
                cause: flume_seams::CarryCause::Spent,
                carried: true,
                why: None,
            }),
            "    carries the conversation of start 1"
        );
    }

    #[test]
    fn a_conversation_that_stayed() {
        assert_eq!(
            conversation_line(&Conversation {
                from: 1,
                cause: flume_seams::CarryCause::Spent,
                carried: false,
                why: Some("the chosen account's configuration home (`CLAUDE_CONFIG_DIR`) does not reach its conversation: its `projects` folder is not the stopped account's".into()),
            }),
            "    starts afresh after start 1: the chosen account's configuration home (`CLAUDE_CONFIG_DIR`) does not reach its conversation: its `projects` folder is not the stopped account's"
        );
    }

    #[test]
    fn a_carried_start_not_begun() {
        let uncarried = UncarriedStart {
            stage: "code".into(),
            start: 2,
            at: 54_000,
            words: "the start that carried its conversation ended before it said it started".into(),
        };
        assert_eq!(
            uncarried_line(&uncarried),
            "  carried and not begun: code's start 2 at 54000: the start that carried its conversation ended before it said it started, and its stage started afresh"
        );
    }

    #[test]
    fn a_start_in_another_conversation() {
        let unsettled = UnsettledStart {
            stage: "code".into(),
            start: 2,
            at: 54_000,
            unsettled: Unsettled {
                session: true,
                ..Unsettled::default()
            },
        };
        assert_eq!(
            unsettled_line(&unsettled),
            "  without its settings: code's start 2 began at 54000 in another conversation than the one its start resumes, and was not taken as its stage's agent"
        );
    }

    #[test]
    fn a_move_with_its_conversation_and_without() {
        let moved = |carried| {
            MoveStatus::of(&AccountMove {
                on: MoveOn::Stage {
                    stage: "code".into(),
                },
                from: "work-1".into(),
                to: "work-2".into(),
                why: MoveWhy::Spent,
                at: 54_000,
                carried: Some(carried),
                window: None,
                until: None,
            })
        };
        assert_eq!(
            moved(true).words(),
            "code moved from work-1 to work-2 at 54000, work-1 spent, its conversation with it, its agents after starting without work-1's cache"
        );
        assert_eq!(
            moved(false).words(),
            "code moved from work-1 to work-2 at 54000, work-1 spent, its conversation stayed behind, its agents after starting without work-1's cache"
        );
        assert_eq!(
            serde_json::to_value(moved(true)).unwrap()["carried"],
            json!(true)
        );
    }

    #[test]
    fn a_move() {
        let moved = MoveStatus::of(&AccountMove {
            on: MoveOn::Stage {
                stage: "code".into(),
            },
            from: "work-1".into(),
            to: "work-2".into(),
            why: MoveWhy::Spent,
            at: 54_000,
            carried: None,
            window: None,
            until: None,
        });
        assert_eq!(
            moved.words(),
            "code moved from work-1 to work-2 at 54000, work-1 spent, its agents after starting without work-1's cache"
        );
        assert_eq!(
            serde_json::to_value(&moved).unwrap(),
            json!({"on": "stage", "stage": "code", "from": "work-1", "to": "work-2", "why": "spent", "at": 54000, "cache": "lost"})
        );
    }

    #[test]
    fn the_hosts_pools() {
        let host = HostStatus {
            pools: vec![PoolStatus {
                name: "work".into(),
                strategy: Strategy::FillFirst,
                threshold: 90,
                accounts: vec![
                    AccountStatus {
                        name: "work-1".into(),
                        program: "agent".into(),
                        running: 2,
                        bound: Some(4),
                        spent_until: None,
                        spent_unread: None,
                        spent_window: None,
                        reading: None,
                        usage_unread: None,
                        past: None,
                        home: None,
                        home_unread: None,
                        holding: vec![],
                    },
                    AccountStatus {
                        name: "work-2".into(),
                        program: "agent".into(),
                        running: 0,
                        bound: None,
                        spent_until: Some(54_000),
                        spent_unread: None,
                        spent_window: None,
                        reading: None,
                        usage_unread: None,
                        past: None,
                        home: None,
                        home_unread: None,
                        holding: vec![],
                    },
                    AccountStatus {
                        name: "work-3".into(),
                        program: "agent".into(),
                        running: 0,
                        bound: None,
                        spent_until: Some(51_000),
                        spent_unread: Some("You've hit your limit".into()),
                        spent_window: None,
                        reading: None,
                        usage_unread: None,
                        past: None,
                        home: None,
                        home_unread: None,
                        holding: vec![],
                    },
                    AccountStatus {
                        name: "work-4".into(),
                        program: "agent".into(),
                        running: 0,
                        bound: None,
                        spent_until: Some(300_000),
                        spent_unread: None,
                        spent_window: Some(SpentWindow {
                            window: "7-day".into(),
                            words: "You've hit your weekly limit".into(),
                        }),
                        reading: None,
                        usage_unread: None,
                        past: None,
                        home: None,
                        home_unread: None,
                        holding: vec![],
                    },
                ],
            }],
            ..HostStatus::default()
        };
        assert_eq!(
            host_lines(&host),
            vec![
                "host: 0 agents running, no bound".to_string(),
                "  pool work, fill-first, threshold 90%:".to_string(),
                "    work-1 (agent): 2 agents running of 4".to_string(),
                "    work-2 (agent): 0 agents running, no bound of its own, spent until 54000"
                    .to_string(),
                "    work-3 (agent): 0 agents running, no bound of its own, spent until 51000"
                    .to_string(),
                "      spent an hour: no reset read in \"You've hit your limit\"".to_string(),
                "    work-4 (agent): 0 agents running, no bound of its own, spent until 300000"
                    .to_string(),
                "      spent until its reading's reset in 7-day: no reset read in \"You've hit your weekly limit\""
                    .to_string(),
                "  no caller keeps watch: the places where something is pending settle at each command of flume's that acts".to_string(),
            ]
        );
    }

    #[test]
    fn an_accounts_configuration_home() {
        // work-1's home under its line, nothing under work-2's, which has
        // none, and why under work-3's, whose home cannot be read
        // (status-names-each-accounts-configuration-home).
        let pool = PoolStatus {
            name: "work".into(),
            strategy: Strategy::FillFirst,
            threshold: 90,
            accounts: vec![
                AccountStatus {
                    home: Some("/home/op/.agent-work-1".into()),
                    ..read("work-1", None, None)
                },
                read("work-2", None, None),
                AccountStatus {
                    home_unread: Some(
                        "env.FAKE_HOME names $WORK_HOMES, which the host user's login environment lacks"
                            .into(),
                    ),
                    ..read("work-3", None, None)
                },
            ],
        };
        assert_eq!(
            pool_lines(&pool),
            vec![
                "  pool work, fill-first, threshold 90%:".to_string(),
                "    work-1 (agent): 0 agents running, no bound of its own".to_string(),
                "      configuration home /home/op/.agent-work-1".to_string(),
                "    work-2 (agent): 0 agents running, no bound of its own".to_string(),
                "    work-3 (agent): 0 agents running, no bound of its own".to_string(),
                "      no configuration home: env.FAKE_HOME names $WORK_HOMES, which the host user's login environment lacks"
                    .to_string(),
            ]
        );
    }

    /// Where a kind of `source` came from, `name@version`, with nothing
    /// but its identity and source given.
    fn kind_from(source: &str, name: &str, version: u32) -> KindFrom {
        KindFrom {
            identity: flume_seams::KindIdentity {
                source: source.into(),
                name: name.into(),
                version,
                spelled: format!("{source}/{name}@{version}"),
            },
            source: source.into(),
            source_file: None,
            kind_dir: None,
            declaration_file: None,
            revision: None,
            hash: None,
            lock_file: None,
        }
    }

    #[test]
    fn a_kind_of_a_hosts_source() {
        // acme/review@1, locked in the host's lock, on its line with the
        // source's file, the kind's directory, its hash and the lock.
        let from = KindFrom {
            source_file: Some("/c/flume/sources/acme.toml".into()),
            kind_dir: Some("/k/acme/review@1".into()),
            hash: Some("sha256:ab12".into()),
            lock_file: Some("/c/flume/flume.lock".into()),
            ..kind_from("acme", "review", 1)
        };
        assert_eq!(
            kind_line(Some(&from)).as_deref(),
            Some("  kind acme/review@1 from the source acme (/c/flume/sources/acme.toml) at /k/acme/review@1, its hash sha256:ab12, locked in /c/flume/flume.lock")
        );
    }

    #[test]
    fn the_repositorys_a_launchs_and_flumes_own() {
        // The repository's bump@2 with the base's revision, a launch's
        // kind with its file, and flume's own change@2 with its hash and
        // no lock.
        let repos = KindFrom {
            declaration_file: Some(".config/flume.toml".into()),
            revision: Some(flume_seams::Revision::new("c0ffee")),
            ..kind_from("repo", "bump", 2)
        };
        assert_eq!(
            kind_line(Some(&repos)).as_deref(),
            Some("  kind repo/bump@2 from the repository at c0ffee")
        );
        let launchs = KindFrom {
            declaration_file: Some("/w/kinds.toml".into()),
            ..kind_from("launch", "fix", 1)
        };
        assert_eq!(
            kind_line(Some(&launchs)).as_deref(),
            Some("  kind launch/fix@1 from /w/kinds.toml")
        );
        let own = KindFrom {
            hash: Some("sha256:cd34".into()),
            ..kind_from("flume", "change", 2)
        };
        assert_eq!(
            kind_line(Some(&own)).as_deref(),
            Some("  kind flume/change@2, flume's own, its hash sha256:cd34")
        );
    }

    #[test]
    fn a_place_that_names_no_kinds_source() {
        // Held state with no `kind_from` gives no kind line, the place's
        // first line giving the source from `declared`.
        assert_eq!(kind_line(None), None);
    }

    #[test]
    fn the_amendments_of_a_place_are_printed() {
        // Each amendment has one line: its id, the first line of its words,
        // and the agents that have it, or that none has and what it waits for.
        let amendment = |digit: &str, words: &str| Amendment {
            id: digit.repeat(32),
            follows: None,
            made_by: None,
            claims: vec![],
            words: words.into(),
            change: "Take the lock on the file.".into(),
        };
        let held = |digit: &str, agents, waits_for| AmendmentStatus {
            amendment_id: digit.repeat(32),
            kept_at: 100,
            queued: false,
            agents,
            waits_for,
        };
        let agent = |stage: &str, run, by| AmendedAgent {
            stage: stage.into(),
            run,
            by,
            at: 110,
        };
        let place = PlaceStatus {
            amendments: vec![
                amendment("a", "Lock the file.\n\nAnd not its folder."),
                amendment("b", "Lock no file."),
                amendment("c", "Lock each file."),
            ],
            amendments_held: vec![
                held(
                    "a",
                    vec![
                        agent("code", 1, AmendmentBy::Message),
                        agent("verify", 2, AmendmentBy::Prompt),
                    ],
                    None,
                ),
                held("b", vec![], Some(AwaitedBy::Confirm)),
                held("c", vec![], None),
            ],
            ..a_place()
        };
        let lines = place_lines(&place);
        let lines: Vec<&String> = lines
            .iter()
            .filter(|line| line.starts_with("  amendment "))
            .collect();
        assert_eq!(
            lines,
            [
                &format!(
                    "  amendment {}: Lock the file.; had by code 1 by a message, verify 2 by its prompt",
                    "a".repeat(32)
                ),
                &format!(
                    "  amendment {}: Lock no file.; no agent has it: it waits for the running agent's confirm",
                    "b".repeat(32)
                ),
                &format!(
                    "  amendment {}: Lock each file.; no agent has it",
                    "c".repeat(32)
                ),
            ]
        );
    }

    #[test]
    fn recipients_with_where_they_came_from() {
        // Each place's recipients with where its launch took them, the
        // answerer with its source and the standing agent with its name
        // and source; a place that names no source gives them alone.
        let line = |recipients: &[&str], from: Option<RecipientsFrom>| {
            place_lines(&PlaceStatus {
                recipients: recipients.iter().map(|name| name.to_string()).collect(),
                recipients_from: from,
                ..a_place()
            })
            .into_iter()
            .find(|line| line.starts_with("  recipients: "))
        };
        assert_eq!(
            line(&["ops"], Some(RecipientsFrom::Launch)).as_deref(),
            Some("  recipients: ops, from the launch")
        );
        assert_eq!(
            line(
                &["east/operator"],
                Some(RecipientsFrom::Answerer {
                    source: "acme".into()
                })
            )
            .as_deref(),
            Some("  recipients: east/operator, from the stream's answerer, declared by acme")
        );
        assert_eq!(
            line(&["conductor"], Some(RecipientsFrom::Environment)).as_deref(),
            Some("  recipients: conductor, from $FLUME_RECIPIENT")
        );
        assert_eq!(
            line(&["pane-7"], Some(RecipientsFrom::Session)).as_deref(),
            Some("  recipients: pane-7, from the session that launched it")
        );
        assert_eq!(
            line(
                &["east/planner"],
                Some(RecipientsFrom::Standing {
                    agent: "east-planner".into(),
                    source: "acme".into()
                })
            )
            .as_deref(),
            Some(
                "  recipients: east/planner, from the standing agent east-planner \
                 that launched it, declared by acme"
            )
        );
        assert_eq!(line(&["ops"], None).as_deref(), Some("  recipients: ops"));
        assert_eq!(line(&[], None), None);
    }

    #[test]
    fn an_ends_recipients_pending_expired_and_confirmed() {
        // Under an end, its number, and each recipient pending, expired
        // since when and never confirmed under, delivered by its position
        // and when, or keeping its own position
        // (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
        let end = EndStatus {
            owed: vec![
                flume_seams::OwedTo {
                    noticed_at: None,
                    recipient: "bomdrive".into(),
                    expired: true,
                    known: false,
                },
                flume_seams::OwedTo {
                    noticed_at: None,
                    recipient: "ops".into(),
                    expired: false,
                    known: true,
                },
            ],
            confirmed: vec![flume_seams::ConfirmedBy {
                recipient: "boomdrive".into(),
                at: 131,
            }],
            own: vec!["runner".into()],
            drive: None,
            deliveries: vec![],
            delivery: Some("fix--one/0a1b2c3d/submission/1/landed".into()),
            expires_at: Some(604_930),
            number: Some(5),
            pending_for: vec!["bomdrive".into(), "ops".into()],
            ..end_status(
                &EndHeld {
                    of: EndOf::Submission {
                        submit: 1,
                        verdict: flume_seams::Verdict::Landed {
                            commit: flume_seams::Revision::new("c9"),
                            place_removed: false,
                            branch_removed: false,
                        },
                        earlier: false,
                    },
                    read_at: 130,
                    delivery_recorded: false,
                    answer: None,
                    claim: None,
                },
                &["bomdrive", "ops", "boomdrive", "runner"],
            )
        };
        let lines = place_lines(&PlaceStatus {
            ends: vec![end],
            ..a_place()
        });
        let at = lines
            .iter()
            .position(|line| line.starts_with("  ended submission/1/landed: "))
            .expect("the landing's line");
        assert!(lines[at].contains("; number 5"), "{lines:#?}");
        assert_eq!(
            lines[at + 1..at + 5],
            [
                "    bomdrive: pending, expired since 604930, never confirmed".to_string(),
                "    ops: pending".to_string(),
                "    boomdrive: delivered by its position at 131".to_string(),
                "    runner: keeps its own position".to_string(),
            ],
            "{lines:#?}"
        );
    }

    #[test]
    fn the_hosts_expired_ends() {
        // Two expired ends in the person's form: a line for each, saying
        // never confirmed, and how its recipient confirms it
        // (a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
        let expired = |name: &str| flume_core::ExpiredEnd {
            place: PlaceId::new(format!("/d/places/1/fix--{name}")),
            key: "submission/1/landed".parse().unwrap(),
            delivery: format!("fix--{name}/0a1b2c3d/submission/1/landed"),
            drive: "local".into(),
            recipient: "bomdrive".into(),
            known: false,
            expires_at: 604_930,
        };
        let lines = host_lines(&HostStatus {
            expired: vec![expired("one"), expired("two")],
            ..HostStatus::default()
        });
        for name in ["one", "two"] {
            let line = format!(
                "  expired: /d/places/1/fix--{name} submission/1/landed for bomdrive since 604930, never confirmed; confirm: flume confirm --recipient bomdrive fix--{name}/0a1b2c3d/submission/1/landed"
            );
            assert!(lines.contains(&line), "{line} not in {lines:#?}");
        }
    }

    #[test]
    fn the_inbox_and_a_wait_confirm_as_their_recipient() {
        // An end the inbox or a wait hands to `east/ops` says how
        // `east/ops` confirms it, by its name, since the caller's own name,
        // its session's in a pane, is not the one it is owed under
        // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
        let end = EndStatus {
            drive: None,
            deliveries: vec![],
            delivery: Some("fix--one/0a1b2c3d/submission/1/landed".into()),
            ..end_status(
                &EndHeld {
                    of: EndOf::Submission {
                        submit: 1,
                        verdict: flume_seams::Verdict::Landed {
                            commit: flume_seams::Revision::new("c9"),
                            place_removed: false,
                            branch_removed: false,
                        },
                        earlier: false,
                    },
                    read_at: 130,
                    delivery_recorded: false,
                    answer: None,
                    claim: None,
                },
                &["east/ops"],
            )
        };
        let confirm =
            "confirm: flume confirm --recipient east/ops fix--one/0a1b2c3d/submission/1/landed";
        let inbox = Answer::Inbox {
            recipient: "east/ops".into(),
            ends: vec![flume_core::Collected {
                place: PlaceId::new("/d/places/1/fix--one"),
                kind: "fix".into(),
                name: "one".into(),
                end: end.clone(),
                confirmed: false,
                expired: false,
            }],
            waiting: vec![],
            messages: vec![],
            left_owed: vec![],
            not_handed: vec![],
            cannot_read: vec![],
        };
        assert_eq!(
            person(&inbox),
            format!(
                "fix--one submission landed c9 [submission/1/landed]; read: flume status /d/places/1/fix--one; {confirm}"
            )
        );
        let wait = Answer::Waited {
            place: PlaceId::new("/d/places/1/fix--one"),
            recipient: "east/ops".into(),
            end: Some(end),
            delivered: true,
            left_owed: vec![],
        };
        assert_eq!(
            person(&wait),
            format!(
                "/d/places/1/fix--one submission landed c9 for east/ops: handed over by this wait; pending until east/ops confirms it; {confirm}"
            )
        );
    }

    /// The end `end` as status gives it to a place whose recipients are
    /// `recipients`, no delivery of it recorded.
    fn end_status(end: &EndHeld, recipients: &[&str]) -> EndStatus {
        let recipients: Vec<String> = recipients.iter().map(ToString::to_string).collect();
        EndStatus {
            end: end.clone(),
            key: end.of.end_key(),
            pending_for: end.recipients(&recipients),
            open_until: match &end.of {
                EndOf::Stage { end, .. } => end.open_until,
                _ => None,
            },
            confirmed: vec![],
            drive: None,
            deliveries: vec![],
            delivery: None,
            expires_at: None,
            number: None,
            owed: vec![],
            own: vec![],
        }
    }

    #[test]
    fn a_drops_end_line() {
        // A drop's end as any end's line, pending for the recipient that is
        // no role's address, and no caller's line.
        let place = PlaceStatus {
            recipients: vec!["east/planner".into(), "boomdrive".into()],
            recipients_from: Some(RecipientsFrom::Launch),
            ends: vec![end_status(
                &EndHeld {
                    of: EndOf::Over {
                        over: flume_seams::Over::Dropped,
                        words: None,
                        head: None,
                    },
                    read_at: 500,
                    delivery_recorded: false,
                    answer: None,
                    claim: None,
                },
                &["east/planner", "boomdrive"],
            )],
            ..a_place()
        };
        let lines = place_lines(&place);
        assert!(
            lines
                .iter()
                .any(|line| line == "  ended over/dropped: dropped; pending for boomdrive"),
            "{lines:#?}"
        );
        assert!(
            !lines.iter().any(|line| line.starts_with("  caller: ")),
            "{lines:#?}"
        );
    }

    #[test]
    fn a_streams_answerer() {
        // The one role standing behind a stream with its source, or the
        // roles that each declare to
        // (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
        let by = |address: &str, source: &str| flume_seams::DeclaredBy {
            address: address.into(),
            source: source.into(),
        };
        assert_eq!(
            answerer_line(&StreamAnswerer::Stands(by("east/operator", "acme"))),
            "    its answerer: east/operator, declared by acme"
        );
        assert_eq!(
            answerer_line(&StreamAnswerer::Contested {
                roles: vec![by("east/door", "beta"), by("east/operator", "acme")]
            }),
            "    no one answerer: east/door, declared by beta and east/operator, declared by acme each stand behind it"
        );
    }

    #[test]
    fn a_sources_roles() {
        // Each source's roles file with the addresses it declares, none, or
        // why it cannot be read, and each entry that declares nothing with
        // why.
        let source = |roles: &[&str], file: Option<&str>, fault: Option<&str>| SourceStatus {
            name: "acme".into(),
            source_file: "/c/flume/sources/acme.toml".into(),
            kinds_dir: Some("/k/acme".into()),
            kinds: vec!["acme/turn@1".into()],
            cannot_read: None,
            roles_file: file.map(str::to_string),
            roles: roles.iter().map(|role| role.to_string()).collect(),
            roles_refused: vec![],
            roles_cannot_read: fault.map(str::to_string),
        };
        let first = "  source acme (/c/flume/sources/acme.toml) at /k/acme: acme/turn@1";
        assert_eq!(
            source_lines(&source(
                &["east/operator", "east/ops"],
                Some("/s/acme/roles.toml"),
                None
            )),
            [
                first,
                "    its roles (/s/acme/roles.toml): east/operator, east/ops"
            ]
        );
        assert_eq!(
            source_lines(&source(&[], Some("/s/acme/roles.toml"), None)),
            [first, "    its roles (/s/acme/roles.toml): declares none"]
        );
        assert_eq!(
            source_lines(&source(&[], None, Some("/s/acme/roles.toml: no such file"))),
            [
                first,
                "    its roles: cannot be read: /s/acme/roles.toml: no such file"
            ]
        );
        assert_eq!(source_lines(&source(&[], None, None)), [first]);
        let refused = SourceStatus {
            roles_refused: vec![flume_seams::RoleRefused {
                address: "east/ops".into(),
                source: "acme".into(),
                reason: "its kind beta/ops is not acme's".into(),
            }],
            ..source(&["east/operator"], Some("/s/acme/roles.toml"), None)
        };
        assert_eq!(
            source_lines(&refused),
            [
                first,
                "    its roles (/s/acme/roles.toml): east/operator",
                "    declares nothing for east/ops: its kind beta/ops is not acme's"
            ]
        );
    }

    #[test]
    fn a_standing_roles_place_and_its_checkouts() {
        // A standing role's place with no branch line and a line for each
        // checkout, a move not made with its words and what it holds; and
        // its address with its place, hibernating since when.
        let checkout = |folder: &str| flume_core::CheckoutStatus {
            repository: format!("/code/{folder}"),
            address: None,
            folder: folder.into(),
            base: "main".into(),
            revision: flume_seams::Revision::new("c1"),
            moved_at: Some(3600),
            base_from: Some(BaseFrom::Origin),
            unmoved: None,
            copies: None,
            last_read: None,
            read: PlaceRead::Live {
                branch: "(detached)".into(),
                head: flume_seams::Revision::new("c1"),
                holds: flume_seams::Holds::default(),
            },
        };
        let place = PlaceStatus {
            branch: String::new(),
            checkouts: vec![
                checkout("flume"),
                flume_core::CheckoutStatus {
                    unmoved: Some(flume_seams::Unmoved {
                        at: 7200,
                        tip: Some(flume_seams::Revision::new("c9")),
                        reason: "your local changes would be overwritten".into(),
                    }),
                    read: PlaceRead::Live {
                        branch: "(detached)".into(),
                        head: flume_seams::Revision::new("c1"),
                        holds: flume_seams::Holds {
                            untracked: vec!["notes.md".into()],
                            ..flume_seams::Holds::default()
                        },
                    },
                    ..checkout("blueprints")
                },
            ],
            ..a_place()
        };
        let lines = place_lines(&place);
        assert!(
            !lines.iter().any(|line| line.starts_with("  branch ")),
            "a branch line: {lines:?}"
        );
        let at = lines
            .iter()
            .position(|line| line.starts_with("  checkout flume:"))
            .expect("the flume checkout's line");
        assert_eq!(
            lines[at..at + 4],
            [
                "  checkout flume: /code/flume at c1, from main (at origin), moved at 3600",
                "  checkout blueprints: /code/blueprints at c1, from main (at origin), moved at 3600",
                "    not moved to c9 at 7200: your local changes would be overwritten",
                "    holds neither committed nor ignored: notes.md",
            ]
        );
        let lines = host_lines(&HostStatus {
            addresses: vec![AddressStatus {
                address: "east/ops".into(),
                role: None,
                run: Some(PlaceId::new("/places/desk--east-ops")),
                pending: vec![],
                unwoken: None,
                standing: None,
                carried: None,
                wakes_nothing: None,
                messages: vec![],
                reporting: vec![],
                stalled: None,
                standing_role: Some(flume_core::StandingRoleStatus {
                    place: PlaceId::new("/places/desk--east-ops"),
                    hibernating_since: Some(7200),
                }),
            }],
            ..HostStatus::default()
        });
        assert_eq!(
            lines[1..lines.len() - 1],
            [
                "  0 ends pending for east/ops, its run /places/desk--east-ops",
                "    its standing role's place /places/desk--east-ops, hibernating since 7200",
            ]
        );
    }

    #[test]
    fn an_address_carried_or_waking_nothing() {
        // An address with ends pending that a source declares carried, or
        // that no source declares, with why
        // (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
        let address = |name: &str, carried, wakes_nothing: Option<&str>| AddressStatus {
            address: name.into(),
            role: None,
            run: None,
            pending: pending(1),
            unwoken: None,
            standing: None,
            carried,
            wakes_nothing: wakes_nothing.map(str::to_string),
            messages: vec![],
            reporting: vec![],
            stalled: None,
            standing_role: None,
        };
        let lines = host_lines(&HostStatus {
            addresses: vec![
                address(
                    "north/planner",
                    Some(flume_seams::CarriedRole {
                        source: "acme".into(),
                        answers: None,
                    }),
                    None,
                ),
                address(
                    "east/planner",
                    None,
                    Some("no source of the host declares east/planner"),
                ),
            ],
            ..HostStatus::default()
        });
        assert_eq!(
            lines[1..lines.len() - 1],
            [
                "  1 ends pending for north/planner, no run; acme declares it carried, its run on another host",
                "    /places/fix--one: code delivered",
                "  1 ends pending for east/planner, no run; it wakes nothing: no source of the host declares east/planner",
                "    /places/fix--one: code delivered",
            ]
        );
    }

    #[test]
    fn a_roles_messages_and_the_places_reporting_to_it() {
        // Under the address, each message pending at it with its key,
        // sender and first line, and each place reporting to it.
        let lines = host_lines(&HostStatus {
            addresses: vec![AddressStatus {
                address: "east/ops".into(),
                role: None,
                run: Some(PlaceId::new("/places/turn--east-ops")),
                pending: vec![],
                unwoken: None,
                standing: None,
                carried: None,
                wakes_nothing: None,
                messages: vec![flume_core::PendingMessage {
                    key: "message/east/ops/0a1b2c3d".into(),
                    from: Some("ops".into()),
                    at: 120,
                    line: "the nightly job failed".into(),
                    handovers: vec![],
                    expired: false,
                    state: MessageState::Waiting,
                    since: 120,
                    noticed_at: None,
                    read: None,
                    waits: Some(MessageWaits::NextSettle),
                    waits_until: Some(MessageWaitsUntil::Confirmed),
                }],
                reporting: vec![
                    PlaceId::new("/places/fix--one"),
                    PlaceId::new("/places/fix--two"),
                ],
                stalled: None,
                standing_role: None,
            }],
            ..HostStatus::default()
        });
        let message = format!(
            "      message/east/ops/0a1b2c3d from ops: the nightly job failed; sent at {}, waits until its agent confirms it, waiting: the next settle gives the notice",
            sent_at(120, &chrono::Local)
        );
        assert_eq!(
            lines[1..lines.len() - 1],
            [
                "  0 ends pending for east/ops, its run /places/turn--east-ops",
                "    messages:",
                message.as_str(),
                "    reporting: fix--one, fix--two",
            ]
        );
    }

    #[test]
    fn a_messages_times_are_in_the_readers_zone() {
        // Sent at 14:02 UTC and read five hours west of it, a message was
        // sent at 09:02, and in a zone past midnight on the next day. A
        // confirmed one waits no more.
        let mut message = flume_core::PendingMessage {
            key: "message/east/ops/0a1b2c3d".into(),
            from: Some("ops".into()),
            at: 1_798_120_920,
            line: "look".into(),
            handovers: vec![],
            expired: false,
            state: MessageState::Waiting,
            since: 1_798_120_920,
            noticed_at: None,
            read: None,
            waits: Some(MessageWaits::NextNotice { at: 1_798_121_520 }),
            waits_until: Some(MessageWaitsUntil::Confirmed),
        };
        let zone = |hours: i32| chrono::FixedOffset::east_opt(hours * 3600).unwrap();
        assert_eq!(
            message_line_in(&message, &zone(-5)),
            "message/east/ops/0a1b2c3d from ops: look; sent at 2026-12-24 09:02, waits until its agent confirms it, waiting: the next notice is due at 09:12"
        );
        assert_eq!(sent_at(message.at, &zone(10)), "2026-12-25 00:02");
        let form = serde_json::to_value(&message).unwrap();
        assert_eq!(
            (&form["at"], &form["waits_until"]),
            (&json!(1_798_120_920), &json!("confirmed"))
        );
        message.state = MessageState::Confirmed;
        message.waits = None;
        message.waits_until = None;
        assert_eq!(
            message_line_in(&message, &zone(-5)),
            "message/east/ops/0a1b2c3d from ops: look; confirmed at 09:02"
        );
        assert!(serde_json::to_value(&message)
            .unwrap()
            .get("waits_until")
            .is_none());
    }

    #[test]
    fn status_gives_a_places_messages() {
        // Under the place, each message at its agent's address: one noticed
        // at 14:02, and one whose stage waits on an answer.
        let at = 1_798_120_920;
        let message = |token: &str, line: &str| flume_core::PendingMessage {
            key: format!("message/place/fix--one/0a1b2c3d/{token}"),
            from: Some("ops".into()),
            at,
            line: line.into(),
            handovers: vec![],
            expired: false,
            state: MessageState::Waiting,
            since: at,
            noticed_at: None,
            read: None,
            waits: None,
            waits_until: Some(MessageWaitsUntil::Confirmed),
        };
        let sent = sent_at(at, &chrono::Local);
        let noticed = in_zone(at, &chrono::Local, "%H:%M");
        let lines = place_lines(&PlaceStatus {
            agent_address: Some("place/fix--one/0a1b2c3d".into()),
            messages: vec![
                flume_core::PendingMessage {
                    state: MessageState::Noticed,
                    noticed_at: Some(at),
                    ..message("1111aaaa", "commit lock.rs")
                },
                flume_core::PendingMessage {
                    waits: Some(MessageWaits::Answer),
                    ..message("2222bbbb", "main has moved")
                },
            ],
            ..a_place()
        });
        let from = lines
            .iter()
            .position(|line| line == "  messages at place/fix--one/0a1b2c3d:");
        assert_eq!(
            from.map(|from| &lines[from + 1..from + 3]),
            Some(
                &[
                    format!("    message/place/fix--one/0a1b2c3d/1111aaaa from ops: commit lock.rs; sent at {sent}, waits until its agent confirms it, noticed at {noticed}"),
                    format!("    message/place/fix--one/0a1b2c3d/2222bbbb from ops: main has moved; sent at {sent}, waits until its agent confirms it, waiting: its stage waits on an answer"),
                ][..]
            ),
            "{lines:?}"
        );
        // Under the host, one left at a place that ended.
        let lines = host_lines(&HostStatus {
            undelivered: vec![flume_core::UndeliveredMessage {
                address: "place/fix--one/0a1b2c3d".into(),
                key: "message/place/fix--one/0a1b2c3d/1111aaaa".into(),
                from: Some("ops".into()),
                at,
                line: "commit lock.rs".into(),
                expired: false,
                told: true,
                confirm: "flume confirm --recipient place/fix--one/0a1b2c3d message/place/fix--one/0a1b2c3d/1111aaaa".into(),
            }],
            ..HostStatus::default()
        });
        assert_eq!(
            lines.last().map(String::as_str),
            Some("  undelivered at place/fix--one/0a1b2c3d: message/place/fix--one/0a1b2c3d/1111aaaa from ops: commit lock.rs; its sender told; confirm: flume confirm --recipient place/fix--one/0a1b2c3d message/place/fix--one/0a1b2c3d/1111aaaa")
        );
    }

    #[test]
    fn a_doors_run_whose_stall_reached_no_one() {
        // The run of its stream's own answerer, stalled with no one to
        // reach, named under the host's addresses.
        let run = PlaceId::new("/places/turn--east-operator");
        let lines = host_lines(&HostStatus {
            addresses: vec![AddressStatus {
                address: "east/operator".into(),
                role: None,
                run: Some(run.clone()),
                pending: vec![],
                unwoken: None,
                standing: None,
                carried: None,
                wakes_nothing: None,
                messages: vec![],
                reporting: vec![],
                stalled: Some(PendingEnd {
                    place: run,
                    key: "stall/420".parse().unwrap(),
                    what: "stalled: a retry of plan".into(),
                }),
                standing_role: None,
            }],
            ..HostStatus::default()
        });
        assert_eq!(
            lines[1..lines.len() - 1],
            [
                "  0 ends pending for east/operator, its run /places/turn--east-operator",
                "    its run /places/turn--east-operator stalled: a retry of plan, which reached no one",
            ]
        );
    }

    /// place-status's "Status says which kinds the host takes".
    #[test]
    fn the_kinds_the_host_takes_are_said_once() {
        let words = "this computer's settings take only timber/apply";
        let host = |taken: Option<&str>| {
            host_lines(&HostStatus {
                computer: Some(flume_core::ComputerName {
                    name: "studio".into(),
                    kept: true,
                }),
                kinds_taken: taken.map(str::to_string),
                ..HostStatus::default()
            })
        };
        let said = |lines: &[String]| {
            lines
                .iter()
                .filter(|line| line.contains("settings take"))
                .count()
        };
        let every = host(None);
        assert_eq!(said(&every), 1);
        let taken = "  this computer's settings take every kind".to_string();
        assert!(every.contains(&taken), "{every:?}");
        let lines = host(Some(words));
        assert_eq!(said(&lines), 1);
        assert!(lines.contains(&format!("  {words}")), "{lines:?}");
    }

    /// place-status's "Status says the host's name": a name that an attach
    /// kept, and the system's with the way to another.
    #[test]
    fn the_hosts_name_is_said_above_the_kinds_it_takes() {
        let lines = |kept| {
            let computer = flume_core::ComputerName {
                name: "studio-agents".into(),
                kept,
            };
            let lines = host_lines(&HostStatus {
                computer: Some(computer),
                ..HostStatus::default()
            });
            let kinds = lines.iter().position(|line| line.contains("settings take"));
            lines[kinds.expect("the kinds") - 1].clone()
        };
        assert_eq!(lines(true), "  this computer's name is studio-agents");
        assert_eq!(
            lines(false),
            "  this computer's name is studio-agents, the system's own: its first `flume host attach` can give it another, with --name"
        );
    }

    #[test]
    fn the_hosts_sources_with_a_fault() {
        // acme with its file, its directory and the kinds it holds, an
        // empty source, a directory that cannot be read, and bad with the
        // fault naming `kinds_dir`.
        let source = |name: &str, kinds_dir: Option<&str>, kinds: &[&str], fault: Option<&str>| {
            SourceStatus {
                name: name.into(),
                source_file: format!("/c/flume/sources/{name}.toml"),
                kinds_dir: kinds_dir.map(str::to_string),
                kinds: kinds.iter().map(|kind| kind.to_string()).collect(),
                cannot_read: fault.map(str::to_string),
                roles_file: None,
                roles: vec![],
                roles_refused: vec![],
                roles_cannot_read: None,
            }
        };
        let host = HostStatus {
            sources: vec![
                source(
                    "acme",
                    Some("/k/acme"),
                    &["acme/review@1", "acme/review@2"],
                    None,
                ),
                source(
                    "bad",
                    None,
                    &[],
                    Some("gives no `kinds_dir`, the directory holding the source's packages"),
                ),
                source("beta", Some("/k/beta"), &[], None),
                source(
                    "gamma",
                    Some("/k/gamma"),
                    &[],
                    Some("/k/gamma, the directory of the source gamma, does not exist"),
                ),
            ],
            ..HostStatus::default()
        };
        assert_eq!(
            host_lines(&host),
            vec![
                "host: 0 agents running, no bound".to_string(),
                "  source acme (/c/flume/sources/acme.toml) at /k/acme: acme/review@1, acme/review@2".to_string(),
                "  source bad (/c/flume/sources/bad.toml): cannot be read: gives no `kinds_dir`, the directory holding the source's packages".to_string(),
                "  source beta (/c/flume/sources/beta.toml) at /k/beta: holds no kind".to_string(),
                "  source gamma (/c/flume/sources/gamma.toml) at /k/gamma: cannot be read: /k/gamma, the directory of the source gamma, does not exist".to_string(),
                "  no caller keeps watch: the places where something is pending settle at each command of flume's that acts".to_string(),
            ]
        );
    }

    /// An unbounded account of `agent`, running none, with `reading` and
    /// `past`.
    fn read(name: &str, reading: Option<ReadingStatus>, past: Option<Past>) -> AccountStatus {
        AccountStatus {
            name: name.into(),
            program: "agent".into(),
            running: 0,
            bound: None,
            spent_until: None,
            spent_unread: None,
            spent_window: None,
            reading,
            usage_unread: None,
            past,
            home: None,
            home_unread: None,
            holding: vec![],
        }
    }

    /// A pool's threshold and its accounts' readings, each taken from an
    /// agent or from the host's reading, stale where it is not fresh, an
    /// account no session reported for with why it has none, and one
    /// whose host's reading was not read with why.
    #[test]
    fn a_pools_threshold_and_its_accounts_readings() {
        let window = |name: &str, used, resets_at, past| WindowStatus {
            name: name.into(),
            used,
            resets_at,
            reset: false,
            past,
        };
        let code = "flume:r:fix--one:code:1";
        let pool = PoolStatus {
            name: "work".into(),
            strategy: Strategy::MostLeft,
            threshold: 80,
            accounts: vec![
                read(
                    "work-1",
                    Some(ReadingStatus::Read {
                        read_at: 53_880,
                        age: 120,
                        agent: code.into(),
                        session: Some("s-1".into()),
                        host: false,
                        fresh: true,
                        windows: vec![
                            window("five_hour", 4_200, Some(61_200), false),
                            window("seven_day", 7_150, None, false),
                        ],
                    }),
                    None,
                ),
                read(
                    "work-2",
                    Some(ReadingStatus::Read {
                        read_at: 52_800,
                        age: 1200,
                        agent: code.into(),
                        session: None,
                        host: false,
                        fresh: false,
                        windows: vec![window("five_hour", 1_000, Some(61_200), false)],
                    }),
                    None,
                ),
                read(
                    "work-3",
                    Some(ReadingStatus::Unread {
                        unread: flume_core::NONE_REPORTED.into(),
                    }),
                    None,
                ),
                read(
                    "work-4",
                    Some(ReadingStatus::Read {
                        read_at: 54_000,
                        age: 0,
                        agent: code.into(),
                        session: Some("s-4".into()),
                        host: false,
                        fresh: true,
                        windows: vec![window("seven_day", 9_500, Some(313_200), true)],
                    }),
                    Some(Past {
                        window: "seven_day".into(),
                        until: 313_200,
                    }),
                ),
                read("work-5", None, None),
                read(
                    "work-6",
                    Some(ReadingStatus::Read {
                        read_at: 53_700,
                        age: 300,
                        agent: String::new(),
                        session: None,
                        host: true,
                        fresh: true,
                        windows: vec![window("7-day", 10_000, Some(313_200), true)],
                    }),
                    Some(Past {
                        window: "7-day".into(),
                        until: 313_200,
                    }),
                ),
                AccountStatus {
                    usage_unread: Some("the file is missing".into()),
                    ..read(
                        "work-7",
                        Some(ReadingStatus::Unread {
                            unread: flume_core::NONE_REPORTED.into(),
                        }),
                        None,
                    )
                },
            ],
        };
        assert_eq!(
            pool_lines(&pool),
            vec![
                "  pool work, most-left, threshold 80%:",
                "    work-1 (agent): 0 agents running, no bound of its own",
                "      five_hour 42% (resets 61200) · seven_day 71.5% · taken at 53880 from flume:r:fix--one:code:1, 2m ago",
                "    work-2 (agent): 0 agents running, no bound of its own",
                "      five_hour 10% (resets 61200) · stale, taken at 52800 from flume:r:fix--one:code:1, 20m ago",
                "    work-3 (agent): 0 agents running, no bound of its own",
                "      no reading: no session flume started has reported its windows",
                "    work-4 (agent): 0 agents running, no bound of its own",
                "      seven_day 95% (resets 313200) · taken at 54000 from flume:r:fix--one:code:1, 0s ago",
                "      past its threshold in seven_day until 313200",
                "    work-5 (agent): 0 agents running, no bound of its own",
                "    work-6 (agent): 0 agents running, no bound of its own",
                "      7-day 100% (resets 313200) · taken at 53700 from the host's reading, 5m ago",
                "      past its threshold in 7-day until 313200",
                "    work-7 (agent): 0 agents running, no bound of its own",
                "      no reading: no session flume started has reported its windows",
                "      the host's reading not read: the file is missing",
            ]
        );
    }

    #[test]
    fn a_readings_age() {
        assert_eq!(
            [0, 40, 60, 1200, 3600, 3900, 86_400, 86_400 + 3 * 3600 + 120]
                .map(age)
                .to_vec(),
            vec!["0s", "40s", "1m", "20m", "1h", "1h 5m", "1d", "1d 3h"]
        );
    }

    #[test]
    fn a_window_past_its_reset_in_the_persons_form() {
        // The conformance suite's work-1, its seven_day window read 91%
        // and reset an hour ago, in the person's form: reset at its time
        // with no reading since, not its old use, beside its five_hour
        // window as the reading gives it.
        use flume_conformance::engine::account_pools::{a_window_reset_since_its_reading, READER};
        let (world, _, now) = a_window_reset_since_its_reading().unwrap();
        let host = match world.engine().status(None) {
            Answer::Status { host, .. } => host,
            other => panic!("status answered {other:?}"),
        };
        let pool = host.pools.iter().find(|pool| pool.name == "work").unwrap();
        let lines = pool_lines(pool);
        let at = lines
            .iter()
            .position(|line| line.starts_with("    work-1 "))
            .unwrap();
        assert_eq!(lines[at + 1], "      holding fix--one code");
        assert_eq!(
            lines[at + 2],
            format!(
                "      five_hour 42% (resets {}) · seven_day reset at {}, no reading since · stale, taken at {} from {READER}, 3h ago",
                now + 3600,
                now - 3600,
                now - 3 * 3600
            )
        );
        assert!(
            !lines.iter().any(|line| line.contains("past its threshold")),
            "{lines:#?}"
        );
    }

    #[test]
    fn a_held_seat_and_a_spent_one_in_the_persons_form() {
        // The conformance suite's work-1, past its threshold of 90 by a
        // reading twenty minutes old, and work-2, spent until Monday: each
        // reading's age, and each held until Monday; an hour on, the same,
        // with no start due before Monday.
        use flume_conformance::engine::account_pools::{a_held_seat_and_a_spent_one, READER};
        let (world, now, monday) = a_held_seat_and_a_spent_one().unwrap();
        let taken = now - 20 * 60;
        let lines = || {
            let host = match world.engine().status(None) {
                Answer::Status { host, .. } => host,
                other => panic!("status answered {other:?}"),
            };
            pool_lines(host.pools.iter().find(|pool| pool.name == "work").unwrap())
        };
        let held = |old: &str| {
            vec![
                "  pool work, fill-first, threshold 90%:".to_string(),
                "    work-1 (agent): 0 agents running, no bound of its own".to_string(),
                format!(
                    "      seven_day 91% (resets {monday}) · stale, taken at {taken} from {READER}, {old} ago"
                ),
                format!("      past its threshold in seven_day until {monday}"),
                format!(
                    "    work-2 (agent): 0 agents running, no bound of its own, spent until {monday}"
                ),
                "      no reading: no session flume started has reported its windows".to_string(),
            ]
        };
        assert_eq!(lines(), held("20m"));
        world.host.advance(3600);
        assert_eq!(lines(), held("1h 20m"), "an hour on");
    }

    #[test]
    fn a_spent_seat_the_host_reads_in_the_persons_form() {
        // The conformance suite's work-1, spent until Monday, which the
        // host's reading gives at 100% until Monday: spent until Monday,
        // its reading from the host's, past its threshold until Monday.
        use flume_conformance::engine::account_pools::a_spent_seat_the_host_reads;
        let (world, now, monday) = a_spent_seat_the_host_reads(10_000).unwrap();
        let host = match world.engine().status(None) {
            Answer::Status { host, .. } => host,
            other => panic!("status answered {other:?}"),
        };
        let lines = pool_lines(host.pools.iter().find(|pool| pool.name == "work").unwrap());
        assert_eq!(
            lines[1..4].to_vec(),
            vec![
                format!(
                    "    work-1 (agent): 0 agents running, no bound of its own, spent until {monday}"
                ),
                format!(
                    "      7-day 100% (resets {monday}) · taken at {now} from the host's reading, 0s ago"
                ),
                format!("      past its threshold in 7-day until {monday}"),
            ]
        );
    }

    #[test]
    fn a_move_off_an_account_past_its_threshold() {
        let moved = MoveStatus::of(&AccountMove {
            on: MoveOn::Stage {
                stage: "code".into(),
            },
            from: "work-1".into(),
            to: "work-2".into(),
            why: MoveWhy::Threshold,
            at: 54_000,
            carried: None,
            window: Some("5-hour".into()),
            until: Some(61_200),
        });
        assert_eq!(
            moved.words(),
            "code moved from work-1 to work-2 at 54000, work-1 past its threshold in 5-hour until 61200, its agents after starting without work-1's cache"
        );
        assert_eq!(
            serde_json::to_value(&moved).unwrap(),
            json!({"on": "stage", "stage": "code", "from": "work-1", "to": "work-2", "why": "threshold", "at": 54000, "window": "5-hour", "until": 61200, "cache": "lost"})
        );
    }

    #[test]
    fn a_pool_waited_on_until_an_account_is_back() {
        assert_eq!(
            RoomWanted::Pool {
                pool: "work".into(),
                until: Some(61_200),
            }
            .words(),
            "an account, none of the pool work usable, the soonest free at 61200"
        );
    }

    #[test]
    fn a_refusal_and_an_empty_host() {
        assert_eq!(person(&Answer::refused("no")), "refused: no");
        let status = Answer::Status {
            places: vec![],
            host: HostStatus::default(),
            repositories: vec![],
        };
        assert_eq!(
            person(&status),
            "no place stands on this host\nhost: 0 agents running, no bound\n  no caller keeps watch: the places where something is pending settle at each command of flume's that acts"
        );
    }

    #[test]
    fn copies_are_printed_with_their_age() {
        let copy = |remote: &str, began: Option<&str>, age, refused: Option<&str>| CopyStatus {
            remote: remote.into(),
            began: began.map(str::to_string),
            ended: None,
            refused: refused.map(str::to_string),
            age,
        };
        let copies = CopiesStatus::Read(vec![
            copy("origin", Some("2026-12-12T10:00:00Z"), Some(185), None),
            copy("mirror", None, None, Some("could not read from the remote")),
        ]);
        assert_eq!(
            copies_lines(Some(&copies), "  "),
            vec![
                "  copy of origin: fetched 3m ago, at 2026-12-12T10:00:00Z",
                "  copy of mirror: never fetched; refused since: could not read from the remote",
            ]
        );
        assert_eq!(
            copies_lines(Some(&CopiesStatus::CouldNotRead("down".into())), "    "),
            vec!["    copies: could not be read: down"]
        );
        assert!(copies_lines(None, "  ").is_empty());
    }

    /// place-status' "Printed for a person".
    #[test]
    fn a_part_last_read_is_printed_with_its_age() {
        let last_read = Some(LastReadStatus {
            at: 1_000,
            age: 60,
            words: "its host did not answer in 10s".into(),
        });
        let line = "the merge queue's part is as last read 60s ago: its host did not answer in 10s";
        let copies = Some(CopiesStatus::Read(vec![CopyStatus {
            remote: "origin".into(),
            began: None,
            ended: None,
            refused: None,
            age: None,
        }]));
        let place = PlaceStatus {
            copies: copies.clone(),
            last_read: last_read.clone(),
            checkouts: vec![flume_core::CheckoutStatus {
                repository: "/code/one".into(),
                address: None,
                folder: "one".into(),
                base: "main".into(),
                revision: flume_seams::Revision::new("c1"),
                moved_at: None,
                base_from: None,
                unmoved: None,
                copies,
                last_read: last_read.clone(),
                read: PlaceRead::Live {
                    branch: "(detached)".into(),
                    head: flume_seams::Revision::new("c1"),
                    holds: flume_seams::Holds::default(),
                },
            }],
            ..a_place()
        };
        let lines = place_lines(&place);
        let after = |line: &str| {
            let at = lines
                .iter()
                .position(|printed| printed == line)
                .unwrap_or_else(|| panic!("no line {line:?} in {lines:#?}"));
            lines[at + 1].clone()
        };
        assert_eq!(
            after("  copy of origin: never fetched"),
            format!("  {line}")
        );
        assert_eq!(
            after("    copy of origin: never fetched"),
            format!("    {line}")
        );
        assert_eq!(last_read_line(None, "  "), None, "read for the ask");
    }

    /// place-status' "The time printed for a person".
    #[test]
    fn a_finished_places_status_says_when_it_was_read() {
        use chrono::TimeZone;
        let zone = chrono::FixedOffset::west_opt(5 * 3600).expect("a zone");
        let time = |hour, minute| {
            let at = zone.with_ymd_and_hms(2026, 12, 30, hour, minute, 0);
            at.single().expect("a time")
        };
        let (now, read) = (time(15, 58), time(14, 10));
        let at = Seconds::try_from(read.timestamp()).expect("past 1970");
        assert_eq!(read_at_line(at, &now), "  as read at 2:10 PM");
        let yesterday = read_at_line(at - 24 * 3600, &now);
        assert_eq!(yesterday, "  as read at 2:10 PM on 2026-12-29");

        let says = |read_at| {
            let place = PlaceStatus {
                read_at,
                ..a_place()
            };
            let lines = place_lines(&place);
            lines.iter().any(|line| line.starts_with("  as read at "))
        };
        assert!(says(Some(at)));
        assert!(!says(None), "a place whose work goes on");
    }

    #[test]
    fn a_repositorys_binding_its_merge_queue_and_its_kinds() {
        let lines = repository_lines(&RepositoryStatus {
            repository: "/r".into(),
            binding: BindingHeld::Read {
                branch: "main".into(),
                revision: Revision::new("abc123"),
                from: HeldFrom::Origin,
                declaration: None,
                binding: Binding::default(),
            },
            merge_queue: MergeQueueBound {
                profile: None,
                ready: false,
                words: Some("main (abc123) holds no .config/flume.toml".into()),
            },
            kinds: vec![
                KindLands {
                    kind: "flume/fix@1".into(),
                    lands: Some(true),
                    refused: Some("the kind flume/fix@1 lands".into()),
                },
                KindLands {
                    kind: "repo/spike@1".into(),
                    lands: Some(false),
                    refused: None,
                },
            ],
            context: vec![
                ContextSourceStatus {
                    name: "boom".into(),
                    run: vec!["boom".into(), "rules".into()],
                    program: Some("/opt/bin/boom".into()),
                    file: None,
                    from: Layer::Repository,
                    set_in: Some(".config/flume.toml".into()),
                    over: Some("/etc/flume/config.toml".into()),
                },
                ContextSourceStatus {
                    name: "claims".into(),
                    run: vec!["claims".into(), "print".into()],
                    program: None,
                    file: None,
                    from: Layer::Host,
                    set_in: Some("/etc/flume/config.local.toml".into()),
                    over: None,
                },
                ContextSourceStatus {
                    name: "goals".into(),
                    run: vec![],
                    program: None,
                    file: Some("GOALS.md".into()),
                    from: Layer::Repository,
                    set_in: Some(".config/flume.toml".into()),
                    over: None,
                },
            ],
            context_unread: None,
            copies: None,
            last_read: None,
        });
        assert_eq!(
            lines,
            vec![
                "repository /r",
                "  binding: read at main (abc123, origin as last fetched) from no declaration",
                "    place: none",
                "    change: none",
                "    merge_queue: none",
                "  merge queue: not ready: main (abc123) holds no .config/flume.toml",
                "  context boom: boom rules, running /opt/bin/boom; set in .config/flume.toml, over the one set in /etc/flume/config.toml",
                "  context claims: claims print, and no program claims is found in the login environment; set in /etc/flume/config.local.toml",
                "  context goals: the file GOALS.md; set in .config/flume.toml",
                "  kinds:",
                "    flume/fix@1 lands; refused: the kind flume/fix@1 lands",
                "    repo/spike@1 does not land",
            ]
        );
    }

    /// The standing agent `agent` in the session `madswan`, its name from
    /// `from`, sought in the stream `madswan`, and what was found of it.
    fn standing(agent: &str, from: SessionFrom, found: StandingFound) -> StandingStatus {
        StandingStatus {
            agent: agent.into(),
            stream: "madswan".into(),
            session: SessionHeld {
                name: Some("madswan".into()),
                from,
            },
            terminal: Some("fake".into()),
            found,
        }
    }

    /// `count` ends pending, of the fixes `one`, `two` and so on.
    fn pending(count: usize) -> Vec<PendingEnd> {
        ["one", "two", "three"][..count]
            .iter()
            .map(|name| PendingEnd {
                place: PlaceId(format!("/places/fix--{name}")),
                key: "stage/code/1/delivered".parse().unwrap(),
                what: "code delivered".into(),
            })
            .collect()
    }

    /// The host's lines for the one address `address`, held by `standing`
    /// with `count` ends pending, the host's first line and its watch's
    /// left out.
    fn standing_lines(address: &str, standing: StandingStatus, count: usize) -> Vec<String> {
        let lines = host_lines(&HostStatus {
            addresses: vec![AddressStatus {
                address: address.into(),
                role: None,
                run: None,
                pending: pending(count),
                unwoken: None,
                standing: Some(standing),
                carried: None,
                wakes_nothing: None,
                messages: vec![],
                reporting: vec![],
                stalled: None,
                standing_role: None,
            }],
            ..HostStatus::default()
        });
        lines[1..lines.len() - 1].to_vec()
    }

    #[test]
    fn a_standing_address_found_waiting() {
        // A standing address: the agent, its session with where it came
        // from, what was found and how many ends wait, each beneath.
        assert_eq!(
            standing_lines(
                "madswan/planner",
                standing(
                    "madswan-planner",
                    SessionFrom::Role,
                    StandingFound::One {
                        at: "fake:1@w".into(),
                        state: AgentState::Waiting,
                    },
                ),
                3,
            ),
            [
                "  madswan/planner: the standing agent madswan-planner in the session madswan (the entry's), found waiting; 3 ends pending",
                "    /places/fix--one: code delivered",
                "    /places/fix--two: code delivered",
                "    /places/fix--three: code delivered",
            ]
        );
    }

    #[test]
    fn a_standing_address_with_none_of_its_name() {
        // The session the stream's name gives it.
        assert_eq!(
            standing_lines(
                "madswan/ops",
                standing("madswan-ops", SessionFrom::StreamName, StandingFound::None),
                1,
            ),
            [
                "  madswan/ops: the standing agent madswan-ops in the session madswan (the stream madswan's name), none of that name there; 1 end pending",
                "    /places/fix--one: code delivered",
            ]
        );
    }

    #[test]
    fn a_standing_address_with_two_of_its_name() {
        // Two of one name take no notice.
        assert_eq!(
            standing_lines(
                "madswan/planner",
                standing(
                    "madswan-planner",
                    SessionFrom::Stream,
                    StandingFound::Several { count: 2 },
                ),
                1,
            )[0],
            "  madswan/planner: the standing agent madswan-planner in the session madswan (the stream madswan's), 2 of that name there, so none takes a notice; 1 end pending"
        );
    }

    #[test]
    fn a_standing_address_not_read() {
        // Why the terminal could not read, in its words, and the terminal's
        // own session where the default stream names none.
        let mut gone = standing(
            "w-planner",
            SessionFrom::Own,
            StandingFound::Unread {
                reason: "the host declares no stream gone".into(),
            },
        );
        gone.session.name = None;
        gone.stream = "gone".into();
        gone.terminal = None;
        assert_eq!(
            standing_lines("w/planner", gone, 2)[0],
            "  w/planner: the standing agent w-planner in the terminal's own session (the stream gone's), not read: the host declares no stream gone; 2 ends pending"
        );
    }

    #[test]
    fn a_standing_address_with_nothing_pending() {
        // A standing address with nothing pending: the entry read and the
        // agent found, with no end beneath.
        assert_eq!(
            standing_lines(
                "madswan/planner",
                standing(
                    "madswan-planner",
                    SessionFrom::Role,
                    StandingFound::One {
                        at: "fake:1@w".into(),
                        state: AgentState::Working,
                    },
                ),
                0,
            ),
            ["  madswan/planner: the standing agent madswan-planner in the session madswan (the entry's), found working; nothing pending"]
        );
    }

    #[test]
    fn a_wake_of_a_standing_address_is_held() {
        // A wake of a standing address launches nothing: the agent, its
        // session, what was found, and each end pending beneath.
        let answer = Answer::Held {
            address: "madswan/planner".into(),
            standing: standing(
                "madswan-planner",
                SessionFrom::Role,
                StandingFound::One {
                    at: "fake:1@w".into(),
                    state: AgentState::Asking,
                },
            ),
            pending: pending(2),
        };
        assert_eq!(
            person(&answer),
            "madswan/planner is held by the standing agent madswan-planner in the session madswan (the entry's), found asking, so nothing was launched; 2 ends pending\n  /places/fix--one: code delivered\n  /places/fix--two: code delivered"
        );
    }

    #[test]
    fn a_host_under_a_watch() {
        // A watched host: a caller's bound and when its newest settle
        // began, the places where something is pending settling
        // (a-settle-reads-only-the-places-where-something-is-pending).
        let host = HostStatus {
            watch: HostWatch::Bound { seconds: 120 },
            watch_settled: Some(47_400),
            watch_ended: Some(47_460),
            ..HostStatus::default()
        };
        assert_eq!(
            host_lines(&host)[1],
            "  a caller keeps watch: the places where something is pending settle every 2m, last at 47400"
        );
    }

    #[test]
    fn a_host_whose_watch_lapsed() {
        // An unwatched host: since when no caller keeps watch, the watch's
        // lapse twice its bound after its settle ended, the places where
        // something is pending settling at each command that acts.
        let host = HostStatus {
            watch_settled: Some(47_400),
            watch_ended: Some(47_460),
            watch_lapsed: Some(47_700),
            ..HostStatus::default()
        };
        assert_eq!(
            host_lines(&host)[1],
            "  no caller keeps watch since 47700: the places where something is pending settle at each command of flume's that acts"
        );
    }

    #[test]
    fn a_duration_in_its_largest_whole_unit() {
        assert_eq!(duration(120), "2m");
        assert_eq!(duration(90), "90s");
        assert_eq!(duration(3600), "1h");
        assert_eq!(duration(30), "30s");
    }

    #[test]
    fn a_missing_key_under_the_watch() {
        // What the terminal lacks, under the line naming the watch.
        let key = "the terminal's /t/config.toml binds no key to flume's places".to_string();
        let host = HostStatus {
            watch: HostWatch::Bound { seconds: 30 },
            watch_settled: Some(100),
            terminal_setup: vec![key.clone()],
            ..HostStatus::default()
        };
        let lines = host_lines(&host);
        assert_eq!(
            lines[lines.len() - 2..],
            [
                "  a caller keeps watch: the places where something is pending settle every 30s, last at 100".to_string(),
                format!("    {key}"),
            ]
        );
    }

    fn a_line(name: &str, short: &str) -> PlaceLine {
        PlaceLine {
            name: name.into(),
            kind: "fix@1".into(),
            stage: Some("code".into()),
            run: Some(1),
            tasks: None,
            state: "working".into(),
            full: format!("{name} · fix@1 · {short}"),
            short: short.into(),
            notes: None,
        }
    }

    #[test]
    fn a_line_each() {
        // Each line's full form on a line of its own.
        let lines = Answer::Lines {
            lines: vec![
                a_line("fix--one", "code · run 1 · working"),
                a_line("fix--two", "code · run 2 · stuck"),
            ],
        };
        assert_eq!(
            person(&lines),
            "fix--one · fix@1 · code · run 1 · working\nfix--two · fix@1 · code · run 2 · stuck"
        );
    }

    /// place-status's "The commit sent and the commit landed".
    #[test]
    fn a_submissions_lines_name_the_commit_sent_and_the_one_landed() {
        use flume_core::SubmissionStatus;
        use flume_seams::{Over, Submission};
        let said = |state: SubmissionState, sent: Option<&str>, phase: Phase, head: &str| {
            let place = PlaceStatus {
                phase,
                head: Some(Revision::new(head)),
                submission: Some(SubmissionStatus {
                    read: SubmissionRead::Found {
                        submission: Submission {
                            id: "7".into(),
                            branch: "fix/one".into(),
                            target: "main".into(),
                            state,
                            request: None,
                            head: sent.map(Revision::new),
                            priority: None,
                            branch_hold: None,
                        },
                    },
                    request: None,
                    submits: 1,
                    submitting: false,
                    send_backs: 0,
                    verdict: None,
                    waiting: None,
                    unanswered: None,
                    again_at: None,
                }),
                ..a_place()
            };
            let lines = place_lines(&place);
            let at = lines.iter().position(|line| line.contains("submission: "));
            let after = lines.into_iter().skip(at.map_or(0, |at| at + 1));
            after
                .take_while(|line| line.starts_with("    "))
                .collect::<Vec<_>>()
        };
        let landed = || SubmissionState::Landed {
            commit: Revision::new("m9"),
        };
        let over = Phase::Over {
            over: Over::Landed {
                commit: Revision::new("m9"),
            },
            kept: None,
        };
        assert_eq!(
            said(SubmissionState::Waiting, Some("c1"), Phase::Live, "c1"),
            vec!["    sent at c1"]
        );
        assert_eq!(
            said(landed(), Some("c1"), over, "c1"),
            vec!["    sent at c1, landed as m9"]
        );
        assert_eq!(
            said(landed(), Some("c1"), Phase::Live, "c2"),
            vec![
                "    sent at c1, landed as m9",
                "    the branch stands at c2, which has not landed: it is sent once its stages are over",
            ]
        );
        assert_eq!(
            said(landed(), Some("c1"), Phase::Live, "c1"),
            vec![
                "    sent at c1, landed as m9",
                "    the work goes on: what is committed past that is sent once its stages are over",
            ]
        );
        assert!(said(landed(), None, Phase::Live, "c2").is_empty());
    }

    /// place-status's "The person's form".
    #[test]
    fn a_submissions_line_names_the_hold_it_waits_on() {
        use flume_core::SubmissionStatus;
        use flume_seams::{BranchHold, Submission, SubmissionState};
        let place = |branch_hold| PlaceStatus {
            submission: Some(SubmissionStatus {
                read: SubmissionRead::Found {
                    submission: Submission {
                        id: "7".into(),
                        branch: "fix/one".into(),
                        target: "main".into(),
                        state: SubmissionState::Waiting,
                        request: None,
                        head: None,
                        priority: None,
                        branch_hold,
                    },
                },
                request: None,
                submits: 1,
                submitting: false,
                send_backs: 0,
                verdict: None,
                waiting: None,
                unanswered: None,
                again_at: None,
            }),
            ..a_place()
        };
        let held = |place: &PlaceStatus| -> Vec<String> {
            place_lines(place)
                .into_iter()
                .filter(|line| line.contains("is held"))
                .collect()
        };
        assert_eq!(
            held(&place(Some(BranchHold {
                check: "root:format".into(),
                file: "src/lib.rs".into(),
                since: 1793288141,
            }))),
            vec!["    main is held since 1793288141: the check root:format read src/lib.rs, and the tested files do not hold it as the check read it"]
        );
        assert_eq!(held(&place(None)), Vec::<String>::new());

        // Submits that got no answer, and when flume asks again.
        let mut place = place(None);
        if let Some(submission) = &mut place.submission {
            submission.unanswered = Some(flume_seams::SubmitUnanswered {
                times: 2,
                at: 1793288141,
                words: "the push got no answer".into(),
            });
            submission.again_at = Some(1793288441);
        }
        let line =
            "    no answer to 2 submits: the push got no answer; flume asks again at 1793288441";
        assert!(place_lines(&place).contains(&line.to_string()));
    }

    /// A live place of a fix kind, its current stage code, and nothing
    /// else to say.
    /// place-status's "The person's form": both sources named, the words of
    /// the claims store said to be without signals, and a named intent with
    /// no words said so.
    #[test]
    fn a_places_goals_and_intent_lines() {
        let text = |from: TextFrom, version: Option<&str>| flume_core::TextStatus {
            from,
            digest: "0".repeat(64),
            version: version.map(str::to_string),
        };
        let mut place = a_place();
        assert_eq!(given_lines(&place), ["  no words of its intent"]);
        place.goals = Some(text(TextFrom::Repository, None));
        place.intent_brief = Some(text(TextFrom::Launch, None));
        assert_eq!(
            given_lines(&place),
            [
                "  goals from the repository",
                "  words of its intent from the launch"
            ]
        );
        assert!(place_lines(&place).contains(&"  goals from the repository".to_string()));
        place.intent_brief = Some(text(TextFrom::Claims, Some("93d0eae827c6")));
        assert_eq!(
            given_lines(&place)[1],
            "  words of its intent from the claims store at 93d0eae827c6, without the intent's signals, which it does not hold"
        );
        place.goals = None;
        place.intent_brief = None;
        place.intent = IntentKey::Base {
            repository: "/r".into(),
            base: "main".into(),
            digest: "d".into(),
        };
        assert!(given_lines(&place).is_empty());
    }

    fn a_place() -> PlaceStatus {
        PlaceStatus {
            place: PlaceId::new("/d/places/1/fix--one"),
            store_id: Some("0af7651916cd43dd8448eb211c80319c".into()),
            drive: "local".into(),
            repository: "/r".into(),
            address: None,
            agent_address: None,
            messages: vec![],
            claims_origin: None,
            elaboration: None,
            launch_id: None,
            kind: "fix".into(),
            version: 1,
            identity: None,
            declared: Declared::Flume,
            kind_from: None,
            name: "one".into(),
            title: None,
            subject: Some("fix: one".into()),
            branch: "fix/one".into(),
            base: "main".into(),
            base_from: None,
            mark: None,
            brief: None,
            goals: None,
            intent_brief: None,
            params: None,
            rules: vec![],
            context_left_out: vec![],
            context_sources: vec![],
            lands: true,
            phase: Phase::Live,
            readiness: Readiness::default(),
            not_set_up: None,
            stages: vec![],
            current: Some("code".into()),
            agent: None,
            head: None,
            delivered: None,
            tasks: None,
            submission: None,
            refused_acts: vec![],
            cannot_read: vec![],
            failures: vec![],
            recipients: vec![],
            recipients_from: None,
            waiting_on: None,
            stalled: false,
            answer_take: None,
            waits_on_session: None,
            merge_queue_unreached_since: None,
            priority: 0,
            priority_from: PriorityHeld::default(),
            stream: StreamHeld {
                name: "default".into(),
                from: StreamFrom::Default,
                selector: None,
                control: None,
            },
            label: None,
            intent: IntentKey::Launch {
                name: "i".into(),
                digest: "d".into(),
            },
            moves: vec![],
            unsettled: vec![],
            uncarried: vec![],
            amendments: vec![],
            amendments_held: vec![],
            ends: vec![],
            role: None,
            clues: None,
            line: a_line("fix--one", "code · run 1 · working"),
            waits_on: None,
            worktree: None,
            on_branch: None,
            fix_kind: None,
            fix_limit: None,
            forecast: None,
            fixes: vec![],
            fix_of: None,
            notes_of: None,
            statechart: None,
            agents: vec![],
            checkouts: vec![],
            take: None,
            copies: None,
            last_read: None,
            read_at: None,
            contested: None,
        }
    }

    /// persona at its test stage: build passed, test's two sessions, one
    /// delivered and one working, each with its agent.
    fn persona_place() -> PlaceStatus {
        let session = |n: u32, state| StageStatus {
            name: format!("stages.test#1/{n}"),
            state,
            starts: 1,
            end: None,
            refused_part: None,
            refused_setting: None,
            conversation: false,
            group: None,
            answers: vec![],
            hibernates: false,
            hibernate_after: None,
            hibernated: None,
            resumes: vec![],
            round: None,
            waits: None,
        };
        let agent = |n: u32| AgentStatus {
            identity: format!("flume:r:persona--a:stages.test#1/{n}:1"),
            stage: format!("stages.test#1/{n}"),
            ..in_mode(
                "edits",
                Layer::Kind,
                ModeStatus {
                    passed: "edit-files".into(),
                    entry: None,
                    read_back: true,
                },
            )
        };
        PlaceStatus {
            kind: "persona".into(),
            stages: vec![
                session(1, StageState::Delivered),
                session(2, StageState::Begun),
            ],
            agent: Some(agent(2)),
            agents: vec![agent(2)],
            statechart: Some(ChartStatus {
                regions: vec![
                    RegionStatus {
                        region: "stages".into(),
                        state: "test".into(),
                        since: Some(100),
                        is_final: false,
                    },
                    RegionStatus {
                        region: "stages.test.run".into(),
                        state: "working".into(),
                        since: Some(100),
                        is_final: false,
                    },
                ],
                counters: BTreeMap::new(),
                over: false,
                decisions: vec![],
                answers: vec![],
                stages: vec![ChartStageStatus {
                    stage: "stages.test".into(),
                    entry: 1,
                    join: Join::All,
                    send_backs: 0,
                    sessions: vec!["stages.test#1/1".into(), "stages.test#1/2".into()],
                }],
            }),
            ..a_place()
        }
    }

    #[test]
    fn a_statechart_place() {
        // A statechart place's run after its stages' lines' head: each live
        // region with its state and since when, each stage with its entry,
        // join, send-backs and sessions; each session a stage; and each live
        // session's agent once.
        let lines = place_lines(&persona_place());
        let at = |line: &str| lines.iter().position(|given| given == line);
        assert!(at("  statechart: running").is_some(), "{lines:#?}");
        assert!(
            at("    region stages at test since 100").is_some(),
            "{lines:#?}"
        );
        assert!(
            at("    region stages.test.run at working since 100").is_some(),
            "{lines:#?}"
        );
        assert!(
            at("    stage stages.test: entry 1, joined by all, sent back 0 times: stages.test#1/1, stages.test#1/2")
                .is_some(),
            "{lines:#?}"
        );
        assert_eq!(
            lines
                .iter()
                .filter(|line| line.starts_with("  agent flume:r:persona--a:"))
                .count(),
            1,
            "{lines:#?}"
        );
        assert!(
            at("  stage stages.test#1/1: delivered, started 1 times").is_some(),
            "{lines:#?}"
        );
    }

    /// command-stages' "In the person's form".
    #[test]
    fn an_exit_that_its_kind_took_reads_as_no_failure() {
        let mut place = persona_place();
        let stage = &mut place.stages[0];
        stage.state = StageState::Exited;
        stage.end = Some(StageEnd {
            ran: Some(Ran {
                exit: Some(4),
                output: "/f/output.log".into(),
                went_to: Some("passed".into()),
            }),
            ..StageEnd::default()
        });
        let lines = place_lines(&place);
        assert!(
            lines.contains(
                &"  stage stages.test#1/1: exited with 4, went to passed, started 1 times".into()
            ),
            "{lines:#?}"
        );
        assert!(!lines.join("\n").contains("failed"), "{lines:#?}");
    }

    #[test]
    fn a_statechart_places_decision() {
        // A decision standing with its kind, its answers and what it shows;
        // the answers given, applied or not; and the wait naming the region
        // and `flume answer`'s move.
        let mut place = persona_place();
        if let Some(chart) = place.statechart.as_mut() {
            chart.regions[0].state = "stopped".into();
            chart.regions.truncate(1);
            chart.decisions = vec![DecisionHeld {
                region: "stages".into(),
                state: "stopped".into(),
                kind: "stalled".into(),
                answers: vec!["retry".into(), "drop".into()],
                shows: vec!["the persona that failed".into()],
                since: Some(200),
            }];
            chart.answers = vec![AnswerStatus {
                given: AnswerGiven {
                    id: "stages#1".into(),
                    region: "stages".into(),
                    answer: "retry".into(),
                    by: "ops".into(),
                    at: 150,
                },
                applied: true,
            }];
        }
        place.waiting_on = Some(WaitingOn {
            act: Act::Decide,
            stage: Some("stages".into()),
            why: Waits::Decision,
            since: Some(200),
            words: Some("stalled: retry, drop".into()),
            open_until: None,
            closed: None,
            cut_off_by: None,
        });
        let lines = place_lines(&place);
        for line in [
            "    decision at stages (stalled), answered by flume answer: retry, drop; shows the persona that failed",
            "    answer stages#1: retry by ops at 150, applied",
            "  waits on its caller to answer the decision at stages (decision) since 200: stalled: retry, drop",
        ] {
            assert!(lines.iter().any(|given| given == line), "{line} is not in {lines:#?}");
        }
    }

    /// A process that runs a lost talk's session, as live read it.
    fn by_hand() -> LiveProcess {
        LiveProcess {
            pid: 4242,
            started: 9000,
        }
    }

    #[test]
    fn a_lost_conversation_carried_and_one_started_afresh() {
        // A lost start's conversation carried says it was lost; one that
        // could not be carried says so with why, naming no path.
        let lost = |carried, why: Option<&str>| Conversation {
            from: 1,
            cause: flume_seams::CarryCause::Lost,
            carried,
            why: why.map(str::to_string),
        };
        assert_eq!(
            conversation_line(&lost(true, None)),
            "    carries the conversation of start 1, lost"
        );
        assert_eq!(
            conversation_line(&lost(false, Some("its conversation's transcript, in the stopped account's configuration home (`CLAUDE_CONFIG_DIR`), cannot be read"))),
            "    starts afresh after start 1, lost: its conversation's transcript, in the stopped account's configuration home (`CLAUDE_CONFIG_DIR`), cannot be read"
        );
    }

    #[test]
    fn an_account_from_its_conversation() {
        // The account a lost conversation's start ran under, taken first,
        // as its conversation's.
        let agent = AgentStatus {
            account: Some(AccountHeld {
                pool: "ops".into(),
                name: "work-1".into(),
                from: AccountFrom::Conversation,
                pool_from: None,
            }),
            mode: None,
            settings: AgentSettings::default(),
            ..in_mode(
                "edits",
                Layer::Kind,
                ModeStatus {
                    passed: "edit-files".into(),
                    entry: None,
                    read_back: true,
                },
            )
        };
        assert_eq!(
            agent_line(&agent),
            "  agent flume:r:fix--one:code:1 (agent) on the account work-1 of ops (its conversation's): working"
        );
    }

    #[test]
    fn a_stage_waiting_on_its_session() {
        // The stage waits for its conversation to end, since when, with
        // each process by its id and start, or what flume could not read.
        let place = PlaceStatus {
            waits_on_session: Some(SessionWait {
                stage: "talk".into(),
                processes: vec![
                    by_hand(),
                    LiveProcess {
                        pid: 4343,
                        started: 9100,
                    },
                ],
                unread: None,
                since: Some(54_000),
            }),
            ..a_place()
        };
        assert!(
            place_lines(&place).contains(
                &"  talk waits for its conversation to end since 54000: process 4242, started 9000; process 4343, started 9100".to_string()
            ),
            "{:#?}",
            place_lines(&place)
        );
        let unread = PlaceStatus {
            waits_on_session: Some(SessionWait {
                stage: "talk".into(),
                processes: vec![],
                unread: Some("the host's processes cannot be listed".into()),
                since: None,
            }),
            ..a_place()
        };
        assert!(place_lines(&unread).contains(
            &"  talk waits for its conversation to end: flume cannot read whether a process runs it: the host's processes cannot be listed".to_string()
        ));
    }

    #[test]
    fn a_place_says_since_when_its_merge_queue_cannot_be_reached() {
        let says = |lines: Vec<String>| {
            let mut lines = lines.into_iter();
            lines.find(|line| line.contains("cannot be reached"))
        };
        let away = PlaceStatus {
            merge_queue_unreached_since: Some(54_000),
            ..a_place()
        };
        let line = "  waits on the merge queue, which cannot be reached since 54000";
        assert_eq!(says(place_lines(&away)).as_deref(), Some(line));
        assert_eq!(says(place_lines(&a_place())), None);
    }

    #[test]
    fn an_agent_left_in_its_pane_and_the_end_that_says_so() {
        // The agent the terminal brought back in a lost talk's pane, left
        // there, on a line of its own beneath it; the lost end in the
        // notice's words, in status and in the inbox
        // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
        let end = EndStatus {
            end: EndHeld {
                of: EndOf::Stage {
                    stage: "talk".into(),
                    start: 1,
                    state: StageState::Lost,
                    quiet_from: None,
                    answered: 0,
                    end: Box::new(StageEnd {
                        left_in_pane: true,
                        ..StageEnd::default()
                    }),
                },
                read_at: 54_000,
                delivery_recorded: false,
                answer: None,
                claim: None,
            },
            key: "stage/talk/1/lost".parse().unwrap(),
            pending_for: vec!["ops".into()],
            open_until: None,
            confirmed: vec![],
            drive: None,
            deliveries: vec![],
            delivery: None,
            expires_at: None,
            owed: vec![],
            own: vec![],
            number: None,
        };
        let place = PlaceStatus {
            agent: Some(AgentStatus {
                left_in_pane: true,
                ..in_mode(
                    "edits",
                    Layer::Kind,
                    ModeStatus {
                        passed: "edit-files".into(),
                        entry: None,
                        read_back: true,
                    },
                )
            }),
            ends: vec![end.clone()],
            ..a_place()
        };
        let lines = place_lines(&place);
        assert!(
            lines.contains(&"    brought back by the terminal in its start's pane after its stage was lost, and left there: flume sends it nothing, and only its caller's stop, drop or done ends it".to_string()),
            "{lines:#?}"
        );
        assert!(lines.contains(
            &"  ended stage/talk/1/lost: talk lost, and flume left the agent the terminal brought back in its pane; pending for ops".to_string()
        ));
        let inbox = Answer::Inbox {
            recipient: "ops".into(),
            ends: vec![flume_core::Collected {
                place: PlaceId::new("/d/places/1/research--one"),
                kind: "research".into(),
                name: "one".into(),
                end,
                confirmed: false,
                expired: false,
            }],
            waiting: vec![],
            messages: vec![],
            left_owed: vec![],
            not_handed: vec![],
            cannot_read: vec![],
        };
        assert_eq!(
            person(&inbox),
            "research--one talk lost, and flume left the agent the terminal brought back in its pane [stage/talk/1/lost]; read: flume status /d/places/1/research--one"
        );
    }

    /// A place waiting on a retry of code for its answer since 1000, the
    /// question asked, its agent kept open until `open_until` or let go
    /// as `closed` records.
    fn asking(open_until: Option<u64>, closed: Option<SessionClosed>) -> PlaceStatus {
        PlaceStatus {
            waiting_on: Some(WaitingOn {
                act: Act::Retry,
                stage: Some("code".into()),
                why: Waits::Answer,
                since: Some(1000),
                words: Some("Which file holds the log?".into()),
                open_until,
                closed,
                cut_off_by: None,
            }),
            ..a_place()
        }
    }

    /// The lines of `place` from its move's on.
    fn from_the_move(place: &PlaceStatus) -> Vec<String> {
        let lines = place_lines(place);
        let at = lines
            .iter()
            .position(|line| line.starts_with("  waits on its caller"))
            .expect("the move's line");
        lines[at..].iter().take(2).cloned().collect()
    }

    const ASKS: &str =
        "  waits on its caller to retry code (answer) since 1000: Which file holds the log?";

    #[test]
    fn an_agent_kept_open() {
        // The move's line, then until when its agent is kept open for the
        // answer and how to give it
        // (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
        assert_eq!(
            from_the_move(&asking(Some(4600), None)),
            vec![
                ASKS.to_string(),
                "    its agent kept open for the answer until 4600: retry with --words, or message it"
                    .to_string(),
            ]
        );
    }

    #[test]
    fn an_agent_let_go_and_ended() {
        // Let go by its time, ended in the same settle.
        let closed = SessionClosed {
            at: 4600,
            by: ClosedBy::Time,
            ended_at: Some(4600),
            left_in_pane: false,
        };
        assert_eq!(
            from_the_move(&asking(None, Some(closed))),
            vec![
                ASKS.to_string(),
                "    its agent let go at 4600, its time passed, and ended at 4600: retry with --words"
                    .to_string(),
            ]
        );
    }

    #[test]
    fn an_agent_let_go_and_to_be_ended_once_quiet() {
        // Let go by its account spent while it works, to be ended once a
        // settle reads it quiet
        // (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
        let closed = SessionClosed {
            at: 2200,
            by: ClosedBy::AccountSpent,
            ended_at: None,
            left_in_pane: false,
        };
        assert_eq!(
            from_the_move(&asking(None, Some(closed)))[1],
            "    its agent let go at 2200, its account spent, and ended once quiet: retry with --words"
        );
    }

    #[test]
    fn an_agent_stopped_by_its_caller() {
        // A caller's stop lets it go, its agent ended by the stop.
        let closed = SessionClosed {
            at: 1500,
            by: ClosedBy::Stopped,
            ended_at: Some(1500),
            left_in_pane: false,
        };
        assert_eq!(
            from_the_move(&asking(None, Some(closed)))[1],
            "    its agent let go at 1500, its caller stopped it, and ended at 1500: retry with --words"
        );
    }

    #[test]
    fn a_bare_agent_left_in_its_pane() {
        // A conversation's agent brought back bare in its pane lets it go
        // as ended, and is left there
        // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
        let closed = SessionClosed {
            at: 1800,
            by: ClosedBy::AgentEnded,
            ended_at: None,
            left_in_pane: true,
        };
        assert_eq!(
            from_the_move(&asking(None, Some(closed)))[1],
            "    its agent let go at 1800, its agent ended, and left in its pane: retry with --words"
        );
    }

    #[test]
    fn a_move_with_no_agent_kept_open_gives_no_line_for_one() {
        // A stop-short whose terminal hands a running agent no words gives
        // its move alone.
        let place = asking(None, None);
        let lines = place_lines(&place);
        assert!(lines.contains(&ASKS.to_string()), "{lines:#?}");
        assert!(
            !lines.iter().any(|line| line.contains("its agent")),
            "{lines:#?}"
        );
    }

    #[test]
    fn two_answers() {
        // Each answer code's start took in its session on a line of its own
        // beneath the stage, by its act, when it was received, the question
        // and the answer.
        let answer = |question: &str, words: &str, act, at| SessionAnswer {
            question: Some(question.into()),
            answer: AnswerHeld {
                words: words.into(),
                act,
                at,
                session: Some(Handed {
                    sent_at: at,
                    received_at: at + 5,
                }),
                by: None,
                key: None,
                answers: None,
                typed: None,
            },
        };
        let stage = StageStatus {
            name: "code".into(),
            state: StageState::Begun,
            starts: 1,
            end: None,
            refused_part: None,
            refused_setting: None,
            conversation: false,
            group: None,
            answers: vec![
                answer("Which file holds the log?", "notes.md", Act::Retry, 1200),
                answer(
                    "Which test covers it?",
                    "the walkthrough",
                    Act::Message,
                    2400,
                ),
            ],
            hibernates: false,
            hibernate_after: None,
            hibernated: None,
            resumes: vec![],
            round: None,
            waits: None,
        };
        assert_eq!(
            stage_lines(&stage),
            vec![
                "  stage code: begun, started 1 times".to_string(),
                "    answered by retry, received at 1205: asked Which file holds the log?; answered notes.md".to_string(),
                "    answered by message, received at 2405: asked Which test covers it?; answered the walkthrough".to_string(),
            ]
        );
        // Who gave an answer, where it named one.
        let mut from_ops = stage;
        from_ops.answers[1].answer.by = Some("east/ops".into());
        assert_eq!(
            stage_lines(&from_ops)[2],
            "    answered by message from east/ops, received at 2405: asked Which test covers it?; answered the walkthrough"
        );
        // One typed in the agent's terminal names no one.
        from_ops.answers[1].answer.by = None;
        from_ops.answers[1].answer.typed = Some(TypedHeld {
            host: Some("build-host".into()),
            prompts: vec![TypedPrompt {
                words: "the walkthrough".into(),
                at: 2400,
            }],
        });
        assert_eq!(
            stage_lines(&from_ops)[2],
            "    answered by message from somebody in the agent's terminal on build-host, received at 2405: asked Which test covers it?; answered the walkthrough"
        );
    }

    #[test]
    fn a_stop_shorts_end_kept_open_in_the_inbox() {
        // The inbox gives a stop-short's end in the notice's words, until
        // when its agent is kept open among them.
        let end = EndHeld {
            of: EndOf::Stage {
                stage: "code".into(),
                start: 1,
                state: StageState::EndedShort,
                quiet_from: None,
                answered: 0,
                end: Box::new(StageEnd {
                    words: Some("Which file holds the log?".into()),
                    open_until: Some(4600),
                    ..StageEnd::default()
                }),
            },
            read_at: 1000,
            delivery_recorded: false,
            answer: None,
            claim: None,
        };
        let inbox = Answer::Inbox {
            recipient: "ops".into(),
            ends: vec![flume_core::Collected {
                place: PlaceId::new("/d/places/1/fix--one"),
                kind: "fix".into(),
                name: "one".into(),
                end: end_status(&end, &["ops"]),
                confirmed: false,
                expired: false,
            }],
            waiting: vec![],
            messages: vec![],
            left_owed: vec![],
            not_handed: vec![],
            cannot_read: vec![],
        };
        assert_eq!(
            person(&inbox),
            "fix--one code needs an answer, its agent kept open for the answer until 4600 [stage/code/1/ended-short]; read: flume status /d/places/1/fix--one"
        );
    }

    #[test]
    fn a_place_waiting_in_the_inbox() {
        // The inbox gives a place waiting on its recipient with its brief's
        // first line and stream, the move and since when, the stop-short by
        // its key and the role it asked, its agent kept open, and the hold
        // on the move.
        let inbox = Answer::Inbox {
            recipient: "east/ops".into(),
            ends: vec![],
            waiting: vec![WaitingPlace {
                place: PlaceId::new("/d/places/1/change--plan"),
                kind: "change".into(),
                name: "plan".into(),
                stream: "east".into(),
                brief: Some("one of two designs".into()),
                waiting_on: WaitingOn {
                    act: Act::Retry,
                    stage: Some("construct".into()),
                    why: Waits::Answer,
                    since: Some(100),
                    words: Some("Which design does the brief mean?".into()),
                    open_until: Some(3700),
                    closed: None,
                    cut_off_by: None,
                },
                stop_short: Some(StopShortWaited {
                    words: Some("Which design does the brief mean?".into()),
                    needs: Some(StopKind::NeedsAnswer),
                    key: "stage/construct/1/ended-short".parse().unwrap(),
                    addressee: Some("east/ops".into()),
                }),
                finishes: false,
            }],
            messages: vec![],
            left_owed: vec![],
            not_handed: vec![],
            cannot_read: vec![],
        };
        assert_eq!(
            person(&inbox),
            [
                "nothing pending for east/ops",
                "change--plan (one of two designs), in east, waits on east/ops; read: flume status /d/places/1/change--plan",
                "  waits on its caller to retry construct (answer) since 100: Which design does the brief mean?",
                "  its stop-short stage/construct/1/ended-short needs an answer, asking east/ops",
                "    its agent kept open for the answer until 3700: retry with --words, or message it",
            ]
            .join("\n")
        );
    }

    #[test]
    fn an_inbox_that_could_not_read_a_store_never_says_nothing_is_pending() {
        // end-delivery's "An inbox says what it could not read": the
        // person's form names each delivery not handed over and each store
        // not read, with why, and says "nothing pending" only where every
        // store was read.
        let inbox = |not_handed: Vec<NotHanded>, cannot_read: Vec<StoreUnread>| Answer::Inbox {
            recipient: "ops".into(),
            ends: vec![],
            waiting: vec![],
            messages: vec![],
            left_owed: vec![],
            not_handed,
            cannot_read,
        };
        assert_eq!(person(&inbox(vec![], vec![])), "nothing pending for ops");
        assert_eq!(
            person(&inbox(
                vec![NotHanded {
                    key: "message/east/ops/1b2c3d4e".into(),
                    why: "the store is shut".into(),
                }],
                vec![StoreUnread {
                    drive: Some("east".into()),
                    why: "the deliveries of flume's store flume_east of the drive east could not be read: the store is shut".into(),
                }],
            )),
            [
                "not handed over, and owed to ops still: [message/east/ops/1b2c3d4e]: the store is shut",
                "more may be owed to ops than this inbox gives: the deliveries of flume's store flume_east of the drive east could not be read: the store is shut",
            ]
            .join("\n")
        );
    }

    #[test]
    fn a_place_waiting_on_found_work_in_the_inbox() {
        // A place that waits on a stop-short that found work gives the
        // role it named as handed the words, not asked.
        let inbox = Answer::Inbox {
            recipient: "east/ops".into(),
            ends: vec![],
            waiting: vec![WaitingPlace {
                place: PlaceId::new("/d/places/1/change--plan"),
                kind: "change".into(),
                name: "plan".into(),
                stream: "east".into(),
                brief: None,
                waiting_on: WaitingOn {
                    act: Act::Retry,
                    stage: Some("construct".into()),
                    why: Waits::Answer,
                    since: Some(100),
                    words: Some("The plan misreads the queue.".into()),
                    open_until: None,
                    closed: None,
                    cut_off_by: None,
                },
                stop_short: Some(StopShortWaited {
                    words: Some("The plan misreads the queue.".into()),
                    needs: Some(StopKind::FoundWork),
                    key: "stage/construct/1/ended-short".parse().unwrap(),
                    addressee: Some("east/ops".into()),
                }),
                finishes: false,
            }],
            messages: vec![],
            left_owed: vec![],
            not_handed: vec![],
            cannot_read: vec![],
        };
        let words = person(&inbox);
        assert!(
            words.lines().any(|line| line
                == "  its stop-short stage/construct/1/ended-short found work, handed to east/ops"),
            "{words}"
        );
        assert!(!words.contains("asking"), "{words}");
    }

    #[test]
    fn a_base_place_says_it_has_no_worktree_and_what_is_on_its_branch() {
        // A base place's status in the person's form; any other place's
        // says nothing of a worktree.
        let base = PlaceStatus {
            worktree: Some(false),
            on_branch: Some(vec![
                PlaceId::new("/d/places/1/change--one"),
                PlaceId::new("/d/places/1/change--two"),
            ]),
            ..a_place()
        };
        assert!(place_lines(&base).contains(
            &"  no worktree; waits on the places on its branch: /d/places/1/change--one, /d/places/1/change--two"
                .to_string()
        ));
        let alone = PlaceStatus {
            on_branch: Some(vec![]),
            ..base
        };
        assert!(place_lines(&alone)
            .contains(&"  no worktree; no place on its branch is live".to_string()));
        assert!(!place_lines(&a_place())
            .iter()
            .any(|line| line.contains("worktree")));
    }

    #[test]
    fn a_base_place_waiting_on_an_entry_in_the_persons_form() {
        // place-status' "The wait in the person's form".
        let base = PlaceStatus {
            worktree: Some(false),
            on_branch: Some(vec![]),
            contested: Some(flume_seams::ContestedHeld {
                cause: FixCause::Conflicted {
                    submission: "1206".into(),
                },
                queue: "main".into(),
                with: vec![Contester {
                    id: "1205".into(),
                    from: "bolt/x".into(),
                }],
                onto: Some(flume_seams::Revision::new("0eb530f9")),
                files: vec!["README.md".into()],
                words: "conflict on main: README.md with #1205 (bolt/x)".into(),
                since: 1_700_000_950,
            }),
            ..a_place()
        };
        let lines = place_lines(&base);
        let line = "  waits on #1205 (bolt/x), queued on main, since 1700000950";
        assert!(
            lines.contains(&line.to_string()),
            "{line} not in {lines:#?}"
        );
        let two = PlaceStatus {
            contested: base.contested.clone().map(|mut wait| {
                wait.with.push(Contester {
                    id: "1207".into(),
                    from: String::new(),
                });
                wait
            }),
            ..base.clone()
        };
        assert!(place_lines(&two).contains(
            &"  waits on #1205 (bolt/x) and #1207, queued on main, since 1700000950".to_string()
        ));
        assert!(!place_lines(&a_place())
            .iter()
            .any(|line| line.contains("queued on")));
    }

    #[test]
    fn a_fix_landed_in_the_persons_form() {
        // A fix landed, in the person's form: a base place whose kind names
        // mend gives the kind of its fixes with where it came from and 1 of
        // 2 fixes at the revision fix 1 was launched against, its forecast
        // clear at main's revision, and fix 1 landed as abc123; the JSON
        // gives the same fix landed with its commit and its revision.
        let mend = KindFrom {
            declaration_file: Some(".config/flume.toml".into()),
            revision: Some(flume_seams::Revision::new("c1")),
            ..kind_from("repo", "mend", 1)
        };
        let base = PlaceStatus {
            worktree: Some(false),
            on_branch: Some(vec![]),
            fix_kind: Some(FixKind {
                identity: mend.identity.clone(),
                from: mend,
            }),
            fix_limit: Some(2),
            forecast: Some(ForecastHeld {
                at: 300,
                forecast: Forecast::Clear {
                    head: flume_seams::Revision::new("aaa222"),
                    onto: flume_seams::Revision::new("c0ffee"),
                },
            }),
            fixes: vec![BaseFix {
                number: 1,
                name: "spring-1".into(),
                place: PlaceId::new("/d/places/1/mend--spring-1"),
                cause: FixCause::Forecast {
                    head: flume_seams::Revision::new("aaa111"),
                    onto: flume_seams::Revision::new("c0ffee"),
                },
                launched: 120,
                ended: FixEnded::Landed {
                    commit: flume_seams::Revision::new("abc123"),
                },
                onto: Some(flume_seams::Revision::new("c0ffee")),
            }],
            ..a_place()
        };
        let lines = place_lines(&base);
        for line in [
            "  fix kind repo/mend@1 from the repository at c1, 1 of 2 fixes at c0ffee",
            "  forecast clear at c0ffee, read at 300",
            "  fix 1 mend--spring-1, for a forecast conflict, launched at 120: landed as abc123",
        ] {
            assert!(
                lines.contains(&line.to_string()),
                "{line} not in {lines:#?}"
            );
        }
        let json = serde_json::to_value(&base).expect("status as JSON");
        assert_eq!(json["fixes"][0]["ended"], "landed");
        assert_eq!(json["fixes"][0]["commit"], "abc123");
        assert_eq!(json["fixes"][0]["onto"], "c0ffee");
        let fix = PlaceStatus {
            fix_of: Some(FixOf {
                place: PlaceId::new("/d/places/1/train--spring"),
                number: 1,
                cause: FixCause::Forecast {
                    head: flume_seams::Revision::new("aaa111"),
                    onto: flume_seams::Revision::new("beef00"),
                },
            }),
            ..a_place()
        };
        assert!(place_lines(&fix).contains(
            &"  launched by flume for train--spring (fix 1, a forecast conflict)".to_string()
        ));
        assert!(!place_lines(&a_place())
            .iter()
            .any(|line| line.contains("fix kind") || line.contains("forecast")));
    }

    /// The design's decision 11: each drive's notes after the host's
    /// queue, with its position, an owed and a refused launch, and a place
    /// launched for notes with what it answers beside its stage
    /// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
    #[test]
    fn a_drives_notes_and_a_place_for_notes_are_printed() {
        let earlier = PlaceId::new("/d/places/1/study--cache");
        let launch = |entry: u64, refused: Option<&str>| flume_core::NotesLaunchStatus {
            place: earlier.clone(),
            origin: "elaboration:acme/study--cache".into(),
            entry,
            name: format!("study--cache-notes-{entry}"),
            notes: 2,
            refused: refused.map(str::to_string),
        };
        let lines = host_lines(&HostStatus {
            notes: vec![DriveNotesStatus {
                drive: "local".into(),
                reads: vec![flume_core::NotesReadStatus {
                    profile: "boom".into(),
                    position: Some(3720),
                    unread: Some("the store cannot be opened".into()),
                    read_at: 100,
                }],
                launches: vec![
                    launch(3800, None),
                    launch(3712, Some("the base train/spring stands nowhere")),
                ],
            }],
            ..HostStatus::default()
        });
        for line in [
            "  notes sent on the drive local",
            "    through boom: read to entry 3720; its last read could not run: the store cannot be opened",
            "    owed: study--cache-notes-3800, for the 2 notes sent in entry 3800 on what study--cache proposed",
            "    refused: study--cache-notes-3712, for the 2 notes sent in entry 3712 on what study--cache proposed: the base train/spring stands nowhere",
        ] {
            assert!(
                lines.contains(&line.to_string()),
                "{line} not in {lines:#?}"
            );
        }
        assert!(
            !host_lines(&HostStatus::default())
                .iter()
                .any(|line| line.contains("notes")),
            "a host with no notes prints none"
        );

        let notes_of = flume_seams::NotesOf {
            place: earlier.clone(),
            origin: "elaboration:acme/study--cache".into(),
            entry: 3712,
            notes: 2,
            stem: "cache".into(),
        };
        let words = flume_core::notes_words(&notes_of);
        let mut line = a_line("study--cache-notes-3712", "gather · run 1 · working");
        line.full =
            format!("study--cache-notes-3712 · study@1 · {words} · gather · run 1 · working");
        line.notes = Some(words);
        let place = PlaceStatus {
            notes_of: Some(notes_of),
            line,
            ..a_place()
        };
        let lines = place_lines(&place);
        for line in [
            "  study--cache-notes-3712 · study@1 · launched for the notes sent in entry 3712 on what study--cache proposed · gather · run 1 · working",
            "  launched for the 2 notes sent in entry 3712 on what study--cache proposed under elaboration:acme/study--cache",
        ] {
            assert!(
                lines.contains(&line.to_string()),
                "{line} not in {lines:#?}"
            );
        }
        assert!(
            !place_lines(&a_place())
                .iter()
                .any(|line| line.contains("launched for the")),
            "a place launched for no notes prints none"
        );
    }

    #[test]
    fn a_take_landed_in_the_persons_form() {
        // A take open, then landed, in the person's form: take 1 of main
        // open while the merge queue holds it, then landed as e1e1; a place
        // asked no take gives no take's line.
        let take = |state| TakeStatus {
            number: 1,
            submission: Some("4".into()),
            request: None,
            revision: Some(flume_seams::Revision::new("d00d")),
            asked: Some(900),
            state,
        };
        let base = |state| PlaceStatus {
            base: "main".into(),
            worktree: Some(false),
            on_branch: Some(vec![]),
            take: Some(take(state)),
            ..a_place()
        };
        assert!(place_lines(&base(TakeState::Open)).contains(&"  take 1 of main open".to_string()));
        let landed = place_lines(&base(TakeState::Landed {
            commit: flume_seams::Revision::new("e1e1"),
        }));
        assert!(
            landed.contains(&"  take 1 of main landed as e1e1".to_string()),
            "{landed:#?}"
        );
        assert!(!place_lines(&a_place())
            .iter()
            .any(|line| line.trim_start().starts_with("take ")));
    }

    #[test]
    fn a_base_places_branch_the_merge_queue_kept() {
        // A branch the merge queue keeps at a base place's tidy is named
        // once with its words; a place's with its commits
        // (a-base-places-branch-is-the-merge-queues-to-make-and-close).
        let place = PlaceId::new("/d/places/1/train--spring");
        let tidy = Tidied {
            removed: vec![place.clone()],
            kept: vec![],
            branches_kept: vec![
                flume_core::BranchKept {
                    place: place.clone(),
                    branch: "train/spring".into(),
                    commits: vec![],
                    reason: Some("work main lacks".into()),
                },
                flume_core::BranchKept {
                    place: PlaceId::new("/d/places/1/fix--one"),
                    branch: "fix/one".into(),
                    commits: vec![flume_seams::Revision::new("c4")],
                    reason: None,
                },
            ],
            not_over: vec![],
            terminal: vec![],
            landed: vec![flume_core::PlaceLanded {
                place: PlaceId::new("/d/places/1/train--spring"),
                commit: flume_seams::Revision::new("c5"),
            }],
            taken_back: vec![],
            worktree_claims_kept: vec![flume_core::WorktreeClaimKept {
                place: PlaceId::new("/d/places/1/fix--two"),
                words: "no process serves /tmp/flume.sock".into(),
            }],
        };
        assert_eq!(
            tidy_lines(&tidy),
            [
                "/d/places/1/train--spring landed as c5 before the drop: its work is in, and the place is over because it landed",
                "removed /d/places/1/train--spring",
                "kept the branch train/spring of /d/places/1/train--spring, the merge queue keeping it: work main lacks",
                "kept the branch fix/one of /d/places/1/fix--one, 1 commits not landed",
                "removed /d/places/1/fix--two with its worktree's claim not released: no process serves /tmp/flume.sock",
            ]
        );
    }

    #[test]
    fn who_drops_sees_first_what_the_drop_takes_back() {
        let two = ["a@1", "b@1"];
        for (versions, drafts, words) in [
            (&two[..1], false, "Its 1 rule that waits is taken back."),
            (&two[..], false, "Its 2 rules that wait are taken back."),
            (&two[..1], true, "Its 1 draft is taken back."),
            (&two[..], true, "Its 2 drafts are taken back."),
        ] {
            let place = PlaceId::new("/d/places/1/chore--one");
            let dropped = Answer::Acted {
                act: flume_core::Act::Drop,
                place: place.clone(),
                status: None,
                tidy: Some(Tidied {
                    removed: vec![place.clone()],
                    taken_back: vec![flume_core::TakenBack {
                        place: place.clone(),
                        versions: versions.iter().map(ToString::to_string).collect(),
                        drafts,
                    }],
                    ..Tidied::default()
                }),
                key: None,
                left: None,
            };
            let said = person(&dropped);
            assert_eq!(said.lines().next(), Some(words), "{said}");
        }
    }

    #[test]
    fn a_place_kept_while_its_session_runs() {
        // The tidy keeps a place while a process runs its last
        // conversation start's session, naming each process, and the place
        // says so beneath its heading.
        let place = PlaceId::new("/d/places/1/research--one");
        let tidy = Tidied {
            removed: vec![],
            kept: vec![
                flume_core::KeptPlace {
                    place: place.clone(),
                    why: Kept::SessionRuns {
                        processes: vec![by_hand()],
                        unread: None,
                    },
                },
                flume_core::KeptPlace {
                    place: PlaceId::new("/d/places/1/research--two"),
                    why: Kept::SessionRuns {
                        processes: vec![],
                        unread: Some("its agent profile reads no running session".into()),
                    },
                },
            ],
            branches_kept: vec![],
            not_over: vec![],
            terminal: vec![],
            worktree_claims_kept: vec![],
            landed: vec![],
            taken_back: vec![],
        };
        assert_eq!(
            tidy_lines(&tidy),
            [
                "kept /d/places/1/research--one while its session runs: process 4242, started 9000",
                "kept /d/places/1/research--two while its session runs: flume cannot read whether a process runs it: its agent profile reads no running session",
            ]
        );
        let kept = PlaceStatus {
            phase: Phase::Over {
                over: flume_seams::Over::Dropped,
                kept: Some(Kept::SessionRuns {
                    processes: vec![by_hand()],
                    unread: None,
                }),
            },
            ..a_place()
        };
        assert!(place_lines(&kept)
            .contains(&"  kept while its session runs: process 4242, started 9000".to_string()));
        let stays = PlaceStatus {
            phase: Phase::Gone {
                over: flume_seams::Over::Dropped,
                at: Some(9000),
                stopped: Some("the branch fix/one stays: git's words".into()),
            },
            ..a_place()
        };
        assert!(place_lines(&stays)
            .contains(&"  not yet tidied: the branch fix/one stays: git's words".to_string()));
    }

    /// place-status's "The title in the person's form".
    #[test]
    fn a_places_title_line() {
        let third = |title: Option<&str>, subject: Option<&str>, lands| {
            let place = PlaceStatus {
                title: title.map(str::to_string),
                subject: subject.map(str::to_string),
                lands,
                ..a_place()
            };
            place_lines(&place)[2].clone()
        };
        let title = Some("Release notes name each piece");
        assert_eq!(
            third(title, Some("feat: Release notes name each piece"), true),
            "  Title: feat: Release notes name each piece"
        );
        assert_eq!(
            third(None, Some("fix: one"), true),
            "  No title: lands under its name, as fix: one"
        );
        assert_eq!(
            third(None, None, true),
            "  No title: lands under the merge queue's own words"
        );
        assert_eq!(
            third(title, None, false),
            "  Title: Release notes name each piece"
        );
        assert_eq!(third(None, None, false), "  branch fix/one from main");
    }

    #[test]
    fn a_places_heading_with_its_line() {
        // The place's line under its heading.
        let place = a_place();
        assert_eq!(
            place_lines(&place)[..2],
            [
                "/d/places/1/fix--one: fix@1 (flume), live".to_string(),
                "  fix--one · fix@1 · code · run 1 · working".to_string(),
            ]
        );
    }

    #[test]
    fn a_repeating_stage_with_its_groups_place() {
        let stage = StageStatus {
            name: "code".into(),
            state: flume_seams::StageState::Begun,
            starts: 2,
            end: None,
            refused_part: None,
            refused_setting: None,
            conversation: false,
            group: Some(flume_core::GroupStatus {
                place: 2,
                of: 3,
                number: Some("2".into()),
                title: Some("Two".into()),
            }),
            answers: vec![],
            hibernates: false,
            hibernate_after: None,
            hibernated: None,
            resumes: vec![],
            round: None,
            waits: None,
        };
        assert_eq!(
            stage_lines(&stage),
            vec!["  stage code 2/3: begun, started 2 times, on group 2. Two".to_string()]
        );
        let once = StageStatus {
            group: None,
            ..stage
        };
        assert_eq!(
            stage_lines(&once),
            vec!["  stage code: begun, started 2 times".to_string()]
        );
    }

    #[test]
    fn a_hibernating_stage_and_its_resumes() {
        // A stage hibernating since when and why, its hibernate time with
        // its layer, and each resume, whether it carried its conversation,
        // in the person's form; and in the JSON form as fields.
        let resumed = flume_seams::Identity {
            repository: "r1".into(),
            place: "research--one".into(),
            stage: "talk".into(),
            start: 1,
            resume: 1,
        };
        let stage = StageStatus {
            name: "talk".into(),
            state: StageState::Hibernating,
            starts: 1,
            end: None,
            refused_part: None,
            refused_setting: None,
            conversation: true,
            group: None,
            answers: vec![],
            hibernates: true,
            hibernate_after: Some(Given {
                layer: Layer::Host,
                value: "30m".into(),
                file: None,
            }),
            hibernated: Some(flume_seams::HibernationHeld {
                since: 7200,
                why: flume_seams::HibernatedBy::Idle,
                account: Some("work-1".into()),
            }),
            resumes: vec![flume_seams::ResumeHeld {
                at: 3600,
                by: flume_seams::ResumedBy::Message,
                identity: resumed.clone(),
                words: Some("where were we?".into()),
                conversation: Conversation {
                    from: 1,
                    cause: CarryCause::Hibernated,
                    carried: true,
                    why: None,
                },
            }],
            round: None,
            waits: None,
        };
        assert_eq!(
            stage_lines(&stage),
            vec![
                "  stage talk: hibernating, started 1 times".to_string(),
                "    hibernates once idle 30m (from host)".to_string(),
                "    hibernating since 7200, idle, its session kept under work-1".to_string(),
                format!(
                    "    resumed at 3600 by message as {resumed}: carries the conversation of start 1, given: where were we?"
                ),
            ]
        );
        let json = serde_json::to_value(&stage).expect("the stage as JSON");
        assert_eq!(json["hibernated"]["why"], "idle");
        assert_eq!(json["resumes"][0]["by"], "message");
        assert_eq!(json["hibernate_after"]["layer"], "host");
        // A resume that could not carry its conversation reads why, and the
        // agent's conversation after it its cause.
        assert_eq!(
            conversation_line(&Conversation {
                from: 1,
                cause: CarryCause::Hibernated,
                carried: false,
                why: Some("its transcript is gone".into()),
            }),
            "    starts afresh after start 1, hibernated: its transcript is gone"
        );
        assert_eq!(
            conversation_line(&Conversation {
                from: 1,
                cause: CarryCause::Hibernated,
                carried: true,
                why: None,
            }),
            "    carries the conversation of start 1, hibernated"
        );
        // A stage whose kind does not hibernate it prints none of it.
        let plain = StageStatus {
            hibernates: false,
            hibernate_after: None,
            hibernated: None,
            resumes: vec![],
            round: None,
            ..stage
        };
        assert_eq!(stage_lines(&plain).len(), 1);
    }

    #[test]
    fn a_stall_with_its_stop_short() {
        // A stall's line names the stop-short the place waits on, with the role it named and its
        // words; in the JSON form as fields.
        let stall = EndStatus {
            end: EndHeld {
                of: EndOf::Stall {
                    since: 3700,
                    waiting: "a retry of construct".into(),
                    answerer: Some("east/operator".into()),
                    stop_short: Some(Box::new(flume_seams::StopShortWaited {
                        words: Some("Which design does the brief mean?".into()),
                        needs: Some(StopKind::NeedsAnswer),
                        key: "stage/construct/1/ended-short".parse().unwrap(),
                        addressee: Some("west/design".into()),
                    })),
                    answerer_read: true,
                },
                read_at: 3700,
                delivery_recorded: false,
                answer: None,
                claim: None,
            },
            key: "stall/3700".parse().unwrap(),
            pending_for: vec!["east/planner".into()],
            open_until: None,
            confirmed: vec![],
            drive: None,
            deliveries: vec![],
            delivery: None,
            expires_at: None,
            owed: vec![],
            own: vec![],
            number: None,
        };
        let place = PlaceStatus {
            ends: vec![stall.clone()],
            ..a_place()
        };
        assert!(place_lines(&place).contains(
            &"  ended stall/3700: stalled: a retry of construct; its stop-short needs an answer, asking west/design, saying: Which design does the brief mean?; pending for east/planner"
                .to_string()
        ), "{:?}", place_lines(&place));
        let json = serde_json::to_value(&stall).expect("the end as JSON");
        assert_eq!(json["answerer"], json!("east/operator"));
        assert_eq!(
            json["stop_short"],
            json!({
                "words": "Which design does the brief mean?",
                "needs": "needs_answer",
                "key": "stage/construct/1/ended-short",
                "addressee": "west/design"
            })
        );
    }

    #[test]
    fn an_answer_being_taken() {
        // While a take on the answer to the stop-short a place waits on
        // holds, status gives it in place of the move, with who gives it,
        // since when, the command and host that took it and when it lapses,
        // and a stall of that stop-short names it too.
        let taken = AnswerTake {
            stop_short: "stage/construct/1/ended-short".parse().unwrap(),
            take: flume_seams::AnswerClaim {
                amendments: vec![],
                by: Some("east/ops".into()),
                key: Some("stage/construct/1/ended-short".parse().unwrap()),
                at: 4000,
                until: 4900,
                host: Some("deneb".into()),
                process: Some("4242@100.000000".into()),
                words: Some("The second design.".into()),
                act: Some(Act::Retry),
                handed: true,
                sent: Some(4001),
                ask: None,
                answers: None,
            },
        };
        let stall = EndStatus {
            end: EndHeld {
                of: EndOf::Stall {
                    since: 3700,
                    waiting: "a retry of construct".into(),
                    answerer: None,
                    stop_short: Some(Box::new(flume_seams::StopShortWaited {
                        words: None,
                        needs: Some(StopKind::NeedsAnswer),
                        key: "stage/construct/1/ended-short".parse().unwrap(),
                        addressee: None,
                    })),
                    answerer_read: true,
                },
                read_at: 3700,
                delivery_recorded: false,
                answer: None,
                claim: None,
            },
            key: "stall/3700".parse().unwrap(),
            pending_for: vec![],
            open_until: None,
            confirmed: vec![],
            drive: None,
            deliveries: vec![],
            delivery: None,
            expires_at: None,
            owed: vec![],
            own: vec![],
            number: None,
        };
        let place = PlaceStatus {
            answer_take: Some(taken),
            ends: vec![stall],
            ..a_place()
        };
        let lines = place_lines(&place);
        let take = "given by east/ops at 4000, taken by the command 4242@100.000000 on deneb, and its take lapses at 4900";
        assert!(
            lines.contains(&format!(
                "  an answer to stage/construct/1/ended-short is being taken, {take}"
            )),
            "{lines:#?}"
        );
        assert!(
            lines.contains(&format!(
                "  ended stall/3700: stalled: a retry of construct; its stop-short needs an answer; its answer is being taken, {take}"
            )),
            "{lines:#?}"
        );
        assert!(
            !lines
                .iter()
                .any(|line| line.starts_with("  waits on its caller")),
            "{lines:#?}"
        );
    }

    #[test]
    fn an_answered_question_with_its_key() {
        // An end's line opens with its key as callers name it, and a
        // stop-short's answer gives when, who gave it, the act and whether
        // it named the key; in the JSON form as fields.
        let answered = EndStatus {
            end: EndHeld {
                of: EndOf::Stage {
                    stage: "construct".into(),
                    start: 1,
                    state: flume_seams::StageState::EndedShort,
                    quiet_from: None,
                    answered: 0,
                    end: Box::new(StageEnd {
                        words: Some("Which queue's settings are live in east?".into()),
                        needs: Some(StopKind::NeedsAnswer),
                        addressee: Some("east/ops".into()),
                        ..StageEnd::default()
                    }),
                },
                read_at: 1000,
                delivery_recorded: false,
                answer: Some(AnswerHeld {
                    words: "2.4, as deployed".into(),
                    act: Act::Retry,
                    at: 1600,
                    session: None,
                    by: Some("east/ops".into()),
                    key: Some("stage/construct/1/ended-short".parse().unwrap()),
                    answers: None,
                    typed: None,
                }),
                claim: None,
            },
            key: "stage/construct/1/ended-short".parse().unwrap(),
            pending_for: vec![],
            open_until: None,
            confirmed: vec![],
            drive: None,
            deliveries: vec![],
            delivery: None,
            expires_at: None,
            owed: vec![],
            own: vec![],
            number: None,
        };
        let place = PlaceStatus {
            ends: vec![answered.clone()],
            ..a_place()
        };
        assert!(
            place_lines(&place).contains(
                &"  ended stage/construct/1/ended-short: construct needs an answer; answered at 1600 by east/ops, by a retry naming its key: 2.4, as deployed"
                    .to_string()
            ),
            "{:?}",
            place_lines(&place)
        );
        let json = serde_json::to_value(&answered).expect("the end as JSON");
        assert_eq!(json["key"], json!("stage/construct/1/ended-short"));
        assert_eq!(
            json["answer"],
            json!({
                "words": "2.4, as deployed",
                "act": "retry",
                "at": 1600,
                "by": "east/ops",
                "key": "stage/construct/1/ended-short"
            })
        );
        // An answer that named no key and no one: its line says neither.
        let mut unnamed = answered;
        if let Some(answer) = unnamed.end.answer.as_mut() {
            answer.by = None;
            answer.key = None;
        }
        let place = PlaceStatus {
            ends: vec![unnamed],
            ..a_place()
        };
        assert!(
            place_lines(&place).contains(
                &"  ended stage/construct/1/ended-short: construct needs an answer; answered at 1600, by a retry: 2.4, as deployed"
                    .to_string()
            ),
            "{:?}",
            place_lines(&place)
        );
    }

    #[test]
    fn a_stop_short_with_the_role_it_named() {
        // The address a stop-short named, whole.
        let stage = StageStatus {
            name: "construct".into(),
            state: flume_seams::StageState::EndedShort,
            starts: 1,
            end: Some(StageEnd {
                words: Some("Which queue is deployed?".into()),
                needs: Some(flume_seams::StopKind::NeedsAnswer),
                addressee: Some("west/ops".into()),
                ..StageEnd::default()
            }),
            refused_part: None,
            refused_setting: None,
            conversation: false,
            group: None,
            answers: vec![],
            hibernates: false,
            hibernate_after: None,
            hibernated: None,
            resumes: vec![],
            round: None,
            waits: None,
        };
        assert_eq!(
            stage_lines(&stage),
            vec![
                "  stage construct: ended_short, started 1 times, asking west/ops, saying: Which queue is deployed?"
                    .to_string()
            ]
        );
    }

    #[test]
    fn a_stop_short_that_found_work_for_a_role() {
        // A stop-short that found work goes back to the stage its kind
        // names, with no answer, so the role it named is handed the words
        // and asked nothing.
        let stage = StageStatus {
            name: "construct".into(),
            state: flume_seams::StageState::EndedShort,
            starts: 1,
            end: Some(StageEnd {
                words: Some("The plan misreads the queue.".into()),
                needs: Some(flume_seams::StopKind::FoundWork),
                addressee: Some("west/ops".into()),
                ..StageEnd::default()
            }),
            refused_part: None,
            refused_setting: None,
            conversation: false,
            group: None,
            answers: vec![],
            hibernates: false,
            hibernate_after: None,
            hibernated: None,
            resumes: vec![],
            round: None,
            waits: None,
        };
        assert_eq!(
            stage_lines(&stage),
            vec![
                "  stage construct: ended_short, started 1 times, handed to west/ops, saying: The plan misreads the queue."
                    .to_string()
            ]
        );
    }

    #[test]
    fn a_stall_of_found_work_for_a_role() {
        // A stall of a place waiting on a stop-short that found work gives
        // the role it named as handed the words, not asked.
        let stall = EndStatus {
            end: EndHeld {
                of: EndOf::Stall {
                    since: 3700,
                    waiting: "a retry of construct".into(),
                    answerer: Some("east/operator".into()),
                    stop_short: Some(Box::new(flume_seams::StopShortWaited {
                        words: Some("The plan misreads the queue.".into()),
                        needs: Some(StopKind::FoundWork),
                        key: "stage/construct/1/ended-short".parse().unwrap(),
                        addressee: Some("east/ops".into()),
                    })),
                    answerer_read: true,
                },
                read_at: 3700,
                delivery_recorded: false,
                answer: None,
                claim: None,
            },
            key: "stall/3700".parse().unwrap(),
            pending_for: vec!["east/planner".into()],
            open_until: None,
            confirmed: vec![],
            drive: None,
            deliveries: vec![],
            delivery: None,
            expires_at: None,
            owed: vec![],
            own: vec![],
            number: None,
        };
        let place = PlaceStatus {
            ends: vec![stall],
            ..a_place()
        };
        assert!(place_lines(&place).contains(
            &"  ended stall/3700: stalled: a retry of construct; its stop-short found work, handed to east/ops, saying: The plan misreads the queue.; pending for east/planner"
                .to_string()
        ), "{:?}", place_lines(&place));
    }

    #[test]
    fn the_hosts_streams() {
        let queued = |place: &str, stream: &str, wants| Queued {
            place: flume_seams::PlaceId::new(place),
            stage: "code".into(),
            stream: stream.into(),
            label: None,
            priority: 0,
            since: Some(5),
            wants,
        };
        let work = queued(
            "/r/places/fix--w5",
            "work",
            RoomWanted::Stream {
                stream: "work".into(),
                bound: 4,
            },
        );
        let personal = queued(
            "/r/places/fix--p3",
            "personal",
            RoomWanted::Host { bound: Some(6) },
        );
        let host = HostStatus {
            running: 6,
            bound: Some(6),
            room: Some(0),
            queue: vec![work.clone(), personal.clone()],
            streams: vec![
                StreamStatus {
                    name: "work".into(),
                    multiplexer: ProfileHeld {
                        profile: "printed".into(),
                        from: NamedBy::Host,
                    },
                    view: ViewHeld {
                        view: View::Terminal,
                        from: NamedBy::Neither,
                    },
                    terminal_app: ProfileHeld {
                        profile: "printed".into(),
                        from: NamedBy::Neither,
                    },
                    title: TitleHeld {
                        title: "work".into(),
                        from: TitleFrom::StreamName,
                    },
                    session: SessionHeld {
                        name: Some("office".into()),
                        from: SessionFrom::Stream,
                    },
                    sessions: vec![],
                    faults: vec![],
                    priority: 10,
                    running: 4,
                    starts: vec![],
                    bound: Some(4),
                    room: Some(0),
                    queue: vec![work],
                    labels: vec![],
                    reserves: Reserves::None,
                    refused: None,
                    view_refused: None,
                    known_as: None,
                    answerer: None,
                    pool: None,
                    threshold: None,
                    past: vec![],
                    controls: vec![],
                    waiting_on_caller: vec![],
                    pool_from: None,
                    holding: vec![],
                },
                StreamStatus {
                    name: "personal".into(),
                    multiplexer: ProfileHeld {
                        profile: "printed".into(),
                        from: NamedBy::Host,
                    },
                    view: ViewHeld {
                        view: View::Terminal,
                        from: NamedBy::Neither,
                    },
                    terminal_app: ProfileHeld {
                        profile: "printed".into(),
                        from: NamedBy::Neither,
                    },
                    title: TitleHeld {
                        title: "personal".into(),
                        from: TitleFrom::StreamName,
                    },
                    session: SessionHeld {
                        name: Some("personal".into()),
                        from: SessionFrom::StreamName,
                    },
                    sessions: vec![],
                    faults: vec![],
                    priority: 0,
                    running: 2,
                    starts: vec![],
                    bound: Some(3),
                    room: Some(1),
                    queue: vec![personal],
                    labels: vec![],
                    reserves: Reserves::None,
                    refused: None,
                    view_refused: None,
                    known_as: None,
                    answerer: None,
                    pool: None,
                    threshold: None,
                    past: vec![],
                    controls: vec![],
                    waiting_on_caller: vec![],
                    pool_from: None,
                    holding: vec![],
                },
                StreamStatus {
                    name: "default".into(),
                    multiplexer: ProfileHeld {
                        profile: "printed".into(),
                        from: NamedBy::Host,
                    },
                    view: ViewHeld {
                        view: View::Terminal,
                        from: NamedBy::Neither,
                    },
                    terminal_app: ProfileHeld {
                        profile: "printed".into(),
                        from: NamedBy::Neither,
                    },
                    title: TitleHeld {
                        title: "default".into(),
                        from: TitleFrom::StreamName,
                    },
                    session: SessionHeld {
                        name: None,
                        from: SessionFrom::Own,
                    },
                    sessions: vec![],
                    faults: vec![],
                    priority: 0,
                    running: 0,
                    starts: vec![],
                    bound: None,
                    room: None,
                    queue: vec![],
                    labels: vec![],
                    reserves: Reserves::None,
                    refused: None,
                    view_refused: None,
                    known_as: None,
                    answerer: None,
                    pool: None,
                    threshold: None,
                    past: vec![],
                    controls: vec![],
                    waiting_on_caller: vec![],
                    pool_from: None,
                    holding: vec![],
                },
            ],
            ..HostStatus::default()
        };
        let w5 = "waiting for room: /r/places/fix--w5's code in work, priority 0, \
                  waits: room, the stream work at its bound of 4";
        let p3 = "waiting for room: /r/places/fix--p3's code in personal, priority 0, \
                  waits: room, the host at its bound of 6";
        assert_eq!(
            host_lines(&host),
            vec![
                "host: 6 agents running of 6, room for 0".to_string(),
                format!("  {w5}"),
                format!("  {p3}"),
                "  stream work, priority 10: 4 agents running of 4, room for 0".to_string(),
                "    its agents open in the session office, the stream's".to_string(),
                "    multiplexer printed (the host's), view terminal (the default), terminal app printed (the default), title \"work\" (the stream's name)".to_string(),
                format!("    {w5}"),
                "  stream personal, priority 0: 2 agents running of 3, room for 1".to_string(),
                "    its agents open in the session personal, the stream's name".to_string(),
                "    multiplexer printed (the host's), view terminal (the default), terminal app printed (the default), title \"personal\" (the stream's name)".to_string(),
                format!("    {p3}"),
                "  stream default, priority 0: 0 agents running, no bound of its own".to_string(),
                "    its agents open in the terminal's own session".to_string(),
                "    multiplexer printed (the host's), view terminal (the default), terminal app printed (the default), title \"default\" (the stream's name)".to_string(),
                "  no caller keeps watch: the places where something is pending settle at each command of flume's that acts".to_string(),
            ]
        );
    }

    #[test]
    fn a_places_base_with_where_it_was_read() {
        let lines: Vec<String> = [
            None,
            Some(BaseFrom::MergeQueue),
            Some(BaseFrom::Origin),
            Some(BaseFrom::NoOrigin),
            Some(BaseFrom::OriginLacks),
        ]
        .into_iter()
        .map(|from| base_words("main", from))
        .collect();
        assert_eq!(
            lines,
            vec![
                "main",
                "main (where its merge queue lands it)",
                "main (at origin)",
                "main (the host's own, the repository having no origin)",
                "main (the host's own, origin holding none)",
            ]
        );
    }

    #[test]
    fn a_places_label() {
        let stream = StreamHeld {
            name: "work".into(),
            from: StreamFrom::Drive,
            selector: None,
            control: None,
        };
        let intent = IntentKey::Launch {
            name: "ship".into(),
            digest: "d1".into(),
        };
        let label = LabelHeld {
            name: "construction".into(),
            from: flume_seams::LabelFrom::HostRepository,
            selector: Some(SelectorMatch {
                repository: Some("acme/acme".into()),
                kind: None,
            }),
        };
        assert_eq!(
            stream_line(&stream, Some(&label), &intent),
            "  stream work (from drive), label construction (from the selector { repository = \"acme/acme\" }), intent ship (from the launch)"
        );
        assert_eq!(
            stream_line(&stream, None, &intent),
            "  stream work (from drive), intent ship (from the launch)"
        );
    }

    /// host-selectors' "A place's stream and label in status" and "A
    /// stream or a label no selector gave", the person's form: each named
    /// by the selector that gave it as TOML writes its match, else by
    /// where it came from.
    #[test]
    fn a_places_stream_and_label_name_their_selectors() {
        let stream = StreamHeld {
            name: "talks".into(),
            from: StreamFrom::HostRepositoryKind,
            selector: Some(SelectorMatch {
                repository: Some("/r".into()),
                kind: Some("research".into()),
            }),
            control: None,
        };
        let label = LabelHeld {
            name: "inception".into(),
            from: flume_seams::LabelFrom::HostKind,
            selector: Some(SelectorMatch {
                repository: None,
                kind: Some("research".into()),
            }),
        };
        let intent = IntentKey::Base {
            repository: "/r".into(),
            base: "main".into(),
            digest: "d1".into(),
        };
        assert_eq!(
            stream_line(&stream, Some(&label), &intent),
            "  stream talks (from the selector { repository = \"/r\", kind = \"research\" }), label inception (from the selector { kind = \"research\" }), intent of /r on main"
        );
        let launched = StreamHeld {
            name: "work".into(),
            from: StreamFrom::Launch,
            selector: None,
            control: None,
        };
        let own = LabelHeld {
            name: "operation".into(),
            from: flume_seams::LabelFrom::Kind,
            selector: None,
        };
        assert!(
            stream_line(&launched, Some(&own), &intent)
                .starts_with("  stream work (from launch), label operation (from kind)"),
            "{}",
            stream_line(&launched, Some(&own), &intent)
        );
    }

    /// live-controls' "The person's form of a moved agent": a place in
    /// `personal`, from the move of its control, whose agent opened in the
    /// session `work` of the stream `work`.
    #[test]
    fn a_moved_agents_stream_line() {
        let stream = StreamHeld {
            name: "personal".into(),
            from: StreamFrom::Move,
            selector: None,
            control: Some("ctl-0003".into()),
        };
        let intent = IntentKey::Base {
            repository: "/r".into(),
            base: "main".into(),
            digest: "d1".into(),
        };
        assert_eq!(
            stream_line(&stream, None, &intent),
            "  stream personal (from the move ctl-0003), intent of /r on main"
        );
        let agent = |opened_in: Option<&str>, from| AgentStatus {
            session: Some(SessionHeld {
                name: Some("work".into()),
                from,
            }),
            stream: opened_in.map(str::to_string),
            ..in_mode(
                "edits",
                Layer::Launch,
                ModeStatus {
                    passed: "edits".into(),
                    entry: None,
                    read_back: true,
                },
            )
        };
        let moved = agent(Some("work"), SessionFrom::StreamName);
        assert_eq!(
            where_line(&moved, "personal", "fix").as_deref(),
            Some("    in the session work, the stream's name, opened in the stream work")
        );
        let named = agent(Some("work"), SessionFrom::StreamKind);
        assert_eq!(
            where_line(&named, "personal", "fix").as_deref(),
            Some("    in the session work (stream work, kind fix), opened in the stream work")
        );
        // An agent that opened in its place's stream, or whose start
        // records none, names no stream of its own.
        for opened_in in [Some("personal"), None] {
            assert_eq!(
                where_line(
                    &agent(opened_in, SessionFrom::StreamName),
                    "personal",
                    "fix"
                )
                .as_deref(),
                Some("    in the session work, the stream's name")
            );
        }
    }

    /// streams' "A place of an attached drive", the person's form: the
    /// place's stream from its drive.
    #[test]
    fn a_drives_stream_line() {
        let stream = StreamHeld {
            name: "vpp".into(),
            from: StreamFrom::Drive,
            selector: None,
            control: None,
        };
        let intent = IntentKey::Base {
            repository: "/r".into(),
            base: "main".into(),
            digest: "d1".into(),
        };
        assert_eq!(
            stream_line(&stream, None, &intent),
            "  stream vpp (from drive), intent of /r on main"
        );
    }

    /// place-status's "A priority's source in the person's form": a
    /// priority named with its source, and one of zero from its launch
    /// named not at all.
    #[test]
    fn a_priority_with_its_source() {
        let at = |priority, from, control: Option<&str>| PlaceStatus {
            priority,
            priority_from: PriorityHeld {
                from,
                control: control.map(str::to_string),
            },
            ..a_place()
        };
        let facts = |place: &PlaceStatus| {
            place_lines(place)
                .into_iter()
                .find(|line| line.starts_with("  branch "))
                .unwrap_or_default()
        };
        assert!(
            facts(&at(7, PriorityFrom::Caller, None))
                .ends_with(", priority 7 (from a caller's change)"),
            "{}",
            facts(&at(7, PriorityFrom::Caller, None))
        );
        assert!(
            facts(&at(9, PriorityFrom::Control, Some("c-1")))
                .ends_with(", priority 9 (from the live control c-1)"),
            "{}",
            facts(&at(9, PriorityFrom::Control, Some("c-1")))
        );
        let zero = facts(&at(0, PriorityFrom::Launch, None));
        assert!(!zero.contains("priority"), "{zero}");
    }

    /// place-status's "The input in the person's form": a place whose
    /// brief has two lines and whose parameters lie in a file gives the
    /// brief's first line and the file.
    #[test]
    fn a_places_input_lines() {
        let place = PlaceStatus {
            brief: Some("Mend the parser.\nIt drops the last field.".into()),
            params: Some("/d/places/1/fix--one/params".into()),
            ..a_place()
        };
        let lines = place_lines(&place);
        for line in [
            "  brief: Mend the parser.",
            "  parameters: /d/places/1/fix--one/params",
        ] {
            assert!(lines.contains(&line.to_string()), "{lines:?}");
        }
        assert!(
            !lines.iter().any(|line| line.contains("It drops")),
            "{lines:?}"
        );
        let bare = place_lines(&a_place());
        assert!(
            !bare
                .iter()
                .any(|line| line.starts_with("  brief:") || line.starts_with("  parameters:")),
            "{bare:?}"
        );
    }

    /// place-status's "Rules in the person's form": a place with two rules
    /// gives them on one line in the launch's order, and one with none gives
    /// no such line.
    #[test]
    fn a_places_rules_line() {
        let place = PlaceStatus {
            context_left_out: vec!["code: goals, since nobody gives it".into()],
            rules: vec!["b-rule@2".into(), "a-rule@1".into()],
            ..a_place()
        };
        let lines = place_lines(&place);
        assert!(
            lines.contains(&"  rules: b-rule@2, a-rule@1".to_string()),
            "{lines:?}"
        );
        assert!(
            lines.contains(&"  starts without code: goals, since nobody gives it".to_string()),
            "{lines:?}"
        );
        let bare = place_lines(&a_place());
        assert!(!bare.iter().any(|line| line.contains("rules:")), "{bare:?}");
        assert!(
            !bare.iter().any(|line| line.contains("without")),
            "{bare:?}"
        );
    }

    /// place-status's "A stage's reason in the person's form": a code stage
    /// that its kind has wait gives its caller's retry after `waits:`, and one waiting its
    /// turn how many stages ahead of it can start.
    #[test]
    fn a_stages_waits_in_the_persons_form() {
        let code = |state, waits| StageStatus {
            name: "code".into(),
            state,
            starts: 0,
            end: None,
            refused_part: None,
            refused_setting: None,
            conversation: false,
            group: None,
            answers: vec![],
            hibernates: false,
            hibernate_after: None,
            hibernated: None,
            resumes: vec![],
            round: None,
            waits: Some(waits),
        };
        let held = PlaceStatus {
            stages: vec![code(
                StageState::WaitingOnCaller,
                StageWait::Caller {
                    words: Some("its kind has code wait for its caller".into()),
                    since: Some(60),
                },
            )],
            ..a_place()
        };
        let turn = PlaceStatus {
            stages: vec![code(
                StageState::WaitingForRoom,
                StageWait::Host {
                    wants: RoomWanted::Turn { ahead: 2 },
                    since: Some(60),
                },
            )],
            ..a_place()
        };
        for (place, line) in [
            (
                &held,
                "  stage code: waiting_on_caller, started 0 times\n    waits: its caller's retry, as its kind says",
            ),
            (
                &turn,
                "  stage code: waiting_for_room, started 0 times\n    waits: its turn, 2 stages ahead of it can start",
            ),
        ] {
            let lines = place_lines(place).join("\n");
            assert!(lines.contains(line), "{lines}");
        }
    }

    /// streams' "A stream's waiting stages in the person's form": under the
    /// stream, its queue's stage and then its stage that waits on its caller, each with
    /// `waits:` and its reason.
    #[test]
    fn a_streams_waiting_stages_in_the_persons_form() {
        let queued = Queued {
            place: flume_seams::PlaceId::new("/r/places/fix--two"),
            stage: "code".into(),
            stream: "work".into(),
            label: None,
            priority: 0,
            since: Some(90),
            wants: RoomWanted::Stream {
                stream: "work".into(),
                bound: 1,
            },
        };
        let held = CallerWait {
            place: flume_seams::PlaceId::new("/r/places/fix--one"),
            stage: "code".into(),
            label: Some("operation".into()),
            priority: 2,
            waits: StageWait::Caller {
                words: Some("its kind has code wait for its caller".into()),
                since: Some(60),
            },
        };
        let work = StreamStatus {
            name: "work".into(),
            multiplexer: ProfileHeld {
                profile: "printed".into(),
                from: NamedBy::Host,
            },
            view: ViewHeld {
                view: View::Terminal,
                from: NamedBy::Neither,
            },
            terminal_app: ProfileHeld {
                profile: "printed".into(),
                from: NamedBy::Neither,
            },
            title: TitleHeld {
                title: "work".into(),
                from: TitleFrom::StreamName,
            },
            session: SessionHeld {
                name: Some("work".into()),
                from: SessionFrom::StreamName,
            },
            sessions: vec![],
            faults: vec![],
            priority: 0,
            running: 1,
            starts: vec![],
            bound: Some(1),
            room: Some(0),
            queue: vec![queued],
            labels: vec![],
            reserves: Reserves::None,
            refused: None,
            view_refused: None,
            known_as: None,
            answerer: None,
            pool: None,
            threshold: None,
            past: vec![],
            controls: vec![],
            waiting_on_caller: vec![held],
            pool_from: None,
            holding: vec![],
        };
        let host = HostStatus {
            streams: vec![work],
            ..HostStatus::default()
        };
        let lines = host_lines(&host);
        assert_eq!(
            lines[4..6],
            [
                "    waiting for room: /r/places/fix--two's code in work, priority 0, waits: room, the stream work at its bound of 1".to_string(),
                "    waiting on its caller: /r/places/fix--one's code in work as operation, priority 2, waits: its caller's retry, as its kind says".to_string(),
            ],
            "{lines:?}"
        );
    }

    /// host-queue's "Each reason in the person's form": each entry of the
    /// queue gives its place, stage, stream, label and priority, then
    /// `waits:` and the one reason that holds it.
    #[test]
    fn each_reason_in_the_persons_form() {
        let entry = |wants| Queued {
            place: flume_seams::PlaceId::new("/r/places/fix--one"),
            stage: "code".into(),
            stream: "work".into(),
            label: Some("construction".into()),
            priority: 3,
            since: Some(5),
            wants,
        };
        let reasons = [
            RoomWanted::Conversation {
                processes: vec![flume_seams::LiveProcess {
                    pid: 4242,
                    started: 9000,
                }],
                unread: None,
            },
            RoomWanted::Context {
                source: "boom".into(),
                why: "it exited 2:\nno claim has the name a-rule".into(),
                set_in: None,
            },
            RoomWanted::Paused {
                stream: "work".into(),
                drive: "local".into(),
                control: "ctl-1".into(),
            },
            RoomWanted::Stream {
                stream: "work".into(),
                bound: 5,
            },
            RoomWanted::KeptFree {
                stream: "work".into(),
                labels: vec!["operation".into()],
            },
            RoomWanted::Host { bound: Some(4) },
            RoomWanted::Pool {
                pool: "work".into(),
                until: Some(7200),
            },
            RoomWanted::Turn { ahead: 2 },
            RoomWanted::Turn { ahead: 0 },
        ];
        let lines: Vec<String> = reasons
            .into_iter()
            .map(|wants| queued_line(&entry(wants)))
            .collect();
        let head = "waiting for room: /r/places/fix--one's code in work as construction, priority 3, waits:";
        assert_eq!(
            lines,
            [
                "its conversation, which process 4242 still runs",
                "the text of its context that boom gives, which flume could not read: it exited 2: no claim has the name a-rule",
                "a pause, the live control ctl-1 paused the stream work for the drive local's places",
                "room, the stream work at its bound of 5",
                "room, the stream work's room left, held reserved for operation",
                "room, the host at its bound of 4",
                "an account, none of the pool work usable, the soonest free at 7200",
                "its turn, 2 stages ahead of it can start",
                "its turn, no stage ahead of it, so the next settle starts it",
            ]
            .map(|reason| format!("{head} {reason}"))
        );
    }

    /// host-queue's "The person's form": why a source could not be asked
    /// stands on the entry's one line, though the command's words stood on
    /// two.
    #[test]
    fn an_unasked_source_in_the_persons_form() {
        let line = queued_line(&Queued {
            place: flume_seams::PlaceId::new("/r/places/plan--one"),
            stage: "propose".into(),
            stream: "work".into(),
            label: None,
            priority: 0,
            since: Some(5),
            wants: RoomWanted::Context {
                source: "boom".into(),
                why: "/opt/bin/boom: it exited 2:\n  no store for the drive\n".into(),
                set_in: Some(".config/flume.toml".into()),
            },
        });
        assert!(
            line.ends_with(
                "waits: the text of its context that boom, set in .config/flume.toml, gives, which flume could not read: /opt/bin/boom: it exited 2: no store for the drive"
            ),
            "{line}"
        );
        assert_eq!(line.lines().count(), 1, "{line}");
    }

    /// place-status's "The person's form": what a start was given for an
    /// entry of its context stands on a line of its own, whole.
    #[test]
    fn a_starts_context_line() {
        let value = format!(
            "boom {{\"of\":\"repository\"}}: boom rules, 113446 characters, sha256:{}",
            "0a".repeat(32)
        );
        let agent = with_own(&[("context.2", Layer::Repository, &value, None)], None);
        let lines = agent_lines(&agent, "work", "change");
        let line = format!("    context.2 = {value} (from repository)");
        assert!(lines.contains(&line), "{lines:?}");
    }

    /// command-line's "A start for a person": each session's two prompts, then
    /// each message, and the line on secrets only where one is hidden.
    #[test]
    fn what_a_start_was_given_in_the_persons_form() {
        use flume_core::{MessageGiven, SessionGiven};
        let part = |of, source: &str, version: Option<&str>| PartHeld {
            of,
            source: source.into(),
            version: version.map(str::to_string),
            at: (0, 1),
        };
        let session = |resume, standing: Option<&str>, text: &str| SessionGiven {
            resume,
            started_at: 0,
            standing: standing.map(str::to_string),
            standing_not_kept: resume == 1,
            text: text.into(),
            parts: match resume {
                0 => vec![
                    part(PromptKind::Standing, "boom", None),
                    part(PromptKind::Prompt, "kind", Some("3")),
                    part(PromptKind::Prompt, "brief", None),
                    part(PromptKind::Prompt, "kind", Some("3")),
                ],
                _ => vec![],
            },
            sent_at: (resume == 0).then_some(0),
        };
        let message = |kind, from: Option<&str>, words: &str, read_at| MessageGiven {
            kind,
            at: 60,
            from: from.map(str::to_string),
            words: words.into(),
            read_at,
        };
        let mut given = StartGiven {
            place: flume_seams::PlaceId::new("/r/places/fix--one"),
            stage: "code".into(),
            start: 2,
            secrets_hidden: true,
            sessions: vec![
                session(0, Some("Every rule."), "Mend it."),
                session(1, None, "Go on."),
            ],
            messages: vec![
                message(MessageKind::Message, Some("ops"), "Hurry.", None),
                message(MessageKind::Typed, None, "The lexer.", Some(60)),
            ],
        };
        let at = "1970-01-01T00:0";
        let due = [
            "Secrets are hidden here. The agent got the whole text.".to_string(),
            format!("start 2 of /r/places/fix--one's code, {at}0:00Z"),
            "its standing prompt:".into(),
            "(made of: boom)".into(),
            "Every rule.".into(),
            format!("its first prompt, sent {at}0:00Z:"),
            "(made of: kind 3, brief)".into(),
            "Mend it.".into(),
            format!("resume 1 of start 2, {at}0:00Z"),
            "an older Flume started it and kept no standing prompt of it".into(),
            "its first prompt, never sent:".into(),
            "Go on.".into(),
            format!("a message from ops, {at}1:00Z, which the agent has not read:"),
            "Hurry.".into(),
            format!("typed in its terminal, {at}1:00Z, read {at}1:00Z:"),
            "The lexer.".into(),
        ];
        let shown = person(&Answer::Given(given.clone()));
        assert_eq!(shown.trim_end(), due.join("\n"));
        given.secrets_hidden = false;
        let shown = person(&Answer::Given(given));
        assert_eq!(shown.trim_end(), due[1..].join("\n"));
    }

    /// command-line's "For a person": the standing prompt ahead of the
    /// prompt, and the prompt alone where there is none.
    #[test]
    fn the_standing_prompt_in_the_persons_form() {
        let answer = |standing: Option<&str>| Answer::Prompt {
            place: flume_seams::PlaceId::new("/r/places/plan--one"),
            stage: "propose".into(),
            text: "Plan it.".into(),
            standing: standing.map(str::to_string),
        };
        let prompt = "the prompt /r/places/plan--one's propose would be sent:\nPlan it.";
        assert_eq!(
            person(&answer(Some("Every rule."))).trim_end(),
            format!(
                "the standing prompt /r/places/plan--one's propose would start with:\nEvery rule.\n{prompt}"
            )
        );
        assert_eq!(person(&answer(None)).trim_end(), prompt);
    }

    #[test]
    fn a_streams_labels() {
        let research = Queued {
            place: flume_seams::PlaceId::new("/r/places/research--one"),
            stage: "work".into(),
            stream: "work".into(),
            label: None,
            priority: 0,
            since: Some(5),
            wants: RoomWanted::KeptFree {
                stream: "work".into(),
                labels: vec!["operation".into()],
            },
        };
        let deploy = Queued {
            place: flume_seams::PlaceId::new("/r/places/deploy--two"),
            label: Some("operation".into()),
            wants: RoomWanted::Stream {
                stream: "work".into(),
                bound: 5,
            },
            ..research.clone()
        };
        let stream = |name: &str, bound, reserves, refused: Option<&str>| StreamStatus {
            name: name.into(),
            multiplexer: ProfileHeld {
                profile: "printed".into(),
                from: NamedBy::Host,
            },
            view: ViewHeld {
                view: View::Terminal,
                from: NamedBy::Neither,
            },
            terminal_app: ProfileHeld {
                profile: "printed".into(),
                from: NamedBy::Neither,
            },
            title: TitleHeld {
                title: name.into(),
                from: TitleFrom::StreamName,
            },
            session: SessionHeld {
                name: Some(name.into()),
                from: SessionFrom::StreamName,
            },
            sessions: vec![],
            faults: vec![],
            priority: 0,
            running: 5,
            starts: vec![],
            bound,
            room: bound.map(|_| 0),
            queue: vec![],
            labels: vec![flume_core::LabelStatus {
                name: "operation".into(),
                owed: 2,
                reserved: 1,
                reserve: 2,
                keep_free: 1,
                running: 1,
                waiting: 1,
                holding: vec![],
            }],
            reserves,
            refused: refused.map(str::to_string),
            view_refused: None,
            known_as: None,
            answerer: None,
            pool: None,
            threshold: None,
            past: vec![],
            controls: vec![],
            waiting_on_caller: vec![],
            pool_from: None,
            holding: vec![],
        };
        let host = HostStatus {
            streams: vec![
                StreamStatus {
                    queue: vec![research, deploy],
                    ..stream("work", Some(5), Reserves::Held, None)
                },
                stream("personal", None, Reserves::PassedOver, None),
                stream(
                    "nightly",
                    Some(1),
                    Reserves::Held,
                    Some("the label operation of the stream nightly holds 2 reserved of the 1 it is owed, and a label holds reserved no more than it is owed"),
                ),
            ],
            ..HostStatus::default()
        };
        let operation = "    label operation: owed 2, reserved 1, 1 agents running, 1 waiting";
        assert_eq!(
            host_lines(&host)[1..host_lines(&host).len() - 1],
            [
                "  stream work, priority 0: 5 agents running of 5, room for 0".to_string(),
                "    its agents open in the session work, the stream's name".to_string(),
                "    multiplexer printed (the host's), view terminal (the default), terminal app printed (the default), title \"work\" (the stream's name)".to_string(),
                operation.to_string(),
                "    waiting for room: /r/places/research--one's work in work, priority 0, waits: room, the stream work's room left, held reserved for operation".to_string(),
                "    waiting for room: /r/places/deploy--two's work in work as operation, priority 0, waits: room, the stream work at its bound of 5".to_string(),
                "  stream personal, priority 0: 5 agents running, no bound of its own".to_string(),
                "    its agents open in the session personal, the stream's name".to_string(),
                "    multiplexer printed (the host's), view terminal (the default), terminal app printed (the default), title \"personal\" (the stream's name)".to_string(),
                operation.to_string(),
                "    what its labels are owed is passed over: it states no bound".to_string(),
                "  stream nightly, priority 0: 5 agents running of 1, room for 0".to_string(),
                "    its agents open in the session nightly, the stream's name".to_string(),
                "    multiplexer printed (the host's), view terminal (the default), terminal app printed (the default), title \"nightly\" (the stream's name)".to_string(),
                operation.to_string(),
                "    it starts no stage: the label operation of the stream nightly holds 2 reserved of the 1 it is owed, and a label holds reserved no more than it is owed".to_string(),
            ]
        );
    }

    /// streams' "A stream's count lists its starts", the person's form:
    /// each start under the label it started under, a label the stream
    /// gives no share with its own line, and those of no label under `no
    /// label`, so six agents running come with six names
    /// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it,
    /// a-label-is-a-share-of-its-streams-agents-and-nothing-more).
    #[test]
    fn a_streams_starts_under_its_labels() {
        use flume_core::{LabelStatus, StreamStart};
        let start = |place: &str, stage: &str, n: u32, label: Option<&str>| HoldingStart {
            place: flume_seams::PlaceId::new(format!("/r/places/{place}")),
            stage: stage.into(),
            identity: format!("flume:r:{place}:{stage}:{n}"),
            state: StageState::Begun,
            stream: "work".into(),
            label: label.map(str::to_string),
            account: None,
            observation: Observation::lives(),
        };
        let holding = vec![
            start("deploy--a", "work", 1, Some("operation")),
            start("research--c", "work", 2, None),
            start("deploy--b", "work", 1, Some("operation")),
            start("research--d", "work", 1, None),
            start("research--e", "work", 3, None),
            start("research--f", "work", 1, None),
        ];
        let operation = vec![holding[0].clone(), holding[2].clone()];
        let stream = StreamStatus {
            name: "work".into(),
            multiplexer: ProfileHeld {
                profile: "printed".into(),
                from: NamedBy::Host,
            },
            view: ViewHeld {
                view: View::Terminal,
                from: NamedBy::Neither,
            },
            terminal_app: ProfileHeld {
                profile: "printed".into(),
                from: NamedBy::Neither,
            },
            title: TitleHeld {
                title: "work".into(),
                from: TitleFrom::StreamName,
            },
            session: SessionHeld {
                name: Some("work".into()),
                from: SessionFrom::StreamName,
            },
            sessions: vec![],
            faults: vec![],
            priority: 0,
            running: 6,
            starts: holding
                .iter()
                .map(|start| StreamStart {
                    place: start.place.clone(),
                    stage: start.stage.clone(),
                    start: 1,
                    label: start.label.clone(),
                })
                .collect(),
            holding,
            bound: Some(6),
            room: Some(0),
            queue: vec![],
            labels: vec![
                LabelStatus {
                    name: "operation".into(),
                    owed: 1,
                    reserved: 0,
                    reserve: 1,
                    keep_free: 0,
                    running: 2,
                    holding: operation,
                    waiting: 0,
                },
                LabelStatus {
                    name: "planning".into(),
                    owed: 2,
                    reserved: 0,
                    reserve: 2,
                    keep_free: 0,
                    running: 0,
                    holding: vec![],
                    waiting: 0,
                },
            ],
            reserves: Reserves::Held,
            refused: None,
            view_refused: None,
            known_as: None,
            answerer: None,
            pool: None,
            threshold: None,
            past: vec![],
            controls: vec![],
            waiting_on_caller: vec![],
            pool_from: None,
        };
        assert_eq!(
            label_lines(&stream),
            [
                "    label operation: owed 1, reserved 0, 2 agents running, 0 waiting",
                "      deploy--a work on no account: lives",
                "      deploy--b work on no account: lives",
                "    label planning: owed 2, reserved 0, 0 agents running, 0 waiting",
                "    no label: 4 agents running",
                "      research--c work on no account: lives",
                "      research--d work on no account: lives",
                "      research--e work on no account: lives",
                "      research--f work on no account: lives",
            ]
        );
        let named = label_lines(&stream)
            .iter()
            .filter(|line| line.starts_with("      "))
            .count();
        assert_eq!(named, 6, "six agents running come with six names");
        let unshared = StreamStatus {
            starts: vec![],
            holding: vec![start("deploy--night", "work", 1, Some("nightly"))],
            running: 1,
            labels: vec![],
            reserves: Reserves::None,
            ..stream
        };
        assert_eq!(
            label_lines(&unshared),
            [
                "    label nightly, which the stream gives no share: 1 agents running",
                "      deploy--night work on no account: lives",
            ]
        );
    }

    /// The host-queue spec's scenario "A stream's starts by label": the
    /// stream `build` with six starts, two under `operation` and four under
    /// none, on its pool's `work-1` and `work-2`
    /// (a-start-holds-room-only-while-its-agent-lives).
    #[test]
    fn a_streams_starts_are_given_under_their_labels() {
        use flume_core::{HoldingAccount, LabelStatus};
        use flume_seams::{Doing, Said};
        let start = |kind: &str, name: &str, label: Option<&str>, account: &str| HoldingStart {
            place: flume_seams::PlaceId::new(format!("/r/places/{kind}--{name}")),
            stage: "work".into(),
            identity: format!("flume:r:{kind}--{name}:work:1"),
            state: StageState::Begun,
            stream: "build".into(),
            label: label.map(str::to_string),
            account: Some(HoldingAccount {
                pool: "work".into(),
                name: account.into(),
            }),
            observation: Observation::Lives {
                doing: Some(Doing::Working),
                said: Some(Said {
                    started: Reading::Yes,
                    received: Reading::Yes,
                    asking: Reading::No,
                }),
            },
        };
        let holding = vec![
            start("deploy", "d1", Some("operation"), "work-1"),
            start("deploy", "d2", Some("operation"), "work-2"),
            start("research", "r1", None, "work-1"),
            start("research", "r2", None, "work-1"),
            start("research", "r3", None, "work-2"),
            start("research", "r4", None, "work-2"),
        ];
        let on = |account: &str| -> Vec<HoldingStart> {
            holding
                .iter()
                .filter(|start| start.account.as_ref().is_some_and(|on| on.name == account))
                .cloned()
                .collect()
        };
        let stream = StreamStatus {
            name: "build".into(),
            multiplexer: ProfileHeld {
                profile: "printed".into(),
                from: NamedBy::Host,
            },
            view: ViewHeld {
                view: View::Terminal,
                from: NamedBy::Neither,
            },
            terminal_app: ProfileHeld {
                profile: "printed".into(),
                from: NamedBy::Neither,
            },
            title: TitleHeld {
                title: "build".into(),
                from: TitleFrom::StreamName,
            },
            session: SessionHeld {
                name: Some("build".into()),
                from: SessionFrom::StreamName,
            },
            sessions: vec![],
            faults: vec![],
            priority: 0,
            running: 6,
            starts: vec![],
            holding: holding.clone(),
            bound: Some(6),
            room: Some(0),
            queue: vec![],
            labels: vec![LabelStatus {
                name: "operation".into(),
                owed: 2,
                reserved: 0,
                reserve: 2,
                keep_free: 0,
                running: 2,
                holding: holding[..2].to_vec(),
                waiting: 0,
            }],
            reserves: Reserves::Held,
            refused: None,
            view_refused: None,
            known_as: None,
            answerer: None,
            pool: Some("work".into()),
            threshold: None,
            past: vec![],
            controls: vec![],
            waiting_on_caller: vec![],
            pool_from: None,
        };
        let account = |name: &str| flume_core::AccountStatus {
            name: name.into(),
            program: "agent".into(),
            running: 3,
            holding: on(name),
            bound: Some(3),
            spent_until: None,
            spent_unread: None,
            spent_window: None,
            reading: None,
            usage_unread: None,
            past: None,
            home: None,
            home_unread: None,
        };
        let host = HostStatus {
            running: 6,
            holding: holding.clone(),
            streams: vec![stream],
            pools: vec![PoolStatus {
                name: "work".into(),
                strategy: Strategy::FillFirst,
                threshold: 100,
                accounts: vec![account("work-1"), account("work-2")],
            }],
            ..HostStatus::default()
        };
        let lines = host_lines(&host);
        let from = |first: &str| {
            lines
                .iter()
                .position(|line| line == first)
                .unwrap_or_else(|| panic!("no line {first}: {lines:#?}"))
        };
        let label = from("    label operation: owed 2, reserved 0, 2 agents running, 0 waiting");
        assert_eq!(
            lines[label..label + 8],
            [
                "    label operation: owed 2, reserved 0, 2 agents running, 0 waiting",
                "      deploy--d1 work on work/work-1: lives, working",
                "      deploy--d2 work on work/work-2: lives, working",
                "    no label: 4 agents running",
                "      research--r1 work on work/work-1: lives, working",
                "      research--r2 work on work/work-1: lives, working",
                "      research--r3 work on work/work-2: lives, working",
                "      research--r4 work on work/work-2: lives, working",
            ],
            "{lines:#?}"
        );
        let work_1 = from("    work-1 (agent): 3 agents running of 3");
        assert_eq!(
            lines[work_1 + 1],
            "      holding deploy--d1 work, research--r1 work, research--r2 work"
        );
        let work_2 = from("    work-2 (agent): 3 agents running of 3");
        assert_eq!(
            lines[work_2 + 1],
            "      holding deploy--d2 work, research--r3 work, research--r4 work"
        );
        let unpooled = HoldingStart {
            account: None,
            ..holding[2].clone()
        };
        assert_eq!(
            holding_line(&unpooled),
            "      research--r1 work on no account: lives, working"
        );
    }

    /// A stream's threshold in the person's form: under vpp, after its
    /// display and before its labels, its threshold on its pool and each
    /// account past it; a stream with no pool, that its agents run under
    /// no account; and nothing for a stream stating none
    /// (a-stream-may-hold-its-own-threshold-below-its-pools).
    #[test]
    fn a_streams_threshold_in_the_persons_form() {
        let stream = |name: &str, pool: Option<&str>, threshold, past| StreamStatus {
            name: name.into(),
            multiplexer: ProfileHeld {
                profile: "printed".into(),
                from: NamedBy::Host,
            },
            view: ViewHeld {
                view: View::Terminal,
                from: NamedBy::Neither,
            },
            terminal_app: ProfileHeld {
                profile: "printed".into(),
                from: NamedBy::Neither,
            },
            title: TitleHeld {
                title: name.into(),
                from: TitleFrom::StreamName,
            },
            session: SessionHeld {
                name: Some(name.into()),
                from: SessionFrom::StreamName,
            },
            sessions: vec![],
            faults: vec![],
            priority: 0,
            running: 0,
            starts: vec![],
            bound: None,
            room: None,
            queue: vec![],
            labels: vec![flume_core::LabelStatus {
                name: "operation".into(),
                owed: 0,
                reserved: 0,
                reserve: 0,
                keep_free: 0,
                running: 0,
                waiting: 0,
                holding: vec![],
            }],
            reserves: Reserves::None,
            refused: None,
            view_refused: None,
            known_as: None,
            answerer: None,
            pool: pool.map(str::to_string),
            threshold,
            past,
            controls: vec![],
            waiting_on_caller: vec![],
            pool_from: None,
            holding: vec![],
        };
        let host = HostStatus {
            streams: vec![
                stream(
                    "vpp",
                    Some("weyland"),
                    Some(60),
                    vec![flume_core::AccountPast {
                        account: "work-1".into(),
                        window: "five_hour".into(),
                        until: 61_200,
                    }],
                ),
                stream("weyland", Some("weyland"), None, vec![]),
                stream("nightly", None, Some(60), vec![]),
            ],
            ..HostStatus::default()
        };
        let display = |name: &str| {
            format!("    multiplexer printed (the host's), view terminal (the default), terminal app printed (the default), title \"{name}\" (the stream's name)")
        };
        let label = "    label operation: owed 0, reserved 0, 0 agents running, 0 waiting";
        let lines = host_lines(&host);
        let at = |line: &str| {
            lines
                .iter()
                .position(|held| held == line)
                .unwrap_or_else(|| panic!("no line {line:?} in {lines:#?}"))
        };
        let vpp = at(&display("vpp"));
        assert_eq!(
            lines[vpp..vpp + 4],
            [
                display("vpp"),
                "    threshold 60% on the pool weyland".to_string(),
                "      work-1 past it in five_hour until 61200".to_string(),
                label.to_string(),
            ]
        );
        let weyland = at(&display("weyland"));
        assert_eq!(lines[weyland + 1], label, "weyland states no threshold");
        let nightly = at(&display("nightly"));
        assert_eq!(
            lines[nightly..nightly + 3],
            [
                display("nightly"),
                "    threshold 60%, its agents under no account".to_string(),
                label.to_string(),
            ]
        );
    }

    /// A local layer that is not taken stands first in status, once, with
    /// its file, line and key, and goes with the fault.
    #[test]
    fn a_local_layer_left_out_stands_at_the_top() {
        let status = |left_out: Option<LeftOut>| {
            person(&Answer::Status {
                places: vec![],
                host: HostStatus {
                    configuration: HostConfiguration {
                        local: match left_out {
                            Some(_) => LocalLayer::NotTaken {
                                keys: vec!["host.agents".into()],
                                fault: None,
                            },
                            None => LocalLayer::Taken,
                        },
                        left_out,
                        ..HostConfiguration::default()
                    },
                    ..HostStatus::default()
                },
                repositories: vec![],
            })
        };
        let said = status(Some(LeftOut {
            file: Some("/c/flume/config.local.toml".into()),
            faults: vec![LocalFault {
                line: Some(4),
                key: Some("host.agents".into()),
                words: "the local layer may not set it".into(),
            }],
        }));
        assert!(
            said.starts_with(
                "The host's local layer is not taken: flume runs by the managed layer alone \
                 until /c/flume/config.local.toml is right\n  \
                 Line 4, host.agents: the local layer may not set it\n"
            ),
            "{said}"
        );
        assert_eq!(said.matches("not taken").count(), 1, "{said}");
        assert!(!status(None).contains("not taken"));
    }

    #[test]
    fn the_hosts_local_layer() {
        let value = |key: &str, value: &str, layer| ConfigValue {
            key: key.into(),
            value: value.into(),
            layer,
        };
        let values = vec![
            value(
                "pools.work.accounts[0].env.TOKEN",
                "<set>",
                ConfigLayer::Managed,
            ),
            value("streams.work.max_agents", "3", ConfigLayer::Local),
            value("streams.work.pool", "\"work\"", ConfigLayer::Managed),
            value("streams.work.priority", "30", ConfigLayer::Local),
        ];
        let lines = |configuration: HostConfiguration| configuration_lines(&configuration);
        assert_eq!(
            lines(HostConfiguration {
                local: LocalLayer::Taken,
                values: values.clone(),
                passed_over: vec![flume_seams::PinnedKey {
                    key: "streams.work.bound".into(),
                    pin: "streams.work".into(),
                }],
                left_out: None,
            }),
            vec![
                "  the host's local layer is taken, setting:".to_string(),
                "    streams.work.max_agents = 3".to_string(),
                "    streams.work.priority = 30".to_string(),
                "    streams.work.bound passed over: the managed layer pins streams.work"
                    .to_string(),
            ]
        );
        assert_eq!(
            lines(HostConfiguration {
                local: LocalLayer::Taken,
                values: values[..1].to_vec(),
                passed_over: vec![],
                left_out: None,
            }),
            vec!["  the host's local layer is taken, setting nothing".to_string()]
        );
        assert_eq!(
            lines(HostConfiguration {
                local: LocalLayer::NotTaken {
                    keys: vec!["pools.work".into(), "streams.work.pool".into()],
                    fault: None,
                },
                values: values.clone(),
                passed_over: vec![],
                left_out: None,
            }),
            vec!["  the host's local layer is not taken: it sets pools.work, streams.work.pool, which the local layer may not set".to_string()]
        );
        assert_eq!(
            lines(HostConfiguration {
                local: LocalLayer::NotTaken {
                    keys: vec![],
                    fault: Some("expected `=` at line 2".into()),
                },
                values: values.clone(),
                passed_over: vec![],
                left_out: None,
            }),
            vec!["  the host's local layer is not taken: expected `=` at line 2".to_string()]
        );
        assert_eq!(
            lines(HostConfiguration::default()),
            Vec::<String>::new(),
            "a host with no local file"
        );
    }

    #[test]
    fn readiness_gives_each_steps_outcome_and_a_failed_steps_last_lines() {
        let step = |step: &str, passed, words: &str| ReadyStep {
            step: step.into(),
            passed,
            words: words.into(),
        };
        let built: String = (1..=30)
            .map(|line| format!("\u{1b}[1;32mbuilding {line}\u{1b}[0m\n"))
            .collect();
        let failed = format!(
            "{built}\u{1b}]8;;https://example.org\u{7}a link\u{1b}]8;;\u{7}\n\
             fetching 50%\rfetching 100%\r\n\n\
             \u{1b}[31merror:\u{1b}[0m the lockfile is stale  \n"
        );
        let readiness = Readiness {
            steps: vec![
                step("toolchain", true, &built),
                step("moon setup", false, &failed),
            ],
        };
        let mut expected = vec![
            "  readiness toolchain: passed".to_string(),
            "  readiness moon setup: failed".to_string(),
        ];
        expected.extend((24..=30).map(|line| format!("    building {line}")));
        expected.extend([
            "    a link".to_string(),
            "    fetching 100%".to_string(),
            "    error: the lockfile is stale".to_string(),
        ]);
        assert_eq!(readiness_lines(&readiness), expected);
        let silent = Readiness {
            steps: vec![step("toolchain", false, "\u{1b}[0m\n\n")],
        };
        assert_eq!(
            readiness_lines(&silent),
            vec!["  readiness toolchain: failed".to_string()]
        );
    }

    /// place-status's "A place that is not set up".
    #[test]
    fn a_place_that_is_not_set_up_says_so_once() {
        let words = "not set up: its kind runs no agent";
        let said = |not_set_up: Option<&str>| {
            let place = PlaceStatus {
                not_set_up: not_set_up.map(str::to_string),
                ..a_place()
            };
            let lines = place_lines(&place);
            let said = |line: &&String| **line == format!("  {words}");
            lines.iter().filter(said).count()
        };
        assert_eq!((said(None), said(Some(words))), (0, 1));
    }

    #[test]
    fn a_wait_on_readiness_leaves_its_words_to_the_readiness_lines() {
        let held = WaitingOn {
            act: flume_seams::Act::Retry,
            stage: Some("code".into()),
            why: Waits::KindWaits,
            since: Some(54_000),
            words: Some("its kind has code wait for its caller".into()),
            open_until: None,
            closed: None,
            cut_off_by: None,
        };
        assert_eq!(
            waiting_line(&held, false),
            "  waits on its caller to retry code (kind_waits) since 54000: its kind has code wait for its caller"
        );
        let unready = WaitingOn {
            stage: Some("construct".into()),
            why: Waits::Unready,
            words: Some("moon setup: \u{1b}[1mbuilding 1\u{1b}[0m\nerror: stale".into()),
            ..held
        };
        assert_eq!(
            waiting_line(&unready, true),
            "  waits on its caller to retry construct (unready) since 54000, stalled"
        );
    }

    #[test]
    fn a_wait_on_a_dialog_gives_its_lines_beneath() {
        let dialog = WaitingOn {
            act: Act::Answer,
            stage: Some("talk".into()),
            why: Waits::Dialog,
            since: Some(54_000),
            words: Some(
                "New MCP server found in .mcp.json: docs\n\u{1b}[1m\u{276f} 1. Use this and all future MCP servers\u{1b}[0m"
                    .into(),
            ),
            open_until: None,
            closed: None,
            cut_off_by: None,
        };
        assert_eq!(
            waiting_line(&dialog, false),
            "  waits on a person to answer the dialog its agent shows in talk (dialog) since 54000:\n    New MCP server found in .mcp.json: docs\n    \u{276f} 1. Use this and all future MCP servers"
        );
    }

    fn listed(repository: &str, name: &str, stage: Option<&str>, rest: &[&str]) -> Listed {
        let line = std::iter::once(name)
            .chain(stage)
            .chain(rest.iter().copied())
            .collect::<Vec<_>>()
            .join(" · ");
        Listed {
            place: PlaceId::new(format!("{repository}/places/{name}")),
            repository: repository.into(),
            name: name.into(),
            title: None,
            kind: "fix@1".into(),
            stage: stage.map(str::to_string),
            state: rest[0].into(),
            waits_on: None,
            kept: None,
            line,
        }
    }

    fn stream_listed(stream: &str, runs: Option<SessionRuns>, line: &str) -> StreamListed {
        StreamListed {
            stream: stream.into(),
            session: SessionHeld {
                name: Some(stream.into()),
                from: SessionFrom::StreamName,
            },
            multiplexer: ProfileHeld {
                profile: "mux".into(),
                from: NamedBy::Neither,
            },
            uncarried: runs
                .is_none()
                .then(|| format!("the stream {stream} names no terminal profile flume carries")),
            runs,
            sessions: vec![],
            line: line.into(),
        }
    }

    /// A stream of each answer runs gives, and one whose multiplexer
    /// names no profile, as the core words their lines.
    fn every_stream() -> Vec<StreamListed> {
        let named = |name: &str| name.to_string();
        vec![
            stream_listed(
                "madswan",
                Some(SessionRuns::Runs {
                    name: named("madswan"),
                }),
                "madswan · session madswan · runs",
            ),
            stream_listed(
                "swancloud",
                Some(SessionRuns::NotRunning {
                    name: named("swancloud"),
                }),
                "swancloud · session swancloud · not running",
            ),
            stream_listed(
                "work",
                Some(SessionRuns::NoPart {
                    reason: named("the terminal holds no session"),
                }),
                "work · no session",
            ),
            stream_listed(
                "office",
                Some(SessionRuns::Unread {
                    reason: named("the terminal did not answer"),
                }),
                "office · session office · not read",
            ),
            stream_listed("trial", None, "trial · session trial · no profile for cmux"),
        ]
    }

    #[test]
    fn the_list_by_repository_then_the_streams() {
        // Each repository's path on a line of its own, its places' lines
        // under it, then the streams', each indented by two spaces, every
        // line the answer's own
        // (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
        let list = Answer::List {
            places: vec![
                listed(
                    "/code/flume",
                    "change--list",
                    Some("construct"),
                    &["working"],
                ),
                listed(
                    "/code/flume",
                    "chore--rename",
                    None,
                    &["landed", "kept by release"],
                ),
                listed(
                    "/code/boomdrive",
                    "change--records",
                    Some("construct"),
                    &["held", "waits on its caller"],
                ),
            ],
            streams: every_stream(),
        };
        assert_eq!(
            person(&list),
            "/code/flume\n  change--list · construct · working\n  chore--rename · landed · kept by \
             release\n/code/boomdrive\n  change--records · construct · held · waits on its \
             caller\nstreams\n  madswan · session madswan · runs\n  swancloud · session swancloud \
             · not running\n  work · no session\n  office · session office · not read\n  trial · \
             session trial · no profile for cmux"
        );
    }

    /// command-line's "A title beside the name".
    #[test]
    fn a_listed_places_title_stands_beside_its_name_where_there_is_room() {
        let place = Listed {
            title: Some("A settle reads each place once".into()),
            ..listed("/r", "fix--one", Some("code"), &["working"])
        };
        let whole = "  fix--one · A settle reads each place once · code · working";
        let long = whole.chars().count();
        assert_eq!(listed_line(&place, None), whole);
        assert_eq!(listed_line(&place, Some(long)), whole);
        let cut = listed_line(&place, Some(long - 10));
        assert_eq!(cut, "  fix--one · A settle reads each… · code · working");
        assert!(cut.chars().count() <= long - 10);
        for narrow in [long - 19, 10, 0] {
            assert_eq!(
                listed_line(&place, Some(narrow)),
                "  fix--one · code · working",
                "{narrow}"
            );
        }
        let untitled = listed("/r", "fix--one", Some("code"), &["working"]);
        assert_eq!(listed_line(&untitled, None), "  fix--one · code · working");
    }

    #[test]
    fn a_host_with_no_places_lists_none_then_its_streams() {
        // A host with no places prints `no places`, then its streams.
        let list = Answer::List {
            places: vec![],
            streams: vec![stream_listed(
                "default",
                Some(SessionRuns::NoPart {
                    reason: "the terminal holds no session".into(),
                }),
                "default · no session",
            )],
        };
        assert_eq!(person(&list), "no places\nstreams\n  default · no session");
    }

    #[test]
    fn the_attached_answer_for_a_person() {
        // The host, its account and the cloud's origin on one line, a line
        // for each drive by its name and id, and the file.
        let attached = Answer::Attached {
            host: "hst-1".into(),
            account: "acct-1".into(),
            cloud: "https://cloud.example".into(),
            drives: vec![
                flume_core::AttachedDrive {
                    id: "drv-1".into(),
                    name: Some("atlas".into()),
                },
                flume_core::AttachedDrive {
                    id: "drv-2".into(),
                    name: None,
                },
            ],
            file: "/home/me/.config/flume/accounts/acct-1/host.toml".into(),
            name: Some("studio-agents".into()),
            same_name: None,
        };
        let printed =
            "attached hst-1 to acct-1 at https://cloud.example as studio-agents\n  drive \
             atlas (drv-1)\n  drive drv-2\nwrote /home/me/.config/flume/accounts/acct-1/host.toml";
        assert_eq!(person(&attached), printed);

        // host-attachment's "The name of the host that this computer was":
        // one line more, with what to do.
        let mut twice = attached;
        if let Answer::Attached { same_name, .. } = &mut twice {
            *same_name = Some("hst-0".into());
        }
        assert_eq!(
            person(&twice),
            format!("{printed}\nthe account acct-1 holds the name studio-agents twice, for hst-0 too, which this computer was until now: remove hst-0 on the account's page")
        );
    }

    #[test]
    fn a_clone_is_printed_with_its_copies() {
        // The address and the folder, then each copy's line as status
        // prints it; or that the host keeps no clone of it.
        let atlas = Answer::CloneRead(flume_core::CloneStatus {
            repository: "acme/atlas".into(),
            folder: Some("/clones/acme/atlas".into()),
            fetched: Some("2026-12-12T10:00:00Z".into()),
            copies: Some(CopiesStatus::Read(vec![flume_core::CopyStatus {
                remote: "origin".into(),
                began: Some("2026-12-12T10:00:00Z".into()),
                ended: Some("2026-12-12T10:00:02Z".into()),
                refused: None,
                age: Some(180),
            }])),
        });
        assert_eq!(
            person(&atlas),
            "acme/atlas: /clones/acme/atlas\n  copy of origin: fetched 3m ago, at \
             2026-12-12T10:00:00Z"
        );
        let gone = Answer::CloneRead(flume_core::CloneStatus {
            repository: "acme/gone".into(),
            folder: None,
            fetched: None,
            copies: None,
        });
        assert_eq!(person(&gone), "acme/gone: no clone on this host");
    }

    #[test]
    fn words_as_a_terminal_draws_them() {
        assert_eq!(
            plain("\u{1b}(B\u{1b}7a\u{8}\u{1b}]0;title\u{1b}\\b\u{1b}[?25l\tc\r\n"),
            "ab\tc\r\n"
        );
    }

    #[test]
    fn a_word_as_the_json_spells_it() {
        assert_eq!(word(json!("not_ready")), "not_ready");
        assert_eq!(word(json!({"live": {}})), "live");
        assert_eq!(
            word(json!({"over": {"over": "done"}})),
            r#"over {"over":"done"}"#
        );
    }
}
