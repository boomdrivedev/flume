//! What an open that herdr gave no answer left, found late
//! (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound,
//! an-agent-lives-until-its-machine-sends-its-exit).
//!
//! An open's calls are heard, and none is made after the first herdr
//! gives no answer. The open's record, written before herdr is asked to make anything, then stands
//! with those words. It names the start by a digest of its secret, never
//! the secret.
//!
//! A start so recorded is looked for at each ask: by its pane once known,
//! by its agent's herdr name, then by each pane of its server that no
//! record of flume's names. A pane is the start's where its shell carries
//! the start's secret, or, where the system hides the shell's environment,
//! as macOS hides that of its own `/bin/zsh`, where flume's pane shell,
//! which herdr ran under that secret, marked its process in the start's own
//! folder. A label or a folder is no proof. Nothing of the start runs once
//! two answered looks a call's bound apart find nothing, or once no server
//! runs at its socket.

use super::*;
use crate::host::{mark, process};
use crate::profiles::terminal::unanswered::{
    answered, found_something, left, millis, now_millis, Left, Look,
};
use std::time::UNIX_EPOCH;

/// herdr's calls that make something, by their first two words.
const MAKING: [[&str; 2]; 5] = [
    ["workspace", "create"],
    ["tab", "create"],
    ["pane", "split"],
    ["agent", "start"],
    ["pane", "run"],
];

/// herdr's calls of one open, each run by `runs` and heard by `silence`.
#[derive(Debug)]
struct Listened {
    runs: Arc<dyn Runs>,
    silence: Arc<Silence>,
}

impl Runs for Listened {
    fn run(&self, call: &HerdrCall<'_>) -> Result<(bool, String, String), NoAnswer> {
        self.silence.hear(
            MAKING.iter().any(|making| call.args.starts_with(making)),
            || self.runs.run(call),
            |words| naming(call.args, words),
        )
    }
}

/// `words`, of a call of herdr's with no answer, naming the call by its
/// first two words.
fn naming(args: &[&str], words: &str) -> String {
    let verb = args.iter().take(2).copied().collect::<Vec<_>>().join(" ");
    let group = format!("herdr {} did", args.first().copied().unwrap_or_default());
    match words.strip_prefix(&group) {
        Some(rest) => format!("herdr {verb} did{rest}"),
        None => format!("herdr {verb}: {words}"),
    }
}

/// What an open is recorded by before herdr is asked to make anything.
pub(super) struct Asked<'a> {
    pub identity: &'a Identity,
    pub command: &'a AgentCommand,
    /// The start's own folder, where its pane shell makes its mark.
    pub start: &'a Path,
    /// Whether it runs a command stage's run, not an agent.
    pub ran: bool,
    /// Whether its pane is made beside another, in no tab of the place's.
    pub beside: bool,
}

impl Herdr {
    /// `open`, an open or a run under `identity`, asked with its calls
    /// heard: what it answers, or unanswered in words naming the first
    /// call herdr gave no answer, nothing asked after it, nothing closed
    /// and its record kept with those words.
    pub(super) fn listened(
        &self,
        identity: &Identity,
        open: impl FnOnce(&Herdr) -> Opened,
    ) -> Opened {
        let silence = Arc::new(Silence::default());
        let mut herdr = self.clone().with_runs(Arc::new(Listened {
            runs: self.runs.clone(),
            silence: silence.clone(),
        }));
        herdr.silence = Some(silence.clone());
        let opened = open(&herdr);
        let key = self.agent_key(identity);
        answered(&silence, (&*self.records, key.as_str()), opened, |why| {
            Opened::Unanswered { why }
        })
    }

    /// Whether herdr gave a call of this open's no answer.
    pub(super) fn silent(&self) -> bool {
        self.silence
            .as_ref()
            .is_some_and(|silence| silence.why().is_some())
    }

    /// The open's record written, before herdr on `socket` is asked to
    /// make anything for it: the start by its identity and its
    /// secret's digest, its server, its place with its repository and base,
    /// and when it was asked.
    pub(super) fn record_asked(
        &self,
        place: &PlaceRef,
        socket: &Path,
        asked: &Asked<'_>,
    ) -> Result<(), String> {
        write_record(
            &*self.records,
            &self.agent_key(asked.identity),
            &json!({
                "identity": asked.identity,
                "socket": socket,
                "name": herdr_name(asked.identity),
                "place": (!asked.beside).then_some(&place.location),
                "tab": asked.identity.place,
                "repository": place.repository,
                "base": place.base,
                "label": base_label(place),
                "secret": asked.command.env.get(mark::MARK).map(|secret| mark::digest(secret)),
                "start": asked.start,
                "ran": asked.ran,
                "asked": now_millis(),
                "bound": millis(self.bound),
            }),
        )
    }

