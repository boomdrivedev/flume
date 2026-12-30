//! flume's store's schema, read through weir's own reader: each event of
//! each version with its one permission and the fields it requires
//! (a-stores-schema-holds-one-file-for-each-event-with-its-permission).

use crate::pinned;
use weir_schema::{check_schema, read_schema, Event, Form};

/// The events of version `number` of the schema, as weir reads it whole.
fn version(number: u32) -> Vec<Event> {
    let dir = pinned::DRIVE.pinned().unwrap_or_else(|why| panic!("{why}"));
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
    assert_eq!(
        numbers,
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        "the schema's versions"
    );
    schema
        .versions
        .into_iter()
        .find(|version| version.number == number)
        .unwrap_or_else(|| panic!("version {number}"))
        .events
}

fn version_one() -> Vec<Event> {
    version(1)
}

/// The number of each version folder of the pinned copy, rising.
fn folders() -> Vec<u32> {
    let schema = pinned::DRIVE.pinned().unwrap_or_else(|why| panic!("{why}"));
    let mut versions: Vec<u32> = std::fs::read_dir(&schema)
        .expect("the schema's folder")
        .filter_map(|entry| {
            let name = entry.expect("an entry").file_name();
            name.to_str()?.strip_prefix('v')?.parse().ok()
        })
        .collect();
    versions.sort_unstable();
    versions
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
    let expected: [(&str, &str, &[&str]); 16] = [
        (
            "PlaceLaunched",
            "boomdrive.host.report",
            &["place", "lease"],
        ),
        ("PlaceEnded", "boomdrive.host.report", &["place", "lease"]),
        (
            "StageStarted",
            "boomdrive.host.report",
            &["run_id", "place", "lease"],
        ),
        ("StageEnded", "boomdrive.host.report", &["run_id", "lease"]),
        (
            "QuestionAsked",
            "boomdrive.host.report",
            &["place", "lease"],
        ),
        (
            "QuestionAnswered",
            "boomdrive.host.report",
            &["place", "lease", "question"],
        ),
        (
            "QuestionHeld",
            "boomdrive.host.report",
            &["place", "lease", "question", "words", "by"],
        ),
        (
            "QuestionHoldEnded",
            "boomdrive.host.report",
            &["place", "lease", "question", "at"],
        ),
        (
            "QuestionMovesChanged",
            "boomdrive.host.report",
            &["place", "lease", "question", "moves"],
        ),
        (
            "QuestionWordsChanged",
            "boomdrive.host.report",
            &["place", "lease", "question", "words"],
        ),
        (
            "LaunchOffered",
            "boomdrive.launch.offer",
            &["launch", "lease", "expires_at"],
        ),
        (
            "LeaseTaken",
            "boomdrive.host.report",
            &["launch", "lease", "place"],
        ),
        (
            "LiveControlAsked",
            "boomdrive.hosts.manage",
            &["id", "control"],
        ),
        (
            "LiveControlAnswered",
            "boomdrive.host.report",
            &["id", "done"],
        ),
        (
            "MoveMade",
            "boomdrive.rail.answer",
            &["id", "place", "lease", "question"],
        ),
        (
            "MoveAnswered",
            "boomdrive.host.report",
            &["id", "place", "lease"],
        ),
    ];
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
    assert!(
        !required(named("StageEnded")).contains(&"place"),
        "StageEnded requires a place"
    );
    for gone in [
        "PlacePhaseChanged",
        "PlaceRemoved",
        "StageChanged",
        "EndRecorded",
    ] {
        assert!(
            events.iter().all(|event| event.name != gone),
            "version 1 still holds {gone}"
        );
    }
}

#[test]
fn version_two_holds_a_failed_runs_end_alone() {
    let events = version(2);
    let names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    assert_eq!(names, ["StageEnded"]);
    assert_eq!(
        events[0].permission.as_deref(),
        Some("boomdrive.host.report")
    );
}

