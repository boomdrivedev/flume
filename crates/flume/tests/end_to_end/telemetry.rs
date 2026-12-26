//! flume's telemetry through its built binary
//! (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says): a
//! scratch repository bound to `git-worktree`, its places' agents printed
//! for a person, and a collector of the test's own on its loopback port
//! that keeps each request's path, headers and bytes, so the words a
//! place holds are searched for in the bytes sent; one that refuses each
//! request; and one that holds each connection open, never read and never
//! answered, and reads the running command's answer as each connection
//! comes.

use crate::common::{self, Repository, Scratch};
use flume::profiles::store::state_dir::StateDir;
use flume_seams::{PlaceId, Store};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// A phrase the place's brief holds, which no request carries.
const PHRASE: &str = "heron-blue lantern";

/// How long the test waits for a command to exit, or for a connection to
/// come to its collector, before it fails and names what never came. A
/// command sends within flume's own three seconds, so a minute leaves room
/// for a loaded host and still ends a test whose command hangs or sends
/// nothing (a-gate-test-asserts-no-real-time-bound).
const WITHIN: Duration = Duration::from_secs(60);

/// The proxy variables, cleared from the host's environment like the
/// caller's flume, terminal and OpenTelemetry variables, so a test runs the
/// same on every host. A test that names one names it on purpose.
const PROXIES: [&str; 4] = ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY", "NO_PROXY"];

/// How the test's collector answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answers {
    /// 200, empty, for every request.
    Takes,
    /// 503 for every request.
    Refuses,
    /// Nothing: the connection is held open and never read while the
    /// test binary runs.
    Never,
}

/// One request the collector read: its path, its headers in lower case
/// and its bytes.
#[derive(Clone, Debug)]
struct Request {
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

/// A collector on the test's own loopback port.
struct Collector {
    port: u16,
    answers: Arc<Mutex<Answers>>,
    requests: Arc<Mutex<Vec<Request>>>,
    /// The connections it holds open, never read and never answered.
    held: Arc<Mutex<Vec<TcpStream>>>,
    /// The file it reads as each connection comes, if it reads one.
    watched: Arc<Mutex<Option<PathBuf>>>,
    /// What that file held as each connection came, in order, and its
    /// signal to a test waiting on the first.
    found: Arc<(Mutex<Vec<String>>, Condvar)>,
}

impl Collector {
    fn new(answers: Answers) -> Collector {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback port");
        let port = listener.local_addr().expect("its address").port();
        let collector = Collector {
            port,
            answers: Arc::new(Mutex::new(answers)),
            requests: Arc::default(),
            held: Arc::default(),
            watched: Arc::default(),
            found: Arc::default(),
        };
        let (answers, requests, held, watched, found) = (
            collector.answers.clone(),
            collector.requests.clone(),
            collector.held.clone(),
            collector.watched.clone(),
            collector.found.clone(),
        );
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if let Some(file) = &*watched.lock().unwrap() {
                    let text = std::fs::read_to_string(file).unwrap_or_default();
                    found.0.lock().unwrap().push(text);
                    found.1.notify_all();
                }
                if *answers.lock().unwrap() == Answers::Never {
                    held.lock().unwrap().push(stream);
                    continue;
                }
                let (answers, requests) = (answers.clone(), requests.clone());
                std::thread::spawn(move || serve(stream, &answers, &requests));
            }
        });
        collector
    }

    /// Reads `file` as each connection comes, from now on.
    fn watch(&self, file: PathBuf) {
        *self.watched.lock().unwrap() = Some(file);
    }

    /// What the watched file held as each connection came, once one has
    /// come, or none where none came within [`WITHIN`]. A connection made
    /// before its command exited waits in the listener's queue even where
    /// this collector's thread is late, so only a command that sent
    /// nothing reaches the bound.
    fn found(&self) -> Option<Vec<String>> {
        let (found, came) = &*self.found;
        let (found, _) = came
            .wait_timeout_while(found.lock().unwrap(), WITHIN, |found| found.is_empty())
            .unwrap();
        (!found.is_empty()).then(|| found.clone())
    }

    fn address(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn set(&self, answers: Answers) {
        *self.answers.lock().unwrap() = answers;
    }

    fn requests(&self) -> Vec<Request> {
        self.requests.lock().unwrap().clone()
    }

    fn paths(&self) -> Vec<String> {
        let mut paths: Vec<String> = self.requests().into_iter().map(|r| r.path).collect();
        paths.sort();
        paths.dedup();
        paths
    }

    /// The paths asked, once they are `expected`, or as they stand after
    /// [`WITHIN`]: flume host sends a command's signals after its answer. A
    /// path that comes shortly after them is among those.
    fn paths_once(&self, expected: &[&str]) -> Vec<String> {
        let until = Instant::now() + WITHIN;
        while self.paths() != expected && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
        }
        std::thread::sleep(Duration::from_millis(500));
        self.paths()
    }

    fn clear(&self) {
        self.requests.lock().unwrap().clear();
    }

    /// Every byte every request carried.
    fn bytes(&self) -> Vec<u8> {
        self.requests().into_iter().flat_map(|r| r.body).collect()
    }
}

