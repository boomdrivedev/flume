//! The common agent profile over the entries of every program herdr
//! starts but Claude Code: its command, the parts it builds, and what its
//! entry cannot pass
//! (flume-runs-every-program-its-terminal-can-start-under-a-profile).

use flume::profiles::agent::common::Common;
use flume::profiles::agent::programs::{entry, PROGRAMS};
use flume_seams::*;
use std::collections::BTreeMap;
use std::path::Path;

const BINARY: &str = "/opt/flume/bin/flume";

fn amp() -> Common {
    Common::new(entry("amp").expect("amp's entry"), Path::new(BINARY))
}

fn identity() -> Identity {
    Identity {
        repository: "/r".into(),
        place: "fix--one".into(),
        stage: "code".into(),
        start: 1,
        resume: 0,
    }
}

fn place() -> PlaceRef {
    PlaceRef {
        repository: "/r".into(),
        location: "/r/places/fix--one".into(),
        branch: "fix/one".into(),
        base: "main".into(),
        drive: local_drive(),
    }
}

fn command(common: &Common, program: &str, env: &BTreeMap<String, String>) -> AgentCommand {
    common.command(
        "/state/fix--one",
        &Settings {
            program: Some(program.into()),
            ..Settings::default()
        },
        None,
        None,
        &BTreeMap::new(),
        &flume_seams::Held::default(),
        None,
        env,
        &place(),
        &identity(),
        &Secret("s3".into()),
        "mend it",
    )
}

/// The agent-programs spec's scenario "amp's command".
#[test]
fn the_common_profile_gives_amps_command() {
    let env = BTreeMap::from([("AMP_HOME".to_string(), "/scratch/amp-1".to_string())]);
    let command = command(&amp(), "amp", &env);
    assert_eq!(command.program, "amp");
    assert!(command.args.is_empty(), "{:?}", command.args);
    assert!(command.prompt_args.is_empty(), "{:?}", command.prompt_args);
    assert_eq!(command.kind.as_deref(), Some("amp"));
    assert_eq!(command.folder_trust, None);
    assert!(command.files.is_empty());
    assert_eq!(
        command.env,
        BTreeMap::from([
            ("AMP_HOME".to_string(), "/scratch/amp-1".to_string()),
            ("FLUME_AGENT".to_string(), identity().to_string()),
            ("FLUME_SECRET".to_string(), "s3".to_string()),
            ("FLUME_PLACE".to_string(), "/r/places/fix--one".to_string()),
            ("FLUME_STAGE".to_string(), "code".to_string()),
        ])
    );
    let way = amp().stop_short(&identity());
    assert!(
        way.contains(&format!("`{BINARY} needs \"<words>\"`"))
            && way.contains(&format!("`{BINARY} needs --found \"<words>\"`")),
        "{way}"
    );
    assert!(amp()
        .stop_short_to()
        .contains(&format!("`{BINARY} needs --to")));
    // A path a shell would split is quoted.
    let spaced = Common::new(entry("amp").expect("amp"), Path::new("/opt/my flume/flume"));
    assert!(
        spaced
            .stop_short(&identity())
            .contains("`'/opt/my flume/flume' needs"),
        "{}",
        spaced.stop_short(&identity())
    );
    // A program named by its path runs by that path.
    let by_path = command_by_path();
    assert_eq!(by_path.program, "/opt/amp/bin/amp");
    assert_eq!(by_path.kind.as_deref(), Some("amp"));
}

fn command_by_path() -> AgentCommand {
    command(&amp(), "/opt/amp/bin/amp", &BTreeMap::new())
}

/// The agent-programs spec's scenario "Nothing read of amp".
#[test]
fn the_common_profile_builds_no_part() {
    let amp = amp();
    let (folder, agent) = ("/state/fix--one", identity());
    assert_eq!(amp.parts().degraded(), Part::ALL.to_vec());
    assert_eq!(amp.started(folder, &agent), Reading::Unknown);
    assert_eq!(amp.received(folder, &agent, "mend it"), Received::Unknown);
    assert_eq!(amp.asking(folder, &agent), Reading::Unknown);
    assert_eq!(amp.own_work(folder, &agent), Reading::Unknown);
    assert_eq!(amp.spent(folder, &agent), Spent::Unknown);
    assert_eq!(amp.windows(folder, &agent), Windows::Unknown);
    assert!(matches!(
        amp.live(folder, &agent, &[]),
        Live::Unknown { .. }
    ));
    assert_eq!(amp.last_words(folder, &agent), None);
    assert_eq!(amp.conversation(folder, &agent), None);
    assert_eq!(amp.send_back(), Offered::NotOffered);
    assert_eq!(amp.on_quiet(), Offered::NotOffered);
    assert_eq!(amp.guard(folder, &agent), Guarded::NotOffered);
    assert!(matches!(
        amp.post(folder, &agent, "flume: 1 waits"),
        flume_seams::Posted::NotReached { .. }
    ));
    assert_eq!(
        amp.carry(folder, &agent, &BTreeMap::new()),
        Carry::NotOffered
    );
    assert_eq!(amp.reports_windows(), Offered::NotOffered);
    assert_eq!(amp.mode_read_back(), Offered::NotOffered);
    assert_eq!(amp.reserved(), vec![]);
    assert!(amp
        .own(&BTreeMap::from([("x".to_string(), serde_json::json!(1))]))
        .is_err());
    assert_eq!(amp.own(&BTreeMap::new()), Ok(()));
}

/// The agent-programs spec's scenario "An entry of name and kind".
#[test]
fn the_common_profile_refuses_what_its_entry_cannot_pass() {
    for program in PROGRAMS.iter().filter(|program| program.name != "claude") {
        let common = Common::new(program, Path::new(BINARY));
        let named = format!("`{}`", program.name);
        for refused in [
            common.model("opus"),
            common.effort("high"),
            common.mode(&ModeEntry::Flume(Mode::Edits)).map(|_| ()),
        ] {
            let words = refused.expect_err(program.name);
            assert!(words.contains(&named), "{words}");
        }
        assert_eq!(common.kind(), Some(program.kind));
        // The one way an entry gives today.
        let way = match program.name {
            "codex" => MemoriesWay::Switched,
            _ => MemoriesWay::NotPassed,
        };
        assert_eq!(common.memories(), way, "{}", program.name);
    }
    assert_eq!(
        amp().model("opus"),
        Err("the entry for `amp` names no way to give it a model".into())
    );
}

/// The agent-programs spec's scenarios "Off" and "On" of "Codex's memories
/// follow memories", and that a start where no layer says is off.
#[test]
fn codex_is_given_memories_on_or_off() {
    let codex = Common::new(entry("codex").expect("codex's entry"), Path::new(BINARY));
    let args = |memories: Option<Memories>| {
        let settings = Settings {
            memories,
            ..Settings::default()
        };
        codex
            .command(
                "/state/fix--one",
                &settings,
                None,
                None,
                &BTreeMap::new(),
                &Held::default(),
                None,
                &BTreeMap::new(),
                &place(),
                &identity(),
                &Secret("s3".into()),
                "mend it",
            )
            .args
    };
    let off = [
        "--disable",
        "memories",
        "-c",
        "memories.use_memories=false",
        "-c",
        "memories.generate_memories=false",
    ];
    assert_eq!(args(Some(Memories::Off)), off);
    assert_eq!(args(None), off);
    assert_eq!(
        args(Some(Memories::Program)),
        [
            "--enable",
            "memories",
            "-c",
            "memories.use_memories=true",
            "-c",
            "memories.generate_memories=true",
        ]
    );
}
