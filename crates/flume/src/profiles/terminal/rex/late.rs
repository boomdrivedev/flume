//! What an open that Rex gave no answer left, found late
//! (rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is,
//! an-agent-lives-until-its-machine-sends-its-exit).
//!
//! An open's calls are heard, and none is made after the first Rex gives
//! no answer; the record its claim made then stands with those words. It
//! names the start by a digest of its secret, never the secret. A start so
//! recorded is looked for at each ask by its Rex name, the label its block
//! has from the call that makes it, in each Rex session of its server. A
//! block whose child is read without the start's secret is another's. Once
//! found, its block, its window and its Rex session are recorded as an
//! answered open records them, and its record is as that open's.

use super::*;
use crate::host::mark;
use crate::profiles::terminal::unanswered::{
    answered, found_something, left, millis, now_millis, Left, Look, NoAnswer, Silence,
};

/// The methods of Rex's API that make a start's block.
const MAKING: [&str; 3] = ["session.create", "session.new_window", "session.new_split"];

/// Rex's calls of one open, each run by `runs` and heard by `silence`.
#[derive(Debug)]
struct Listened {
    runs: Arc<dyn RexRuns>,
    silence: Arc<Silence>,
}

impl RexRuns for Listened {
    fn run(&self, call: &RexCall<'_>) -> Result<RexRan, NoAnswer> {
        self.silence.hear(
            call.args.iter().any(|arg| MAKING.contains(arg)),
            || self.runs.run(call),
            str::to_string,
        )
    }
}

/// A start's block found late: where it is, its window, the view of its
/// Rex session, and the Rex sessions its server lists.
struct Late {
    located: Located,
    window: String,
    view: Value,
    sessions: Vec<String>,
}

impl Rex {
    /// `open`, the part of an open or a run under `identity` that asks Rex
    /// anything for it, asked with its calls heard: what it answers, or
    /// unanswered in words naming the first call Rex gave no answer,
    /// nothing asked after it, nothing closed and its record kept with
    /// those words.
    pub(super) fn listened(
        &self,
        identity: &Identity,
        open: impl FnOnce(&Rex) -> Opened,
    ) -> Opened {
        let silence = Arc::new(Silence::default());
        let mut rex = self.clone().with_runs(Arc::new(Listened {
            runs: self.runs.clone(),
            silence: silence.clone(),
        }));
        rex.silence = Some(silence.clone());
        let opened = open(&rex);
        let key = self.agent_key(identity);
        answered(&silence, (&*self.records, key.as_str()), opened, |why| {
            Opened::Unanswered { why }
        })
    }

    /// Whether Rex gave a call of this open's no answer.
    pub(super) fn silent(&self) -> bool {
        self.silence
            .as_ref()
            .is_some_and(|silence| silence.why().is_some())
    }

    /// What the record of an open in `place` at `at` holds for a look for
    /// what it left, added to `record` before Rex is asked anything for it:
    /// its server, its secret's digest, its base and its bound.
    pub(super) fn asked(
        &self,
        record: &mut Value,
        place: &PlaceRef,
        command: &AgentCommand,
        at: &OpenIn,
    ) {
        let socket = match at {
            OpenIn::Own => self.socket(None).ok(),
            OpenIn::Session { name } => self.socket(Some(name)).ok(),
            OpenIn::Beside { pane } => self.named_block(pane).ok().map(|beside| beside.socket),
        };
        record["socket"] = json!(socket);
        record["repository"] = json!(place.repository);
        record["base"] = json!(place.base);
        record["secret"] = json!(command
            .env
            .get(mark::MARK)
            .map(|secret| mark::digest(secret)));
        record["bound"] = json!(millis(self.bound));
    }

    /// Where the block of the start under `identity` is: as its record
    /// names it, and, where its open went unanswered, as a look for what it
    /// left finds it; none where no record stands, or one whose open Rex
    /// has yet to answer; not known where its record cannot be read.
    pub(super) fn found(&self, identity: &Identity) -> Option<Left<Located>> {
        let key = self.agent_key(identity);
        let mut record = match self.agent_record(identity) {
            Ok(record) => record?,
            Err(reason) => return Some(Left::Unknown(reason)),
        };
        if !record["unanswered"].is_string() {
            return located_in(&record).map(Left::At);
        }
        let began = now_millis();
        let look = match record["socket"].as_str().map(PathBuf::from) {
            Some(socket) => self.look(&record, &socket),
            None => Look::NoServer,
        };
        let kept = (&*self.records, key.as_str());
        Some(
            match left(kept, &mut record, (began, self.bound), look, "Rex") {
                Left::At(late) => match self.complete(&key, record, &late) {
                    Ok(()) => Left::At(late.located),
                    Err(reason) => Left::Unknown(reason),
                },
                Left::Gone => {
                    self.forget(identity);
                    Left::Gone
                }
                Left::Unknown(why) => Left::Unknown(why),
            },
        )
    }