    /// `reason` as the refusal of an open that made no pane, its record
    /// gone with it, but where herdr gave a call of it no answer.
    pub(super) fn unmade(&self, identity: &Identity, reason: String) -> Opened {
        if !self.silent() {
            self.forget_agent(identity);
        }
        Opened::Refused { reason }
    }

    /// The record of the start under `identity` where its open went
    /// unanswered. Or why it cannot be read.
    pub(super) fn left(&self, identity: &Identity) -> Result<Option<Value>, String> {
        let record = self.agent_record(identity)?;
        Ok(record.filter(|record| record["unanswered"].is_string()))
    }

    /// Where what the unanswered open of `record` left is now. What is
    /// found is recorded, its pane with its tab and its workspace. Nothing
    /// found is gone only at a second look begun at least the open's bound
    /// after a first that found nothing, no other answer between them; the
    /// record then goes.
    pub(super) fn found_late(&self, identity: &Identity, mut record: Value) -> Found {
        let began = now_millis();
        let key = self.agent_key(identity);
        let kept = (&*self.records, key.as_str());
        let Some(socket) = record["socket"].as_str().map(PathBuf::from) else {
            return Found::Gone;
        };
        let look = self.look(&record, &socket);
        match left(kept, &mut record, (began, self.bound), look, "herdr") {
            Left::At(pane) => match self.complete(&key, record, &socket, &pane) {
                Ok(pane) => Found::At(pane),
                Err(reason) => Found::Unknown(reason),
            },
            Left::Gone => {
                self.forget_agent(identity);
                Found::Gone
            }
            Left::Unknown(why) => Found::Unknown(why),
        }
    }

    /// One look for what the open of `record` left on the server at
    /// `socket`.
    fn look(&self, record: &Value, socket: &Path) -> Look<Value> {
        if let Some(pane) = record["pane"].as_str() {
            match self.ask(socket, &["pane", "get", pane]) {
                Call::Answered(info) if info["pane"]["pane_id"].as_str() == Some(pane) => {
                    return Look::At(info["pane"].clone())
                }
                answer => {
                    if let Some(look) = unread(answer, "pane_not_found") {
                        return look;
                    }
                }
            }
        }
        if let Some(name) = record["name"]
            .as_str()
            .filter(|_| record["ran"].as_bool() != Some(true))
        {
            match self.ask(socket, &["agent", "get", name]) {
                Call::Answered(answer)
                    if answer["agent"]["name"].as_str() == Some(name)
                        && answer["agent"]["pane_id"].is_string() =>
                {
                    return Look::At(answer["agent"].clone())
                }
                answer => {
                    if let Some(look) = unread(answer, "agent_not_found") {
                        return look;
                    }
                }
            }
        }
        self.look_through(record, socket)
    }

    /// The look through each pane of the server that no record of flume's
    /// names, by the start's secret.
    fn look_through(&self, record: &Value, socket: &Path) -> Look<Value> {
        let panes = match self.ask(socket, &["pane", "list"]) {
            Call::Answered(panes) => panes,
            answer => return unread(answer, "").unwrap_or(Look::Nothing),
        };
        let opened = match self.opened_panes() {
            Ok(opened) => opened,
            Err(reason) => return Look::Unread(reason),
        };
        let mut unreadable: Vec<&Value> = vec![];
        for pane in panes["panes"].as_array().into_iter().flatten() {
            let Some(id) = pane["pane_id"]
                .as_str()
                .filter(|id| !opened.contains(&(socket.to_path_buf(), (*id).to_string())))
            else {
                continue;
            };
            let shell = match self.ask(socket, &["pane", "process-info", "--pane", id]) {
                Call::Answered(info) => info["process_info"]["shell_pid"]
                    .as_u64()
                    .and_then(|pid| u32::try_from(pid).ok()),
                Call::Refused { code, .. } if code == "pane_not_found" => continue,
                Call::Refused { code, .. } if code != "server_not_running" => None,
                answer => return unread(answer, "").unwrap_or(Look::Nothing),
            };
            match shell.and_then(|shell| starts_shell(shell, record)) {
                Some(true) => return Look::At(pane.clone()),
                Some(false) => {}
                None => unreadable.push(pane),
            }
        }
        if unreadable.is_empty() {
            return Look::Nothing;
        }
        // A pane whose process cannot be read says something of the start
        // only in a workspace of its base's label, where the open would
        // have made it; elsewhere it is a person's.
        let workspaces = match self.ask(socket, &["workspace", "list"]) {
            Call::Answered(workspaces) => workspaces,
            answer => return unread(answer, "").unwrap_or(Look::Nothing),
        };
        let of_base: BTreeSet<&str> = workspaces["workspaces"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|workspace| workspace["label"].as_str() == record["label"].as_str())
            .filter_map(|workspace| workspace["workspace_id"].as_str())
            .collect();
        unreadable
            .into_iter()
            .find(|pane| {
                pane["workspace_id"]
                    .as_str()
                    .is_some_and(|workspace| of_base.contains(workspace))
            })
            .map_or(Look::Nothing, |pane| {
                Look::Unread(format!(
                    "the process of the pane {} in the workspace {} cannot be read, so it may be the start's",
                    field(pane, "pane_id"),
                    record["label"].as_str().unwrap_or_default()
                ))
            })
    }

