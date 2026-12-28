//! The agent seam's scenarios: how an agent is started and what its own
//! record says of it, its guard, stop check and quiet, its account's usage
//! limit and windows, its mode, its own settings and effort, whether its
//! conversation runs, and the carry of a stopped start's conversation
//! (the-agent-seam-answers-from-the-programs-own-record-or-says-unknown),
//! and the parts a profile builds, each answered the lesser way where it
//! builds none
//! (flume-runs-every-program-its-terminal-can-start-under-a-profile).

use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;
use std::collections::BTreeMap;

pub trait AgentHarness {
    type Seam: Agent + ?Sized;

    fn seam(&self) -> &Self::Seam;

    fn place(&self) -> PlaceRef;

    /// The place's own folder beside its held state, where the agent's
    /// program records its session.
    fn folder(&self) -> String;

    /// The agent run with `command` under `identity`, as a terminal runs
    /// it, its session recorded in `folder`.
    fn start(&self, command: &AgentCommand, identity: &Identity, folder: &str);

    /// `text` delivered to the agent as input.
    fn deliver(&self, identity: &Identity, text: &str);

    /// The agent puts a question to a person.
    fn ask(&self, identity: &Identity);

    /// The agent starts own work that runs on without it.
    fn start_own_work(&self, identity: &Identity);

    /// The agent's own record can no longer be read.
    fn hide_record(&self, identity: &Identity);

    /// The agent tries to push its place's branch.
    fn try_push(&self, identity: &Identity);

    /// The agent's last message is `words`.
    fn say_last(&self, identity: &Identity, words: &str);

    /// The agent's turn fails at its account's usage limit, with words the
    /// harness writes naming a reset; the reset by the host's clock.
    fn hit_usage_limit(&self, identity: &Identity) -> Seconds;

    /// The agent begins without the variable `variable` its start
    /// recorded, as the program's own word at its start shows it.
    fn begin_without(&self, identity: &Identity, variable: &str);

    /// The profile's map of modes, as its program's release has it or the
    /// harness scripted it.
    fn modes(&self) -> Modes;

    /// The agent begins in the mode `began` where its start asked
    /// `asked`, as the program's own word at its start shows it.
    fn begin_in(&self, identity: &Identity, asked: &str, began: &str);

    /// The accounts the profile's carry is read against for `earlier`, a
    /// start the harness started whose agent stopped at its account's
    /// usage limit, as the program's release has them or the harness
    /// scripted them; none where the profile offers no carry.
    fn carry_accounts(&self, earlier: &Identity) -> Option<CarryAccounts>;

    /// What the profile's live is read against for two starts the harness
    /// started: `runs`, whose conversation the harness has processes run,
    /// and `unknown`, whose conversation is read where what live reads
    /// cannot be read, as the program's release has them or the harness
    /// scripted them; none where the profile reads no running session.
    fn live_sessions(&self, runs: &Identity, unknown: &Identity) -> Option<LiveSessions>;

    /// How the profile takes its program's own settings, as its program's
    /// release has it or the harness scripted it.
    fn own_way(&self) -> OwnWay;

    /// The own settings `command` passes its program, read as the program
    /// reads them, from a file the command lists, its arguments or its
    /// environment; none where it passes none.
    fn own_passed(&self, command: &AgentCommand) -> Option<BTreeMap<String, serde_json::Value>>;

    /// The words the profile takes as its program's effort and the
    /// variable its program reads over it, as its program's release has
    /// them or the harness scripted them; none of either where it keeps
    /// the seam's defaults.
    fn efforts(&self) -> Efforts;

    /// Whether the profile takes a name as its program's model, as its
    /// program's release has it or the harness scripted it; false where
    /// it keeps the seam's default, refusing every name.
    fn models(&self) -> bool;

    /// The agent's program reports `windows` for its account, taken at
    /// `taken_at` by the host's clock, kept as flume's own part of the
    /// program keeps them.
    fn report_windows(&self, identity: &Identity, taken_at: Seconds, windows: &[UsageWindow]);

    /// The agent's session reports `channel`, a name of the harness's own,
    /// as the channel its program takes lines by, in place of the one it
    /// reported before; nothing where the profile gives none.
    fn report_channel(&self, identity: &Identity, channel: &str);

    /// The channel `channel` that the agent's session reported closes.
    fn close_channel(&self, identity: &Identity, channel: &str);

    /// Each line the agent's program read at `channel` so far, in order.
    fn read_at(&self, identity: &Identity, channel: &str) -> Vec<String>;

    /// Where the profile builds the windows' part, as its program's
    /// release has it or the harness scripted it, the session `identity`,
    /// a start the harness started, reads its windows with; none where the
    /// profile builds no windows.
    fn windows_from(&self, identity: &Identity) -> Option<WindowsFrom>;
}

/// What a profile's windows are read with for an agent: the session its
/// own record names, none where it names none.
#[derive(Clone, Debug, Default)]
pub struct WindowsFrom {
    pub session: Option<String>,
}

/// The words a profile takes as its program's effort, each passed as
/// written, none where it names no way to give one, and the variable its
/// program reads over the effort, none where it names none.
#[derive(Clone, Debug, Default)]
pub struct Efforts {
    pub words: Vec<String>,
    pub variable: Option<&'static str>,
}

/// What a profile's live is read against: the environments under which
/// a start's conversation runs, with the processes that run it, and the
/// environments under which another's cannot be read.
#[derive(Clone, Debug, Default)]
pub struct LiveSessions {
    pub envs: Vec<BTreeMap<String, String>>,
    pub processes: Vec<LiveProcess>,
    pub unreadable: Vec<BTreeMap<String, String>>,
}

/// How a profile takes its program's own settings: whether it passes
/// them, none by the seam's default, and the keys of its program's
/// settings it reserves, each with its owner.
#[derive(Clone, Debug, Default)]
pub struct OwnWay {
    pub takes: bool,
    pub reserved: Vec<Reserved>,
}

/// The accounts a profile's carry is read against: one whose environment
/// reaches a stopped start's conversation, with the session it resumes
/// there, and one whose environment reaches none of it.
#[derive(Clone, Debug, Default)]
pub struct CarryAccounts {
    pub reaches: BTreeMap<String, String>,
    pub session: String,
    pub reaches_none: BTreeMap<String, String>,
}