/// drive-store-schema's "Version 3's events and their permission": version
/// 3 holds a place's launch with its stream and priority, a change of its
/// priority, and a wait for room's begin and end, each reported by the host
/// and each naming its place and lease; versions 1 and 2 keep the events
/// they held (flumes-store-records-each-wait-for-room-and-each-priority,
/// a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it).
#[test]
fn version_three_holds_each_event_with_its_permission() {
    let events = version(3);
    let mut names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "PlaceLaunched",
            "PlacePriorityChanged",
            "RoomWaitBegan",
            "RoomWaitEnded"
        ]
    );
    for event in &events {
        let name = &event.name;
        assert_eq!(
            event.permission.as_deref(),
            Some("boomdrive.host.report"),
            "{name}'s permission"
        );
        assert_eq!(event.event_name(), format!("v3.{name}"));
        let required = required(event);
        for field in ["place", "lease"] {
            assert!(required.contains(&field), "{name} requires no {field}");
        }
    }
    assert_eq!(version_one().len(), 16, "version 1's events");
    let two: Vec<String> = version(2).into_iter().map(|event| event.name).collect();
    assert_eq!(two, ["StageEnded"], "version 2's events");
}

/// drive-store-schema's "Version 4's events and their permission": version
/// 4 holds a delivery's four events, each reported by the host and each
/// requiring `format`, none naming a place or a lease; versions 1, 2 and 3
/// keep the events they held
/// (a-deliverys-records-name-four-formats,
/// a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it).
#[test]
fn version_four_holds_a_deliverys_four_events() {
    let events = version(4);
    let mut names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["Confirmation", "Delivery", "Handover", "Known"]);
    for event in &events {
        let name = &event.name;
        assert_eq!(
            event.permission.as_deref(),
            Some("boomdrive.host.report"),
            "{name}'s permission"
        );
        assert_eq!(event.event_name(), format!("v4.{name}"));
        let required = required(event);
        assert!(required.contains(&"format"), "{name} requires no format");
        let properties = event.schema["properties"]
            .as_object()
            .unwrap_or_else(|| panic!("{name}'s properties"));
        for field in ["place", "lease", "number"] {
            assert!(!properties.contains_key(field), "{name} names {field}");
        }
    }
    assert_eq!(version_one().len(), 16, "version 1's events");
    let two: Vec<String> = version(2).into_iter().map(|event| event.name).collect();
    assert_eq!(two, ["StageEnded"], "version 2's events");
    let mut three: Vec<String> = version(3).into_iter().map(|event| event.name).collect();
    three.sort_unstable();
    assert_eq!(
        three,
        [
            "PlaceLaunched",
            "PlacePriorityChanged",
            "RoomWaitBegan",
            "RoomWaitEnded"
        ],
        "version 3's events"
    );
}

/// drive-store-schema's "Version 5's event and its permission": version 5
/// holds `LaunchDeclined` alone, reported by the host and naming no place;
/// versions 1, 2, 3 and 4 keep the events they held
/// (a-launch-is-offered-only-to-hosts-that-can-take-it,
/// a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it).
#[test]
fn version_five_holds_a_hosts_decline() {
    let events = version(5);
    let names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    assert_eq!(names, ["LaunchDeclined"]);
    let declined = &events[0];
    assert_eq!(
        declined.permission.as_deref(),
        Some("boomdrive.host.report"),
        "LaunchDeclined's permission"
    );
    assert_eq!(declined.event_name(), "v5.LaunchDeclined");
    let properties = declined.schema["properties"]
        .as_object()
        .expect("LaunchDeclined's properties");
    assert!(
        !properties.contains_key("place"),
        "LaunchDeclined names place"
    );
    assert!(!required(declined).contains(&"place"));
    assert_eq!(version_one().len(), 16, "version 1's events");
    let two: Vec<String> = version(2).into_iter().map(|event| event.name).collect();
    assert_eq!(two, ["StageEnded"], "version 2's events");
    let mut three: Vec<String> = version(3).into_iter().map(|event| event.name).collect();
    three.sort_unstable();
    assert_eq!(
        three,
        [
            "PlaceLaunched",
            "PlacePriorityChanged",
            "RoomWaitBegan",
            "RoomWaitEnded"
        ],
        "version 3's events"
    );
    let mut four: Vec<String> = version(4).into_iter().map(|event| event.name).collect();
    four.sort_unstable();
    assert_eq!(
        four,
        ["Confirmation", "Delivery", "Handover", "Known"],
        "version 4's events"
    );
}

