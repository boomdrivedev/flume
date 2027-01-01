//! What the terminal profiles read alike, kept once so no two of them
//! drift apart: the question a start's program shows read off a screen,
//! the program a terminal runs checked over the host's process table, the
//! label of the part that holds a repository's places on one base, the digest an
//! identity's records are named by, a word quoted for a POSIX shell, the
//! JSON records a profile keeps in the computer's own store, and what a watch on an
//! agent's exit heard for good. It is no profile
//! and names no tool (code-outside-a-profile-names-no-tool); each profile
//! calls it, and no profile calls another for it
//! (a-profile-implements-its-seams-interface-and-nothing-of-the-core).

use crate::host::process::{executable, parent, wrapped};
use flume_seams::{FolderTrust, Heard, PlaceRef, TerminalRecords, TrustForm, Wake, Watch};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Whether no call of a terminal's passes on the variable `name` of its
/// caller: one of the terminal's own, which begin with `own`, since they name
/// the caller's session, or one of a single start, since the terminal's
/// server and every other agent in it outlive that start
/// (an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment).
pub fn not_passed_on(own: &str, name: &std::ffi::OsStr) -> bool {
    let name = name.to_string_lossy();
    name.starts_with(own) || of_one_start().any(|of| of == name)
}

/// Each variable that is one start's alone: flume's own, and the one by
/// which a claim store gets the origin of an agent's claims.
pub fn of_one_start() -> impl Iterator<Item = &'static str> + Clone {
    let own = flume_core::OF_ONE_START.into_iter();
    own.chain([crate::profiles::claims::boom::CORRELATION_VARIABLE])
}

/// What a screen asks before a start's agent has said it started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    /// No question.
    Nothing,
    /// The question whether the agent may work in the place, in a form
    /// flume answers and naming the place or its repository, and whether
    /// its yes choice has the focus.
    Trust { focused: bool },
    /// Any other question, and why flume does not answer it.
    Other { why: String },
}

/// What `screen` asks, read by whole lines and never by a part of one,
/// less the focus mark and the spaces around it: `trust`'s question only
/// where a form's title and its yes choice both stand, and every path the
/// form names is one of `trust.folders`
/// (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
/// A yes choice that runs on into the next row is another choice, wrapped.
pub fn asked(screen: &str, trust: &FolderTrust) -> Asked {
    let rows: Vec<&str> = screen.lines().map(str::trim_end).collect();
    let choice = |at: &usize| {
        let row = unmarked(rows[*at], &trust.focus);
        trust.forms.iter().any(|form| form.choice == row) && !runs_on(&rows, *at, trust)
    };
    let Some(at) = (0..rows.len()).rev().find(choice) else {
        return match lists_choices(&rows, &trust.focus) {
            true => other("flume does not know this question"),
            false => Asked::Nothing,
        };
    };
    let titled = rows[..at]
        .iter()
        .enumerate()
        .rev()
        .find_map(|(title, row)| {
            let form = trust.forms.iter().find(|form| form.title == row.trim())?;
            Some((title, form))
        });
    let shown = unmarked(rows[at], &trust.focus);
    let Some((title, form)) = titled.filter(|(_, form)| form.choice == shown) else {
        return other("flume does not know this question by its title");
    };
    let paths = named(&rows[title + 1..at], form);
    if paths.is_empty() {
        return other("the question names no path");
    }
    if let Some(path) = paths.iter().find(|path| !is_one_of(path, &trust.folders)) {
        return other(&format!(
            "it names {path}, which is neither the place nor the repository it was cut from"
        ));
    }
    Asked::Trust {
        focused: !trust.focus.is_empty() && rows[at].trim_start().starts_with(&trust.focus),
    }
}

/// The words a start held at a question flume does not answer is given:
/// `why`, then what the terminal shows.
pub fn held_at(why: &str, screen: &str) -> String {
    format!("flume leaves this question to a person: {why}\n\n{screen}")
}

fn other(why: &str) -> Asked {
    Asked::Other { why: why.into() }
}

/// `row` less the focus mark and the spaces around it.
fn unmarked<'a>(row: &'a str, focus: &str) -> &'a str {
    let row = row.trim();
    match row.strip_prefix(focus) {
        Some(rest) => rest.trim_start(),
        None => row,
    }
}

/// The column the text of `row` begins at.
fn column(row: &str) -> usize {
    row.chars().take_while(|char| char.is_whitespace()).count()
}

