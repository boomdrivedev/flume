//! The address of a terminal's session, end to end: a launch from a pane or
//! that names one goes through the store that flume host opens, holds no path
//! of the computer, and reaches the pane.

use super::*;
use std::os::unix::fs::PermissionsExt as _;

/// The stand-in agent as a program that a terminal knows by the kind [`KIND`],
/// as it must to open it in a pane.
pub const OF_A_KIND: &str = "stand-in-of-a-kind";
pub const KIND: &str = "claude";

/// A terminal's program as a stand-in: its name, the script that answers its
/// calls once it logged each of them, the session that a command of a pane
/// runs in, and the variables that say so, by the socket of its server.
struct StandInTerminal {
    program: &'static str,
    logs: &'static str,
    answers: &'static str,
    session: &'static str,
    pane: fn(&str) -> [(&'static str, String); 2],
    /// What the call that types a line into the session begins with.
    types: fn(&str) -> String,
}

const HERDR: StandInTerminal = StandInTerminal {
    program: "herdr",
    logs: "$HERDR_SOCKET_PATH $*",
    answers: r#"case "$1 $2" in
"pane get") echo '{"result":{"pane":{"pane_id":"w1:p2","agent":"claude","agent_status":"idle"}}}' ;;
*) echo '{"result":{}}' ;;
esac"#,
    session: "w1:p2",
    pane: |socket| {
        [
            ("HERDR_PANE_ID", "w1:p2".into()),
            ("HERDR_SOCKET_PATH", socket.into()),
        ]
    },
    types: |socket| format!("{socket} agent prompt w1:p2 "),
};

const REX: StandInTerminal = StandInTerminal {
    program: "rex",
    logs: "$3 $*",
    answers: r#"case "$4 $*" in
"block "*program_status*) echo '{"records":[{"owner":{"pid":7},"state":"idle","updated_at":"2026-12-08T15:54:00Z"}]}' ;;
"block "*process*) echo '{"child":{"pid":7},"last_exit":null}' ;;
"block "*modes*) echo '{"screen":"primary","modes":[{"name":"bracketed_paste","number":2004,"set":true}]}' ;;
esac"#,
    session: "block:b1",
    pane: |socket| {
        [
            ("REX_BLOCK", "block:b1".into()),
            ("REX_SERVER", format!("unix://{socket}")),
        ]
    },
    types: |socket| format!("unix://{socket} --autostart=false -S unix://{socket} send "),
};

impl StandInTerminal {
    /// The stand-in on `host`, behind its stream `desk`: the `PATH` that
    /// finds it, and the file that it logs its calls in.
    fn on(&self, host: &Host) -> (String, PathBuf) {
        host.configure(&format!(
            "[streams.desk]\nmultiplexer = \"{}\"\n",
            self.program
        ));
        let (bin, calls) = (host.scratch.path("bin"), host.scratch.path("calls.log"));
        std::fs::create_dir_all(&bin).expect("a folder");
        let (log, program) = (calls.display(), bin.join(self.program));
        let script = format!(
            "#!/bin/sh\necho \"{}\" >> \"{log}\"\n{}\n",
            self.logs, self.answers
        );
        std::fs::write(&program, script).expect("the stand-in for the terminal");
        let runs = std::fs::Permissions::from_mode(0o755);
        std::fs::write(bin.join(OF_A_KIND), "#!/bin/sh\n").expect("the stand-in agent");
        for program in [program, bin.join(OF_A_KIND)] {
            std::fs::set_permissions(&program, runs.clone()).expect("it runs");
        }
        let path = std::env::var("PATH").expect("a path");
        (format!("{}:{path}", bin.display()), calls)
    }
}

