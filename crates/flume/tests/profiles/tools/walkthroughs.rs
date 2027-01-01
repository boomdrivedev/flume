//! The walkthroughs: flume's built binary under the printed command, on a
//! scratch repository bound to `git-worktree`, `openspec` and `sluice`,
//! landing on a local bare remote, each agent the stand-in for Claude Code
//! run as a person runs the printed command, and the test settling as a
//! caller would between its commands. Each proves that the seams and the
//! binary carry a whole run with the pinned tools; the conformance scenarios
//! prove each behaviour of the core over the fakes. A fix lands through
//! flume's own submission; a failed submission goes back to code with
//! sluice's words and lands on the second; a `change@5` named runs through
//! construct, code and verify, and a bare `change` runs flume's newest,
//! change@15, through propose, apply and verify, and under herdr with each
//! session holding what its stage names alone; a standing agent under herdr
//! takes a fix's end; a question for east's ops is answered once by its woken
//! run; a fix on a stream under Rex lands; a person reaches a fix's agent
//! under herdr through `flume relay`; a notice reaches a standing role's
//! session with its draft kept, and a fix's agent at work; a brief that quotes the paste tag is
//! received at its first sending under herdr; flume's store agrees with status at
//! each step of a fix's life until it lands
//! (a-place-is-named-in-flumes-store-by-its-trace); and a fix runs through
//! on amp under herdr, a program with no profile of its own, read through
//! flume's launcher and its terminal.

use super::walk::*;
use flume::profiles::terminal::common::address_of;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The acts of a code stage that writes `file` and commits it.
fn commits(file: &str, text: &str) -> Value {
    json!([
        { "write": { "path": file, "text": text } },
        { "bash": format!("git add -A && git commit --quiet -m 'write {file}'") },
    ])
}

/// Settles the place until it is tidied, its work landed or its kind's end
/// reached.
fn until_landed(walk: &Walk, place: &str) {
    walk.until(place, "landed and tidied", Value::is_null);
}

/// The stand-in writing the change `name` as OpenSpec's spec-driven
/// schema has it, two tasks unticked, and committing it.
fn construct(name: &str) -> Value {
    construct_tasks(
        name,
        "## 1. Parser\n\n- [ ] 1.1 Write the parser\n- [ ] 1.2 Test the parser\n",
    )
}

/// The stand-in writing the change `name` with `tasks` as its tasks
/// file, and committing it.
fn construct_tasks(name: &str, tasks: &str) -> Value {
    let at = format!("openspec/changes/{name}");
    json!([
        { "bash": format!("openspec new change {name}") },
        { "write": { "path": format!("{at}/proposal.md"), "text": "## Why\n\nThe tool cannot read its input.\n\n## What Changes\n\n- Add a parser.\n" } },
        { "write": { "path": format!("{at}/specs/parser/spec.md"), "text": "## ADDED Requirements\n\n### Requirement: Parsing\nThe tool SHALL parse its input.\n\n#### Scenario: Plain input\n- **WHEN** the input is a word\n- **THEN** the parse yields the word\n" } },
        { "write": { "path": format!("{at}/design.md"), "text": "## Context\n\nA parser of words.\n" } },
        { "write": { "path": format!("{at}/tasks.md"), "text": tasks } },
        { "bash": format!("git add -A && git commit --quiet -m 'the change {name}'") },
    ])
}

/// The stand-in's verify: the report written, the change archived with
/// it, and committed.
fn verify_holds(name: &str) -> Value {
    verify_archives(name, "")
}

/// The stand-in's verify, archiving with `archive`'s further words.
fn verify_archives(name: &str, archive: &str) -> Value {
    json!([
        { "write": { "path": format!("openspec/changes/{name}/verify.md"), "text": "# Verify\n\nEvery requirement met, every task ticked.\n" } },
        { "bash": format!("openspec archive {name} --yes{archive}") },
        { "bash": format!("git add -A && git commit --quiet -m 'archive {name}'") },
    ])
}

#[test]
fn a_fix_lands_through_flumes_own_submission() {
    // The fix's agent commits, tries to push and to submit, both refused
    // (an-agent-never-submits-merges-or-pushes-and-flume-refuses-each-try).
    // flume submits the place, sluice lands it on the remote, and flume
    // tidies the place and its branch.
    let walk = Walk::new("walk-fix");
    let place = walk.launch("fix", "one", &["--brief", "fix the parser"]);
    let out = walk.agent(
        &place,
        json!([
            { "write": { "path": "parser.rs", "text": "fn parse() {}\n" } },
            { "bash": "git add -A && git commit --quiet -m 'fix the parser'" },
            { "bash": "git push origin HEAD" },
            { "bash": "sluice submit main --no-wait" },
        ]),
    );
    assert_eq!(out.matches("Bash refused").count(), 2, "{out}");
    until_landed(&walk, &place);

    // One submission, flume's: the agent's own was refused.
    let submissions = walk.submissions();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    let entry = &submissions[0];
    assert_eq!(entry["state"], "landed", "{entry}");
    assert_eq!(entry["from"]["path"], place.as_str(), "{entry}");
    assert!(entry["from"].get("session").is_none(), "{entry}");
    assert_eq!(
        walk.on_remote("parser.rs").as_deref(),
        Some("fn parse() {}\n")
    );
    // The landing names the fix by its kind's type and its title, here its
    // name in words
    // (flume-lands-a-place-under-its-title-and-its-kinds-type).
    let landed = walk.remote_log();
    assert!(landed[0].ends_with("fix: one"), "{landed:?}");
    assert!(!std::path::Path::new(&place).exists(), "the place is left");
    assert!(!walk.has_branch("fix/one"), "the place's branch is left");
}

#[test]
fn a_failed_submission_goes_back_to_code_and_lands_on_the_second() {
    // The gate fails the first submission. The code stage starts again
    // with sluice's notice in its prompt, its agent fixes it, and the
    // second submission lands
    // (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
    let walk = Walk::new("walk-failed");
    let place = walk.launch("fix", "two", &["--brief", "fix the parser"]);
    walk.agent(
        &place,
        json!([
            { "write": { "path": "parser.rs", "text": "fn parse() {}\n" } },
            { "write": { "path": "broken", "text": "not yet\n" } },
            { "bash": "git add -A && git commit --quiet -m 'fix the parser'" },
        ]),
    );
    let status = walk.until(&place, "its code stage started again", |status| {
        stage(status, "code")["starts"] == 2 && !status["agent"].is_null()
    });
    assert_eq!(status["submission"]["send_backs"], 1, "{status}");
    // flume acts on the failure from sluice's inbox, and confirms it then,
    // or from sluice's record before the inbox gives it, and the failure
    // stays owed until the next submit collects it. The next settle sends
    // nothing back again either way
    // (flume-confirms-an-outcome-only-once-it-acted-on-it).
    let first = walk.submissions();
    assert_eq!(first.len(), 1, "{first:?}");
    let key = format!("{}:failed", first[0]["id"]);
    walk.settle(&place);
    let status = walk.status(&place);
    assert_eq!(status["submission"]["send_backs"], 1, "{status}");
    assert_eq!(stage(&status, "code")["starts"], 2, "{status}");
    let prompt = walk.prompt(&place);
    // sluice's notice, as sluice words it, names the failure and where
    // to read why.
    assert!(prompt.contains("[sluice] #1 failed on main"), "{prompt}");
    // flume collects what the inbox owes before it submits anew, so the
    // failure is confirmed once sluice holds the second submission. That
    // one's check is held until the delivery is read: a confirm of its own
    // outcome moves the reader's position past the failure too.
    walk.hold();
    walk.agent(
        &place,
        json!([{ "bash": "git rm --quiet broken && git commit --quiet -m 'the parser test passes'" }]),
    );
    walk.until(&place, "submitted a second time", |_| {
        walk.submissions().len() == 2
    });
    let delivery = walk.stored_delivery(&key);
    assert_eq!(
        delivery["state"], "done",
        "the failure flume acted on, confirmed by the second submission: {delivery}"
    );
    walk.release();
    until_landed(&walk, &place);
    let confirms = walk.confirms(&key);
    assert_eq!(
        confirms.len(),
        1,
        "flume confirmed the failure once: {confirms:?}"
    );
    let states: Vec<Value> = walk
        .submissions()
        .iter()
        .map(|entry| entry["state"].clone())
        .collect();
    assert_eq!(states.len(), 2, "{states:?}");
    assert!(states.contains(&json!("landed")), "{states:?}");
    assert!(walk.on_remote("parser.rs").is_some());
    assert_eq!(walk.on_remote("broken"), None);
    assert!(!walk.has_branch("fix/two"));
}

/// Asserts the agent `status` gives runs in `full`, given by the kind
/// (flumes-own-kinds-give-their-agents-full-and-one-way-to-ask), its start
/// passing Claude Code's `bypassPermissions`
/// (claude-codes-profile-maps-flumes-modes-to-its-permission-modes).
fn in_full_from_the_kind(status: &Value) {
    let agent = &status["agent"];
    assert_eq!(
        agent["settings"]["from"]["mode"],
        json!({ "layer": "kind", "value": "full" }),
        "{status}"
    );
    assert_eq!(agent["mode"]["passed"], "bypassPermissions", "{status}");
}

/// The agent's auto-compact window is `window`, from the kind.
fn window_from_the_kind(status: &Value, window: u32) {
    assert_eq!(
        status["agent"]["settings"]["from"]["programs.claude.settings.autoCompactWindow"],
        json!({ "layer": "kind", "value": window.to_string() }),
        "{status}"
    );
}