/// Whether the choice at `at` runs on into the row under it: a row that
/// begins no further left than the choice's text.
fn runs_on(rows: &[&str], at: usize, trust: &FolderTrust) -> bool {
    let Some(next) = rows.get(at + 1).filter(|row| !row.is_empty()) else {
        return false;
    };
    let text = rows[at].chars().count() - unmarked(rows[at], &trust.focus).chars().count();
    column(next) >= text
}

/// Whether the last row of `rows` the focus mark leads is one of a list of
/// choices: a row beside it begins right of the mark. A prompt's own row
/// stands between rules or blank rows, which begin no further right.
fn lists_choices(rows: &[&str], focus: &str) -> bool {
    if focus.is_empty() {
        return false;
    }
    let Some(at) = rows
        .iter()
        .rposition(|row| row.trim_start().starts_with(focus))
    else {
        return false;
    };
    let beside = |row: Option<&&str>| {
        row.is_some_and(|row| !row.is_empty() && column(row) > column(rows[at]))
    };
    !unmarked(rows[at], focus).is_empty()
        && (beside(rows.get(at + 1)) || (at > 0 && beside(rows.get(at - 1))))
}

/// The paths a question of `form` names in `rows`, those under its title:
/// the first, and the folder the program was opened in where the form names
/// one, each put together where the screen was too narrow for it.
fn named(rows: &[&str], form: &TrustForm) -> Vec<String> {
    let rows = rows.iter().map(|row| row.trim());
    let rows = rows.skip_while(|row| row.is_empty());
    if form.wrapped.is_empty() {
        let path: String = rows.take_while(|row| !row.is_empty()).collect();
        return Some(path)
            .filter(|path| !path.is_empty())
            .into_iter()
            .collect();
    }
    let opened = |row: &str| {
        (!form.opened.is_empty())
            .then(|| row.strip_prefix(&form.opened))
            .flatten()
            .map(|path| path.trim_start().to_string())
    };
    let mut paths: Vec<String> = vec![];
    for row in rows {
        let bare = row.strip_prefix(&form.wrapped).map(str::trim_start);
        let text = bare.unwrap_or(row);
        match (paths.last_mut(), opened(text)) {
            (None, _) => paths.push(text.into()),
            (Some(_), Some(path)) => paths.push(path),
            (Some(path), None) if bare.is_some() => path.push_str(text),
            _ => break,
        }
    }
    paths
}

/// Whether `path` is one of `folders`, whole and equal once links are
/// resolved.
fn is_one_of(path: &str, folders: &[String]) -> bool {
    let resolved = Path::new(path).canonicalize().ok();
    folders.iter().any(|folder| {
        path == folder || (resolved.is_some() && Path::new(folder).canonicalize().ok() == resolved)
    })
}

/// A process a terminal says may run the agent's program: its id, its
/// arguments, its folder and its command line where the terminal gives
/// them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Running {
    pub pid: u32,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub cmdline: Option<String>,
}

/// Whether one of `processes` runs `program`, or the program a nix
/// wrapper at `program` runs in its place under its name ([`wrapped`]),
/// by the file the host's process table says it runs or, for a program a
/// script starts, the script's path among its arguments, a relative one
/// read in its folder; otherwise what each ran, in words a refusal
/// carries (a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name).
pub fn runs_program(processes: &[Running], program: &Path) -> Result<(), Vec<String>> {
    program_process(processes, program).map(|_| ())
}

/// The process of `processes` that runs `program`, by its id, read as
/// [`runs_program`] reads it; otherwise what each ran. Where several run
/// it, it is the one whose parent runs none of them, so a process the
/// program forks, a script's subshell among them, is read as the
/// program's own and never in its place; the first that runs it where the
/// host's process table names no such parent.
pub fn program_process(processes: &[Running], program: &Path) -> Result<u32, Vec<String>> {
    let mut wanted = vec![program.canonicalize().unwrap_or_else(|_| program.into())];
    wanted.extend(wrapped(program));
    let mut runs = vec![];
    let mut ran = vec![];
    for process in processes {
        let executable = executable(process.pid);
        let mut paths: Vec<PathBuf> = executable.iter().cloned().collect();
        for arg in &process.args {
            let path = Path::new(arg);
            if path.is_absolute() {
                paths.push(path.into());
            } else if arg.contains('/') {
                if let Some(cwd) = &process.cwd {
                    paths.push(cwd.join(path));
                }
            }
        }
        if paths
            .iter()
            .filter_map(|path| path.canonicalize().ok())
            .any(|path| wanted.contains(&path))
        {
            runs.push(process.pid);
            continue;
        }
        let cmdline = process
            .cmdline
            .clone()
            .or_else(|| (!process.args.is_empty()).then(|| process.args.join(" ")));
        ran.push(match (executable, cmdline) {
            (Some(path), Some(cmdline)) => format!("{} ({cmdline})", path.display()),
            (Some(path), None) => path.display().to_string(),
            (None, Some(cmdline)) => cmdline,
            (None, None) => format!("the process {}", process.pid),
        });
    }
    runs.iter()
        .find(|pid| parent(**pid).is_none_or(|parent| !runs.contains(&parent)))
        .or(runs.first())
        .copied()
        .ok_or(ran)
}