/// drive-store-schema's "The spoken versions and the maker of a move":
/// flume writes each version whose folder the pinned copy holds, the
/// version of a delivery's events and that of a decline among them, and
/// the events that name their maker are the two moves, the signed one and a
/// member's message, each by its field `by`, which its schema requires
/// (a-tool-builds-each-schema-only-from-its-pinned-set,
/// flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds,
/// an-event-that-names-its-maker-is-pushed-by-its-maker).
#[test]
fn the_store_as_the_cloud_speaks_it() {
    assert_eq!(flume_events::VERSIONS, folders().as_slice());
    assert_eq!(flume_events::DELIVERIES, 4);
    assert!(flume_events::VERSIONS.contains(&flume_events::DELIVERIES));
    assert_eq!(flume_events::DECLINES, 10);
    assert!(flume_events::VERSIONS.contains(&flume_events::DECLINES));
    assert_eq!(
        flume_events::MAKERS,
        [
            ("v1.MoveMade", "by"),
            ("v9.MoveSigned", "by"),
            ("v10.MoveMade", "by"),
            ("v10.MemberMessageSent", "by")
        ]
    );
    for (name, field) in flume_events::MAKERS {
        let (number, event) = name
            .strip_prefix('v')
            .and_then(|rest| rest.split_once('.'))
            .unwrap_or_else(|| panic!("{name} is no v<N>.<Name>"));
        let number: u32 = number.parse().expect("a version's number");
        let events = version(number);
        let file = events
            .iter()
            .find(|held| held.name == event)
            .unwrap_or_else(|| panic!("the schema holds no {name}"));
        assert!(
            required(file).contains(field),
            "{name}'s schema requires no {field}"
        );
    }
}

/// drive-store-schema's "The makers held to the definition": the makers
/// are the field `by` of each move, of `v9.MoveSigned` and of
/// `v10.MemberMessageSent`, and the check
/// of the makers' events as read answers nothing
/// (an-event-that-names-its-maker-is-pushed-by-its-maker,
/// a-reader-names-each-event-by-its-stores-generated-definition).
#[test]
fn the_makers_are_held_to_the_definition() {
    assert_eq!(
        flume_events::MAKERS,
        [
            ("v1.MoveMade", "by"),
            ("v9.MoveSigned", "by"),
            ("v10.MoveMade", "by"),
            ("v10.MemberMessageSent", "by")
        ]
    );
    let read: Vec<&str> = flume_events::MAKERS.iter().map(|(name, _)| *name).collect();
    assert_eq!(flume_events::unclassed(&read, &[]), Vec::<&str>::new());
}