/// Waits until a line of `calls` begins with `begins` and holds `holds`.
fn called(host: &Host, calls: &Path, begins: &str, holds: &str) {
    let until = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        let calls = std::fs::read_to_string(calls).unwrap_or_default();
        let mut lines = calls.lines();
        if lines.any(|line| line.starts_with(begins) && line.contains(holds)) {
            return;
        }
        assert!(
            std::time::Instant::now() < until,
            "no call of `{begins}` with {holds}: {calls}\n{}",
            host.flume_host_said()
        );
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// A launch from a pane of `terminal` that names no recipient goes through
/// the store that flume host opens, and its end reaches that pane, after
/// flume host started anew too. The pane's address holds no path of the
/// computer, which no event takes, and flume host's own store says which
/// server it is on. One named by its address and by its server's socket is
/// one recipient.
fn a_launch_from_a_pane_reports_to_it(label: &str, terminal: &StandInTerminal) {
    let host = Host::new(label);
    let (path, calls) = terminal.on(&host);
    let own = [("PATH", path.as_str())];
    host.flume_host(&own);

    let repository = repository(label, None);
    let kinds = kinds_file(&host, false);
    let socket = host.home().join("terminal/s.sock");
    let socket = socket.to_str().expect("a path");
    let pane = (terminal.pane)(socket);
    let mut env = vec![("PATH", path.as_str()), ("FLUME_RECIPIENT", "")];
    env.extend(pane.iter().map(|(name, value)| (*name, value.as_str())));
    let begins = format!("{}:{}@", terminal.program, terminal.session);
    let typed = format!("{begins}{socket}");
    let mut address = String::new();
    for name in ["one", "two", "three"] {
        let mut launch = vec![
            "launch", "--kind", "fix", "--name", name, "--kinds", &kinds, "--json",
        ];
        let both = name == "three";
        if both {
            launch.extend(["--recipient", &typed, "--recipient", &address]);
        }
        let env = if both { &own[..] } else { &env[..] };
        let launched = host.stand_in(&repository.dir, &launch, env);
        assert_eq!(launched.code, 0, "{}", launched.text);
        let place = host.place_of(&repository, &format!("fix--{name}"));
        let recipients = held_of(&host, &place)["place"]["recipients"].clone();
        let recipient = recipients[0].as_str().expect("a recipient").to_string();
        assert!(recipient.starts_with(&begins), "{recipients}");
        assert!(!recipient.contains('/'), "{recipients}");
        if name != "one" {
            assert_eq!(recipients, json!([address]), "one pane, named once");
        }
        address = recipient;
        if name == "two" {
            *host.flume_host.borrow_mut() = None;
            host.flume_host(&own);
        }
        // Its agent stops short, an end that a notice carries.
        let held = held_of(&host, &place);
        let start: StartHeld =
            serde_json::from_value(held["stages"][0]["start"].clone()).expect("code's start");
        let agent = start.identity.to_string();
        let needs = ["needs", "Which base does this fix land on?", "--json"];
        let of_agent = [
            ("PATH", path.as_str()),
            ("FLUME_AGENT", agent.as_str()),
            ("FLUME_SECRET", start.secret.0.as_str()),
        ];
        let short = host.stand_in(&repository.dir, &needs, &of_agent);
        assert_eq!(short.code, 0, "{}", short.text);
        host.end_agent(&place, "code", 1);
        let types = (terminal.types)(socket);
        called(&host, &calls, &types, &format!("fix--{name}"));
        // Read, so that the next end is told by a notice of its own.
        let inbox = ["inbox", "--recipient", &typed, "--json"];
        let read = host.stand_in(&repository.dir, &inbox, &own);
        assert_eq!(read.code, 0, "{}", read.text);
        assert!(read.text.contains(&format!("fix--{name}")), "{}", read.text);
    }
}

#[test]
fn a_launch_from_a_herdr_pane_reports_to_that_pane() {
    a_launch_from_a_pane_reports_to_it("from-a-pane", &HERDR);
}

#[test]
fn a_launch_from_a_rex_block_reports_to_that_block() {
    a_launch_from_a_pane_reports_to_it("from-a-block", &REX);
}

/// A launch that names the pane its agent opens beside by its server's
/// socket goes through the store by the pane's address, and flume asks that
/// server for a pane beside it.
#[test]
fn an_agent_opens_beside_a_pane_named_by_its_socket() {
    let host = Host::new("beside-a-pane");
    let (path, calls) = HERDR.on(&host);
    let own = [("PATH", path.as_str())];
    host.flume_host(&own);
    let repository = repository("beside-a-pane", None);
    let kinds = kinds_file(&host, false);
    let socket = host.home().join("terminal/s.sock");
    let socket = socket.to_str().expect("a path");
    let beside = format!("code.beside=herdr:w1:p2@{socket}");
    let program = format!("code.program={OF_A_KIND}");
    let launch = [
        "launch", "--kind", "fix", "--name", "one", "--kinds", &kinds, "--stream", "desk",
        "--agent", &beside, "--agent", &program, "--json",
    ];
    let launched = host.stand_in(&repository.dir, &launch, &own);
    assert_eq!(launched.code, 0, "{}", launched.text);
    called(&host, &calls, &format!("{socket} pane split w1:p2 "), "");
    let place = host.place_of(&repository, "fix--one");
    let held = held_of(&host, &place).to_string();
    assert!(held.contains("herdr:w1:p2@"), "{held}");
    assert!(!held.contains(&format!("@{socket}")), "{held}");
}