/// Serves one connection's requests as `answers` says.
fn serve(mut stream: TcpStream, answers: &Mutex<Answers>, requests: &Mutex<Vec<Request>>) {
    let mut reader = BufReader::new(stream.try_clone().expect("the stream"));
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            return;
        }
        let path = line
            .split_whitespace()
            .nth(1)
            .unwrap_or_default()
            .to_string();
        let mut headers = vec![];
        loop {
            let mut header = String::new();
            if reader.read_line(&mut header).unwrap_or(0) == 0 {
                return;
            }
            let header = header.trim_end();
            if header.is_empty() {
                break;
            }
            if let Some((name, value)) = header.split_once(':') {
                headers.push((name.trim().to_lowercase(), value.trim().to_string()));
            }
        }
        let length = headers
            .iter()
            .find(|(name, _)| name == "content-length")
            .and_then(|(_, value)| value.parse::<usize>().ok())
            .unwrap_or(0);
        let mut body = vec![0; length];
        if reader.read_exact(&mut body).is_err() {
            return;
        }
        requests.lock().unwrap().push(Request {
            path,
            headers,
            body,
        });
        let answer = match *answers.lock().unwrap() {
            Answers::Takes => "HTTP/1.1 200 OK\r\ncontent-type: application/x-protobuf\r\ncontent-length: 0\r\n\r\n",
            _ => "HTTP/1.1 503 Service Unavailable\r\ncontent-length: 0\r\n\r\n",
        };
        if stream.write_all(answer.as_bytes()).is_err() {
            return;
        }
    }
}

/// One host's scratch: flume's state, its configuration, a home, a
/// repository bound to `git-worktree`, and a kind `fix` of one stage whose
/// agent a person runs, its brief holding [`PHRASE`].
struct Host {
    /// Ends first, before its state is taken away: flume host, served
    /// through weir-resident's kit before the host's first command.
    flume_host: std::cell::RefCell<Option<common::flume_host::FlumeHost>>,
    scratch: Scratch,
    repository: Repository,
    kinds: String,
    user: PathBuf,
}

/// What a command printed, what it said on its error stream and its exit
/// status.
struct Ran {
    text: String,
    errors: String,
    code: i32,
}