    /// `record`, under `key`, completed with the `pane` found on `socket`,
    /// as an answered open records it: its tab and its workspace, each
    /// where the place or its base has no record of one there, so the next
    /// open in the base uses them and the place's tidy closes them
    /// (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
    fn complete(
        &self,
        key: &str,
        mut record: Value,
        socket: &Path,
        pane: &Value,
    ) -> Result<Pane, String> {
        let id = field(pane, "pane_id");
        let found = Pane {
            id: id.clone(),
            socket: socket.to_path_buf(),
        };
        if record["pane"].as_str() == Some(id.as_str()) && record["nothing_since"].is_null() {
            return Ok(found);
        }
        let (tab, workspace) = (field(pane, "tab_id"), field(pane, "workspace_id"));
        if let Some(location) = record["place"]
            .as_str()
            .filter(|_| !tab.is_empty() && !workspace.is_empty())
        {
            let place = PlaceRef {
                repository: field(&record, "repository"),
                location: location.to_string(),
                branch: String::new(),
                base: field(&record, "base"),
                drive: String::new(),
            };
            if self.base_record_on(&place, socket)?.is_none() {
                self.keep_workspace(&place, &workspace, socket)?;
            }
            if !self
                .tab_records(&place)?
                .iter()
                .any(|kept| kept.socket == socket)
            {
                self.keep_tab(&place, &tab, &workspace, socket, &field(&record, "tab"))?;
            }
        }
        record["pane"] = json!(id);
        found_something(&mut record);
        write_record(&*self.records, key, &record)?;
        Ok(found)
    }
}

/// An answer that found nothing as a look: none where herdr refused with
/// `absent`, or answered of another; no server, or unread in its words.
fn unread(answer: Call, absent: &str) -> Option<Look<Value>> {
    match answer {
        Call::Answered(_) => None,
        Call::Refused { code, .. } if code == absent => None,
        Call::Refused { code, .. } if code == "server_not_running" => Some(Look::NoServer),
        Call::Refused { code, words } => {
            Some(Look::Unread(format!("herdr refused ({code}): {words}")))
        }
        Call::Unanswered(words) => Some(Look::Unread(words)),
    }
}

/// Whether the shell `shell` of a pane is that of the start `record`
/// names: never where it began before the open was asked; by the secret its
/// environment carries; and, where the system hides that, by the mark
/// flume's pane shell made in the start's folder, naming its own process,
/// `shell` or one it runs. None where neither says.
fn starts_shell(shell: u32, record: &Value) -> Option<bool> {
    let asked = record["asked"].as_u64().unwrap_or_default() / 1000;
    if process::started(shell).is_some_and(|started| started < asked) {
        return Some(false);
    }
    let kept = mark::Mark::Digest(field(record, "secret"));
    if let Some(carries) = mark::carries(shell, &kept) {
        return Some(carries);
    }
    let marked = Path::new(record["start"].as_str()?).join(PANE_SHELL_RAN);
    let pid: u32 = fs::read_to_string(&marked).ok()?.trim().parse().ok()?;
    let at = fs::metadata(&marked)
        .and_then(|meta| meta.modified())
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_secs();
    // A process that began after the mark was made took its id since.
    let made_it = process::started(pid).is_some_and(|started| started <= at);
    (made_it && (pid == shell || process::parent(pid) == Some(shell))).then_some(true)
}