/// A profile's map of modes: the value each of flume's four it maps to,
/// none for one its program has no setting for, and its program's own
/// values, each passed as written.
#[derive(Clone, Debug, Default)]
pub struct Modes {
    pub four: BTreeMap<Mode, String>,
    pub own: Vec<String>,
}

fn identity(stage: &str) -> Identity {
    Identity {
        repository: "/repository".into(),
        place: "fix--one".into(),
        stage: stage.into(),
        start: 1,
        resume: 0,
    }
}

/// Whether the harness's profile builds `part`: a scenario of a part
/// reads it from the profile only where it does, the parts scenario
/// holding a part it does not build to its lesser answer.
fn builds<H: AgentHarness>(harness: &H, part: Part) -> bool {
    harness.seam().parts().builds(part)
}

fn started<H: AgentHarness>(harness: &H, stage: &str) -> Identity {
    let who = identity(stage);
    let command = harness.seam().command(
        &harness.folder(),
        &Settings::default(),
        None,
        None,
        &BTreeMap::new(),
        &flume_seams::Held::default(),
        None,
        &BTreeMap::new(),
        &harness.place(),
        &who,
        &Secret("secret".into()),
        "begin",
    );
    harness.start(&command, &who, &harness.folder());
    who
}

// ---- the agent seam: a profile unit appends its own scenarios at the list's end ----

pub fn scenarios<H: AgentHarness>() -> Vec<Scenario<H>> {
    vec![
        Scenario {
            name: "agent: command starts the agent in its place under its identity and secret",
            cites: &["88", "29", "32", "33"],
            run: command_carries_identity_and_secret::<H>,
        },
        Scenario {
            name: "agent: the command carries the standing prompt whole",
            cites: &["28", "29"],
            run: the_command_carries_the_standing_prompt_whole::<H>,
        },
        Scenario {
            name: "agent: received reads the prompt from the agent's own record",
            cites: &["89", "38"],
            run: received_reads_the_record::<H>,
        },
        Scenario {
            name: "agent: asking and own work are read from the record",
            cites: &["90", "91", "37", "31"],
            run: asking_and_own_work::<H>,
        },
        Scenario {
            name: "agent: what the record does not give is unknown",
            cites: &["93", "31"],
            run: unknown_when_the_record_cannot_say::<H>,
        },
        Scenario {
            name: "agent: the one way to stop short is given for every prompt, the same at every start of a stage",
            cites: &["92", "28", "41", "141"],
            run: the_way_to_stop_short::<H>,
        },
        Scenario {
            name: "agent: the guard refuses a push and reports it",
            cites: &["116", "108", "I3"],
            run: the_guard_reports::<H>,
        },
        Scenario {
            name: "agent: send-back, on-quiet and the mode read back say whether the program offers them, as its parts say",
            cites: &["115", "121", "110", "161", "174"],
            run: what_the_program_offers::<H>,
        },
        Scenario {
            name: "agent: the readings read the start's record in the place's folder, and nothing in another",
            cites: &["128", "93", "77"],
            run: the_folder_handed_to_the_readings::<H>,
        },
        Scenario {
            name: "agent: started reads the agent's own word that it started under its identity",
            cites: &["135", "35", "93", "128"],
            run: started_reads_the_agents_word::<H>,
        },
        Scenario {
            name: "agent: last words are read from the record, and none from another folder",
            cites: &["43", "93", "128"],
            run: last_words_from_the_record::<H>,
        },
        Scenario {
            name: "agent: spent reads a usage limit and its reset from the agent's own record, and nothing from another folder",
            cites: &["151", "146", "93", "128"],
            run: spent_reads_the_usage_limit::<H>,
        },
        Scenario {
            name: "agent: windows reads none yet before a report, then each report its program made with the agent's session, the later of two standing, and unknown in another folder, where its profile reports windows",
            cites: &["211", "184", "128"],
            run: windows_reads_each_report::<H>,
        },
        Scenario {
            name: "agent: a profile that builds no windows answers not offered, and windows reads unknown for any agent",
            cites: &["211"],
            run: windows_not_offered::<H>,
        },
        Scenario {
            name: "agent: started without names each variable the agent began without, read from its own record, and nothing from another folder",
            cites: &["135", "161", "93", "128"],
            run: started_without_names_the_variable::<H>,
        },
        Scenario {
            name: "agent: an agent begun without its settings that has had no turn is read waiting on nothing, its own work not running",
            cites: &["91", "90", "31", "161"],
            run: begun_without_and_no_turn::<H>,
        },
        Scenario {
            name: "agent: mode maps each of flume's four and the program's own values as its program has them, and refuses any other naming it",
            cites: &["88", "169"],
            run: mode_maps_as_its_program_has_them::<H>,
        },
        Scenario {
            name: "agent: the command passes the mode mapped, and none where none is given",
            cites: &["88", "162", "169"],
            run: the_command_passes_the_mode::<H>,
        },
        Scenario {
            name: "agent: started without names the mode asked and the mode begun where the agent began in another, and no variable",
            cites: &["135", "161", "162"],
            run: started_without_names_the_mode::<H>,
        },
        Scenario {
            name: "agent: carry is not offered by a profile that offers none, for any start and account",
            cites: &["179"],
            run: carry_not_offered::<H>,
        },
        Scenario {
            name: "agent: carry answers yes with the session to an account that reaches a stopped start's conversation and no, naming no value, to one that does not, and the command resumes the session it is given",
            cites: &["179", "88", "128"],
            run: carry_to_the_account_that_reaches_it::<H>,
        },
        Scenario {
            name: "agent: live answers unknown by a profile that reads no running session, for any start and environments",
            cites: &["207"],
            run: live_not_read::<H>,
        },
        Scenario {
            name: "agent: live answers runs with each process running a start's conversation, unknown naming no value where it cannot read, and none where no process runs it",
            cites: &["207", "49", "179"],
            run: live_reads_the_processes::<H>,
        },
        Scenario {
            name: "agent: reserved names each key of its program's settings another setting or the account owns, by its path, with its owner, and none where its profile reserves none",
            cites: &["196", "88", "32", "162"],
            run: reserved_keys_with_their_owners::<H>,
        },
        Scenario {
            name: "agent: own takes an empty entry, and its program's keys only where its profile passes them, refusing them otherwise in words",
            cites: &["195", "196", "88", "32"],
            run: own_takes_as_its_profile_passes::<H>,
        },
        Scenario {
            name: "agent: the command passes own settings as its program takes them, each file it lists under the place's folder, and passes none where it is given none",
            cites: &["195", "196", "88", "32", "128"],
            run: the_command_passes_own_settings::<H>,
        },
        Scenario {
            name: "agent: effort takes each word its program takes and refuses any other naming it and the words taken, every word where its profile names no way to give one, and names the variable its program reads over it",
            cites: &["197", "88"],
            run: effort_takes_its_programs_words::<H>,
        },
        Scenario {
            name: "agent: the command passes the effort its settings give as its profile takes it, and none where they give none",
            cites: &["197", "88"],
            run: the_command_passes_the_effort::<H>,
        },
        Scenario {
            name: "agent: model takes a name or refuses it in the seam's words, and the command passes the model it is given and names the profile's kind",
            cites: &["88", "172"],
            run: model_takes_a_name_or_refuses_it::<H>,
        },
        Scenario {
            name: "agent: a profile's answers agree with its parts: each part named once, built or degraded; send-back, on-quiet, the notice, windows and the mode's read-back offered exactly where built; and each part not built answering the lesser way",
            cites: &["174", "93"],
            run: answers_agree_with_the_parts::<H>,
        },
        Scenario {
            name: "agent: a notice reaches the channel its session last reported",
            cites: &["53", "174"],
            run: a_notice_reaches_the_channel_last_reported::<H>,
        },
    ]
}

