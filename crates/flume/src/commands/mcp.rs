//! `flume mcp`: flume served over the Model Context Protocol on standard
//! input and output, one JSON-RPC message a line, with six tools: `status`,
//! which answers what `flume status --json` answers over the same state and
//! settles nothing; and `message`, `launch`, `wake`, `hibernate` and
//! `resume`, each call turned into the command line's arguments and run
//! through its parser and act, so every default, check and refusal is the
//! command line's, its result the act's JSON and a refusal marked an error
//! (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
//! A launch takes no file over MCP: its brief, its goals and its intent's
//! words are text. The server runs in
//! its caller's environment, so a launch from a role's run reports to its
//! address
//! (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
//! Each act is one command, which flume host runs
//! (each-command-of-flume-asks-flume-host).
//!
//! Before each tool call the server reads the host's version from flume
//! host's hello. Where the host's names a version and its own names none
//! or an older one, by SemVer precedence with a prerelease below its
//! release, it refuses the call, marked an error, naming both and how to
//! reconnect, and builds no core and asks flume host nothing more, so it
//! reads and writes nothing of the host's state
//! (an-older-flume-mcp-server-refuses-each-call). Both are read and
//! compared as weir-resident reads a version, [`Version::parse`] in
//! `Option`'s order, where no version is older than every version, so a
//! build in a place never writes a versioned host's state
//! (`a-tool-reads-its-version-from-the-package-that-installed-it`). The
//! session's start and the tools listed read nothing of that state, so
//! they pass no gate.

use super::place;
use crate::version::Version;
use flume_core::{Answer, Engine};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::Path;

/// The protocol's version the server answers where the client names
/// none.
pub const PROTOCOL: &str = "2025-06-18";

/// A string property of a tool's input, described.
fn text(description: &str) -> Value {
    json!({ "type": "string", "description": description })
}

/// An array property of a tool's input, each a string, for a flag the
/// command line takes again and again.
fn texts(description: &str) -> Value {
    json!({ "type": "array", "items": { "type": "string" }, "description": description })
}