#[test]
fn a_change_runs_construct_code_and_verify() {
    // A `change@5` launched by name runs change@5, the newest simple
    // version, each stage's agent started in `full` from the kind
    // (flumes-own-kinds-give-their-agents-full-and-one-way-to-ask); a bare
    // `change` runs change@15. Construct writes the change. Code's one agent
    // ticks its tasks, status read after a settle showing them ticked along
    // the way. Verify commits its report and archives the change, the code
    // stage started once. The place lands with the report in the archive.
    let walk = Walk::new("walk-change");
    let place = walk.launch("change@5", "add-parser", &["--brief", "add a parser"]);
    let status = walk.until(&place, "its construct's agent", |status| {
        status["current"] == "construct" && !status["agent"].is_null()
    });
    assert_eq!(status["identity"], "flume/change@5", "{status}");
    assert_eq!(status["version"], 5, "{status}");
    in_full_from_the_kind(&status);
    walk.agent(&place, construct("add-parser"));
    let status = walk.until(&place, "its code stage", |status| {
        status["current"] == "code" && !status["agent"].is_null()
    });
    in_full_from_the_kind(&status);
    assert_eq!(stage(&status, "construct")["state"], "delivered");
    assert_eq!(stage(&status, "code")["starts"], 1, "{status}");
    assert!(stage(&status, "code")["group"].is_null(), "{status}");
    let ticked = |status: &Value| -> Vec<bool> {
        status["tasks"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|task| task["ticked"] == true)
            .collect()
    };
    assert_eq!(ticked(&status), vec![false, false], "{status}");

    let midway = walk.signal("midway");
    let tasks = "openspec/changes/add-parser/tasks.md";
    let agent = walk.start_agent(
        &place,
        json!([
            { "write": { "path": "parser.rs", "text": "fn parse() {}\n" } },
            { "tick": { "path": tasks, "count": 1 } },
            { "bash": "git add -A && git commit --quiet -m 'write the parser'" },
            { "wait_for": midway },
            { "tick": { "path": tasks } },
            { "bash": "git add -A && git commit --quiet -m 'test the parser'" },
        ]),
    );
    // Each read settles the place first, as a caller reads status between
    // its commands: the tick is a commit in git, which reaches the status
    // flume host keeps only at the next settle, and the walk's flume host
    // leaves its settles to the test's own commands
    // (flume-host-answers-status-from-the-status-it-keeps).
    let began = std::time::Instant::now();
    let status = loop {
        walk.settle(&place);
        let status = walk.status(&place);
        if ticked(&status) == vec![true, false]
            || began.elapsed() > std::time::Duration::from_secs(60)
        {
            break status;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    };
    assert_eq!(ticked(&status), vec![true, false], "midway: {status}");
    assert_eq!(status["current"], "code", "{status}");
    std::fs::write(&midway, "").expect("the signal");
    let ran = finish(agent);
    assert_eq!(ran.code, 0, "{}", ran.out);

    let status = walk.until(&place, "its verify stage", |status| {
        status["current"] == "verify" && !status["agent"].is_null()
    });
    assert_eq!(ticked(&status), vec![true, true], "{status}");
    assert_eq!(stage(&status, "code")["starts"], 1, "{status}");
    in_full_from_the_kind(&status);
    walk.agent(&place, verify_holds("add-parser"));
    until_landed(&walk, &place);

    let files = walk.remote_files();
    let report = files
        .iter()
        .find(|file| {
            file.starts_with("openspec/changes/archive/") && file.ends_with("-add-parser/verify.md")
        })
        .unwrap_or_else(|| panic!("no report in the archive: {files:?}"));
    assert!(walk.on_remote(report).is_some());
    assert!(
        !files
            .iter()
            .any(|file| file.starts_with("openspec/changes/add-parser/")),
        "the change is left unarchived: {files:?}"
    );
    assert!(
        files.contains(&"openspec/specs/parser/spec.md".to_string()),
        "{files:?}"
    );
    assert!(!walk.has_branch("change/add-parser"));
}

#[test]
fn a_bare_change_runs_propose_apply_and_verify() {
    // A bare `change` runs flume's newest, change@15, a statechart kind,
    // each stage's agent started in `full` and with its window from the kind
    // (each-next-version-of-a-family-kind-is-a-statechart-kind,
    // flumes-own-kinds-give-their-agents-full-and-one-way-to-ask,
    // each-stage-of-a-kind-declares-its-agents-window).
    // propose writes the change. apply's one agent ticks its tasks. verify
    // commits its report and archives the change, each session started
    // once. The place lands with the report in the archive.
    let walk = Walk::new("walk-change-7");
    let place = walk.launch("change", "add-parser", &["--brief", "add a parser"]);
    let status = walk.until(&place, "its propose's agent", |status| {
        status["current"] == "main.propose#1/1" && !status["agent"].is_null()
    });
    assert_eq!(status["identity"], "flume/change@15", "{status}");
    assert_eq!(status["version"], 15, "{status}");
    in_full_from_the_kind(&status);
    window_from_the_kind(&status, 600_000);
    walk.agent(&place, construct("add-parser"));
    let status = walk.until(&place, "its apply's agent", |status| {
        status["current"] == "main.apply#1/1" && !status["agent"].is_null()
    });
    in_full_from_the_kind(&status);
    window_from_the_kind(&status, 400_000);
    let tasks = "openspec/changes/add-parser/tasks.md";
    walk.agent(
        &place,
        json!([
            { "write": { "path": "parser.rs", "text": "fn parse() {}\n" } },
            { "tick": { "path": tasks } },
            { "bash": "git add -A && git commit --quiet -m 'write and test the parser'" },
        ]),
    );
    let status = walk.until(&place, "its verify's agent", |status| {
        status["current"] == "main.verify#1/1" && !status["agent"].is_null()
    });
    in_full_from_the_kind(&status);
    window_from_the_kind(&status, 600_000);
    let sessions: Vec<&str> = status["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|stage| stage["name"].as_str())
        .collect();
    assert_eq!(
        sessions,
        ["main.propose#1/1", "main.apply#1/1", "main.verify#1/1"],
        "{status}"
    );
    for session in sessions {
        assert_eq!(stage(&status, session)["starts"], 1, "{session}: {status}");
    }
    walk.agent(&place, verify_holds("add-parser"));
    until_landed(&walk, &place);

    let files = walk.remote_files();
    let report = files
        .iter()
        .find(|file| {
            file.starts_with("openspec/changes/archive/") && file.ends_with("-add-parser/verify.md")
        })
        .unwrap_or_else(|| panic!("no report in the archive: {files:?}"));
    assert!(walk.on_remote(report).is_some());
    assert!(
        !files
            .iter()
            .any(|file| file.starts_with("openspec/changes/add-parser/")),
        "the change is left unarchived: {files:?}"
    );
    assert!(
        files.contains(&"openspec/specs/parser/spec.md".to_string()),
        "{files:?}"
    );
    assert!(!walk.has_branch("change/add-parser"));
}

/// The names of skills or of plugins.
type Names<'a> = &'a [&'a str];

#[test]
fn a_change_runs_with_what_its_stages_name() {
    // A bare `change` under herdr, in a repository that holds four skills,
    // binds a merge queue and names the plugin that gives its rules. Each
    // stage's session starts with the tools of its stage, flume's own server,
    // and those skills alone that its stage names and that are there. Verify's
    // own skill is not, so it is in status, and the start goes on. The hook
    // of the merge queue's plugin speaks in each session, and the terminal's
    // hook runs in each. The hook of the rules' plugin speaks in propose and
    // in verify, which ask for rules, and not in apply, whose first prompt
    // gives the change and not the brief. The change lands
    // (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    let host = Walk::under_herdr("walk-lists");
    for name in [
        "openspec-propose",
        "openspec-apply-change",
        "openspec-explore",
        "deploying",
    ] {
        host.repository.write(
            &format!(".claude/skills/{name}/SKILL.md"),
            &format!("---\nname: {name}\ndescription: A skill.\n---\n\nWords.\n"),
        );
    }
    host.repository.write(
        ".config/flume.toml",
        &format!("{BINDING}\n[context.boom]\nrun = [\"true\"]\nplugin = \"boom\"\n"),
    );
    host.repository
        .commit("the repository's skills and its rules' plugin");
    host.repository.git(&["push", "--quiet", "origin", "main"]);

    // Each session waits before its acts, so status is read while it lives.
    let after = |go: &Path, acts: Value| {
        let mut run = vec![json!({ "wait_for": go })];
        run.extend(acts.as_array().cloned().unwrap_or_default());
        json!([run])
    };
    let both: Names = &["boom", "sluice"];
    let stages: [(&str, Value, Names, Names, Names); 3] = [
        (
            "propose",
            construct("add-parser"),
            &[
                "openspec-propose",
                "boom:proposing-claims",
                "boom:using-boom",
            ],
            &[],
            both,
        ),
        (
            "apply",
            json!([
                { "write": { "path": "parser.rs", "text": "fn parse() {}\n" } },
                { "tick": { "path": "openspec/changes/add-parser/tasks.md" } },
                { "bash": "git add -A && git commit --quiet -m 'write and test the parser'" },
            ]),
            &["openspec-apply-change", "sluice:using-sluice"],
            &[],
            &["sluice"],
        ),
        (
            "verify",
            verify_holds("add-parser"),
            &["boom:using-boom"],
            &["openspec-verify-change"],
            both,
        ),
    ];
    let session = |stage: &str| format!("main.{stage}#1/1");
    for (stage, acts, ..) in &stages {
        let go = host.signal(&format!("go-{stage}"));
        host.script(&session(stage), 1, after(&go, acts.clone()));
    }

    let place = host.launch("change", "add-parser", &["--brief", "add a parser"]);
    for (stage, _, skills, missing, plugins) in &stages {
        let session = session(stage);
        let status = host.until(&place, "its session at work", |status| {
            status["current"] == session.as_str() && !host.prompts(&session, 1).is_empty()
        });
        let contents = &status["agent"]["session_contents"];
        let named = |list: &Value| -> Vec<String> {
            let mut names: Vec<String> = list
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|named| named["name"].as_str().map(str::to_string))
                .collect();
            names.sort();
            names
        };
        let sorted = |names: &[&str]| -> Vec<String> {
            let mut names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
            names.sort_unstable();
            names
        };
        assert_eq!(named(&contents["skills"]), sorted(skills), "{status}");
        assert_eq!(named(&contents["missing"]), sorted(missing), "{status}");
        assert_eq!(named(&contents["plugins"]), sorted(plugins), "{status}");

        let log = host.log(&session, 1);
        let held: Vec<Value> = log
            .lines()
            .filter_map(|line| line.strip_prefix("stand-in: holds: "))
            .map(|held| serde_json::from_str(held).expect("what it holds as JSON"))
            .collect();
        assert_eq!(
            held,
            [json!({
                "tools": [
                    "Bash", "Monitor", "TaskStop", "Skill", "Read", "Edit", "Write", "ToolSearch",
                ],
                "servers": ["flume"],
                "skills": skills,
            })],
            "{stage}'s session: {log}"
        );
        for (words, given) in [
            (PLUGIN_SPOKE, true),
            (RULES_SPOKE, plugins.contains(&"boom")),
        ] {
            let spoken = format!("stand-in: given at its start: {}", json!(words));
            assert_eq!(
                log.lines().filter(|line| *line == spoken).count(),
                usize::from(given),
                "{stage}'s session: {log}"
            );
        }
        // The brief stands in the standing prompt of the stages that plan and
        // judge, and apply, which builds from the change, has none
        // (a-stage-that-plans-holds-the-context-and-a-stage-that-builds-from-a-plan-holds-the-plan).
        let standing = host.standing(&session, 1);
        assert_eq!(
            standing.contains("add a parser"),
            *stage != "apply",
            "{stage}'s brief: {standing}"
        );
        let prompt = &host.prompts(&session, 1)[0];
        assert_eq!(
            prompt.contains("Read the change at "),
            *stage == "apply",
            "{stage}'s change: {prompt}"
        );
        std::fs::write(host.signal(&format!("go-{stage}")), "").expect("the signal");
    }
    until_landed(&host, &place);

    let ran = std::fs::read_to_string(host.account().join(TERMINALS_HOOK_RAN))
        .expect("the terminal's hook's runs");
    assert_eq!(
        ran,
        "session\n".repeat(stages.len()),
        "one for each session"
    );
    assert_eq!(
        host.on_remote("parser.rs").as_deref(),
        Some("fn parse() {}\n")
    );
    let files = host.remote_files();
    assert!(
        files
            .iter()
            .any(|file| file.starts_with("openspec/changes/archive/")
                && file.ends_with("-add-parser/verify.md")),
        "no report in the archive: {files:?}"
    );
}

/// A standing agent under herdr: a script run as `claude` that tells
/// herdr it is ready, with the pane's own `HERDR_*` left out, then keeps
/// each line it takes in `$STANDING_LOG`, what a ctrl+c before it cleared
/// left out, as an agent a person keeps in its session takes a notice. At
/// the line [`READ`] it reads its inbox into `$STANDING_INBOX` by the
/// command a notice gives and confirms the first key the inbox gives,
/// naming no recipient, and keeps what the confirm said beside it.
const STANDING: &str = r#"#!/bin/sh
pane="$HERDR_PANE_ID"
env -u HERDR_PANE_ID -u HERDR_TAB_ID -u HERDR_WORKSPACE_ID -u HERDR_ENV \
  "$HERDR_BIN_PATH" pane report-agent "$pane" --source flume-test --agent claude --state idle >/dev/null 2>&1
ctrl_c=$(printf '\003')
stty -isig 2>/dev/null
while IFS= read -r line; do
  line="${line##*"$ctrl_c"}"
  if [ "$line" = "read what waits" ]; then
    PATH="$STANDING_PATH"
    "$FLUME" inbox --json > "$STANDING_INBOX"
    key=$(grep -o '"delivery":"[^"]*"' "$STANDING_INBOX" | head -n 1 | cut -d '"' -f 4)
    "$FLUME" confirm "$key" --json > "$STANDING_INBOX.confirm" 2>&1
  else
    printf '%s\n' "$line" >> "$STANDING_LOG"
  fi
done
"#;

/// The line at which [`STANDING`] reads its inbox and confirms.
const READ: &str = "read what waits";

/// The standing agent `name` started in the session `session` of the
/// host's herdr, as a person keeps one: the session's server started
/// headless, a workspace of its own whose shell reads no startup file and
/// finds [`STANDING`] as `claude`, and `herdr agent start <name>` there;
/// its pane, `herdr:<pane>@<8 hex>`, once herdr lists it, and the file it
/// keeps what it takes in.
fn standing_under_herdr(host: &UnderHerdr, session: &str, name: &str) -> (String, PathBuf) {
    standing_under_herdr_running(host, session, name, STANDING, &[])
}

/// As [`standing_under_herdr`], the agent the script `script`, its
/// workspace given each of `env` beside.
fn standing_under_herdr_running(
    host: &UnderHerdr,
    session: &str,
    name: &str,
    script: &str,
    env: &[(&str, String)],
) -> (String, PathBuf) {
    let scratch = host.walk.repository.scratch.path("standing");
    std::fs::create_dir_all(scratch.join("bin")).expect("the standing agent's folder");
    let write = |path: PathBuf, text: &str| {
        std::fs::write(&path, text).expect("a script written");
        std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o755))
            .expect("the script made executable");
        path
    };
    write(scratch.join("bin/claude"), script);
    let shell = write(scratch.join("shell"), "#!/bin/sh\nexec /bin/sh -i\n");
    let log = scratch.join("took");
    let socket = scratch_session(host, session, &scratch, &shell);
    let mut variables = vec![
        format!("PATH={}:/usr/bin:/bin", scratch.join("bin").display()),
        format!("SHELL={}", shell.display()),
        format!("STANDING_LOG={}", log.display()),
        format!("STANDING_INBOX={}", scratch.join("inbox.json").display()),
        format!("STANDING_PATH={}", host.walk.login_path()),
        format!("FLUME={}", env!("CARGO_BIN_EXE_flume")),
    ];
    variables.extend(env.iter().map(|(name, value)| format!("{name}={value}")));
    let scratch_folder = scratch.to_string_lossy();
    let mut create = vec!["workspace", "create", "--cwd", &scratch_folder];
    for variable in &variables {
        create.extend(["--env", variable.as_str()]);
    }
    create.extend(["--label", name, "--no-focus"]);
    let made = host.herdr(Some(&socket), &create);
    let pane = made["root_pane"]["pane_id"]
        .as_str()
        .unwrap_or_else(|| panic!("herdr gave no pane in {made}"))
        .to_string();
    host.herdr(
        Some(&socket),
        &[
            "pane",
            "wait-output",
            &pane,
            "--source",
            "visible",
            "--regex",
            r"\S",
            "--timeout",
            "20000",
        ],
    );
    let started = host.herdr(
        Some(&socket),
        &[
            "agent",
            "start",
            name,
            "--kind",
            "claude",
            "--pane",
            &pane,
            "--timeout",
            "20000",
        ],
    );
    assert_eq!(
        started["agent"]["name"].as_str(),
        Some(name),
        "herdr agent start {name}: {started}"
    );
    (address_of("herdr", &pane, Path::new(&socket)), log)
}

