//! Each type the seams pass, written to JSON and read back unchanged.

use crate::*;
use serde::{de::DeserializeOwned, Serialize};
use std::collections::BTreeMap;
use std::fmt::Debug;

fn round_trips<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: T) {
    let json = serde_json::to_string(&value).expect("written");
    let back: T = serde_json::from_str(&json).expect("read back");
    assert_eq!(back, value, "{json}");
}

fn settings() -> Settings {
    Settings {
        program: Some("agent".into()),
        model: Some("large".into()),
        effort: None,
        instructions: Some("be brief".into()),
        beside: Some("operator".into()),
        mode: None,
        session: Some("office".into()),
        programs: BTreeMap::new(),
        keep_open: None,
        hibernate_after: None,
        drive_variables: None,
        memories: Some(Memories::Program),
        skills: None,
        tools: None,
        subagents: None,
        plugins: None,
    }
}

/// Own settings for two programs: one's keys given inline over a named
/// file whose `env` and nested `permissions.default` its profile
/// reserved and left out, the other's given inline alone.
fn own_programs() -> BTreeMap<String, ProgramSettings> {
    BTreeMap::from([
        (
            "agent".into(),
            ProgramSettings {
                file: Some(NamedFile {
                    written: "~/.config/agent/settings.json".into(),
                    read: "/home/operator/.config/agent/settings.json".into(),
                    keys: BTreeMap::from([
                        ("tips".into(), serde_json::json!(false)),
                        (
                            "permissions".into(),
                            serde_json::json!({"allow": ["Read", "Bash(git log:*)"]}),
                        ),
                    ]),
                    left_out: vec!["env".into(), "permissions.default".into()],
                }),
                settings: BTreeMap::from([(
                    "line".into(),
                    serde_json::json!({"type": "command", "command": "line", "padding": 1}),
                )]),
            },
        ),
        (
            "other".into(),
            ProgramSettings {
                file: None,
                settings: BTreeMap::from([("theme".into(), serde_json::json!("dark"))]),
            },
        ),
    ])
}

/// A repository's settings for every kind run in it: what its agents'
/// commits and pull requests say of who made them.
fn every_kind() -> Settings {
    Settings {
        programs: BTreeMap::from([(
            "agent".into(),
            ProgramSettings {
                file: None,
                settings: BTreeMap::from([(
                    "attribution".into(),
                    serde_json::json!({"commit": "", "pr": "", "sessionUrl": false}),
                )]),
            },
        )]),
        ..Settings::default()
    }
}

/// A mode as a table of programs: an own value under one program's name
/// and one of flume's four under another's.
fn programs() -> ModeSetting {
    ModeSetting::Programs(BTreeMap::from([
        ("agent".into(), "careful".into()),
        ("other".into(), "edits".into()),
    ]))
}

fn stage() -> Stage {
    Stage {
        name: "code".into(),
        prompt: "{{brief}}".into(),
        policy: Policy::Auto,
        deliverables: vec![Deliverable::Commits, Deliverable::TasksTicked],
        agents: vec![settings(), Settings::default()],
        quiet_limit: Some(45 * 60),
        send_back_to: Some("code".into()),
        send_back_limit: Some(3),
        makes: vec!["preview".into(), "spike".into()],
        repeats: true,
        hibernates: false,
        standing: None,
        context: None,
    }
}

fn kind() -> Kind {
    Kind {
        name: "bump".into(),
        version: 2,
        branch_prefix: "bump".into(),
        starts_unready: true,
        lands: true,
        agents: kind_settings(),
        stages: vec![stage()],
        label: Some("operation".into()),
        fix: None,
        fix_limit: None,
        lands_as: None,
        statechart: None,
    }
}

/// A statechart kind: its stages empty, one stage listing its entries and
/// one naming a rule, its text as the kinds profile spelled it.
fn statechart_kind() -> Kind {
    Kind {
        name: "persona".into(),
        version: 1,
        branch_prefix: "persona".into(),
        starts_unready: false,
        lands: true,
        agents: KindSettings::default(),
        stages: vec![],
        label: None,
        fix: None,
        fix_limit: None,
        lands_as: None,
        statechart: Some(KindStatechart {
            title: "Persona test".into(),
            text: "[kinds.persona]\ntitle = \"Persona test\"\n".into(),
            stages: BTreeMap::from([
                (
                    "stages.build".into(),
                    ChartStage {
                        policy: Policy::Auto,
                        command: None,
                        standing: None,
                        context: None,
                        agents: ChartAgents::Entries(vec![settings(), Settings::default()]),
                        join: Join::Count(2),
                        deliverables: vec![Deliverable::Commits],
                        prompt: Some("Build {{brief}}".into()),
                        on_fail: Some("build".into()),
                        send_back_limit: Some(2),
                    },
                ),
                (
                    "stages.test".into(),
                    ChartStage {
                        policy: Policy::Auto,
                        command: None,
                        standing: None,
                        context: None,
                        agents: ChartAgents::Rule {
                            rule: "every-file".into(),
                            pattern: Some("personas/*.md".into()),
                            names: Box::default(),
                        },
                        join: Join::All,
                        deliverables: vec![Deliverable::CommittedReport {
                            path: "results/{{file}}".into(),
                        }],
                        prompt: Some("Test {{file}}".into()),
                        on_fail: None,
                        send_back_limit: None,
                    },
                ),
            ]),
        }),
    }
}

/// What a run made: a spike by its address, a preview by the branch
/// and revision that bring it up, and a line that is no object.
/// A question asked as a set of one part, whose answers can be picked.
fn asked_set() -> QuestionSet {
    let set = serde_json::json!({ "questions": [{
        "id": "who", "text": "Who may give a refund?", "answer": "one",
        "options": [
            { "id": "second", "label": "A second person", "detail": "Anyone else on support." }
        ]
    }] });
    serde_json::from_value(set).expect("a set")
}

/// A pick in that set.
fn picked() -> Answers {
    let answers = serde_json::json!({ "who": { "options": ["second"], "words": "Not alone." } });
    serde_json::from_value(answers).expect("the answers")
}

fn made() -> Vec<Made> {
    [
        r#"{"name":"spike","what":"spike","address":"https://forge.example/o/r/tree/spike/x?ref=a%2Fb"}"#,
        r#"{"name":"preview","what":"preview","branch":"fix/one","revision":"c3"}"#,
        "a preview at port 4000",
    ]
    .into_iter()
    .map(Made::read)
    .collect()
}

fn kind_settings() -> KindSettings {
    KindSettings {
        every_stage: Settings {
            model: Some("sonnet".into()),
            mode: Some(ModeSetting::Flume(Mode::Edits)),
            ..Settings::default()
        },
        stages: BTreeMap::from([("code".into(), settings())]),
    }
}

fn identity() -> Identity {
    Identity {
        repository: "/r".into(),
        place: "bump--one".into(),
        stage: "code".into(),
        start: 2,
        resume: 0,
    }
}

/// A kind's identity of the host's source `acme`, as a reader spells it.
fn kind_identity() -> KindIdentity {
    KindIdentity {
        source: "acme".into(),
        name: "review".into(),
        version: 2,
        spelled: "acme/review@2".into(),
    }
}

fn hash() -> String {
    format!("sha256:{}", "ab".repeat(32))
}

/// A kind of the host's source `acme`, locked in the host's lock.
fn kind_from() -> KindFrom {
    KindFrom {
        identity: kind_identity(),
        source: "acme".into(),
        source_file: Some("/config/flume/sources/acme.toml".into()),
        kind_dir: Some("/data/flume/kinds/acme/review@2".into()),
        declaration_file: None,
        revision: None,
        hash: Some(hash()),
        lock_file: Some("/config/flume/flume.lock".into()),
    }
}

fn holds() -> Holds {
    Holds {
        uncommitted: vec!["a.rs".into()],
        untracked: vec!["b.txt".into()],
        lock: Some("locked by hand".into()),
    }
}

fn readiness() -> Readiness {
    Readiness {
        steps: vec![
            ReadyStep {
                step: "toolchain".into(),
                passed: true,
                words: "ok".into(),
            },
            ReadyStep {
                step: "setup".into(),
                passed: false,
                words: "no network".into(),
            },
        ],
    }
}

fn prompt() -> Prompt {
    Prompt {
        text: "do it".into(),
        carried: false,
        sendings: vec![10, 70],
        received_at: Some(75),
    }
}

pub(crate) fn held() -> HeldState {
    HeldState {
        place: PlaceRecord {
            params: None,
            claims_origin: None,
            launch_id: None,
            elaboration: None,
            take_up: None,
            title: None,
            goals: None,
            intent_brief: None,
            rules: vec![],
            id: PlaceId::new("/r/places/bump--one"),
            repository: "/r".into(),
            address: Some("acme/acme".into()),
            kind: kind(),
            declared: Declared::Host,
            kind_from: Some(kind_from()),
            name: "one".into(),
            branch: "bump/one".into(),
            base: "main".into(),
            base_revision: Revision::new("c1"),
            base_from: Some(BaseFrom::OriginLacks),
            location: "/r/places/bump--one".into(),
            binding: Binding {
                place: Some("place-tool".into()),
                change: Some("change-tool".into()),
                merge_queue: Some("queue-tool".into()),
                claims: None,
            },
            brief: Some("bump it".into()),
            mark: Some("team-a".into()),
            settings: BTreeMap::from([(
                "code".into(),
                Settings {
                    mode: Some(programs()),
                    programs: own_programs(),
                    ..settings()
                },
            )]),
            every_stage: settings(),
            repository_settings: kind_settings(),
            repository_agents: every_kind(),
            recipients: vec!["operator".into(), "role:planner".into()],
            recipients_from: Some(RecipientsFrom::Launch),
            stream: StreamHeld {
                name: "work".into(),
                from: StreamFrom::HostRepository,
                selector: None,
                control: None,
            },
            intent: IntentKey::Launch {
                name: "the-surfaces".into(),
                digest: "d1".into(),
            },
            fix_of: None,
            notes_of: None,
            fixes_as: None,
            token: None,
            checkouts: Vec::new(),
            drive: "drv-a".into(),
        },
        phase: Phase::Over {
            over: Over::Landed {
                commit: Revision::new("c9"),
            },
            kept: Some(Kept::Holds { holds: holds() }),
        },
        readiness: readiness(),
        stages: vec![StageHeld {
            name: "code".into(),
            state: StageState::Begun,
            starts: 2,
            sent_back: Some("the checks failed".into()),
            untaken: Some(Untaken {
                question: Some("which design?".into()),
                words: Some("the second".into()),
            }),
            refused_part: Some("words".into()),
            refused_setting: Some("the program nothing-here, from host-kind".into()),
            end: Some(StageEnd {
                ran: None,
                left_in_pane: false,
                head: Some(Revision::new("c3")),
                report: Some("/s/conclusion.md".into()),
                words: Some("which design?".into()),
                set: Some(asked_set()),
                needs: Some(StopKind::FoundWork),
                addressee: Some("east/planner".into()),
                last_words: Some("I could not sign in".into()),
                commits: vec![Revision::new("c3")],
                commit_count: 1,
                screen: Some("Bypass Permissions mode".into()),
                made: made(),
                group: Some(Box::new(GroupHeld {
                    index: 1,
                    number: Some("2".into()),
                    title: Some("Two".into()),
                    tasks: vec!["2.1 do it".into()],
                })),
                unsettled: Some(Box::new(unsettled())),
                open_until: None,
                closed: None,
                idle_since: Some(1700),
                no_round_on: None,
            }),
            room: Some(RoomWait {
                context: Some("the source boom of its context could not be read".into()),
                live_unread: None,
                live: vec![],
                left: None,
                order: 3,
                words: Some("the merge queue's words".into()),
                carry: Some(CarryFrom {
                    start: Identity {
                        start: 1,
                        ..identity()
                    },
                    cause: CarryCause::Spent,
                    carry: true,
                    why: None,
                    resumed_by: None,
                }),
            }),
            wait_recorded: Some(2),
            made_from: Some(1),
            counts: Some(Counted {
                start: 1,
                at: 3,
                head: Revision::new("c1"),
                made_from: 1,
                boom: Some(BoomEntry::Read { entry: 40 }),
            }),
            start: Some(StartHeld {
                command: false,
                n: 2,
                started_at: 5,
                start_head: Revision::new("c2"),
                made_from: 2,
                words: Some("the second".into()),
                identity: identity(),
                secret: Secret("s3cret".into()),
                program: "agent".into(),
                settings: Settings {
                    mode: Some(programs()),
                    ..settings()
                },
                from: BTreeMap::from([
                    (
                        "model".into(),
                        Given {
                            layer: Layer::Repository,
                            value: "opus".into(),
                            file: None,
                        },
                    ),
                    (
                        "mode".into(),
                        Given {
                            layer: Layer::Launch,
                            value: programs().written(),
                            file: None,
                        },
                    ),
                    (
                        "env.AGENT_HOME".into(),
                        Given {
                            layer: Layer::Account,
                            value: "~/.agent-work".into(),
                            file: None,
                        },
                    ),
                    (
                        "programs.agent.settings.line".into(),
                        Given {
                            layer: Layer::HostStream,
                            value: r#"{"type":"command","command":"work-line"}"#.into(),
                            file: None,
                        },
                    ),
                    (
                        "programs.agent.settings.tips".into(),
                        Given {
                            layer: Layer::Host,
                            value: "false".into(),
                            file: Some("/home/operator/.config/agent/settings.json".into()),
                        },
                    ),
                ]),
                account: Some(AccountHeld {
                    pool: "work".into(),
                    name: "work-2".into(),
                    from: AccountFrom::Strategy,
                    pool_from: Some(PoolFrom::Stream),
                }),
                start_record: start_record(),
                holds: None,
                standing: None,
                parts: vec![],
                record: Some("record-1".into()),
                prompt: prompt(),
                begun_at: Some(75),
                inbox: Some(true),
                first_quiet: Some(100),
                last_head: Revision::new("c3"),
                last_head_move: 90,
                past_limit: true,
                printed: Some("cd /r/places/bump--one && agent 'bump it'".into()),
                group: Some(GroupHeld {
                    index: 1,
                    number: Some("2".into()),
                    title: Some("Task groups".into()),
                    tasks: vec!["2.1 add the groups".into(), "2.2 read them".into()],
                }),
                may_name: vec!["east/ops".into(), "west/ops".into()],
                opening: Some("4242@Thu Oct 30 15:45:50 2026".into()),
                dialog: Some(Dialog {
                    words: "New MCP server found in .mcp.json: docs".into(),
                    since: 6,
                }),
                conversation: Some(Conversation {
                    from: 1,
                    cause: CarryCause::Spent,
                    carried: true,
                    why: None,
                }),
                session: Some(SessionHeld {
                    name: Some("office".into()),
                    from: SessionFrom::Launch,
                }),
                label: Some(LabelHeld {
                    name: "operation".into(),
                    from: LabelFrom::Kind,
                    selector: None,
                }),
                terminal: Some(ProfileHeld {
                    profile: "fake".into(),
                    from: NamedBy::Stream,
                }),
                stream: None,
                own: Some(OwnHeld {
                    files: vec![OwnFile {
                        layer: Layer::Host,
                        written: "~/.config/agent/settings.json".into(),
                        read: "/home/operator/.config/agent/settings.json".into(),
                        left_out: vec!["env".into()],
                    }],
                    passed: Some("--own /state/places/x/agent/own.json".into()),
                }),
                answered: 0,
                amendments: vec!["4f0d6b7c8a914e3f9c2b1a0d5e6f7081".into()],
                carries: vec![1],
                hibernated: None,
                resumes: vec![],
                handing: None,
                counts: Some(Counted {
                    start: 1,
                    at: 3,
                    head: Revision::new("c1"),
                    made_from: 1,
                    boom: Some(BoomEntry::Read { entry: 40 }),
                }),
                boom: Some(BoomEntry::Read { entry: 42 }),
                asked: Some(Ask {
                    at: 9,
                    head: Revision::new("c3"),
                    made_from: 3,
                    boom: Some(BoomEntry::Read { entry: 44 }),
                }),
                span: None,
                asking_since: None,
                waiting_read: None,
                unread_since: None,
                own_work_since: None,
                named: false,
                unanswered: None,
                observed: None,
                outlives_since: None,
                ended_quiet_at: None,
                stop_asked: false,
                word_at: Some(Revision::new("c6")),
            }),
            since: Some(120),
            session: None,
            round: None,
        }],
        current: Some(0),
        submission: SubmissionHeld {
            due: true,
            submits: 2,
            submitting: true,
            send_backs: 1,
            id: Some("7".into()),
            request: Some("56".into()),
            before: Some("3".into()),
            verdict: Some(Verdict::Conflict {
                files: vec!["src/lib.rs".into()],
                words: "conflicts with main".into(),
            }),
            onto: Some(Revision::new("m2")),
            waiting: Some("withdrawn".into()),
            waiting_since: Some(130),
            unread: Some("the merge queue is down".into()),
            passed_over: vec![PassedOver {
                branch: "bolt/x".into(),
                words: "bolt/x's policy cannot be read".into(),
            }],
            landing_refused: false,
            cut_off: true,
            earlier: vec![],
            request_read: Some(125),
            unanswered: Some(SubmitUnanswered {
                times: 2,
                at: 126,
                words: "the push got no answer".into(),
            }),
            sent: Some(Revision::new("c7")),
            past_refusal: true,
        },
        failures: vec!["the agent did not end".into()],
        priority: -3,
        priority_from: PriorityHeld {
            from: PriorityFrom::Control,
            control: Some("ctl-1".into()),
        },
        shown: Some("code · working; 1 running".into()),
        ends: ends(),
        role: Some("madswan/planner".into()),
        unwoken: BTreeMap::from([(
            "madswan/ops".to_string(),
            "the host's configuration names no role for madswan/ops".to_string(),
        )]),
        moves: vec![
            AccountMove {
                on: MoveOn::Stage {
                    stage: "code".into(),
                },
                from: "work-1".into(),
                to: "work-2".into(),
                why: MoveWhy::Spent,
                at: 110,
                carried: Some(true),
                window: None,
                until: None,
            },
            AccountMove {
                on: MoveOn::Stage {
                    stage: "review".into(),
                },
                from: "work-1".into(),
                to: "work-2".into(),
                why: MoveWhy::Full,
                at: 110,
                carried: None,
                window: None,
                until: None,
            },
        ],
        unsettled: vec![UnsettledStart {
            stage: "code".into(),
            start: 1,
            at: 4,
            unsettled: unsettled(),
        }],
        amendments: vec![AmendmentHeld {
            amendment: Amendment {
                id: "4f0d6b7c8a914e3f9c2b1a0d5e6f7081".into(),
                follows: Some("0a1b2c3d4e5f60718293a4b5c6d7e8f9".into()),
                made_by: None,
                claims: vec![AmendedClaim {
                    claim: "a-lock-is-one-files@5ae0c91b7d24".into(),
                    replaces: "a-lock-is-one-files@4f0d6b7c8a91".into(),
                }],
                words: "Lock the file, and not its folder.".into(),
                change: "Take the lock on the file.".into(),
            },
            kept_at: 6,
            queued: true,
            receipts: vec![
                AmendmentReceipt {
                    stage: "code".into(),
                    start: 1,
                    by: AmendmentBy::Message,
                    at: 7,
                },
                AmendmentReceipt {
                    stage: "review".into(),
                    start: 2,
                    by: AmendmentBy::Prompt,
                    at: 9,
                },
            ],
        }],
        uncarried: vec![UncarriedStart {
            stage: "code".into(),
            start: 3,
            at: 8,
            words: "the start that carried its conversation ended before it said it started".into(),
        }],
        terminals: vec![ProfileHeld {
            profile: "printed".into(),
            from: NamedBy::Host,
        }],
        waiting: Some(Waiting {
            on: WaitingOn {
                act: Act::Retry,
                stage: Some("review".into()),
                why: Waits::KindWaits,
                since: Some(140),
                words: Some("its kind has review wait for its caller".into()),
                open_until: None,
                closed: None,
                cut_off_by: None,
            },
            stalled: true,
        }),
        stall_after: 30 * 60,
        fixes: vec![],
        contested: None,
        trace: None,
        waits: vec![],
        forecast: None,
        chart: None,
        done_moves: vec![],
        answered_controls: BTreeMap::new(),
        take: TakeHeld::default(),
        start_holds: vec![],
        closed: None,
        asks: vec![],
    }
}

/// A start's record: the program, the account, two digests, no value,
/// the mode its profile passed and the session it resumes.
fn start_record() -> StartRecord {
    StartRecord {
        program: "agent".into(),
        account: Some("work-2".into()),
        env: BTreeMap::from([
            ("AGENT_HOME".into(), "9f2c".into()),
            ("FLUME_AGENT".into(), "41ab".into()),
        ]),
        mode: Some("careful".into()),
        session: Some("4e3c05c8-51c4-4449-8577-4f7038e394bf".into()),
    }
}

/// An agent begun without one variable, with another value of a second,
/// under another program, in another conversation than its start resumes
/// and in another mode than its start asked.
fn unsettled() -> Unsettled {
    Unsettled {
        missing: vec!["AGENT_HOME".into()],
        different: vec!["FLUME_STAGE".into()],
        program: true,
        session: true,
        mode: Some(ModeBegan {
            asked: "careful".into(),
            began: Some("ask-each".into()),
        }),
        process: false,
    }
}

fn ends() -> Vec<EndHeld> {
    vec![
        EndHeld {
            of: EndOf::Stage {
                stage: "code".into(),
                start: 2,
                state: StageState::Delivered,
                quiet_from: None,
                answered: 0,
                end: Box::new(StageEnd {
                    head: Some(Revision::new("c3")),
                    ..StageEnd::default()
                }),
            },
            read_at: 140,
            delivery_recorded: true,
            answer: None,
            claim: None,
        },
        EndHeld {
            of: EndOf::Stage {
                stage: "code".into(),
                start: 3,
                state: StageState::Stuck,
                quiet_from: Some(160),
                answered: 0,
                end: Box::new(StageEnd {
                    last_words: Some("I am waiting".into()),
                    commits: vec![Revision::new("c4")],
                    screen: Some("the agent's screen".into()),
                    ..StageEnd::default()
                }),
            },
            read_at: 170,
            delivery_recorded: false,
            answer: None,
            claim: None,
        },
        EndHeld {
            of: EndOf::Submission {
                submit: 2,
                verdict: Verdict::Landed {
                    commit: Revision::new("c9"),
                    place_removed: false,
                    branch_removed: false,
                },
                earlier: false,
            },
            read_at: 180,
            delivery_recorded: true,
            answer: None,
            claim: None,
        },
        EndHeld {
            of: EndOf::Stall {
                since: 190,
                waiting: "a retry of code".into(),
                answerer: Some("east/operator".into()),
                stop_short: Some(Box::new(StopShortWaited {
                    words: Some("Which queue does east run?".into()),
                    needs: Some(StopKind::NeedsAnswer),
                    key: "stage/code/1/ended-short".parse().unwrap(),
                    addressee: Some("west/ops".into()),
                })),
                answerer_read: true,
            },
            read_at: 490,
            delivery_recorded: false,
            answer: None,
            claim: None,
        },
    ]
}

/// A place's drive: a held state of an attached drive keeps it in its
/// place and reads it back; one of `local` writes no drive and reads back
/// as `local` (a-places-drive-is-the-one-its-launch-names).
#[test]
fn a_places_drive() {
    let attached = held();
    let json = serde_json::to_value(&attached).expect("a held state as JSON");
    assert_eq!(json["place"]["drive"], "drv-a", "{json}");
    round_trips(attached.clone());

    let mut local = attached;
    local.place.drive = LOCAL_DRIVE.into();
    let json = serde_json::to_value(&local).expect("a held state as JSON");
    assert!(json["place"].get("drive").is_none(), "{json}");
    round_trips(local.clone());
    assert_eq!(local.place.place_ref().drive, "local");
}

#[test]
fn a_launch() {
    round_trips(Launch {
        params: None,
        repository: "/r".into(),
        kind: "bump".into(),
        name: "one".into(),
        base: "main".into(),
        brief: Some("bump it".into()),
        declaration: Some("kinds.toml".into()),
        settings: BTreeMap::from([("code".into(), settings())]),
        every_stage: settings(),
        mark: Some("team-a".into()),
        priority: 5,
        recipients: vec!["operator".into()],
        stall_after: Some(30 * 60),
        stream: Some("work".into()),
        intent: Some("the-surfaces".into()),
        from_place: Some(PlaceId::new("/r/places/turn--east-ops")),
        drive: Some("drv-a".into()),
        take_up: Some(Revision::new("5598233e9f0c2b3a5598233e9f0c2b3a5598233e")),
        title: Some("A settle reads each place once".into()),
        goals: Some("Ship the surfaces.\n".into()),
        intent_brief: Some("The surfaces are quick".into()),
        rules: vec!["b-rule@2".into(), "a-rule@1".into()],
        priority_from: PriorityFrom::Launch,
        elaboration: None,
        id: Some("unit-7f3a".into()),
    });
    // A launch that names no drive writes none, and reads back with none
    // (a-places-drive-is-the-one-its-launch-names); and one that names no
    // head to take up writes none
    // (one-live-place-for-each-repository-kind-and-name).
    let json = serde_json::to_value(Launch::default()).expect("a launch as JSON");
    assert!(json.get("drive").is_none(), "{json}");
    assert!(json.get("take_up").is_none(), "{json}");
    // A role's run's launch reports to its address, written `role-run`.
    round_trips(RecipientsFrom::RoleRun);
    assert_eq!(
        serde_json::to_value(RecipientsFrom::RoleRun).unwrap(),
        serde_json::json!({"from": "role-run"})
    );
}

#[test]
fn a_launchs_id_and_its_take_up_round_trip() {
    let head = Revision::new("5598233e9f0c2b3a5598233e9f0c2b3a5598233e");
    let json = serde_json::to_value(Launch::default()).expect("a launch as JSON");
    assert!(json.get("id").is_none(), "{json}");
    round_trips(Launch {
        id: Some("unit-7f3a".into()),
        take_up: Some(head.clone()),
        ..Launch::default()
    });
    let mut place = held().place;
    let json = serde_json::to_value(&place).expect("a place as JSON");
    assert!(json.get("launch_id").is_none(), "{json}");
    assert!(json.get("elaboration").is_none(), "{json}");
    assert!(json.get("take_up").is_none(), "{json}");
    place.launch_id = Some("unit-7f3a".into());
    place.elaboration = Some("5e0c3b1f9a2d47c8b6e1d0a4f7c92b35".into());
    place.take_up = Some(head.clone());
    round_trips(place);
    round_trips(EndOf::Over {
        over: Over::Dropped,
        words: Some("its caller dropped it".into()),
        head: Some(head),
    });
}

#[test]
fn a_launchs_title_round_trips() {
    // A launch and a place that hold no title write none, so one kept
    // before titles reads as one that holds none
    // (flume-lands-a-place-under-its-title-and-its-kinds-type).
    let title = Some("A settle reads each place once".to_string());
    let json = serde_json::to_value(Launch::default()).expect("a launch as JSON");
    assert!(json.get("title").is_none(), "{json}");
    round_trips(Launch::default());
    round_trips(Launch {
        title: title.clone(),
        ..Launch::default()
    });
    let mut place = held().place;
    let json = serde_json::to_value(&place).expect("a place as JSON");
    assert!(json.get("title").is_none(), "{json}");
    round_trips(place.clone());
    place.title = title;
    round_trips(place);
}

#[test]
fn a_places_goals_and_intent_words_round_trip() {
    // A launch and a place that hold neither write neither, so one kept
    // before them reads as one that holds none.
    let none = |json: &serde_json::Value| {
        assert!(json.get("goals").is_none(), "{json}");
        assert!(json.get("intent_brief").is_none(), "{json}");
    };
    none(&serde_json::to_value(Launch::default()).expect("a launch as JSON"));
    round_trips(Launch::default());
    let goals = "# Goals\n\nEach page is quick.\n".to_string();
    let words = "The checkout is quick\n\nA buyer waits for nothing.".to_string();
    round_trips(Launch {
        intent: Some("checkout-is-quick".into()),
        goals: Some(goals.clone()),
        intent_brief: Some(words.clone()),
        ..Launch::default()
    });
    let mut place = held().place;
    none(&serde_json::to_value(&place).expect("a place as JSON"));
    round_trips(place.clone());
    place.goals = Some(GivenText {
        from: TextFrom::Repository,
        text: goals,
        version: None,
    });
    place.intent_brief = Some(GivenText {
        from: TextFrom::Claims,
        text: words,
        version: Some("93d0eae827c6".into()),
    });
    let json = serde_json::to_value(&place).expect("a place as JSON");
    assert_eq!(json["goals"]["from"], "repository");
    assert_eq!(json["intent_brief"]["from"], "claims");
    round_trips(place);
    assert_eq!(TextFrom::Launch.to_string(), "launch");
}

/// A launch and a place that name no rule write none, so one kept before
/// rules reads as one that names none.
#[test]
fn a_launchs_rules_round_trip() {
    let rules = vec!["b-rule@2".to_string(), "a-rule@1".to_string()];
    let json = serde_json::to_value(Launch::default()).expect("a launch as JSON");
    assert!(json.get("rules").is_none(), "{json}");
    round_trips(Launch::default());
    round_trips(Launch {
        rules: rules.clone(),
        ..Launch::default()
    });
    let mut place = held().place;
    let json = serde_json::to_value(&place).expect("a place as JSON");
    assert!(json.get("rules").is_none(), "{json}");
    round_trips(place.clone());
    place.rules = rules;
    let json = serde_json::to_value(&place).expect("a place as JSON");
    assert_eq!(json["rules"], serde_json::json!(["b-rule@2", "a-rule@1"]));
    round_trips(place);
}

/// kinds-profile's "A kind kept by an older flume".
#[test]
fn a_kind_kept_with_no_type_reads() {
    let kept = serde_json::to_value(kind()).expect("a kind as JSON");
    assert!(kept.get("lands_as").is_none(), "{kept}");
    let read: Kind = serde_json::from_value(kept).expect("a kind with no type");
    assert_eq!(read, kind());
    assert_eq!(read.lands_as, None);
    round_trips(Kind {
        lands_as: Some("feat".into()),
        ..kind()
    });
}

#[test]
fn a_statechart_kind() {
    // A statechart kind with a stage of entries and a stage of a rule reads
    // back as written; a kind with none reads with no statechart, and
    // writes none.
    round_trips(statechart_kind());
    assert!(statechart_kind().is_statechart());
    let json = serde_json::to_value(kind()).expect("a kind as JSON");
    assert!(json.get("statechart").is_none(), "{json}");
    let read: Kind = serde_json::from_value(json).expect("a kind with no statechart");
    assert_eq!(read.statechart, None);
    assert!(!read.is_statechart());
    assert_eq!(Join::Any.to_string(), "any");
    assert_eq!(Join::Count(3).to_string(), "count:3");
}

#[test]
fn a_place_of_an_older_flume_reads() {
    // One that says neither the commit that its submission holds, nor whether
    // its caller went past a refused landing, nor the last stages of its
    // statechart, reads with none of them known.
    let mut place = held();
    place.chart = Some(ChartHeld {
        again: None,
        last: vec!["stages.test".into()],
        state: ObjectHeld::default(),
        template: String::new(),
        answers: vec![],
        stages: BTreeMap::new(),
        words: None,
        over: false,
        decisions: vec![],
    });
    let mut json = serde_json::to_value(&place).expect("held state as JSON");
    let newer = [
        ("submission", "sent"),
        ("submission", "past_refusal"),
        ("chart", "last"),
    ];
    for (of, field) in newer {
        let of = json[of].as_object_mut().expect("an object");
        assert!(of.remove(field).is_some(), "{field} was not written");
    }
    let read: HeldState = serde_json::from_value(json).expect("an older place");
    place.submission.sent = None;
    place.submission.past_refusal = false;
    place.chart.as_mut().expect("a chart").last = vec![];
    assert_eq!(read, place);
}

#[test]
fn a_statechart_places_held_state() {
    // A statechart place's held state, its engine state, an answer, a
    // stage's entry and two sessions held as its stages, reads back as
    // written; a simple kind's place writes no chart and no session.
    let mut chart = held();
    chart.place.kind = statechart_kind();
    let session = |n: u32, file: &str| {
        let mut held_stage = held().stages[0].clone();
        held_stage.name = format!("stages.test#1/{n}");
        held_stage.session = Some(ChartSession {
            command: vec![],
            stage: "stages.test".into(),
            entry: 1,
            n,
            file: Some(file.into()),
            declared: Stage {
                deliverables: vec![Deliverable::CommittedReport {
                    path: format!("results/{file}"),
                }],
                ..stage()
            },
        });
        held_stage
    };
    chart.stages = vec![session(1, "personas/a.md"), session(2, "personas/b.md")];
    chart.chart = Some(ChartHeld {
        again: Some("test#1/1".into()),
        last: vec!["stages.test".into()],
        state: ObjectHeld {
            regions: BTreeMap::from([
                ("stages".into(), "test".into()),
                ("stages.test.run".into(), "working".into()),
            ]),
            entered_at: BTreeMap::from([
                ("stages".into(), 1_000),
                ("stages.test.run".into(), 1_000),
            ]),
            counters: BTreeMap::from([("tries".into(), 1)]),
            applied: vec!["stages#1".into()],
            set_aside: BTreeMap::from([(
                "stages.test#1".into(),
                BTreeMap::from([("run".into(), "sent-back".into())]),
            )]),
        },
        template: "[kinds.stage]\nversion = 1\n".into(),
        answers: vec![AnswerGiven {
            id: "stages#1".into(),
            region: "stages".into(),
            answer: "retry".into(),
            by: "operator".into(),
            at: 900,
        }],
        stages: BTreeMap::from([(
            "stages.test".into(),
            ChartStageHeld {
                entry: 2,
                send_backs: 1,
            },
        )]),
        words: Some("the second persona fails".into()),
        over: false,
        decisions: vec![DecisionHeld {
            region: "stages".into(),
            state: "stopped".into(),
            kind: "stalled".into(),
            answers: vec!["retry".into(), "drop".into()],
            shows: vec!["the persona that failed".into()],
            since: Some(1_200),
        }],
    });
    round_trips(chart.clone());
    assert_eq!(
        chart.stages[1]
            .session
            .as_ref()
            .map(ChartSession::name)
            .as_deref(),
        Some("stages.test#1/2")
    );
    assert_eq!(
        chart.declared(1).deliverables,
        vec![Deliverable::CommittedReport {
            path: "results/personas/b.md".into()
        }]
    );
    let held_state = chart.chart.as_ref().map(|chart| chart.state.clone());
    let state = held_state.as_ref().map(ObjectHeld::state);
    assert_eq!(
        state.as_ref().map(ObjectHeld::of),
        held_state,
        "the engine's state and back"
    );
    let simple = held();
    let json = serde_json::to_value(&simple).expect("held state as JSON");
    assert!(json.get("chart").is_none(), "{json}");
    assert!(json["stages"][0].get("session").is_none(), "{json}");
    assert_eq!(simple.declared(0), &simple.place.kind.stages[0]);
}