/// The tools.
pub(super) fn tools() -> Value {
    json!([
        {
            "name": "status",
            "description": "Every fact of a flume place, or of every place on this host, and of the host, as `flume status --json` gives them. Reads; settles and changes nothing.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "place": text("A place's location, or `<kind>--<name>` in the repository the server runs in; every place where none is given."),
                    "binding": {
                        "type": "boolean",
                        "description": "Beside the places, the binding of the repository the server runs in, as it holds its default branch: the merge queue it binds and whether that queue lands the branch, and each kind flume would run there with whether it lands. Fetches and launches nothing."
                    }
                },
                "additionalProperties": false
            },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "message",
            "description": "`flume message`: words to a place's agent or to a role's address, `<stream>/<role>`, the address's run woken where none stands. A message waits at its agent's address, a notice of one line tells the agent, and `flume inbox` reads it whole. An answer to a stage's question leaves the stage owing new work: where nothing is left for it to do, end it with `flume finish <place> --owes-nothing` in place of an answer. Answers as `flume message --json` does.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target": text("A role's address, `<stream>/<role>`; else a place, by its location or `<kind>--<name>` in the repository the server runs in."),
                    "words": text("The words."),
                    "answers": text("The key of the stop-short the words answer, as the inbox and status give it.")
                },
                "required": ["target", "words"],
                "additionalProperties": false
            },
            "annotations": { "readOnlyHint": false }
        },
        {
            "name": "launch",
            "description": "`flume launch`: a place of a kind for a piece of work, in the repository the server runs in, its brief as text. A launch naming no recipient from a role's run reports to the run's address. Answers as `flume launch --json` does.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "kind": text("The kind, by its name or identity."),
                    "name": text("The place's name."),
                    "title": text("The line that the work lands under, after the type that its kind lands as, for a reader of the release notes: one line of 1 to 200 characters. The place's name in words where none is given; a title with a type of its own, such as `fix: `, keeps it. The title of a base place, one whose kind has no stages, lands after the type `chore(bolt)` instead; a base place with no title lands under the merge queue's own line."),
                    "brief": text("The brief, as text."),
                    "rule": texts("Each rule that the work must keep, as `<name>@<version>`, in the order that a source gets them. flume hands their names to the command of each source that a stage's `context` asks, and puts what it prints in what the agent starts with. While a command fails, no agent of such a stage starts: the stage waits, and flume asks again each minute. flume takes no rule from the brief's words."),
                    "base": text("The base the place is cut from and lands on."),
                    "recipient": texts("Each recipient of the place's ends: a session's name or a role's address."),
                    "mark": text("The caller's mark."),
                    "priority": { "type": "integer", "description": "The place's priority." },
                    "stall_after": text("How long the place waits on its caller before it is said stalled."),
                    "agent": texts("Each agent setting, as `[<stage>.]<field>=<value>`."),
                    "stream": text("The stream the place runs in."),
                    "intent": text("The intent the place serves."),
                    "intent_brief": text("The words of that intent, and its signals where you have them, as text: each agent whose stage lists `intent` in its context starts with them. Where none are given, what the claims store that the repository binds holds for the intent's name."),
                    "goals": text("The goals, as text, which each agent starts with whose stage lists `goals` in its context; the repository's where none are given."),
                    "drive": text("The drive whose store holds the place, by its id; the host's own, `local`, where no attachment of the host names it."),
                    "take_up": text("The head of the branch that the launch takes up: the full id of the head of the branch that the launch's kind and name give, whoever made it, which a refusal of a launch over a branch that stands names."),
                    "id": text("An id of the caller's own for this launch: 1 to 64 letters, digits, `_` and `-`. The launch starts once for its id: asked again with it, flume starts nothing and answers with the place that the id has and how it ended. A new try takes a new id.")
                },
                "required": ["kind", "name"],
                "additionalProperties": false
            },
            "annotations": { "readOnlyHint": false }
        },
        {
            "name": "wake",
            "description": "`flume wake`: a role's address woken, its run launched where none stands. Answers as `flume wake --json` does.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "address": text("The role's address, `<stream>/<role>`.")
                },
                "required": ["address"],
                "additionalProperties": false
            },
            "annotations": { "readOnlyHint": false }
        },
        {
            "name": "hibernate",
            "description": "`flume hibernate` (212): a place's stage whose kind hibernates it put to sleep, its agent ended once quiet and its session kept, its room and account freed. Answers as `flume hibernate --json` does.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "place": text("A place, by its location or `<kind>--<name>` in the repository the server runs in."),
                    "force": { "type": "boolean", "description": "End the agent though it is not quiet." }
                },
                "required": ["place"],
                "additionalProperties": false
            },
            "annotations": { "readOnlyHint": false }
        },
        {
            "name": "resume",
            "description": "`flume resume` (213): a place's hibernating stage resumed in its own session, its conversation carried where it can be. Answers as `flume resume --json` does.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "place": text("A place, by its location or `<kind>--<name>` in the repository the server runs in.")
                },
                "required": ["place"],
                "additionalProperties": false
            },
            "annotations": { "readOnlyHint": false }
        }
    ])
}

/// The command line's words for the tool `name` called with `arguments`:
/// each of its switches by its long name, and its words after `--`, so
/// none is read as a switch; none for a tool of no act's.
fn words(name: &str, arguments: &Value) -> Option<Vec<String>> {
    let string = |key: &str| arguments[key].as_str().map(str::to_string);
    let mut words = vec![name.to_string()];
    let flag = |words: &mut Vec<String>, key: &str, long: &str| {
        if let Some(value) = string(key) {
            words.extend([format!("--{long}"), value]);
        }
    };
    match name {
        "message" => {
            flag(&mut words, "answers", "answers");
            words.push("--".into());
            words.push(string("target").unwrap_or_default());
            words.push(string("words").unwrap_or_default());
        }
        "launch" => {
            for (key, long) in [
                ("kind", "kind"),
                ("name", "name"),
                ("title", "title"),
                ("brief", "brief"),
                ("base", "base"),
                ("mark", "mark"),
                ("stall_after", "stall-after"),
                ("stream", "stream"),
                ("intent", "intent"),
                ("intent_brief", "intent-brief"),
                ("goals", "goals"),
                ("drive", "drive"),
                ("take_up", "take-up"),
                ("id", "id"),
            ] {
                flag(&mut words, key, long);
            }
            for (key, long) in [
                ("rule", "rule"),
                ("recipient", "recipient"),
                ("agent", "agent"),
            ] {
                for value in arguments[key].as_array().into_iter().flatten() {
                    if let Some(value) = value.as_str() {
                        words.extend([format!("--{long}"), value.to_string()]);
                    }
                }
            }
            if let Some(priority) = arguments["priority"].as_i64() {
                words.push(format!("--priority={priority}"));
            }
        }
        "wake" => {
            words.push("--".into());
            words.push(string("address").unwrap_or_default());
        }
        "hibernate" => {
            if arguments["force"].as_bool() == Some(true) {
                words.push("--force".into());
            }
            words.push("--".into());
            words.push(string("place").unwrap_or_default());
        }
        "resume" => {
            words.push("--".into());
            words.push(string("place").unwrap_or_default());
        }
        _ => return None,
    }
    Some(words)
}