/// The label of the part that holds the places of a repository on one
/// base, `<repository> <base>`, the repository by its directory's name.
pub fn base_label(place: &PlaceRef) -> String {
    let repository = Path::new(&place.repository).file_name().map_or_else(
        || place.repository.clone(),
        |name| name.to_string_lossy().into_owned(),
    );
    format!("{repository} {}", place.base)
}

/// The first twelve hex digits of `text`'s SHA-256, which names an
/// identity's records and a start's folder, since an identity's `:`
/// would split a `PATH`.
pub fn digest(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .take(6)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// `text` quoted for a POSIX shell, whole, whatever it holds.
pub fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// The JSON file at `path`, which another program writes; none where it is
/// missing or not JSON.
pub fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

/// The records a profile keeps, told apart in no debug print.
#[derive(Clone)]
pub struct Records(pub Arc<dyn TerminalRecords>);

impl std::fmt::Debug for Records {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Records")
    }
}

impl std::ops::Deref for Records {
    type Target = dyn TerminalRecords;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

/// The JSON record under `key` of a profile's `records`; none where none
/// stands. Or why it cannot be read
/// (a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over).
pub fn read_record(records: &dyn TerminalRecords, key: &str) -> Result<Option<Value>, String> {
    let text = records.get(key)?;
    text.map(|text| record_in(key, &text)).transpose()
}

/// Each JSON record of a profile's `records` whose key starts with
/// `prefix`, with its key, in the order in which they were last written. Or
/// why they cannot be read.
pub fn every_record(
    records: &dyn TerminalRecords,
    prefix: &str,
) -> Result<Vec<(String, Value)>, String> {
    let texts = records.every(prefix)?.into_iter();
    texts
        .map(|(key, text)| record_in(&key, &text).map(|record| (key, record)))
        .collect()
}

/// `value` kept as the record under `key` of a profile's `records`; or why
/// it is not.
pub fn write_record(records: &dyn TerminalRecords, key: &str, value: &Value) -> Result<(), String> {
    records.put(key, &value.to_string())
}

/// The address of the session `id` of the terminal `program` on the server
/// at `socket`: `<program>:<id>@<8 hex>`, the first eight hex digits of the
/// SHA-256 of the socket's path. It is a recipient though nobody typed it,
/// so it holds no path. This function alone makes one.
pub fn address_of(program: &str, id: &str, socket: &Path) -> String {
    let mark: String = Sha256::digest(socket.as_os_str().as_encoded_bytes())
        .iter()
        .take(MARK / 2)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("{program}:{id}@{mark}")
}

/// How many hex digits of its socket's digest an address holds.
const MARK: usize = 8;

/// The address of the session `id` of `program` on the server at `socket`,
/// once the socket it stands for is kept in `records` under it. A process
/// that makes no records only names the address, and flume host keeps its
/// socket before anything rests on it. Or why it is not kept: an address that
/// stands for another socket keeps standing for it, since what waits for that
/// session would go to this one.
pub fn kept_address(
    records: &dyn TerminalRecords,
    program: &str,
    id: &str,
    socket: &Path,
) -> Result<String, String> {
    let address = address_of(program, id, socket);
    if records.makes() {
        let kept = read_record(records, &address)?;
        let other = kept
            .as_ref()
            .and_then(|kept| kept["socket"].as_str())
            .filter(|kept| Path::new(kept) != socket);
        if let Some(other) = other {
            return Err(format!(
                "the address {address} stands for a session of the server at {other}, so the one \
                 of the server at {} can not have it",
                socket.display()
            ));
        }
        write_record(records, &address, &serde_json::json!({ "socket": socket }))?;
    }
    Ok(address)
}

/// What a name says of a session of one terminal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Addressed {
    /// The session `id` on the server at `socket`.
    At { id: String, socket: PathBuf },
    /// An address whose socket this computer does not know: a session that
    /// is gone.
    Gone,
    /// No address of this terminal's.
    Other,
}