/// The seam-contracts spec's scenario "The fake's models over the seam's
/// scenarios": a profile that takes models takes `large` and its command
/// passes it, none where it is given none; one that names no way refuses
/// every name in the seam's default words, so the core never gives its
/// command one. Either names its kind as its command does.
fn model_takes_a_name_or_refuses_it<H: AgentHarness>(harness: &H) -> Outcome {
    let who = identity("code");
    let command = |model: Option<&str>| {
        harness.seam().command(
            &harness.folder(),
            &Settings {
                model: model.map(Into::into),
                ..Settings::default()
            },
            None,
            None,
            &BTreeMap::new(),
            &flume_seams::Held::default(),
            None,
            &BTreeMap::new(),
            &harness.place(),
            &who,
            &Secret("secret".into()),
            "begin",
        )
    };
    // A name passed as written, alone or as an option's value.
    let passes = |command: &AgentCommand, name: &str| {
        command
            .args
            .iter()
            .any(|arg| arg == name || arg.ends_with(&format!("={name}")))
    };
    ensure_eq!(
        harness.seam().kind().map(str::to_string),
        command(None).kind,
        "the kind the profile names beside its command's"
    );
    let name = "large";
    if harness.models() {
        ensure_eq!(
            harness.seam().model(name),
            Ok::<(), String>(()),
            format!("the model {name}")
        );
        ensure!(
            passes(&command(Some(name)), name),
            "the command passes no {name}"
        );
        ensure!(
            !passes(&command(None), name),
            "a command given no model passes {name}"
        );
        return Ok(());
    }
    for name in [name, "another-model"] {
        ensure_eq!(
            harness.seam().model(name),
            Err::<(), String>(no_model(name)),
            format!("the model {name}, of a profile that names no way to give one")
        );
    }
    Ok(())
}

/// The seam-contracts spec's scenario "A profile's answers agree with its
/// parts": a part not built is answered the lesser way, started, received,
/// asking, own work, spent and windows unknown, last words none,
/// guard and carry not offered, own settings given refused and no key
/// reserved, after the harness scripted what a profile that builds the
/// part would answer by.
fn answers_agree_with_the_parts<H: AgentHarness>(harness: &H) -> Outcome {
    let seam = harness.seam();
    let who = started(harness, "code");
    harness.deliver(&who, "the prompt");
    harness.ask(&who);
    harness.start_own_work(&who);
    harness.say_last(&who, "I could not sign in");
    harness.hit_usage_limit(&who);
    harness.carry_accounts(&who);
    harness.report_windows(&who, AT_1402, &reported(4_200));
    harness.try_push(&who);
    let parts = seam.parts();
    let degraded = parts.degraded();
    for part in Part::ALL {
        let named = usize::from(parts.builds(part)) + usize::from(degraded.contains(&part));
        ensure_eq!(
            named,
            1,
            format!("how often the parts name {}", part.name())
        );
    }
    for (part, answer) in [
        (Part::SendBack, seam.send_back()),
        (Part::OnQuiet, seam.on_quiet()),
        (Part::Windows, seam.reports_windows()),
        (Part::Mode, seam.mode_read_back()),
    ] {
        ensure_eq!(
            answer,
            parts.offered(part),
            format!("whether the profile offers {}", part.name())
        );
    }
    let folder = harness.folder();
    for part in degraded {
        let what = format!("{}, degraded", part.name());
        match part {
            Part::Started => ensure_eq!(seam.started(&folder, &who), Reading::Unknown, what),
            Part::Received => ensure_eq!(
                seam.received(&folder, &who, "the prompt"),
                Received::Unknown,
                what
            ),
            Part::Asking => ensure_eq!(seam.asking(&folder, &who), Reading::Unknown, what),
            Part::OwnWork => ensure_eq!(seam.own_work(&folder, &who), Reading::Unknown, what),
            Part::LastWords => ensure_eq!(seam.last_words(&folder, &who), None, what),
            Part::Spent => ensure_eq!(seam.spent(&folder, &who), Spent::Unknown, what),
            Part::Windows => ensure_eq!(seam.windows(&folder, &who), Windows::Unknown, what),
            Part::Guard => ensure_eq!(seam.guard(&folder, &who), Guarded::NotOffered, what),
            Part::Carry => {
                for env in [
                    BTreeMap::new(),
                    BTreeMap::from([(
                        "AGENT_HOME".to_string(),
                        "/scratch/agent-work-2".to_string(),
                    )]),
                ] {
                    ensure_eq!(seam.carry(&folder, &who, &env), Carry::NotOffered, what);
                }
            }
            Part::OwnSettings => {
                ensure!(
                    seam.own(&a_line()).is_err(),
                    "{what}: own settings given were taken"
                );
                ensure_eq!(seam.reserved(), Vec::<Reserved>::new(), what);
            }
            Part::Notice => ensure!(
                matches!(
                    seam.post(&folder, &who, "flume: 1 waits."),
                    Posted::NotReached { .. }
                ),
                "{what}: a line was posted"
            ),
            // Offered or not as the parts say, by the answers above; the
            // instructions are refused by the core, which asks the profile
            // nothing of them.
            Part::SendBack | Part::OnQuiet | Part::Mode | Part::Instructions => {}
        }
    }
    Ok(())
}