    /// One look for the block of `record` on the server at `socket`.
    fn look(&self, record: &Value, socket: &Path) -> Look<Late> {
        let unread = |call: Call| match call {
            call if call.no_server() => Look::NoServer,
            call => Look::Unread(call.answer().err().unwrap_or_default()),
        };
        let listed = match self.ask(socket, &["api", "call", "session.list"]) {
            Call::Answered(listed) => listed,
            call => return unread(call),
        };
        let sessions = listed_sessions(&listed);
        let name = record["name"].as_str();
        for session in &sessions {
            let view = match self.ask(socket, &["api", "call", "-s", session, "session.view"]) {
                Call::Answered(view) => view,
                Call::Refused(words) if words.contains("not found") => continue,
                call => return unread(call),
            };
            for window in view["windows"].as_array().into_iter().flatten() {
                for (id, label) in window_blocks(window) {
                    if label.is_none() || label.as_deref() != name {
                        continue;
                    }
                    let located = Located {
                        block: Block {
                            id,
                            socket: socket.to_path_buf(),
                        },
                        session: Some(session.clone()),
                    };
                    let process = match self.block_call(&located, "process") {
                        Call::Answered(process) => process,
                        call if call.block_gone(&located.block.id) => continue,
                        call => return unread(call),
                    };
                    if !anothers(&process, record) {
                        return Look::At(Late {
                            located,
                            window: window["window_id"].as_str().unwrap_or_default().into(),
                            view: view.clone(),
                            sessions: sessions.clone(),
                        });
                    }
                }
            }
        }
        Look::Nothing
    }

    /// `record`, under `key`, completed with the block found, and the place's
    /// window and its base's Rex session recorded where no record names one
    /// that still stands, so the next open in the base uses them and the
    /// place's tidy closes them
    /// (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
    fn complete(&self, key: &str, mut record: Value, late: &Late) -> Result<(), String> {
        let socket = &late.located.block.socket;
        let session = late.located.session.as_deref().unwrap_or_default();
        if let Some(location) = record["place"].as_str().filter(|_| !late.window.is_empty()) {
            let of = |name: &str| record[name].as_str().unwrap_or_default().to_string();
            let place = PlaceRef {
                repository: of("repository"),
                location: location.into(),
                branch: String::new(),
                base: of("base"),
                drive: String::new(),
            };
            let stands = |session: &str| late.sessions.iter().any(|listed| listed == session);
            let base = self.base_records(&place)?.into_iter();
            if !base
                .filter(|kept| kept.socket == *socket)
                .any(|kept| stands(&kept.id))
            {
                self.keep_session(&place, session, socket)?;
            }
            let windows = self.window_records(&place)?.into_iter();
            if !windows.filter(|kept| kept.socket == *socket).any(|kept| {
                let within = kept.value["session"].as_str().unwrap_or_default();
                stands(within) && (within != session || holds_window(&late.view, &kept.id))
            }) {
                self.keep_window(&place, &late.window, session, socket, &place_short(&place))?;
            }
        }
        record["block"] = json!(late.located.block.id);
        record["session"] = json!(session);
        found_something(&mut record);
        if let Some(fields) = record.as_object_mut() {
            fields.remove("unanswered");
        }
        write_record(&*self.records, key, &record)
    }
}

/// Whether the view `view` holds the window `window`.
fn holds_window(view: &Value, window: &str) -> bool {
    view["windows"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|listed| listed["window_id"].as_str() == Some(window))
}

/// Whether the child of a block's `process` is read without the secret of
/// the start `record` names. One that cannot be read says nothing against
/// its label, as macOS hides the environment of the start script's shell.
fn anothers(process: &Value, record: &Value) -> bool {
    let child = process["child"]["pid"]
        .as_u64()
        .and_then(|pid| u32::try_from(pid).ok());
    let Some((child, secret)) = child.zip(record["secret"].as_str()) else {
        return false;
    };
    mark::carries(child, &mark::Mark::Digest(secret.into())) == Some(false)
}