/// What `name` says of a session of `program`: `<program>:<id>@<8 hex>`,
/// its socket as `records` keep it, or `<program>:<id>@<socket>`, as a
/// person types it. Or why the records cannot be read.
pub fn addressed(
    records: &dyn TerminalRecords,
    program: &str,
    name: &str,
) -> Result<Addressed, String> {
    let of = name
        .strip_prefix(program)
        .and_then(|of| of.strip_prefix(':'));
    let Some((id, at)) = of.and_then(|of| of.split_once('@')) else {
        return Ok(Addressed::Other);
    };
    if id.is_empty() {
        return Ok(Addressed::Other);
    }
    if at.starts_with('/') {
        return Ok(Addressed::At {
            id: id.into(),
            socket: at.into(),
        });
    }
    let marks = |of: char| of.is_ascii_digit() || ('a'..='f').contains(&of);
    if at.len() != MARK || !at.chars().all(marks) {
        return Ok(Addressed::Other);
    }
    let record = read_record(records, name)?;
    let socket = record.and_then(|record| record["socket"].as_str().map(PathBuf::from));
    Ok(socket.map_or(Addressed::Gone, |socket| Addressed::At {
        id: id.into(),
        socket,
    }))
}

/// `name` as the address that flume keeps, where it names a session of
/// `program` by its socket's path; none where it does not. Or why its
/// socket is not kept.
pub fn address_typed(
    records: &dyn TerminalRecords,
    program: &str,
    name: &str,
) -> Result<Option<String>, String> {
    match addressed(records, program, name)? {
        Addressed::At { id, socket } => kept_address(records, program, &id, &socket).map(Some),
        Addressed::Gone | Addressed::Other => Ok(None),
    }
}

fn record_in(key: &str, text: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|error| format!("the terminal's record {key}: {error}"))
}

/// What one watch on an agent's exit heard for good, and the wake it
/// calls once then (an-agent-lives-until-its-machine-sends-its-exit).
pub struct WatchCell {
    heard: std::sync::Mutex<Option<Heard>>,
    wake: Wake,
}

impl WatchCell {
    pub fn new(wake: Wake) -> std::sync::Arc<WatchCell> {
        std::sync::Arc::new(WatchCell {
            heard: std::sync::Mutex::new(None),
            wake,
        })
    }

    /// Hears `heard` for good, calling the wake once, where nothing was
    /// heard before.
    pub fn hear(&self, heard: Heard) {
        let first = {
            let mut kept = self
                .heard
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let first = kept.is_none();
            if first {
                *kept = Some(heard);
            }
            first
        };
        if first {
            (self.wake)();
        }
    }

    /// What it heard for good, nothing while it heard nothing.
    pub fn now(&self) -> Heard {
        self.heard
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
            .unwrap_or(Heard::Nothing)
    }
}

/// A watch that heard what it answers at its arming.
pub struct FixedWatch(pub Heard);

