//! Version 1 of flume's store's schema, read through weir's own reader:
//! each event with its one permission and the fields it requires
//! (a-stores-schema-holds-one-file-for-each-event-with-its-permission).

use std::path::PathBuf;
use weir_schema::{check_schema, read_schema, Event, Form};

fn version_one() -> Vec<Event> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema");
    let tree = read_schema(&dir).unwrap_or_else(|error| panic!("the schema: {error}"));
    let schema = check_schema(&tree, Form::Store).unwrap_or_else(|refusals| {
        let lines: Vec<String> = refusals.iter().map(ToString::to_string).collect();
        panic!("weir refuses the schema:\n{}", lines.join("\n"))
    });
    let numbers: Vec<u32> = schema
        .versions
        .iter()
        .map(|version| version.number)
        .collect();
    assert_eq!(numbers, [1], "the schema's versions");
    schema
        .versions
        .into_iter()
        .next()
        .expect("version 1")
        .events
}

/// The fields an event's file requires.
fn required(event: &Event) -> Vec<&str> {
    event.schema["required"]
        .as_array()
        .map(|required| required.iter().filter_map(|name| name.as_str()).collect())
        .unwrap_or_default()
}

#[test]
fn version_one_holds_each_event_with_its_permission() {
    let events = version_one();
    let named = |name: &str| {
        events
            .iter()
            .find(|event| event.name == name)
            .unwrap_or_else(|| panic!("version 1 holds no {name}"))
    };
    // Design 3's events of a place: its requests, `EffectBegun`, the
    // outcome of each side effect with `EffectFailed`, and what flume read
    // of the world, each committed by flume host under its permission.
    let requests = [
        "LaunchAsked",
        "RetryAsked",
        "StopAsked",
        "FinishAsked",
        "DropAsked",
        "DoneAsked",
        "HibernateAsked",
        "ResumeAsked",
        "TidyAsked",
        "AnswerGiven",
        "MessageAsked",
        "HoldAsked",
        "PriorityAsked",
        "NeedsSaid",
    ];
    // Each side effect's outcome names its effect's key; an outcome that
    // also ends an act with no effect begun names it where one was.
    let outcomes = [
        "WordsHanded",
        "OutcomeConfirmed",
        "FixLaunched",
        "BranchClosed",
        "TidyEnded",
        "EffectFailed",
    ];
    let outcomes_where_begun = [
        "PlaceMade",
        "ReadinessRan",
        "AgentStarted",
        "AgentNotOpened",
        "AgentClosed",
        "Submitted",
        "CluesShown",
        "BranchOpened",
        "FixRefused",
    ];
    // The facts of an act or a reading, each its own.
    let facts = [
        "PlaceTidied",
        "PromptReceived",
        "EndRecorded",
        "SubmissionDecided",
        "ForecastRead",
        "ChartTicked",
        "ChartWordsRead",
        "AccountMoved",
        "StartUnsettled",
        "StartUncarried",
        "WaitOpened",
        "WaitEnded",
        "WaitMarked",
        "WaitingRead",
        "RoleUnwoken",
        "FixEnded",
        "PlaceGone",
        "PlaceRemoved",
        "WorkOver",
        "PlaceKept",
        "TidiedPending",
        "TraceEnded",
        "CheckoutsMoved",
        "StartRefused",
        "RoomAwaited",
        "RoomRead",
        "RoomCarryCleared",
        "StageRequeued",
        "AgentGone",
        "AgentDialog",
        "AgentReady",
        "PromptSent",
        "TrustAnswered",
        "BatchHanded",
        "AgentAsking",
        "HeadMoved",
        "AgentQuiet",
        "AgentPastLimit",
        "StageStuck",
        "AgentLost",
        "AgentNeverBegun",
        "StageEndRead",
        "StageEnded",
        "StageStopped",
        "StageOnHold",
        "StagesUnreached",
        "SentBack",
        "FailureRead",
        "HoldLifted",
        "AnswerTaken",
        "AnswerClaimed",
        "AnswerClaimLet",
        "AgentAnswered",
        "MessageOffered",
        "MessageTakenBack",
        "MessageUntaken",
        "MessageTaken",
        "HandingMarked",
        "PlaceStalled",
        "SubmissionUnread",
        "SubmissionRead",
        "LandingRefused",
        "LandingRetaken",
        "SubmissionTaken",
        "SubmissionDue",
        "SubmissionWaits",
        "HibernationStopped",
        "AgentHibernating",
        "HibernationRefused",
        "AgentHibernated",
        "SessionLetGo",
        "SessionEnded",
        "SessionLeftInPane",
    ];
    let mut expected: Vec<(&str, &str, &[&str])> = vec![];
    for name in requests {
        expected.push((name, "fw.host.report", &["place", "lease", "at", "request"]));
    }
    expected.push((
        "EffectBegun",
        "fw.host.report",
        &["place", "lease", "at", "effect"],
    ));
    for name in outcomes {
        expected.push((name, "fw.host.report", &["place", "lease", "at", "effect"]));
    }
    for name in outcomes_where_begun.into_iter().chain(facts) {
        expected.push((name, "fw.host.report", &["place", "lease", "at"]));
    }
    expected.extend([
        (
            "LaunchOffered",
            "fw.launch.offer",
            &["launch", "lease", "expires_at"][..],
        ),
        (
            "LeaseTaken",
            "fw.host.report",
            &["launch", "lease", "place"],
        ),
        (
            "LaunchDeclined",
            "fw.host.report",
            &["launch", "lease", "host", "lacks", "at"],
        ),
        ("LiveControlAsked", "fw.hosts.manage", &["id", "control"]),
        ("LiveControlAnswered", "fw.host.report", &["id", "done"]),
    ]);
    // The events the compare step made are gone, and so is the catch-all
    // reading that held a place's state whole.
    for gone in [
        "PlaceLaunched",
        "PlacePhaseChanged",
        "StageChanged",
        "QuestionAsked",
        "QuestionAnswered",
        "AgentRead",
        "AgentRecorded",
        "ChartSessionsRecorded",
        "HoldLapsed",
    ] {
        assert!(
            events.iter().all(|event| event.name != gone),
            "version 1 still holds {gone}"
        );
    }
    let mut names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    names.sort_unstable();
    let mut listed: Vec<&str> = expected.iter().map(|(name, _, _)| *name).collect();
    listed.sort_unstable();
    assert_eq!(names, listed, "version 1's events");
    for (name, permission, fields) in expected {
        let event = named(name);
        assert_eq!(
            event.permission.as_deref(),
            Some(permission),
            "{name}'s permission"
        );
        assert_eq!(event.event_name(), format!("v1.{name}"));
        let required = required(event);
        for field in fields {
            assert!(required.contains(field), "{name} requires no {field}");
        }
    }
}

#[test]
fn each_file_of_the_schema_is_built_in() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema/v1");
    let mut on_disk: Vec<(String, String)> = std::fs::read_dir(&dir)
        .expect("version 1's folder")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .map(|file| {
            let text = std::fs::read_to_string(dir.join(&file)).expect("the file");
            (file, text)
        })
        .collect();
    on_disk.sort();
    let mut built_in: Vec<(String, String)> = flume_events::schema::FILES
        .iter()
        .map(|held| (held.file.to_string(), held.text.to_string()))
        .collect();
    built_in.sort();
    assert_eq!(built_in, on_disk);
    for name in flume_events::Event::NAMES {
        assert!(flume_events::schema::event_schema(name).is_some(), "{name}");
    }
}