/// The refusal of a call of the tool `name` whose `arguments` name one that
/// the tool does not have, naming each: the command line refuses an option
/// it does not have, and an argument left out unsaid would do other work
/// than the call asks for. None where the tool has each.
fn unknown(name: &str, arguments: &Value) -> Option<String> {
    let tools = tools();
    let tool = tools
        .as_array()
        .into_iter()
        .flatten()
        .find(|tool| tool["name"] == name)?;
    let taken = &tool["inputSchema"]["properties"];
    let unknown: Vec<&str> = arguments
        .as_object()
        .into_iter()
        .flat_map(|given| given.keys())
        .filter(|key| taken.get(key.as_str()).is_none())
        .map(String::as_str)
        .collect();
    (!unknown.is_empty()).then(|| format!("{name} takes no argument {}", unknown.join(", ")))
}

/// What a tool's act runs through: the command line's words, the program's
/// name first, answered as the command answers them. `flume mcp` asks flume
/// host for each (each-command-of-flume-asks-flume-host).
pub type Acts<'a> = dyn Fn(Vec<String>) -> super::Outcome + 'a;

/// An act's tool's answer to `arguments`: the command line's answer to
/// the same words, as its JSON, a refusal marked an error.
fn act(name: &str, arguments: &Value, acts: &Acts<'_>, repository: Option<&Path>) -> Option<Value> {
    if let Some(reason) = unknown(name, arguments) {
        return Some(json!({
            "content": [{ "type": "text", "text": Answer::refused(reason).to_json() }],
            "isError": true,
        }));
    }
    let mut argv = vec!["flume".to_string(), "--json".to_string()];
    if let Some(repository) = repository {
        argv.extend([
            "--repository".to_string(),
            repository.to_string_lossy().into_owned(),
        ]);
    }
    argv.extend(words(name, arguments)?);
    let outcome = acts(argv);
    Some(json!({
        "content": [{ "type": "text", "text": outcome.text.trim() }],
        "isError": outcome.code != 0,
    }))
}

/// The status tool's answer to `arguments`: the status's JSON, as the
/// host's flume host gives it, a refusal marked an error
/// (flume-host-serves-status-and-its-subscription-on-its-socket).
fn status(
    arguments: &Value,
    build: &dyn Fn() -> Result<Engine, String>,
    repository: Option<&Path>,
) -> Value {
    let answer = (|| -> Result<Answer, String> {
        let folder = place::working();
        let named = arguments["place"]
            .as_str()
            .filter(|place| !place.is_empty())
            .map(|place| place::place(place, repository, &folder, &super::held_by(build)))
            .transpose()?;
        let repositories = if arguments["binding"].as_bool() == Some(true) {
            vec![place::repository_in(repository, &folder)?]
        } else {
            vec![]
        };
        Ok(crate::served::status(&crate::served::Asked {
            place: named.map(|place| place.0),
            line: false,
            repositories,
        }))
    })()
    .unwrap_or_else(Answer::refused);
    json!({
        "content": [{ "type": "text", "text": answer.to_json() }],
        "isError": answer.refusal().is_some(),
    })
}