impl Watch for FixedWatch {
    fn heard(&self) -> Heard {
        self.0.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::process::{Command, Stdio};

    #[test]
    fn the_program_is_found_by_its_file_or_its_script_and_else_named() {
        // 32: this test's own process runs its own binary; a `sleep` runs
        // neither it nor a script of the test's, and is named with what it
        // ran; a script is found among its interpreter's arguments, a
        // relative one read in its folder.
        let this = std::env::current_exe().expect("this test's binary");
        let mine = Running {
            pid: std::process::id(),
            ..Running::default()
        };
        assert_eq!(runs_program(std::slice::from_ref(&mine), &this), Ok(()));
        let mut child = Command::new("sleep")
            .arg("600")
            .stdin(Stdio::null())
            .spawn()
            .expect("sleep");
        let sleeping = Running {
            pid: child.id(),
            args: vec!["sleep".into(), "600".into()],
            ..Running::default()
        };
        let ran = runs_program(std::slice::from_ref(&sleeping), &this);
        let scratch = std::env::temp_dir().join(format!("flume-common-{}", std::process::id()));
        fs::create_dir_all(&scratch).expect("a scratch folder");
        let script = scratch.join("agent");
        fs::write(&script, "#!/bin/sh\n").expect("a script");
        let by_script = Running {
            pid: child.id(),
            args: vec!["/bin/sh".into(), "./agent".into()],
            cwd: Some(scratch.clone()),
            ..Running::default()
        };
        let found = runs_program(&[by_script], &script);
        let _ = child.kill();
        let _ = child.wait();
        let _ = fs::remove_dir_all(&scratch);
        let ran = ran.expect_err("sleep is not this binary");
        assert_eq!(ran.len(), 1);
        assert!(ran[0].contains("sleep 600"), "{ran:?}");
        assert_eq!(found, Ok(()));
        assert_eq!(runs_program(&[], &this), Err(vec![]));
    }

    #[test]
    fn a_process_the_program_forks_is_its_own_and_not_in_its_place() {
        // design 10: this test's process runs its own binary, and so does
        // a child it starts, listed first; the program's process is this
        // test's, whose parent runs neither.
        let this = std::env::current_exe().expect("this test's binary");
        let mut child = Command::new("sleep")
            .arg("600")
            .stdin(Stdio::null())
            .spawn()
            .expect("sleep");
        let forked = Running {
            pid: child.id(),
            args: vec![this.to_string_lossy().into_owned()],
            ..Running::default()
        };
        let mine = Running {
            pid: std::process::id(),
            ..Running::default()
        };
        let read = program_process(&[forked.clone(), mine], &this);
        let alone = program_process(std::slice::from_ref(&forked), &this);
        let _ = child.kill();
        let _ = child.wait();
        assert_eq!(read, Ok(std::process::id()));
        assert_eq!(alone, Ok(forked.pid));
    }

    #[test]
    fn the_program_a_nix_wrapper_runs_in_its_place_is_the_program() {
        // 32: the settings name a makeWrapper script, as nixpkgs'
        // claude-code is on Linux, and the pane runs the file beside it
        // that the script execs under the program's name: that is the
        // program. A file of the program's name in another folder, run
        // under that name, is still another program, named.
        let scratch =
            std::env::temp_dir().join(format!("flume-common-wrapped-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        for dir in ["bin", "other"] {
            fs::create_dir_all(scratch.join(dir)).expect("a folder");
        }
        let executable = |path: &Path, words: &str| {
            fs::write(path, words).expect("a file");
            fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(0o755))
                .expect("made executable");
        };
        let (program, hidden, other) = (
            scratch.join("bin/claude"),
            scratch.join("bin/.claude-wrapped"),
            scratch.join("other/claude"),
        );
        executable(&hidden, "#!/bin/sh\nsleep 600\n");
        executable(&other, "#!/bin/sh\nsleep 600\n");
        executable(
            &program,
            &format!(
                "#! /bin/bash -e\nexport DISABLE_AUTOUPDATER='1'\n\
                 PATH='/nix/store/x-socat/bin'${{PATH:+':'}}$PATH\nexport PATH\n\
                 exec -a \"$0\" \"{}\"  \"$@\" \n",
                hidden.display()
            ),
        );
        let run = |file: &Path| {
            let child = Command::new(file)
                .stdin(Stdio::null())
                .spawn()
                .expect("a stand-in");
            // The kernel runs a script as its interpreter given the
            // script's path.
            let running = Running {
                pid: child.id(),
                args: vec!["/bin/sh".into(), file.display().to_string()],
                ..Running::default()
            };
            (child, running)
        };
        let (mut wrapped_child, wrapped) = run(&hidden);
        let (mut other_child, another) = run(&other);
        let found = runs_program(std::slice::from_ref(&wrapped), &program);
        let refused = runs_program(std::slice::from_ref(&another), &program);
        for child in [&mut wrapped_child, &mut other_child] {
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = fs::remove_dir_all(&scratch);
        assert_eq!(found, Ok(()));
        let ran = refused.expect_err("another folder's claude is not the program");
        assert!(ran[0].contains(&other.display().to_string()), "{ran:?}");
    }

    #[test]
    fn a_bases_label_is_its_repositorys_folder_and_its_base() {
        let place = PlaceRef {
            repository: "/home/me/acme".into(),
            location: "/state/places/r/fix--one".into(),
            branch: "fix/one".into(),
            base: "bolt/the-surfaces".into(),
            drive: "local".into(),
        };
        assert_eq!(base_label(&place), "acme bolt/the-surfaces");
    }

    #[test]
    fn a_digest_is_twelve_hex_digits_of_the_texts_sha256() {
        assert_eq!(digest("abc"), "ba7816bf8f01");
        assert_eq!(digest("r1/fix--one/code/1").len(), 12);
        assert_ne!(digest("a"), digest("b"));
    }

    #[test]
    fn a_word_is_quoted_whole_for_a_shell() {
        assert_eq!(quoted("plain"), "'plain'");
        assert_eq!(quoted("it's $HOME"), "'it'\\''s $HOME'");
        let output = Command::new("/bin/sh")
            .arg("-c")
            .arg(format!("printf %s {}", quoted("a 'b'\n$c \u{e9}")))
            .output()
            .expect("sh runs");
        assert_eq!(String::from_utf8_lossy(&output.stdout), "a 'b'\n$c \u{e9}");
    }

    #[test]
    fn an_address_holds_no_path_and_its_socket_is_kept_under_it() {
        // One text for each socket, the same for the session a command runs
        // in and for the one a person types; one that no record names is
        // gone, and a record that cannot be kept gives no address.
        let records = flume_fakes::FakeTerminalRecords::default();
        let socket = Path::new("/run/h.sock");
        let address = address_of("herdr", "w1:p2", socket);
        let mark = address.strip_prefix("herdr:w1:p2@").expect("its form");
        assert_eq!(mark, &digest("/run/h.sock")[..8]);
        let read = |name: &str| addressed(&records, "herdr", name);
        let at = Addressed::At {
            id: "w1:p2".into(),
            socket: socket.into(),
        };
        assert_eq!(read(&address), Ok(Addressed::Gone));
        assert_eq!(read("herdr:w1:p2@/run/h.sock"), Ok(at.clone()));
        assert_eq!(
            address_typed(&records, "herdr", "herdr:w1:p2@/run/h.sock"),
            Ok(Some(address.clone()))
        );
        assert_eq!(read(&address), Ok(at));
        assert_eq!(
            address_typed(&records, "herdr", &address),
            Ok(Some(address.clone()))
        );
        for other in [
            "operator",
            "herdr:@/s",
            "herdr:w1",
            "herdr:w1@s",
            "rex:b@/s",
        ] {
            assert_eq!(read(other), Ok(Addressed::Other), "{other}");
            assert_eq!(address_typed(&records, "herdr", other), Ok(None), "{other}");
        }
        // Two servers whose sockets give one mark: the first keeps it.
        let taken = address_of("herdr", "w1:p9", socket);
        let first = json!({"socket": "/run/first.sock"});
        write_record(&records, &taken, &first).expect("written");
        let refused = kept_address(&records, "herdr", "w1:p9", socket).expect_err("taken");
        for said in [&*taken, "/run/first.sock", "/run/h.sock"] {
            assert!(refused.contains(said), "{refused}");
        }
        assert_eq!(read_record(&records, &taken), Ok(Some(first)));
        records.unwritable(Some("the store is full"));
        assert_eq!(
            kept_address(&records, "herdr", "w1:p3", socket),
            Err("the store is full".into())
        );
    }

    #[test]
    fn a_record_is_written_and_read_back() {
        let records = flume_fakes::FakeTerminalRecords::default();
        assert_eq!(read_record(&records, "agent/one"), Ok(None));
        let record = json!({"block": "b1", "socket": "/s"});
        write_record(&records, "agent/one", &record).expect("written");
        assert_eq!(read_record(&records, "agent/one"), Ok(Some(record.clone())));
        assert_eq!(
            every_record(&records, "agent/"),
            Ok(vec![("agent/one".to_string(), record)])
        );
        records.put("agent/two", "not json").expect("a text");
        for said in [
            read_record(&records, "agent/two").map(|_| ()),
            every_record(&records, "agent/").map(|_| ()),
        ] {
            let said = said.expect_err("a record that is no JSON");
            assert!(said.contains("agent/two"), "{said}");
        }
        records.unwritable(Some("the store is full"));
        let refused = write_record(&records, "agent/one", &json!({}));
        assert_eq!(refused, Err("the store is full".into()));
        records.unreadable(Some("the store is shut"));
        let unread = read_record(&records, "agent/one");
        assert_eq!(unread, Err("the store is shut".into()));
    }
}