/// The seam-contracts spec's scenario "The seam's scenario" of "The agent
/// seam's notice part": the line goes to the channel last reported alone,
/// and the post after it closed is not reached. A profile that gives no
/// channel reaches none
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
fn a_notice_reaches_the_channel_last_reported<H: AgentHarness>(harness: &H) -> Outcome {
    let who = started(harness, "code");
    let folder = harness.folder();
    let line =
        "flume: 1 waits for east/ops. ops: \"look\". Read it: flume inbox --recipient east/ops";
    harness.report_channel(&who, "first");
    harness.report_channel(&who, "second");
    let posted = harness.seam().post(&folder, &who, line);
    if !harness.seam().parts().builds(Part::Notice) {
        ensure!(
            matches!(posted, Posted::NotReached { .. }),
            "a profile that gives no channel posted a line"
        );
        return Ok(());
    }
    ensure_eq!(posted, Posted::Posted, "the post to the second channel");
    ensure_eq!(
        (
            harness.read_at(&who, "first"),
            harness.read_at(&who, "second")
        ),
        (Vec::<String>::new(), vec![line.to_string()]),
        "what each channel read"
    );
    harness.close_channel(&who, "second");
    let after = harness.seam().post(&folder, &who, line);
    ensure!(
        matches!(&after, Posted::NotReached { why } if !why.is_empty()),
        "the post after the channel closed: {after:?}"
    );
    Ok(())
}

fn effort_takes_its_programs_words<H: AgentHarness>(harness: &H) -> Outcome {
    let efforts = harness.efforts();
    for word in &efforts.words {
        ensure_eq!(
            harness.seam().effort(word),
            Ok::<(), String>(()),
            format!("the effort {word}")
        );
    }
    let mut others = vec!["an-effort-of-no-program"];
    if !efforts.words.iter().any(|word| word == "high") {
        others.push("high");
    }
    for other in others {
        match harness.seam().effort(other) {
            Ok(()) => {
                return Err(format!(
                    "the effort {other} taken, which its program does not take"
                ))
            }
            Err(words) => {
                ensure!(
                    words.contains(&format!("`{other}`")),
                    "the refusal of {other} does not name it: {words}"
                );
                for word in &efforts.words {
                    ensure!(
                        words.contains(word.as_str()),
                        "the refusal of {other} does not name {word}, which its program takes: {words}"
                    );
                }
            }
        }
    }
    ensure_eq!(
        harness.seam().effort_variable(),
        efforts.variable,
        "the variable read over the effort"
    );
    Ok(())
}

fn the_command_passes_the_effort<H: AgentHarness>(harness: &H) -> Outcome {
    let efforts = harness.efforts();
    let who = identity("code");
    let command = |effort: Option<&str>| {
        harness.seam().command(
            &harness.folder(),
            &Settings {
                effort: effort.map(Into::into),
                ..Settings::default()
            },
            None,
            None,
            &BTreeMap::new(),
            &flume_seams::Held::default(),
            None,
            &BTreeMap::new(),
            &harness.place(),
            &who,
            &Secret("secret".into()),
            "begin",
        )
    };
    // A word passed as written, alone or as an option's value.
    let passes = |command: &AgentCommand, word: &str| {
        command
            .args
            .iter()
            .any(|arg| arg == word || arg.ends_with(&format!("={word}")))
    };
    let none = command(None);
    // A profile that names no way to give an effort is never given one:
    // the core asks the effort first.
    for word in &efforts.words {
        ensure!(
            passes(&command(Some(word)), word),
            "the command passes no {word}"
        );
        ensure!(
            !passes(&none, word),
            "a command given no effort passes {word}"
        );
    }
    Ok(())
}

fn live_not_read<H: AgentHarness>(harness: &H) -> Outcome {
    let who = started(harness, "talk");
    let unknown = started(harness, "code");
    // A profile that reads a running session answers by the processes.
    if harness.live_sessions(&who, &unknown).is_some() {
        return Ok(());
    }
    let folder = harness.folder();
    let home = BTreeMap::from([(
        "AGENT_HOME".to_string(),
        "/scratch/agent-work-2".to_string(),
    )]);
    for (start, envs) in [
        (&who, vec![]),
        (&who, vec![BTreeMap::new(), home.clone()]),
        (&identity("verify"), vec![home]),
    ] {
        ensure_eq!(
            harness.seam().live(&folder, start, &envs),
            Live::Unknown {
                what: READS_NO_SESSION.to_string()
            },
            format!("live of {start} under {envs:?}")
        );
    }
    Ok(())
}

fn live_reads_the_processes<H: AgentHarness>(harness: &H) -> Outcome {
    let runs = started(harness, "talk");
    let unknown = started(harness, "code");
    let none = started(harness, "verify");
    let Some(sessions) = harness.live_sessions(&runs, &unknown) else {
        return Ok(());
    };
    ensure!(
        !sessions.processes.is_empty(),
        "the harness ran no process for the conversation"
    );
    let folder = harness.folder();
    ensure_eq!(
        harness.seam().live(&folder, &runs, &sessions.envs),
        Live::Runs(sessions.processes.clone()),
        "live of the conversation the processes run"
    );
    match harness.seam().live(&folder, &unknown, &sessions.unreadable) {
        Live::Unknown { what } => {
            ensure!(!what.trim().is_empty(), "unknown, with no words");
            for (name, value) in sessions.unreadable.iter().flatten() {
                ensure!(
                    value.is_empty() || !what.contains(value.as_str()),
                    "the words give {name}'s value: {what}"
                );
            }
        }
        other => {
            return Err(format!(
                "live of a conversation that cannot be read answered {other:?}"
            ))
        }
    }
    ensure_eq!(
        harness.seam().live(&folder, &none, &sessions.envs),
        Live::None,
        "live of a conversation no process runs"
    );
    Ok(())
}