/// `child`'s exit, once it exits within [`WITHIN`]. Past that bound the
/// child is ended, and the test fails naming `what` and what the child
/// wrote to `answer` and `errors`.
fn exited(mut child: Child, what: &str, answer: &Path, errors: &Path) -> ExitStatus {
    let until = Instant::now() + WITHIN;
    loop {
        if let Some(status) = child.try_wait().expect("the command's state") {
            return status;
        }
        if Instant::now() > until {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "{what} did not exit within {WITHIN:?}: it printed {:?} and said {:?}",
                std::fs::read_to_string(answer).unwrap_or_default(),
                std::fs::read_to_string(errors).unwrap_or_default()
            );
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

impl Host {
    fn new(label: &str) -> Host {
        let scratch = Scratch::new(label);
        for dir in ["state", "config/flume", "home", "kinds/prompts"] {
            std::fs::create_dir_all(scratch.path(dir)).expect("the host's directory");
        }
        std::fs::write(
            scratch.path("kinds/prompts/work.md"),
            "Do the work of {{name}}: {{brief}}. {{#words}}You are started again with these words: {{words}} {{/words}}To stop short: {{needs}}\n",
        )
        .expect("the prompt");
        let kinds = scratch.path("kinds/kinds.toml");
        std::fs::write(
            &kinds,
            "[kinds.fix]\nversion = 1\nbranch = \"fix\"\nstarts_unready = true\nlands = false\n\n\
             [[kinds.fix.stages]]\nname = \"code\"\nprompt = \"prompts/work.md\"\n\
             deliverables = [\"commits\"]\nagents = [{}]\n",
        )
        .expect("the declaration");
        let repository = Repository::new(label);
        repository.write(
            ".config/flume.toml",
            "[profiles]\nplace = \"git-worktree\"\n",
        );
        repository.commit("the binding");
        Host {
            flume_host: std::cell::RefCell::new(None),
            scratch,
            repository,
            kinds: kinds.to_string_lossy().into_owned(),
            user: common::resident::user_scratch(),
        }
    }

    fn configure(&self, text: &str) {
        std::fs::write(self.scratch.path("config/flume/config.toml"), text)
            .expect("the configuration");
    }

    /// Sends every signal to `collector`, with `more` after.
    fn sending_to(&self, collector: &Collector, more: &str) {
        self.configure(&format!(
            "[telemetry]\nsend = true\ncollector = \"{}\"\n{more}",
            collector.address()
        ));
    }

    /// flume's binary run in the repository with `words` and `env` over
    /// nothing of the caller's flume, terminal, OpenTelemetry or proxy,
    /// until it exits within [`WITHIN`], its answer written to the file
    /// [`Host::answer`] names as it runs.
    fn flume(&self, words: &[&str], env: &[(&str, &str)]) -> Ran {
        self.flume_host();
        let answer = self.answer();
        let errors = self.scratch.path("errors");
        let child = self
            .command(env)
            .args(words)
            .stdout(std::fs::File::create(&answer).expect("the answer's file"))
            .stderr(std::fs::File::create(&errors).expect("the errors' file"))
            .spawn()
            .expect("flume runs");
        let status = exited(child, &format!("flume {words:?}"), &answer, &errors);
        Ran {
            text: std::fs::read_to_string(&answer).expect("its answer"),
            errors: std::fs::read_to_string(&errors).expect("its errors"),
            code: status.code().unwrap_or(-1),
        }
    }

    /// The file a command's answer is written to, emptied as each
    /// command starts.
    fn answer(&self) -> PathBuf {
        self.scratch.path("answer")
    }

    /// The host's flume host, served where none is served yet.
    fn flume_host(&self) {
        self.flume_host_with(&[]);
    }

    /// The host's flume host, served with `env` in its own environment where
    /// none is served yet: it runs each command, so its environment is the
    /// one that OpenTelemetry's variables are read in.
    fn flume_host_with(&self, env: &[(&str, &str)]) {
        if self.flume_host.borrow().is_none() {
            let mut command = self.command(env);
            command.args(["host", "--every", common::flume_host::EVERY]);
            *self.flume_host.borrow_mut() = Some(common::flume_host::FlumeHost::serve(
                command,
                self.user.clone(),
                weir_resident::kit::LIMIT,
            ));
        }
    }

    /// flume's binary in the repository with `env` over nothing of the
    /// caller's flume, terminal, OpenTelemetry or proxy.
    fn command(&self, env: &[(&str, &str)]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_flume"));
        command.current_dir(&self.repository.dir);
        for (name, _) in std::env::vars_os() {
            let text = name.to_string_lossy();
            if ["FLUME_", "HERDR_", "REX_", "OTEL_", "TRACEPARENT"]
                .iter()
                .any(|prefix| text.starts_with(prefix))
                || PROXIES.contains(&text.to_ascii_uppercase().as_str())
            {
                command.env_remove(&name);
            }
        }
        command
            .env("XDG_STATE_HOME", self.scratch.path("state"))
            .env("XDG_CONFIG_HOME", self.scratch.path("config"))
            .env("XDG_DATA_HOME", self.scratch.path("home/.local/share"))
            .env("HOME", self.scratch.path("home"))
            .env("FLUME_RECIPIENT", "caller")
            .env(common::resident::USER_SCRATCH, &self.user);
        for (name, value) in env {
            command.env(name, value);
        }
        command
    }

    /// Launches `fix--one`, whose stage starts at once.
    fn launch(&self, env: &[(&str, &str)]) -> Ran {
        let brief = format!("mend {PHRASE} under /home/someone/notes");
        let ran = self.flume(
            &[
                "launch",
                "--kind",
                "fix",
                "--name",
                "one",
                "--kinds",
                &self.kinds,
                "--brief",
                &brief,
                "--json",
            ],
            env,
        );
        assert_eq!(ran.code, 0, "{}", ran.text);
        ran
    }

    /// Retries the stage whose agent ended, with words holding [`PHRASE`]
    /// and a path: the place's wait on its caller ends, and its stage
    /// starts again.
    fn retry(&self, place: &str, env: &[(&str, &str)]) -> Ran {
        let words = format!("{PHRASE}, as /home/someone/notes says");
        let ran = self.flume(
            &[
                "retry", place, "--stage", "code", "--words", &words, "--json",
            ],
            env,
        );
        assert_eq!(ran.code, 0, "{}", ran.text);
        ran
    }

    /// What status gives of the place `fix--one`.
    fn status(&self) -> serde_json::Value {
        let ran = self.flume(&["status", "fix--one", "--json"], &[]);
        let json: serde_json::Value = serde_json::from_str(ran.text.trim()).expect("status");
        json["status"]["places"][0].clone()
    }

    /// The place `fix--one`'s location, once its agent ended with nothing
    /// delivered and the place waits on its caller. The printed command
    /// ends no agent, so a retry is taken only after the agent ended where
    /// a person ran it
    /// (an-agent-lives-until-its-machine-sends-its-exit): its lease is
    /// written ended, as `flume ack leased` writes it once its program
    /// exits.
    fn place(&self) -> String {
        let place = self.status()["place"]
            .as_str()
            .expect("the place")
            .to_string();
        std::fs::write(
            self.printed_file(&place).with_extension("lease"),
            "{\"ended\":0}\n",
        )
        .expect("the lease");
        let until = Instant::now() + WITHIN;
        loop {
            let status = self.status();
            if !status["waiting_on"].is_null() {
                return place;
            }
            assert!(
                Instant::now() < until,
                "the place did not wait on its caller within {WITHIN:?} of its agent's end: {status}"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// The text of the printed command's environment file of the place's
    /// agent.
    fn printed_env(&self, place: &str) -> String {
        std::fs::read_to_string(self.printed_file(place)).expect("the environment file")
    }

    /// The printed command's environment file of the place's agent.
    fn printed_file(&self, place: &str) -> PathBuf {
        let folder = StateDir::at(self.scratch.path("state/flume")).folder(&PlaceId::new(place));
        let dir = Path::new(&folder).join("printed");
        std::fs::read_dir(&dir)
            .expect("the printed command's folder")
            .flatten()
            .map(|entry| entry.path())
            .find(|path: &PathBuf| path.extension().is_some_and(|ext| ext == "env"))
            .expect("the printed command's environment")
    }
}

/// Whether `haystack` holds `needle`.
fn holds(haystack: &[u8], needle: &str) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle.as_bytes())
}

#[test]
fn a_collector_that_never_answers_holds_no_answer() {
    // When a collector never answers, the command writes its answer
    // before any signal is sent, and exits while the collector holds each
    // of its connections open and unanswered
    // (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
    // The collector reads the command's answer as each connection comes,
    // so the order checked is the command's own. A command that waited on
    // the collector would not exit, and one that sent nothing would bring
    // no connection: the test's own bound fails either, naming it
    // (a-gate-test-asserts-no-real-time-bound). Each command sends to a
    // collector of its own, so no connection of one is read as the
    // other's; flume host sends the signals of its own settles with the
    // next command that acts.
    let host = Host::new("telemetry-never");
    let launch = Collector::new(Answers::Never);
    launch.watch(host.answer());
    host.sending_to(&launch, "");
    let ran = host.launch(&[]);
    assert!(ran.text.contains("\"launched\""), "{}", ran.text);
    let found = launch.found().unwrap_or_else(|| {
        panic!(
            "the launch sent nothing to its collector within {WITHIN:?}: {}",
            ran.errors
        )
    });
    assert!(
        found.iter().all(|text| *text == ran.text),
        "a signal of the launch went before its answer: {found:?}"
    );
    let place = host.place();
    let retry = Collector::new(Answers::Never);
    retry.watch(host.answer());
    host.sending_to(&retry, "");
    let retried = host.retry(&place, &[]);
    let found = retry.found().unwrap_or_else(|| {
        panic!(
            "the retry sent nothing to its collector within {WITHIN:?}: {}",
            retried.errors
        )
    });
    assert!(
        found.iter().all(|text| *text == retried.text),
        "a signal of the retry went before its answer: {found:?}"
    );
}

#[test]
fn nothing_is_sent_without_a_table() {
    // A host with no [telemetry] sends nothing, whatever OpenTelemetry's
    // variables name, and its agents are given no OTEL_RESOURCE_ATTRIBUTES
    // or TRACEPARENT of flume's
    // (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
    let host = Host::new("telemetry-none");
    let collector = Collector::new(Answers::Takes);
    let endpoint = collector.address();
    let env = [
        ("OTEL_EXPORTER_OTLP_ENDPOINT", endpoint.as_str()),
        ("OTEL_TRACES_EXPORTER", "otlp"),
    ];
    host.launch(&env);
    let place = host.place();
    host.retry(&place, &env);
    let printed = host.printed_env(&place);
    assert!(!printed.contains("OTEL_RESOURCE_ATTRIBUTES"), "{printed}");
    assert!(!printed.contains("TRACEPARENT"), "{printed}");
    assert!(collector.requests().is_empty(), "{:?}", collector.paths());
}

#[test]
fn a_callers_collector_is_never_flumes() {
    // A caller's collector is never flume's, and neither is a caller's
    // proxy. Every signal reaches the table's collector with no header of
    // the caller's, and the caller's collector receives nothing, whether
    // OpenTelemetry's variables name it or a proxy variable does
    // (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says). The
    // agent is given the place's facts and its start's context. No request
    // holds the brief's or the retry's words, or a path
    // (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
    let host = Host::new("telemetry-caller");
    let ours = Collector::new(Answers::Takes);
    let theirs = Collector::new(Answers::Takes);
    host.sending_to(&ours, "");
    let endpoint = theirs.address();
    let env = [
        ("OTEL_EXPORTER_OTLP_ENDPOINT", endpoint.as_str()),
        ("OTEL_EXPORTER_OTLP_TRACES_ENDPOINT", endpoint.as_str()),
        ("OTEL_EXPORTER_OTLP_HEADERS", "x-callers-secret=yes"),
        ("HTTP_PROXY", endpoint.as_str()),
        ("http_proxy", endpoint.as_str()),
        ("ALL_PROXY", endpoint.as_str()),
    ];
    let launched = host.launch(&env);
    let place = host.place();
    let retried = host.retry(&place, &env);
    let printed = host.printed_env(&place);
    assert!(
        printed.contains("OTEL_RESOURCE_ATTRIBUTES") && printed.contains("flume.place=one"),
        "{printed}"
    );
    assert!(printed.contains("TRACEPARENT"), "{printed}");
    assert_eq!(
        ours.paths_once(&["/v1/logs", "/v1/metrics", "/v1/traces"]),
        ["/v1/logs", "/v1/metrics", "/v1/traces"],
        "every signal at the table's collector; flume said {:?} and {:?}",
        launched.errors,
        retried.errors
    );
    for request in ours.requests() {
        assert!(
            !request
                .headers
                .iter()
                .any(|(name, _)| name == "x-callers-secret"),
            "{:?}",
            request.headers
        );
        assert!(
            request
                .headers
                .iter()
                .any(|(name, value)| name == "content-type" && value == "application/x-protobuf"),
            "OTLP over HTTP in protobuf: {:?}",
            request.headers
        );
    }
    assert!(theirs.requests().is_empty(), "{:?}", theirs.paths());
    let bytes = ours.bytes();
    assert!(!holds(&bytes, PHRASE), "the place's words were sent");
    assert!(!holds(&bytes, "/home/someone"), "a path was sent");
    assert!(
        !holds(&bytes, &host.scratch.root.to_string_lossy()),
        "the host's path was sent"
    );
    assert!(holds(&bytes, "flume.repository"), "the place's facts");
}

#[test]
fn otels_variables_turn_signals_off_and_never_on() {
    // OpenTelemetry's variables, in flume host's environment, turn signals
    // off, and a variable never turns a signal on
    // (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
    let host = Host::new("telemetry-off");
    let collector = Collector::new(Answers::Takes);
    host.sending_to(&collector, "");
    host.flume_host_with(&[("OTEL_TRACES_EXPORTER", "none")]);
    host.launch(&[]);
    let place = host.place();
    collector.clear();
    host.retry(&place, &[]);
    let sent = ["/v1/logs", "/v1/metrics"];
    assert_eq!(collector.paths_once(&sent), sent);

    let host = Host::new("telemetry-disabled");
    host.sending_to(&collector, "");
    collector.clear();
    host.flume_host_with(&[("OTEL_SDK_DISABLED", "true")]);
    host.launch(&[]);
    let place = host.place();
    host.retry(&place, &[]);
    assert!(collector.requests().is_empty(), "{:?}", collector.paths());

    let host = Host::new("telemetry-never-on");
    host.sending_to(&collector, "traces = false\n");
    collector.clear();
    host.flume_host_with(&[("OTEL_TRACES_EXPORTER", "otlp")]);
    host.launch(&[]);
    let place = host.place();
    host.retry(&place, &[]);
    assert_eq!(collector.paths_once(&sent), sent);
}

/// The answers of a launch, a list, a retry and a list of every place on
/// `host`, each with its exit status, every path of the host's scratch and
/// every number taken out.
fn run_through(host: &Host) -> Vec<(i32, String)> {
    let root = host.scratch.root.to_string_lossy().into_owned();
    let repository = host.repository.dir.to_string_lossy().into_owned();
    let folded = |path: &str| path.trim_start_matches('/').replace('/', "%");
    let plain = |ran: Ran| {
        // The repository first: its own scratch's path can begin with
        // the host's.
        let text = ran
            .text
            .replace(&repository, "<repository>")
            .replace(&root, "<scratch>")
            .replace(&folded(&root), "<scratch>");
        (ran.code, without_numbers(&text))
    };
    let mut answers = vec![plain(host.launch(&[]))];
    let place = host.place();
    answers.push(plain(host.flume(&["list"], &[])));
    answers.push(plain(host.retry(&place, &[])));
    answers.push(plain(host.flume(&["list", "--all"], &[])));
    answers
}

/// `text` with each run of hex digits or digits replaced by `#`, so two
/// hosts' answers compare whatever their times, ids and labels.
fn without_numbers(text: &str) -> String {
    let mut out = String::new();
    let mut run = String::new();
    let flush = |run: &mut String, out: &mut String| {
        if run.chars().any(|c| c.is_ascii_digit()) {
            out.push('#');
        } else {
            out.push_str(run);
        }
        run.clear();
    };
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            run.push(c);
        } else {
            flush(&mut run, &mut out);
            out.push(c);
        }
    }
    flush(&mut run, &mut out);
    out
}

#[test]
fn a_refusing_collector_changes_nothing() {
    // When a collector refuses, every answer and exit status is the same
    // as with no [telemetry], and the next command sends none of what was
    // refused (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
    let quiet = Host::new("telemetry-quiet");
    let refused = Host::new("telemetry-refused");
    let collector = Collector::new(Answers::Refuses);
    refused.sending_to(&collector, "");
    assert_eq!(run_through(&refused), run_through(&quiet));
    assert!(!collector.requests().is_empty(), "the collector was asked");
    collector.set(Answers::Takes);
    collector.clear();
    let listed = refused.flume(&["list", "--all"], &[]);
    assert_eq!(listed.code, 0);
    assert!(collector.requests().is_empty(), "nothing sent again");
}

#[test]
fn status_and_the_list_send_nothing() {
    // Status and the list, asked of a place on a host that sends, send
    // nothing; the next command that ends its wait sends the wait's span
    // (status-reads-each-fact-where-it-lives-and-changes-nothing).
    let host = Host::new("telemetry-status");
    let collector = Collector::new(Answers::Takes);
    host.sending_to(&collector, "");
    host.launch(&[]);
    let place = host.place();
    collector.clear();
    for words in [
        &["status", "--json"][..],
        &["status", &place][..],
        &["list"][..],
        &["list", "--all", "--json"][..],
    ] {
        let ran = host.flume(words, &[]);
        assert_eq!(ran.code, 0, "{words:?}: {}", ran.text);
    }
    assert!(collector.requests().is_empty(), "{:?}", collector.paths());
    host.retry(&place, &[]);
    // flume host sends once the retry has its answer.
    let until = Instant::now() + WITHIN;
    while !collector.paths().contains(&"/v1/traces".to_string()) {
        assert!(
            Instant::now() < until,
            "the retry sent no span within {WITHIN:?}: {:?}",
            collector.paths()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// The variable that makes this test binary, run again by
/// `a_killed_test_leaves_no_flume_host`, the telemetry case it kills.
const KILLED: &str = "FLUME_TEST_KILLED_CASE";

/// The case `a_killed_test_leaves_no_flume_host` runs in a process of its
/// own and kills: a launch sent to a collector that never answers, as the
/// tests whose hosts outlived them ran. Once the launch answers, its flume
/// host serves, and the case prints the host's home and waits to be
/// killed. Run with the others, it does nothing.
#[test]
fn a_case_its_test_kills() {
    if std::env::var_os(KILLED).is_none() {
        return;
    }
    let host = Host::new("telemetry-never");
    let collector = Collector::new(Answers::Never);
    host.sending_to(&collector, "");
    host.launch(&[]);
    // Past libtest's capture of the test's output, on a line of its own
    // after libtest's name of the test.
    let mut out = std::io::stdout().lock();
    writeln!(out, "\n{}", host.scratch.path("home").display()).expect("the home written");
    out.flush().expect("the home written");
    loop {
        std::thread::park();
    }
}

/// Each flume host whose `HOME` is `home`, by its pid.
fn hosts_of(home: &str) -> Vec<u32> {
    let home = format!("HOME={home}");
    flume::host::process::listed()
        .expect("the host's processes")
        .into_iter()
        .filter(|process| process.args.iter().any(|arg| arg == "host"))
        .filter(|process| {
            flume::host::process::environment(process.pid)
                .is_some_and(|environment| environment.contains(&home))
        })
        .map(|process| process.pid)
        .collect()
}

#[test]
fn a_killed_test_leaves_no_flume_host() {
    // A test whose process is killed, as a merge queue's limit or a hand
    // ends it, runs no drop, and its flume host still ends with it
    // (nothing-detached, a-leaked-child-fails-its-test). The case runs in
    // a process of its own, under a temporary folder of this test's that
    // holds all it makes, and is killed once its flume host serves. No
    // flume host whose HOME is the case's is left by the bound; one that
    // is left is ended here, so this test leaves nothing either. The
    // folder is short, as the socket of the case's flume host is under it.
    let temp = Scratch {
        root: std::env::temp_dir().join(format!("fk-{}", std::process::id())),
    };
    std::fs::create_dir_all(&temp.root).expect("the case's temporary folder");
    let errors = temp.root.join("errors");
    let mut case = Command::new(std::env::current_exe().expect("this test's binary"))
        .args([
            "--exact",
            "telemetry::a_case_its_test_kills",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(KILLED, "1")
        .env("TMPDIR", &temp.root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(std::fs::File::create(&errors).expect("the case's errors"))
        .spawn()
        .expect("the case runs");
    let output = case.stdout.take().expect("the case's output");
    let (found, home) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let home = BufReader::new(output)
            .lines()
            .map_while(Result::ok)
            .find(|line| line.starts_with('/'));
        let _ = found.send(home);
    });
    let home = home.recv_timeout(WITHIN).ok().flatten();
    let _ = case.kill();
    case.wait().expect("the case's end");
    let home = home.unwrap_or_else(|| {
        panic!(
            "the case's flume host did not serve within {WITHIN:?}: {}",
            std::fs::read_to_string(&errors).unwrap_or_default()
        )
    });
    let until = Instant::now() + WITHIN;
    let mut left = hosts_of(&home);
    while !left.is_empty() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
        left = hosts_of(&home);
    }
    for pid in &left {
        // SAFETY: a signal to the group of a flume host the case started,
        // which leads its group, still running past the case.
        unsafe {
            libc::kill(-(*pid as libc::pid_t), libc::SIGKILL);
        }
    }
    assert!(
        left.is_empty(),
        "flume host {left:?}, whose HOME is {home}, ran on {WITHIN:?} past its killed test"
    );
}