#[test]
fn a_held_state_with_a_command_stage() {
    // A statechart kind whose state `main.move` runs a command, a program
    // of each of the three kinds among its words.
    let mut kind = statechart_kind();
    let command = |program: CommandProgram| ChartStage {
        policy: Policy::Auto,
        agents: ChartAgents::Entries(vec![]),
        join: Join::All,
        deliverables: vec![],
        prompt: None,
        on_fail: None,
        send_back_limit: Some(1),
        command: Some(StageCommand {
            program,
            arguments: vec!["--level".into(), "{{params}}".into()],
        }),
        standing: None,
        context: None,
    };
    if let Some(chart) = kind.statechart.as_mut() {
        chart.stages.insert(
            "main.move".into(),
            command(CommandProgram::Repository(".config/bin/move".into())),
        );
        chart.stages.insert(
            "main.package".into(),
            command(CommandProgram::Host("/p/update/bin/move".into())),
        );
        chart.stages.insert(
            "main.tool".into(),
            command(CommandProgram::Named("move".into())),
        );
    }
    round_trips(kind.clone());
    let words: Vec<&str> = kind.statechart.as_ref().unwrap().stages["main.move"]
        .command
        .as_ref()
        .unwrap()
        .words()
        .collect();
    assert_eq!(words, [".config/bin/move", "--level", "{{params}}"]);

    // A place with parameters, a command's start, its failed end, and the
    // place waiting on its caller for the failed command stage.
    let mut place = held();
    place.place.kind = kind;
    place.place.params = Some("/r/places/update--one/.flume/params".into());
    let mut run = held().stages[0].clone();
    run.name = "main.move#1/1".into();
    run.state = StageState::Failed;
    run.session = Some(ChartSession {
        stage: "main.move".into(),
        entry: 1,
        n: 1,
        file: None,
        declared: Stage {
            deliverables: vec![Deliverable::Commits],
            agents: vec![],
            ..stage()
        },
        command: vec![
            "/r/places/update--one/.config/bin/move".into(),
            "--level".into(),
            "/r/places/update--one/.flume/params".into(),
        ],
    });
    if let Some(start) = run.start.as_mut() {
        start.command = true;
        start.account = None;
    }
    run.end = Some(StageEnd {
        words: Some("main.move#1/1 exited with 2".into()),
        ran: Some(Ran {
            exit: Some(2),
            output: "/r/places/update--one/.flume/ran/a/output.log".into(),
            went_to: None,
        }),
        ..StageEnd::default()
    });
    place.stages = vec![run];
    place.waiting = Some(Waiting {
        on: WaitingOn {
            act: Act::Retry,
            stage: Some("main.move".into()),
            why: Waits::Failed,
            since: Some(150),
            words: Some("main.move#1/1 exited with 2".into()),
            open_until: None,
            closed: None,
            cut_off_by: None,
        },
        stalled: false,
    });
    round_trips(place.clone());
    round_trips(Launch {
        params: Some("{\"level\": \"patch\"}\n".into()),
        ..Launch::default()
    });
    assert_eq!(StageState::Failed.word(), "failed");
    assert!(StageState::Failed.ends_a_run());
    assert_eq!(StageState::of_outcome("failed"), Some(StageState::Failed));
    let json = serde_json::to_value(StageState::Failed).unwrap();
    assert_eq!(json, serde_json::json!("failed"));
    let json = serde_json::to_value(Ran {
        exit: None,
        output: "/o".into(),
        went_to: None,
    })
    .unwrap();
    assert!(json.get("exit").is_none(), "{json}");
    assert!(json.get("went_to").is_none(), "{json}");
    assert_eq!(StageState::Exited.word(), "exited");
    assert!(StageState::Exited.ends_a_run());
    assert_eq!(StageState::of_outcome("exited"), None, "no outcome");
    let taken = Ran {
        exit: Some(4),
        output: "/o".into(),
        went_to: Some("passed".into()),
    };
    assert_eq!(
        taken.taken().as_deref(),
        Some("exited with 4, went to passed")
    );
    let json = serde_json::to_value(&taken).unwrap();
    assert_eq!(json["went_to"], "passed");
    round_trips(taken);

    // A place with no command stage and no parameters writes no command,
    // no parameters and no run.
    let json = serde_json::to_value(held()).expect("held state as JSON");
    assert!(json["place"].get("params").is_none(), "{json}");
    assert!(
        json["stages"][0]["start"].get("command").is_none(),
        "{json}"
    );
    assert!(json["stages"][0]["end"].get("ran").is_none(), "{json}");
    let json = serde_json::to_value(statechart_kind()).expect("a kind as JSON");
    let stages = &json["statechart"]["stages"];
    assert!(stages["stages.build"].get("command").is_none(), "{json}");
    let read: Kind = serde_json::from_value(json).expect("a kind with no command stage");
    assert!(read
        .statechart
        .unwrap()
        .stages
        .values()
        .all(|stage| stage.command.is_none()));
    let json = serde_json::to_value(Launch::default()).expect("a launch as JSON");
    assert!(json.get("params").is_none(), "{json}");
}

#[test]
fn an_intent_by_its_name_or_its_repository_and_base() {
    let named = IntentKey::Launch {
        name: "the-surfaces".into(),
        digest: "d1".into(),
    };
    let based = IntentKey::Base {
        repository: "/r".into(),
        base: "main".into(),
        digest: "d2".into(),
    };
    round_trips(named.clone());
    round_trips(based.clone());
    assert_eq!((named.digest(), based.digest()), ("d1", "d2"));
    assert_eq!(
        serde_json::to_value(&named).unwrap()["from"],
        serde_json::json!("launch")
    );
    assert_eq!(
        serde_json::to_value(&based).unwrap()["from"],
        serde_json::json!("base")
    );
}

#[test]
fn the_waiting_move_and_the_stall_bound() {
    let held = held();
    round_trips(held.waiting.clone().unwrap());
    for act in [
        Act::Retry,
        Act::Stop,
        Act::Drop,
        Act::Done,
        Act::Finish,
        Act::Message,
        Act::Needs,
        Act::Priority,
        Act::Answer,
        Act::Decide,
    ] {
        round_trips(act);
    }
    for why in [
        Waits::KindWaits,
        Waits::Answer,
        Waits::Context,
        Waits::Lost,
        Waits::NeverBegun,
        Waits::Dialog,
        Waits::Unready,
        Waits::Refused,
        Waits::Stopped,
        Waits::PastBound,
        Waits::Submission,
        Waits::Delivered,
        Waits::Unsubmitted,
        Waits::ForgeRefused,
        Waits::Decision,
        Waits::Failed,
        Waits::Amendment,
    ] {
        round_trips(why);
    }
    round_trips(HeldState {
        waiting: None,
        ..held
    });
    let launch = serde_json::to_value(Launch::default()).unwrap();
    assert!(launch.get("stall_after").is_none(), "no bound written");
    let launch: Launch = serde_json::from_value(launch).unwrap();
    assert_eq!(launch.stall_after, None);
}

#[test]
fn a_moves_words() {
    let on = |act, stage: Option<&str>| WaitingOn {
        act,
        stage: stage.map(str::to_string),
        why: Waits::Answer,
        since: Some(1),
        words: Some("which?".into()),
        open_until: None,
        closed: None,
        cut_off_by: None,
    };
    assert_eq!(
        on(Act::Retry, Some("construct")).move_words(),
        "a retry of construct"
    );
    assert_eq!(
        on(Act::Retry, None).move_words(),
        "a retry of the submission"
    );
    assert_eq!(on(Act::Done, None).move_words(), "done");
    let mut other = on(Act::Retry, Some("construct"));
    other.words = None;
    other.since = Some(9);
    assert!(other.same_move(&on(Act::Retry, Some("construct"))));
    assert!(!other.same_move(&on(Act::Retry, Some("code"))));
}

#[test]
fn a_held_state() {
    round_trips(held());
    // A start's last ask of each Boom entry, its stage's count holding
    // one, and an answer's take holding its ask, each read back as
    // written.
    let mut unread = held();
    if let Some(start) = unread.stages[0].start.as_mut() {
        start.boom = None;
        start.asked = Some(Ask {
            at: 9,
            head: Revision::new("c3"),
            made_from: 3,
            boom: Some(BoomEntry::Unread {
                reason: "the store cannot be opened".into(),
            }),
        });
    }
    round_trips(unread.clone());
    let json = serde_json::to_value(&unread).expect("held state as JSON");
    assert_eq!(
        json["stages"][0]["start"]["asked"]["boom"],
        serde_json::json!({ "unread": { "reason": "the store cannot be opened" } })
    );
    assert_eq!(
        json["stages"][0]["counts"]["boom"],
        serde_json::json!({ "read": { "entry": 40 } })
    );
    assert!(json["stages"][0]["start"].get("boom").is_none());
    let mut taking = held();
    if let Some(end) = taking.ends.first_mut() {
        end.claim = Some(AnswerClaim {
            amendments: vec![],
            by: Some("east/ops".into()),
            key: None,
            at: 500,
            until: 1400,
            host: Some("deneb".into()),
            process: Some("4242@100.000000".into()),
            words: Some("Use the second.".into()),
            act: Some(Act::Retry),
            handed: true,
            sent: None,
            ask: Some(Ask {
                at: 500,
                head: Revision::new("c2"),
                made_from: 2,
                boom: None,
            }),
            answers: Some(picked()),
        });
    }
    round_trips(taking.clone());
    let json = serde_json::to_value(&taking).expect("held state as JSON");
    assert_eq!(
        json["ends"][0]["claim"]["ask"],
        serde_json::json!({ "at": 500, "head": "c2", "made_from": 2 })
    );
    // The address the launch read from its clone's origin is written.
    let json = serde_json::to_value(held()).expect("held state as JSON");
    assert_eq!(json["place"]["address"], "acme/acme");
    assert_eq!(
        held().place.repository_name(),
        RepositoryName {
            address: Some("acme/acme".into()),
            folder: "/r".into(),
        }
    );
    // A place whose clone names no address writes none, and is named by
    // its folder.
    let mut unaddressed = held();
    unaddressed.place.address = None;
    assert_eq!(
        unaddressed.place.repository_name(),
        RepositoryName::of_folder("/r")
    );
    let written = serde_json::to_value(&unaddressed).expect("held state as JSON");
    assert!(written["place"].get("address").is_none());
    round_trips(unaddressed);
    round_trips(start_record());
    round_trips(StartRecord {
        account: None,
        ..start_record()
    });
    for phase in [
        Phase::Making { by: "c1".into() },
        Phase::Live,
        Phase::Gone {
            over: Over::Dropped,
            at: None,
            stopped: None,
        },
        Phase::Gone {
            over: Over::Done,
            at: Some(200),
            stopped: Some("the branch fix/a stays: git's words".into()),
        },
        Phase::Tidied {
            over: Over::Landed {
                commit: Revision::new("c9"),
            },
            at: 200,
            pending_for: vec!["operator".into()],
        },
        Phase::Over {
            over: Over::Done,
            kept: Some(Kept::Teardown {
                step: "release".into(),
                words: "busy".into(),
            }),
        },
        Phase::Over {
            over: Over::Dropped,
            kept: Some(Kept::AgentLive {
                identity: identity().to_string(),
            }),
        },
        Phase::Over {
            over: Over::Dropped,
            kept: Some(Kept::Unreadable {
                reason: "down".into(),
            }),
        },
    ] {
        round_trips(phase);
    }
}

#[test]
fn a_held_state_with_a_stream_an_account_and_a_record() {
    // A place in a stream with where it came from, an intent, and a start
    // under an account with its start's record, which holds each
    // variable's digest by its name and no value.
    let state = held();
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    assert_eq!(json["place"]["stream"]["name"], "work");
    assert_eq!(json["place"]["intent"]["name"], "the-surfaces");
    let start = &json["stages"][0]["start"];
    assert_eq!(start["account"]["name"], "work-2");
    assert_eq!(start["start_record"]["account"], "work-2");
    assert_eq!(start["start_record"]["env"]["AGENT_HOME"], "9f2c");
    assert_eq!(start["from"]["env.AGENT_HOME"]["layer"], "account");
}

/// The seam-contracts spec's scenario "The address".
#[test]
fn a_places_address_is_never_a_roles() {
    let mut place = held().place;
    place.kind.name = "fix".into();
    place.name = "one".into();
    place.token = Some("0a1b2c3d".into());
    let address = place.address().expect("the place's address");
    assert_eq!(address, "place/fix--one/0a1b2c3d");
    assert_eq!(place_of(&address), Some(("fix--one", "0a1b2c3d")));
    assert!(!is_address(&address));
    for other in ["east/planner", "place/fix--one", "place/fix--one/", "ops"] {
        assert_eq!(place_of(other), None, "{other}");
    }
    place.token = None;
    assert_eq!(place.address(), None);
}

/// The seam-contracts spec's scenario "A send to a session with no answer".
#[test]
fn a_send_to_a_session_with_no_answer_round_trips() {
    let why = "the terminal did not answer within 10 seconds";
    round_trips(ToSession::Unknown { why: why.into() });
    assert_eq!(
        serde_json::to_value(ToSession::Unknown { why: why.into() }).unwrap(),
        serde_json::json!({"unknown": {"why": why}})
    );
}

/// The seam-contracts spec's scenario "Written and read" of "A recipient
/// taken from the launching place".
#[test]
fn a_recipient_from_the_launching_place_round_trips() {
    round_trips(RecipientsFrom::PlaceAgent);
    assert_eq!(
        serde_json::to_value(RecipientsFrom::PlaceAgent).unwrap(),
        serde_json::json!({"from": "place-agent"})
    );
}

#[test]
fn a_held_state_with_where_its_recipients_came_from() {
    // Each of the five a launch takes its recipients from reads back
    // unchanged, the answerer with its source and the standing agent
    // with its name and source; a place with none writes none.
    for from in [
        RecipientsFrom::Launch,
        RecipientsFrom::Environment,
        RecipientsFrom::Session,
        RecipientsFrom::Answerer {
            source: "acme".into(),
        },
        RecipientsFrom::Standing {
            agent: "east-planner".into(),
            source: "acme".into(),
        },
    ] {
        let mut state = held();
        state.place.recipients = vec!["east/operator".into()];
        state.place.recipients_from = Some(from);
        round_trips(state);
    }
    let mut state = held();
    state.place.recipients_from = Some(RecipientsFrom::Answerer {
        source: "acme".into(),
    });
    let json = serde_json::to_value(&state).expect("held state as JSON");
    assert_eq!(json["place"]["recipients_from"]["from"], "answerer");
    assert_eq!(json["place"]["recipients_from"]["source"], "acme");
    let mut standing = held();
    standing.place.recipients_from = Some(RecipientsFrom::Standing {
        agent: "east-planner".into(),
        source: "acme".into(),
    });
    let standing = serde_json::to_value(&standing).expect("held state as JSON");
    assert_eq!(standing["place"]["recipients_from"]["from"], "standing");
    assert_eq!(
        standing["place"]["recipients_from"]["agent"],
        "east-planner"
    );
    assert_eq!(standing["place"]["recipients_from"]["source"], "acme");
    state.place.recipients_from = None;
    let written = serde_json::to_value(&state).expect("held state as JSON");
    assert!(written["place"].get("recipients_from").is_none());
    round_trips(state);
}

#[test]
fn a_held_state_with_a_mode() {
    // The launch gives code a table of programs, the kind gives every
    // stage `edits`, and the start records the value passed and began in
    // another.
    let state = held();
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    assert_eq!(
        json["place"]["settings"]["code"]["mode"],
        serde_json::json!({"agent": "careful", "other": "edits"})
    );
    assert_eq!(
        json["place"]["kind"]["agents"]["every_stage"]["mode"],
        "edits"
    );
    let start = &json["stages"][0]["start"];
    assert_eq!(start["start_record"]["mode"], "careful");
    assert_eq!(
        start["from"]["mode"]["value"],
        r#"{ agent = "careful", other = "edits" }"#
    );
    assert_eq!(
        json["unsettled"][0]["mode"],
        serde_json::json!({"asked": "careful", "began": "ask-each"})
    );
}

#[test]
fn a_held_state_with_an_effort() {
    // The launch gives verify the effort `max` and the kind gives every
    // stage `high`, each its program's own word as written.
    let mut state = held();
    state.place.settings.insert(
        "verify".into(),
        Settings {
            effort: Some("max".into()),
            ..Settings::default()
        },
    );
    state.place.kind.agents.every_stage.effort = Some("high".into());
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    assert_eq!(json["place"]["settings"]["verify"]["effort"], "max");
    assert_eq!(
        json["place"]["kind"]["agents"]["every_stage"]["effort"],
        "high"
    );
    assert_eq!(
        json["place"]["settings"]["code"].get("effort"),
        None,
        "no effort written where none is given"
    );
}