/// A program's own settings as the seam's scenarios give them, one key
/// inline.
fn a_line() -> BTreeMap<String, serde_json::Value> {
    BTreeMap::from([("line".to_string(), serde_json::json!("a"))])
}

fn reserved_keys_with_their_owners<H: AgentHarness>(harness: &H) -> Outcome {
    let by_key = |reserved: Vec<Reserved>| -> BTreeMap<String, String> {
        reserved
            .into_iter()
            .map(|Reserved { key, owner }| (key, owner))
            .collect()
    };
    let reserved = harness.seam().reserved();
    let named = by_key(reserved.clone());
    ensure_eq!(named.len(), reserved.len(), "a key reserved twice");
    ensure_eq!(
        &named,
        &by_key(harness.own_way().reserved),
        "the keys reserved"
    );
    for (key, owner) in &named {
        ensure!(
            key.split('.').all(|part| !part.trim().is_empty()),
            "the reserved key `{key}` is no path of keys"
        );
        ensure!(
            !owner.trim().is_empty(),
            "the reserved key {key} names no owner"
        );
    }
    Ok(())
}

fn own_takes_as_its_profile_passes<H: AgentHarness>(harness: &H) -> Outcome {
    ensure_eq!(
        harness.seam().own(&BTreeMap::new()),
        Ok::<(), String>(()),
        "an empty entry"
    );
    match (harness.seam().own(&a_line()), harness.own_way().takes) {
        (Ok(()), true) => Ok(()),
        (Err(words), false) => {
            ensure!(!words.trim().is_empty(), "own settings refused in no words");
            Ok(())
        }
        (Ok(()), false) => Err("own settings taken by a profile that passes none".into()),
        (Err(words), true) => Err(format!(
            "own settings refused by a profile that passes them: {words}"
        )),
    }
}

fn the_command_passes_own_settings<H: AgentHarness>(harness: &H) -> Outcome {
    let who = identity("code");
    let folder = harness.folder();
    let command = |own: &BTreeMap<String, serde_json::Value>| {
        harness.seam().command(
            &folder,
            &Settings::default(),
            None,
            None,
            own,
            &flume_seams::Held::default(),
            None,
            &BTreeMap::new(),
            &harness.place(),
            &who,
            &Secret("secret".into()),
            "begin",
        )
    };
    let within = |command: &AgentCommand| -> Outcome {
        for path in command.files.keys() {
            ensure!(
                path.starts_with(&format!("{folder}/"))
                    && !path.split('/').any(|part| part == ".."),
                "the command lists {path}, outside the place's folder {folder}"
            );
        }
        Ok(())
    };
    // What the command passes past the keys the profile reserves: a
    // reserved key it passes is flume's, given by no layer.
    let reserved = harness.seam().reserved();
    let passed = |command: &AgentCommand| {
        harness
            .own_passed(command)
            .map(|mut passed| {
                passed.retain(|key, _| reserved.iter().all(|reserved| reserved.key != *key));
                passed
            })
            .filter(|passed| !passed.is_empty())
    };
    let none = command(&BTreeMap::new());
    within(&none)?;
    ensure_eq!(
        passed(&none),
        None,
        "own settings passed by a command given none"
    );
    // A profile that passes none is never given any: the core asks own
    // first.
    if !harness.own_way().takes {
        return Ok(());
    }
    let given = command(&a_line());
    within(&given)?;
    ensure_eq!(
        passed(&given),
        Some(a_line()),
        "the own settings the command passes"
    );
    Ok(())
}

fn carry_not_offered<H: AgentHarness>(harness: &H) -> Outcome {
    let who = started(harness, "code");
    harness.hit_usage_limit(&who);
    // A profile that offers carry answers by the accounts it reaches.
    if harness.carry_accounts(&who).is_some() {
        return Ok(());
    }
    let folder = harness.folder();
    let home = BTreeMap::from([(
        "AGENT_HOME".to_string(),
        "/scratch/agent-work-2".to_string(),
    )]);
    for (start, env) in [
        (&who, &BTreeMap::new()),
        (&who, &home),
        (&identity("verify"), &home),
    ] {
        ensure_eq!(
            harness.seam().carry(&folder, start, env),
            Carry::NotOffered,
            format!("carry of {start} to {env:?}")
        );
    }
    Ok(())
}

fn carry_to_the_account_that_reaches_it<H: AgentHarness>(harness: &H) -> Outcome {
    let who = started(harness, "code");
    harness.hit_usage_limit(&who);
    let Some(accounts) = harness.carry_accounts(&who) else {
        return Ok(());
    };
    let folder = harness.folder();
    ensure_eq!(
        harness.seam().carry(&folder, &who, &accounts.reaches),
        Carry::Yes {
            session: accounts.session.clone()
        },
        "carry to the account that reaches the conversation"
    );
    match harness.seam().carry(&folder, &who, &accounts.reaches_none) {
        Carry::No { why } => {
            ensure!(!why.trim().is_empty(), "no, with no words");
            for (name, value) in &accounts.reaches_none {
                ensure!(
                    !why.contains(value.as_str()),
                    "the words give {name}'s value: {why}"
                );
            }
        }
        other => {
            return Err(format!(
                "carry to an account that reaches none of the conversation answered {other:?}"
            ))
        }
    }
    ensure!(
        !matches!(
            harness.seam().carry(
                &format!("{folder}-of-another-place"),
                &who,
                &accounts.reaches
            ),
            Carry::Yes { .. }
        ),
        "carry, read in another folder, answered yes"
    );
    let next = Identity {
        start: 2,
        ..who.clone()
    };
    let command = |resume: Option<&str>| {
        harness.seam().command(
            &harness.folder(),
            &Settings::default(),
            None,
            None,
            &BTreeMap::new(),
            &flume_seams::Held::default(),
            resume,
            &accounts.reaches,
            &harness.place(),
            &next,
            &Secret("secret".into()),
            "begin",
        )
    };
    let passes = |command: AgentCommand| {
        command
            .args
            .iter()
            .any(|arg| arg.contains(accounts.session.as_str()))
    };
    ensure!(
        passes(command(Some(&accounts.session))),
        "the command passes no session it is given"
    );
    ensure!(
        !passes(command(None)),
        "a command given no session passes one"
    );
    Ok(())
}