/// drive-store-schema's "The versions and the names": the versions that
/// flume-events gives are the version folders of the pinned copy, 1 to 10,
/// and its names are `v<N>.<Name>` of each file of each version but its shared
/// definitions, by version and then by name, as weir's generator writes
/// them
/// (each-stores-events-have-one-schema-and-one-generator).
#[test]
fn the_schemas_versions_and_names_are_weirs() {
    let schema = pinned::DRIVE.pinned().unwrap_or_else(|why| panic!("{why}"));
    let versions = folders();
    assert_eq!(versions, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    assert_eq!(flume_events::VERSIONS, versions.as_slice());
    let mut names = vec![];
    for version in versions {
        let mut files: Vec<String> = std::fs::read_dir(schema.join(format!("v{version}")))
            .expect("a version's folder")
            .filter_map(|entry| {
                let file = entry.expect("an entry").file_name();
                let event = file.to_str()?.strip_suffix(".schema.json")?;
                (event != "shared").then(|| event.to_string())
            })
            .collect();
        files.sort_unstable();
        names.extend(files.iter().map(|event| format!("v{version}.{event}")));
    }
    assert_eq!(flume_events::NAMES, names.as_slice());
    assert_eq!(flume_events::Event::NAMES, flume_events::NAMES);
    for name in [
        "v3.PlaceLaunched",
        "v3.PlacePriorityChanged",
        "v3.RoomWaitBegan",
        "v3.RoomWaitEnded",
        "v4.Confirmation",
        "v4.Delivery",
        "v4.Handover",
        "v4.Known",
        "v5.LaunchDeclined",
        "v6.ReadingTaken",
        "v7.LaunchOffered",
        "v8.StageStarted",
        "v9.MoveSigned",
    ] {
        assert!(flume_events::NAMES.contains(&name), "{name}");
    }
}

/// The events of version 10, as the design of the change
/// `flume-decides-each-change-of-a-place-in-one-function` lists them, the two
/// of a place's amendments, a launch's offer and its decline, and those of an
/// elaboration and of a member.
const TEN: [&str; 77] = [
    "AccountChanged",
    "AgentDialogClosed",
    "AgentDialogOpened",
    "AgentOpened",
    "AgentStarted",
    "AmendmentKept",
    "AmendmentReceived",
    "AnswerReceived",
    "BaseMergeEnded",
    "BaseMergeQueued",
    "BaseRevisionChanged",
    "BranchHeadMoved",
    "CheckoutAdded",
    "CheckoutMoveFailed",
    "CheckoutMoved",
    "ConversationCarryFailed",
    "DecisionAnswered",
    "ElaborationCloseRequested",
    "ExternalCallFinished",
    "ExternalCallStarted",
    "FinishRequested",
    "FixEnded",
    "FixLaunched",
    "LandingRefused",
    "LaunchDeclined",
    "LaunchOffered",
    "MemberMessageAnswered",
    "MemberMessageSent",
    "MergeForecastChanged",
    "MoveApplied",
    "MoveClaimed",
    "MoveMade",
    "PlaceCleanedUp",
    "PlaceEnded",
    "PlaceLaunched",
    "PlacePriorityChanged",
    "PlaceProblemFound",
    "PlaceStreamChanged",
    "PromptReceived",
    "PromptSent",
    "QuestionAnswered",
    "QuestionAsked",
    "QuestionAskedBack",
    "RetryRequested",
    "RoleWakeFailed",
    "RoleWakeFailureEnded",
    "SessionClosed",
    "SessionHibernated",
    "SessionKeptOpen",
    "SessionResumed",
    "SessionWentIdle",
    "SetupStepFinished",
    "StageEnded",
    "StageEntered",
    "StageRecovered",
    "StageSessionAdded",
    "StageStartDelayEnded",
    "StageStartDelayed",
    "StageStartRefused",
    "StageStarted",
    "StageStopped",
    "StageStuck",
    "StageTimeLimitPassed",
    "StartSettingsDiffered",
    "StopRequested",
    "SubmissionBlocked",
    "SubmissionEnded",
    "SubmissionQueued",
    "TransitionApplied",
    "WaitChanged",
    "WaitEnded",
    "WaitOverdue",
    "WaitStarted",
    "WorkBecameReadyToSubmit",
    "WorkSentBack",
    "WorktreeCreated",
    "WorktreeRemoved",
];

/// The events of the computer's own store, version 1, as that design lists
/// them.
const HOST_ONE: [&str; 31] = [
    "AccountRead",
    "AccountSpent",
    "AgentLeft",
    "AgentRead",
    "AgentRecordFound",
    "AgentRegistered",
    "BranchKept",
    "BranchReleased",
    "CheckoutRegistered",
    "CluesShown",
    "ConversationProcessesRead",
    "NotesLaunchEnded",
    "NotesLaunchOwed",
    "NotesRead",
    "OriginAdded",
    "PlaceRegistered",
    "PlaceUnregistered",
    "ProcessTrackingEnded",
    "ProcessTrackingStarted",
    "RepositoriesChanged",
    "ScreenRead",
    "SessionNamed",
    "StageOrdered",
    "StreamDrained",
    "StreamPaused",
    "StreamResumed",
    "TerminalRecordChanged",
    "TerminalRecordRemoved",
    "TerminalUsed",
    "WatchFinished",
    "WatchStarted",
];

/// The JSON of each event file of version `version` of `store`, with the
/// event's name, sorted.
fn event_files(store: pinned::Store, version: u32) -> Vec<(String, serde_json::Value)> {
    let folder = store
        .pinned()
        .unwrap_or_else(|why| panic!("{why}"))
        .join(format!("v{version}"));
    let mut files: Vec<(String, serde_json::Value)> = std::fs::read_dir(&folder)
        .expect("a version's folder")
        .filter_map(|entry| {
            let entry = entry.expect("an entry");
            let name = entry.file_name();
            let event = name.to_str()?.strip_suffix(".schema.json")?;
            if event == "shared" {
                return None;
            }
            let bytes = std::fs::read(entry.path()).expect("an event's file");
            let file = serde_json::from_slice(&bytes).expect("an event's file");
            Some((event.to_string(), file))
        })
        .collect();
    files.sort_by(|a, b| a.0.cmp(&b.0));
    files
}

/// The names of `files`.
fn names(files: &[(String, serde_json::Value)]) -> Vec<&str> {
    files.iter().map(|(name, _)| name.as_str()).collect()
}

/// drive-store-schema's "The events of version 10", and those of the
/// computer's own store beside them: each is of the design's list, with the
/// fields that every event of its store holds.
#[test]
fn version_10_holds_the_designs_events() {
    let lists: [(pinned::Store, u32, &[&str], &[&str]); 2] = [
        (
            pinned::DRIVE,
            10,
            &TEN,
            &["place_id", "launch_id", "lease_number", "cause", "at"],
        ),
        (pinned::HOST, 1, &HOST_ONE, &["cause", "at"]),
    ];
    for (store, version, listed, shared) in lists {
        let files = event_files(store, version);
        assert_eq!(names(&files), listed, "{}", store.schema);
        for (name, file) in &files {
            assert_eq!(file["additionalProperties"], false, "{name} is not closed");
            // Of a launch or a member's message, and of no place. A member's
            // move has no cause.
            let of_no_place = [
                "ElaborationCloseRequested",
                "LaunchDeclined",
                "LaunchOffered",
                "MemberMessageAnswered",
                "MemberMessageSent",
                "MoveMade",
            ]
            .contains(&name.as_str());
            for field in shared.iter().filter(|_| !of_no_place) {
                assert!(
                    file["required"]
                        .as_array()
                        .is_some_and(|held| held.iter().any(|held| held == field)),
                    "{name} requires no {field}"
                );
            }
        }
    }
    let ten: Vec<&str> = flume_events::NAMES
        .iter()
        .filter_map(|name| name.strip_prefix("v10."))
        .collect();
    assert_eq!(ten, TEN);
}

/// drive-store-schema's "The two events of an amendment": the pinned copy
/// holds the amendment whole and the agent that has it, neither of them
/// skippable, and each example comes back from its type as the same JSON.
#[test]
fn the_pinned_store_holds_the_amendments_events() {
    let events = version(10);
    let expected: [(&str, &[&str]); 2] = [
        (
            "AmendmentKept",
            &[
                "place_id",
                "launch_id",
                "lease_number",
                "amendment",
                "cause",
                "at",
            ],
        ),
        (
            "AmendmentReceived",
            &[
                "place_id",
                "launch_id",
                "lease_number",
                "run_id",
                "amendment_id",
                "by",
                "cause",
                "at",
            ],
        ),
    ];
    for (name, fields) in expected {
        let event = events
            .iter()
            .find(|event| event.name == name)
            .unwrap_or_else(|| panic!("version 10 holds no {name}"));
        assert_eq!(event.permission.as_deref(), Some("boomdrive.host.report"));
        assert_eq!(required(event), fields, "{name}'s required fields");
        let full = format!("v10.{name}");
        assert!(!flume_events::SKIPPABLE.contains(&full.as_str()), "{name}");
        let examples = event.schema["examples"].as_array().expect("the examples");
        assert!(!examples.is_empty(), "no example of {name}");
        for example in examples {
            let read = flume_events::Event::read(&full, example.clone())
                .unwrap_or_else(|why| panic!("{example}: {why}"));
            assert_eq!(read.place(), example["place_id"].as_str());
            let written = match &read {
                flume_events::Event::AmendmentKept(kept) => serde_json::to_value(kept),
                flume_events::Event::AmendmentReceived(had) => serde_json::to_value(had),
                other => panic!("{full} reads as {other:?}"),
            };
            assert_eq!(&written.expect("the type writes it"), example);
        }
    }
}

/// drive-store-schema's "The skippable events": a reader that does not know
/// an event of these may pass over it, and stops at every other
/// (each-event-is-critical-unless-its-schema-marks-it-skippable).
#[test]
fn version_10_marks_only_the_designs_events_skippable() {
    assert_eq!(
        flume_events::SKIPPABLE,
        [
            "v10.AccountChanged",
            "v10.BranchHeadMoved",
            "v10.CheckoutMoveFailed",
            "v10.RoleWakeFailed",
            "v10.RoleWakeFailureEnded",
            "v10.StageTimeLimitPassed",
        ]
    );
    assert_eq!(
        flume_events::host::SKIPPABLE,
        ["v1.CluesShown", "v1.ScreenRead", "v1.SessionNamed",]
    );
}

/// host-store-schema's "The path fields": only the schema of the computer's
/// own store has the type `host_path`, and each of its fields that is named
/// for a path is of it.
#[test]
fn only_the_host_schema_types_a_path() {
    for version in folders() {
        for (name, file) in event_files(pinned::DRIVE, version) {
            assert!(
                !file.to_string().contains("host_path"),
                "v{version}.{name} types a path"
            );
        }
    }
    let mut typed = 0;
    for (name, file) in event_files(pinned::HOST, 1) {
        for (field, schema) in file["properties"].as_object().expect("an event's fields") {
            let path = schema.to_string().contains("host_path");
            let named = field == "path" || field.ends_with("_path");
            assert_eq!(path, named, "{name}'s {field}");
            typed += usize::from(path);
        }
    }
    assert_eq!(typed, 10);
}