/// The seam-contracts spec's scenarios "A held state with a model's
/// table and an effort's" and "A table that names no program".
#[test]
fn a_held_state_with_a_models_table_and_an_efforts() {
    let table = |entries: &[(&str, &str)]| {
        PerProgram::from_programs(
            entries
                .iter()
                .map(|(program, value)| (program.to_string(), value.to_string()))
                .collect(),
        )
        .expect("a table naming a program")
    };
    let model = table(&[("agent", "large"), ("other", "small")]);
    let mut state = held();
    state.place.every_stage.model = Some(model.clone());
    state.place.every_stage.effort = Some(table(&[("agent", "high")]));
    state.place.kind.agents.every_stage.model = Some("medium".into());
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    assert_eq!(
        json["place"]["every_stage"]["model"],
        serde_json::json!({"agent": "large", "other": "small"})
    );
    assert_eq!(
        json["place"]["every_stage"]["effort"],
        serde_json::json!({"agent": "high"})
    );
    assert_eq!(
        json["place"]["kind"]["agents"]["every_stage"]["model"],
        "medium"
    );
    let read: HeldState = serde_json::from_value(json).expect("read back");
    assert_eq!(read, state);
    assert_eq!(model.entry("agent"), Some("large"));
    assert_eq!(model.entry("nonesuch"), None, "no entry for the program");
    assert_eq!(
        model.written(),
        r#"{ agent = "large", other = "small" }"#,
        "each program in order"
    );
    assert_eq!(model.one(), None, "a table is no value given whole");
    assert!(model.is_table());

    // Settings with one model read it as one value, every
    // program's, and write it back as it was.
    let medium: PerProgram = serde_json::from_str(r#""medium""#).expect("one value");
    assert_eq!(medium, PerProgram::One("medium".into()));
    assert_eq!(medium.entry("agent"), Some("medium"));
    assert_eq!(medium.entry("nonesuch"), Some("medium"));
    assert_eq!(medium.written(), "medium");
    assert_eq!(medium.one(), Some("medium"));
    assert_eq!(PerProgram::from(String::from("medium")), medium);
    assert_eq!(serde_json::to_value(&medium).unwrap(), "medium");
    let settings: Settings = serde_json::from_str(
        r#"{"program":null,"model":"medium","instructions":null,"beside":null}"#,
    )
    .expect("settings with one model");
    assert_eq!(settings.model, Some("medium".into()));
    assert_eq!(settings.effort, None);

    // A table that names no program is refused where it is read.
    let refused = serde_json::from_str::<PerProgram>("{}").expect_err("an empty table");
    assert!(
        refused
            .to_string()
            .contains("the table of programs names no program"),
        "{refused}"
    );
    assert!(
        serde_json::from_str::<Settings>(r#"{"model":{}}"#).is_err(),
        "settings with a model's table naming no program"
    );
    assert_eq!(
        PerProgram::from_programs(BTreeMap::new()),
        Err("the table of programs names no program".to_string())
    );

    // Each is taken whole by the layer above, never merged.
    let over = Settings {
        model: Some(table(&[("other", "tiny")])),
        ..Settings::default()
    };
    let under = Settings {
        model: Some(model.clone()),
        effort: Some("low".into()),
        ..Settings::default()
    };
    let taken = under.under(&over);
    assert_eq!(taken.model, Some(table(&[("other", "tiny")])));
    assert_eq!(taken.effort, Some("low".into()));
}

#[test]
fn a_bare_word_of_a_programs_own() {
    // A program's own value goes under its program's name, never bare,
    // wherever a mode is read.
    let refused = serde_json::from_str::<ModeSetting>(r#""auto""#)
        .expect_err("a bare word of a program's own");
    let words = refused.to_string();
    assert!(words.contains("`auto`"), "{words}");
    assert!(
        words.contains("a program's own value goes under its program's name"),
        "{words}"
    );
    assert!(
        serde_json::from_str::<Settings>(r#"{"mode":"auto"}"#).is_err(),
        "settings with a bare word of a program's own"
    );
    assert!(
        serde_json::from_str::<ModeSetting>("{}").is_err(),
        "a table naming no program"
    );
    for mode in Mode::ALL {
        round_trips(mode);
        round_trips(ModeSetting::Flume(mode));
        round_trips(ModeEntry::Flume(mode));
    }
    round_trips(programs());
    round_trips(ModeEntry::Own("careful".into()));
    round_trips(ModeBegan {
        asked: "careful".into(),
        began: None,
    });
    assert_eq!(
        serde_json::to_value(ModeSetting::Flume(Mode::Full)).unwrap(),
        "full"
    );
}

#[test]
fn a_mode_read_from_its_word() {
    for (word, mode) in [
        ("plan", Mode::Plan),
        ("ask", Mode::Ask),
        ("edits", Mode::Edits),
        ("full", Mode::Full),
    ] {
        assert_eq!(ModeSetting::from_word(word), Ok(ModeSetting::Flume(mode)));
        assert_eq!(mode.to_string(), word);
    }
    let words = ModeSetting::from_word("auto").expect_err("an own value given bare");
    assert_eq!(
        words,
        "the mode `auto` is none of flume's four, plan, ask, edits and full: a program's own \
         value goes under its program's name, as mode = { <program> = \"auto\" }"
    );
    assert!(
        ModeSetting::from_word("Edits").is_err(),
        "a mode is spelled as written"
    );
    assert!(ModeSetting::from_programs(BTreeMap::new()).is_err());
    assert_eq!(
        ModeSetting::from_programs(BTreeMap::from([("agent".into(), "careful".into())])),
        Ok(ModeSetting::Programs(BTreeMap::from([(
            "agent".into(),
            "careful".into()
        )])))
    );
}

#[test]
fn a_mode_as_its_layer_wrote_it() {
    assert_eq!(ModeSetting::Flume(Mode::Edits).written(), "edits");
    assert_eq!(
        programs().written(),
        r#"{ agent = "careful", other = "edits" }"#,
        "each program in order"
    );
}

#[test]
fn an_agents_entry_of_a_mode() {
    // One of the four is every program's; a table's entry is its
    // program's alone, one of the four or an own value, and a program it
    // names no entry for has none.
    let full = ModeSetting::Flume(Mode::Full);
    assert_eq!(full.entry("agent"), Some(ModeEntry::Flume(Mode::Full)));
    assert_eq!(full.entry("other"), Some(ModeEntry::Flume(Mode::Full)));
    assert_eq!(
        programs().entry("agent"),
        Some(ModeEntry::Own("careful".into()))
    );
    assert_eq!(
        programs().entry("other"),
        Some(ModeEntry::Flume(Mode::Edits))
    );
    assert_eq!(programs().entry("third"), None, "no entry for the program");
    assert_eq!(ModeEntry::Own("careful".into()).to_string(), "careful");
    assert_eq!(ModeEntry::Flume(Mode::Plan).to_string(), "plan");
}

#[test]
fn a_start_begun_in_another_mode_in_words() {
    let began = |began: Option<&str>| Unsettled {
        mode: Some(ModeBegan {
            asked: "all".into(),
            began: began.map(String::from),
        }),
        ..Unsettled::default()
    };
    assert_eq!(
        began(Some("ask-each")).words(),
        "in the mode `ask-each`, where its start asked `all`",
        "both modes named"
    );
    assert_eq!(
        began(None).words(),
        "in a mode its word did not name, where its start asked `all`",
        "a mode with none begun"
    );
    assert_eq!(
        Unsettled {
            missing: vec!["AGENT_HOME".into()],
            ..began(Some("ask-each"))
        }
        .words(),
        "without AGENT_HOME, in the mode `ask-each`, where its start asked `all`"
    );
}

#[test]
fn a_start_begun_in_another_conversation_in_words() {
    // The words say another conversation and name no session, which the
    // start's record holds and status never gives.
    let session = start_record().session.expect("a session");
    let other = Unsettled {
        session: true,
        ..Unsettled::default()
    };
    assert_eq!(
        other.words(),
        "in another conversation than the one its start resumes"
    );
    assert!(!other.words().contains(&session), "{}", other.words());
    assert_eq!(
        Unsettled {
            missing: vec!["AGENT_HOME".into()],
            ..other
        }
        .words(),
        "without AGENT_HOME, in another conversation than the one its start resumes"
    );
}

#[test]
fn a_held_state_with_a_carried_start() {
    // A stage waits after a spent agent, its start carries a conversation
    // with its record's session, its move says carried, and the place
    // lists a start carried that did not begin.
    let state = held();
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    let stage = &json["stages"][0];
    assert_eq!(stage["room"]["carry"]["start"]["start"], 1);
    assert_eq!(stage["room"]["carry"]["carry"], true);
    assert!(
        stage["room"]["carry"].get("why").is_none(),
        "a why where it may carry"
    );
    assert_eq!(
        stage["start"]["conversation"],
        serde_json::json!({"from": 1, "carried": true})
    );
    assert_eq!(
        stage["start"]["start_record"]["session"],
        "4e3c05c8-51c4-4449-8577-4f7038e394bf"
    );
    assert_eq!(json["moves"][0]["carried"], true);
    assert!(
        json["moves"][1].get("carried").is_none(),
        "a move off no spent account"
    );
    assert_eq!(json["unsettled"][0]["session"], true);
    assert_eq!(
        json["uncarried"][0],
        serde_json::json!({
            "stage": "code",
            "start": 3,
            "at": 8,
            "words": "the start that carried its conversation ended before it said it started",
        })
    );
    round_trips(CarryFrom {
        start: identity(),
        cause: CarryCause::Spent,
        carry: false,
        why: Some("the start that carried its conversation ended before it said it started".into()),
        resumed_by: None,
    });
    round_trips(Conversation {
        from: 1,
        cause: CarryCause::Spent,
        carried: false,
        why: Some("its agent profile carries no conversation".into()),
    });
}

/// A held state whose talk was reported lost and its caller retried it:
/// its wait carries the conversation of the lost start 1, as live last
/// read it run by process 4242, and its start 2 carries that conversation
/// under work-2, the account start 1 ran under, chosen from its
/// conversation; its end before says flume left the agent the terminal
/// brought back in its pane.
fn talk() -> HeldState {
    let mut state = held();
    let talk = Identity {
        stage: "talk".into(),
        ..identity()
    };
    let stage = &mut state.stages[0];
    stage.name = "talk".into();
    stage.state = StageState::WaitingForRoom;
    stage.end = Some(StageEnd {
        left_in_pane: true,
        ..StageEnd::default()
    });
    stage.room = Some(RoomWait {
        context: None,
        order: 4,
        words: Some("we were on the second option".into()),
        carry: Some(CarryFrom {
            start: Identity {
                start: 1,
                ..talk.clone()
            },
            cause: CarryCause::Lost,
            carry: true,
            why: None,
            resumed_by: None,
        }),
        live: vec![LiveProcess {
            pid: 4242,
            started: 100,
        }],
        live_unread: None,
        left: None,
    });
    let start = stage.start.as_mut().expect("a start");
    start.identity = talk;
    start.account = Some(AccountHeld {
        pool: "work".into(),
        name: "work-2".into(),
        from: AccountFrom::Conversation,
        pool_from: None,
    });
    start.conversation = Some(Conversation {
        from: 1,
        cause: CarryCause::Lost,
        carried: true,
        why: None,
    });
    state
}

/// A held state whose talk, a conversation its kind hibernates, ran
/// under work-2, hibernated idle at 900, was resumed once by a message
/// at 1000 carrying its conversation, and hibernated again at 2000.
fn hibernated_talk() -> HeldState {
    let mut state = held();
    state.place.kind.stages[0].name = "talk".into();
    state.place.kind.stages[0].policy = Policy::Manual;
    state.place.kind.stages[0].deliverables = vec![];
    state.place.kind.stages[0].hibernates = true;
    let stage = &mut state.stages[0];
    stage.name = "talk".into();
    stage.state = StageState::Hibernating;
    stage.end = None;
    stage.room = None;
    stage.since = Some(2000);
    let start = stage.start.as_mut().expect("a start");
    let talk = Identity {
        stage: "talk".into(),
        start: 1,
        ..identity()
    };
    start.n = 1;
    start.identity = Identity {
        resume: 1,
        ..talk.clone()
    };
    start.observed = Some(Observed {
        observation: Observation::Exited { exit: Exit::Ended },
        at: 300,
    });
    start.first_quiet = None;
    start.account = Some(AccountHeld {
        pool: "work".into(),
        name: "work-2".into(),
        from: AccountFrom::Conversation,
        pool_from: None,
    });
    start.conversation = Some(Conversation {
        from: 1,
        cause: CarryCause::Hibernated,
        carried: true,
        why: None,
    });
    start.hibernated = Some(HibernationHeld {
        since: 2000,
        why: HibernatedBy::Idle,
        account: Some("work-2".into()),
    });
    start.resumes = vec![ResumeHeld {
        at: 1000,
        by: ResumedBy::Message,
        identity: start.identity.clone(),
        words: Some("where were we?".into()),
        conversation: Conversation {
            from: 1,
            cause: CarryCause::Hibernated,
            carried: true,
            why: None,
        },
    }];
    state
}

/// A hibernated start reads back as written: its hibernation, and its
/// resume by a message carrying its conversation.
#[test]
fn a_hibernation_held_and_resumed() {
    let state = hibernated_talk();
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    let stage = &json["stages"][0];
    assert_eq!(stage["state"], "hibernating");
    assert_eq!(stage["start"]["hibernated"]["why"], "idle");
    assert_eq!(stage["start"]["hibernated"]["since"], 2000);
    assert_eq!(stage["start"]["resumes"][0]["by"], "message");
    assert_eq!(stage["start"]["resumes"][0]["identity"]["resume"], 1);
    assert_eq!(
        stage["start"]["resumes"][0]["conversation"]["cause"],
        "hibernated"
    );
    assert_eq!(json["place"]["kind"]["stages"][0]["hibernates"], true);
    assert_eq!(StageState::Hibernating.word(), "hibernating");
    assert!(!StageState::Hibernating.ended());
    assert!(!StageState::Hibernating.running());
}

/// Each reads back as written: a conversation carried from a hibernated
/// start, an agent kept open closed by its hibernation, the acts
/// `hibernate` and `resume`, a start marked handing, and settings giving
/// `hibernate_after`.
#[test]
fn a_hibernations_types_round_trip() {
    round_trips(Conversation {
        from: 1,
        cause: CarryCause::Hibernated,
        carried: false,
        why: Some("its transcript is gone".into()),
    });
    assert_eq!(CarryCause::Hibernated.name(), "hibernated");
    round_trips(CarryFrom {
        start: identity(),
        cause: CarryCause::Hibernated,
        carry: true,
        why: None,
        resumed_by: Some(ResumedBy::Message),
    });
    round_trips(SessionClosed {
        at: 3600,
        by: ClosedBy::Hibernated,
        ended_at: Some(3660),
        left_in_pane: false,
    });
    assert_eq!(
        serde_json::to_value(ClosedBy::Hibernated).unwrap(),
        "hibernated"
    );
    for (act, word) in [(Act::Hibernate, "hibernate"), (Act::Resume, "resume")] {
        round_trips(act);
        assert_eq!(serde_json::to_value(act).unwrap(), word);
    }
    for why in [
        HibernatedBy::Idle,
        HibernatedBy::Caller,
        HibernatedBy::KeptOpen,
    ] {
        round_trips(why);
        assert_eq!(serde_json::to_value(why).unwrap(), why.name());
    }
    for by in [
        ResumedBy::Caller,
        ResumedBy::Message,
        ResumedBy::Answer,
        ResumedBy::Delivery,
    ] {
        round_trips(by);
        assert_eq!(serde_json::to_value(by).unwrap(), by.name());
    }
    let mut handing = held();
    handing.stages[0].start.as_mut().expect("a start").handing = Some(1600);
    round_trips(handing.clone());
    assert_eq!(
        serde_json::to_value(&handing).unwrap()["stages"][0]["start"]["handing"],
        1600
    );
    round_trips(Settings {
        hibernate_after: Some("20m".into()),
        ..Settings::default()
    });
}

/// A start's account whose pool has no source leaves the source out of
/// its JSON, and reads back with none
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
#[test]
fn a_start_whose_pool_has_no_source() {
    let account = AccountHeld {
        pool: "work".into(),
        name: "work-2".into(),
        from: AccountFrom::Strategy,
        pool_from: None,
    };
    assert_eq!(
        serde_json::to_value(&account).expect("an account as JSON"),
        serde_json::json!({"pool": "work", "name": "work-2", "from": "strategy"})
    );
    round_trips(account.clone());
    let sourced = AccountHeld {
        pool_from: Some(PoolFrom::Stream),
        ..account
    };
    assert_eq!(
        serde_json::to_value(&sourced).expect("an account as JSON")["pool_from"],
        "stream"
    );
}

/// A start that never hibernated writes no hibernation, no resume and no
/// handing mark.
#[test]
fn a_start_that_never_hibernated_writes_nothing_of_it() {
    let json = serde_json::to_value(held()).expect("held state as JSON");
    let start = &json["stages"][0]["start"];
    for field in ["hibernated", "resumes", "handing"] {
        assert!(start.get(field).is_none(), "{field} written");
    }
}

/// A place whose kind proposes nothing writes no claims origin and no
/// round; a place with its claims origin and a stage hibernated by its
/// round, resumed once by the round, reads back as written, each field of
/// its round among it
/// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
#[test]
fn a_proposing_stages_round_round_trips() {
    let bare = serde_json::to_value(held()).expect("held state as JSON");
    assert!(bare["place"].get("claims_origin").is_none());
    assert!(bare["stages"][0].get("round").is_none());

    let mut state = hibernated_talk();
    state.place.kind.stages[0].deliverables = vec![Deliverable::Claims];
    state.place.claims_origin = Some("elaboration:acme/study--cache".into());
    let stage = &mut state.stages[0];
    stage.round = Some(RoundHeld {
        began: 1000,
        since: 2000,
        waiting: vec!["a@1".into(), "b@2".into()],
        unread: Some("the store cannot be opened".into()),
        taken: Some(12),
        ended: Some(2100),
    });
    let start = stage.start.as_mut().expect("a start");
    start.hibernated = Some(HibernationHeld {
        since: 2000,
        why: HibernatedBy::Round,
        account: Some("work-2".into()),
    });
    start.resumes[0].by = ResumedBy::Round;
    let json = serde_json::to_value(&state).unwrap();
    assert_eq!(
        json["place"]["claims_origin"],
        "elaboration:acme/study--cache"
    );
    assert_eq!(json["stages"][0]["start"]["hibernated"]["why"], "round");
    assert_eq!(json["stages"][0]["start"]["resumes"][0]["by"], "round");
    assert_eq!(
        json["stages"][0]["round"],
        serde_json::json!({
            "began": 1000,
            "since": 2000,
            "waiting": ["a@1", "b@2"],
            "unread": "the store cannot be opened",
            "taken": 12,
            "ended": 2100
        })
    );
    assert_eq!(HibernatedBy::Round.name(), "round");
    assert_eq!(ResumedBy::Round.name(), "round");
    round_trips(state.clone());

    // A round with no version waiting, every read run and none taken
    // writes none of them.
    state.stages[0].round = Some(RoundHeld {
        began: 1000,
        since: 2000,
        ..RoundHeld::default()
    });
    let json = serde_json::to_value(&state).unwrap();
    assert_eq!(
        json["stages"][0]["round"],
        serde_json::json!({"began": 1000, "since": 2000})
    );
    round_trips(state);
}

/// A standing role's place: its talk hibernated then resumed by a batch
/// at its address, two checkouts, `blueprints`'s last move not made, its
/// branch empty and its own repository its first checkout's.
fn standing_role_talk() -> HeldState {
    let mut state = hibernated_talk();
    state.role = Some("east/ops".into());
    state.place.branch = String::new();
    state.place.checkouts = vec![
        CheckoutHeld {
            repository: state.place.repository.clone(),
            address: state.place.address.clone(),
            folder: "r".into(),
            base: "main".into(),
            binding: state.place.binding.clone(),
            revision: Revision::new("c1"),
            base_from: Some(BaseFrom::MergeQueue),
            moved_at: Some(1000),
            unmoved: None,
        },
        CheckoutHeld {
            repository: "/blueprints".into(),
            address: None,
            folder: "blueprints".into(),
            base: "main".into(),
            binding: Binding::default(),
            revision: Revision::new("b1"),
            base_from: Some(BaseFrom::NoOrigin),
            moved_at: None,
            unmoved: Some(Unmoved {
                at: 1000,
                tip: Some(Revision::new("b2")),
                reason: "your local changes would be overwritten".into(),
            }),
        },
    ];
    let start = state.stages[0].start.as_mut().expect("a start");
    start.resumes[0].by = ResumedBy::Delivery;
    start.resumes[0].words = None;
    state
}

/// A held state with two checkouts, one with a move not made, and a
/// start resumed by `delivery`, reads back as written.
#[test]
fn checkouts_held_round_trip() {
    let state = standing_role_talk();
    assert!(state.place.standing_role());
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    let checkouts = &json["place"]["checkouts"];
    assert_eq!(checkouts[0]["folder"], "r");
    assert_eq!(checkouts[0]["base_from"], "merge-queue");
    assert_eq!(checkouts[0]["moved_at"], 1000);
    assert!(checkouts[0].get("unmoved").is_none());
    assert_eq!(checkouts[1]["repository"], "/blueprints");
    assert_eq!(checkouts[1]["unmoved"]["tip"], "b2");
    assert!(checkouts[1].get("moved_at").is_none());
    assert_eq!(json["place"]["branch"], "");
    assert_eq!(json["stages"][0]["start"]["resumes"][0]["by"], "delivery");
    assert_eq!(ResumedBy::Delivery.name(), "delivery");
    round_trips(Checkout {
        repository: "/blueprints".into(),
        folder: "blueprints".into(),
        revision: Revision::new("b1"),
    });
    for moved in [
        Moved::Moved,
        Moved::Kept {
            reason: "would be overwritten".into(),
        },
        Moved::Gone,
    ] {
        round_trips(moved);
    }
    assert_eq!(
        state.place.checkouts[1].place_ref(&state.place.location),
        PlaceRef {
            repository: "/blueprints".into(),
            location: format!("{}/blueprints", state.place.location),
            branch: String::new(),
            base: "main".into(),
            drive: "local".into(),
        }
    );
}

/// A place that holds no checkouts is no standing role's, and writes none.
#[test]
fn a_place_with_no_checkouts_writes_none() {
    let state = held();
    assert!(!state.place.standing_role());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    assert!(json["place"].get("checkouts").is_none());
}

/// A lost conversation's wait, and the start that carries its
/// conversation, read back as written.
#[test]
fn a_lost_conversations_wait_and_conversation() {
    let state = talk();
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    let stage = &json["stages"][0];
    assert_eq!(stage["room"]["carry"]["start"]["start"], 1);
    assert_eq!(stage["room"]["carry"]["cause"], "lost");
    assert_eq!(
        stage["start"]["conversation"],
        serde_json::json!({"from": 1, "cause": "lost", "carried": true})
    );
    // A spent start's wait and conversation write no cause.
    let spent = serde_json::to_value(held()).expect("held state as JSON");
    assert!(spent["stages"][0]["room"]["carry"].get("cause").is_none());
    assert!(spent["stages"][0]["start"]["conversation"]
        .get("cause")
        .is_none());
    assert_eq!(
        (CarryCause::Spent.name(), CarryCause::Lost.name()),
        ("spent", "lost")
    );
}

/// An account chosen from the conversation, and an end that left an
/// agent in its pane, read back as written.
#[test]
fn an_account_from_the_conversation_and_an_agent_left() {
    let state = talk();
    round_trips(state.clone());
    round_trips(AccountFrom::Conversation);
    let json = serde_json::to_value(&state).expect("held state as JSON");
    let stage = &json["stages"][0];
    assert_eq!(
        stage["start"]["account"],
        serde_json::json!({"pool": "work", "name": "work-2", "from": "conversation"})
    );
    assert_eq!(stage["end"]["left_in_pane"], true);
    // An end that left no agent writes nothing of one.
    let held = serde_json::to_value(held()).expect("held state as JSON");
    assert!(held["stages"][0]["end"].get("left_in_pane").is_none());
    for end in held["ends"].as_array().unwrap() {
        assert!(end["end"].get("left_in_pane").is_none(), "{end}");
    }
}

/// The end of a stage flume ended short for its quiet agent keeps since
/// when its agent was quiet, and any other end writes none and reads none
/// (a-stuck-stage-ends-short-in-flumes-words-with-one-notice).
#[test]
fn an_end_flume_ended_short_keeps_since_when_its_agent_was_quiet() {
    let idle = StageEnd {
        words: Some("flume ended code short".into()),
        needs: Some(StopKind::NeedsAnswer),
        idle_since: Some(1700),
        ..StageEnd::default()
    };
    round_trips(idle.clone());
    let json = serde_json::to_value(&idle).expect("an end as JSON");
    assert_eq!(json["idle_since"], 1700);
    let other = StageEnd {
        idle_since: None,
        ..idle
    };
    let json = serde_json::to_value(&other).expect("an end as JSON");
    assert!(json.get("idle_since").is_none(), "{json}");
    let read: StageEnd = serde_json::from_value(json).expect("an end that names no quiet");
    assert_eq!(read.idle_since, None);
}

/// A stage's wait beside an agent left in its never-begun start's pane
/// reads back as written, naming that start, and a wait that names none
/// writes no `left`
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
#[test]
fn a_wait_beside_a_left_agent_round_trips() {
    let left = Identity {
        repository: "r1".into(),
        place: "research--one".into(),
        stage: "talk".into(),
        start: 1,
        resume: 0,
    };
    let wait = RoomWait {
        order: 7,
        left: Some(left.clone()),
        ..RoomWait::default()
    };
    round_trips(wait.clone());
    let json = serde_json::to_value(&wait).expect("a wait as JSON");
    assert_eq!(
        json["left"],
        serde_json::to_value(&left).expect("an identity as JSON")
    );
    let none = RoomWait {
        order: 7,
        ..RoomWait::default()
    };
    assert!(serde_json::to_value(&none)
        .expect("a wait as JSON")
        .get("left")
        .is_none());
    round_trips(none);
}

/// A stage's wait on a session a process runs reads back as written, and
/// so do a wait on sessions that could not be read and a place kept while
/// its session runs.
#[test]
fn a_wait_on_a_live_session() {
    let state = talk();
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    assert_eq!(
        json["stages"][0]["room"]["live"],
        serde_json::json!([{"pid": 4242, "started": 100}])
    );
    assert!(json["stages"][0]["room"].get("live_unread").is_none());
    // A wait on a session live could not read, naming a variable and no
    // path.
    let unread = RoomWait {
        context: None,
        order: 5,
        words: None,
        carry: None,
        live: vec![],
        live_unread: Some("the sessions under CLAUDE_CONFIG_DIR cannot be read".into()),
        left: None,
    };
    round_trips(unread.clone());
    assert!(serde_json::to_value(&unread)
        .expect("a wait as JSON")
        .get("live")
        .is_none());
    // A place kept while its session runs, by the process that runs it,
    // or by what could not be read.
    let kept = Phase::Over {
        over: Over::Dropped,
        kept: Some(Kept::SessionRuns {
            processes: vec![LiveProcess {
                pid: 4242,
                started: 100,
            }],
            unread: None,
        }),
    };
    round_trips(kept.clone());
    assert_eq!(
        serde_json::to_value(&kept).expect("a phase as JSON")["over"]["kept"],
        serde_json::json!({"session_runs": {"processes": [{"pid": 4242, "started": 100}]}})
    );
    round_trips(Phase::Over {
        over: Over::Done,
        kept: Some(Kept::SessionRuns {
            processes: vec![],
            unread: Some("the host's processes cannot be listed".into()),
        }),
    });
    // A wait with no process and nothing unread writes neither.
    let bare = serde_json::to_value(held()).expect("held state as JSON");
    let room = &bare["stages"][0]["room"];
    assert!(room.get("live").is_none() && room.get("live_unread").is_none());
}

#[test]
fn a_held_state_with_a_session_and_a_label() {
    // A held state whose kind declares a label, whose launch's settings
    // name a session, and whose live start holds its session and label,
    // reads back unchanged.
    let state = held();
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    assert_eq!(json["place"]["kind"]["label"], "operation");
    assert_eq!(json["place"]["every_stage"]["session"], "office");
    let start = &json["stages"][0]["start"];
    assert_eq!(
        start["session"],
        serde_json::json!({"name": "office", "from": "launch"})
    );
    assert_eq!(
        start["label"],
        serde_json::json!({"name": "operation", "from": "kind"})
    );
}

#[test]
fn a_held_state_with_own_settings() {
    // A held state whose launch gives own settings for two programs, one
    // by a named file whose `env` its profile left out, and whose start
    // took a key from the host's table for its stream, reads back
    // unchanged, holding `env` by name alone.
    let state = held();
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    let agent = &json["place"]["settings"]["code"]["programs"]["agent"];
    assert_eq!(
        agent["file"]["left_out"],
        serde_json::json!(["env", "permissions.default"])
    );
    assert_eq!(
        agent["file"]["keys"].get("env"),
        None,
        "env held by name alone"
    );
    assert_eq!(
        agent["file"]["keys"]["permissions"],
        serde_json::json!({"allow": ["Read", "Bash(git log:*)"]})
    );
    assert_eq!(agent["settings"]["line"]["padding"], 1);
    assert_eq!(
        json["place"]["settings"]["code"]["programs"]["other"],
        serde_json::json!({"settings": {"theme": "dark"}}),
        "a program with no file writes none"
    );
    assert_eq!(
        json["stages"][0]["start"]["from"]["programs.agent.settings.line"]["layer"],
        "host-stream"
    );
    assert_eq!(
        json["stages"][0]["start"]["from"]["programs.agent.settings.line"].get("file"),
        None,
        "a key given inline names no file"
    );
    assert_eq!(
        json["stages"][0]["start"]["own"]["files"][0]["left_out"],
        serde_json::json!(["env"])
    );
}

#[test]
fn a_held_state_with_a_repositorys_settings_for_every_kind() {
    // A kinds read and a held state whose repository gave its agents'
    // attribution for every kind read back unchanged; a kinds read that
    // gives none reads with none.
    let read = KindsRead::Read {
        kinds: vec![kind()],
        settings: BTreeMap::from([("change".into(), kind_settings())]),
        agents: Box::new(every_kind()),
    };
    round_trips(read.clone());
    let state = held();
    round_trips(state.clone());
    let attribution = serde_json::json!({"commit": "", "pr": "", "sessionUrl": false});
    assert_eq!(
        serde_json::to_value(&read).unwrap()["read"]["agents"]["programs"]["agent"]["settings"]
            ["attribution"],
        attribution
    );
    let json = serde_json::to_value(&state).unwrap();
    assert_eq!(
        json["place"]["repository_agents"]["programs"]["agent"]["settings"]["attribution"],
        attribution
    );
    let mut bare = serde_json::to_value(&read).unwrap();
    bare["read"].as_object_mut().unwrap().remove("agents");
    let KindsRead::Read { agents, .. } =
        serde_json::from_value(bare).expect("a kinds read that gives none")
    else {
        panic!("a kinds read read back as another");
    };
    assert_eq!(*agents, Settings::default());
}

#[test]
fn where_an_agent_opens_and_its_session() {
    for at in [
        OpenIn::Beside {
            pane: "operator".into(),
        },
        OpenIn::Session {
            name: "work".into(),
        },
        OpenIn::Own,
    ] {
        round_trips(at);
    }
    assert_eq!(
        serde_json::to_value(OpenIn::Session {
            name: "work".into()
        })
        .unwrap(),
        serde_json::json!({"in": "session", "name": "work"})
    );
    for (from, spelled) in [
        (SessionFrom::Launch, "launch"),
        (SessionFrom::StreamStage, "stream-stage"),
        (SessionFrom::StreamKind, "stream-kind"),
        (SessionFrom::Stream, "stream"),
        (SessionFrom::StreamName, "stream-name"),
        (SessionFrom::Own, "own"),
    ] {
        round_trips(from);
        assert_eq!(serde_json::to_value(from).unwrap(), spelled);
    }
    round_trips(SessionHeld {
        name: Some("work".into()),
        from: SessionFrom::StreamName,
    });
    let own = SessionHeld {
        name: None,
        from: SessionFrom::Own,
    };
    round_trips(own.clone());
    assert_eq!(
        serde_json::to_value(own).unwrap(),
        serde_json::json!({"from": "own"}),
        "no name for the terminal's own"
    );
}

#[test]
fn a_starts_session_from_its_streams_word_for_its_stage() {
    // A held state whose live start holds `work-review` from
    // `stream-stage`, and a stream naming `work-design` for research and
    // `work-review` for release's review, each read back unchanged; a
    // stream that names no kinds reads with no session for any kind or
    // stage, and writes none back.
    let mut state = held();
    state.stages[0].start.as_mut().expect("a start").session = Some(SessionHeld {
        name: Some("work-review".into()),
        from: SessionFrom::StreamStage,
    });
    round_trips(state.clone());
    assert_eq!(
        serde_json::to_value(&state).expect("held state as JSON")["stages"][0]["start"]["session"],
        serde_json::json!({"name": "work-review", "from": "stream-stage"})
    );
    let stream = Stream {
        kinds: BTreeMap::from([
            (
                "research".into(),
                KindSessions {
                    session: Some("work-design".into()),
                    ..KindSessions::default()
                },
            ),
            (
                "release".into(),
                KindSessions {
                    stages: BTreeMap::from([(
                        "review".into(),
                        StageSession {
                            session: Some("work-review".into()),
                        },
                    )]),
                    ..KindSessions::default()
                },
            ),
        ]),
        ..Stream::default()
    };
    round_trips(stream.clone());
    assert_eq!(
        serde_json::to_value(&stream).unwrap(),
        serde_json::json!({
            "priority": 0,
            "kinds": {
                "release": {"stages": {"review": {"session": "work-review"}}},
                "research": {"session": "work-design"},
            },
        })
    );
    let before: Stream = serde_json::from_str(r#"{"agents":4,"priority":10,"session":"office"}"#)
        .expect("a stream that names no kinds");
    assert!(before.kinds.is_empty(), "no session for any kind or stage");
    let written = serde_json::to_string(&before).unwrap();
    assert!(!written.contains("kinds"), "{written} gives no kinds");

    round_trips(KindSessions {
        session: Some("work-plan".into()),
        stages: BTreeMap::from([("review".into(), StageSession { session: None })]),
    });
    round_trips(KindSessions::default());
    assert_eq!(
        serde_json::to_value(KindSessions::default()).unwrap(),
        serde_json::json!({})
    );

    // Status gives each session a stream names, with its kinds and
    // stages and each one's layer, and each fault of its tables.
    let named = NamedSession {
        name: "work-design".into(),
        kinds: vec![NamedFor {
            name: "research".into(),
            layer: ConfigLayer::Managed,
        }],
        stages: vec![NamedFor {
            name: "release.review".into(),
            layer: ConfigLayer::Local,
        }],
    };
    round_trips(named.clone());
    assert_eq!(
        serde_json::to_value(&named).unwrap(),
        serde_json::json!({
            "name": "work-design",
            "kinds": [{"name": "research", "layer": "managed"}],
            "stages": [{"name": "release.review", "layer": "local"}],
        })
    );
    round_trips(NamedSession {
        name: "work-review".into(),
        kinds: vec![],
        stages: vec![],
    });
    round_trips(TableFault {
        table: "streams.work.kinds.research".into(),
        refused: "streams.work.kinds.research.session: another stream's".into(),
    });
}

/// A document of an older Flume that holds a key `unknown`, as the host's
/// facts held the keys flume did not know, still reads, the key passed
/// over.
#[test]
fn a_stored_document_with_unknown_still_reads() {
    let mut written = serde_json::to_value(held()).unwrap();
    for at in ["", "/place", "/stages/0", "/stages/0/start"] {
        let table = written.pointer_mut(at).and_then(|at| at.as_object_mut());
        let table = table.unwrap_or_else(|| panic!("no table at {at:?}"));
        table.insert("unknown".into(), serde_json::json!(["pool"]));
    }
    let read: HeldState = serde_json::from_value(written).expect("the document reads");
    assert_eq!(read, held());

    let stream: Stream = serde_json::from_value(serde_json::json!({
        "priority": 0,
        "labels": {"operation": {"owed": 2, "reserved": 1, "unknown": ["pool"]}},
        "kinds": {"release": {
            "session": "work-release",
            "stages": {"review": {"session": "work-review", "unknown": ["pool"]}},
            "unknown": ["label"],
        }},
    }))
    .expect("the host's facts read");
    assert_eq!(stream.labels["operation"].owed, 2);
    let release = &stream.kinds["release"];
    assert_eq!(release.session.as_deref(), Some("work-release"));
    assert_eq!(
        release.stages["review"].session.as_deref(),
        Some("work-review")
    );
    assert!(!serde_json::to_string(&stream).unwrap().contains("unknown"));
}

#[test]
fn a_label_and_its_share() {
    for (from, spelled) in [
        (LabelFrom::HostRepositoryKind, "host-repository-kind"),
        (LabelFrom::HostKind, "host-kind"),
        (LabelFrom::HostRepository, "host-repository"),
        (LabelFrom::Kind, "kind"),
    ] {
        round_trips(LabelHeld {
            name: "inception".into(),
            from,
            selector: None,
        });
        assert_eq!(serde_json::to_value(from).unwrap(), spelled);
    }
    round_trips(LabelHeld {
        name: "inception".into(),
        from: LabelFrom::HostRepository,
        selector: Some(SelectorMatch {
            repository: Some("acme/acme".into()),
            kind: None,
        }),
    });
    round_trips(Share::default());
    let read: Share = serde_json::from_str(r#"{"owed":2}"#).unwrap();
    assert_eq!(
        read,
        Share {
            owed: 2,
            reserved: 0,
        },
        "zero reserved where its table gives none"
    );
    let before: Stream = serde_json::from_str(r#"{"agents":5,"priority":10}"#).unwrap();
    assert_eq!((before.session, before.labels.len()), (None, 0));
    let kind: Kind = serde_json::from_value({
        let mut written = serde_json::to_value(kind()).unwrap();
        written.as_object_mut().unwrap().remove("label");
        written
    })
    .unwrap();
    assert_eq!(kind.label, None, "a kind that gives no label has none");
}

/// A held state moved by a live control: its place's stream `personal`
/// from `move`, with the control's id, and its start opened in `work`, read
/// back; in the JSON as `"from": "move"`, `control` and the start's
/// `stream`, and each left out where there is none
/// (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
#[test]
fn a_held_state_moved_by_a_live_control() {
    let mut moved = held();
    moved.place.stream = StreamHeld {
        name: "personal".into(),
        from: StreamFrom::Move,
        selector: None,
        control: Some("ctl-0003".into()),
    };
    let (index, start) = moved
        .stages
        .iter_mut()
        .enumerate()
        .find_map(|(index, stage)| stage.start.as_mut().map(|start| (index, start)))
        .expect("a stage with a start");
    start.stream = Some("work".into());
    round_trips(moved.clone());
    let json = serde_json::to_value(&moved).expect("held state as JSON");
    assert_eq!(
        json["place"]["stream"],
        serde_json::json!({"name": "personal", "from": "move", "control": "ctl-0003"})
    );
    assert_eq!(json["stages"][index]["start"]["stream"], "work");

    let written = serde_json::to_value(held()).expect("held state as JSON");
    assert!(written["place"]["stream"].get("control").is_none());
    assert!(written["stages"][index]["start"].get("stream").is_none());
}

/// A held stream's selector, its match in the JSON with its kind alone,
/// read back, and none left out
/// (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
#[test]
fn a_held_streams_selector_round_trips() {
    let held = StreamHeld {
        name: "work".into(),
        from: StreamFrom::HostKind,
        selector: Some(SelectorMatch {
            repository: None,
            kind: Some("fix".into()),
        }),
        control: None,
    };
    round_trips(held.clone());
    assert_eq!(
        serde_json::to_value(&held).unwrap(),
        serde_json::json!({"name": "work", "from": "host-kind", "selector": {"kind": "fix"}})
    );
    assert_eq!(
        serde_json::to_value(StreamHeld {
            selector: None,
            ..held
        })
        .unwrap(),
        serde_json::json!({"name": "work", "from": "host-kind"}),
        "no selector is left out"
    );
    let both = SelectorMatch {
        repository: Some("/r".into()),
        kind: Some("research".into()),
    };
    assert_eq!(
        both.to_string(),
        r#"{ repository = "/r", kind = "research" }"#
    );
    assert_eq!(
        serde_json::to_value(&both).unwrap(),
        serde_json::json!({"repository": "/r", "kind": "research"})
    );
}

#[test]
fn the_hosts_configuration_and_its_layers() {
    let configuration = HostConfiguration {
        local: LocalLayer::Taken,
        values: vec![
            ConfigValue {
                key: "streams.work.max_agents".into(),
                value: "3".into(),
                layer: ConfigLayer::Local,
            },
            ConfigValue {
                key: "pools.work.accounts[0].env.AGENT_HOME".into(),
                value: SET.into(),
                layer: ConfigLayer::Managed,
            },
        ],
        passed_over: vec![PinnedKey {
            key: "streams.work.priority".into(),
            pin: "streams.work".into(),
        }],
        left_out: None,
    };
    round_trips(configuration.clone());
    let json = serde_json::to_value(&configuration).unwrap();
    assert_eq!(json["local"], serde_json::json!({"state": "taken"}));
    assert_eq!(json["values"][0]["layer"], "local");
    for local in [
        LocalLayer::NoFile,
        LocalLayer::Taken,
        LocalLayer::NotTaken {
            keys: vec!["pools.work".into(), "host.max_agents".into()],
            fault: None,
        },
        LocalLayer::NotTaken {
            keys: vec![],
            fault: Some("expected `=` at line 2".into()),
        },
    ] {
        round_trips(local);
    }
    assert_eq!(
        serde_json::to_value(LocalLayer::NotTaken {
            keys: vec!["pools.work".into()],
            fault: None,
        })
        .unwrap(),
        serde_json::json!({"state": "not-taken", "keys": ["pools.work"]})
    );
    round_trips(HostConfiguration::default());
    assert_eq!(HostConfiguration::default().local, LocalLayer::NoFile);
}

/// An agent profile that keeps every default of the agent seam.
struct Bare;

impl Agent for Bare {
    fn command(
        &self,
        _folder: &str,
        _settings: &Settings,
        _standing: Option<&str>,
        _mode: Option<&str>,
        _own: &BTreeMap<String, serde_json::Value>,
        _holds: &crate::Held,
        _resume: Option<&str>,
        _env: &BTreeMap<String, String>,
        _place: &PlaceRef,
        _identity: &Identity,
        _secret: &Secret,
        _prompt: &str,
    ) -> AgentCommand {
        AgentCommand::default()
    }

    fn started(&self, _folder: &str, _agent: &Identity) -> Reading {
        Reading::Unknown
    }

    fn received(&self, _folder: &str, _agent: &Identity, _text: &str) -> Received {
        Received::Unknown
    }

    fn asking(&self, _folder: &str, _agent: &Identity) -> Reading {
        Reading::Unknown
    }

    fn own_work(&self, _folder: &str, _agent: &Identity) -> Reading {
        Reading::Unknown
    }

    fn last_words(&self, _folder: &str, _agent: &Identity) -> Option<String> {
        None
    }

    fn stop_short(&self, _agent: &Identity) -> String {
        String::new()
    }

    fn stop_short_to(&self) -> String {
        String::new()
    }

    fn guard(&self, _folder: &str, _agent: &Identity) -> Guarded {
        Guarded::NotOffered
    }
}

/// The seam-contracts spec's scenarios "Each part written and read" and
/// "A part's name and its lesser reading".
#[test]
fn each_part_reads_back_from_its_word() {
    let words = [
        "started",
        "received",
        "asking",
        "own_work",
        "last_words",
        "spent",
        "windows",
        "send_back",
        "guard",
        "on_quiet",
        "notice",
        "mode",
        "instructions",
        "carry",
        "own_settings",
    ];
    assert_eq!(Part::ALL.len(), words.len());
    for (part, word) in Part::ALL.into_iter().zip(words) {
        assert_eq!(serde_json::to_value(part).unwrap(), serde_json::json!(word));
        assert_eq!(
            serde_json::from_value::<Part>(serde_json::json!(word)).unwrap(),
            part
        );
        round_trips(part);
    }
    for word in ["colour", "ended", "deliver"] {
        let words = serde_json::from_value::<Part>(serde_json::json!(word))
            .expect_err(&format!("`{word}` was read as a part"))
            .to_string();
        assert!(words.contains(&format!("`{word}`")), "{words}");
    }

    assert_eq!(Part::SendBack.name(), "send-back");
    assert_eq!(Part::OwnWork.name(), "own work");
    assert_eq!(Part::OwnSettings.name(), "own settings");
    assert_eq!(
        Part::Carry.read(),
        "not offered, so a stage whose agent stopped at its account's usage limit starts afresh"
    );
    assert!(
        Part::OwnWork.read().starts_with(
            "read from the terminal, none once two settles a minute or more apart read the agent waiting"
        ),
        "{}",
        Part::OwnWork.read()
    );
    assert!(
        Part::Started.read().starts_with(
            "read from flume's launcher, started once the terminal reads the program running in the process its word names"
        ),
        "{}",
        Part::Started.read()
    );
    assert_eq!(
        Part::Notice.read(),
        "typed by the terminal once the agent waits"
    );
    let names: Vec<&str> = Part::ALL.into_iter().map(Part::name).collect();
    assert_eq!(
        names,
        [
            "started",
            "received",
            "asking",
            "own work",
            "last words",
            "spent",
            "windows",
            "send-back",
            "guard",
            "on-quiet",
            "notice",
            "mode",
            "instructions",
            "carry",
            "own settings"
        ]
    );
}

/// The seam-contracts spec's scenario "A profile that builds no part".
#[test]
fn a_profile_that_keeps_the_seams_defaults_builds_no_part() {
    assert_eq!(Bare.parts(), Parts::none());
    assert_eq!(Bare.parts().degraded(), Part::ALL.to_vec());
    let reads: Vec<&str> = Bare
        .parts()
        .degraded()
        .into_iter()
        .map(Part::read)
        .collect();
    assert_eq!(
        reads,
        [
            "read from flume's launcher, started once the terminal reads the program running in the process its word names, waiting",
            "read from the terminal, received once it sees the turn the sending began, the agent working or asking, within 60 seconds",
            "read from the terminal, asking while it reads the agent waiting on a question",
            "read from the terminal, none once two settles a minute or more apart read the agent waiting, and running until then",
            "read from the terminal, what it shows of the agent",
            "unknown, so the account it runs under is never recorded spent",
            "unknown, so the account it runs under has no reading",
            "not offered, so it may go quiet with its deliverable missing",
            "not offered, so nothing refuses its submitting, merging or pushing its place's branch",
            "not offered, so the host's watch, or a command where none keeps watch, settles its place",
            "typed by the terminal once the agent waits",
            "recorded and not compared with the mode it began in",
            "not passed, so instructions given for its program are refused",
            "not offered, so a stage whose agent stopped at its account's usage limit starts afresh",
            "none reserved and none taken, so own settings given for its program are refused",
        ]
    );
    assert_eq!(Bare.send_back(), Offered::NotOffered);
    assert_eq!(Bare.on_quiet(), Offered::NotOffered);
    assert_eq!(Bare.reports_windows(), Offered::NotOffered);
    assert_eq!(Bare.mode_read_back(), Offered::NotOffered);
    // No part's lesser reading names a terminal, the names spelled in
    // pieces so this file names none of them.
    for part in Part::ALL {
        for name in [
            ["her", "dr"].concat(),
            ["R", "ex"].concat(),
            ["tm", "ux"].concat(),
        ] {
            assert!(!part.read().contains(&name), "{}", part.read());
        }
    }

    // A profile naming some parts builds those alone, each named once
    // however often it is given, and offers what it builds.
    let parts = Parts::of(&[Part::OnQuiet, Part::SendBack, Part::SendBack]);
    assert!(parts.builds(Part::SendBack) && parts.builds(Part::OnQuiet));
    assert_eq!(parts.offered(Part::SendBack), Offered::Offered);
    assert_eq!(parts.offered(Part::Mode), Offered::NotOffered);
    assert_eq!(parts.degraded().len(), 13);
    assert!(!parts.degraded().contains(&Part::SendBack));
    assert_eq!(Parts::all().degraded(), vec![]);
    assert_eq!(
        Parts::all().without(Part::Carry).degraded(),
        vec![Part::Carry]
    );
}

/// The seam-contracts spec's scenario "A profile that keeps the seam's
/// default" of "The agent seam's notice part".
#[test]
fn a_profile_that_keeps_the_seams_default_gives_no_channel() {
    let who = Identity {
        repository: "0123456789ab".into(),
        place: "fix--one".into(),
        stage: "code".into(),
        start: 1,
        resume: 0,
    };
    assert_eq!(
        Bare.post("/state/fix--one", &who, "flume: 1 waits for east/ops."),
        Posted::NotReached {
            why: "its program gives no channel".into()
        }
    );
    assert!(Bare.parts().degraded().contains(&Part::Notice));
    round_trips(Posted::Posted);
}

/// The seam-contracts spec's scenario "A profile that keeps the seam's
/// defaults" of "The agent seam takes a model or refuses it, and names
/// its program's kind".
#[test]
fn a_profile_that_keeps_the_seams_defaults_takes_no_model() {
    let words = Bare
        .model("large")
        .expect_err("a profile that names no way to give a model took large");
    assert!(words.contains("`large`"), "{words}");
    assert_eq!(words, no_model("large"));
    assert_eq!(Bare.kind(), None);
}

/// The seam-contracts spec's scenario "A command with the launcher's
/// words and one without".
/// Each optional fact that a place, a stage and a start do not hold is left
/// out of the JSON, and reads back as none.
#[test]
fn what_a_place_does_not_hold_is_not_written() {
    let mut state = held();
    state.role = None;
    state.unwoken = BTreeMap::new();
    state.uncarried = vec![];
    state.place.address = None;
    state.place.base_from = None;
    state.place.kind_from = None;
    let stage = &mut state.stages[0];
    stage.made_from = None;
    stage.wait_recorded = None;
    stage.sent_back = None;
    stage.untaken = None;
    let start = stage.start.as_mut().expect("a start");
    start.session = None;
    start.label = None;
    start.terminal = None;
    start.stream = None;
    start.own = None;
    start.group = None;
    start.conversation = None;
    let json = serde_json::to_value(&state).expect("held state as JSON");
    let left_out: [(&serde_json::Value, &[&str]); 4] = [
        (&json, &["role", "unwoken", "uncarried"]),
        (&json["place"], &["address", "base_from", "kind_from"]),
        (
            &json["stages"][0],
            &["made_from", "wait_recorded", "sent_back", "untaken"],
        ),
        (
            &json["stages"][0]["start"],
            &[
                "session",
                "label",
                "terminal",
                "stream",
                "own",
                "group",
                "conversation",
            ],
        ),
    ];
    for (holder, fields) in left_out {
        assert!(holder.is_object(), "{holder}");
        for field in fields {
            assert!(holder.get(field).is_none(), "{field} written: {holder}");
        }
    }
    round_trips(state);
    let none = serde_json::to_value(Settings::default()).expect("settings as JSON");
    for field in ["mode", "effort", "session", "programs"] {
        assert!(none.get(field).is_none(), "{field} written: {none}");
    }
}

#[test]
fn a_command_carries_the_launchers_words() {
    let launched = AgentCommand {
        program: "amp".into(),
        kind: Some("amp".into()),
        launcher: ["/opt/flume/bin/flume", "ack", "launched", "--"]
            .map(String::from)
            .to_vec(),
        ..AgentCommand::default()
    };
    round_trips(launched.clone());
    let json = serde_json::to_value(&launched).expect("a command as JSON");
    assert_eq!(
        json["launcher"],
        serde_json::json!(["/opt/flume/bin/flume", "ack", "launched", "--"])
    );
    let bare = AgentCommand {
        program: "amp".into(),
        ..AgentCommand::default()
    };
    round_trips(bare.clone());
    let json = serde_json::to_value(&bare).expect("a command as JSON");
    assert!(json.get("launcher").is_none(), "{json}");
}

/// The seam-contracts spec's scenario "Begun in another process", and a
/// word that says nothing of its process.
#[test]
fn a_start_begun_in_another_process_says_so() {
    let unsettled = Unsettled {
        process: true,
        ..Unsettled::default()
    };
    round_trips(unsettled.clone());
    assert_eq!(
        unsettled.words(),
        "in another process than the one its start's launcher became"
    );
    let before: Unsettled =
        serde_json::from_str(r#"{"missing":["AGENT_HOME"],"different":[],"program":false}"#)
            .expect("a word with no process");
    assert!(!before.process);
    assert!(serde_json::to_value(&before)
        .expect("written again")
        .get("process")
        .is_none());
}

#[test]
fn a_profile_that_maps_no_mode() {
    // A profile that keeps the seam's defaults refuses every entry, one
    // of the four or its program's own, naming it, and reads no mode back.
    let words = Bare
        .mode(&ModeEntry::Flume(Mode::Edits))
        .expect_err("a profile that maps no mode mapped edits");
    assert!(words.contains("`edits`"), "{words}");
    let words = Bare
        .mode(&ModeEntry::Own("careful".into()))
        .expect_err("a profile that maps no mode mapped an own value");
    assert!(words.contains("`careful`"), "{words}");
    assert_eq!(Bare.mode_read_back(), Offered::NotOffered);
}

#[test]
fn a_profile_that_names_no_way_to_give_an_effort() {
    // A profile that keeps the seam's defaults refuses every effort,
    // naming it, and names no variable read over it.
    let words = Bare
        .effort("high")
        .expect_err("a profile that names no way to give an effort took high");
    assert!(words.contains("`high`"), "{words}");
    assert_eq!(words, no_effort("high"));
    assert_eq!(Bare.effort_variable(), None);
}

#[test]
fn a_profile_that_names_no_home() {
    // A profile that keeps the seam's defaults names no variable whose
    // value is an account's configuration home, so its accounts give
    // none.
    assert_eq!(Bare.home_variable(), None);
}

#[test]
fn a_profile_that_passes_no_own_settings() {
    // A profile that keeps the seam's defaults reserves no key, refuses
    // its program's keys, saying it passes none, and takes an empty entry.
    assert_eq!(Bare.reserved(), vec![]);
    let given = BTreeMap::from([("line".to_string(), serde_json::json!("a"))]);
    let words = Bare
        .own(&given)
        .expect_err("a profile that passes no own settings took one");
    assert!(
        words.contains("passes no settings of its program's own"),
        "{words}"
    );
    assert_eq!(Bare.own(&BTreeMap::new()), Ok(()));
}

#[test]
fn a_profile_that_carries_no_conversation() {
    // A profile that keeps the seam's default offers no carry, for any
    // start and account.
    let env = BTreeMap::from([("AGENT_HOME".to_string(), "/scratch/work-2".to_string())]);
    assert_eq!(Bare.carry("/folder", &identity(), &env), Carry::NotOffered);
    assert_eq!(
        Bare.carry("/folder", &identity(), &BTreeMap::new()),
        Carry::NotOffered
    );
}

/// A profile that keeps the seam's default reads no running session, and
/// answers unknown naming why; each answer of a live reading reads back as
/// written.
#[test]
fn a_profile_that_reads_no_running_session() {
    let env = BTreeMap::from([("AGENT_HOME".to_string(), "/scratch/work-2".to_string())]);
    for envs in [vec![], vec![BTreeMap::new(), env]] {
        assert_eq!(
            Bare.live("/folder", &identity(), &envs),
            Live::Unknown {
                what: READS_NO_SESSION.to_string()
            }
        );
    }
    assert_eq!(
        READS_NO_SESSION,
        "its agent profile reads no running session"
    );
    for live in [
        Live::Runs(vec![LiveProcess {
            pid: 4242,
            started: 100,
        }]),
        Live::None,
        Live::Unknown {
            what: "the sessions under CLAUDE_CONFIG_DIR cannot be read".into(),
        },
    ] {
        round_trips(live);
    }
}

#[test]
fn settings_under_others_take_the_mode_whole() {
    // A table over a table is taken whole, never merged; a mode under
    // settings that give none stands.
    let under = Settings {
        mode: Some(programs()),
        ..Settings::default()
    };
    let over = Settings {
        mode: Some(ModeSetting::Programs(BTreeMap::from([(
            "third".into(),
            "full".into(),
        )]))),
        ..Settings::default()
    };
    assert_eq!(under.under(&over).mode, over.mode);
    assert_eq!(under.under(&Settings::default()).mode, Some(programs()));
    assert_eq!(Settings::default().under(&under).mode, Some(programs()));
}

#[test]
fn settings_under_others_take_the_effort_whole() {
    // The effort is taken whole, as the model is: the more specific
    // settings' when they give one, and the less specific's otherwise.
    let under = Settings {
        effort: Some("high".into()),
        ..Settings::default()
    };
    let over = Settings {
        effort: Some("max".into()),
        ..Settings::default()
    };
    assert_eq!(under.under(&over).effort, Some("max".into()));
    assert_eq!(
        under.under(&Settings::default()).effort,
        Some("high".into())
    );
    assert_eq!(
        Settings::default().under(&under).effort,
        Some("high".into())
    );
}

#[test]
fn settings_under_others_take_own_settings_whole() {
    // Own settings over own settings are taken whole, the more specific
    // table's when it gives any; their fold key by key is the core's.
    let under = Settings {
        programs: own_programs(),
        ..Settings::default()
    };
    let over = every_kind();
    assert_eq!(under.under(&over).programs, over.programs);
    assert_eq!(under.under(&Settings::default()).programs, own_programs());
    assert_eq!(Settings::default().under(&under).programs, own_programs());
}

#[test]
fn an_end_and_its_deliveries() {
    for end in ends() {
        round_trips(end.of.clone());
        round_trips(end);
    }
    for by in [DeliveredBy::Notice, DeliveredBy::Wait, DeliveredBy::Inbox] {
        round_trips(by);
    }
}

/// A held state whose code stage stopped short needing an answer, its
/// agent kept open for it until an hour after, under a start whose
/// settings gave `keep_open` as `1h`, and let go by `by`, ended at
/// `ended_at`, or left in its pane where `left_in_pane`; the place waits
/// on a retry of code, its move carrying the close.
fn let_go(by: ClosedBy, ended_at: Option<Seconds>, left_in_pane: bool) -> HeldState {
    let mut state = held();
    let closed = SessionClosed {
        at: 3000,
        by,
        ended_at,
        left_in_pane,
    };
    let stage = &mut state.stages[0];
    stage.state = StageState::EndedShort;
    stage.end = Some(StageEnd {
        words: Some("Which file?".into()),
        needs: Some(StopKind::NeedsAnswer),
        open_until: Some(200 + 3600),
        closed: Some(closed),
        ..StageEnd::default()
    });
    let start = stage.start.as_mut().expect("a start");
    start.settings.keep_open = Some("1h".into());
    start.observed = ended_at.map(|at| Observed {
        observation: Observation::Exited { exit: Exit::Ended },
        at,
    });
    state.waiting = Some(Waiting {
        on: WaitingOn {
            act: Act::Retry,
            stage: Some("code".into()),
            why: Waits::Answer,
            since: Some(200),
            words: Some("Which file?".into()),
            open_until: None,
            closed: Some(closed),
            cut_off_by: None,
        },
        stalled: false,
    });
    state
}

#[test]
fn an_agent_let_go() {
    // An agent let go by its account spent and ended reads back equal,
    // each field as written.
    let state = let_go(ClosedBy::AccountSpent, Some(3010), false);
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    let stage = &json["stages"][0];
    assert_eq!(stage["end"]["open_until"], 3800);
    assert_eq!(
        stage["end"]["closed"],
        serde_json::json!({"at": 3000, "by": "account_spent", "ended_at": 3010}),
        "no left_in_pane written where none was left"
    );
    assert_eq!(stage["start"]["settings"]["keep_open"], "1h");
    assert_eq!(json["waiting"]["closed"]["by"], "account_spent");
    assert!(json["waiting"].get("open_until").is_none());
    // A conversation's agent lost while kept open, a bare agent the
    // terminal brought back left in its pane, not yet ended.
    let left = let_go(ClosedBy::AgentEnded, None, true);
    round_trips(left.clone());
    let json = serde_json::to_value(&left).expect("held state as JSON");
    assert_eq!(
        json["stages"][0]["end"]["closed"],
        serde_json::json!({"at": 3000, "by": "agent_ended", "left_in_pane": true})
    );
    for (by, word) in [
        (ClosedBy::Time, "time"),
        (ClosedBy::Stopped, "stopped"),
        (ClosedBy::AgentEnded, "agent_ended"),
        (ClosedBy::AccountSpent, "account_spent"),
    ] {
        round_trips(by);
        assert_eq!(serde_json::to_value(by).unwrap(), word);
    }
    // While it is kept open: the move gives the time, and no close.
    let mut open = let_go(ClosedBy::Time, None, false);
    open.stages[0].end.as_mut().unwrap().closed = None;
    let waiting = &mut open.waiting.as_mut().unwrap().on;
    waiting.closed = None;
    waiting.open_until = Some(3800);
    round_trips(open.clone());
    let json = serde_json::to_value(&open).expect("held state as JSON");
    assert_eq!(json["waiting"]["open_until"], 3800);
    assert!(json["stages"][0]["end"].get("closed").is_none());
}

/// Code's start 2 stopped short twice in its session, each stop-short
/// answered there: the first by a retry, the second by a tell, the start
/// having taken both.
fn two_answers() -> HeldState {
    let mut state = held();
    let stop_short = |answered, words: &str, answer: AnswerHeld| EndHeld {
        of: EndOf::Stage {
            stage: "code".into(),
            start: 2,
            state: StageState::EndedShort,
            quiet_from: None,
            answered,
            end: Box::new(StageEnd {
                words: Some(words.into()),
                needs: Some(StopKind::NeedsAnswer),
                open_until: Some(200 + 3600),
                ..StageEnd::default()
            }),
        },
        read_at: 200,
        delivery_recorded: true,
        answer: Some(answer),
        claim: None,
    };
    state.ends = vec![
        stop_short(
            0,
            "Which file?",
            AnswerHeld {
                words: "notes.md".into(),
                act: Act::Retry,
                at: 300,
                session: Some(Handed {
                    sent_at: 298,
                    received_at: 300,
                }),
                by: None,
                key: None,
                answers: Some(picked()),
                typed: None,
            },
        ),
        stop_short(
            1,
            "And its text?",
            AnswerHeld {
                words: "Hello.".into(),
                act: Act::Message,
                at: 400,
                session: Some(Handed {
                    sent_at: 395,
                    received_at: 400,
                }),
                by: None,
                key: None,
                answers: None,
                typed: Some(TypedHeld {
                    host: Some("build-host".into()),
                    prompts: vec![TypedPrompt {
                        words: "Hello.".into(),
                        at: 395,
                    }],
                }),
            },
        ),
    ];
    state.stages[0].start.as_mut().expect("a start").answered = 2;
    state
}

#[test]
fn an_answer_being_taken() {
    // A stop-short's end claimed by an answer being handed to its
    // session: who gives it, the key it named, when and until when, each
    // read back as written, and a claim that names nothing writes nothing.
    let mut state = two_answers();
    state.ends[1].answer = None;
    state.ends[1].claim = Some(AnswerClaim {
        amendments: vec![],
        by: Some("east/ops".into()),
        key: Some("stage/code/2/ended-short/1".parse().expect("a key")),
        at: 500,
        until: 1400,
        host: Some("deneb".into()),
        process: Some("4242@100.000000".into()),
        words: Some("Use the second.".into()),
        act: Some(Act::Retry),
        handed: true,
        sent: Some(510),
        ask: None,
        answers: None,
    });
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    assert_eq!(
        json["ends"][1]["claim"],
        serde_json::json!({
            "by": "east/ops",
            "key": "stage/code/2/ended-short/1",
            "at": 500,
            "until": 1400,
            "host": "deneb",
            "process": "4242@100.000000",
            "words": "Use the second.",
            "act": "retry",
            "handed": true,
            "sent": 510,
        })
    );
    // A claim that names no host, command, words or act, handed and sent
    // nothing, writes when it was made and until when it holds alone.
    let bare = AnswerClaim {
        amendments: vec![],
        by: None,
        key: None,
        at: 500,
        until: 1400,
        host: None,
        process: None,
        words: None,
        act: None,
        handed: false,
        sent: None,
        ask: None,
        answers: None,
    };
    assert_eq!(
        serde_json::to_value(&bare).expect("a claim as JSON"),
        serde_json::json!({"at": 500, "until": 1400})
    );
    round_trips(bare);
    let unclaimed = serde_json::to_value(&state.ends[0]).expect("an end as JSON");
    assert!(unclaimed.get("claim").is_none(), "{unclaimed}");
}

#[test]
fn two_answers_in_one_session() {
    // Two answers: each field reads back as written, and the two ends key
    // apart.
    let state = two_answers();
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    assert_eq!(json["stages"][0]["start"]["answered"], 2);
    assert!(json["ends"][0].get("answered").is_none(), "none at zero");
    assert_eq!(json["ends"][1]["answered"], 1);
    assert_eq!(
        json["ends"][0]["answer"],
        serde_json::json!({
            "words": "notes.md",
            "answers": {"who": {"options": ["second"], "words": "Not alone."}},
            "act": "retry",
            "at": 300,
            "session": {"sent_at": 298, "received_at": 300},
        })
    );
    assert_eq!(json["ends"][1]["answer"]["act"], "message");
    assert!(
        json["ends"][1]["answer"].get("answers").is_none(),
        "no picks"
    );
    assert!(json["ends"][0].get("claim").is_none(), "none unclaimed");
    assert_ne!(state.ends[0].of.key(), state.ends[1].of.key());
    assert!(!state.ends[0].same(&state.ends[1].of));
    // An answer taken by no session, as a retry past the time gives none.
    round_trips(AnswerHeld {
        words: "notes.md".into(),
        act: Act::Retry,
        at: 300,
        session: None,
        by: None,
        key: None,
        answers: None,
        typed: None,
    });
}

#[test]
fn an_answer_with_who_gave_it_and_its_key() {
    // Who gave an answer, as the answering command's recipient named it,
    // and the key it named, each read back as written; an answer that
    // names neither writes neither.
    let answer = AnswerHeld {
        words: "the queue".into(),
        act: Act::Retry,
        at: 300,
        session: None,
        by: Some("east/ops".into()),
        key: Some("stage/construct/1/ended-short".parse().expect("a key")),
        answers: None,
        typed: None,
    };
    round_trips(answer.clone());
    let json = serde_json::to_value(&answer).expect("the answer as JSON");
    assert_eq!(json["by"], "east/ops");
    assert_eq!(json["key"], "stage/construct/1/ended-short");
    let unnamed = AnswerHeld {
        by: None,
        key: None,
        ..answer
    };
    assert_eq!(
        serde_json::to_value(&unnamed).expect("the answer as JSON"),
        serde_json::json!({"words": "the queue", "act": "retry", "at": 300})
    );
    round_trips(unnamed);
}

#[test]
fn an_ends_key_with_and_without_answers() {
    // A stage's end keys with no count where its start took no answers,
    // and names the count when there are some.
    let end = |state, quiet_from, answered| EndOf::Stage {
        stage: "code".into(),
        start: 2,
        state,
        quiet_from,
        answered,
        end: Box::default(),
    };
    assert_eq!(
        end(StageState::EndedShort, None, 0).key(),
        "stage code 2 EndedShort "
    );
    assert_eq!(
        end(StageState::Stuck, Some(160), 0).key(),
        "stage code 2 Stuck 160"
    );
    assert_eq!(
        end(StageState::EndedShort, None, 1).key(),
        "stage code 2 EndedShort  1"
    );
    assert_eq!(
        end(StageState::Stuck, Some(160), 2).key(),
        "stage code 2 Stuck 160 2"
    );
    assert_ne!(
        end(StageState::EndedShort, None, 1).key(),
        end(StageState::EndedShort, None, 2).key()
    );
}

#[test]
fn every_ends_key_round_trips() {
    // Each end's key as callers see it, made from the parts of the held
    // key, read back from its token and written to JSON as that token.
    let stage = |state, quiet_from, answered| EndOf::Stage {
        stage: "construct".into(),
        start: 1,
        state,
        quiet_from,
        answered,
        end: Box::default(),
    };
    let submission = |verdict| EndOf::Submission {
        submit: 2,
        verdict,
        earlier: false,
    };
    let ends = [
        (
            stage(StageState::EndedShort, None, 0),
            "stage/construct/1/ended-short",
        ),
        (
            stage(StageState::EndedShort, None, 1),
            "stage/construct/1/ended-short/1",
        ),
        (
            stage(StageState::Delivered, None, 0),
            "stage/construct/1/delivered",
        ),
        (
            stage(StageState::Finished, None, 2),
            "stage/construct/1/finished/2",
        ),
        (stage(StageState::Lost, None, 0), "stage/construct/1/lost"),
        (
            stage(StageState::NeverBegun, None, 0),
            "stage/construct/1/never-begun",
        ),
        (
            stage(StageState::Stuck, Some(160), 0),
            "stage/construct/1/stuck",
        ),
        (
            submission(Verdict::Landed {
                commit: Revision("abc".into()),
                place_removed: false,
                branch_removed: false,
            }),
            "submission/2/landed",
        ),
        (
            submission(Verdict::Failed {
                words: "check failed".into(),
            }),
            "submission/2/failed",
        ),
        (
            submission(Verdict::Conflict {
                files: vec!["a.rs".into()],
                words: "conflict".into(),
            }),
            "submission/2/conflict",
        ),
        (submission(Verdict::Withdrawn), "submission/2/withdrawn"),
        (
            submission(Verdict::Refused {
                reason: "no queue".into(),
            }),
            "submission/2/refused",
        ),
        (
            EndOf::Stall {
                since: 3700,
                waiting: "a retry of construct".into(),
                answerer: None,
                stop_short: None,
                answerer_read: true,
            },
            "stall/3700",
        ),
        (
            EndOf::Unread {
                stage: "construct".into(),
                start: 1,
                since: 3600,
                unread: vec!["the agent's state".into()],
            },
            "unread/construct/1",
        ),
        (
            EndOf::OwnWork {
                stage: "construct".into(),
                start: 1,
                since: 3600,
                tasks: vec![],
            },
            "own-work/construct/1",
        ),
        (
            EndOf::Outlives {
                stage: "construct".into(),
                start: 1,
                since: 3600,
            },
            "outlives/construct/1",
        ),
        (
            EndOf::Over {
                over: Over::Dropped,
                words: None,
                head: None,
            },
            "over/dropped",
        ),
        (
            EndOf::Over {
                over: Over::Done,
                words: None,
                head: None,
            },
            "over/done",
        ),
    ];
    for (end, token) in ends {
        let key = end.end_key();
        assert_eq!(key.to_string(), token);
        assert_eq!(token.parse::<EndKey>(), Ok(key.clone()), "{token}");
        assert_eq!(
            serde_json::to_value(&key).expect("written"),
            serde_json::json!(token)
        );
        round_trips(key);
    }
    // Every state a stage's key may name reads back.
    for state in [
        StageState::NotReached,
        StageState::WaitingOnCaller,
        StageState::WaitingOnReadiness,
        StageState::WaitingForRoom,
        StageState::Refused,
        StageState::Starting,
        StageState::Started,
        StageState::Begun,
        StageState::NeverBegun,
        StageState::Stuck,
        StageState::Lost,
        StageState::Stopped,
        StageState::Delivered,
        StageState::Repeating,
        StageState::EndedShort,
        StageState::Finished,
    ] {
        round_trips(stage(state, None, 3).end_key());
    }
    // The end of a drop is written as its over, keys `over/dropped` as
    // held state records it, and is owed to the place's recipients that
    // are no role's address, carried by no notice.
    let dropped = EndOf::Over {
        over: Over::Dropped,
        words: None,
        head: None,
    };
    assert_eq!(
        serde_json::to_value(&dropped).expect("written"),
        serde_json::json!({"of": "over", "over": "dropped"})
    );
    round_trips(dropped.clone());
    assert_eq!(dropped.key(), "over dropped");
    assert_eq!(
        EndOf::Over {
            over: Over::Done,
            words: None,
            head: None
        }
        .key(),
        "over done"
    );
    let mut state = held();
    state.ends.push(EndHeld {
        of: dropped,
        read_at: 500,
        delivery_recorded: false,
        answer: None,
        claim: None,
    });
    round_trips(state.clone());
    let end = state.ends.last().expect("the drop's end");
    assert_eq!(
        end.recipients(&state.place.recipients),
        state.place.recipients
    );
    assert!(!end.noticed(), "a notice carries the drop");
}

/// seam-contracts' "The end round-trips": the end of a place with nothing
/// left to do reads back equal from held state and its key from its token
/// alone, and is noticed and owed to every recipient, a role's address
/// among them (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
/// An end with no commit is written with no field for one, and reads back
/// with none.
#[test]
fn an_end_with_nothing_left_round_trips() {
    let nothing = EndOf::Nothing {
        words: "nothing was left to do".into(),
        head: Some(Revision::new("9c1e07b")),
    };
    assert_eq!(
        serde_json::to_value(&nothing).expect("written"),
        serde_json::json!({
            "of": "nothing",
            "words": "nothing was left to do",
            "head": "9c1e07b"
        })
    );
    assert_eq!(nothing.key(), "over nothing");
    let key = nothing.end_key();
    assert_eq!(key.to_string(), "over/nothing");
    assert_eq!("over/nothing".parse::<EndKey>(), Ok(key.clone()));
    round_trips(key);
    let mut state = held();
    state.place.recipients = vec!["east/planner".into(), "boomdrive".into()];
    state.ends.push(EndHeld {
        of: nothing,
        read_at: 500,
        delivery_recorded: false,
        answer: None,
        claim: None,
    });
    round_trips(state.clone());
    let end = state.ends.last().expect("the end");
    assert_eq!(
        end.recipients(&state.place.recipients),
        ["east/planner", "boomdrive"]
    );
    assert_eq!(
        end.pending(&state.place, &Owing::default()),
        ["east/planner", "boomdrive"]
    );
    assert!(end.noticed(), "no notice carries the end");

    let bare = EndOf::Nothing {
        words: "nothing was left to do".into(),
        head: None,
    };
    assert_eq!(
        serde_json::to_value(&bare).expect("written"),
        serde_json::json!({"of": "nothing", "words": "nothing was left to do"})
    );
    round_trips(bare);
}

#[test]
fn a_key_in_another_form_is_refused() {
    // Any other form is refused, naming the forms, the held key's among
    // them.
    for given in [
        "construct",
        "stage/construct/1",
        "stage//1/ended-short",
        "stage/construct/one/ended-short",
        "stage/construct/1/ended_short",
        "stage/construct/1/ended-short/0",
        "stage/construct/01/ended-short",
        "stage/construct/1/ended-short/1/2",
        "submission/2/merged",
        "submission/2",
        "stall/soon",
        "stall/",
        "unread/construct",
        "unread//1",
        "unread/construct/one",
        "unread/construct/01",
        "own-work/construct",
        "own-work//1",
        "own-work/construct/one",
        "own-work/construct/01",
        "own_work/construct/1",
        "outlives/construct",
        "outlives//1",
        "outlives/construct/one",
        "outlives/construct/01",
        "branch-held/main",
        "branch-held//1",
        "branch-held/main/one",
        "branch-held/main/01",
        "branch_held/main/1",
        "over/landed",
        "over/",
        "over/Dropped",
        "over/dropped/1",
        "over dropped",
        "stage construct 1 EndedShort ",
        "",
    ] {
        let refused = given.parse::<EndKey>().unwrap_err();
        assert!(
            refused.contains(END_KEY_FORMS) && refused.contains(&format!("`{given}`")),
            "{given}: {refused}"
        );
        assert!(serde_json::from_value::<EndKey>(serde_json::json!(given)).is_err());
    }
}

#[test]
fn a_key_of_a_session_reads_back() {
    // A statechart session's stage holds `/`, so its key is read from its
    // end, and reads back as written, alone and in a document.
    for (given, stage, start, answered) in [
        ("stage/main.work#1/1/1/ended-short", "main.work#1/1", 1, 0),
        ("stage/main.work#1/2/3/ended-short/2", "main.work#1/2", 3, 2),
        ("stage/a/delivered/1/delivered", "a/delivered", 1, 0),
    ] {
        let key: EndKey = given.parse().unwrap_or_else(|why| panic!("{why}"));
        let state = match &key {
            EndKey::Stage { state, .. } => *state,
            other => panic!("{other:?}"),
        };
        assert_eq!(
            key,
            EndKey::Stage {
                stage: stage.into(),
                start,
                state,
                answered,
            }
        );
        assert_eq!(key.to_string(), given);
        let json = serde_json::to_value(&key).expect("a key writes");
        assert_eq!(serde_json::from_value::<EndKey>(json).ok(), Some(key));
    }
}

#[test]
fn a_state_with_no_agent_kept_open_writes_nothing_of_one() {
    // No agent kept open, no close, no answers and no `keep_open`: none is
    // written, and each end keys with no count.
    let state = held();
    let json = serde_json::to_value(&state).expect("held state as JSON");
    for field in ["open_until", "closed"] {
        assert!(json["stages"][0]["end"].get(field).is_none(), "{field}");
        assert!(json["waiting"].get(field).is_none(), "{field}");
    }
    for settings in [
        &json["stages"][0]["start"]["settings"],
        &json["place"]["every_stage"],
        &json["place"]["settings"]["code"],
    ] {
        assert!(settings.get("keep_open").is_none());
    }
    assert!(json["stages"][0]["start"].get("answered").is_none());
    for end in json["ends"].as_array().expect("ends") {
        assert!(end.get("answer").is_none() && end.get("answered").is_none());
    }
    assert_eq!(
        state
            .ends
            .iter()
            .map(|end| end.of.key())
            .collect::<Vec<_>>(),
        vec![
            "stage code 2 Delivered ",
            "stage code 3 Stuck 160",
            "submission 2 landed",
            "stall 190",
        ]
    );
}

#[test]
fn settings_under_others_take_keep_open_whole() {
    // `keep_open` taken whole from the settings over, else kept, beside
    // the model.
    let under = Settings {
        keep_open: Some("1h".into()),
        ..settings()
    };
    let over = Settings {
        keep_open: Some("10m".into()),
        ..Settings::default()
    };
    assert_eq!(under.under(&over).keep_open.as_deref(), Some("10m"));
    assert_eq!(
        under.under(&Settings::default()).keep_open.as_deref(),
        Some("1h")
    );
    assert_eq!(
        Settings::default().under(&under).keep_open.as_deref(),
        Some("1h")
    );
    round_trips(under);
}

/// Settings giving the variables flume sets to the place's drive read
/// back unchanged, settings that name none read as giving none, and a
/// nearer layer's list, an empty one among them, is taken whole over a
/// farther one's (an-agents-settings-give-it-its-places-drive).
#[test]
fn settings_take_drive_variables_whole() {
    let tool = Settings {
        drive_variables: Some(vec!["TOOL_DRIVE".into()]),
        ..settings()
    };
    round_trips(tool.clone());
    assert_eq!(
        serde_json::to_value(&tool).unwrap()["drive_variables"],
        serde_json::json!(["TOOL_DRIVE"])
    );
    let bare = serde_json::to_value(settings()).unwrap();
    assert!(bare.get("drive_variables").is_none());
    let bare: Settings = serde_json::from_value(bare).unwrap();
    assert_eq!(bare.drive_variables, None);
    let none = Settings {
        drive_variables: Some(vec![]),
        ..Settings::default()
    };
    assert_eq!(tool.under(&none).drive_variables, Some(vec![]));
    let other = Settings {
        drive_variables: Some(vec!["OTHER_DRIVE".into(), "TOOL_DRIVE".into()]),
        ..Settings::default()
    };
    assert_eq!(
        tool.under(&other).drive_variables,
        Some(vec!["OTHER_DRIVE".into(), "TOOL_DRIVE".into()])
    );
    assert_eq!(
        tool.under(&Settings::default()).drive_variables,
        Some(vec!["TOOL_DRIVE".into()])
    );
    round_trips(none);
}

/// The four lists of names read back unchanged, settings that name none
/// write none, and a kind's and a repository's are added together, the
/// kind's first and each name once
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
#[test]
fn settings_add_their_names_together() {
    let names = |names: &[&str]| Some(names.iter().map(|name| name.to_string()).collect());
    let kind = Settings {
        skills: names(&["one"]),
        tools: names(&["search"]),
        subagents: names(&["Explore"]),
        ..Settings::default()
    };
    let repository = Settings {
        skills: names(&["two", "one"]),
        plugins: names(&["claims"]),
        ..Settings::default()
    };
    round_trips(kind.clone());
    round_trips(repository.clone());
    let both = kind.under(&repository);
    assert_eq!(both.skills, names(&["one", "two"]));
    assert_eq!(both.tools, names(&["search"]));
    assert_eq!(both.subagents, names(&["Explore"]));
    assert_eq!(both.plugins, names(&["claims"]));
    let bare = serde_json::to_value(settings()).unwrap();
    for key in ["skills", "tools", "subagents", "plugins"] {
        assert!(bare.get(key).is_none(), "{key} is written");
    }
    assert_eq!(settings().under(&settings()).skills, None);
}

/// Each of flume's words is how its tool is written.
#[test]
fn a_tool_is_one_of_flumes_words() {
    for tool in Tool::ALL {
        assert_eq!(serde_json::to_value(tool).unwrap(), tool.word());
        round_trips(tool);
    }
}

/// What a start holds: each thing with its layer, one not found, one not
/// passed and a server dropped.
fn session_held() -> Held {
    let missing = |what, name: &str, from, why| Missing {
        what,
        named: Named::new(name, from),
        why,
    };
    Held {
        from: Servers::Listed,
        skills: vec![Named::new("one", Layer::Kind)],
        tools: vec![Named::new("shell", Layer::Default)],
        subagents: vec![Named::new("Explore", Layer::Repository)],
        plugins: vec![PluginHeld {
            named: Named::new("queue", Layer::Repository),
            folder: "/opt/queue".into(),
        }],
        servers: vec![Named::new("flume", Layer::Default)],
        missing: vec![
            missing(
                What::Skill,
                "two",
                Layer::Repository,
                Why::NotFound {
                    looked_in: vec!["the repository".into(), "the plugin queue".into()],
                },
            ),
            missing(What::Tool, "search", Layer::Kind, Why::NotPassed),
            missing(What::Server, "flume", Layer::Repository, Why::Dropped),
            missing(What::Import, "@style.md", Layer::Account, Why::NotTakenIn),
        ],
        session_hook: Some("sh '/home/a/hook' session".into()),
        memories: Some(MemoriesWay::Switched),
    }
}

/// A start that recorded what its session holds reads back unchanged, and
/// one that recorded nothing of it, as an older flume's, writes none.
#[test]
fn a_start_with_what_it_holds_round_trips() {
    let bare = held().stages[0].start.clone().unwrap();
    let written = serde_json::to_value(&bare).unwrap();
    assert!(written.get("holds").is_none(), "{written}");
    round_trips(bare.clone());
    // A start that had no standing prompt stays apart from one of a flume
    // that kept none.
    for text in [None, Some("Each page is quick.\n".to_string())] {
        round_trips(StartHeld {
            standing: Some(StandingHeld { text }),
            ..bare.clone()
        });
    }
    assert!(written.get("parts").is_none(), "{written}");
    let part = |of, version: Option<&str>| PartHeld {
        of,
        source: "intent".into(),
        version: version.map(str::to_string),
        at: (0, 7),
    };
    let parted = StartHeld {
        parts: vec![
            part(PromptKind::Standing, Some("93d0eae827c6")),
            part(PromptKind::Prompt, None),
        ],
        ..bare.clone()
    };
    assert_eq!(
        serde_json::to_value(&parted).unwrap()["parts"],
        serde_json::json!([
            {"in": "standing", "source": "intent", "version": "93d0eae827c6", "at": [0, 7]},
            {"in": "prompt", "source": "intent", "at": [0, 7]},
        ])
    );
    round_trips(parted);
    let start = StartHeld {
        holds: Some(session_held()),
        ..bare
    };
    let written = serde_json::to_value(&start).unwrap();
    assert_eq!(written["holds"]["skills"][0]["from"], "kind");
    assert_eq!(written["holds"]["missing"][0]["name"], "two");
    round_trips(start);
    round_trips(Held {
        from: Servers::Account,
        ..Held::default()
    });
}

/// A profile that gives its program no list answers each thing that a layer
/// named as not passed, and none of the tools that every stage has.
#[test]
fn a_profile_with_no_list_passes_nothing() {
    let contents = Contents {
        skills: vec![Named::new("one", Layer::Kind)],
        tools: vec![
            Named::new("shell", Layer::Default),
            Named::new("search", Layer::Kind),
        ],
        ..Contents::default()
    };
    let held = Held::not_passed(&contents);
    assert!(held.skills.is_empty() && held.tools.is_empty());
    let missing: Vec<_> = held
        .missing
        .iter()
        .map(|missing| (missing.what, missing.named.name.as_str(), &missing.why))
        .collect();
    assert_eq!(
        missing,
        [
            (What::Skill, "one", &Why::NotPassed),
            (What::Tool, "search", &Why::NotPassed)
        ]
    );
    round_trips(contents);
}

#[test]
fn a_role_runs_address() {
    let held = held();
    assert_eq!(held.role.as_deref(), Some("madswan/planner"));
    let value = serde_json::to_value(&held).unwrap();
    assert_eq!(value["role"], "madswan/planner");
    round_trips(HeldState { role: None, ..held });
}

#[test]
fn a_wake_not_made_and_the_submission_before_the_launch() {
    let held = held();
    let value = serde_json::to_value(&held).unwrap();
    assert_eq!(
        value["unwoken"]["madswan/ops"],
        "the host's configuration names no role for madswan/ops"
    );
    assert_eq!(value["submission"]["before"], "3");
    round_trips(HeldState {
        unwoken: BTreeMap::new(),
        ..held
    });
}

#[test]
fn a_role_run_as_its_source_declares_it() {
    // A run's entry with every key, and with none it may leave out; its
    // stream is its address's, so it holds none.
    let run = RoleRun {
        source: "acme".into(),
        repository: "/r".into(),
        kind: "turn".into(),
        priority: 5,
        base: Some("next".into()),
        brief: Some("read the records".into()),
        name: Some("east".into()),
        intent: Some("east-planner".into()),
        intent_brief: Some("Plan the east.".into()),
        agents: RoleAgents {
            every_stage: Settings {
                model: Some("opus".into()),
                ..Settings::default()
            },
            stages: BTreeMap::from([(
                "turn".into(),
                Settings {
                    instructions: Some("be brief".into()),
                    ..Settings::default()
                },
            )]),
        },
        answers: Some("The work's scope.".into()),
        answerer: true,
        repositories: Vec::new(),
        kinds: BTreeMap::new(),
    };
    round_trips(run);
    // Each field by name, so that a key added to the entry is given here.
    let bare = RoleRun {
        source: "acme".into(),
        repository: "/r".into(),
        repositories: Vec::new(),
        kind: "turn".into(),
        priority: 5,
        base: None,
        brief: None,
        name: None,
        intent: None,
        intent_brief: None,
        agents: RoleAgents::default(),
        answers: None,
        answerer: false,
        kinds: BTreeMap::new(),
    };
    round_trips(bare.clone());
    assert_eq!(
        serde_json::to_value(&bare).unwrap(),
        serde_json::json!({"source": "acme", "repository": "/r", "kind": "turn", "priority": 5}),
        "only the keys the entry gives"
    );
    let unsourced: RoleRun = serde_json::from_value(
        serde_json::json!({"repository": "/r", "kind": "planner", "priority": 5}),
    )
    .unwrap();
    assert_eq!(unsourced.source, "", "a run that names no source");
}

#[test]
fn a_standing_roles_entry_round_trips() {
    // A standing role's entry gives its repositories, the first its
    // repository, and the kinds its session launches its projects as; an
    // entry that gives neither reads none.
    let run = RoleRun {
        source: "acme".into(),
        repository: "/code/flume".into(),
        repositories: vec!["/code/flume".into(), "/code/blueprints".into()],
        kind: "desk".into(),
        priority: 0,
        base: None,
        brief: None,
        name: None,
        intent: None,
        intent_brief: None,
        agents: RoleAgents::default(),
        answers: None,
        answerer: false,
        kinds: BTreeMap::from([
            ("change".into(), "a change a design asks for".into()),
            ("fix".into(), "a failing landing or check".into()),
        ]),
    };
    round_trips(run.clone());
    let json = serde_json::to_value(&run).unwrap();
    assert_eq!(
        json["repositories"],
        serde_json::json!(["/code/flume", "/code/blueprints"])
    );
    assert_eq!(json["kinds"]["fix"], "a failing landing or check");
    let bare_run: RoleRun = serde_json::from_value(
        serde_json::json!({"source": "acme", "repository": "/r", "kind": "turn", "priority": 0}),
    )
    .unwrap();
    assert!(bare_run.repositories.is_empty(), "no repositories given");
    assert!(bare_run.kinds.is_empty(), "no kinds given");
    let bare = serde_json::to_value(&bare_run).unwrap();
    assert!(bare.get("repositories").is_none() && bare.get("kinds").is_none());
}

#[test]
fn what_a_source_declares_for_an_address() {
    // A run, a standing agent and a carried address, an entry that
    // declares nothing, and a roles file not read, as the host gives them.
    let standing = StandingAgent {
        source: "acme".into(),
        agent: "east-design".into(),
        session: None,
        answers: Some("A decision the design has not made.".into()),
        answerer: false,
    };
    let roles = HostRoles {
        declared: BTreeMap::from([
            (
                "east/design".to_string(),
                RoleEntry::Standing(standing.clone()),
            ),
            (
                "north/planner".to_string(),
                RoleEntry::Carried(CarriedRole {
                    source: "acme".into(),
                    answers: Some("The work's scope.".into()),
                }),
            ),
            (
                "east/operator".to_string(),
                RoleEntry::Run(Box::new(RoleRun {
                    source: "beta".into(),
                    repository: "/r".into(),
                    kind: "turn".into(),
                    priority: 0,
                    base: None,
                    brief: None,
                    name: None,
                    intent: None,
                    intent_brief: None,
                    agents: RoleAgents::default(),
                    answers: None,
                    answerer: true,
                    repositories: Vec::new(),
                    kinds: BTreeMap::new(),
                })),
            ),
        ]),
        refused: vec![RoleRefused {
            address: "east/ops".into(),
            source: "acme".into(),
            reason: "its kind beta/turn is not acme's own".into(),
        }],
        unread: BTreeMap::from([(
            "gamma".to_string(),
            RolesUnread {
                file: "/state/gamma/roles.toml".into(),
                reason: "is not TOML".into(),
            },
        )]),
    };
    round_trips(roles.clone());
    round_trips(HostRoles::default());
    assert_eq!(
        serde_json::to_value(HostRoles::default()).unwrap(),
        serde_json::json!({})
    );
    assert_eq!(
        serde_json::to_value(RoleEntry::Standing(standing.clone())).unwrap(),
        serde_json::json!({"standing": {
            "source": "acme",
            "agent": "east-design",
            "answers": "A decision the design has not made."
        }})
    );
    assert_eq!(roles.run("east/design"), None, "a standing address's run");
    assert_eq!(
        roles.standing(),
        BTreeMap::from([("east/design".to_string(), standing)])
    );
    assert_eq!(
        roles.declared("east/ops"),
        Err("its kind beta/turn is not acme's own".into())
    );
    assert!(roles
        .declared("west/ops")
        .is_err_and(|why| why.contains("no source") && why.contains("west/ops")));
    let door = StreamAnswerer::Stands(DeclaredBy {
        address: "east/operator".into(),
        source: "beta".into(),
    });
    assert_eq!(roles.answerer("east"), Some(door.clone()));
    assert_eq!(
        roles.answerer("north"),
        None,
        "a carried address stands behind none"
    );
    round_trips(door);
    round_trips(StreamAnswerer::Contested {
        roles: vec![
            DeclaredBy {
                address: "east/operator".into(),
                source: "acme".into(),
            },
            DeclaredBy {
                address: "east/ops".into(),
                source: "beta".into(),
            },
        ],
    });
    let answering = roles.answering();
    round_trips(answering[0].clone());
    assert_eq!(
        answering
            .iter()
            .map(|role| (role.address.as_str(), role.stream.as_str()))
            .collect::<Vec<_>>(),
        [("east/design", "east"), ("north/planner", "north")],
        "each address declared with its words, and its stream"
    );
}

#[test]
fn a_standing_address_round_trips() {
    // A standing address reads back as written, for the seams' types: a
    // standing entry with and without its session, its words and its
    // standing behind its stream, a part's agents read, two of one name
    // among them, and not read, and a session from the entry's own
    // `session`.
    let entry = StandingAgent {
        source: "acme".into(),
        agent: "madswan-planner".into(),
        session: Some("madswan".into()),
        answers: Some("The work's scope.".into()),
        answerer: true,
    };
    round_trips(entry.clone());
    let bare = StandingAgent {
        session: None,
        answers: None,
        answerer: false,
        ..entry
    };
    round_trips(bare.clone());
    assert_eq!(
        serde_json::to_value(&bare).unwrap(),
        serde_json::json!({"source": "acme", "agent": "madswan-planner"}),
        "no session, words or standing behind where the entry gives none"
    );
    let named = |name: &str, pane: &str, state| NamedAgent {
        name: name.into(),
        at: format!("terminal:{pane}@/run/madswan.sock"),
        state,
    };
    let read = AgentsIn::Read {
        agents: vec![
            named("madswan-planner", "w1-1", AgentState::Waiting),
            named("madswan-ops", "w1-2", AgentState::Working),
            named("madswan-ops", "w1-3", AgentState::Asking),
        ],
    };
    round_trips(read.clone());
    let json = serde_json::to_value(&read).unwrap();
    assert_eq!(
        json["read"]["agents"][0],
        serde_json::json!({
            "name": "madswan-planner",
            "at": "terminal:w1-1@/run/madswan.sock",
            "state": "waiting"
        })
    );
    round_trips(AgentsIn::Read { agents: vec![] });
    let unread = AgentsIn::Unread {
        reason: NO_NAMED_AGENTS.into(),
    };
    round_trips(unread.clone());
    assert_eq!(
        serde_json::to_value(&unread).unwrap(),
        serde_json::json!({"unread": {"reason": "the terminal holds no agent a name finds"}})
    );
    round_trips(SessionFrom::Role);
    assert_eq!(serde_json::to_value(SessionFrom::Role).unwrap(), "role");
    let session = SessionHeld {
        name: Some("madswan".into()),
        from: SessionFrom::Role,
    };
    round_trips(session.clone());
    assert_eq!(
        serde_json::to_value(session).unwrap(),
        serde_json::json!({"name": "madswan", "from": "role"})
    );
}

#[test]
fn streams_and_pools_as_the_configuration_names_them() {
    round_trips(Stream {
        agents: Some(5),
        priority: 10,
        pool: Some("work".into()),
        threshold: Some(60),
        session: Some("office".into()),
        labels: BTreeMap::from([
            (
                "operation".into(),
                Share {
                    owed: 2,
                    reserved: 1,
                },
            ),
            (
                "construction".into(),
                Share {
                    owed: 0,
                    reserved: 0,
                },
            ),
        ]),
        ..Stream::default()
    });
    round_trips(Stream::default());
    let pool = Pool {
        strategy: Strategy::FillFirst,
        threshold: None,
        accounts: vec![
            Account {
                name: "work-1".into(),
                program: "agent".into(),
                env: BTreeMap::from([("AGENT_HOME".into(), "~/.agent-work-1".into())]),
                agents: Some(4),
                usage: None,
            },
            Account {
                name: "work-2".into(),
                program: "agent".into(),
                env: BTreeMap::new(),
                agents: None,
                usage: None,
            },
        ],
    };
    round_trips(pool.clone());
    round_trips(Pool {
        strategy: Strategy::LeastBusy,
        ..pool
    });
    for (strategy, spelled) in [
        (Strategy::FillFirst, "fill-first"),
        (Strategy::LeastBusy, "least-busy"),
    ] {
        assert_eq!(strategy.name(), spelled);
        assert_eq!(
            serde_json::to_string(&strategy).unwrap(),
            format!("{spelled:?}")
        );
    }
    for from in [
        StreamFrom::Launch,
        StreamFrom::Intent,
        StreamFrom::HostRepositoryKind,
        StreamFrom::HostRepository,
        StreamFrom::HostKind,
        StreamFrom::Drive,
        StreamFrom::Default,
    ] {
        round_trips(StreamHeld {
            name: DEFAULT_STREAM.into(),
            from,
            selector: None,
            control: None,
        });
    }
    assert_eq!(
        serde_json::to_string(&StreamFrom::HostRepositoryKind).unwrap(),
        "\"host-repository-kind\""
    );
    assert_eq!(
        serde_json::to_string(&StreamFrom::Drive).unwrap(),
        "\"drive\""
    );
    for from in [PoolFrom::Stream, PoolFrom::Host] {
        round_trips(PoolNamed {
            name: "work".into(),
            from,
        });
    }
}

/// A pool with its strategy and threshold, and an account's reading with
/// its usage windows, read back as written in the host's form.
#[test]
fn a_pool_and_a_reading() {
    let pool = Pool {
        strategy: Strategy::MostLeft,
        threshold: Some(85),
        accounts: vec![Account {
            name: "work-1".into(),
            program: "agent".into(),
            env: BTreeMap::new(),
            agents: None,
            usage: None,
        }],
    };
    round_trips(pool.clone());
    let json = serde_json::to_value(&pool).unwrap();
    assert_eq!(json["strategy"], serde_json::json!("most-left"));
    assert_eq!(json["threshold"], serde_json::json!(85));
    assert!(json["accounts"][0].get("usage").is_none());
    assert_eq!(Strategy::MostLeft.name(), "most-left");
    // 2026-11-05T14:02:00Z, and its 5-hour window's reset at 17:00.
    let reading = AccountReading {
        taken_at: 1_793_887_320,
        agent: "flume:6c61b9842ad5:fix--a-fix:code:1".into(),
        session: Some("4e3c05c8-51c4-4449-8577-4f7038e394bf".into()),
        windows: vec![
            UsageWindow {
                name: "five_hour".into(),
                used: 4_200,
                resets_at: Some(1_793_898_000),
            },
            UsageWindow {
                name: "seven_day".into(),
                used: 2_350,
                resets_at: None,
            },
        ],
    };
    round_trips(reading.clone());
    let json = serde_json::to_value(&reading).unwrap();
    assert_eq!(json["taken_at"], serde_json::json!("2026-11-05T14:02:00Z"));
    assert_eq!(json["windows"][0]["used"], serde_json::json!(42));
    assert_eq!(
        json["windows"][0]["resets_at"],
        serde_json::json!("2026-11-05T17:00:00Z")
    );
    assert_eq!(json["windows"][1]["used"], serde_json::json!(23.5));
    assert!(json["windows"][1].get("resets_at").is_none());
    let offset: AccountReading = serde_json::from_value(serde_json::json!({
        "taken_at": "2026-11-05T09:02:00-05:00",
        "agent": "flume:6c61b9842ad5:fix--a-fix:code:1",
        "windows": [{"name": "five_hour", "used": 42, "resets_at": "2026-11-05T17:00:00.000Z"}],
    }))
    .unwrap();
    assert_eq!(offset.taken_at, reading.taken_at);
    assert_eq!(offset.session, None);
    assert_eq!(offset.windows[0], reading.windows[0]);
    let unnamed = serde_json::to_value(AccountReading {
        session: None,
        ..reading
    })
    .unwrap();
    assert!(unnamed.get("session").is_none());
    let unstated = serde_json::to_value(Pool {
        threshold: None,
        ..pool
    })
    .unwrap();
    assert!(unstated.get("threshold").is_none());
}

/// A stage's move off an account past its threshold names the window
/// that held it and when that window resets; any other move names neither.
#[test]
fn a_move_past_a_threshold() {
    let moved = AccountMove {
        on: MoveOn::Stage {
            stage: "code".into(),
        },
        from: "work-1".into(),
        to: "work-2".into(),
        why: MoveWhy::Threshold,
        at: 50_400,
        carried: None,
        window: Some("5-hour".into()),
        until: Some(61_200),
    };
    round_trips(moved.clone());
    let json = serde_json::to_value(&moved).unwrap();
    assert_eq!(json["why"], serde_json::json!("threshold"));
    assert_eq!(json["window"], serde_json::json!("5-hour"));
    assert_eq!(json["until"], serde_json::json!(61_200));
    assert_eq!(MoveWhy::Threshold.name(), "threshold");
    let spent = AccountMove {
        why: MoveWhy::Spent,
        window: None,
        until: None,
        ..moved
    };
    let written = serde_json::to_value(&spent).unwrap();
    assert!(written.get("window").is_none() && written.get("until").is_none());
    round_trips(spent);
}

/// The seam-contracts spec's scenario "A stage's move": a held state
/// whose moves hold code's move, spent, reads back unchanged.
#[test]
fn a_stages_move() {
    let state = HeldState {
        moves: vec![AccountMove {
            on: MoveOn::Stage {
                stage: "code".into(),
            },
            from: "agent-1".into(),
            to: "agent-2".into(),
            why: MoveWhy::Spent,
            at: 47_400,
            carried: None,
            window: None,
            until: None,
        }],
        ..held()
    };
    round_trips(state.clone());
    assert_eq!(
        serde_json::to_value(&state).expect("held state as JSON")["moves"],
        serde_json::json!([{
            "on": "stage",
            "stage": "code",
            "from": "agent-1",
            "to": "agent-2",
            "why": "spent",
            "at": 47_400,
        }])
    );
}

#[test]
fn an_address_is_a_stream_and_a_role() {
    assert!(is_address("madswan/planner"));
    assert!(is_address("slc-2/ops.1"));
    assert_eq!(role_of("madswan/planner"), "planner");
    assert_eq!(stream_of("madswan/planner"), "madswan");
    assert_eq!(stream_of("slc-2/ops.1"), "slc-2");
    for session in [
        "ops",
        "term:p1@/tmp/term.sock",
        "a/b/c",
        "/planner",
        "madswan/",
        "role:planner",
    ] {
        assert!(!is_address(session), "{session} is a session's name");
    }
}

#[test]
fn an_ends_key_and_its_pending_recipients() {
    let ends = ends();
    let mut read_again = ends[0].of.clone();
    if let EndOf::Stage { end, .. } = &mut read_again {
        end.report = Some("read again".into());
    }
    assert!(
        ends[0].same(&read_again),
        "an end read again is the same end"
    );
    assert!(!ends[0].same(&ends[1].of), "a later start is another end");
    let recipients = vec!["operator".to_string(), "ops".to_string()];
    let mut place = held().place;
    place.recipients = recipients.clone();
    // With no delivery of it given, an end is owed to each recipient, with
    // no key; once the store of its drive gives its delivery, to each
    // reader its delivery owes.
    let none = Owing::default();
    assert_eq!(ends[0].pending(&place, &none), recipients);
    assert_eq!(ends[1].pending(&place, &none), recipients);
    assert!(ends[1].pending_to(&place, &none, "ops"));
    assert!(ends[0].pending_to(&place, &none, "operator"));
    place.token = Some("0a1b2c3d".into());
    let key = place.delivery_key(&ends[0].of).expect("a key");
    let mut owing = Owing::default();
    owing.deliveries.insert(
        key.clone(),
        EndDelivery {
            key,
            drive: "local".into(),
            number: 3,
            readers: recipients.clone(),
            owed: vec![OwedTo {
                noticed_at: Some(1_796_641_380),
                recipient: "ops".into(),
                expired: false,
                known: false,
            }],
            ..EndDelivery::default()
        },
    );
    assert_eq!(ends[0].pending(&place, &owing), vec!["ops".to_string()]);
    assert!(!ends[0].pending_to(&place, &owing, "operator"));
}

#[test]
fn whom_each_end_is_pending_for() {
    // Whom each end is pending for: code's end and the landing stand
    // pending for every recipient, the drop for the recipients that are
    // no role's address alone, and the drop is the one end no notice
    // carries. Once `boomdrive` confirms the drop, numbered after the
    // others, its position passes every end of the place.
    let end = |of| EndHeld {
        of,
        read_at: 100,
        delivery_recorded: false,
        answer: None,
        claim: None,
    };
    let mut state = held();
    state.place.recipients = vec!["east/planner".into(), "boomdrive".into()];
    state.ends = vec![
        end(EndOf::Stage {
            stage: "code".into(),
            start: 1,
            state: StageState::Delivered,
            quiet_from: None,
            answered: 0,
            end: Box::default(),
        }),
        end(EndOf::Submission {
            submit: 1,
            verdict: Verdict::Landed {
                commit: Revision::new("c9"),
                place_removed: false,
                branch_removed: false,
            },
            earlier: false,
        }),
        end(EndOf::Over {
            over: Over::Dropped,
            words: None,
            head: None,
        }),
    ];
    let place = state.place.clone();
    let none = Owing::default();
    let both = vec!["east/planner".to_string(), "boomdrive".to_string()];
    assert_eq!(
        state
            .ends
            .iter()
            .map(|end| end.pending(&place, &none))
            .collect::<Vec<_>>(),
        vec![both.clone(), both.clone(), vec!["boomdrive".to_string()]]
    );
    assert_eq!(
        state.ends.iter().map(EndHeld::noticed).collect::<Vec<_>>(),
        vec![true, true, false]
    );
    assert!(!state.ends[2].pending_to(&place, &none, "east/planner"));
    assert_eq!(state.pending_for(&none), both);
    // The drop confirmed: its deliveries recorded in the store of the
    // place's drive, code's, the landing's and the drop's in that order,
    // and `boomdrive` confirming the drop's, numbered after the others.
    // Each end stands pending for each reader whose position does not
    // reach it, as weir's `pending` reads the positions
    // (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
    let mut place = place.clone();
    place.token = Some("0a1b2c3d".into());
    let keys: Vec<String> = state
        .ends
        .iter()
        .map(|end| place.delivery_key(&end.of).unwrap())
        .collect();
    let at = "2026-11-08T15:02:00Z";
    let mut records: Vec<weir_delivery::Numbered> = vec![];
    let next_number = |records: &Vec<weir_delivery::Numbered>| {
        weir_delivery::Number::new(records.len() as u64 + 1).expect("a number from 1")
    };
    for (key, end) in keys.iter().zip(&state.ends) {
        let readers = end.recipients(&place.recipients);
        let readers: Vec<&str> = readers.iter().map(String::as_str).collect();
        let weir_delivery::Recorded::Add(added) =
            weir_delivery::record(&records, key, "an end", &readers, at, 604_800).unwrap()
        else {
            panic!("{key} held")
        };
        records.push(weir_delivery::Numbered {
            number: next_number(&records),
            writer: "here".into(),
            event: added.into(),
        });
    }
    let weir_delivery::Confirmed::Add(added) =
        weir_delivery::confirm(&records, &keys[2], "boomdrive", at).unwrap()
    else {
        panic!("the drop confirmed before")
    };
    for event in added {
        records.push(weir_delivery::Numbered {
            number: next_number(&records),
            writer: "here".into(),
            event,
        });
    }
    let pending = weir_delivery::pending(&records, at).unwrap();
    let mut confirmed = Owing::default();
    for (number, (key, end)) in keys.iter().zip(&state.ends).enumerate() {
        let owed = pending
            .readers
            .iter()
            .filter(|reader| {
                reader
                    .deliveries
                    .iter()
                    .any(|owed| owed.delivery.key().as_str() == key)
            })
            .map(|reader| OwedTo {
                noticed_at: None,
                recipient: reader.reader.to_string(),
                expired: false,
                known: reader.known,
            })
            .collect();
        confirmed.deliveries.insert(
            key.clone(),
            EndDelivery {
                key: key.clone(),
                drive: "local".into(),
                number: number as u64 + 1,
                readers: end.recipients(&place.recipients),
                owed,
                ..EndDelivery::default()
            },
        );
    }
    assert_eq!(
        confirmed.deliveries[&keys[2]].number, 3,
        "the drop's number"
    );
    assert!(state.ends[2].pending(&place, &confirmed).is_empty());
    for end in &state.ends {
        assert!(!end.pending_to(&place, &confirmed, "boomdrive"));
    }
    assert_eq!(
        state.ends[0].pending(&place, &confirmed),
        vec!["east/planner".to_string()]
    );
    assert_eq!(
        state.ends[1].pending(&place, &confirmed),
        vec!["east/planner".to_string()]
    );
    let mut recorded = state.clone();
    recorded.place = place.clone();
    assert_eq!(
        recorded.pending_for(&confirmed),
        vec!["east/planner".to_string()]
    );
    // A drop of a place whose recipients are all roles' addresses stands
    // pending for no one.
    let mut roles_alone = state.place.clone();
    roles_alone.recipients = vec!["east/planner".to_string()];
    assert!(state.ends[2].pending(&roles_alone, &none).is_empty());
}

#[test]
fn a_stop_shorts_end_goes_to_the_role_it_named_alone() {
    // A stop-short that named a role stands pending for its address
    // alone, never for the place's recipients.
    let mut end = ends().remove(0);
    if let EndOf::Stage { end, .. } = &mut end.of {
        end.addressee = Some("west/ops".into());
    }
    let recipients = vec!["operator".to_string(), "ops".to_string()];
    let mut place = held().place;
    place.recipients = recipients.clone();
    assert_eq!(end.recipients(&recipients), vec!["west/ops".to_string()]);
    assert!(end.pending_to(&place, &Owing::default(), "west/ops"));
    assert!(!end.pending_to(&place, &Owing::default(), "operator"));
}

#[test]
fn a_stalls_answerer_beside_the_places_recipients() {
    // A stall's recipients are the place's, then the role its stop-short
    // named, of whichever stream, then the answerer, each named once; and
    // a stall that names neither writes neither.
    let stall = ends().pop().expect("the stall");
    let recipients = vec!["operator".to_string()];
    assert_eq!(
        stall.recipients(&recipients),
        vec![
            "operator".to_string(),
            "west/ops".to_string(),
            "east/operator".to_string()
        ]
    );
    assert_eq!(
        stall.recipients(&["east/operator".to_string(), "west/ops".to_string()]),
        vec!["east/operator".to_string(), "west/ops".to_string()]
    );
    let mut alone = held().place;
    alone.recipients = vec![];
    assert_eq!(
        stall.pending(&alone, &Owing::default()),
        vec!["west/ops".to_string(), "east/operator".to_string()]
    );
    let unnamed = EndOf::Stall {
        since: 190,
        waiting: "a retry of code".into(),
        answerer: None,
        stop_short: None,
        answerer_read: false,
    };
    assert_eq!(
        serde_json::to_value(&unnamed).expect("a stall as JSON"),
        serde_json::json!({"of": "stall", "since": 190, "waiting": "a retry of code"})
    );
    round_trips(unnamed);
    assert_eq!(
        held().pending_for(&Owing::default()),
        vec![
            "operator".to_string(),
            "role:planner".to_string(),
            "west/ops".to_string(),
            "east/operator".to_string()
        ],
        "the stall's addressee and answerer among the recipients pending"
    );
}

#[test]
fn the_hosts_own_documents_and_their_keys() {
    for key in [
        HostKey::Account {
            pool: "work".into(),
            account: "work-1".into(),
        },
        HostKey::Kept {
            repository: "/r".into(),
            branch: "fix/one".into(),
        },
    ] {
        round_trips(key);
    }
    // A kept branch's record reads back as written
    // (one-live-place-for-each-repository-kind-and-name).
    round_trips(HostVersioned {
        version: 2,
        document: HostDocument::Kept(KeptBranch {
            kind: "fix".into(),
            name: "one".into(),
            head: Revision::new("5598233e9f0c2b3a5598233e9f0c2b3a5598233e"),
            kept_at: 47_400,
        }),
    });
    assert_eq!(
        HostKey::Kept {
            repository: "/r".into(),
            branch: "fix/one".into()
        }
        .to_string(),
        "the kept branch `fix/one` of `/r`"
    );
    round_trips(HostVersioned {
        version: 3,
        document: HostDocument::Account(AccountDocument {
            spent: Some(AccountSpent {
                until: 54_000,
                words: Some("You've hit your session limit".into()),
                recorded_at: 47_400,
                unread: false,
                again: false,
                window: None,
            }),
            reading: None,
        }),
    });
    let unread = AccountSpent {
        until: 51_000,
        words: Some("You've hit your weekly limit \u{b7} resets soon (UTC)".into()),
        recorded_at: 47_400,
        unread: true,
        again: false,
        window: None,
    };
    round_trips(unread.clone());
    // A pause whose reset flume read says none of what the others say.
    let plain = AccountSpent {
        until: 54_000,
        words: Some("You've hit your session limit".into()),
        recorded_at: 47_400,
        unread: false,
        again: false,
        window: None,
    };
    round_trips(plain.clone());
    let json = serde_json::to_value(&plain).expect("json");
    assert!(json.get("unread").is_none());
    assert!(json.get("again").is_none());
    assert_eq!(serde_json::to_value(&unread).expect("json")["unread"], true);
    // A pause an agent marked again while an earlier pause stood, which
    // no reading ends before its time.
    let again = AccountSpent {
        unread: false,
        again: true,
        ..unread.clone()
    };
    round_trips(again.clone());
    assert_eq!(serde_json::to_value(&again).expect("json")["again"], true);
    // A pause held to the reset of its reading's window, its words naming
    // none (a-held-seat-takes-no-start-before-the-reset-its-reading-names).
    let window = AccountSpent {
        unread: false,
        window: Some("7-day".into()),
        ..unread.clone()
    };
    round_trips(window.clone());
    assert_eq!(
        serde_json::to_value(&window).expect("json")["window"],
        "7-day"
    );
    assert!(json.get("window").is_none());
    assert_eq!(
        HostKey::Account {
            pool: "work".into(),
            account: "work-1".into()
        }
        .to_string(),
        "account work/work-1"
    );
}

#[test]
fn the_hosts_watch() {
    // The host's watch, its key and its document read back as written,
    // the command running its settle and when that settle ended among it.
    round_trips(HostKey::Watch);
    assert_eq!(
        serde_json::to_value(HostKey::Watch).unwrap(),
        serde_json::json!({"of": "watch"})
    );
    let running = Watched {
        began: 47_400,
        bound: 120,
        by: Some("command-1".into()),
        ended: None,
        own: false,
    };
    let ended = Watched {
        ended: Some(47_460),
        ..running.clone()
    };
    let own = Watched {
        own: true,
        ..ended.clone()
    };
    for watched in [&running, &ended, &own] {
        round_trips(watched.clone());
        round_trips(HostVersioned {
            version: 2,
            document: HostDocument::Watch(watched.clone()),
        });
    }
    let lives = |by: &str| by == "command-1";
    let died = |_: &str| false;
    // A watch whose settle runs, its command living, is kept at any time
    // after it began, and lapses at no time; once that command dies with
    // no end, it lapses twice its bound after it began.
    assert!(running.kept(47_400 + 240, lives));
    assert!(running.kept(47_400 + 86_400, lives));
    assert_eq!(running.lapses(lives), None);
    assert!(running.kept(47_400 + 239, died));
    assert!(!running.kept(47_400 + 240, died));
    assert_eq!(running.lapses(died), Some(47_640));
    // A watch whose settle ended is kept until twice its bound after the
    // end, whether or not its command lives.
    for alive in [lives, died] {
        assert!(ended.kept(47_460 + 239, alive));
        assert!(!ended.kept(47_460 + 240, alive));
        assert_eq!(ended.lapses(alive), Some(47_700));
    }
    let written = serde_json::to_value(&ended).unwrap();
    assert_eq!(written["by"], "command-1");
    assert_eq!(written["ended"], 47_460);
    // A watch that names no command and no end is kept until twice its
    // bound after it began, and writes neither.
    let unnamed = Watched {
        by: None,
        ended: None,
        ..running
    };
    assert!(unnamed.kept(47_400 + 239, lives));
    assert!(!unnamed.kept(47_400 + 240, lives));
    assert_eq!(unnamed.lapses(lives), Some(47_640));
    assert_eq!(
        serde_json::to_value(&unnamed).unwrap(),
        serde_json::json!({"began": 47_400, "bound": 120})
    );
    round_trips(unnamed);
}

#[test]
fn what_a_write_answers() {
    round_trips(Written::Written { version: 5 });
    round_trips(Written::Moved);
}

#[test]
fn a_kind_with_its_stages() {
    round_trips(kind());
    round_trips(KindsRead::Read {
        kinds: vec![kind()],
        settings: BTreeMap::from([("change".into(), kind_settings())]),
        agents: Box::new(every_kind()),
    });
    round_trips(HostSettings {
        repository: kind_settings(),
        kind: KindSettings::default(),
        ..HostSettings::default()
    });
    round_trips(HostSettings {
        every_kind: every_kind(),
        stream: Settings {
            model: Some("opus".into()),
            ..every_kind()
        },
        every_agent: Settings {
            model: Some("sonnet".into()),
            ..Settings::default()
        },
        ..HostSettings::default()
    });
    let bare: HostSettings = serde_json::from_value(serde_json::json!({
        "repository": KindSettings::default(),
        "kind": KindSettings::default(),
    }))
    .unwrap();
    assert_eq!(bare, HostSettings::default());
    for layer in [
        Layer::Launch,
        Layer::HostRepository,
        Layer::HostKind,
        Layer::HostStream,
        Layer::Host,
        Layer::Repository,
        Layer::Kind,
        Layer::Default,
        Layer::Account,
    ] {
        round_trips(layer);
        assert_eq!(
            serde_json::to_value(layer).unwrap(),
            serde_json::Value::String(layer.name().into())
        );
    }
    round_trips(KindsRead::CouldNotRead {
        reason: "no file".into(),
    });
    for declared in [
        Declared::Launch,
        Declared::Repository,
        Declared::Flume,
        Declared::Host,
    ] {
        round_trips(declared);
    }
    assert_eq!(serde_json::to_value(Declared::Host).unwrap(), "host");
}

/// A stage's context reads back as written, in its order; an empty list
/// stays apart from none, and a stage with none writes no key for it, so a
/// kind held before reads as it did.
#[test]
fn a_stage_that_lists_its_context() {
    let asks = ContextEntry::Asks(BTreeMap::from([
        (CONTEXT_FROM.to_string(), "boom".into()),
        ("of".to_string(), "work".into()),
    ]));
    let lists = Stage {
        context: Some(vec![ContextEntry::Name("goals".into()), asks.clone()]),
        ..stage()
    };
    round_trips(lists.clone());
    assert_eq!(
        serde_json::to_value(&lists).unwrap()["context"],
        serde_json::json!(["goals", { "from": "boom", "of": "work" }])
    );
    assert_eq!(
        (asks.of(), asks.to_string()),
        ("boom", r#"boom {"of":"work"}"#.into())
    );
    let empty = Stage {
        context: Some(vec![]),
        ..stage()
    };
    round_trips(empty);
    let silent = serde_json::to_value(stage()).unwrap();
    assert_eq!(silent.get("context"), None);
}

/// A kind whose conversation hibernates, settings giving its hibernate
/// time `20m` taken whole as `keep_open` is, and a stage that says nothing
/// of it read as hibernating nothing.
#[test]
fn a_stage_that_hibernates_and_its_hibernate_time() {
    let talk = Stage {
        name: "talk".into(),
        policy: Policy::Manual,
        deliverables: vec![],
        quiet_limit: None,
        send_back_to: None,
        send_back_limit: None,
        repeats: false,
        hibernates: true,
        standing: None,
        context: None,
        ..stage()
    };
    let research = Kind {
        name: "research".into(),
        lands: false,
        stages: vec![talk.clone()],
        ..kind()
    };
    round_trips(research.clone());
    assert_eq!(
        serde_json::to_value(&talk).unwrap()["hibernates"],
        serde_json::json!(true)
    );
    let twenty = Settings {
        hibernate_after: Some("20m".into()),
        ..settings()
    };
    round_trips(twenty.clone());
    assert_eq!(
        serde_json::to_value(&twenty).unwrap()["hibernate_after"],
        "20m"
    );
    assert!(serde_json::to_value(settings())
        .unwrap()
        .get("hibernate_after")
        .is_none());
    let over = Settings {
        hibernate_after: Some("1h".into()),
        ..Settings::default()
    };
    assert_eq!(twenty.under(&over).hibernate_after.as_deref(), Some("1h"));
    assert_eq!(
        twenty
            .under(&Settings::default())
            .hibernate_after
            .as_deref(),
        Some("20m")
    );
    let mut bare = serde_json::to_value(stage()).unwrap();
    bare.as_object_mut().unwrap().remove("hibernates");
    let bare: Stage = serde_json::from_value(bare).unwrap();
    assert!(!bare.hibernates);
    assert_eq!(bare, stage());
}

#[test]
fn a_held_state_with_where_its_kind_came_from() {
    // A held state whose kind came from the host's source acme, with its
    // file, its kind's directory, its hash and the host's lock, reads back
    // as written.
    let state = held();
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    let from = &json["place"]["kind_from"];
    assert_eq!(from["identity"]["spelled"], "acme/review@2");
    assert_eq!(from["source"], "acme");
    assert_eq!(from["source_file"], "/config/flume/sources/acme.toml");
    assert_eq!(from["kind_dir"], "/data/flume/kinds/acme/review@2");
    assert_eq!(from["hash"], hash());
    assert_eq!(from["lock_file"], "/config/flume/flume.lock");
    assert!(
        from.get("declaration_file").is_none() && from.get("revision").is_none(),
        "a field that does not apply is written: {from}"
    );
}

#[test]
fn a_kinds_identity_name_package_source_and_lock() {
    // Each type the kinds seam passes for a name, a package, a source's
    // listing and a lock.
    round_trips(kind_identity());
    assert_eq!(kind_identity().to_string(), "acme/review@2");
    round_trips(KindNamed {
        source: Some("acme".into()),
        name: "review".into(),
        version: Some(2),
        spelled: "acme/review@2".into(),
    });
    let bare = KindNamed {
        source: None,
        name: "review".into(),
        version: None,
        spelled: "review".into(),
    };
    round_trips(bare.clone());
    assert_eq!(
        serde_json::to_value(&bare).unwrap(),
        serde_json::json!({"name": "review", "spelled": "review"}),
        "a part not given is not written"
    );
    let package = Packaged {
        identity: kind_identity(),
        kind: kind(),
        hash: hash(),
        dir: Some("/kinds/acme/review@2".into()),
    };
    round_trips(package.clone());
    round_trips(Packaged {
        dir: None,
        ..package.clone()
    });
    round_trips(PackageRead::Read {
        package: Box::new(package),
    });
    round_trips(PackageRead::CouldNotRead {
        reason: "kinds.review.version: makes the package acme/review@3".into(),
    });
    round_trips(SourceRead::Read {
        kinds: vec![kind_identity()],
    });
    round_trips(SourceRead::CouldNotRead {
        reason: "/data/flume/kinds/acme does not exist".into(),
    });
    let entry = LockEntry {
        kind: kind_identity(),
        hash: hash(),
    };
    round_trips(entry.clone());
    round_trips(LockRead::None);
    round_trips(LockRead::Read {
        entries: vec![entry],
    });
    round_trips(LockRead::CouldNotRead {
        reason: "kinds[0].hash: is no content hash".into(),
    });
}

#[test]
fn where_a_kind_came_from() {
    // A host's source's, the repository's at the base's revision and a
    // launch's, each with only the fields that apply.
    round_trips(kind_from());
    let repository = KindFrom {
        identity: KindIdentity {
            source: "repo".into(),
            name: "bump".into(),
            version: 2,
            spelled: "repo/bump@2".into(),
        },
        source: "repo".into(),
        source_file: None,
        kind_dir: None,
        declaration_file: Some(".config/flume.toml".into()),
        revision: Some(Revision::new("c1")),
        hash: None,
        lock_file: None,
    };
    round_trips(repository.clone());
    let launch = KindFrom {
        identity: KindIdentity {
            source: "launch".into(),
            name: "x".into(),
            version: 1,
            spelled: "launch/x@1".into(),
        },
        source: "launch".into(),
        declaration_file: Some("/tmp/kinds.toml".into()),
        revision: None,
        ..repository
    };
    round_trips(launch.clone());
    // The keys as a set: serde_json keeps a map's keys in the order they
    // came where a crate of the build turns on its `preserve_order`, as
    // LiveStore's does through `flume-events`.
    let json = serde_json::to_value(&launch).unwrap();
    assert_eq!(
        json.as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<std::collections::BTreeSet<_>>(),
        ["declaration_file", "identity", "source"].into(),
        "only the fields that apply"
    );
}

#[test]
fn a_source_the_host_declares() {
    // A source's file read, its kinds_dir, or its fault.
    round_trips(HostSource {
        file: "/config/flume/sources/acme.toml".into(),
        read: HostSourceRead::Read {
            kinds_dir: "/data/flume/kinds/acme".into(),
            roles: Some("/state/crew/flume/roles.toml".into()),
        },
    });
    let bare = HostSourceRead::Read {
        kinds_dir: "/data/flume/kinds/acme".into(),
        roles: None,
    };
    round_trips(bare.clone());
    assert_eq!(
        serde_json::to_value(&bare).unwrap(),
        serde_json::json!({"read": {"kinds_dir": "/data/flume/kinds/acme"}}),
        "no roles where the source names none"
    );
    round_trips(HostSource {
        file: "/config/flume/sources/bad.toml".into(),
        read: HostSourceRead::CouldNotRead {
            reason: "it gives no kinds_dir".into(),
        },
    });
}

/// A kinds profile that keeps every default of the kinds seam.
struct BareKinds;

impl Kinds for BareKinds {
    fn read_kinds(&self, _repository: &str, _revision: &Revision) -> KindsRead {
        KindsRead::CouldNotRead {
            reason: "bare".into(),
        }
    }

    fn read_declaration(&self, _declaration: &str) -> KindsRead {
        KindsRead::CouldNotRead {
            reason: "bare".into(),
        }
    }

    fn flumes_own(&self) -> Vec<Packaged> {
        vec![]
    }

    fn read_binding(&self, _repository: &str) -> BindingRead {
        BindingRead::Read {
            binding: Binding::default(),
        }
    }
}

#[test]
fn the_bare_kinds_reads_no_statechart() {
    // A kinds profile that keeps the seam's default reads no statechart
    // kind, and refuses it naming the kind.
    let Some(statechart) = statechart_kind().statechart else {
        panic!("the statechart kind has no statechart");
    };
    let words = BareKinds
        .read_statechart(&statechart, "[kinds.stage]")
        .expect_err("a bare profile read a statechart kind");
    assert!(words.contains("Persona test"), "{words}");
}

#[test]
fn a_kinds_profile_that_reads_no_name_source_package_or_lock() {
    // A profile that keeps the seam's defaults answers that it reads none
    // of them and writes no lock, naming what it was asked when it was
    // given a name.
    let words = BareKinds
        .read_named("acme/review@2")
        .expect_err("a bare profile read a name");
    assert!(words.contains("`acme/review@2`"), "{words}");
    assert!(matches!(
        BareKinds.read_source("acme", "/kinds/acme"),
        SourceRead::CouldNotRead { .. }
    ));
    match BareKinds.read_package("acme", "/kinds/acme", "review", 2) {
        PackageRead::CouldNotRead { reason } => assert!(reason.contains("review@2"), "{reason}"),
        read => panic!("a bare profile read a package: {read:?}"),
    }
    assert!(matches!(
        BareKinds.read_lock_at("/r", &Revision::new("c1")),
        LockRead::CouldNotRead { .. }
    ));
    assert!(matches!(
        BareKinds.read_lock_file("/config/flume/flume.lock"),
        LockRead::CouldNotRead { .. }
    ));
    assert!(BareKinds
        .write_lock("/config/flume/flume.lock", &[])
        .is_err());
    let words = BareKinds
        .identity_of("repo", "bump", 2)
        .expect_err("a bare profile spelled an identity");
    assert!(words.contains("bump@2"), "{words}");
    assert_eq!(BareKinds.declaration_path(), None);
    assert_eq!(BareKinds.lock_path(), None);
}

#[test]
fn a_stage_with_two_agents_keeps_both() {
    let json = serde_json::to_string(&stage()).unwrap();
    let back: Stage = serde_json::from_str(&json).unwrap();
    assert_eq!(back.agents.len(), 2);
    assert_eq!(back.deliverables.len(), 2);
}

#[test]
fn a_binding() {
    round_trips(BindingRead::Read {
        binding: held().place.binding,
    });
    round_trips(Answered::Printed {
        text: "a rule\n".into(),
    });
    round_trips(Answered::Not {
        why: "it exited 2".into(),
    });
    round_trips(BindingRead::CouldNotRead {
        reason: "fetch failed".into(),
    });
    let source = |gives, plugin| ContextSource {
        gives,
        plugin,
        set_in: Some(".config/flume.toml".into()),
    };
    let run = vec!["rules".into(), "print-all".into()];
    let goals = ContextGives::File {
        path: "GOALS.md".into(),
        text: "Each page is quick.\n".into(),
    };
    round_trips(ContextRead::Read {
        sources: BTreeMap::from([
            (
                "boom".to_string(),
                source(ContextGives::Command { run }, Some("boom".into())),
            ),
            ("goals".to_string(), source(goals, None)),
        ]),
    });
    round_trips(ContextRead::CouldNotRead {
        reason: "no such repository".into(),
    });
}

#[test]
fn a_binding_held_and_a_base_landed_on() {
    for from in [HeldFrom::Origin, HeldFrom::Local] {
        round_trips(BindingHeld::Read {
            branch: "main".into(),
            revision: Revision::new("abc123"),
            from,
            declaration: Some(".config/flume.toml".into()),
            binding: held().place.binding,
        });
    }
    round_trips(BindingHeld::Read {
        branch: "main".into(),
        revision: Revision::new("abc123"),
        from: HeldFrom::Local,
        declaration: None,
        binding: Binding::default(),
    });
    round_trips(BindingHeld::CouldNotRead {
        reason: "no default branch".into(),
    });
    round_trips(LandsOn::Lands);
    round_trips(LandsOn::Not {
        reason: "no policy".into(),
    });
    round_trips(LandsOn::CouldNotRead {
        reason: "unread".into(),
    });
}

#[test]
fn the_bare_kinds_reads_no_binding_held() {
    assert!(matches!(
        BareKinds.read_binding_held("/r"),
        BindingHeld::CouldNotRead { .. }
    ));
}

#[test]
fn the_deliverable_forms() {
    for deliverable in [
        Deliverable::Commits,
        Deliverable::ChangeWritten,
        Deliverable::Claims,
        Deliverable::TasksTicked,
        Deliverable::ChangeArchived,
        Deliverable::Report {
            path: "{{state}}/conclusion.md".into(),
        },
        Deliverable::CommittedReport {
            path: "notes/report.md".into(),
        },
        Deliverable::Unreadable {
            spelled: "passes".into(),
        },
    ] {
        round_trips(deliverable);
    }
}

#[test]
fn a_prompt_and_its_parts() {
    round_trips(prompt());
    for part in PromptPart::ALL {
        round_trips(part);
        assert_eq!(PromptPart::named(part.name()), Some(part));
    }
}

#[test]
fn an_identity_a_secret_and_a_stop_short() {
    round_trips(identity());
    assert_eq!(identity().to_string(), "flume:/r:bump--one:code:2");
    round_trips(Secret("s".into()));
    for kind in [StopKind::NeedsAnswer, StopKind::FoundWork] {
        round_trips(kind);
        round_trips(StopShort {
            identity: identity().to_string(),
            secret: Secret("s".into()),
            words: "which of two designs?".into(),
            kind,
        });
    }
    round_trips(StageEnd {
        head: None,
        report: None,
        words: Some("the tests fail on main".into()),
        needs: Some(StopKind::FoundWork),
        ..StageEnd::default()
    });
    // A stop-short naming a role keeps its address whole; one that names
    // none writes none.
    round_trips(StageEnd {
        words: Some("which queue is deployed?".into()),
        needs: Some(StopKind::NeedsAnswer),
        addressee: Some("west/ops".into()),
        ..StageEnd::default()
    });
    assert!(!serde_json::to_string(&StageEnd::default())
        .unwrap()
        .contains("addressee"));
    round_trips(StageEnd {
        head: Some(Revision::new("c4")),
        last_words: Some("Usage limit reached".into()),
        commits: vec![Revision::new("c4"), Revision::new("c3")],
        screen: Some("Do you trust the files in this folder?".into()),
        ..StageEnd::default()
    });
    let bare: StageEnd =
        serde_json::from_str(r#"{"head":"c3","report":null,"words":null,"commits":[],"made":[]}"#)
            .unwrap();
    assert_eq!(bare.addressee, None);
    assert_eq!(bare.commits, Vec::<Revision>::new());
    assert_eq!(bare.screen, None);
}

/// A resume's identity reads back: the second resume of talk's first
/// start, as JSON and as flume spells it. An identity's JSON that names no
/// resume reads as a start's.
#[test]
fn an_identity_names_its_resume() {
    let resumed = Identity {
        repository: "/r".into(),
        place: "research--one".into(),
        stage: "talk".into(),
        start: 1,
        resume: 2,
    };
    round_trips(resumed.clone());
    assert_eq!(resumed.to_string(), "flume:/r:research--one:talk:1.2");
    assert!(resumed.to_string().ends_with(":talk:1.2"));
    let json = serde_json::to_value(&resumed).unwrap();
    assert_eq!(json["resume"], 2);
    let start = Identity {
        resume: 0,
        ..resumed
    };
    assert!(serde_json::to_value(&start)
        .unwrap()
        .get("resume")
        .is_none());
    assert_eq!(start.to_string(), "flume:/r:research--one:talk:1");
    let first: Identity =
        serde_json::from_str(r#"{"repository":"/r","place":"bump--one","stage":"code","start":2}"#)
            .unwrap();
    assert_eq!(first, identity());
    assert_eq!(first.resume, 0);
    assert_eq!(first.to_string(), "flume:/r:bump--one:code:2");
}

#[test]
fn what_a_stage_made() {
    let made = made();
    assert_eq!(
        made.iter().map(Made::name).collect::<Vec<_>>(),
        vec![Some("spike"), Some("preview"), None]
    );
    for line in &made {
        round_trips(line.clone());
    }
    round_trips(StageEnd {
        head: Some(Revision::new("c3")),
        made: made.clone(),
        ..StageEnd::default()
    });
    let Made::Thing(spike) = &made[0] else {
        panic!("the spike read as text");
    };
    assert_eq!(
        spike["address"], "https://forge.example/o/r/tree/spike/x?ref=a%2Fb",
        "the address as written"
    );
    assert_eq!(
        Made::read(r#"{"what":"spike"}"#),
        Made::Text(r#"{"what":"spike"}"#.into()),
        "a line naming nothing"
    );
    assert_eq!(
        Made::read(r#"["spike"]"#),
        Made::Text(r#"["spike"]"#.into()),
        "a line that is no object"
    );
    let stage: Stage = {
        let mut json = serde_json::to_value(stage()).unwrap();
        json.as_object_mut().unwrap().remove("makes");
        serde_json::from_value(json).unwrap()
    };
    assert!(stage.makes.is_empty(), "a stage declaring nothing");
}

#[test]
fn a_stage_that_does_not_say_it_repeats() {
    let mut json = serde_json::to_value(kind()).unwrap();
    json["stages"][0].as_object_mut().unwrap().remove("repeats");
    let silent: Kind = serde_json::from_value(json).unwrap();
    assert!(!silent.stages[0].repeats, "a silent stage repeats not");
    assert_eq!(
        Kind {
            stages: vec![Stage {
                repeats: true,
                ..silent.stages[0].clone()
            }],
            ..silent.clone()
        },
        kind(),
        "every other field as given"
    );
}

/// Who ends a stage: a talk is manual with no deliverable, a stage that
/// delivers claims has its round for the person's word, and a manual stage
/// with any other deliverable has the place wait for its caller's
/// (a-stages-end-takes-the-policy-auto-or-manual).
#[test]
fn who_ends_a_stage() {
    let ends = |policy, deliverables: &[Deliverable]| {
        let stage = Stage {
            policy,
            deliverables: deliverables.to_vec(),
            ..stage()
        };
        round_trips(stage.clone());
        (stage.talk(), stage.proposes(), stage.waits_for_word())
    };
    let commits = &[Deliverable::Commits][..];
    let claims = &[Deliverable::Claims][..];
    assert_eq!(ends(Policy::Auto, commits), (false, false, false));
    assert_eq!(ends(Policy::Manual, commits), (false, false, true));
    assert_eq!(ends(Policy::Manual, claims), (false, true, false));
    assert_eq!(ends(Policy::Auto, claims), (false, true, false));
    assert_eq!(ends(Policy::Manual, &[]), (true, false, false));
}

#[test]
fn a_start_with_no_group_writes_none() {
    let ungrouped = StartHeld {
        group: None,
        ..held().stages[0].start.clone().unwrap()
    };
    let none = serde_json::to_value(&ungrouped).unwrap();
    assert!(
        none.get("group").is_none(),
        "a start with no group writes none"
    );
    round_trips(ungrouped);
    // The group above every heading.
    round_trips(GroupHeld::default());
    round_trips(held().stages[0].start.clone().unwrap().group.unwrap());
}

#[test]
fn a_stage_and_its_end_with_no_count_and_no_group_write_none() {
    let bare = StageHeld {
        made_from: None,
        end: Some(StageEnd::default()),
        ..held().stages[0].clone()
    };
    let none = serde_json::to_value(&bare).unwrap();
    assert!(none.get("made_from").is_none(), "no count written");
    assert!(none["end"].get("group").is_none(), "no group written");
    round_trips(bare);
}

/// A stage that keeps the wait for room that flume's store holds open for
/// it writes and reads it back; one with none writes none
/// (a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it).
#[test]
fn a_stages_recorded_wait_round_trips() {
    let json = serde_json::to_value(held().stages[0].clone()).unwrap();
    assert_eq!(json["wait_recorded"], serde_json::json!(2));
    let unrecorded = StageHeld {
        wait_recorded: None,
        ..held().stages[0].clone()
    };
    let none = serde_json::to_value(&unrecorded).unwrap();
    assert!(none.get("wait_recorded").is_none(), "no wait written");
    let recorded = StageHeld {
        wait_recorded: Some(1_765_184_160),
        ..unrecorded
    };
    round_trips(recorded.clone());
    assert_eq!(
        serde_json::to_value(&recorded).unwrap()["wait_recorded"],
        serde_json::json!(1_765_184_160)
    );
}

/// stage-runs' round trips: the words a stage was sent back with, and what a retry gave it that no agent has read
/// (a-retry-runs-the-stage-it-names-afresh-with-its-words).
#[test]
fn a_stages_kept_words_round_trip() {
    let whole = held().stages[0].clone();
    assert!(whole.sent_back.is_some() && whole.untaken.is_some());
    round_trips(whole.clone());
    let question = Untaken {
        question: Some("which design?".into()),
        words: None,
    };
    assert_eq!(
        serde_json::to_value(&question).unwrap(),
        serde_json::json!({ "question": "which design?" }),
        "a question alone"
    );
    let bare = StageHeld {
        sent_back: None,
        untaken: None,
        ..whole
    };
    let none = serde_json::to_value(&bare).unwrap();
    for field in ["sent_back", "untaken"] {
        assert!(none.get(field).is_none(), "{field} written with none");
    }
    round_trips(bare);
}

#[test]
fn a_submission_and_its_outcomes() {
    for state in [
        SubmissionState::Waiting,
        SubmissionState::UnderTest,
        SubmissionState::Landed {
            commit: Revision::new("c9"),
        },
        SubmissionState::Failed { words: "x".into() },
        SubmissionState::Conflict {
            files: vec!["src/lib.rs".into()],
            base: None,
            words: "conflicts".into(),
            with: vec![],
        },
        SubmissionState::Conflict {
            files: vec!["src/lib.rs".into()],
            base: Some(Revision::new("c8")),
            words: "conflicts".into(),
            with: vec![],
        },
        SubmissionState::Withdrawn,
    ] {
        for request in [None, Some("56".to_string())] {
            round_trips(SubmissionRead::Found {
                submission: Submission {
                    id: "7".into(),
                    branch: "fix/one".into(),
                    target: "main".into(),
                    state: state.clone(),
                    request,
                    head: None,
                    priority: None,
                    branch_hold: None,
                },
            });
        }
    }
    round_trips(SubmissionRead::None);
    round_trips(SubmissionRead::CouldNotRead {
        reason: "down".into(),
    });
    round_trips(ReadAcross::from(SubmissionRead::None));
    round_trips(ReadAcross {
        read: SubmissionRead::None,
        passed_over: vec![PassedOver {
            branch: "bolt/x".into(),
            words: "bolt/x's policy cannot be read".into(),
        }],
    });
    for verdict in [
        Verdict::Landed {
            commit: Revision::new("c9"),
            place_removed: true,
            branch_removed: false,
        },
        Verdict::Failed { words: "x".into() },
        Verdict::Conflict {
            files: vec!["src/lib.rs".into()],
            words: "conflicts".into(),
        },
        Verdict::Withdrawn,
        Verdict::Refused {
            reason: "conflict".into(),
        },
    ] {
        round_trips(verdict);
    }
}

/// seam-contracts' "With a hold and without".
#[test]
fn a_submissions_branch_hold_round_trips() {
    let held = Submission {
        state: SubmissionState::Waiting,
        branch_hold: Some(a_branch_hold()),
        ..a_submission()
    };
    round_trips(held.clone());
    round_trips(a_submission());
    assert_eq!(
        serde_json::to_value(&held).unwrap()["branch_hold"],
        serde_json::json!({
            "check": "root:format",
            "file": "src/lib.rs",
            "since": 1793288141
        })
    );
    let written = serde_json::to_value(a_submission()).unwrap();
    assert!(written.get("branch_hold").is_none(), "{written}");
    let unheld: Submission = serde_json::from_value(serde_json::json!({
        "id": "7", "branch": "fix/one", "target": "main", "state": "under_test"
    }))
    .unwrap();
    assert_eq!(unheld, a_submission(), "one with no hold");
}

fn a_branch_hold() -> BranchHold {
    BranchHold {
        check: "root:format".into(),
        file: "src/lib.rs".into(),
        since: 1793288141,
    }
}

#[test]
fn a_held_submission_and_its_outcome() {
    // A submission whose landing the forge refused, its outcome, the
    // place's wait on it and a held state waiting on it read back
    // unchanged; the held submission is not one a round moves, and a place
    // whose landing nothing refused writes nothing of it.
    let state = SubmissionState::Held {
        words: "push declined: the push holds what looks like a secret".into(),
    };
    assert!(!state.open(), "a round moves no held landing");
    round_trips(state.clone());
    round_trips(SubmissionRead::Found {
        submission: Submission {
            state,
            ..a_submission()
        },
    });
    round_trips(SubmissionOutcome::Held {
        words: "#7 on main: the forge refused its landing".into(),
    });
    round_trips(Inbox::Outcomes {
        outcomes: vec![Owed {
            submission: "7".into(),
            outcome: SubmissionOutcome::Held {
                words: "#7 on main: the forge refused its landing".into(),
            },
            key: Some("7:refused".into()),
        }],
        passed_over: vec![],
    });
    round_trips(Waits::ForgeRefused);
    assert_eq!(
        serde_json::to_value(Waits::ForgeRefused).unwrap(),
        serde_json::json!("forge_refused")
    );
    let mut waiting = held();
    waiting.submission.verdict = None;
    waiting.submission.waiting =
        Some("the forge refused the submission's landing: push declined".into());
    waiting.submission.landing_refused = true;
    waiting.waiting = Some(Waiting {
        on: WaitingOn {
            act: Act::Retry,
            stage: Some("code".into()),
            why: Waits::ForgeRefused,
            since: Some(150),
            words: Some("the forge refused the submission's landing: push declined".into()),
            open_until: None,
            closed: None,
            cut_off_by: None,
        },
        stalled: false,
    });
    round_trips(waiting.clone());
    let json = serde_json::to_value(&waiting).unwrap();
    assert_eq!(
        json["submission"]["landing_refused"],
        serde_json::json!(true)
    );
    waiting.submission.landing_refused = false;
    let written = serde_json::to_value(&waiting).unwrap();
    assert!(
        written["submission"].get("landing_refused").is_none(),
        "nothing written while false"
    );
}

fn a_submission() -> Submission {
    Submission {
        id: "7".into(),
        branch: "fix/one".into(),
        target: "main".into(),
        state: SubmissionState::UnderTest,
        request: None,
        head: None,
        priority: None,
        branch_hold: None,
    }
}

#[test]
fn submit_holds_no_wait() {
    round_trips(Submitted::Submitted {
        submission: a_submission(),
    });
    round_trips(Submitted::Requested {
        request: "56".into(),
    });
    round_trips(Submitted::Decided {
        submission: a_submission(),
        outcome: SubmissionOutcome::Conflict {
            files: vec!["src/lib.rs".into()],
            base: Revision::new("c8"),
            words: "conflict on main: src/lib.rs with #6".into(),
            with: vec![],
        },
        key: Some("7:conflict".into()),
    });
    round_trips(Submitted::Decided {
        submission: a_submission(),
        outcome: SubmissionOutcome::Failed {
            words: "check test-x failed".into(),
        },
        key: None,
    });
    round_trips(Submitted::Refused {
        reason: "no such base".into(),
    });
    round_trips(Submitted::Unanswered {
        reason: "the push got no answer".into(),
    });
}

#[test]
fn what_a_submission_sends() {
    round_trips(SubmitHead::Worktree {
        head: Revision::new("c5"),
    });
    round_trips(SubmitHead::Branch {
        branch: "train/a".into(),
        revision: Revision::new("c6"),
    });
}

#[test]
fn a_worktrees_claim_and_its_release() {
    round_trips(WorktreeClaimed::Taken);
    round_trips(WorktreeClaimed::Refused {
        reason: "no merge queue answers on /run/queue.sock".into(),
    });
    round_trips(WorktreeClaimed::NotOffered);
    round_trips(WorktreeReleased::Released);
    round_trips(WorktreeReleased::Refused {
        reason: "the claim names another socket".into(),
    });
    round_trips(WorktreeReleased::NotOffered);
}

#[test]
fn a_submitters_act() {
    let place = || PlaceId::new("/r/places/fix--one");
    round_trips(SubmitterAct::Claim { place: place() });
    round_trips(SubmitterAct::Submit {
        place: place(),
        retried: true,
    });
    round_trips(SubmitterAct::Submit {
        place: place(),
        retried: false,
    });
    round_trips(SubmitterAct::Take { place: place() });
    round_trips(SubmitterAct::Release { place: place() });
    assert_eq!(
        serde_json::to_value(SubmitterAct::Submit {
            place: place(),
            retried: true
        })
        .unwrap(),
        serde_json::json!({"act": "submit", "place": "/r/places/fix--one", "retried": true}),
        "the act by its word beside its place, as flume host's ask carries it"
    );
    assert_eq!(
        serde_json::from_value::<SubmitterAct>(
            serde_json::json!({"act": "submit", "place": "/r/places/fix--one"})
        )
        .unwrap(),
        SubmitterAct::Submit {
            place: place(),
            retried: false
        },
        "a submit that names no retry is none"
    );
}

#[test]
fn a_base_places_branch_opened_and_closed() {
    round_trips(BranchOpened::Made {
        revision: Revision::new("c1"),
    });
    round_trips(BranchOpened::Refused {
        reason: "train/a already exists".into(),
    });
    round_trips(BranchClosed::Removed);
    round_trips(BranchClosed::Kept {
        reason: "train/a holds c7 that main lacks".into(),
    });
    round_trips(BranchClosed::Gone);
}

#[test]
fn the_inbox_and_its_outcomes() {
    let outcomes = vec![
        SubmissionOutcome::Landed {
            commit: Revision::new("c9"),
        },
        SubmissionOutcome::Failed {
            words: "check test-x failed".into(),
        },
        SubmissionOutcome::Conflict {
            files: vec!["src/lib.rs".into(), "Cargo.lock".into()],
            base: Revision::new("c8"),
            words: "conflicts with main at c8".into(),
            with: vec![],
        },
    ];
    for outcome in &outcomes {
        round_trips(outcome.clone());
    }
    let outcomes: Vec<Owed> = outcomes
        .into_iter()
        .enumerate()
        .map(|(at, outcome)| Owed {
            submission: (at + 1).to_string(),
            key: (at > 0).then(|| format!("{}:failed", at + 1)),
            outcome,
        })
        .collect();
    round_trips(Inbox::Outcomes {
        outcomes: outcomes.clone(),
        passed_over: vec![],
    });
    round_trips(Inbox::Outcomes {
        outcomes,
        passed_over: vec![PassedOver {
            branch: "bolt/x".into(),
            words: "bolt/x's records cannot be read".into(),
        }],
    });
    round_trips(Inbox::Outcomes {
        outcomes: vec![],
        passed_over: vec![],
    });
    round_trips(Inbox::CouldNotRead {
        reason: "down".into(),
    });
}

#[test]
fn a_confirm() {
    round_trips(Confirmed::Confirmed);
    round_trips(Confirmed::CouldNotRead {
        reason: "down".into(),
    });
}

#[test]
fn a_step() {
    round_trips(Stepped::Stepped);
    round_trips(Stepped::MovesOnItsOwn);
    round_trips(Stepped::CouldNotRead {
        reason: "down".into(),
    });
}

#[test]
fn where_the_base_lives() {
    round_trips(BaseRevision::At {
        revision: Revision::new("c1"),
    });
    round_trips(BaseRevision::Refused {
        reason: "fetch failed".into(),
    });
    round_trips(BaseRevision::Unlanded);
    round_trips(CopiesRead::Read {
        copies: vec![
            RemoteCopy {
                remote: "origin".into(),
                began: Some("2026-12-12T10:00:00Z".into()),
                ended: Some("2026-12-12T10:00:02Z".into()),
                refused: None,
            },
            RemoteCopy {
                remote: "mirror".into(),
                began: None,
                ended: None,
                refused: Some("could not read from the remote".into()),
            },
        ],
    });
    round_trips(CopiesRead::CouldNotRead {
        reason: "the merge queue's host is down".into(),
    });
    round_trips(RepositoryRead {
        submissions: vec![ReadAcross::from(SubmissionRead::None)],
        copies: CopiesRead::Read { copies: vec![] },
        last_read: None,
    });
    let last_read = LastRead {
        at: 1_000,
        words: "the merge queue's host did not answer in 10s".into(),
    };
    round_trips(RepositoryRead {
        submissions: vec![],
        copies: CopiesRead::Read { copies: vec![] },
        last_read: Some(last_read.clone()),
    });
    round_trips(CopiesBy {
        copies: CopiesRead::Read { copies: vec![] },
        last_read: Some(last_read),
    });
    assert_eq!(
        serde_json::to_value(CopiesBy {
            copies: CopiesRead::Read { copies: vec![] },
            last_read: None,
        })
        .expect("copies are written"),
        serde_json::json!({ "copies": { "read": { "copies": [] } } }),
        "a read made in time has no last read"
    );
    for branch in [
        OriginBranch::At {
            revision: Revision::new("c2"),
        },
        OriginBranch::NoOrigin,
        OriginBranch::Lacks,
        OriginBranch::Refused {
            reason: "origin is out of reach".into(),
        },
    ] {
        round_trips(branch);
    }
    for lives in [
        BaseLives::Remote {
            remote: "origin".into(),
        },
        BaseLives::Local,
        BaseLives::Unlanded,
        BaseLives::Refused {
            reason: "the policy could not be read".into(),
        },
    ] {
        round_trips(lives);
    }
    for head in [
        RemoteHead::At {
            revision: Revision::new("c3"),
        },
        RemoteHead::NoRemote,
        RemoteHead::Lacks,
        RemoteHead::Refused {
            reason: "could not read from remote, as fetched at 2026-12-12T10:00:00Z".into(),
        },
    ] {
        round_trips(head);
    }
    for act in [
        HeadFor::Launch,
        HeadFor::Move,
        HeadFor::Submit,
        HeadFor::Take,
    ] {
        round_trips(act);
        assert_eq!(
            serde_json::to_value(act).expect("written"),
            serde_json::json!(act.word())
        );
    }
    for from in [
        BaseFrom::MergeQueue,
        BaseFrom::Origin,
        BaseFrom::NoOrigin,
        BaseFrom::OriginLacks,
    ] {
        round_trips(from);
    }
}

#[test]
fn agent_and_stage_states() {
    for state in [
        AgentState::Working,
        AgentState::Waiting,
        AgentState::Asking,
        AgentState::Stopped,
        AgentState::Unknown,
    ] {
        round_trips(state);
    }
    for state in [
        StageState::NotReached,
        StageState::WaitingOnCaller,
        StageState::WaitingOnReadiness,
        StageState::WaitingForRoom,
        StageState::Refused,
        StageState::Starting,
        StageState::Started,
        StageState::Begun,
        StageState::NeverBegun,
        StageState::Stuck,
        StageState::Lost,
        StageState::Stopped,
        StageState::Delivered,
        StageState::Repeating,
        StageState::EndedShort,
        StageState::Finished,
    ] {
        round_trips(state);
    }
}

#[test]
fn the_place_seams_answers() {
    round_trips(held().place.place_ref());
    for made in [
        MakeOutcome::Made,
        MakeOutcome::BranchExists,
        MakeOutcome::LocationExists,
        MakeOutcome::Refused {
            reason: "disk full".into(),
        },
    ] {
        round_trips(made);
    }
    for taken in [
        TakenUp::Made,
        TakenUp::NotAt {
            head: Some(Revision::new("c3")),
        },
        TakenUp::NotAt { head: None },
        TakenUp::LocationExists,
        TakenUp::Refused {
            reason: "disk full".into(),
        },
    ] {
        round_trips(taken);
    }
    round_trips(readiness());
    round_trips(PlaceRead::Live {
        branch: "bump/one".into(),
        head: Revision::new("c2"),
        holds: holds(),
    });
    round_trips(PlaceRead::Gone);
    round_trips(PlaceRead::CouldNotRead {
        reason: "no git".into(),
    });
    round_trips(Removed::Removed);
    round_trips(Removed::Refused {
        step: "pre-remove".into(),
        words: "busy".into(),
    });
    round_trips(BranchRemoved::Removed);
    round_trips(BranchRemoved::Gone);
    round_trips(BranchRemoved::Kept {
        commits: vec![Revision::new("c4")],
    });
    round_trips(BranchRemoved::Refused {
        reason: "train/a has submission #4 open".into(),
    });
}

fn change_facts() -> ChangeFacts {
    ChangeFacts {
        exists: true,
        planning_complete: true,
        tasks: vec![
            Task {
                text: "0.1 above every heading".into(),
                ticked: true,
                group: Some(0),
            },
            Task {
                text: "1.1 do it".into(),
                ticked: true,
                group: Some(1),
            },
            Task {
                text: "2.1 then this".into(),
                ticked: false,
                group: Some(2),
            },
        ],
        archived: false,
        groups: vec![
            TaskGroup::default(),
            TaskGroup {
                number: Some("1".into()),
                title: Some("Parser".into()),
            },
            TaskGroup {
                number: Some("2".into()),
                title: Some("Tests".into()),
            },
        ],
    }
}

#[test]
fn the_change_seams_answers() {
    round_trips(ChangeRead::Read {
        facts: change_facts(),
    });
    round_trips(ChangeRead::CouldNotRead {
        reason: "bad schema".into(),
    });
}

#[test]
fn a_change_whose_tasks_stand_in_no_group() {
    let mut json = serde_json::to_value(change_facts()).unwrap();
    json.as_object_mut().unwrap().remove("groups");
    for task in json["tasks"].as_array_mut().unwrap() {
        task.as_object_mut().unwrap().remove("group");
    }
    let ungrouped: ChangeFacts = serde_json::from_value(json).unwrap();
    assert!(ungrouped.groups.is_empty(), "no groups");
    assert!(
        ungrouped.tasks.iter().all(|task| task.group.is_none()),
        "every task in no group"
    );
    assert_eq!(ungrouped.first_unticked_group(), None, "no group to take");
    assert_eq!(ungrouped.ticked(), 2, "the tasks as held");
}

#[test]
fn the_first_unticked_group_and_a_groups_tasks() {
    let mut facts = change_facts();
    assert_eq!(facts.first_unticked_group(), Some(2));
    assert_eq!(
        facts
            .tasks_of(1)
            .map(|task| task.text.as_str())
            .collect::<Vec<_>>(),
        vec!["1.1 do it"]
    );
    assert_eq!(facts.tasks_of(3).count(), 0, "a group the change lacks");
    facts.tasks[0].ticked = false;
    assert_eq!(facts.first_unticked_group(), Some(0), "the group above");
    facts.tasks.iter_mut().for_each(|task| task.ticked = true);
    assert_eq!(facts.first_unticked_group(), None, "every task ticked");
    facts.tasks.push(Task {
        text: "9.9 in no group".into(),
        ticked: false,
        group: None,
    });
    assert_eq!(facts.first_unticked_group(), None, "a task in no group");
}

#[test]
fn the_agent_seams_answers() {
    round_trips(AgentCommand {
        program: "agent".into(),
        args: vec!["--model".into(), "large".into()],
        env: BTreeMap::from([("ID".into(), identity().to_string())]),
        prompt_args: vec!["do it".into()],
        folder_trust: Some(FolderTrust {
            forms: vec![TrustForm {
                title: "Trust this repository?".into(),
                choice: "Yes, I trust this repository".into(),
                opened: "Opened from".into(),
                wrapped: "|".into(),
            }],
            folders: vec!["/repository".into(), "/places/fix--one".into()],
            focus: ">".into(),
            next: "down".into(),
            confirm: "enter".into(),
        }),
        kind: Some("agent".into()),
        files: BTreeMap::from([(
            "/state/fix--one/agent/own.json".into(),
            r#"{"line":"a"}"#.into(),
        )]),
        session: SessionFiles {
            files: BTreeMap::from([("/state/fix--one/agent/servers.json".into(), "{}".into())]),
            links: BTreeMap::from([("/state/fix--one/agent/hooks".into(), "/opt/hooks".into())]),
        },
        unwritten: Some(Unwritten {
            names: ["KEY".to_string()].into(),
            giver: vec!["flume".into(), "ack".into()],
        }),
        launcher: vec![],
        hold: vec![],
    });
    let bare: AgentCommand =
        serde_json::from_str(r#"{"program":"agent","args":[],"env":{},"prompt_args":[]}"#).unwrap();
    assert_eq!(bare.kind, None, "a command that names no kind");
    assert!(bare.files.is_empty(), "a command that lists no files");
    round_trips(Reserved {
        key: "permissions.default".into(),
        owner: "flume's mode".into(),
    });
    for reading in [Reading::Yes, Reading::No, Reading::Unknown] {
        round_trips(reading);
    }
    round_trips(Received::Received {
        record: "r1".into(),
    });
    round_trips(Received::NotReceived {
        record: "r1".into(),
    });
    round_trips(Received::Unknown);
    round_trips(Spent::Yes {
        until: Some(1_800_000_000),
        words: "You've hit your session limit · resets 3pm (UTC)".into(),
    });
    round_trips(Spent::Yes {
        until: None,
        words: "You've hit your limit".into(),
    });
    round_trips(Spent::No);
    round_trips(Spent::Unknown);
    round_trips(unsettled());
    round_trips(Unsettled::default());
    assert_eq!(
        unsettled().words(),
        "without AGENT_HOME, with another FLUME_STAGE, under another program, \
         in another conversation than the one its start resumes, \
         in the mode `ask-each`, where its start asked `careful`"
    );
    round_trips(Carry::Yes {
        session: "4e3c05c8-51c4-4449-8577-4f7038e394bf".into(),
    });
    round_trips(Carry::No {
        why: "the chosen account's configuration home (`CLAUDE_CONFIG_DIR`) does not reach \
              its conversation"
            .into(),
    });
    round_trips(Carry::NotOffered);
    round_trips(Offered::Offered);
    round_trips(Offered::NotOffered);
    round_trips(Guarded::Refused {
        acts: vec!["submit".into()],
    });
    round_trips(Guarded::NotOffered);
}

#[test]
fn the_terminal_seams_answers() {
    round_trips(Opened::Opened {
        carried: true,
        printed: Some("cd /r/places/fix--one && agent 'do it'".into()),
    });
    round_trips(Opened::Opened {
        carried: false,
        printed: None,
    });
    let unprinted: Opened = serde_json::from_str(r#"{"opened":{"carried":true}}"#).unwrap();
    assert_eq!(
        unprinted,
        Opened::Opened {
            carried: true,
            printed: None
        }
    );
    round_trips(Opened::Refused {
        reason: "identity live".into(),
    });
    round_trips(Opened::Held {
        screen: "WARNING: Bypass Permissions mode".into(),
    });
    round_trips(Opened::Unanswered {
        why: "the terminal did not answer its open within 10 seconds".into(),
    });
    round_trips(Opened::NotComeUp {
        screen: "agent: command not found".into(),
    });
    round_trips(TerminalTidy {
        closed: vec!["the tab fix--one".into()],
        kept: vec!["the workspace r main, held by the pane w1:p3".into()],
    });
    round_trips(Clues {
        stage: "code".into(),
        state: "working".into(),
        agent: Some(identity()),
        base: BaseCount {
            running: 3,
            asking: 1,
            waiting_on_caller: 1,
            stalled: 0,
        },
        line: "code 1/2 · run 1 · tasks 2/5 · working".into(),
    });
    assert_eq!(
        serde_json::from_value::<Clues>(serde_json::json!({
            "stage": "code",
            "state": "working",
            "base": BaseCount::default(),
        }))
        .unwrap()
        .line,
        "",
        "clues that give no line"
    );
    assert_eq!(
        BaseCount {
            running: 3,
            asking: 1,
            waiting_on_caller: 1,
            stalled: 0
        }
        .to_string(),
        "3 running · 1 asking · 1 waiting on caller · 0 stalled"
    );
    round_trips(ShownAt {
        place: Some("tab w1:t2".into()),
        agent: Some("pane w1:p3".into()),
        base: Some("workspace w1".into()),
        bases: vec!["workspace w1".into(), "workspace w4".into()],
    });
    round_trips(ShownAt::default());
    let bare: ShownAt =
        serde_json::from_str(r#"{"place":null,"agent":null,"base":"workspace w1"}"#).unwrap();
    assert!(bare.bases.is_empty(), "no workspaces where none are given");
    round_trips(Shown::Shown);
    round_trips(Shown::ShowsNone);
    round_trips(Shown::Failed {
        reason: "the terminal refused".into(),
    });
    round_trips(Sent::Sent);
    round_trips(Sent::Refused {
        reason: "cannot send".into(),
    });
    round_trips(Sent::Unknown {
        why: "the terminal did not answer within 10 seconds".into(),
    });
    round_trips(ToSession::Sent);
    round_trips(ToSession::NotFound);
    round_trips(ToSession::Refused {
        reason: "the session asks a question".into(),
    });
    round_trips(Some(AgentState::Waiting));
    round_trips(None::<AgentState>);
    round_trips(Closed::Closed);
    round_trips(Closed::Refused {
        reason: "still running".into(),
    });
    round_trips(HostWatch::Bound { seconds: 30 });
    round_trips(HostWatch::None);
    round_trips(Some("pane-3".to_string()));
    round_trips(Some("Do you trust the files in this folder?".to_string()));
}

#[test]
fn a_view_a_window_and_a_stream() {
    // The view, the window and a stream's terminal: a command needing a
    // variable, attach's and show's answers, each view, a stream's display
    // from each source, a stream with its four keys and a start with its
    // terminal read back unchanged, and a stream that names none reads
    // with none.
    let command = ViewCommand {
        program: "/bin/terminal".into(),
        arguments: vec!["session".into(), "attach".into(), "work".into()],
        environment: BTreeMap::from([("XDG_CONFIG_HOME".into(), "/scratch/sessions".into())]),
    };
    round_trips(command.clone());
    round_trips(ViewCommand {
        environment: BTreeMap::new(),
        ..command.clone()
    });
    let bare: ViewCommand =
        serde_json::from_str(r#"{"program":"/bin/terminal","arguments":["attach"]}"#).unwrap();
    assert!(bare.environment.is_empty());
    assert!(!serde_json::to_string(&bare)
        .unwrap()
        .contains("environment"));
    round_trips(Attached::Command { command });
    round_trips(Attached::Shown);
    round_trips(Attached::Refused {
        reason: "the terminal holds no session a person can be shown".into(),
    });
    round_trips(WindowShown::Opened);
    round_trips(WindowShown::Printed {
        line: "XDG_CONFIG_HOME=<set> /bin/terminal session attach work".into(),
    });
    round_trips(WindowShown::Refused {
        reason: "Unable to find application named 'Window.app'".into(),
    });
    for (view, spelled) in [(View::Terminal, "terminal"), (View::App, "app")] {
        round_trips(view);
        assert_eq!(serde_json::to_value(view).unwrap(), spelled);
        assert_eq!(view.name(), spelled);
    }
    for (from, spelled) in [
        (NamedBy::Stream, "stream"),
        (NamedBy::Host, "host"),
        (NamedBy::Neither, "neither"),
    ] {
        round_trips(from);
        assert_eq!(serde_json::to_value(from).unwrap(), spelled);
        let display = StreamDisplay {
            multiplexer: ProfileHeld {
                profile: "terminal".into(),
                from,
            },
            view: ViewHeld {
                view: View::App,
                from,
            },
            terminal_app: ProfileHeld {
                profile: "window".into(),
                from,
            },
        };
        round_trips(display.clone());
        assert_eq!(
            serde_json::to_value(&display).unwrap()["view"],
            serde_json::json!({"view": "app", "from": spelled})
        );
    }
    round_trips(Stream {
        title: Some("Work Agents".into()),
        ..Stream::default()
    });
    let stream = Stream {
        multiplexer: Some("terminal".into()),
        view: Some(View::Terminal),
        terminal_app: Some("window".into()),
        title: Some("Work Agents".into()),
        ..Stream::default()
    };
    round_trips(stream.clone());
    assert_eq!(
        serde_json::to_value(&stream).unwrap(),
        serde_json::json!({
            "priority": 0,
            "multiplexer": "terminal",
            "view": "terminal",
            "terminal_app": "window",
            "title": "Work Agents",
        })
    );
    let plain: Stream = serde_json::from_str(r#"{"agents":4,"priority":10}"#).unwrap();
    assert_eq!(plain.title, None);
    assert_eq!(
        (&plain.multiplexer, plain.view, &plain.terminal_app),
        (&None, None, &None)
    );
    let written = serde_json::to_string(&plain).unwrap();
    for key in ["title", "multiplexer", "view", "terminal_app"] {
        assert!(!written.contains(key), "{written} gives no {key}");
    }

    // A start holds the terminal its agent opened in.
    let state = held();
    let json = serde_json::to_value(&state).expect("held state as JSON");
    assert_eq!(
        json["stages"][0]["start"]["terminal"],
        serde_json::json!({"profile": "fake", "from": "stream"})
    );
}

#[test]
fn each_answer_of_runs() {
    // The terminal's runs: each of its four answers, with its name or its
    // reason, written and read back unchanged.
    for (runs, spelled) in [
        (SessionRuns::Runs { name: "w".into() }, "runs"),
        (SessionRuns::NotRunning { name: "w".into() }, "not_running"),
        (
            SessionRuns::NoPart {
                reason: "the terminal holds no session a person can be shown".into(),
            },
            "no_part",
        ),
        (
            SessionRuns::Unread {
                reason: "the terminal did not answer within its bound".into(),
            },
            "unread",
        ),
    ] {
        round_trips(runs.clone());
        let json = serde_json::to_value(&runs).unwrap();
        assert!(json.get(spelled).is_some(), "{json} is tagged {spelled}");
    }
}

#[test]
fn the_room_guard_holds_until_dropped() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    struct Release(Arc<AtomicBool>);
    impl Drop for Release {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }
    let released = Arc::new(AtomicBool::new(false));
    let guard = RoomGuard::new(Release(released.clone()));
    assert!(!released.load(Ordering::SeqCst));
    drop(guard);
    assert!(released.load(Ordering::SeqCst));
}

#[test]
fn the_historys_answers() {
    round_trips(Touch {
        commit: Revision::new("c3"),
        since: true,
    });
}

#[test]
fn a_forecast_clear_in_conflict_or_unread() {
    // A forecast is the merge queue's, a branch's head against its base
    // behind every entry submitted.
    round_trips(Forecast::Clear {
        head: Revision::new("aaa111"),
        onto: Revision::new("c0ffee"),
    });
    round_trips(Forecast::Conflict {
        head: Revision::new("aaa111"),
        onto: Revision::new("c0ffee"),
        files: vec!["README.md".into()],
        with: vec![],
        words: "would conflict: README.md with main".into(),
        entries: vec![],
    });
    round_trips(Forecast::Conflict {
        head: Revision::new("aaa111"),
        onto: Revision::new("c0ffee"),
        files: vec!["README.md".into()],
        with: vec!["#7".into()],
        words: "would conflict: README.md with #7".into(),
        entries: vec![],
    });
    round_trips(Forecast::CouldNotRead {
        reason: "the reader's document is torn".into(),
    });
}

#[test]
fn a_conflicts_entries_round_trip() {
    // A conflict's state and outcome naming two entries, and a forecast
    // naming one, each read back as written; a conflict that gives no
    // entries names none (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with).
    let ahead = Contester {
        id: "1205".into(),
        from: "bolt/x".into(),
    };
    let bare = Contester {
        id: "1204".into(),
        from: String::new(),
    };
    assert_eq!(ahead.named(), "#1205 (bolt/x)");
    assert_eq!(bare.named(), "#1204");
    let state = SubmissionState::Conflict {
        files: vec!["README.md".into()],
        base: Some(Revision::new("c0ffee")),
        words: "conflict on main: README.md with #1205, #1204".into(),
        with: vec![ahead.clone(), bare.clone()],
    };
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("written");
    assert_eq!(
        json["conflict"]["with"],
        serde_json::json!([{"id": "1205", "from": "bolt/x"}, {"id": "1204"}]),
        "{json}"
    );
    let outcome = SubmissionOutcome::Conflict {
        files: vec!["README.md".into()],
        base: Revision::new("c0ffee"),
        words: "conflict on main: README.md with #1205, #1204".into(),
        with: vec![ahead.clone(), bare],
    };
    round_trips(outcome);
    let forecast = Forecast::Conflict {
        head: Revision::new("aaa111"),
        onto: Revision::new("c0ffee"),
        files: vec!["README.md".into()],
        with: vec![ahead.named()],
        words: "would conflict: README.md with #1205 (bolt/x)".into(),
        entries: vec![ahead],
    };
    round_trips(forecast.clone());
    let json = serde_json::to_value(&forecast).expect("written");
    assert_eq!(
        json["conflict"]["with"],
        serde_json::json!(["#1205 (bolt/x)"])
    );
    assert_eq!(json["conflict"]["entries"][0]["id"], "1205", "{json}");

    let bare = serde_json::json!({"conflict": {
        "files": ["README.md"], "base": "c0ffee", "words": "conflicts"
    }});
    let SubmissionState::Conflict { with, .. } =
        serde_json::from_value::<SubmissionState>(bare.clone()).expect("a state")
    else {
        panic!("a conflict");
    };
    assert!(with.is_empty(), "a state that gives no entry");
    let SubmissionOutcome::Conflict { with, .. } =
        serde_json::from_value::<SubmissionOutcome>(bare).expect("an outcome")
    else {
        panic!("a conflict");
    };
    assert!(with.is_empty(), "an outcome that gives no entry");
    let bare = serde_json::json!({"conflict": {
        "head": "aaa111", "onto": "c0ffee", "files": ["README.md"],
        "with": ["#7"], "words": "would conflict: README.md with #7"
    }});
    let read: Forecast = serde_json::from_value(bare.clone()).expect("a forecast");
    let Forecast::Conflict { with, entries, .. } = &read else {
        panic!("a conflict");
    };
    assert_eq!(with, &vec!["#7".to_string()]);
    assert!(
        entries.is_empty(),
        "a forecast that gives no entry by its id"
    );
    assert_eq!(
        serde_json::to_value(&read).expect("written again"),
        bare,
        "a forecast with no entries is written back as it was"
    );
}

#[test]
fn a_kind_that_names_its_fix() {
    // A kind that lands with no stages names the kind its fixes run as
    // and its bound.
    round_trips(Kind {
        stages: vec![],
        lands: true,
        fix: Some("mend".into()),
        fix_limit: Some(2),
        ..kind()
    });
    round_trips(Kind {
        stages: vec![],
        lands: true,
        fix: Some("repo/mend@1".into()),
        fix_limit: None,
        ..kind()
    });
}

/// A base place whose kind names `repo/mend@1` its fix kind, its newest
/// forecast in conflict, and its four fixes: one landed, one dropped, one
/// refused and one live.
fn base_with_fixes() -> HeldState {
    let mut held = held();
    let mend = KindIdentity {
        source: "repo".into(),
        name: "mend".into(),
        version: 1,
        spelled: "repo/mend@1".into(),
    };
    held.place.kind.stages = vec![];
    held.place.kind.lands = true;
    held.place.kind.fix = Some("mend".into());
    held.place.kind.fix_limit = Some(4);
    held.stages = vec![];
    held.current = None;
    held.place.fixes_as = Some(FixKind {
        identity: mend.clone(),
        from: KindFrom {
            identity: mend,
            source: "repo".into(),
            source_file: None,
            kind_dir: None,
            declaration_file: Some(".config/flume.toml".into()),
            revision: Some(Revision::new("c1")),
            hash: None,
            lock_file: None,
        },
    });
    held.forecast = Some(ForecastHeld {
        at: 1_700_000_900,
        forecast: Forecast::Conflict {
            head: Revision::new("aaa111"),
            onto: Revision::new("c0ffee"),
            files: vec!["README.md".into()],
            with: vec![],
            words: "would conflict: README.md with main".into(),
            entries: vec![],
        },
    });
    let fix = |number: u32, cause: FixCause, ended: FixEnded| BaseFix {
        number,
        name: format!("spring-{number}"),
        place: PlaceId::new(format!("/data/flume/places/mend--spring-{number}")),
        cause,
        launched: 1_700_000_000 + u64::from(number),
        ended,
        onto: None,
    };
    held.fixes = vec![
        fix(
            1,
            FixCause::Forecast {
                head: Revision::new("aaa000"),
                onto: Revision::new("beef00"),
            },
            FixEnded::Landed {
                commit: Revision::new("abc123"),
            },
        ),
        fix(
            2,
            FixCause::Failed {
                submission: "41".into(),
            },
            FixEnded::Dropped,
        ),
        fix(
            3,
            FixCause::Conflicted {
                submission: "42".into(),
            },
            FixEnded::Refused {
                reason: "the branch mend/spring-3 already exists".into(),
            },
        ),
        fix(
            4,
            FixCause::Forecast {
                head: Revision::new("aaa111"),
                onto: Revision::new("c0ffee"),
            },
            FixEnded::Live,
        ),
    ];
    held
}

#[test]
fn a_base_place_with_its_fix_kind_forecast_and_fixes() {
    let held = base_with_fixes();
    round_trips(held.clone());
    let json = serde_json::to_value(&held).expect("held state as JSON");
    assert_eq!(json["fixes"][0]["ended"], "landed", "{json}");
    assert_eq!(json["fixes"][0]["commit"], "abc123", "{json}");
    assert_eq!(json["fixes"][3]["ended"], "live", "{json}");
}

#[test]
fn a_fix_of_its_base_place_with_its_recipients() {
    // A fix holds its base place, its number and its cause, and its
    // recipients are its base place's.
    let mut held = held();
    held.place.fix_of = Some(FixOf {
        place: PlaceId::new("/data/flume/places/train--spring"),
        number: 1,
        cause: FixCause::Forecast {
            head: Revision::new("aaa111"),
            onto: Revision::new("c0ffee"),
        },
    });
    held.place.recipients = vec!["ops".into()];
    held.place.recipients_from = Some(RecipientsFrom::BasePlace);
    round_trips(held.clone());
    let json = serde_json::to_value(&held.place.recipients_from).expect("as JSON");
    assert_eq!(json, serde_json::json!({"from": "base-place"}));
    for cause in [
        FixCause::Failed {
            submission: "41".into(),
        },
        FixCause::Conflicted {
            submission: "42".into(),
        },
    ] {
        round_trips(FixOf {
            cause,
            ..held.place.fix_of.clone().expect("a fix's base place")
        });
    }
}

#[test]
fn a_place_with_no_fixes_writes_nothing_of_them() {
    // A place that launched no fix and is none writes no fix kind, no
    // forecast, no fixes and no base place.
    let json = serde_json::to_value(held()).expect("held state as JSON");
    for field in ["forecast", "fixes"] {
        assert!(json.get(field).is_none(), "{field} written: {json}");
    }
    for field in ["fixes_as", "fix_of"] {
        assert!(json["place"].get(field).is_none(), "{field} written");
    }
    for field in ["fix", "fix_limit"] {
        assert!(json["place"]["kind"].get(field).is_none(), "{field}");
    }
}

#[test]
fn a_base_places_wait_on_its_entries_round_trips() {
    // A held state waiting on an entry its conflict named, a fix holding
    // the base's revision it was launched against and a take followed
    // each read back as written; a base place that waits on no entry, its
    // fixes holding no revision, writes neither
    // (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    let mut waits = base_with_fixes();
    waits.contested = Some(ContestedHeld {
        cause: FixCause::Conflicted {
            submission: "1206".into(),
        },
        queue: "main".into(),
        with: vec![Contester {
            id: "1205".into(),
            from: "bolt/x".into(),
        }],
        onto: Some(Revision::new("0eb530f9")),
        files: vec!["README.md".into()],
        words: "conflict on main: README.md with #1205".into(),
        since: 1_700_002_000,
    });
    waits.fixes[3].onto = Some(Revision::new("c0ffee"));
    waits.take = TakeHeld {
        takes: 2,
        revision: Some(Revision::new("d00d")),
        id: Some("9".into()),
        verdict: Some(Verdict::Conflict {
            files: vec!["README.md".into()],
            words: "README.md conflicts".into(),
        }),
        follows: true,
        fix_waits: true,
        ..TakeHeld::default()
    };
    round_trips(waits.clone());
    let json = serde_json::to_value(&waits).expect("held state as JSON");
    assert_eq!(json["contested"]["queue"], "main", "{json}");
    assert_eq!(json["contested"]["with"][0]["id"], "1205", "{json}");
    assert_eq!(json["contested"]["onto"], "0eb530f9", "{json}");
    assert_eq!(
        json["contested"]["cause"],
        serde_json::json!({"conflicted": {"submission": "1206"}})
    );
    assert_eq!(json["fixes"][3]["onto"], "c0ffee", "{json}");
    assert!(json["fixes"][0].get("onto").is_none(), "{json}");
    assert_eq!(json["take"]["follows"], true, "{json}");
    assert_eq!(json["take"]["fix_waits"], true, "{json}");
    let bare = ContestedHeld {
        onto: None,
        files: vec![],
        words: String::new(),
        ..waits.contested.clone().expect("the wait")
    };
    round_trips(bare.clone());
    let json = serde_json::to_value(&bare).expect("written");
    for field in ["onto", "files", "words"] {
        assert!(json.get(field).is_none(), "{field} written: {json}");
    }

    let json = serde_json::to_value(base_with_fixes()).expect("held state as JSON");
    assert!(json.get("contested").is_none(), "contested written: {json}");
    for fix in json["fixes"].as_array().expect("fixes") {
        assert!(fix.get("onto").is_none(), "onto written: {fix}");
    }
}

#[test]
fn a_take_its_fixes_and_its_end_round_trip() {
    // A held state with an open take, one with a landed take, a fix of
    // each take cause and an end of a take each read back as written, and
    // a place asked no take writes none.
    let mut open = base_with_fixes();
    open.take = TakeHeld {
        takes: 1,
        asking: false,
        revision: Some(Revision::new("d00d")),
        asked: Some(1_700_001_000),
        id: Some("4".into()),
        request: None,
        before: Some("3".into()),
        verdict: None,
        held: None,
        follows: false,
        fix_waits: false,
        head: None,
        cut_off: false,
    };
    assert!(open.take.open());
    round_trips(open.clone());
    let json = serde_json::to_value(&open).expect("held state as JSON");
    assert_eq!(json["take"]["takes"], 1, "{json}");
    assert_eq!(json["take"]["revision"], "d00d", "{json}");
    assert!(json["take"].get("verdict").is_none(), "{json}");
    assert!(json["take"].get("asking").is_none(), "{json}");

    let asking = TakeHeld {
        asking: true,
        ..TakeHeld::default()
    };
    assert!(asking.open(), "a take being asked is open");
    assert_eq!(
        serde_json::to_value(&asking).expect("a take as JSON"),
        serde_json::json!({ "asking": true }),
        "a take that nothing cut off says nothing of it"
    );
    round_trips(TakeHeld {
        cut_off: true,
        ..asking.clone()
    });
    round_trips(asking);
    round_trips(TakeHeld {
        fix_waits: true,
        head: Some(Revision::new("b0b0")),
        ..open.take.clone()
    });

    let mut landed = open.clone();
    landed.take.verdict = Some(Verdict::Landed {
        commit: Revision::new("e1e1"),
        place_removed: false,
        branch_removed: false,
    });
    assert!(!landed.take.open());
    round_trips(landed.clone());
    let json = serde_json::to_value(&landed).expect("held state as JSON");
    assert_eq!(
        json["take"]["verdict"]["landed"]["commit"], "e1e1",
        "{json}"
    );

    let mut held_landing = open.clone();
    held_landing.take.held = Some("the forge refused the landing".into());
    assert!(
        held_landing.take.open(),
        "a held landing keeps the take open"
    );
    round_trips(held_landing);

    for cause in [
        FixCause::TakeConflicted {
            submission: "4".into(),
        },
        FixCause::TakeFailed {
            submission: "5".into(),
        },
    ] {
        round_trips(cause.clone());
        let mut fixed = landed.clone();
        fixed.fixes.push(BaseFix {
            number: 5,
            name: "spring-5".into(),
            place: PlaceId::new("/data/flume/places/mend--spring-5"),
            cause: cause.clone(),
            launched: 1_700_001_100,
            ended: FixEnded::Live,
            onto: None,
        });
        round_trips(fixed);
        round_trips(FixOf {
            place: PlaceId::new("/data/flume/places/train--spring"),
            number: 5,
            cause,
        });
    }
    assert_eq!(
        serde_json::to_value(FixCause::TakeConflicted {
            submission: "4".into()
        })
        .expect("written"),
        serde_json::json!({"take_conflicted": {"submission": "4"}})
    );

    let end = EndOf::Take {
        take: 1,
        verdict: Verdict::Failed {
            words: "the check test failed".into(),
        },
    };
    round_trips(end.clone());
    assert_eq!(end.key(), "take 1");
    let key = end.end_key();
    assert_eq!(key.to_string(), "take/1");
    assert_eq!("take/1".parse::<EndKey>(), Ok(key.clone()));
    round_trips(key);
    for refused in ["take/", "take/one", "take/01", "take/1/failed"] {
        assert!(refused.parse::<EndKey>().is_err(), "{refused}");
    }
    let mut ended = open.clone();
    ended.ends.push(EndHeld {
        of: end,
        read_at: 1_700_001_200,
        delivery_recorded: false,
        answer: None,
        claim: None,
    });
    round_trips(ended.clone());
    let taken = ended.ends.last().expect("the take's end");
    assert_eq!(
        taken.recipients(&ended.place.recipients),
        ended.place.recipients,
        "a take's end goes to the place's recipients"
    );
    assert!(taken.noticed(), "a notice carries a take's end");

    let json = serde_json::to_value(base_with_fixes()).expect("held state as JSON");
    assert!(json.get("take").is_none(), "take written: {json}");
    assert!(!TakeHeld::default().open());
}

#[test]
fn a_token_and_a_recorded_delivery_round_trip() {
    // A place's record with a token, an end whose delivery is recorded and
    // one whose delivery is not, each read back as written: the mark is
    // written only where it is set, and no end writes its deliveries or a
    // notice claim (core.4).
    let mut state = held();
    state.place.token = Some("0a1b2c3d".into());
    let mut recorded = ends().remove(0);
    recorded.delivery_recorded = true;
    let mut unrecorded = ends().remove(1);
    unrecorded.delivery_recorded = false;
    state.ends = vec![recorded.clone(), unrecorded.clone()];
    round_trips(recorded);
    round_trips(unrecorded);
    round_trips(state.clone());
    let json = serde_json::to_value(&state).unwrap();
    assert_eq!(json["place"]["token"], "0a1b2c3d");
    assert_eq!(json["ends"][0]["delivery_recorded"], true);
    assert!(json["ends"][1].get("delivery_recorded").is_none());
    for end in json["ends"].as_array().unwrap() {
        assert!(end.get("deliveries").is_none(), "{end}");
        assert!(end.get("noticing").is_none(), "{end}");
    }
    round_trips(DeliveredBy::SessionStart);
    assert_eq!(
        serde_json::to_value(DeliveredBy::SessionStart).unwrap(),
        "session_start"
    );
}

/// The agent seam's windows, each variant written and read back
/// unchanged, a report with no session leaving `session` out.
#[test]
fn the_windows_an_agent_reported() {
    let reported = Windows::Reported {
        taken_at: 1_800_000_000,
        windows: vec![
            UsageWindow {
                name: "five_hour".into(),
                used: 4_200,
                resets_at: Some(1_800_010_800),
            },
            UsageWindow {
                name: "seven_day".into(),
                used: 1_850,
                resets_at: None,
            },
        ],
        session: Some("4e3c05c8-51c4-4449-8577-4f7038e394bf".into()),
    };
    round_trips(reported.clone());
    let unnamed = Windows::Reported {
        taken_at: 1_800_000_000,
        windows: vec![],
        session: None,
    };
    round_trips(unnamed.clone());
    let json = serde_json::to_value(&unnamed).unwrap();
    assert!(json["reported"].get("session").is_none(), "{json}");
    round_trips(Windows::NoneYet);
    round_trips(Windows::Unknown);
}

/// An account's document: one holding a spent time and a reading reads
/// back unchanged, the spent keys at its top and the reading under
/// `reading`; one spent with no reading writes no `reading`; and one
/// holding a reading alone reads with no spent time.
#[test]
fn an_accounts_document() {
    let reading = AccountReading {
        taken_at: 1_793_887_320,
        agent: "flume:6c61b9842ad5:fix--a-fix:code:1".into(),
        session: Some("s-1".into()),
        windows: vec![
            UsageWindow {
                name: "five_hour".into(),
                used: 4_200,
                resets_at: Some(1_793_898_000),
            },
            UsageWindow {
                name: "seven_day".into(),
                used: 1_800,
                resets_at: None,
            },
        ],
    };
    let both = HostVersioned {
        version: 5,
        document: HostDocument::Account(AccountDocument {
            spent: Some(AccountSpent {
                until: 1_793_890_800,
                words: Some("You've hit your session limit".into()),
                recorded_at: 1_793_887_000,
                unread: false,
                again: false,
                window: None,
            }),
            reading: Some(reading.clone()),
        }),
    };
    round_trips(both.clone());
    let json = serde_json::to_value(&both).unwrap();
    assert_eq!(json["document"]["of"], serde_json::json!("account"));
    assert_eq!(json["document"]["until"], serde_json::json!(1_793_890_800));
    assert_eq!(
        json["document"]["reading"]["taken_at"],
        serde_json::json!("2026-11-05T14:02:00Z")
    );
    let spent = HostDocument::Account(AccountDocument {
        spent: Some(AccountSpent {
            until: 54_000,
            words: Some("You've hit your session limit".into()),
            recorded_at: 47_400,
            unread: false,
            again: false,
            window: None,
        }),
        reading: None,
    });
    assert_eq!(
        serde_json::to_value(&spent).unwrap(),
        serde_json::json!({
            "of": "account",
            "until": 54_000,
            "words": "You've hit your session limit",
            "recorded_at": 47_400,
        })
    );
    round_trips(spent);
    let alone = HostDocument::Account(AccountDocument {
        spent: None,
        reading: Some(reading),
    });
    round_trips(alone.clone());
    let json = serde_json::to_value(&alone).unwrap();
    assert!(json.get("until").is_none(), "{json}");
    let empty = HostDocument::Account(AccountDocument::default());
    round_trips(empty);
}

/// A person's input as a relay's caller writes it, read as `Typed` and
/// written back as it was; and a relay's read beside it.
#[test]
fn a_persons_typed_input() {
    for written in [r#"{"text":"yes"}"#, r#"{"keys":["ctrl+c","enter"]}"#] {
        let typed: Typed = serde_json::from_str(written).expect(written);
        assert_eq!(serde_json::to_string(&typed).unwrap(), written);
        round_trips(typed);
    }
    let keys: Typed = serde_json::from_str(r#"{"keys":["ctrl+c","enter"]}"#).unwrap();
    assert_eq!(
        keys,
        Typed::Keys(vec![
            Key {
                ctrl: true,
                alt: false,
                shift: false,
                name: KeyName::Char('c'),
            },
            Key::bare(KeyName::Enter),
        ])
    );
    assert!(serde_json::from_str::<Typed>(r#"{"keys":["hyper+x"]}"#).is_err());
    round_trips(RelayScreen::shows("\u{1b}[1mready\u{1b}[0m"));
    round_trips(RelayScreen::Shows(ScreenShown {
        screen: "> ".into(),
        columns: Some(120),
        rows: Some(40),
        cursor: Some(CursorAt { column: 2, row: 0 }),
    }));
    round_trips(RelayScreen::Gone);
    round_trips(RelayScreen::Unread {
        reason: "slow".into(),
    });
}

#[test]
fn a_held_state_with_its_trace_and_waits() {
    // A place's trace, its start's span, its start read asking a person
    // since a time and two open waits are written and read back the same,
    // each wait's whom and move in its own words.
    let mut held = held();
    held.trace = Some(TraceHeld {
        trace: "0af7651916cd43dd8448eb211c80319c".into(),
        span: "b7ad6b7169203331".into(),
        from: 100,
        ended: None,
    });
    let start = held.stages[0].start.as_mut().expect("a start");
    start.span = Some("00f067aa0ba902b7".into());
    start.asking_since = Some(150);
    held.waits = vec![
        WaitHeld {
            span: "1111111111111111".into(),
            on: WaitParty::Person,
            for_move: "asking".into(),
            stage: Some("code".into()),
            since: 150,
            stalled: false,
        },
        WaitHeld {
            span: "2222222222222222".into(),
            on: WaitParty::MergeQueue,
            for_move: "landing".into(),
            stage: None,
            since: 160,
            stalled: true,
        },
    ];
    round_trips(held.clone());
    let json = serde_json::to_value(&held).expect("as JSON");
    assert_eq!(
        json["waits"][1],
        serde_json::json!({
            "span": "2222222222222222",
            "on": "merge-queue",
            "move": "landing",
            "since": 160,
            "stalled": true,
        })
    );
    assert_eq!(json["trace"]["from"], 100);
    assert!(json["trace"].get("ended").is_none(), "no end until it went");
    let mut ended = held.clone();
    ended.trace.as_mut().expect("a trace").ended = Some(900);
    round_trips(ended);
    for party in [
        WaitParty::Caller,
        WaitParty::Host,
        WaitParty::MergeQueue,
        WaitParty::Person,
    ] {
        assert_eq!(
            serde_json::to_value(party).expect("a party"),
            serde_json::json!(party.word())
        );
    }
}

/// The seam-contracts spec's scenario "A start read waiting".
#[test]
fn a_start_read_waiting_reads_back() {
    let mut held = held();
    let start = held.stages[0].start.as_mut().expect("a start");
    start.waiting_read = Some(WaitingRead {
        since: 100,
        at: 160,
    });
    round_trips(held.clone());
    let json = serde_json::to_value(&held).expect("as JSON");
    assert_eq!(
        json["stages"][0]["start"]["waiting_read"],
        serde_json::json!({"since": 100, "at": 160})
    );
    let bare = serde_json::to_value(self::held()).expect("held state as JSON");
    assert!(
        bare["stages"][0]["start"].get("waiting_read").is_none(),
        "waiting_read written"
    );
}

/// The seam-contracts spec's scenario "A start whose agent was read
/// unread".
#[test]
fn a_start_read_unread_reads_back() {
    let mut held = held();
    let start = held.stages[0].start.as_mut().expect("a start");
    start.unread_since = Some(100);
    round_trips(held.clone());
    let json = serde_json::to_value(&held).expect("as JSON");
    assert_eq!(
        json["stages"][0]["start"]["unread_since"],
        serde_json::json!(100)
    );
    let bare = serde_json::to_value(self::held()).expect("held state as JSON");
    assert!(
        bare["stages"][0]["start"].get("unread_since").is_none(),
        "unread_since written"
    );
}

/// The seam-contracts spec's scenario "A start's agent reported unread
/// past its limit".
#[test]
fn an_unread_report_reads_back() {
    let end = EndOf::Unread {
        stage: "code".into(),
        start: 2,
        since: 1_800,
        unread: vec!["the agent's state".into(), "its own record".into()],
    };
    round_trips(end.clone());
    assert_eq!(
        serde_json::to_value(&end).expect("as JSON"),
        serde_json::json!({
            "of": "unread",
            "stage": "code",
            "start": 2,
            "since": 1_800,
            "unread": ["the agent's state", "its own record"]
        })
    );
    assert_eq!(end.key(), "unread code 2");
    let key = end.end_key();
    assert_eq!(key.to_string(), "unread/code/2");
    assert_eq!("unread/code/2".parse::<EndKey>(), Ok(key.clone()));
    round_trips(key);
    // A statechart session's stage name holds `/`.
    let session: EndKey = "unread/talk/east/3"
        .parse()
        .unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(
        session,
        EndKey::Unread {
            stage: "talk/east".into(),
            start: 3
        }
    );
    let mut held = held();
    held.ends.push(EndHeld {
        of: end,
        read_at: 1_900,
        delivery_recorded: false,
        answer: None,
        claim: None,
    });
    round_trips(held);
}

/// The seam-contracts spec's scenario "A held branch's end", with a held
/// state that holds one and one that holds none.
#[test]
fn a_held_branchs_end_reads_back() {
    let end = EndOf::BranchHeld {
        branch: "train/spring".into(),
        check: "root:format".into(),
        file: "src/lib.rs".into(),
        since: 1793288141,
    };
    round_trips(end.clone());
    assert_eq!(
        serde_json::to_value(&end).expect("as JSON"),
        serde_json::json!({
            "of": "branch_held",
            "branch": "train/spring",
            "check": "root:format",
            "file": "src/lib.rs",
            "since": 1793288141
        })
    );
    assert_eq!(end.key(), "branch held train/spring 1793288141");
    let key = end.end_key();
    assert_eq!(key.to_string(), "branch-held/train/spring/1793288141");
    assert_eq!(
        "branch-held/train/spring/1793288141".parse::<EndKey>(),
        Ok(EndKey::BranchHeld {
            branch: "train/spring".into(),
            since: 1793288141
        })
    );
    round_trips(key);
    round_trips(SubmissionOutcome::BranchHeld {
        branch: "main".into(),
        hold: a_branch_hold(),
    });

    let without = held();
    let told = EndHeld {
        of: end,
        read_at: 1793288200,
        delivery_recorded: true,
        answer: None,
        claim: None,
    };
    assert!(told.noticed(), "a notice carries it");
    assert_eq!(
        told.recipients(&["ops".into(), "east/ops".into()]),
        vec!["ops".to_string(), "east/ops".to_string()],
        "owed to each of the place's recipients"
    );
    let mut with = without.clone();
    with.ends.push(told);
    round_trips(with);
    let written = serde_json::to_string(&without).expect("written");
    assert!(!written.contains("branch_held"), "{written}");
    round_trips(without);
}

/// The seam-contracts spec's scenario "A task of own work".
#[test]
fn an_own_task_reads_back() {
    let described = OwnTask {
        id: "b1".into(),
        description: Some("run the suite".into()),
        since: Some(1_000),
    };
    round_trips(described.clone());
    assert_eq!(
        serde_json::to_value(&described).expect("as JSON"),
        serde_json::json!({"id": "b1", "description": "run the suite", "since": 1_000})
    );
    assert_eq!(described.words(), "the task b1 (run the suite)");
    let bare = OwnTask {
        id: "b2".into(),
        description: None,
        since: None,
    };
    round_trips(bare.clone());
    assert_eq!(
        serde_json::to_value(&bare).expect("as JSON"),
        serde_json::json!({"id": "b2"})
    );
    assert_eq!(bare.words(), "the task b2");
}

/// The seam-contracts spec's scenario "An own-work report".
#[test]
fn an_own_work_report_reads_back() {
    let end = EndOf::OwnWork {
        stage: "code".into(),
        start: 2,
        since: 1_800,
        tasks: vec![OwnTask {
            id: "b1".into(),
            description: Some("run the suite".into()),
            since: Some(1_700),
        }],
    };
    round_trips(end.clone());
    assert_eq!(
        serde_json::to_value(&end).expect("as JSON"),
        serde_json::json!({
            "of": "own_work",
            "stage": "code",
            "start": 2,
            "since": 1_800,
            "tasks": [{"id": "b1", "description": "run the suite", "since": 1_700}]
        })
    );
    assert_eq!(end.key(), "own work code 2");
    let key = end.end_key();
    assert_eq!(key.to_string(), "own-work/code/2");
    assert_eq!("own-work/code/2".parse::<EndKey>(), Ok(key.clone()));
    round_trips(key);
    // A statechart session's stage name holds `/`.
    let session: EndKey = "own-work/talk/east/3"
        .parse()
        .unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(
        session,
        EndKey::OwnWork {
            stage: "talk/east".into(),
            start: 3
        }
    );
    let mut held = held();
    held.ends.push(EndHeld {
        of: end,
        read_at: 1_900,
        delivery_recorded: false,
        answer: None,
        claim: None,
    });
    round_trips(held.clone());
    let end = held.ends.last().expect("the report");
    assert_eq!(
        end.recipients(&held.place.recipients),
        held.place.recipients,
        "the report is owed to the place's recipients"
    );
}

/// The seam-contracts spec's scenario "An outlives end and its key".
#[test]
fn an_outlives_end_reads_back() {
    let end = EndOf::Outlives {
        stage: "code".into(),
        start: 2,
        since: 1_800,
    };
    round_trips(end.clone());
    assert_eq!(
        serde_json::to_value(&end).expect("as JSON"),
        serde_json::json!({"of": "outlives", "stage": "code", "start": 2, "since": 1_800})
    );
    assert_eq!(end.key(), "outlives code 2");
    let key = end.end_key();
    assert_eq!(key.to_string(), "outlives/code/2");
    assert_eq!("outlives/code/2".parse::<EndKey>(), Ok(key.clone()));
    round_trips(key);
    // A statechart session's stage name holds `/`, kept whole in the key.
    let session = EndOf::Outlives {
        stage: "talk/ease".into(),
        start: 3,
        since: 1_800,
    };
    round_trips(session.clone());
    assert_eq!(session.end_key().to_string(), "outlives/talk/ease/3");
    assert_eq!(
        "outlives/talk/ease/3".parse::<EndKey>(),
        Ok(EndKey::Outlives {
            stage: "talk/ease".into(),
            start: 3
        })
    );
    let mut held = held();
    held.ends.push(EndHeld {
        of: end,
        read_at: 3_700,
        delivery_recorded: false,
        answer: None,
        claim: None,
    });
    round_trips(held.clone());
    assert_eq!(
        held.ends
            .last()
            .expect("the end")
            .recipients(&held.place.recipients),
        held.place.recipients,
        "the end is owed to the place's recipients"
    );
}

/// The seam-contracts spec's scenario "A start whose agent waits on its
/// own work".
#[test]
fn a_start_on_its_own_work_reads_back() {
    let mut held = held();
    let start = held.stages[0].start.as_mut().expect("a start");
    start.own_work_since = Some(100);
    round_trips(held.clone());
    let json = serde_json::to_value(&held).expect("as JSON");
    assert_eq!(
        json["stages"][0]["start"]["own_work_since"],
        serde_json::json!(100)
    );
    let bare = serde_json::to_value(self::held()).expect("held state as JSON");
    assert!(
        bare["stages"][0]["start"].get("own_work_since").is_none(),
        "own_work_since written"
    );
}

#[test]
fn a_place_with_no_trace_and_no_wait_writes_neither() {
    // A place with no trace, no start's span, no asking and no wait writes
    // none of them.
    let json = serde_json::to_value(held()).expect("held state as JSON");
    for field in ["trace", "waits"] {
        assert!(json.get(field).is_none(), "{field} written: {json}");
    }
    for field in ["span", "asking_since"] {
        assert!(
            json["stages"][0]["start"].get(field).is_none(),
            "{field} written"
        );
    }
}

/// A start's hold with words and a scope, one with neither, and one with
/// neither and why the host made no scope, and an end answered ended and
/// one that left a process, each read back unchanged; the hold with
/// neither writes no words, no scope and no why.
#[test]
fn a_hold_round_trips() {
    let held = StartHold {
        words: vec![
            "/usr/bin/systemd-run".into(),
            "--user".into(),
            "--scope".into(),
            "--".into(),
        ],
        scope: Some("flume-agent-0123456789abcdef.scope".into()),
        unscoped: None,
    };
    round_trips(held);
    round_trips(StartHold::default());
    assert_eq!(
        serde_json::to_value(StartHold::default()).expect("a hold as JSON"),
        serde_json::json!({})
    );
    round_trips(StartHold {
        unscoped: Some("systemd-run is not on the login environment's PATH".into()),
        ..StartHold::default()
    });
    round_trips(HoldEnded::Ended);
    round_trips(HoldEnded::Left {
        words: "41 sleep".into(),
    });
}

/// The seam-contracts spec's scenario "A command with its hold's words
/// and one without".
#[test]
fn a_command_carries_its_holds_words() {
    let held = AgentCommand {
        program: "amp".into(),
        kind: Some("amp".into()),
        launcher: ["/opt/flume/bin/flume", "ack", "launched", "--"]
            .map(String::from)
            .to_vec(),
        hold: ["/usr/bin/systemd-run", "--user", "--scope", "--"]
            .map(String::from)
            .to_vec(),
        ..AgentCommand::default()
    };
    round_trips(held.clone());
    let json = serde_json::to_value(&held).expect("a command as JSON");
    assert_eq!(
        json["hold"],
        serde_json::json!(["/usr/bin/systemd-run", "--user", "--scope", "--"])
    );
    let bare = AgentCommand {
        program: "amp".into(),
        ..AgentCommand::default()
    };
    round_trips(bare.clone());
    let json = serde_json::to_value(&bare).expect("a command as JSON");
    assert!(json.get("hold").is_none(), "{json}");
}

/// The seam-contracts spec's scenario "Round trips of a place's holds".
#[test]
fn a_places_holds_round_trip() {
    let mut state = held();
    let next = Identity {
        start: 3,
        ..identity()
    };
    state.start_holds = vec![
        HoldHeld {
            identity: identity(),
            secret: Secret("s2".into()),
            scope: Some("flume-agent-0123456789abcdef.scope".into()),
            unscoped: None,
            ended_at: Some(1_900),
        },
        HoldHeld {
            identity: next,
            secret: Secret("s3".into()),
            scope: None,
            unscoped: Some("systemd-run is not on the login environment's PATH".into()),
            ended_at: None,
        },
    ];
    round_trips(state.clone());
    let json = serde_json::to_value(&state).expect("held state as JSON");
    assert!(json["start_holds"][0].get("unscoped").is_none(), "{json}");
    assert!(json["start_holds"][1].get("scope").is_none(), "{json}");
    assert!(json["start_holds"][1].get("ended_at").is_none(), "{json}");
    let bare = serde_json::to_value(held()).expect("held state as JSON");
    assert!(bare.get("start_holds").is_none(), "{bare}");
}

/// A place launched for no notes writes none; a drive's notes, with an
/// origin, a read, an owed and a refused launch, and a place launched for
/// notes read back as written
/// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
#[test]
fn a_drives_notes_and_a_places_notes_of_round_trip() {
    let json = serde_json::to_value(held()).expect("held state as JSON");
    assert!(json["place"].get("notes_of").is_none());

    let mut state = held();
    state.place.name = "cache-notes-3712".into();
    state.place.notes_of = Some(NotesOf {
        place: PlaceId::new("/r/places/study--cache"),
        origin: "elaboration:acme/study--cache".into(),
        entry: 3712,
        notes: 2,
        stem: "cache".into(),
    });
    assert_eq!(
        serde_json::to_value(&state).unwrap()["place"]["notes_of"],
        serde_json::json!({
            "place": "/r/places/study--cache",
            "origin": "elaboration:acme/study--cache",
            "entry": 3712,
            "notes": 2,
            "stem": "cache"
        })
    );
    round_trips(state);

    let key = HostKey::Notes {
        drive: "drv/a".into(),
    };
    round_trips(key.clone());
    assert_eq!(
        serde_json::to_value(&key).unwrap(),
        serde_json::json!({"of": "notes", "drive": "drv/a"})
    );
    let note = SentNote {
        name: "a-3-a-drive".into(),
        claim: "a".into(),
        version: "1".into(),
        paragraph: 3,
        words: "say what a drive is".into(),
        person: "ada".into(),
        selected: Some(SelectedWords {
            words: "a drive".into(),
            before: "each place names ".into(),
            after: " when it is made".into(),
        }),
        origin: Some("elaboration:acme/study--cache".into()),
    };
    let owed = NotesLaunch {
        entry: 3800,
        person: "ada".into(),
        at: 1_796_641_200,
        origin: "elaboration:acme/study--cache".into(),
        name: "cache-notes-3800".into(),
        notes: vec![note.clone()],
        refused: None,
    };
    let notes = DriveNotes {
        origins: BTreeMap::from([(
            "elaboration:acme/study--cache".into(),
            OriginKept {
                profile: "boom".into(),
                repository: "/r".into(),
                address: Some("acme/r".into()),
                place: PlaceId::new("/r/places/study--cache"),
                source: "repo".into(),
                kind: "study".into(),
                declaration: Some("/r/kinds/study.toml".into()),
                name: "cache".into(),
                stem: "cache".into(),
                base: "main".into(),
                priority: 3,
                recipients: vec!["ops".into()],
                intent: Some("spring".into()),
                launched_at: 1_796_600_000,
            },
        )]),
        reads: BTreeMap::from([(
            "boom".into(),
            NotesRead {
                position: Some(3720),
                unread: Some("the store cannot be opened".into()),
                read_at: 1_796_641_260,
            },
        )]),
        launches: vec![
            owed.clone(),
            NotesLaunch {
                entry: 3712,
                name: "cache-notes-3712".into(),
                refused: Some("the base train/spring stands neither at origin nor here".into()),
                ..owed
            },
        ],
    };
    round_trips(notes.clone());
    round_trips(HostVersioned {
        version: 3,
        document: HostDocument::Notes(notes.clone()),
    });
    let written = serde_json::to_value(HostDocument::Notes(notes)).unwrap();
    assert_eq!(written["of"], "notes");
    assert_eq!(written["reads"]["boom"]["position"], 3720);
    assert!(written["launches"][0].get("refused").is_none());
    let origin = &written["origins"]["elaboration:acme/study--cache"];
    assert!(origin.get("stream").is_none(), "the origin keeps no stream");

    // A read before its first ran and an origin whose launch named no
    // intent and carried no declaration write none of them.
    let first = NotesRead {
        position: None,
        unread: None,
        read_at: 10,
    };
    assert_eq!(
        serde_json::to_value(&first).unwrap(),
        serde_json::json!({"read_at": 10})
    );
    round_trips(first);
    round_trips(DriveNotes::default());
    assert_eq!(
        serde_json::from_value::<DriveNotes>(serde_json::json!({})).unwrap(),
        DriveNotes::default()
    );
}

/// Each exit, each answer of a watch, and each observation, a living one
/// working with its start's word, its receipt and its asking read, reads
/// back unchanged (one-observation-says-whether-a-starts-agent-lives).
#[test]
fn what_cut_a_stage_off_is_read_from_its_words() {
    for (of, word) in [
        (CutOff::ComputerStopped, "computer_stopped"),
        (CutOff::UserSignedOut, "user_signed_out"),
    ] {
        assert_eq!(serde_json::to_value(of).unwrap(), serde_json::json!(word));
        for work in [StageWork::Agent, StageWork::Command] {
            for begun in [true, false] {
                assert_eq!(CutOff::of_words(of.words(work, begun)), Some(of));
            }
        }
    }
    let at_work = CutOff::ComputerStopped.words(StageWork::Agent, true);
    let said = format!("{at_work} Go on.");
    assert_eq!(CutOff::of_words(&said), None, "an agent's own words");
}

#[test]
fn an_observation_round_trips() {
    let exits = [
        Exit::Code { code: 3 },
        Exit::Ended,
        Exit::Gone,
        Exit::Lapsed,
        Exit::NeverOpened,
        Exit::NeverRenewed,
        Exit::Rebooted,
    ];
    for exit in &exits {
        round_trips(exit.clone());
        round_trips(Heard::Exited { exit: exit.clone() });
        round_trips(Observation::Exited { exit: exit.clone() });
    }
    assert_eq!(
        serde_json::to_value(Exit::Code { code: 3 }).unwrap(),
        serde_json::json!({"why": "code", "code": 3})
    );
    assert_eq!(
        serde_json::to_value(Exit::NeverRenewed).unwrap(),
        serde_json::json!({"why": "never_renewed"})
    );
    // An exit by a reboot is written `rebooted` and given in a person's
    // words, as any other exit
    // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    assert_eq!(
        serde_json::to_value(Exit::Rebooted).unwrap(),
        serde_json::json!({"why": "rebooted"})
    );
    assert_eq!(Exit::Rebooted.words(), "exited, the host rebooted");
    round_trips(Observed {
        observation: Observation::Exited {
            exit: Exit::Rebooted,
        },
        at: 1_000,
    });
    for heard in [
        Heard::Nothing,
        Heard::NotYet,
        Heard::Lost {
            why: NO_WATCH.into(),
        },
    ] {
        round_trips(heard);
    }
    assert_eq!(
        serde_json::to_value(Heard::NotYet).unwrap(),
        serde_json::json!({"heard": "not_yet"})
    );
    let working = Observation::Lives {
        doing: Some(Doing::Working),
        said: Some(Said {
            started: Reading::Yes,
            received: Reading::Yes,
            asking: Reading::No,
        }),
    };
    for observation in [
        Observation::ComingUp,
        Observation::lives(),
        working.clone(),
        Observation::Unknown {
            why: "the server does not answer".into(),
        },
    ] {
        round_trips(observation.clone());
        round_trips(Observed {
            observation,
            at: 1_000,
        });
    }
    assert_eq!(
        serde_json::to_value(&working).unwrap(),
        serde_json::json!({
            "is": "lives",
            "doing": "working",
            "said": {"started": "yes", "received": "yes", "asking": "no"},
        })
    );
    assert_eq!(
        serde_json::to_value(Observation::ComingUp).unwrap(),
        serde_json::json!({"is": "coming_up"})
    );
}

/// A start whose agent outlives its close never begun: when a settle
/// first read it not quiet, and when one ended it read quiet, each read
/// back as written and neither written while unset
/// (a-start-holds-room-only-while-its-agent-lives).
#[test]
fn a_start_that_outlives_its_close_round_trips() {
    let unset = held().stages[0].start.clone().unwrap();
    let written = serde_json::to_value(&unset).unwrap();
    assert!(
        written.get("outlives_since").is_none() && written.get("ended_quiet_at").is_none(),
        "neither written while unset: {written}"
    );
    let start = StartHeld {
        outlives_since: Some(300),
        ended_quiet_at: Some(420),
        ..unset
    };
    let written = serde_json::to_value(&start).unwrap();
    assert_eq!(written["outlives_since"], serde_json::json!(300));
    assert_eq!(written["ended_quiet_at"], serde_json::json!(420));
    assert_eq!(serde_json::from_value::<StartHeld>(written).unwrap(), start);
}

/// The seam-contracts spec's scenario "A start with an unanswered open":
/// the terminal's words of an open it did not answer read back as
/// written, and are not written while there are none
/// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
#[test]
fn a_start_whose_open_went_unanswered_round_trips() {
    let answered = held().stages[0].start.clone().unwrap();
    let written = serde_json::to_value(&answered).unwrap();
    assert!(
        written.get("unanswered").is_none(),
        "not written while unset: {written}"
    );
    let start = StartHeld {
        unanswered: Some("the terminal did not answer its open within 10 seconds".into()),
        ..answered
    };
    let written = serde_json::to_value(&start).unwrap();
    assert_eq!(
        written["unanswered"],
        serde_json::json!("the terminal did not answer its open within 10 seconds")
    );
    assert_eq!(serde_json::from_value::<StartHeld>(written).unwrap(), start);
}

/// seam-contracts' round trips of an earlier submission.
#[test]
fn an_earlier_submission_round_trips() {
    let mut state = held();
    state.submission.earlier = vec![
        EarlierSubmission {
            submit: 1,
            id: "5".into(),
            replaced: true,
            verdict: None,
            sent: Some(Revision::new("c5")),
        },
        EarlierSubmission {
            submit: 2,
            id: "6".into(),
            replaced: false,
            verdict: Some(Verdict::Withdrawn),
            sent: None,
        },
    ];
    let end = EndOf::Submission {
        submit: 2,
        verdict: Verdict::Withdrawn,
        earlier: true,
    };
    round_trips(state.clone());
    round_trips(end.clone());

    state.submission.earlier = vec![];
    state.submission.request_read = None;
    state.submission.unanswered = None;
    let none = serde_json::to_value(&state).unwrap();
    for field in ["earlier", "request_read", "unanswered"] {
        assert!(none["submission"].get(field).is_none(), "{none}");
    }
    round_trips(state);

    let last = EndOf::Submission {
        submit: 2,
        verdict: Verdict::Withdrawn,
        earlier: false,
    };
    let written = serde_json::to_value(&last).unwrap();
    assert!(written.get("earlier").is_none(), "{written}");
    assert_eq!(last.key(), end.key(), "the key is the same either way");
    round_trips(last);
}

/// The base's revision that a conflicting submission was tested against,
/// held with its verdict: read back as written, left out where there is
/// none, and given only while the newest submission stands in conflict
/// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
#[test]
fn a_conflicts_revision_is_held() {
    let conflicted = SubmissionHeld {
        due: false,
        ..held().submission
    };
    round_trips(conflicted.clone());
    let revision = Revision::new("m2");
    assert_eq!(conflicted.conflict_revision(), Some(&revision));

    assert_eq!(
        serde_json::to_value(&conflicted).unwrap()["onto"],
        serde_json::json!("m2")
    );
    let unbased = SubmissionHeld {
        onto: None,
        ..conflicted.clone()
    };
    assert_eq!(unbased.conflict_revision(), None, "no revision held");
    assert!(
        serde_json::to_value(&unbased)
            .unwrap()
            .get("onto")
            .is_none(),
        "none is written while there is none"
    );
    round_trips(unbased);

    let failed = SubmissionHeld {
        verdict: Some(Verdict::Failed {
            words: "a check failed".into(),
        }),
        ..conflicted.clone()
    };
    assert_eq!(failed.conflict_revision(), None, "a failed verdict");
    let undecided = SubmissionHeld {
        verdict: None,
        ..conflicted.clone()
    };
    assert_eq!(undecided.conflict_revision(), None, "no verdict");
    let due = SubmissionHeld {
        due: true,
        ..conflicted
    };
    assert_eq!(due.conflict_revision(), None, "a submission due");
}