fn mode_maps_as_its_program_has_them<H: AgentHarness>(harness: &H) -> Outcome {
    let modes = harness.modes();
    for mode in Mode::ALL {
        match (
            harness.seam().mode(&ModeEntry::Flume(mode)),
            modes.four.get(&mode),
        ) {
            (Ok(value), Some(due)) => ensure_eq!(&value, due, format!("{mode} mapped")),
            (Err(words), None) => ensure!(
                words.contains(mode.word()),
                "the refusal of {mode} does not name it: {words}"
            ),
            (Ok(value), None) => {
                return Err(format!(
                    "{mode} mapped to {value}, where its program has no setting for it"
                ))
            }
            (Err(words), Some(due)) => {
                return Err(format!("{mode} refused, where it maps to {due}: {words}"))
            }
        }
    }
    for own in &modes.own {
        ensure_eq!(
            harness.seam().mode(&ModeEntry::Own(own.clone())),
            Ok::<String, String>(own.clone()),
            format!("the own value {own}")
        );
    }
    let other = "a-mode-of-no-program";
    match harness.seam().mode(&ModeEntry::Own(other.into())) {
        Ok(value) => Err(format!("{other} mapped to {value}")),
        Err(words) => {
            ensure!(
                words.contains(other),
                "the refusal of {other} does not name it: {words}"
            );
            Ok(())
        }
    }
}

fn the_command_passes_the_mode<H: AgentHarness>(harness: &H) -> Outcome {
    let modes = harness.modes();
    let who = identity("code");
    let command = |mode: Option<&str>| {
        harness.seam().command(
            &harness.folder(),
            &Settings::default(),
            None,
            mode,
            &BTreeMap::new(),
            &flume_seams::Held::default(),
            None,
            &BTreeMap::new(),
            &harness.place(),
            &who,
            &Secret("secret".into()),
            "begin",
        )
    };
    let none = command(None);
    for value in modes.four.values().chain(&modes.own) {
        ensure!(
            command(Some(value)).args.iter().any(|arg| arg == value),
            "the command passes no {value}"
        );
        ensure!(
            !none.args.iter().any(|arg| arg == value),
            "a command given no mode passes {value}"
        );
    }
    Ok(())
}

fn started_without_names_the_mode<H: AgentHarness>(harness: &H) -> Outcome {
    // A profile that reads no mode back compares none, so its agent
    // never reads begun in another.
    if harness.seam().mode_read_back() == Offered::NotOffered {
        return Ok(());
    }
    let modes = harness.modes();
    let (Some(asked), Some(began)) = (modes.four.get(&Mode::Full), modes.four.get(&Mode::Ask))
    else {
        return Ok(());
    };
    let who = identity("code");
    let folder = harness.folder();
    let command = harness.seam().command(
        &harness.folder(),
        &Settings::default(),
        None,
        Some(asked),
        &BTreeMap::new(),
        &flume_seams::Held::default(),
        None,
        &BTreeMap::new(),
        &harness.place(),
        &who,
        &Secret("secret".into()),
        "begin",
    );
    harness.start(&command, &who, &folder);
    ensure_eq!(
        harness.seam().started_without(&folder, &who),
        None,
        "an agent begun in the mode its start asked"
    );
    harness.begin_in(&who, asked, began);
    let Some(unsettled) = harness.seam().started_without(&folder, &who) else {
        return Err(format!(
            "an agent begun in {began} where its start asked {asked} read as begun as asked"
        ));
    };
    ensure_eq!(
        unsettled.mode,
        Some(ModeBegan {
            asked: asked.clone(),
            began: Some(began.clone()),
        }),
        "the modes"
    );
    ensure!(
        unsettled.missing.is_empty() && unsettled.different.is_empty() && !unsettled.program,
        "nothing else differed: {unsettled:?}"
    );
    ensure_eq!(
        harness
            .seam()
            .started_without(&format!("{folder}-of-another-place"), &who),
        None,
        "started without, read in another folder"
    );
    Ok(())
}

fn begun_without_and_no_turn<H: AgentHarness>(harness: &H) -> Outcome {
    // No start was made for this identity: the program's word at its start
    // is all it has said, and it sits at its prompt with no turn taken.
    let who = identity("verify");
    let folder = harness.folder();
    harness.begin_without(&who, "AGENT_HOME");
    ensure!(
        harness.seam().started_without(&folder, &who).is_some(),
        "the agent read begun with its settings"
    );
    if builds(harness, Part::OwnWork) {
        ensure_eq!(
            harness.seam().own_work(&folder, &who),
            Reading::No,
            "own work of an agent that has had no turn"
        );
    }
    if builds(harness, Part::Asking) {
        ensure_eq!(
            harness.seam().asking(&folder, &who),
            Reading::No,
            "asking, of an agent that has had no turn"
        );
    }
    Ok(())
}

fn started_without_names_the_variable<H: AgentHarness>(harness: &H) -> Outcome {
    let who = started(harness, "code");
    let folder = harness.folder();
    ensure_eq!(
        harness.seam().started_without(&folder, &who),
        None,
        "an agent begun as its start recorded"
    );
    harness.begin_without(&who, "AGENT_HOME");
    let Some(unsettled) = harness.seam().started_without(&folder, &who) else {
        return Err("an agent begun without AGENT_HOME read as begun with it".into());
    };
    ensure_eq!(
        unsettled.missing,
        vec!["AGENT_HOME".to_string()],
        "the variable missing"
    );
    ensure!(
        unsettled.different.is_empty() && !unsettled.program,
        "nothing else differed: {unsettled:?}"
    );
    ensure_eq!(
        harness
            .seam()
            .started_without(&format!("{folder}-of-another-place"), &who),
        None,
        "started without, read in another folder"
    );
    Ok(())
}