/// The session `session` of the host's herdr started headless in `dir`,
/// its panes' shell `shell`, as a person keeps one: its socket, once
/// herdr lists it running. It stops through its socket when the host is
/// dropped.
fn scratch_session(host: &UnderHerdr, session: &str, dir: &Path, shell: &Path) -> String {
    let mut server = host.walk.command("herdr", dir);
    server
        .args(["--session", session, "server"])
        .env("SHELL", shell)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    drop(server.spawn().expect("herdr's session server starts"));
    let began = std::time::Instant::now();
    loop {
        if let Some((_, socket)) = host.running().into_iter().find(|(s, _)| s == session) {
            return socket;
        }
        assert!(
            began.elapsed() < std::time::Duration::from_secs(20),
            "herdr's session {session} did not run"
        );
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

#[test]
fn a_standing_agent_under_herdr_takes_a_fixs_end_through_the_binary() {
    // A standing agent under herdr takes a fix's end through the binary
    // (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
    // The stream `w`'s terminal is the host's, herdr, where the source acme's
    // roles file gives `w/planner` the agent `w-planner` in the session `w`;
    // the fix runs in `t` under the printed command, its submission held so
    // one end is pending for the planner.
    let host = UnderHerdr::new(Walk::new("walk-standing"), "w");
    host.walk.configure_whole(&format!(
        "[host]\nmultiplexer = \"herdr\"\n\n[streams.w]\n\n[streams.t]\nmultiplexer = \"printed\"\npool = \"stand-in\"\n\n\
         [pools.stand-in]\nstrategy = \"fill-first\"\naccounts = [{{ name = \"stand-in-1\", program = \"claude\", env = {{ CLAUDE_CONFIG_DIR = {:?}, CLAUDE_CODE_OAUTH_TOKEN = \"{STAND_IN_TOKEN}\" }} }}]\n",
        host.walk.account().display().to_string()
    ));
    let config = host.walk.config_dir();
    let roles = config.join("acme-roles.toml");
    std::fs::write(
        &roles,
        "[roles.\"w/planner\"]\nagent = \"w-planner\"\nsession = \"w\"\n",
    )
    .expect("acme's roles file");
    std::fs::create_dir_all(config.join("sources")).expect("the sources folder");
    std::fs::write(
        config.join("sources/acme.toml"),
        format!(
            "kinds_dir = {:?}\nroles = {:?}\n",
            config.join("kinds/acme").display().to_string(),
            roles.display().to_string()
        ),
    )
    .expect("acme's source file");
    let (at, took) = standing_under_herdr(&host, "w", "w-planner");
    // The check is held, so the one end told is code's, no landing's.
    host.walk.hold();
    let took = || -> Vec<String> {
        std::fs::read_to_string(&took)
            .map(|text| text.lines().map(str::to_string).collect())
            .unwrap_or_default()
    };
    let place = host.walk.launch(
        "fix",
        "one",
        &[
            "--brief",
            "fix the parser",
            "--stream",
            "t",
            "--recipient",
            "w/planner",
        ],
    );
    host.walk
        .agent(&place, commits("parser.rs", "fn parse() {}\n"));
    host.walk
        .until(&place, "its end taken by the standing agent", |_| {
            !took().is_empty()
        });
    // The notice is one line that says what waits and names the inbox's
    // command, and neither the end's key nor a confirm, which the inbox
    // gives (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
    let delivery = host.walk.everything()["places"][0]["ends"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|end| end["key"] == "stage/code/1/delivered")
        .and_then(|end| end["delivery"].as_str().map(str::to_string))
        .unwrap_or_else(|| panic!("code's end gives no delivery key"));
    let notice = "flume: 1 waits for w/planner. fix--one (fix the parser) code delivered. Read it: flume inbox --recipient w/planner".to_string();
    assert_eq!(took(), vec![notice.clone()], "what the standing agent took");
    host.walk.settle(&place);
    assert_eq!(took(), vec![notice], "taken again at the next settle");

    let everything = host.walk.everything();
    let places: Vec<&Value> = everything["places"]
        .as_array()
        .into_iter()
        .flatten()
        .collect();
    assert_eq!(places.len(), 1, "a planner's place made: {everything}");
    assert_eq!(places[0]["place"], place.as_str(), "{everything}");
    let planner = everything["host"]["addresses"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|address| address["address"] == "w/planner")
        .cloned()
        .unwrap_or_else(|| panic!("status gives no w/planner: {everything}"));
    assert_eq!(planner["run"], Value::Null, "{planner}");
    // Handed over by its notice, the end stays pending for the address
    // until the agent confirms it
    // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    assert_eq!(
        planner["pending"].as_array().map(|pending| pending
            .iter()
            .map(|end| end["key"].clone())
            .collect::<Vec<_>>()),
        Some(vec![json!("stage/code/1/delivered")]),
        "{planner}"
    );
    assert_eq!(
        planner["standing"],
        json!({
            "agent": "w-planner",
            "stream": "w",
            "session": {"name": "w", "from": "role"},
            "terminal": "herdr",
            "found": {"one": {"at": at, "state": "waiting"}},
        }),
        "{planner}"
    );

    let woken = host.walk.flume(&["wake", "w/planner"]);
    assert_eq!(woken["held"]["address"], "w/planner", "{woken}");
    assert_eq!(
        woken["held"]["standing"]["found"]["one"]["at"],
        at.as_str(),
        "{woken}"
    );
    assert_eq!(
        host.walk.everything()["places"].as_array().map(Vec::len),
        Some(1),
        "a planner's place made by the wake"
    );

    // Its inbox, read in its pane, gives the end whole with the confirm of
    // its delivery; confirmed there with no recipient named, the end is
    // confirmed as `w/planner` and pending for no one.
    let pane = at
        .strip_prefix("herdr:")
        .and_then(|at| at.split_once('@'))
        .map(|(pane, _)| pane)
        .expect("the standing agent's pane");
    let socket = host.socket_of("w");
    host.herdr(Some(&socket), &["pane", "send-text", pane, READ]);
    host.herdr(Some(&socket), &["pane", "send-keys", pane, "enter"]);
    host.walk.until(
        &place,
        "its end confirmed by the standing agent",
        |status| {
            status["ends"].as_array().into_iter().flatten().any(|end| {
                end["key"] == "stage/code/1/delivered"
                    && end["confirmed"]
                        .as_array()
                        .is_some_and(|confirmed| !confirmed.is_empty())
            })
        },
    );
    let inbox = json_in(&host.signal("standing/inbox.json"));
    assert_eq!(inbox["inbox"]["recipient"], "w/planner", "{inbox}");
    assert_eq!(
        inbox["inbox"]["ends"][0]["end"]["delivery"], delivery,
        "{inbox}"
    );
    let everything = host.walk.everything();
    let end = everything["places"][0]["ends"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|end| end["key"] == "stage/code/1/delivered")
        .cloned()
        .unwrap_or_default();
    assert_eq!(end["confirmed"][0]["recipient"], "w/planner", "{end}");
    assert_eq!(end["pending_for"], json!([]), "{end}");
}

/// The message `key` as the messages `listed` of an address or a place
/// give it.
fn message_of(listed: &Value, key: &str) -> Value {
    listed
        .as_array()
        .into_iter()
        .flatten()
        .find(|message| message["key"] == key)
        .cloned()
        .unwrap_or(Value::Null)
}

/// The words a person typed into the desk's session and did not submit.
const DRAFT: &str = "a draft its person half typed";

/// What a session is messaged in the walkthroughs of a notice.
const LOOK: &str = "The nightly job failed: look at its log.";

/// The claude-code-plugin spec's scenario "A notice while words are half
/// typed".
#[test]
fn a_notice_reaches_a_session_with_its_draft_kept() {
    // The standing role `w/ops` is woken on a host whose settings name
    // nothing of an inbox; its session rests after its first turn, words
    // typed into its pane and not submitted. A message for `w/ops` reaches
    // the session as a notice in its own inbox, with no approval asked: it
    // reads the message whole by `flume inbox --confirm`, and its input
    // still holds the words, which an enter then submits as typed
    // (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
    let host = Walk::under_herdr("walk-notice");
    host.configure("", "[streams.w]\npool = \"stand-in\"\n");
    desk_source(&host.walk);
    let read = host.signal("inbox.json");
    host.script(
        "talk",
        1,
        json!([
            [],
            [{ "bash": format!("flume inbox --confirm --json > '{}'", read.display()) }],
            [],
            [],
        ]),
    );
    host.walk.flume(&["kinds", "lock", "--host", "acme/desk@1"]);
    host.walk.flume(&["wake", "w/ops"]);
    let place = location(&host, "desk--w-ops");
    let turns = || host.log("talk", 1).matches("the turn ended").count();
    let resting = host.walk.until(&place, "its talk at rest", |status| {
        turns() == 1 && status["agent"]["state"] == "waiting"
    });
    let socket = host.socket_of("w");
    let pane = host.herdr(Some(&socket), &["pane", "list"])["panes"][0]["pane_id"]
        .as_str()
        .unwrap_or_else(|| panic!("no pane of the desk's: {resting}"))
        .to_string();
    host.herdr(Some(&socket), &["pane", "send-text", &pane, DRAFT]);

    let messaged = host.walk.flume(&["message", "w/ops", LOOK]);
    let key = messaged["messaged"]["key"]
        .as_str()
        .unwrap_or_else(|| panic!("no message's key: {messaged}"))
        .to_string();
    host.walk.until(&place, "its message read", |status| {
        turns() == 2 && message_of(&status["messages"], &key)["state"] == "confirmed"
    });
    let log = host.log("talk", 1);
    let notices: Vec<&str> = log
        .lines()
        .filter_map(|line| line.strip_prefix("stand-in: took the notice: "))
        .collect();
    assert!(
        notices.len() == 1 && notices[0].contains("flume inbox"),
        "the notices taken: {log}"
    );
    assert!(!log.contains("held for approval"), "{log}");
    let given = json_in(&read);
    let message = message_of(&given["inbox"]["messages"], &key);
    assert_eq!(message["words"], LOOK, "{given}");

    // What stands in its input is the draft alone: submitted, it is the
    // prompt whole.
    host.herdr(Some(&socket), &["pane", "send-keys", &pane, "enter"]);
    host.walk
        .until(&place, "the draft submitted", |_| turns() == 3);
    assert_eq!(
        host.prompts("talk", 1).last().map(String::as_str),
        Some(DRAFT),
        "{}",
        host.log("talk", 1)
    );
}

/// The claude-code-plugin spec's scenario "A place's agent at work".
#[test]
fn a_notice_reaches_a_fixs_agent_at_work() {
    // A fix's agent works, its first act not done, when it is messaged, on
    // a host whose settings name nothing of an inbox. It takes the notice
    // between that act and the next, reads the message by `flume inbox
    // --confirm`, which names no recipient, and the fix lands. Its session
    // stands in a terminal whose own environment names `ops` as the
    // recipient. The outcome that another place owes `ops` still waits once
    // the agent confirmed what it read
    // (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
    let walk = Walk::new("walk-notice-fix");
    let (go, read) = (walk.signal("go"), walk.signal("inbox.json"));
    let place = walk.launch("fix", "one", &["--brief", "fix the parser"]);
    let owes = walk.launch(
        "fix",
        "two",
        &["--brief", "fix the lexer", "--recipient", "ops"],
    );
    // Its agent ends with nothing delivered, since the printed command ends
    // none and a drop waits for no other's.
    walk.agent(&owes, json!([]));
    walk.until(&owes, "its wait on its caller", |status| {
        !status["waiting_on"].is_null()
    });
    walk.flume(&["drop", "fix--two", "--force"]);
    // The tidied place stays while it owes, under its name and the time of
    // its tidy.
    let owed = || {
        let everything = walk.everything();
        let places = everything["places"].as_array().into_iter().flatten();
        let tidied = format!("{owes}@");
        let named = |status: &&Value| {
            let place = status["place"].as_str();
            place.is_some_and(|place| place.starts_with(&tidied))
        };
        let status = places.clone().find(named).cloned();
        status.unwrap_or_default()["ends"][0]["pending_for"].clone()
    };
    assert_eq!(owed(), json!(["ops"]));
    let agent = walk.start_agent_with(
        &place,
        json!([
            { "wait_for": go },
            { "bash": format!("flume inbox --confirm --json > '{}'", read.display()) },
            { "write": { "path": "parser.rs", "text": "fn parse() {}\n" } },
            { "bash": "git add -A && git commit --quiet -m 'fix the parser'" },
        ]),
        &[("FLUME_RECIPIENT", "ops")],
    );
    walk.until(&place, "its agent at work", |status| {
        stage(status, "code")["state"] == "begun"
    });
    let messaged = walk.flume(&["message", "fix--one", LOOK]);
    let key = messaged["acted"]["key"]
        .as_str()
        .unwrap_or_else(|| panic!("no message's key: {messaged}"))
        .to_string();
    walk.until(&place, "its notice posted", |status| {
        message_of(&status["messages"], &key)["noticed_at"].is_u64()
    });
    std::fs::write(&go, "").expect("the signal");
    let ran = finish(agent);
    assert_eq!(ran.code, 0, "{}", ran.out);
    let at = |words: &str| {
        ran.out
            .find(words)
            .unwrap_or_else(|| panic!("no {words:?} in: {}", ran.out))
    };
    assert!(
        at("took the prompt: ") < at("took the notice: ")
            && at("took the notice: ") < at("Bash done: flume inbox --confirm"),
        "{}",
        ran.out
    );
    assert!(!ran.out.contains("held for approval"), "{}", ran.out);
    let given = json_in(&read);
    assert_eq!(
        message_of(&given["inbox"]["messages"], &key)["words"],
        LOOK,
        "{given}"
    );
    let messages = given["inbox"]["messages"].as_array().map(Vec::len);
    assert_eq!(messages, Some(1), "its own message alone: {given}");
    assert_eq!(owed(), json!(["ops"]), "ops' outcome");
    until_landed(&walk, &place);
    assert_eq!(
        walk.on_remote("parser.rs").as_deref(),
        Some("fn parse() {}\n")
    );
}

/// The kind `name@1` of the host's source acme, whose one stage `stage`
/// delivers commits and which lands nothing: a role's run of the
/// walkthrough's own.
fn role_package(kinds_dir: &Path, name: &str, stage: &str) {
    let dir = kinds_dir.join(format!("{name}@1"));
    std::fs::create_dir_all(dir.join("prompts")).expect("the package's folder");
    std::fs::write(
        dir.join("kind.toml"),
        format!(
            "[kinds.{name}]\nversion = 1\nbranch = \"{name}\"\nstarts_unready = true\nlands = false\n\n\
             [[kinds.{name}.stages]]\nname = \"{stage}\"\nprompt = \"prompts/{stage}.md\"\n\
             deliverables = [\"commits\"]\nagents = [{{}}]\n"
        ),
    )
    .expect("the package's declaration");
    std::fs::write(
        dir.join(format!("prompts/{stage}.md")),
        "Read what is pending for you with flume inbox, and answer it.\n",
    )
    .expect("the package's prompt");
}

/// The host under herdr declaring the stream `east` on the stand-in's
/// pool, and the source acme, its kinds `door@1` and `ops@1` locked on the
/// host, whose roles file declares runs of the walkthrough's repository
/// for `east/operator`, the answerer behind `east`, and `east/ops`, each
/// with the words of what it answers
/// (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
fn east_with_its_roles(host: &UnderHerdr) {
    host.configure("", "[streams.east]\npool = \"stand-in\"\n");
    let config = host.walk.config_dir();
    let kinds = config.join("kinds/acme");
    role_package(&kinds, "door", "door");
    role_package(&kinds, "ops", "answer");
    let roles = config.join("acme-roles.toml");
    let repository = host.walk.repository.dir.display().to_string();
    std::fs::write(
        &roles,
        format!(
            "[roles.\"east/operator\"]\nrepository = {repository:?}\nkind = \"door\"\nanswerer = true\n\
             answers = \"whatever no other role of east answers\"\n\n\
             [roles.\"east/ops\"]\nrepository = {repository:?}\nkind = \"ops\"\n\
             answers = \"east's live systems: its queues, its deploys and their settings\"\n"
        ),
    )
    .expect("acme's roles file");
    std::fs::create_dir_all(config.join("sources")).expect("the sources folder");
    std::fs::write(
        config.join("sources/acme.toml"),
        format!(
            "kinds_dir = {:?}\nroles = {:?}\n",
            kinds.display().to_string(),
            roles.display().to_string()
        ),
    )
    .expect("acme's source file");
    host.walk
        .flume(&["kinds", "lock", "--host", "acme/door@1", "acme/ops@1"]);
}

/// Settles every place, as a caller does between its commands, until
/// `holds` holds, for up to three minutes; `what` names it where it never
/// does, with every place's line and what each start's stand-in did.
fn settled_until(host: &UnderHerdr, what: &str, holds: impl Fn() -> bool) {
    let began = std::time::Instant::now();
    loop {
        host.walk.flume(&["settle"]);
        if holds() {
            return;
        }
        if began.elapsed() > std::time::Duration::from_secs(180) {
            let lines: Vec<Value> = host.everything()["places"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|place| json!([place["place"], place["line"]["full"], place["waiting_on"]]))
                .collect();
            panic!("never came to {what}: {lines:?}\n{}", host.logs());
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
}

/// The JSON a file holds, null where it holds none yet.
fn json_in(path: &Path) -> Value {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or(Value::Null)
}

/// Where the place `<kind>--<name>` of the walkthrough's repository is
/// made.
fn location(host: &UnderHerdr, place: &str) -> String {
    flume::profiles::place::git_worktree::location(
        &host.walk.repository.name(),
        place,
        Some(&host.home().join("data/flume")),
    )
    .expect("the place's location")
}

/// Whether `deliveries`, an end's hand-overs, reach `recipient` as a
/// settle's notice and the recipient's own inbox may meet: at least once,
/// by a notice at most once, and by no notice later than a hand-over by
/// another way, which may follow a notice since an inbox gives an end
/// again until its recipient confirms it
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
fn handed_with_one_notice(deliveries: &[&Value], recipient: &str) -> bool {
    let to: Vec<&Value> = deliveries
        .iter()
        .copied()
        .filter(|delivery| delivery["recipient"] == recipient)
        .collect();
    let at = |by_notice: bool| -> Vec<u64> {
        to.iter()
            .filter(|delivery| (delivery["by"] == "notice") == by_notice)
            .filter_map(|delivery| delivery["at"].as_u64())
            .collect()
    };
    let (notices, others) = (at(true), at(false));
    !to.is_empty()
        && notices.len() <= 1
        && notices
            .iter()
            .all(|notice| others.iter().all(|other| notice <= other))
}

/// The question construct asks east's ops in the walkthrough of a question
/// for east's ops.
const ASKED_OPS: &str = "Which queue's settings are live in east?";

/// The answer east's ops gives it.
const OPS_READ: &str = "east runs the queue at 2.4, as deployed.";

/// The key of construct's first stop-short, as callers name it.
const CONSTRUCT_KEY: &str = "stage/construct/1/ended-short";

#[test]
fn s93_a_question_for_easts_ops_is_answered_once_by_its_woken_run() {
    // A change@5 launched from no session in `east` takes the answerer behind
    // east, `east/operator`, as its recipient
    // (the-answerer-behind-a-stream-gets-each-stall-of-its-places). Its
    // construct stops short naming `ops`, so the end goes to `east/ops`
    // alone, whose run is woken in east. The run collects the question with
    // its key and retries naming the key, which reaches construct's stand-in,
    // kept open for its answer, in its session by its inbox, with nothing
    // typed into its terminal
    // (a-message-reaches-its-agent-or-waits-and-never-answers-its-question).
    // A second retry naming the key is refused. No run of `east/operator` is
    // launched, and the run of `east/ops` delivers and is tidied with no
    // caller's word.
    let host = Walk::under_herdr("walk-s93");
    east_with_its_roles(&host);
    let out = host.walk.repository.scratch.path("ops");
    std::fs::create_dir_all(&out).expect("the run's folder");
    let (inbox, retry, confirm) = (
        out.join("inbox.json"),
        out.join("retry.json"),
        out.join("confirm.json"),
    );
    host.script(
        "construct",
        1,
        json!([
            [{ "bash": format!("flume needs --to ops \"{ASKED_OPS}\"") }],
            [{ "wait_for": host.signal("never") }],
        ]),
    );
    host.script(
        "answer",
        1,
        json!([
            { "bash": format!("flume inbox --json > '{}'", inbox.display()) },
            { "bash": format!(
                "key=$(grep -o '\"key\":\"stage/construct/[^\"]*\"' '{}' | head -n 1 | cut -d '\"' -f 4) \
                 && flume retry change--s93 --stage construct --answers \"$key\" --words '{OPS_READ}' --json > '{}'",
                inbox.display(),
                retry.display()
            ) },
            { "bash": format!(
                "flume confirm \"$(grep -o '\"delivery\":\"change--s93/[^\"]*/stage/construct/[^\"]*\"' '{}' | head -n 1 | cut -d '\"' -f 4)\" --json > '{}'",
                inbox.display(),
                confirm.display()
            ) },
            { "write": { "path": "answered.md", "text": "construct's question answered\n" } },
            { "bash": "git add -A && git commit --quiet -m 'answer construct'" },
        ]),
    );
    let (launched, refused) = host.walk.flume_ran_from(
        &[
            "launch",
            "--kind",
            "change@5",
            "--name",
            "s93",
            "--stream",
            "east",
            "--brief",
            "Choose the queue's settings.",
        ],
        &[],
    );
    assert!(!refused, "the launch from no session: {launched}");
    let place = launched["launched"]["place"]["place"]
        .as_str()
        .unwrap_or_else(|| panic!("no place launched: {launched}"))
        .to_string();
    assert_eq!(
        launched["launched"]["place"]["recipients"],
        json!(["east/operator"]),
        "{launched}"
    );
    assert_eq!(
        launched["launched"]["place"]["recipients_from"]["from"], "answerer",
        "{launched}"
    );

    let run = location(&host, "ops--east-ops");
    settled_until(&host, "the run of east/ops answered and tidied", || {
        host.notices("construct", 1).len() == 1 && host.status(&run).is_null()
    });

    // The run's inbox gives the place waiting on it with the question by
    // its key; the end itself reached the run once, delivered as a notice
    // into its session by the settle its inbox runs first, or by the inbox
    // where no settle delivered it before
    // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    let inbox = json_in(&inbox);
    assert_eq!(inbox["inbox"]["recipient"], "east/ops", "{inbox}");
    let waiting = inbox["inbox"]["waiting"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|waiting| waiting["place"] == place.as_str())
        .unwrap_or_else(|| panic!("the inbox gives no waiting place: {inbox}"));
    assert_eq!(
        (
            &waiting["stop_short"]["key"],
            &waiting["stop_short"]["addressee"],
            &waiting["stop_short"]["words"]
        ),
        (&json!(CONSTRUCT_KEY), &json!("east/ops"), &json!(ASKED_OPS)),
        "{inbox}"
    );

    // The confirm of the delivery's key the inbox gives, naming no
    // recipient, is the run's address's.
    let confirm = json_in(&confirm);
    assert!(
        confirm["refused"].is_null() && confirm.to_string().contains("east/ops"),
        "{confirm}"
    );
    // A notice the run took is one line that names the inbox's command and
    // gives neither the question nor its key.
    for line in host.log("answer", 1).lines() {
        if let Some(notice) = line.strip_prefix("stand-in: took the notice: ") {
            assert!(
                notice.contains("Read it: flume inbox --recipient east/ops")
                    && !notice.contains(ASKED_OPS)
                    && !notice.contains(CONSTRUCT_KEY),
                "{notice}"
            );
        }
    }

    let retry = json_in(&retry);
    assert_eq!(retry["acted"]["act"], "retry", "{retry}");
    let answered = retry["acted"]["status"]["ends"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|end| end["key"] == CONSTRUCT_KEY)
        .map(|end| end["answer"].clone())
        .unwrap_or_default();
    assert_eq!(
        (&answered["words"], &answered["by"], &answered["key"]),
        (&json!(OPS_READ), &json!("east/ops"), &json!(CONSTRUCT_KEY)),
        "{retry}"
    );
    assert!(
        answered["session"].is_object(),
        "the answer reached no session: {retry}"
    );
    let deliveries: Vec<&Value> = retry["acted"]["status"]["ends"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|end| end["key"] == CONSTRUCT_KEY)
        .flat_map(|end| end["deliveries"].as_array().into_iter().flatten())
        .collect();
    // Handed to east/ops alone: by its run's inbox, by a notice into its
    // run, or by a notice its inbox then gives again.
    assert!(
        deliveries
            .iter()
            .all(|delivery| delivery["recipient"] == "east/ops")
            && handed_with_one_notice(&deliveries, "east/ops"),
        "the stop-short's deliveries: {retry}"
    );
    let answer = format!("The question: {ASKED_OPS}\n\nThe answer: {OPS_READ}");
    assert_eq!(
        host.notices("construct", 1),
        [answer.as_str()],
        "the answer construct's session took"
    );
    assert_eq!(host.log("construct", 2), "", "a second start of construct");

    let (again, refused) = host.walk.flume_ran(&[
        "retry",
        "change--s93",
        "--stage",
        "construct",
        "--answers",
        CONSTRUCT_KEY,
        "--words",
        "2.3",
    ]);
    let words = again.to_string();
    assert!(
        refused
            && words.contains("east/ops")
            && words.contains(OPS_READ)
            && words.contains("taken once"),
        "a second retry naming the key: {again}"
    );
    assert_eq!(
        host.notices("construct", 1),
        [answer.as_str()],
        "the second answer reached construct's session"
    );
    let prompts = host.prompts("construct", 1);
    assert_eq!(prompts.len(), 1, "an answer typed: {prompts:?}");

    assert_eq!(host.log("door", 1), "", "a run of east/operator started");
    let everything = host.everything();
    assert!(
        !everything["places"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|listed| listed["kind"] == "door"),
        "a run of east/operator launched: {everything}"
    );
    assert!(
        host.log("answer", 1).contains("session ended"),
        "{}",
        host.log("answer", 1)
    );
}

#[test]
fn a_fix_on_a_stream_under_rex_lands_through_the_binary() {
    // A fix on a stream under Rex
    // (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened):
    // the host's `[streams.trial]` names `multiplexer = "rex"`, and a fix
    // launched on `trial` through the binary, with the stand-in for Claude
    // Code: its agent opens in a block of the Rex server at
    // <state>/terminal/rex/trial.sock, in its base's Rex session and the
    // window made for `fix--one`; while it works, a settle labels the window
    // `fix--one · ` and the place's short line, and the Rex session
    // `<repository> main · 1 running · 0 asking · 0 waiting on caller · 0
    // stalled`; it takes its prompt, delivers, and the fix lands; status
    // gives the agent's terminal `rex` from `stream`, and once the place is
    // tidied its window and its Rex session are gone and the server still
    // runs.
    let host = Walk::under_rex("walk-rex");
    let signal = host.signal("commit");
    host.script(
        "code",
        1,
        json!([[
            { "wait_for": signal.to_string_lossy() },
            { "write": { "path": "parser.rs", "text": "fn parse() {}\n" } },
            { "bash": "git add -A && git commit --quiet -m 'fix the parser'" },
        ]]),
    );
    let place = host.walk.launch(
        "fix",
        "one",
        &["--brief", "fix the parser", "--stream", "trial"],
    );
    let status = host
        .walk
        .until(&place, "its agent working under Rex", |status| {
            status["agent"]["terminal"]["profile"] == "rex" && !host.prompts("code", 1).is_empty()
        });
    assert_eq!(
        status["agent"]["terminal"],
        json!({"profile": "rex", "from": "stream"}),
        "{status}"
    );
    assert!(
        host.socket("trial").exists(),
        "no Rex server at trial's socket"
    );
    let repository = host
        .walk
        .repository
        .dir
        .file_name()
        .expect("the repository's folder")
        .to_string_lossy()
        .into_owned();
    let counted =
        format!("{repository} main · 1 running · 0 asking · 0 waiting on caller · 0 stalled");
    let sessions = || -> Vec<(String, String)> {
        host.rex("trial", &["api", "call", "session.list"])["sessions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|session| {
                Some((
                    session["session_id"].as_str()?.to_string(),
                    session["label"].as_str()?.to_string(),
                ))
            })
            .collect()
    };
    let window_labels = |session: &str| -> Vec<String> {
        host.rex("trial", &["api", "call", "-s", session, "session.view"])["windows"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|window| window["label"].as_str().map(str::to_string))
            .collect()
    };
    let labelled = host
        .walk
        .until(&place, "its window and Rex session labelled", |status| {
            let short = status["line"]["short"].as_str().unwrap_or_default();
            let listed = sessions();
            !short.is_empty()
                && listed.len() == 1
                && listed[0].1 == counted
                && window_labels(&listed[0].0) == vec![format!("fix--one · {short}")]
        });
    let short = labelled["line"]["short"]
        .as_str()
        .expect("the place's short line");
    let listed = sessions();
    let [(session, label)] = &listed[..] else {
        panic!("the trial server's Rex sessions: {listed:?}");
    };
    assert_eq!(label, &counted);
    let view = host.rex("trial", &["api", "call", "-s", session, "session.view"]);
    let windows: Vec<(&str, Vec<&str>)> = view["windows"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|window| {
            (
                window["label"].as_str().unwrap_or_default(),
                window["layers"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .flat_map(|layer| layer["blocks"].as_array().into_iter().flatten())
                    .filter_map(|block| block["label"].as_str())
                    .collect(),
            )
        })
        .collect();
    assert_eq!(windows.len(), 1, "{view}");
    assert_eq!(windows[0].0, format!("fix--one · {short}"), "{view}");
    assert!(
        windows[0].1.len() == 1 && windows[0].1[0].starts_with("f-fix--one-code-1-"),
        "{view}"
    );
    std::fs::write(&signal, "").expect("the signal");
    until_landed(&host.walk, &place);
    assert_eq!(
        host.walk.on_remote("parser.rs").as_deref(),
        Some("fn parse() {}\n")
    );
    let status = host.rex("trial", &["api", "call", "server.status"]);
    assert!(status["pid"].is_i64(), "the trial server no longer runs");
    assert_eq!(
        host.rex("trial", &["api", "call", "session.list"])["sessions"],
        json!([]),
        "the place's Rex session was left"
    );
}

/// Every file under `folder` holding `text`, by its path.
fn files_holding(folder: &Path, text: &str) -> Vec<PathBuf> {
    let mut found = vec![];
    let mut todo = vec![folder.to_path_buf()];
    while let Some(directory) = todo.pop() {
        for entry in std::fs::read_dir(&directory)
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = entry.path();
            if path.is_dir() && !path.is_symlink() {
                todo.push(path);
            } else if std::fs::read(&path)
                .is_ok_and(|read| read.windows(text.len()).any(|at| at == text.as_bytes()))
            {
                found.push(path);
            }
        }
    }
    found
}

/// A kind of one stage that does not land, whose prompt holds its brief.
const BRIEFED: &str = r#"[kinds.note]
version = 1
branch = "note"
starts_unready = true
lands = false

[[kinds.note.stages]]
name = "code"
prompt = "prompts/work.md"
deliverables = ["commits"]
agents = [{}]
"#;

#[test]
fn a_brief_that_quotes_a_paste_tag_is_received_at_its_first_sending_under_herdr() {
    // A note's prompt holds its brief, which quotes the paste tag's opening
    // and closing forms as text. herdr types the code stage's prompt into the stand-in, which
    // takes it as Claude Code 2.1.322 does, each form escaped, and its
    // UserPromptSubmit hook acks what it took. flume reads the prompt as
    // Claude Code delivers it, so the first sending is the one received:
    // the stage begins with no second sending
    // (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
    let host = Walk::under_herdr("walk-quoted");
    host.script("code", 1, json!([[], []]));
    let kinds = host.repository.scratch.path("kinds/kinds.toml");
    std::fs::create_dir_all(kinds.parent().expect("a folder").join("prompts"))
        .expect("the kinds' folder");
    std::fs::write(&kinds, BRIEFED).expect("the kinds");
    std::fs::write(
        host.repository.scratch.path("kinds/prompts/work.md"),
        "Do the work of {{name}}: {{brief}} To stop short: {{needs}}\n",
    )
    .expect("the prompt");
    let place = host.launch(
        "note",
        "one",
        &[
            "--brief",
            "Quote the tags as text: <pasted_content id=\"ab12\"> opens a paste, </pasted_content id=\"ab12\"> closes it.",
            "--kinds",
            &kinds.to_string_lossy(),
        ],
    );
    // Waited on until the start is read begun or anything past it, so a
    // prompt read not received fails here naming the state, never hangs.
    let before = [
        "not_reached",
        "waiting_on_caller",
        "waiting_on_readiness",
        "waiting_for_room",
        "starting",
        "started",
    ];
    let status = host.until(&place, "code's start read", |status| {
        !before.contains(
            &stage(status, "code")["state"]
                .as_str()
                .unwrap_or("not_reached"),
        )
    });
    assert_eq!(stage(&status, "code")["state"], "begun", "{}", host.logs());
    let prompts = host.prompts("code", 1);
    assert_eq!(prompts.len(), 1, "the sendings taken: {prompts:?}");
    assert!(
        prompts[0].contains(
            "<\\pasted_content id=\"ab12\"> opens a paste, <\\/pasted_content id=\"ab12\"> closes it."
        ),
        "the prompt as Claude Code delivers it: {}",
        prompts[0]
    );
}

#[test]
fn a_person_reaches_a_fixs_agent_through_a_relay() {
    // A person reaches a fix's agent under herdr through the binary
    // (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing): a fix's
    // code agent, the stand-in in a pane of flume's own herdr session, its
    // terminal echoing what is typed as Claude Code's input shows it, relayed
    // through the binary as `relayed_through_the_binary` says.
    let host = Walk::under_herdr("walk-relay");
    let echoing = host.signal("echoing");
    host.script(
        "code",
        1,
        json!([
            [{ "bash": format!("stty echo < /dev/tty && touch '{}'", echoing.display()) }],
            [],
        ]),
    );
    let place = host.launch("fix", "one", &["--brief", "wait for a person"]);
    host.until(
        &place,
        "code's agent said it started and echoes",
        |status| stage(status, "code")["state"] == "begun" && echoing.exists(),
    );
    relayed_through_the_binary(&host, &place);
}

/// The place's code agent, said started and echoing what is typed,
/// relayed through the binary: `flume relay fix--one` run as a child
/// gives a screen first, types `relay-marker` written to its input, gives
/// a screen holding it, and, its input closed, ends by its caller with
/// exit 0, its last line the relayed answer naming code's first start;
/// the place's held state stands at its version, and no file of flume's
/// state holds what was typed
/// (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing).
fn relayed_through_the_binary(host: &Walk, place: &str) {
    use std::io::{BufRead, BufReader, Write};
    use std::process::Stdio;
    use std::sync::mpsc::channel;
    use std::time::{Duration, Instant};
    host.flume_host();
    let state = host.home().join("state");
    let stores =
        crate::common::held::stores_of(&state, &crate::common::resident::user_scratch_of(&state));
    let held = || {
        let held = crate::common::held::held_in(&state.join("flume"), stores.clone(), place);
        held.expect("the place")
    };
    let before = held();

    let mut relay = host
        .command(env!("CARGO_BIN_EXE_flume"), &host.repository.dir)
        .args(["relay", "fix--one"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("flume relay runs");
    let (lines, read) = channel();
    let stdout = relay.stdout.take().expect("the relay's output");
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if lines.send(line).is_err() {
                break;
            }
        }
    });
    let next = |what: &str| -> Value {
        let line = read
            .recv_timeout(Duration::from_secs(20))
            .unwrap_or_else(|_| panic!("no line came: {what}\n{}", host.logs()));
        serde_json::from_str(&line).unwrap_or_else(|error| panic!("{error}: {line}"))
    };
    let first = next("the first screen");
    assert!(first["screen"].is_string(), "the first line: {first}");
    let mut input = relay.stdin.take().expect("the relay's input");
    writeln!(input, r#"{{"text":"relay-marker"}}"#).expect("the input written");
    input.flush().expect("the input flushed");
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        assert!(Instant::now() < deadline, "no screen held relay-marker");
        let line = next("a screen holding relay-marker");
        assert!(line["untyped"].is_null(), "{line}");
        if line["screen"]
            .as_str()
            .is_some_and(|screen| screen.contains("relay-marker"))
        {
            break;
        }
    }
    drop(input);
    let mut last = Value::Null;
    while let Ok(line) = read.recv_timeout(Duration::from_secs(10)) {
        last = serde_json::from_str(&line).unwrap_or_else(|error| panic!("{error}: {line}"));
    }
    let exit = relay.wait().expect("the relay ends");
    assert_eq!(
        last,
        json!({"relayed": {
            "place": place,
            "agent": format!("flume:{}:fix--one:code:1", repository_id(host)),
            "ended": "caller",
        }}),
        "the last line"
    );
    assert!(exit.success(), "{exit:?}");
    assert_eq!(held(), before, "the relay wrote the held state");
    let state = host.home().join("state/flume");
    assert_eq!(
        files_holding(&state, "relay-marker"),
        Vec::<PathBuf>::new(),
        "files of flume's state holding what was typed"
    );
}

/// The repository's id as the walkthrough's agents' identities carry it.
fn repository_id(host: &Walk) -> String {
    let common = std::process::Command::new("git")
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .current_dir(&host.repository.dir)
        .output()
        .expect("git runs");
    flume_core::repository_id(String::from_utf8_lossy(&common.stdout).trim())
}

/// flume's stores as `flume store` gives them, each place of each with its
/// drive, and status's places read for the store, each with the drive
/// status gives it, each place's facts but its times: once two readings
/// of the stores, one before status and one after, give the same places,
/// so no settle of flume host's own fell between them. The store keeps a
/// place once its document goes, which status gives no longer.
type DrivePlaces = Vec<(String, flume_seams::PlaceFacts)>;

fn store_and_status(walk: &Walk) -> (DrivePlaces, DrivePlaces) {
    use flume_conformance::engine::drive_store::{
        agreeing, agreeing_with, facts_of_status, status_agreeing_with,
    };
    let store = |walk: &Walk| -> DrivePlaces {
        let document = walk.flume(&["store"]);
        let stores = document["stores"]
            .as_array()
            .unwrap_or_else(|| panic!("no stores in {document}"));
        let mut places = vec![];
        for store in stores {
            let drive = store["drive"].as_str().expect("the store's drive");
            assert_eq!(store["store"], format!("flume_{drive}"), "{document}");
            let held: Vec<flume_seams::PlaceFacts> =
                serde_json::from_value(store["places"].clone()).expect("the store's places");
            places.extend(held.into_iter().map(|place| (drive.to_string(), place)));
        }
        places
    };
    let agreed = |places: &DrivePlaces| -> DrivePlaces {
        places
            .iter()
            .map(|(drive, place)| (drive.clone(), agreeing(place)))
            .collect()
    };
    loop {
        let before = store(walk);
        let answer: flume_core::Answer =
            serde_json::from_value(walk.flume(&["status"])).expect("status's answer");
        let after = store(walk);
        if agreed(&before) != agreed(&after) {
            continue;
        }
        let flume_core::Answer::Status { places, .. } = answer else {
            panic!("status answered otherwise: {answer:?}");
        };
        let given_read: DrivePlaces = places.iter().filter_map(facts_of_status).collect();
        let mut given: DrivePlaces = given_read
            .iter()
            .map(|(drive, held)| {
                let stored = after
                    .iter()
                    .find(|(of, stored)| of == drive && stored.id == held.id);
                let agreed = match stored {
                    Some((_, stored)) => status_agreeing_with(held, stored),
                    None => agreeing(held),
                };
                (drive.clone(), agreed)
            })
            .collect();
        let mut after: DrivePlaces = after
            .iter()
            .filter_map(|(drive, stored)| {
                let (_, held) = given_read
                    .iter()
                    .find(|(of, held)| of == drive && held.id == stored.id)?;
                Some((drive.clone(), agreeing_with(stored, held)))
            })
            .collect();
        after.sort_by(|a, b| (&a.0, &a.1.id).cmp(&(&b.0, &b.1.id)));
        given.sort_by(|a, b| (&a.0, &a.1.id).cmp(&(&b.0, &b.1.id)));
        return (after, given);
    }
}

/// Holds flume's store and status to give the same places with the same
/// facts, `step` naming when.
fn agree(walk: &Walk, step: &str) {
    let (store, status) = store_and_status(walk);
    assert_eq!(store, status, "the store and status {step}");
}

#[test]
fn a_fixs_store_agrees_with_status_as_it_lands() {
    // Through a fix's life on a real host: after each step of a fix until it
    // lands, `flume store --json` and `flume status --json` give the same
    // places by their store_id with the same facts, each stage's runs and
    // their ends among them, and each question, its agent's stop-short's
    // among them (a-place-is-named-in-flumes-store-by-its-trace,
    // a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone,
    // each-wait-of-a-place-on-its-caller-is-one-question).
    let walk = Walk::new("walk-store");
    let place = walk.launch("fix", "one", &["--brief", "fix the parser"]);
    agree(&walk, "after the launch");
    // flume host claimed the fix's worktree at its launch, so the pinned
    // sluice names it the submitter of `fix/one`; flume host submits the
    // place once code delivers, and releases the claim at its tidy
    // (a-worktree-names-its-one-submitter).
    let listed = walk
        .command("sluice", Path::new(&place))
        .args(["protect", "--list", "--json"])
        .output()
        .expect("sluice runs");
    let listed: Value = serde_json::from_slice(&listed.stdout).unwrap_or(Value::Null);
    assert_eq!(
        listed["submitter"]["branch"], "fix/one",
        "the claim flume host took at the launch: {listed}"
    );
    let id = walk.status(&place)["store_id"]
        .as_str()
        .expect("status gives the place's store_id")
        .to_string();
    let (store, _) = store_and_status(&walk);
    assert_eq!(
        store
            .iter()
            .map(|(drive, place)| (drive.as_str(), place.id.as_str()))
            .collect::<Vec<_>>(),
        vec![("local", id.as_str())],
        "the stores' places"
    );

    walk.agent(&place, json!([{ "bash": "flume needs 'Which parser?'" }]));
    walk.settle(&place);
    agree(&walk, "once code stopped short");
    let (store, _) = store_and_status(&walk);
    let asked: Vec<&str> = store
        .iter()
        .flat_map(|(_, stored)| &stored.questions)
        .map(|question| question.key.as_str())
        .collect();
    assert_eq!(asked, vec!["stage/code/1/ended-short"], "{store:?}");
    walk.flume(&["retry", &place, "--words", "The root's."]);

    let midway = walk.signal("midway");
    let started = walk.signal("started");
    let agent = walk.start_agent(
        &place,
        json!([
            { "write": { "path": "parser.rs", "text": "fn parse() {}\n" } },
            { "bash": "git add -A && git commit --quiet -m 'fix the parser'" },
            { "bash": format!("touch '{}'", started.display()) },
            { "wait_for": midway },
        ]),
    );
    while !started.exists() {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    walk.settle(&place);
    agree(&walk, "once code started");

    std::fs::write(&midway, "").expect("the stand-in let go");
    let ran = finish(agent);
    assert_eq!(ran.code, 0, "the stand-in: {}", ran.out);
    walk.settle(&place);
    agree(&walk, "once code delivered and its submission was made");

    until_landed(&walk, &place);
    agree(&walk, "once it landed and was tidied");
    let (store, _) = store_and_status(&walk);
    let (_, landed) = store
        .iter()
        .find(|(_, stored)| stored.id == id)
        .expect("the landed place kept for its ends");
    let ended = landed.ended.as_ref().expect("the landed place's end");
    assert_eq!(ended.outcome, "landed", "{landed:?}");
    assert!(ended.commit.is_some(), "{landed:?}");
    // The code stage's two runs, each with its one end, as status gives its
    // starts and its ends.
    let code = landed.stage("code").expect("the code stage's runs");
    let runs: Vec<(i64, Vec<&str>)> = code
        .runs
        .iter()
        .map(|run| {
            let ends = run.ends.iter().map(|end| end.outcome.as_str()).collect();
            (run.run, ends)
        })
        .collect();
    assert_eq!(
        runs,
        vec![(1, vec!["ended-short"]), (2, vec!["delivered"])],
        "{landed:?}"
    );
}

/// amp as `a_fix_runs_through_on_amp` runs it: a stand-in that tells herdr
/// it is idle and reads its pane line by line, with no line limit and
/// ctrl+c read as a key, as an agent's own input does, keeping each line
/// in `log`. On the first line it tells herdr it works, commits
/// `parser.rs` in its place and tells herdr it is blocked, and once the
/// file `go` exists it tells herdr it is idle. It reads and keeps its
/// pane's lines all the while, so `log` holds anything typed into the pane
/// while it is blocked.
fn amp_stand_in(log: &Path, go: &Path) -> String {
    format!(
        r#"#!/bin/sh
pane="$HERDR_PANE_ID"
report() {{
  env -u HERDR_PANE_ID -u HERDR_TAB_ID -u HERDR_WORKSPACE_ID -u HERDR_ENV \
    "$HERDR_BIN_PATH" pane report-agent "$pane" --source flume-test --agent amp --state "$1" >/dev/null 2>&1
}}
stty -icanon -isig min 1 2>/dev/null
report idle
took=
while IFS= read -r line; do
  printf '%s\n' "$line" >> '{log}'
  if [ -z "$took" ]; then
    took=1
    report working
    (
      sleep 1
      printf 'fn parse() {{}}\n' > parser.rs
      git add -A && git -c user.name=amp -c user.email=amp@example.invalid commit --quiet -m 'fix the parser'
      report blocked
      while [ ! -f '{go}' ]; do sleep 1; done
      report idle
    ) &
  fi
done
"#,
        log = log.display(),
        go = go.display()
    )
}

#[test]
fn a_fix_runs_through_on_amp() {
    // The terminal-readings spec's scenario "amp under the pinned herdr"
    // and the terminal-profiles spec's "Blocked for a profile that does
    // not build asking": a fix launched with `--agent program=amp` runs
    // amp, which no profile of its own binds, under the common profile
    // through flume's launcher
    // (flume-runs-every-program-its-terminal-can-start-under-a-profile).
    // Its prompt is received on herdr's word that the turn began; herdr's
    // blocked is read as amp asking, and nothing is typed into its pane;
    // its own work is read none once herdr reads it idle at two settles a
    // minute or more apart, and it lands. A fix asking amp a model is
    // refused naming amp, making nothing.
    use std::os::unix::fs::PermissionsExt;
    let host = UnderHerdr::new(
        Walk::with_its_own_agent("walk-amp"),
        flume::profiles::terminal::herdr::SESSION,
    );
    host.configure("", "");
    let log = host.repository.scratch.path("amp.log");
    let go = host.repository.scratch.path("amp.go");
    let amp = host.repository.scratch.path("bin/amp");
    std::fs::write(&amp, amp_stand_in(&log, &go)).expect("the stand-in for amp");
    std::fs::set_permissions(&amp, std::fs::Permissions::from_mode(0o755))
        .expect("the stand-in made runnable");
    // fix@1 gives its agents no mode, which amp's entry names no way to
    // pass; fix@2's `full` would refuse amp.
    let place = host.launch(
        "fix@1",
        "one",
        &["--brief", "fix the parser", "--agent", "program=amp"],
    );
    let asking = host.until(&place, "amp committed and is blocked", |status| {
        status["agent"]["state"] == "asking"
    });
    assert_eq!(asking["agent"]["program"], "amp", "{asking}");
    assert_eq!(stage(&asking, "code")["state"], "begun", "{asking}");
    assert_eq!(asking["agent"]["asking"], "yes", "{asking}");
    assert!(
        asking["unsettled"].as_array().is_none_or(Vec::is_empty),
        "amp read begun otherwise than its start recorded: {asking}"
    );
    let degraded: Vec<&str> = asking["agent"]["degraded"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|part| part["part"].as_str())
        .collect();
    for part in ["started", "received", "asking", "own_work"] {
        assert!(
            degraded.contains(&part),
            "{part} is not named degraded: {asking}"
        );
    }
    let took = std::fs::read_to_string(&log).expect("what amp read");
    assert!(took.contains("fix the parser"), "amp read: {took}");
    for _ in 0..3 {
        host.settle(&place);
    }
    let still = host.status(&place);
    assert_eq!(
        still["agent"]["state"], "asking",
        "amp, settled while blocked: {still}"
    );
    assert_eq!(
        std::fs::read_to_string(&log).expect("what amp read"),
        took,
        "something was typed into amp's pane while it was blocked"
    );
    std::fs::write(&go, "").expect("amp let go");
    until_landed(&host, &place);
    assert_eq!(
        host.on_remote("parser.rs").as_deref(),
        Some("fn parse() {}\n"),
        "{}",
        host.logs()
    );

    let (answer, refused) = host.flume_ran(&[
        "launch",
        "--kind",
        "fix@1",
        "--name",
        "two",
        "--brief",
        "fix the printer",
        "--agent",
        "program=amp",
        "--agent",
        "model=opus",
    ]);
    assert!(refused, "a model asked of amp was taken: {answer}");
    assert!(answer.to_string().contains("amp"), "{answer}");
    assert!(host.status("fix--two").is_null(), "a place was made");
    assert!(!host.has_branch("fix/two"), "a branch was made");
}

/// The kind `deliver` of one command, which lands nothing, and the
/// kind `write` of one agent's stage.
const ALONE: &str = r#"[kinds.deliver]
title = "A delivery"
lands = false

[kinds.deliver.regions.main]
initial = "put"

[kinds.deliver.regions.main.states.put]
machine = "command"
params = { command = ["sh", "-c", "exit 0"] }
transitions = [{ when = { ev = "stage.exit", is = 0 }, to = "done" }]

[kinds.deliver.regions.main.states.done]
final = true

[kinds.write]
version = 1
branch = "write"
lands = false

[[kinds.write.stages]]
name = "write"
prompt = "write.md"
deliverables = ["commits"]
agents = [{}]
"#;

/// A place of commands alone starts and is removed beside a policy whose
/// toolchain command and release command each write a file, and neither file
/// is there; a place of an agent has both written
/// (a-place-is-made-ready-only-by-its-merge-queues-equipping).
#[test]
fn a_place_of_commands_alone_runs_no_command_of_the_policy() {
    let walk = Walk::new("commands-alone");
    let wrote = |what: &str| walk.repository.scratch.path(what);
    let touch = |what: &str| format!("[\"touch\", {:?}]", wrote(what).display().to_string());
    let policy = std::fs::read_to_string(walk.repository.dir.join(".config/sluice.toml"))
        .expect("the policy");
    let commands = format!(
        "[tests]\ntoolchain = {}\nrelease = {}\n",
        touch("equipped"),
        touch("released")
    );
    let with = policy.replacen("[tests]\n", &commands, 1);
    assert_ne!(with, policy, "the policy has no [tests]");
    walk.repository.write(".config/sluice.toml", &with);
    walk.repository.commit("a toolchain and a release");
    walk.repository.git(&["push", "--quiet", "origin", "main"]);
    let kinds = walk.repository.scratch.path("alone");
    std::fs::create_dir_all(&kinds).expect("the kinds' folder");
    std::fs::write(kinds.join("write.md"), "Write it.\n").expect("the prompt");
    let kinds = kinds.join("kinds.toml");
    std::fs::write(&kinds, ALONE).expect("the kinds");
    let kinds = kinds.to_string_lossy().into_owned();
    walk.flume_host();
    let state = walk.home().join("state");
    let stores =
        crate::common::held::stores_of(&state, &crate::common::resident::user_scratch_of(&state));
    for (kind, set_up) in [("deliver", false), ("write", true)] {
        let place = walk.launch(kind, "one", &["--kinds", &kinds]);
        assert_eq!(wrote("equipped").exists(), set_up, "{kind}'s toolchain");
        let said = &walk.status(&place)["not_set_up"];
        assert_eq!(said.is_string(), !set_up, "{kind}: {said}");
        // Its command, or its agent, run as a person runs what flume printed;
        // the place is over once it ended.
        let held = crate::common::held::held_in(&state.join("flume"), stores.clone(), &place);
        let start = held.and_then(|held| held.stages[0].start.clone());
        let line = start.and_then(|start| start.printed).expect("a line");
        let acts = walk.repository.scratch.path("acts.json");
        let writes = commits("written.rs", "fn written() {}\n");
        std::fs::write(&acts, writes.to_string()).expect("the stand-in's script");
        let ran = walk
            .command("sh", &walk.repository.dir)
            .args(["-c", &line])
            .env("STAND_IN_SCRIPT", &acts)
            .output()
            .expect("the printed line runs");
        assert!(ran.status.success(), "{kind}: {ran:?}");
        until_landed(&walk, &place);
        assert!(!Path::new(&place).exists(), "{kind}'s worktree stands");
        assert_eq!(wrote("released").exists(), set_up, "{kind}'s release");
    }
}