/// What a server reads flume host's version from: the version flume
/// host's hello names, or the words that say why no answer came
/// ([`crate::served::version`]).
pub type HostVersion<'a> = dyn Fn() -> Result<String, String> + 'a;

/// The refusal of a tool call where the host's version, which `host`
/// reads, names a version, and the server's own, `own`, names none or an
/// older one, each read by [`Version::parse`] and compared in `Option`'s
/// order, SemVer precedence with a prerelease below its release and no
/// version older than every version; none where both are the same, where
/// `own` is the newer, where the host's names no version, whatever `own`
/// names, or where no flume host answers, since each tool then refuses as
/// it does without the gate (an-older-flume-mcp-server-refuses-each-call).
/// A server of no version names its revision
/// (`a-tool-reads-its-version-from-the-package-that-installed-it`).
fn older(own: Option<&str>, host: &HostVersion<'_>) -> Option<Value> {
    let hosts = host().ok()?;
    let hosts = hosts.trim();
    let own = own.and_then(|own| Version::parse(own.trim()));
    if own >= Version::parse(hosts) {
        return None;
    }
    let runs = match own {
        Some(own) => format!("flume {own}"),
        None => format!(
            "a flume of no version, revision {}",
            crate::version::REVISION
        ),
    };
    let answer = Answer::refused(format!(
        "this flume MCP server runs {runs}, older than the host's flume {hosts}, so it refuses each call and reads and writes nothing of the host's state: reconnect the server, or start a new session, and the host's flume {hosts} answers"
    ));
    Some(json!({
        "content": [{ "type": "text", "text": answer.to_json() }],
        "isError": true,
    }))
}

/// Whether `name` names a tool of an act's: `message`, `launch`, `wake`,
/// `hibernate` or `resume`.
fn act_named(name: &Value) -> bool {
    matches!(
        name.as_str(),
        Some("message" | "launch" | "wake" | "hibernate" | "resume")
    )
}

/// The answer to one request, none for a notification. A tool call is
/// first held to the server's own version, `own`, against the host's,
/// which `host` reads afresh for each call, since the host moves during a
/// session.
fn answer(
    request: &Value,
    build: &dyn Fn() -> Result<Engine, String>,
    acts: &Acts<'_>,
    repository: Option<&Path>,
    own: Option<&str>,
    host: &HostVersion<'_>,
) -> Option<Value> {
    let id = request.get("id")?.clone();
    let method = request["method"].as_str().unwrap_or_default();
    let result = match method {
        "initialize" => json!({
            "protocolVersion": request["params"]["protocolVersion"]
                .as_str()
                .unwrap_or(PROTOCOL),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "flume", "version": own.unwrap_or("") },
        }),
        "ping" => json!({}),
        "tools/list" => json!({ "tools": tools() }),
        "tools/call"
            if request["params"]["name"] == "status" || act_named(&request["params"]["name"]) =>
        {
            let name = request["params"]["name"].as_str().unwrap_or_default();
            let arguments = &request["params"]["arguments"];
            match older(own, host) {
                Some(refused) => refused,
                None if name == "status" => status(arguments, build, repository),
                None => act(name, arguments, acts, repository)?,
            }
        }
        "tools/call" => {
            return Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32602, "message": format!("no tool is named {}", request["params"]["name"]) },
            }))
        }
        _ => {
            return Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("no method {method}") },
            }))
        }
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

/// Serves as [`serve_through`] does, each act run in this process, its core
/// built by `build` and its reads of a repository run through `calls`.
#[allow(clippy::too_many_arguments)]
pub fn serve(
    input: impl BufRead,
    output: impl Write,
    env: &super::Env<'_>,
    build: &dyn Fn() -> Result<Engine, String>,
    calls: &super::Calls<'_>,
    repository: Option<&Path>,
    own: Option<&str>,
    host: &HostVersion<'_>,
) {
    // `build` is the one the server was handed, which reaches flume host
    // before each build, so the act reaches it once.
    let acts = |argv: Vec<String>| super::run_with(argv, env, build, calls, &|| Ok(()));
    serve_through(input, output, build, &acts, repository, own, host);
}