fn spent_reads_the_usage_limit<H: AgentHarness>(harness: &H) -> Outcome {
    let who = started(harness, "code");
    let folder = harness.folder();
    ensure!(
        !matches!(harness.seam().spent(&folder, &who), Spent::Yes { .. }),
        "an agent at work read spent"
    );
    let reset = harness.hit_usage_limit(&who);
    match harness.seam().spent(&folder, &who) {
        Spent::Yes { until, words } => {
            ensure_eq!(until, Some(reset), "the reset");
            ensure!(!words.trim().is_empty(), "a usage limit with no words");
        }
        other => return Err(format!("spent read {other:?} at a usage limit")),
    }
    ensure_eq!(
        harness
            .seam()
            .spent(&format!("{folder}-of-another-place"), &who),
        Spent::Unknown,
        "spent, read in another folder"
    );
    Ok(())
}

/// 2026-11-05T14:02:00Z, by the host's clock.
const AT_1402: Seconds = 1_793_887_320;

/// The windows a program reports at 14:02: its 5-hour window `used`
/// hundredths used, resetting at 17:00, and its 7-day window 18% with no
/// reset.
fn reported(used: u32) -> Vec<UsageWindow> {
    vec![
        UsageWindow {
            name: "five_hour".into(),
            used,
            resets_at: Some(AT_1402 + 2 * 3600 + 58 * 60),
        },
        UsageWindow {
            name: "seven_day".into(),
            used: 1_800,
            resets_at: None,
        },
    ]
}

/// Windows reads none yet before a report, then each report its program
/// made with the agent's session, the later of two standing, and unknown
/// in another folder, where its profile reports windows
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
fn windows_reads_each_report<H: AgentHarness>(harness: &H) -> Outcome {
    let who = started(harness, "code");
    // A profile that builds no windows answers by the scenario after.
    let Some(from) = harness.windows_from(&who) else {
        return Ok(());
    };
    ensure_eq!(
        harness.seam().reports_windows(),
        Offered::Offered,
        "whether the profile reports windows"
    );
    let folder = harness.folder();
    ensure_eq!(
        harness.seam().windows(&folder, &who),
        Windows::NoneYet,
        "windows before any report"
    );
    harness.report_windows(&who, AT_1402, &reported(4_200));
    ensure_eq!(
        harness.seam().windows(&folder, &who),
        Windows::Reported {
            taken_at: AT_1402,
            windows: reported(4_200),
            session: from.session.clone(),
        },
        "the 14:02 report"
    );
    harness.report_windows(&who, AT_1402 + 180, &reported(5_000));
    let latest = Windows::Reported {
        taken_at: AT_1402 + 180,
        windows: reported(5_000),
        session: from.session.clone(),
    };
    ensure_eq!(
        harness.seam().windows(&folder, &who),
        latest.clone(),
        "the 14:05 report"
    );
    harness.report_windows(&who, AT_1402 + 60, &reported(4_600));
    ensure_eq!(
        harness.seam().windows(&folder, &who),
        latest,
        "the 14:05 report, after one taken at 14:03"
    );
    ensure_eq!(
        harness
            .seam()
            .windows(&format!("{folder}-of-another-place"), &who),
        Windows::Unknown,
        "windows, read in another folder"
    );
    Ok(())
}

/// A profile that builds no windows answers not offered, and windows
/// reads unknown for any agent. Its scenario cites only the windows
/// operation's clause: the suite leaves a degraded part of the agent seam
/// to the change that builds the common profile.
fn windows_not_offered<H: AgentHarness>(harness: &H) -> Outcome {
    let who = started(harness, "code");
    // A profile that builds windows answers by the scenario before.
    if harness.windows_from(&who).is_some() {
        return Ok(());
    }
    ensure_eq!(
        harness.seam().reports_windows(),
        Offered::NotOffered,
        "whether the profile reports windows"
    );
    harness.report_windows(&who, AT_1402, &reported(4_200));
    let folder = harness.folder();
    for (at, agent) in [
        (folder.clone(), &who),
        (folder.clone(), &identity("verify")),
        (format!("{folder}-of-another-place"), &who),
    ] {
        ensure_eq!(
            harness.seam().windows(&at, agent),
            Windows::Unknown,
            format!("windows of {agent} in {at}")
        );
    }
    Ok(())
}

fn started_reads_the_agents_word<H: AgentHarness>(harness: &H) -> Outcome {
    if !builds(harness, Part::Started) {
        return Ok(());
    }
    let folder = harness.folder();
    ensure!(
        harness.seam().started(&folder, &identity("verify")) != Reading::Yes,
        "an agent never started read as started"
    );
    let who = started(harness, "code");
    ensure_eq!(
        harness.seam().started(&folder, &who),
        Reading::Yes,
        "started, once the agent said so"
    );
    ensure_eq!(
        harness
            .seam()
            .started(&format!("{folder}-of-another-place"), &who),
        Reading::Unknown,
        "started, read in another folder"
    );
    Ok(())
}

fn last_words_from_the_record<H: AgentHarness>(harness: &H) -> Outcome {
    if !builds(harness, Part::LastWords) {
        return Ok(());
    }
    let who = started(harness, "code");
    let folder = harness.folder();
    harness.say_last(&who, "I could not sign in");
    ensure_eq!(
        harness.seam().last_words(&folder, &who),
        Some("I could not sign in".to_string()),
        "the last words"
    );
    ensure_eq!(
        harness
            .seam()
            .last_words(&format!("{folder}-of-another-place"), &who),
        None,
        "the last words, read in another folder"
    );
    Ok(())
}

/// The seam-contracts spec's "A standing prompt passed whole": a profile
/// that builds the instructions part carries the standing prompt as given,
/// by its arguments or a file they name, and the settings' instructions in
/// no other way
/// (an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order).
fn the_command_carries_the_standing_prompt_whole<H: AgentHarness>(harness: &H) -> Outcome {
    if !builds(harness, Part::Instructions) {
        return Ok(());
    }
    let settings = Settings {
        instructions: Some("instructions of the settings alone".into()),
        ..Settings::default()
    };
    let whole = "# Goals\n\nEach page is quick.\n\n---\n\n- one\n- two\n";
    for (n, standing) in [(1, Some(whole)), (2, None)] {
        let who = Identity {
            start: n,
            ..identity("code")
        };
        let command = harness.seam().command(
            &harness.folder(),
            &settings,
            standing,
            None,
            &BTreeMap::new(),
            &Held::default(),
            None,
            &BTreeMap::new(),
            &harness.place(),
            &who,
            &Secret("secret".into()),
            "begin",
        );
        let carried: Vec<String> = command
            .args
            .iter()
            .cloned()
            .chain(command.args.iter().filter_map(|arg| {
                command
                    .files
                    .get(arg)
                    .cloned()
                    .or_else(|| std::fs::read_to_string(arg).ok())
            }))
            .collect();
        ensure_eq!(
            carried.iter().any(|text| text == whole),
            standing.is_some(),
            format!("whether start {n} carries the standing prompt: {carried:?}")
        );
        ensure!(
            !carried
                .iter()
                .any(|text| text.contains("instructions of the settings alone")),
            "start {n} carries the settings' instructions beside it: {carried:?}"
        );
    }
    Ok(())
}

fn command_carries_identity_and_secret<H: AgentHarness>(harness: &H) -> Outcome {
    let who = identity("code");
    let secret = Secret("s3cret".into());
    let settings = Settings {
        model: Some("large".into()),
        ..Settings::default()
    };
    let env = BTreeMap::from([(
        "AGENT_HOME".to_string(),
        "/scratch/agent-work-1".to_string(),
    )]);
    let command = harness.seam().command(
        &harness.folder(),
        &settings,
        None,
        None,
        &BTreeMap::new(),
        &flume_seams::Held::default(),
        None,
        &env,
        &harness.place(),
        &who,
        &secret,
        "begin the stage",
    );
    let carries = |text: &str| {
        command.args.iter().any(|arg| arg.contains(text))
            || command.env.values().any(|value| value.contains(text))
    };
    ensure!(!command.program.is_empty(), "no program");
    ensure!(carries(&who.to_string()), "the command carries no identity");
    ensure!(carries(&secret.0), "the command carries no secret");
    ensure!(carries("large"), "the command carries no model");
    ensure_eq!(
        command.env.get("AGENT_HOME").map(String::as_str),
        Some("/scratch/agent-work-1"),
        "the account's variable in the command's environment"
    );
    ensure!(
        command
            .prompt_args
            .iter()
            .any(|arg| arg.contains("begin the stage")),
        "the command cannot carry its prompt"
    );
    Ok(())
}

fn received_reads_the_record<H: AgentHarness>(harness: &H) -> Outcome {
    if !builds(harness, Part::Received) {
        return Ok(());
    }
    let who = started(harness, "code");
    let folder = harness.folder();
    ensure!(
        !matches!(
            harness.seam().received(&folder, &who, "the prompt"),
            Received::Received { .. }
        ),
        "a prompt never sent read as received"
    );
    harness.deliver(&who, "the prompt");
    ensure!(
        matches!(
            harness.seam().received(&folder, &who, "the prompt"),
            Received::Received { .. }
        ),
        "a delivered prompt read as not received"
    );
    Ok(())
}

fn asking_and_own_work<H: AgentHarness>(harness: &H) -> Outcome {
    let who = started(harness, "code");
    let folder = harness.folder();
    let (asking, own_work) = (
        builds(harness, Part::Asking),
        builds(harness, Part::OwnWork),
    );
    if asking {
        ensure_eq!(harness.seam().asking(&folder, &who), Reading::No, "asking");
    }
    if own_work {
        ensure_eq!(
            harness.seam().own_work(&folder, &who),
            Reading::No,
            "own work"
        );
    }
    harness.ask(&who);
    harness.start_own_work(&who);
    if asking {
        ensure_eq!(harness.seam().asking(&folder, &who), Reading::Yes, "asking");
    }
    if own_work {
        ensure_eq!(
            harness.seam().own_work(&folder, &who),
            Reading::Yes,
            "own work"
        );
    }
    Ok(())
}

fn unknown_when_the_record_cannot_say<H: AgentHarness>(harness: &H) -> Outcome {
    let who = started(harness, "code");
    let folder = harness.folder();
    harness.hide_record(&who);
    ensure_eq!(
        harness.seam().own_work(&folder, &who),
        Reading::Unknown,
        "own work"
    );
    ensure_eq!(
        harness.seam().received(&folder, &who, "anything"),
        Received::Unknown,
        "received"
    );
    Ok(())
}

fn the_way_to_stop_short<H: AgentHarness>(harness: &H) -> Outcome {
    let first = identity("construct");
    let way = harness.seam().stop_short(&first);
    ensure!(!way.trim().is_empty(), "no way to stop short");
    let second = Identity { start: 2, ..first };
    ensure_eq!(
        harness.seam().stop_short(&second),
        way,
        "the way to stop short at the stage's second start"
    );
    Ok(())
}

fn the_guard_reports<H: AgentHarness>(harness: &H) -> Outcome {
    let who = started(harness, "code");
    harness.try_push(&who);
    match harness.seam().guard(&harness.folder(), &who) {
        Guarded::Refused { acts } => {
            ensure!(!acts.is_empty(), "a refused push is not reported");
            Ok(())
        }
        Guarded::NotOffered => Ok(()),
    }
}

fn what_the_program_offers<H: AgentHarness>(harness: &H) -> Outcome {
    let parts = harness.seam().parts();
    for (part, answer) in [
        (Part::SendBack, harness.seam().send_back()),
        (Part::OnQuiet, harness.seam().on_quiet()),
        (Part::Mode, harness.seam().mode_read_back()),
    ] {
        ensure_eq!(
            answer,
            parts.offered(part),
            format!("whether the program offers {}", part.name())
        );
    }
    Ok(())
}

fn the_folder_handed_to_the_readings<H: AgentHarness>(harness: &H) -> Outcome {
    let who = started(harness, "code");
    let folder = harness.folder();
    let elsewhere = format!("{folder}-of-another-place");
    harness.deliver(&who, "the prompt");
    if builds(harness, Part::Received) {
        ensure!(
            matches!(
                harness.seam().received(&folder, &who, "the prompt"),
                Received::Received { .. }
            ),
            "the prompt delivered read as not received in the place's folder"
        );
    }
    ensure_eq!(
        harness.seam().received(&elsewhere, &who, "the prompt"),
        Received::Unknown,
        "received, read in another folder"
    );
    ensure_eq!(
        harness.seam().asking(&elsewhere, &who),
        Reading::Unknown,
        "asking, read in another folder"
    );
    ensure_eq!(
        harness.seam().own_work(&elsewhere, &who),
        Reading::Unknown,
        "own work, read in another folder"
    );
    Ok(())
}