/// Serves requests read from `input`, one a line, answering each on
/// `output`, until `input` ends: a server of version `own`, none where its
/// package names none, which reads the host's version through `host` at
/// each tool call and answers each act's tool through `acts`.
pub(super) fn serve_through(
    input: impl BufRead,
    mut output: impl Write,
    build: &dyn Fn() -> Result<Engine, String>,
    acts: &Acts<'_>,
    repository: Option<&Path>,
    own: Option<&str>,
    host: &HostVersion<'_>,
) {
    for line in input.lines() {
        let Ok(line) = line else {
            return;
        };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(request) => answer(&request, build, acts, repository, own, host),
            Err(error) => Some(json!({
                "jsonrpc": "2.0",
                "id": null,
                "error": { "code": -32700, "message": error.to_string() },
            })),
        };
        if let Some(reply) = reply {
            if writeln!(output, "{reply}")
                .and_then(|()| output.flush())
                .is_err()
            {
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// The replies a server of version `own` gives `requests`, one a line,
    /// flume host's version read through `host` and the core built by
    /// `build`, in an environment that names nothing.
    fn session(
        requests: &[Value],
        own: Option<&str>,
        host: &HostVersion<'_>,
        build: &dyn Fn() -> Result<Engine, String>,
    ) -> Vec<Value> {
        let input: String = requests
            .iter()
            .map(|request| format!("{request}\n"))
            .collect();
        let mut output = Vec::new();
        serve(
            input.as_bytes(),
            &mut output,
            &|_: &str| None,
            build,
            &|| Err("this test reads no repository".into()),
            None,
            own,
            host,
        );
        String::from_utf8(output)
            .expect("the replies are text")
            .lines()
            .map(|line| serde_json::from_str(line).expect("a JSON-RPC reply"))
            .collect()
    }

    /// The reason of the refusal a tool call's `reply` gives as its text.
    fn refusal(reply: &Value) -> String {
        let text = reply["result"]["content"][0]["text"]
            .as_str()
            .expect("the tool's text");
        serde_json::from_str::<Answer>(text)
            .expect("an answer")
            .refusal()
            .expect("a refusal")
            .to_string()
    }

    #[test]
    fn an_older_server_refuses_each_call() {
        // A server of 0.47.0 while flume host's hello names 0.48.0: the
        // session's start and the tools listed answer as they do with the
        // versions the same, and each tool's call is refused, marked an
        // error, naming both versions and how to reconnect, the host's
        // version read once a call and no core built
        // (an-older-flume-mcp-server-refuses-each-call).
        let start = [
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test", "version": "1"}}}),
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "ping"}),
            json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"}),
        ];
        let calls = [
            ("status", json!({})),
            (
                "message",
                json!({"target": "east/planner", "words": "look"}),
            ),
            (
                "launch",
                json!({"kind": "fix", "name": "one", "brief": "tidy the notes"}),
            ),
            ("wake", json!({"address": "east/planner"})),
            ("hibernate", json!({"place": "fix--one"})),
            ("resume", json!({"place": "fix--one"})),
        ];
        let requests: Vec<Value> = start
            .iter()
            .cloned()
            .chain(calls.iter().zip(4..).map(|((name, arguments), id)| {
                json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": {"name": name, "arguments": arguments}})
            }))
            .collect();
        let read = Cell::new(0);
        let host = || {
            read.set(read.get() + 1);
            Ok("0.48.0".to_string())
        };
        let built = Cell::new(0);
        let build = || -> Result<Engine, String> {
            built.set(built.get() + 1);
            Err("this test builds no core".into())
        };
        let replies = session(&requests, Some("0.47.0"), &host, &build);
        assert_eq!(replies.len(), 3 + calls.len(), "one reply a request");

        let same = session(&start, Some("0.47.0"), &|| Ok("0.47.0".to_string()), &build);
        assert_eq!(
            replies[..3],
            same[..],
            "the start answers as with the versions the same"
        );
        let listed: Vec<&str> = replies[2]["result"]["tools"]
            .as_array()
            .expect("the tools")
            .iter()
            .inspect(|tool| assert!(tool["inputSchema"].is_object(), "{tool}"))
            .map(|tool| tool["name"].as_str().expect("a tool's name"))
            .collect();
        assert_eq!(
            listed,
            ["status", "message", "launch", "wake", "hibernate", "resume"]
        );

        for (reply, (name, _)) in replies[3..].iter().zip(&calls) {
            assert_eq!(reply["result"]["isError"], true, "{name}: {reply}");
            assert_eq!(
                refusal(reply),
                "this flume MCP server runs flume 0.47.0, older than the host's flume 0.48.0, so it refuses each call and reads and writes nothing of the host's state: reconnect the server, or start a new session, and the host's flume 0.48.0 answers",
                "{name}"
            );
        }
        assert_eq!(
            read.get(),
            calls.len(),
            "the host's version read once a call"
        );
        assert_eq!(built.get(), 0, "no core built");

        // A prerelease is older than its release, and an earlier
        // prerelease than a later one, by SemVer precedence: the agent
        // program's plugin spec's "A prerelease of the host's version".
        let status = [
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "status", "arguments": {}}}),
        ];
        for (own, hosts) in [("0.48.0-pre.2", "0.48.0"), ("0.48.0-pre.1", "0.48.0-pre.2")] {
            let replies = session(&status, Some(own), &|| Ok(hosts.to_string()), &build);
            assert_eq!(replies.len(), 1, "{own}");
            assert_eq!(replies[0]["result"]["isError"], true, "{own}: {replies:?}");
            assert_eq!(
                refusal(&replies[0]),
                format!(
                    "this flume MCP server runs flume {own}, older than the host's flume {hosts}, so it refuses each call and reads and writes nothing of the host's state: reconnect the server, or start a new session, and the host's flume {hosts} answers"
                ),
                "{own}"
            );
        }
        assert_eq!(built.get(), 0, "no core built for a prerelease");
    }

    #[test]
    fn a_server_of_no_version_refuses_each_call_while_the_host_names_a_release() {
        // A server whose package names no version, while flume host's hello
        // names 0.48.0, and while it names 0.0.0: no version counts older
        // than every version, so its call is refused, marked an error,
        // calling it a flume of no version and naming its revision, the
        // host's version and how to reconnect, and no core is built
        // (an-older-flume-mcp-server-refuses-each-call,
        // a-tool-reads-its-version-from-the-package-that-installed-it).
        let status = [
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "status", "arguments": {}}}),
        ];
        let built = Cell::new(0);
        let build = || -> Result<Engine, String> {
            built.set(built.get() + 1);
            Err("this test builds no core".into())
        };
        for hosts in ["0.48.0", "0.0.0"] {
            let replies = session(&status, None, &|| Ok(hosts.to_string()), &build);
            assert_eq!(replies.len(), 1, "{hosts}");
            assert_eq!(
                replies[0]["result"]["isError"], true,
                "{hosts}: {replies:?}"
            );
            assert_eq!(
                refusal(&replies[0]),
                format!(
                    "this flume MCP server runs a flume of no version, revision {}, older than the host's flume {hosts}, so it refuses each call and reads and writes nothing of the host's state: reconnect the server, or start a new session, and the host's flume {hosts} answers",
                    crate::version::REVISION
                ),
                "{hosts}"
            );
        }
        assert_eq!(built.get(), 0, "no core built");
    }

    #[test]
    fn a_server_not_older_goes_on_to_the_tool() {
        // A newer server, by SemVer precedence, a host's version of none,
        // whatever the server's own, the same version, and no flume host
        // answering: no call is refused for its version, and each goes on
        // to the tool, here a build that refuses with the test's own words
        // (the agent program's plugin spec's "A newer server, a release
        // of none, and no flume host").
        let built = Cell::new(0);
        let build = || -> Result<Engine, String> {
            built.set(built.get() + 1);
            Err("the test's own core refuses".into())
        };
        let wake = [
            json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "wake", "arguments": {"address": "east/planner"}}}),
        ];
        let nowhere = std::env::temp_dir()
            .join(format!("fmcp-none-{}", std::process::id()))
            .join("host.sock");
        let unanswered = || crate::served::version_at(&nowhere);
        assert!(unanswered().is_err(), "no flume host answers there");
        let hosts: Vec<(Option<&str>, Box<HostVersion<'_>>)> = vec![
            (Some("0.48.0"), Box::new(|| Ok("0.47.0".to_string()))),
            (Some("0.48.0"), Box::new(|| Ok("0.48.0-pre.2".to_string()))),
            (Some("0.47.0"), Box::new(|| Ok(String::new()))),
            (Some("0.47.0"), Box::new(|| Ok("0.0.0".to_string()))),
            (Some("0.47.0"), Box::new(|| Ok("dev".to_string()))),
            (
                Some("0.47.0"),
                Box::new(|| Ok("0.47.0+build.1".to_string())),
            ),
            (None, Box::new(|| Ok(String::new()))),
            (Some("0.47.0"), Box::new(|| Ok("0.47.0".to_string()))),
            (Some("0.47.0"), Box::new(unanswered)),
        ];
        for (calls, (own, host)) in (1..).zip(&hosts) {
            let replies = session(&wake, *own, &**host, &build);
            assert_eq!(replies.len(), 1);
            assert_eq!(replies[0]["result"]["isError"], true, "{replies:?}");
            assert_eq!(
                refusal(&replies[0]),
                "the test's own core refuses",
                "{own:?}"
            );
            assert_eq!(built.get(), calls, "{own:?}: the call went on to the tool");
        }
    }

    /// command-line's "Goals and words over MCP".
    #[test]
    fn the_launch_tools_input_takes_goals_and_an_intents_words() {
        let arguments = json!({
            "kind": "fix",
            "name": "one",
            "intent": "ship",
            "intent_brief": "Checkout is quick.",
            "goals": "- Each page is quick.",
        });
        assert_eq!(unknown("launch", &arguments), None);
        let tools = tools();
        let launch = tools
            .as_array()
            .and_then(|tools| tools.iter().find(|tool| tool["name"] == "launch"))
            .expect("the launch tool");
        for taken in ["goals", "intent_brief"] {
            let property = &launch["inputSchema"]["properties"][taken];
            assert_eq!(property["type"], "string", "{taken}");
        }
        let words = words("launch", &arguments).expect("the launch's words");
        for pair in [
            ["--intent-brief", "Checkout is quick."],
            ["--goals", "- Each page is quick."],
        ] {
            assert!(words.windows(2).any(|two| two == pair), "{words:?}");
        }
    }

    #[test]
    fn each_acts_tool_gives_the_command_lines_words() {
        // A tool's arguments become the command line's words, each switch
        // by its long name and its words after `--`, so none is read as a
        // switch; a tool of no act's gives none.
        let launch = words(
            "launch",
            &json!({
                "kind": "acme/planner",
                "name": "tidy",
                "brief": "--tidy the notes",
                "recipient": ["east/planner", "ops"],
                "agent": ["model=opus"],
                "priority": -2,
            }),
        );
        assert_eq!(
            launch,
            Some(
                [
                    "launch",
                    "--kind",
                    "acme/planner",
                    "--name",
                    "tidy",
                    "--brief",
                    "--tidy the notes",
                    "--recipient",
                    "east/planner",
                    "--recipient",
                    "ops",
                    "--agent",
                    "model=opus",
                    "--priority=-2",
                ]
                .map(str::to_string)
                .to_vec()
            )
        );
        assert_eq!(
            words("wake", &json!({"address": "-east/planner"})),
            Some(["wake", "--", "-east/planner"].map(str::to_string).to_vec())
        );
        assert_eq!(
            words(
                "message",
                &json!({"target": "east/planner", "words": "--look"})
            ),
            Some(
                ["message", "--", "east/planner", "--look"]
                    .map(str::to_string)
                    .to_vec()
            )
        );
        assert_eq!(words("status", &json!({})), None);
    }

    /// The `launch` tool's input takes `drive`, a string, which the tool
    /// turns into `--drive`.
    #[test]
    fn the_launch_tools_input_takes_a_drive() {
        let tools = tools();
        let launch = tools
            .as_array()
            .expect("the tools")
            .iter()
            .find(|tool| tool["name"] == "launch")
            .expect("the launch tool");
        assert_eq!(
            launch["inputSchema"]["properties"]["drive"]["type"],
            "string"
        );
        assert_eq!(
            words(
                "launch",
                &json!({"kind": "fix", "name": "one", "drive": "drv-a"})
            ),
            Some(
                ["launch", "--kind", "fix", "--name", "one", "--drive", "drv-a"]
                    .map(str::to_string)
                    .to_vec()
            )
        );
    }

    /// command-line's "Rules over MCP": the `launch` tool's input takes
    /// `rule`, a list of strings, which the tool turns into one `--rule`
    /// each, in order
    /// (a-plan-and-a-brief-name-each-rule-that-their-work-must-keep).
    #[test]
    fn the_launch_tools_input_takes_rules() {
        let tools = tools();
        let launch = tools
            .as_array()
            .expect("the tools")
            .iter()
            .find(|tool| tool["name"] == "launch")
            .expect("the launch tool");
        let rule = &launch["inputSchema"]["properties"]["rule"];
        assert_eq!(rule["type"], "array");
        assert_eq!(rule["items"]["type"], "string");
        let asked = json!({"kind": "fix", "name": "one", "rule": ["b-rule@2", "a-rule@1"]});
        assert_eq!(
            words("launch", &asked),
            Some(
                [
                    "launch", "--kind", "fix", "--name", "one", "--rule", "b-rule@2", "--rule",
                    "a-rule@1",
                ]
                .map(str::to_string)
                .to_vec()
            )
        );
    }

    /// command-line's "A title over MCP": the `launch` tool's input takes
    /// `title`, a string, which the tool turns into `--title`
    /// (flume-lands-a-place-under-its-title-and-its-kinds-type).
    #[test]
    fn the_launch_tools_input_takes_a_title() {
        let tools = tools();
        let launch = tools
            .as_array()
            .expect("the tools")
            .iter()
            .find(|tool| tool["name"] == "launch")
            .expect("the launch tool");
        assert_eq!(
            launch["inputSchema"]["properties"]["title"]["type"],
            "string"
        );
        let title = "A settle reads each place once";
        let asked = json!({"kind": "fix", "name": "one", "title": title});
        assert_eq!(
            words("launch", &asked),
            Some(
                ["launch", "--kind", "fix", "--name", "one", "--title", title]
                    .map(str::to_string)
                    .to_vec()
            )
        );
    }

    /// command-line's "An id over MCP": the `launch` tool's input takes
    /// `id`, a string, which the tool turns into `--id`.
    #[test]
    fn the_launch_tools_input_takes_an_id() {
        let tools = tools();
        let launch = tools
            .as_array()
            .expect("the tools")
            .iter()
            .find(|tool| tool["name"] == "launch")
            .expect("the launch tool");
        assert_eq!(launch["inputSchema"]["properties"]["id"]["type"], "string");
        let asked = json!({"kind": "fix", "name": "one", "id": "try-1"});
        assert_eq!(
            words("launch", &asked),
            Some(
                ["launch", "--kind", "fix", "--name", "one", "--id", "try-1"]
                    .map(str::to_string)
                    .to_vec()
            )
        );
    }

    /// command-line's "A head named over MCP": the `launch` tool's input
    /// takes `take_up`, a string, which the tool turns into `--take-up`
    /// (one-live-place-for-each-repository-kind-and-name).
    #[test]
    fn the_launch_tools_input_takes_a_head_to_take_up() {
        let tools = tools();
        let launch = tools
            .as_array()
            .expect("the tools")
            .iter()
            .find(|tool| tool["name"] == "launch")
            .expect("the launch tool");
        assert_eq!(
            launch["inputSchema"]["properties"]["take_up"]["type"],
            "string"
        );
        let head = "5598233e9f0c2b3a5598233e9f0c2b3a5598233e";
        assert_eq!(
            words(
                "launch",
                &json!({"kind": "fix", "name": "one", "take_up": head})
            ),
            Some(
                [
                    "launch",
                    "--kind",
                    "fix",
                    "--name",
                    "one",
                    "--take-up",
                    head
                ]
                .map(str::to_string)
                .to_vec()
            )
        );
    }
}
