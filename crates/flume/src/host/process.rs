//! The host's process table and a program found on a `PATH`, read by any
//! profile that asks what a process runs: the terminal's, for the program
//! in a pane's foreground, or the one a nix wrapper of it runs in its
//! place (a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name);
//! the agent program's, for the program its hook runs under
//! (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word);
//! a program run to its end under a bound, as a window's profile runs the
//! program that hands the display its window; every process of the
//! host's user, as the agent program's profile reads which of them runs a
//! session; and a process's environment, as the host's end of a start's
//! hold reads which processes carry the start's mark
//! (every-process-of-a-stages-agent-ends-with-the-agent). No tool is named here (code-outside-a-profile-names-no-tool),
//! and no profile calls another for it
//! (a-profile-implements-its-seams-interface-and-nothing-of-the-core).

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{mpsc, Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// The file that `program`, a name, finds on the folders of `path`: the first
/// that may run, as a start by that name takes.
pub fn found_on(path: &std::ffi::OsStr, program: &std::path::Path) -> Option<std::path::PathBuf> {
    std::env::split_paths(path)
        .map(|folder| folder.join(program))
        .find(|candidate| {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(candidate)
                .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        })
}

/// What a program run under a bound answered: whether it exited
/// succeeding, its exit code, none where a signal ended it, with its
/// errors' words, or no exit within the bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bounded {
    Exited {
        success: bool,
        code: Option<i32>,
        errors: String,
    },
    Unanswered,
}

/// `command` run to its end within `bound`, in a process group of its
/// own, its input and output closed and its errors read. It answers the
/// exit, or the words it could not be run with where it could not. Once
/// the bound has passed, it ends the group, leaves nothing waiting on it
/// and answers no exit
/// (flumes-one-process-is-its-resident-and-no-other-command-waits-on-the-merge-queue).
pub fn run_bounded(command: Command, bound: Duration) -> Result<Bounded, String> {
    run_under(command, None, bound, false).map(|ran| ran.bounded)
}

/// `command` run as [`run_bounded`] runs it, its output read too: the
/// exit and the output, none where it answered no exit within `bound`.
pub fn run_bounded_read(
    command: Command,
    bound: Duration,
) -> Result<(Bounded, Option<String>), String> {
    run_under(command, None, bound, true)
        .map(|ran| (ran.bounded, ran.output.map(|output| output.words())))
}

/// What a program that [`run_bounded_whole`] ran came to.
#[derive(Debug)]
pub struct Whole {
    pub ended: Bounded,
    /// All that it printed on its output, byte for byte, or why there is no
    /// such text; none where it answered no exit within its bound.
    pub output: Option<Result<String, String>>,
    /// What it printed on its errors, whichever way it ended.
    pub errors: String,
}

/// `command` run as [`run_bounded_read`] runs it with `input` on its
/// standard input, its output given only where it was read to its end and is
/// UTF-8 text. A command that reads less of its input than all has not
/// failed.
pub fn run_bounded_whole(command: Command, input: &str, bound: Duration) -> Result<Whole, String> {
    let ran = run_under(command, Some(input), bound, true)?;
    let errors = match (&ran.bounded, ran.late) {
        (Bounded::Exited { errors, .. }, _) => errors.clone(),
        (Bounded::Unanswered, Some(late)) => late.by(Instant::now() + LATE).words(),
        (Bounded::Unanswered, None) => String::new(),
    };
    Ok(Whole {
        ended: ran.bounded,
        output: ran.output.map(Output::whole),
        errors: errors.trim().to_string(),
    })
}

/// How long the errors of a program that was ended at its bound are read
/// for: its group is gone by then, and what it printed stands in the pipe.
const LATE: Duration = Duration::from_secs(1);

/// How long the rest of an ended child's output is waited for, where a
/// process that it left running holds the pipe.
const REST: Duration = Duration::from_secs(5);

/// What a thread of its own reads of a child's pipe. It says at the end
/// whether it read the pipe to its end.
struct Reading {
    read: Arc<Mutex<Vec<u8>>>,
    ended: mpsc::Receiver<bool>,
}

/// What was read of a child's pipe, and whether that is all of it.
struct Output {
    read: Vec<u8>,
    ended: bool,
}

impl Output {
    /// What was read, whole or not, each byte that is no UTF-8 replaced.
    fn words(&self) -> String {
        String::from_utf8_lossy(&self.read).into_owned()
    }

    /// What was read as it was printed, or why that is no whole text.
    fn whole(self) -> Result<String, String> {
        if !self.ended {
            return Err(
                "what it printed could not be read to its end: a process that it left running can hold its output open"
                    .into(),
            );
        }
        String::from_utf8(self.read).map_err(|_| "what it printed is no UTF-8 text".into())
    }
}

impl Reading {
    /// What was read once the pipe ended, or by `deadline`: a process that
    /// the child left running can hold the pipe for as long as it runs.
    fn by(self, deadline: Instant) -> Output {
        let left = deadline.saturating_duration_since(Instant::now());
        let ended = self.ended.recv_timeout(left).unwrap_or(false);
        let read = self.read.lock().unwrap_or_else(PoisonError::into_inner);
        Output {
            read: read.clone(),
            ended,
        }
    }
}

/// A pipe of a child's read to its end on a thread of its own.
fn read_on_thread(pipe: Option<impl Read + Send + 'static>) -> Option<Reading> {
    pipe.map(|mut pipe| {
        let read = Arc::new(Mutex::new(vec![]));
        let (ends, ended) = mpsc::channel();
        let into = read.clone();
        std::thread::spawn(move || {
            let mut some = [0; 8192];
            let whole = loop {
                match pipe.read(&mut some) {
                    Ok(0) => break true,
                    Ok(count) => {
                        let mut into = into.lock().unwrap_or_else(PoisonError::into_inner);
                        into.extend_from_slice(&some[..count]);
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(_) => break false,
                }
            };
            let _ = ends.send(whole);
        });
        Reading { read, ended }
    })
}

/// What a run under a bound came to: its end, its output where it was read
/// and the program exited, and its errors still to read where it did not.
struct Ran {
    bounded: Bounded,
    output: Option<Output>,
    late: Option<Reading>,
}

/// `command` run to its end within `bound`, its output read where `read`
/// says so and closed otherwise, and its standard input `input` or closed.
fn run_under(
    mut command: Command,
    input: Option<&str>,
    bound: Duration,
    read: bool,
) -> Result<Ran, String> {
    command
        .stdin(match input {
            Some(_) => Stdio::piped(),
            None => Stdio::null(),
        })
        .stdout(if read { Stdio::piped() } else { Stdio::null() })
        .stderr(Stdio::piped());
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut child = command.spawn().map_err(|error| format!("{error}"))?;
    // Written on a thread of its own, since a child that reads nothing
    // leaves a long input standing in the pipe until it ends.
    if let (Some(mut pipe), Some(input)) = (child.stdin.take(), input.map(str::to_string)) {
        std::thread::spawn(move || {
            let _ = std::io::Write::write_all(&mut pipe, input.as_bytes());
        });
    }
    let output = read_on_thread(child.stdout.take());
    let errors = read_on_thread(child.stderr.take());
    let deadline = Instant::now() + bound;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let ends = deadline.min(Instant::now() + REST);
                let errors = errors.map(|read| read.by(ends).words());
                let output = output.map(|read| read.by(ends));
                return Ok(Ran {
                    bounded: Bounded::Exited {
                        success: status.success(),
                        code: status.code(),
                        errors: errors.unwrap_or_default().trim().to_string(),
                    },
                    output,
                    late: None,
                });
            }
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            Ok(None) => {
                if let Ok(group) = libc::pid_t::try_from(child.id()) {
                    // SAFETY: a signal sent to the process group the child
                    // leads, which this command made for it.
                    unsafe { libc::kill(-group, libc::SIGKILL) };
                }
                let _ = child.wait();
                return Ok(Ran {
                    bounded: Bounded::Unanswered,
                    output: None,
                    late: errors,
                });
            }
            Err(error) => return Err(format!("{error}")),
        }
    }
}

/// The program `program` names, by its path: as named where it holds a
/// `/`, else the first file of that name on `path`'s folders.
pub fn program_path(program: &str, path: &str) -> Option<PathBuf> {
    if program.contains('/') {
        return Some(PathBuf::from(program));
    }
    path.split(':')
        .filter(|dir| !dir.is_empty())
        .map(|dir| Path::new(dir).join(program))
        .find(|candidate| candidate.is_file())
}

/// The most of a file read for the words of a wrapper: a wrapper is a few
/// dozen kilobytes, the program it wraps hundreds of megabytes.
const WRAPPER_MOST: u64 = 1 << 20;

/// The programs a nix wrapper at `program` runs in its place, in the
/// order they run, the last the one that stays in the foreground: each
/// beside the program, in its folder, named `.<name>` or, as nixpkgs'
/// wrapProgram moves the program it wraps aside, `.<name>-wrapped` with
/// a `_` for each wrapping after the first; and each named by its path in
/// the words of the one before, makeWrapper's script and makeCWrapper's
/// binary alike. A wrapper execs its program under its own name, `exec
/// -a`, so the foreground runs the file beside it, under the name the
/// settings give. None where `program` is no such wrapper: a program that
/// runs one of any other name or folder in its place is not its wrapper,
/// and what it runs is another program
/// (a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name).
pub fn wrapped(program: &Path) -> Vec<PathBuf> {
    let Ok(program) = program.canonicalize() else {
        return vec![];
    };
    let (Some(folder), Some(name)) = (
        program.parent(),
        program.file_name().and_then(|name| name.to_str()),
    ) else {
        return vec![];
    };
    let hidden = |path: &Path| {
        path.parent() == Some(folder)
            && path
                .file_name()
                .and_then(|file| file.to_str())
                .and_then(|file| file.strip_prefix('.'))
                .and_then(|file| file.strip_prefix(name))
                .is_some_and(|rest| {
                    rest.is_empty()
                        || rest
                            .strip_prefix("-wrapped")
                            .is_some_and(|rest| rest.bytes().all(|byte| byte == b'_'))
                })
    };
    let needle = format!("/.{name}");
    let mut ran: Vec<PathBuf> = vec![];
    let mut at = program.clone();
    while let Some(words) = wrapper_words(&at) {
        let next = named_paths(&words, needle.as_bytes())
            .filter_map(|path| path.canonicalize().ok())
            .find(|path| hidden(path) && *path != program && !ran.contains(path));
        let Some(next) = next else {
            break;
        };
        ran.push(next.clone());
        at = next;
    }
    ran
}

/// The bytes of `file` where it is small enough to be a wrapper; none
/// where it is larger, or cannot be read.
fn wrapper_words(file: &Path) -> Option<Vec<u8>> {
    let mut bytes = vec![];
    std::fs::File::open(file)
        .ok()?
        .take(WRAPPER_MOST + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= WRAPPER_MOST).then_some(bytes)
}

/// Each absolute path in `words` that holds `needle`, whole: from the
/// `/` it begins with to the last byte a path holds, however it is
/// quoted or ended, a C string's `\0` among them.
fn named_paths<'a>(words: &'a [u8], needle: &'a [u8]) -> impl Iterator<Item = PathBuf> + 'a {
    let of_path =
        |byte: u8| byte >= 0x80 || byte.is_ascii_alphanumeric() || b"/._-+?=@~,%".contains(&byte);
    (0..words.len().saturating_sub(needle.len() - 1))
        .filter(move |&at| words[at..].starts_with(needle))
        .filter_map(move |at| {
            let start = words[..at]
                .iter()
                .rposition(|&byte| !of_path(byte))
                .map_or(0, |before| before + 1);
            let end = words[at..]
                .iter()
                .position(|&byte| !of_path(byte))
                .map_or(words.len(), |after| at + after);
            let path = std::str::from_utf8(&words[start..end]).ok()?;
            path.starts_with('/').then(|| PathBuf::from(path))
        })
}

/// The file a process runs, from the host's process table; none where it
/// cannot be read.
#[cfg(target_os = "macos")]
pub fn executable(pid: u32) -> Option<PathBuf> {
    let mut buffer = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: the buffer is as long as `PROC_PIDPATHINFO_MAXSIZE`, as
    // `proc_pidpath` asks.
    let length = unsafe {
        libc::proc_pidpath(
            pid as libc::c_int,
            buffer.as_mut_ptr().cast(),
            buffer.len() as u32,
        )
    };
    (length > 0).then(|| {
        buffer.truncate(length as usize);
        PathBuf::from(String::from_utf8_lossy(&buffer).into_owned())
    })
}

/// The file a process runs, from the host's process table; none where it
/// cannot be read.
#[cfg(not(target_os = "macos"))]
pub fn executable(pid: u32) -> Option<PathBuf> {
    std::fs::read_link(format!("/proc/{pid}/exe")).ok()
}

/// A process of the host as its process table gives it: its id, when it
/// started by the host's clock in seconds since the epoch, and its
/// arguments, as the process holds them now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub pid: u32,
    pub started: u64,
    pub args: Vec<String>,
}

/// Each process of the host this process may read, the host user's own
/// among them, from the process table itself, which a sandbox that
/// refuses to run a setuid `ps`, as a merge queue's checks run under,
/// lets it read; a process that ended while it was read left out, and
/// one whose arguments cannot be read listed with none; none where the
/// table cannot be listed.
#[cfg(target_os = "macos")]
pub fn listed() -> Option<Vec<Listed>> {
    // SAFETY: a null buffer of no length asks only for the count.
    let count = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    let count = usize::try_from(count).ok().filter(|count| *count > 0)?;
    // Room for the processes started since the count.
    let mut pids: Vec<libc::pid_t> = vec![0; count + count / 2 + 64];
    let size = libc::c_int::try_from(std::mem::size_of_val(pids.as_slice())).ok()?;
    // SAFETY: the buffer holds `size` bytes, as the call is told.
    let found = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast(), size) };
    let found = usize::try_from(found).ok().filter(|found| *found > 0)?;
    pids.truncate(found.min(pids.len()));
    Some(
        pids.into_iter()
            .filter_map(|pid| {
                let started = macos::started(pid)?;
                Some(Listed {
                    pid: u32::try_from(pid).ok().filter(|pid| *pid > 0)?,
                    started,
                    args: macos::args(pid).unwrap_or_default(),
                })
            })
            .collect(),
    )
}

#[cfg(target_os = "macos")]
mod macos {
    /// The parent of the process `pid`, from its BSD information.
    pub fn parent(pid: libc::pid_t) -> Option<u32> {
        // SAFETY: proc_bsdinfo is plain data, for which all zeroes is a value.
        let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
        let size = libc::c_int::try_from(std::mem::size_of::<libc::proc_bsdinfo>()).ok()?;
        // SAFETY: the buffer is one proc_bsdinfo, `size` bytes, as the call
        // is told.
        let read = unsafe {
            libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, (&raw mut info).cast(), size)
        };
        (read == size).then_some(info.pbi_ppid)
    }

    /// When the process `pid` started, from its BSD information.
    pub fn started(pid: libc::pid_t) -> Option<u64> {
        // SAFETY: proc_bsdinfo is plain data, for which all zeroes is a value.
        let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
        let size = libc::c_int::try_from(std::mem::size_of::<libc::proc_bsdinfo>()).ok()?;
        // SAFETY: the buffer is one proc_bsdinfo, `size` bytes, as the call
        // is told.
        let read = unsafe {
            libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, (&raw mut info).cast(), size)
        };
        (read == size).then_some(info.pbi_start_tvsec)
    }

    /// When the host booted, from `kern.boottime`, its seconds.
    pub fn booted() -> Option<u64> {
        let mut mib = [libc::CTL_KERN, libc::KERN_BOOTTIME];
        // SAFETY: timeval is plain data, for which all zeroes is a value.
        let mut boot: libc::timeval = unsafe { std::mem::zeroed() };
        let mut size: libc::size_t = std::mem::size_of::<libc::timeval>();
        // SAFETY: the buffer is one timeval, `size` bytes, as the call is
        // told.
        let read = unsafe {
            libc::sysctl(
                mib.as_mut_ptr(),
                2,
                (&raw mut boot).cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if read != 0 || size != std::mem::size_of::<libc::timeval>() {
            return None;
        }
        u64::try_from(boot.tv_sec)
            .ok()
            .filter(|seconds| *seconds > 0)
    }

    /// The system's records of sign-ins are read through one place of the
    /// whole process.
    static READS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// The words of a field of an entry of those records.
    fn given(field: &[libc::c_char]) -> Vec<u8> {
        let bytes = field.iter().map(|byte| byte.to_ne_bytes()[0]);
        bytes.take_while(|byte| *byte != 0).collect()
    }

    /// An entry of the system's history of sign-ins, sign-outs, boots and
    /// shutdowns.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Entry {
        pub kind: libc::c_short,
        pub line: Vec<u8>,
        pub user: Vec<u8>,
        /// The session that a sign-in began, which its sign-out names too.
        pub session: (Vec<u8>, libc::pid_t),
        pub at: u64,
    }

    /// The system's history, the oldest entry first.
    pub fn history() -> Vec<Entry> {
        // Of the system's own library, by its `utmpx.h`.
        extern "C" {
            fn setutxent_wtmp(forward: libc::c_int);
            fn getutxent_wtmp() -> *mut libc::utmpx;
            fn endutxent_wtmp();
        }
        let _reads = READS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut entries = vec![];
        // SAFETY: the lock has this thread alone read the history, and each
        // entry is copied before the next is asked for.
        unsafe {
            setutxent_wtmp(1);
            while let Some(entry) = getutxent_wtmp().as_ref() {
                entries.push(Entry {
                    kind: entry.ut_type,
                    line: given(&entry.ut_line),
                    user: given(&entry.ut_user),
                    session: (given(&entry.ut_id), entry.ut_pid),
                    at: u64::try_from(entry.ut_tv.tv_sec).unwrap_or_default(),
                });
            }
            endutxent_wtmp();
        }
        entries
    }

    /// When the system shut down, and when `user` signed out at the console,
    /// by `history`. A sign-out names no user, so it is told by the session of
    /// the sign-in before it.
    pub fn stops_in(history: &[Entry], user: &[u8]) -> Vec<u64> {
        let mut sessions = vec![];
        let mut stops = vec![];
        for entry in history {
            match entry.kind {
                libc::BOOT_TIME => sessions.clear(),
                libc::SHUTDOWN_TIME => stops.push(entry.at),
                libc::USER_PROCESS if entry.line == b"console" && entry.user == user => {
                    sessions.push(&entry.session);
                }
                libc::DEAD_PROCESS if sessions.contains(&&entry.session) => {
                    sessions.retain(|session| **session != entry.session);
                    stops.push(entry.at);
                }
                _ => {}
            }
        }
        stops
    }

    /// When the system shut down, and when this process's user signed out at
    /// the console, as its history has them.
    pub fn stops() -> Vec<u64> {
        user().map_or_else(Vec::new, |user| stops_in(&history(), &user))
    }

    /// When this process's user last signed in at the console, from the
    /// system's record of its sign-ins; none while they are not signed in
    /// there.
    pub fn signed_in() -> Option<u64> {
        let user = user()?;
        let _reads = READS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut last = None;
        // SAFETY: the lock has this thread alone read the record, and each
        // entry is read before the next is asked for.
        unsafe {
            libc::setutxent();
            while let Some(entry) = libc::getutxent().as_ref() {
                if entry.ut_type == libc::USER_PROCESS
                    && given(&entry.ut_line) == b"console"
                    && given(&entry.ut_user) == user
                {
                    last = last.max(u64::try_from(entry.ut_tv.tv_sec).ok());
                }
            }
            libc::endutxent();
        }
        last.filter(|seconds| *seconds > 0)
    }

    /// The name of this process's user.
    fn user() -> Option<Vec<u8>> {
        // SAFETY: passwd is plain data, for which all zeroes is a value.
        let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
        let mut buffer: Vec<libc::c_char> = vec![0; 16 * 1024];
        let mut found = std::ptr::null_mut();
        // SAFETY: the buffer is as long as the call is told, and outlives the
        // read of the name, which points into it.
        unsafe {
            let read = libc::getpwuid_r(
                libc::getuid(),
                &raw mut entry,
                buffer.as_mut_ptr(),
                buffer.len(),
                &raw mut found,
            );
            if read != 0 || found.is_null() || entry.pw_name.is_null() {
                return None;
            }
            Some(std::ffi::CStr::from_ptr(entry.pw_name).to_bytes().to_vec())
        }
    }

    /// The process `pid`'s arguments, from `KERN_PROCARGS2`.
    pub fn args(pid: libc::pid_t) -> Option<Vec<String>> {
        procargs(pid).map(|(args, _)| args)
    }

    /// The environment the process `pid` started with, from
    /// `KERN_PROCARGS2`, each `NAME=value`.
    pub fn environment(pid: libc::pid_t) -> Option<Vec<String>> {
        procargs(pid).map(|(_, environment)| environment)
    }

    /// The process `pid`'s arguments and the environment it started with,
    /// from `KERN_PROCARGS2`: the count of arguments, the program's path,
    /// then each argument, then each variable up to an empty string, every
    /// one ended by a NUL. None for a process of another user's or one
    /// that ended.
    fn procargs(pid: libc::pid_t) -> Option<(Vec<String>, Vec<String>)> {
        let mut mib = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
        let mut size: libc::size_t = 0;
        // SAFETY: a null buffer asks only for the size.
        let asked = unsafe {
            libc::sysctl(
                mib.as_mut_ptr(),
                3,
                std::ptr::null_mut(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if asked != 0 || size < 4 {
            return None;
        }
        let mut buffer = vec![0u8; size];
        // SAFETY: the buffer holds `size` bytes, as the call is told.
        let read = unsafe {
            libc::sysctl(
                mib.as_mut_ptr(),
                3,
                buffer.as_mut_ptr().cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if read != 0 || size < 4 {
            return None;
        }
        buffer.truncate(size);
        let count = usize::try_from(i32::from_ne_bytes(buffer[..4].try_into().ok()?)).ok()?;
        let rest = &buffer[4..];
        let path_end = rest.iter().position(|byte| *byte == 0)?;
        let rest = &rest[path_end..];
        let start = rest.iter().position(|byte| *byte != 0)?;
        let mut words = rest[start..]
            .split(|byte| *byte == 0)
            .map(|word| String::from_utf8_lossy(word).into_owned());
        let args = words.by_ref().take(count).collect();
        let environment = words.take_while(|word| !word.is_empty()).collect();
        Some((args, environment))
    }
}

/// Each process of the host this process may read, from `/proc`: its
/// start from its `stat`'s clock ticks after the boot `/proc/stat` names,
/// and its arguments from its `cmdline`; a process that ended while it was
/// read left out; none where `/proc` cannot be listed.
#[cfg(target_os = "linux")]
pub fn listed() -> Option<Vec<Listed>> {
    let boot = booted()?;
    // SAFETY: sysconf reads a value of the system's and changes nothing.
    let ticks = u64::try_from(unsafe { libc::sysconf(libc::_SC_CLK_TCK) })
        .ok()
        .filter(|ticks| *ticks > 0)?;
    let entries = std::fs::read_dir("/proc").ok()?;
    Some(
        entries
            .flatten()
            .filter_map(|entry| {
                let pid: u32 = entry.file_name().to_str()?.parse().ok()?;
                let stat = std::fs::read_to_string(entry.path().join("stat")).ok()?;
                // The fields after the program's name, which may hold any
                // character, `)` among them: the state is the third field,
                // and the start the twenty-second.
                let after = &stat[stat.rfind(')')? + 1..];
                let since_boot: u64 = after.split_whitespace().nth(19)?.parse().ok()?;
                let args = std::fs::read(entry.path().join("cmdline"))
                    .map(|bytes| {
                        bytes
                            .split(|byte| *byte == 0)
                            .filter(|arg| !arg.is_empty())
                            .map(|arg| String::from_utf8_lossy(arg).into_owned())
                            .collect()
                    })
                    .unwrap_or_default();
                Some(Listed {
                    pid,
                    started: boot + since_boot / ticks,
                    args,
                })
            })
            .collect(),
    )
}

/// When the process `pid` started, in seconds since the epoch, as
/// [`listed`] reads it; none for a process that is gone or that this
/// process may not read.
#[cfg(target_os = "macos")]
pub fn started(pid: u32) -> Option<u64> {
    macos::started(libc::pid_t::try_from(pid).ok().filter(|pid| *pid > 0)?)
}

/// When the process `pid` started, in seconds since the epoch, as
/// [`listed`] reads it from its `stat`; none for a process that is gone.
#[cfg(target_os = "linux")]
pub fn started(pid: u32) -> Option<u64> {
    let boot = booted()?;
    // SAFETY: sysconf reads a value of the system's and changes nothing.
    let ticks = u64::try_from(unsafe { libc::sysconf(libc::_SC_CLK_TCK) })
        .ok()
        .filter(|ticks| *ticks > 0)?;
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let after = &stat[stat.rfind(')')? + 1..];
    // A process that ended and waits to be reaped is gone.
    if after.split_whitespace().next() == Some("Z") {
        return None;
    }
    let since_boot: u64 = after.split_whitespace().nth(19)?.parse().ok()?;
    Some(boot + since_boot / ticks)
}

/// When the process `pid` started, on a system whose process table flume
/// does not read: none.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn started(_pid: u32) -> Option<u64> {
    None
}

/// When the host last booted, in seconds since the epoch, from
/// `kern.boottime`; none where it does not read
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
#[cfg(target_os = "macos")]
pub fn booted() -> Option<u64> {
    macos::booted()
}

/// When the host last booted, in seconds since the epoch, from the
/// `btime` of `/proc/stat`, which [`started`] and [`listed`] count each
/// process's start from; none where it does not read
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
#[cfg(target_os = "linux")]
pub fn booted() -> Option<u64> {
    std::fs::read_to_string("/proc/stat")
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("btime ")?.trim().parse().ok())
}

/// When the host last booted, on a system whose boot flume does not
/// read: none.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn booted() -> Option<u64> {
    None
}

/// When this process's user last signed in, in seconds since the epoch, from
/// the console's entry in the system's record of sign-ins; none where it holds
/// none.
#[cfg(target_os = "macos")]
pub fn signed_in() -> Option<u64> {
    macos::signed_in()
}

/// When this process's user last signed in, in seconds since the epoch: the
/// start of their manager under systemd, `systemd --user`, which the first
/// sign-in starts and the last sign-out ends. A user whose services linger
/// keeps it, and their agents, over a sign-out. None where it does not run.
#[cfg(target_os = "linux")]
pub fn signed_in() -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    // SAFETY: getuid reads the process's own user and changes nothing.
    let user = unsafe { libc::getuid() };
    let manages = |process: &Listed| {
        let program = process.args.first().map(Path::new);
        program.and_then(Path::file_name) == Some("systemd".as_ref())
            && process.args.iter().any(|arg| arg == "--user")
    };
    let owned = |process: &Listed| {
        let folder = Path::new("/proc").join(process.pid.to_string());
        std::fs::metadata(folder).is_ok_and(|of| of.uid() == user)
    };
    let managers = listed()?
        .into_iter()
        .filter(|process| manages(process) && owned(process));
    managers.map(|process| process.started).min()
}

/// When this process's user last signed in, on a system whose sign-ins flume
/// does not read: none.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn signed_in() -> Option<u64> {
    None
}

/// Each time that the system recorded its shutdown, or the sign-out of this
/// process's user from its console, in seconds since the epoch.
#[cfg(target_os = "macos")]
pub fn stops() -> Vec<u64> {
    macos::stops()
}

/// Each time that the system recorded its shutdown, in seconds since the
/// epoch, from `/var/log/wtmp`, which systemd writes. It records no end of a
/// user's manager, so no sign-out is among them, and a system without that
/// file gives none.
#[cfg(target_os = "linux")]
pub fn stops() -> Vec<u64> {
    let bytes = std::fs::read("/var/log/wtmp").unwrap_or_default();
    shutdowns(&bytes, cfg!(target_arch = "x86_64"))
}

/// The shutdowns among the records `bytes` of a wtmp, as glibc lays them out:
/// `compact` where a record's time has 32 bits, as on x86-64, and 64
/// otherwise. A shutdown is a change of run level whose user is `shutdown`.
#[cfg(any(target_os = "linux", test))]
fn shutdowns(bytes: &[u8], compact: bool) -> Vec<u64> {
    const RUN_LEVEL: [u8; 2] = 1i16.to_ne_bytes();
    let (size, at, wide) = if compact {
        (384, 340, 4)
    } else {
        (400, 344, 8)
    };
    let records = bytes.chunks_exact(size);
    let down = records.filter(|of| of[..2] == RUN_LEVEL && of[44..].starts_with(b"shutdown\0"));
    down.filter_map(|of| {
        let time = &of[at..at + wide];
        match wide {
            4 => time.try_into().ok().map(u32::from_ne_bytes).map(u64::from),
            _ => time.try_into().ok().map(u64::from_ne_bytes),
        }
    })
    .collect()
}

/// Each recorded shutdown and sign-out, on a system whose record flume does not
/// read: none.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn stops() -> Vec<u64> {
    vec![]
}

/// The host's processes, on a system whose process table flume does not
/// read: none.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn listed() -> Option<Vec<Listed>> {
    None
}

/// The environment the process `pid` started with, each `NAME=value`, as
/// the host's process table gives it; none for a process of another
/// user's, one that ended, or where the table cannot be read.
#[cfg(target_os = "macos")]
pub fn environment(pid: u32) -> Option<Vec<String>> {
    macos::environment(libc::pid_t::try_from(pid).ok()?)
}

/// How long a read of a process's environment waits on an exec the
/// process is caught in. An exec lays out the environment within
/// milliseconds, even with every core of the host busy; one that takes
/// longer is held on its program's file, and the read answers none for
/// it, as for a process it may not read, so a listing of the host's
/// processes never waits on it for long.
#[cfg(target_os = "linux")]
const EXEC_BOUND: Duration = Duration::from_secs(1);

/// How long between two reads of a process caught in its exec.
#[cfg(target_os = "linux")]
const EXEC_PAUSE: Duration = Duration::from_millis(1);

/// The environment the process `pid` started with, from its `environ`,
/// each `NAME=value`; none for a process of another user's, one that
/// ended, or one whose environment is empty. A process caught in its exec,
/// as a child is just after its start returns on a loaded host, is read
/// once the exec has laid out its environment, within `EXEC_BOUND`.
#[cfg(target_os = "linux")]
pub fn environment(pid: u32) -> Option<Vec<String>> {
    let deadline = Instant::now() + EXEC_BOUND;
    environment_in(Path::new("/proc"), pid, || {
        std::thread::sleep(EXEC_PAUSE);
        Instant::now() < deadline
    })
}

/// The environment of the process `pid` in the process table at `table`,
/// laid out as `/proc`, from its `environ`. An exec gives the process its
/// new memory before it lays out the environment there, and `environ`
/// reads empty in between. So while the process's `stat` shows it caught
/// there, `pause` is called and both are read again, until `pause`
/// answers false. The `stat` is read first: the exec sets the process's
/// code only after the environment, so an `environ` read after a `stat`
/// that shows the exec through holds the environment.
#[cfg(any(target_os = "linux", test))]
fn environment_in(table: &Path, pid: u32, mut pause: impl FnMut() -> bool) -> Option<Vec<String>> {
    let folder = table.join(pid.to_string());
    loop {
        let stat = std::fs::read_to_string(folder.join("stat")).ok()?;
        let bytes = std::fs::read(folder.join("environ")).ok()?;
        let environment: Vec<String> = bytes
            .split(|byte| *byte == 0)
            .filter(|word| !word.is_empty())
            .map(|word| String::from_utf8_lossy(word).into_owned())
            .collect();
        if !environment.is_empty() {
            return Some(environment);
        }
        if !caught_in_exec(&stat) || !pause() {
            return None;
        }
    }
}

/// Whether a process's `stat` shows it caught in its exec: memory, its
/// `vsize` above 0, and no code yet, its `startcode` 0. A process with no
/// memory, a kernel's own or one that ended, gives 0 for both, and one
/// this process may not read gives 1 for its code.
#[cfg(any(target_os = "linux", test))]
fn caught_in_exec(stat: &str) -> bool {
    let Some(name_end) = stat.rfind(')') else {
        return false;
    };
    // The fields after the program's name, which may hold any character,
    // start at the third, the state: `vsize` is the twenty-third field,
    // and `startcode` the twenty-sixth.
    let fields: Vec<&str> = stat[name_end + 1..].split_whitespace().collect();
    let field = |n: usize| {
        fields
            .get(n - 3)
            .and_then(|field| field.parse::<u64>().ok())
    };
    matches!((field(23), field(26)), (Some(vsize), Some(0)) if vsize > 0)
}

/// A process's environment, on a system whose process table flume does
/// not read: none.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn environment(_pid: u32) -> Option<Vec<String>> {
    None
}

/// The processes of the host whose parent is `pid`, as the process table
/// gives them, a terminal's own process among them where it starts the
/// program under it; none where the table cannot be read.
pub fn children(pid: u32) -> Vec<Listed> {
    listed()
        .unwrap_or_default()
        .into_iter()
        .filter(|process| parent(process.pid) == Some(pid))
        .collect()
}

/// The parent of the process `pid`, from the host's process table; none
/// where it cannot be read.
#[cfg(target_os = "macos")]
pub fn parent(pid: u32) -> Option<u32> {
    macos::parent(libc::pid_t::try_from(pid).ok()?)
}

/// The parent of the process `pid`, from its `stat`, the field after its
/// state; none where it cannot be read.
#[cfg(target_os = "linux")]
pub fn parent(pid: u32) -> Option<u32> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat[stat.rfind(')')? + 1..]
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

/// The parent of a process, on a system whose process table flume does
/// not read: none.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn parent(_pid: u32) -> Option<u32> {
    None
}

/// The file this process's parent runs; none where it cannot be read.
pub fn parent_executable() -> Option<PathBuf> {
    executable(std::os::unix::process::parent_id())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// seam-contracts' "Sign-outs and shutdowns of a history".
    #[cfg(target_os = "macos")]
    #[test]
    fn the_stops_of_a_history() {
        let entry = |kind, line: &str, user: &str, id: &str, pid, at| macos::Entry {
            kind,
            line: line.into(),
            user: user.into(),
            session: (id.into(), pid),
            at,
        };
        let history = [
            entry(libc::BOOT_TIME, "", "", "", 0, 10),
            entry(libc::USER_PROCESS, "console", "own", "/", 500, 20),
            entry(libc::USER_PROCESS, "ttys001", "own", "s001", 700, 30),
            entry(libc::USER_PROCESS, "console", "other", "/", 600, 40),
            entry(libc::DEAD_PROCESS, "", "", "s001", 700, 50),
            entry(libc::DEAD_PROCESS, "", "", "/", 600, 60),
            entry(libc::DEAD_PROCESS, "", "", "/", 500, 70),
            // The computer died with nothing recorded, and its next session
            // of another has the same number.
            entry(libc::USER_PROCESS, "console", "own", "/", 501, 80),
            entry(libc::BOOT_TIME, "", "", "", 0, 90),
            entry(libc::USER_PROCESS, "console", "other", "/", 501, 100),
            entry(libc::DEAD_PROCESS, "", "", "/", 501, 110),
            entry(libc::SHUTDOWN_TIME, "", "", "", 0, 120),
        ];
        assert_eq!(macos::stops_in(&history, b"own"), vec![70, 120]);
    }

    /// seam-contracts' "The real history of a Mac".
    #[cfg(target_os = "macos")]
    #[test]
    fn the_real_history_holds_the_boot_and_the_sign_in() {
        let history = macos::history();
        assert!(
            history.iter().any(|entry| entry.kind == libc::BOOT_TIME),
            "no boot among {} entries",
            history.len()
        );
        if let Some(signed_in) = signed_in() {
            let holds = |entry: &macos::Entry| entry.line == b"console" && entry.at == signed_in;
            assert!(history.iter().any(holds), "no sign-in at {signed_in}");
        }
    }

    /// seam-contracts' "Shutdowns of a Linux record".
    #[test]
    fn the_shutdowns_of_a_wtmp() {
        let record = |compact: bool, kind: i16, user: &str, at: u32| {
            let (size, time) = if compact { (384, 340) } else { (400, 344) };
            let mut bytes = vec![0u8; size];
            bytes[..2].copy_from_slice(&kind.to_ne_bytes());
            bytes[44..44 + user.len()].copy_from_slice(user.as_bytes());
            if compact {
                bytes[time..time + 4].copy_from_slice(&at.to_ne_bytes());
            } else {
                bytes[time..time + 8].copy_from_slice(&u64::from(at).to_ne_bytes());
            }
            bytes
        };
        for compact in [true, false] {
            let mut bytes = vec![];
            bytes.extend(record(compact, 2, "reboot", 1_798_000_000));
            bytes.extend(record(compact, 1, "runlevel", 1_798_000_010));
            bytes.extend(record(compact, 7, "shutdown", 1_798_000_020));
            bytes.extend(record(compact, 1, "shutdown", 1_798_000_030));
            // A record that is still being written.
            bytes.extend([1u8; 20]);
            assert_eq!(shutdowns(&bytes, compact), vec![1_798_000_030]);
        }
    }

    #[test]
    fn a_program_by_its_path_or_on_path() {
        assert_eq!(
            program_path("/opt/agent", ""),
            Some(PathBuf::from("/opt/agent"))
        );
        let scratch = std::env::temp_dir().join(format!("flume-process-{}", std::process::id()));
        let (first, second) = (scratch.join("a"), scratch.join("b"));
        for dir in [&first, &second] {
            std::fs::create_dir_all(dir).expect("a folder");
        }
        std::fs::write(second.join("agent"), "").expect("the program");
        let path = format!("{}::{}", first.display(), second.display());
        assert_eq!(program_path("agent", &path), Some(second.join("agent")));
        assert_eq!(program_path("other", &path), None);
        let _ = std::fs::remove_dir_all(&scratch);
    }

    #[test]
    fn a_process_that_outlives_its_command_holds_it_back_for_seconds_alone() {
        let mut command = Command::new("sh");
        command.args(["-c", "set -m; sleep 30 & echo $! >&2; echo went"]);
        let begun = Instant::now();
        let (ended, output) = run_bounded_read(command, Duration::from_secs(300)).expect("a run");
        assert!(matches!(ended, Bounded::Exited { success: true, .. }));
        assert!(begun.elapsed() < Duration::from_secs(25), "waited for it");
        assert_eq!(output.as_deref().map(str::trim), Some("went"));
        let Bounded::Exited { errors, .. } = ended else {
            unreachable!()
        };
        let left: libc::pid_t = errors
            .lines()
            .last()
            .and_then(|id| id.parse().ok())
            .expect("its id");
        // SAFETY: a signal to the one process that this test began.
        unsafe { libc::kill(left, libc::SIGKILL) };
    }

    #[test]
    fn the_programs_a_nix_wrapper_runs_in_its_place_are_read_beside_it() {
        // The wrappers read: makeWrapper's script as nixpkgs builds an agent
        // program on Linux, `exec -a "$0"` and a `PATH` it leads among its
        // lines; makeCWrapper's binary; a program wrapped twice; and a
        // wrapper naming its program through a link to its folder.
        let scratch =
            std::env::temp_dir().join(format!("flume-process-wrapped-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        for dir in ["bin", "other"] {
            std::fs::create_dir_all(scratch.join(dir)).expect("a folder");
        }
        let (bin, program) = (scratch.join("bin"), scratch.join("bin/agent"));
        let write = |path: &Path, words: &[u8]| std::fs::write(path, words).expect("a file");
        let script = |runs: &Path| {
            format!(
                "#! /nix/store/x-bash/bin/bash -e\nexport DISABLE_AUTOUPDATER='1'\nunset DEV\n\
                 PATH=${{PATH:+':'$PATH':'}}\nPATH=${{PATH/':''/nix/store/x-socat/bin'':'/':'}}\n\
                 PATH='/nix/store/x-socat/bin'$PATH\nPATH=${{PATH#':'}}\nPATH=${{PATH%':'}}\n\
                 export PATH\nexec -a \"$0\" \"{}\"  \"$@\" \n",
                runs.display()
            )
            .into_bytes()
        };
        write(&bin.join(".agent-wrapped"), b"the program");
        write(&program, &script(&bin.join(".agent-wrapped")));
        assert_eq!(
            wrapped(&program),
            vec![bin.join(".agent-wrapped").canonicalize().expect("it")]
        );
        std::fs::remove_file(bin.join(".agent-wrapped")).expect("removed");
        write(&bin.join(".agent"), b"the program");
        let mut binary = b"\x7fELF\0\0".to_vec();
        binary.extend(format!("{}\0more\0", bin.join(".agent").display()).as_bytes());
        binary.extend(
            format!(
                "# makeCWrapper '{}' \\\n    --set 'DISABLE_AUTOUPDATER' '1'\n\0",
                bin.join(".agent").display()
            )
            .as_bytes(),
        );
        write(&program, &binary);
        assert_eq!(
            wrapped(&program),
            vec![bin.join(".agent").canonicalize().expect("it")]
        );
        std::fs::remove_file(bin.join(".agent")).expect("removed");
        // wrapProgram twice: the program at `.agent-wrapped`, the first
        // wrapper moved aside to `.agent-wrapped_`.
        write(&bin.join(".agent-wrapped"), b"the program");
        write(
            &bin.join(".agent-wrapped_"),
            &script(&bin.join(".agent-wrapped")),
        );
        write(&program, &script(&bin.join(".agent-wrapped_")));
        assert_eq!(
            wrapped(&program),
            vec![
                bin.join(".agent-wrapped_").canonicalize().expect("it"),
                bin.join(".agent-wrapped").canonicalize().expect("it"),
            ]
        );
        std::fs::remove_file(bin.join(".agent-wrapped_")).expect("removed");
        let link = scratch.join("link");
        std::os::unix::fs::symlink(&bin, &link).expect("a link to the folder");
        write(&program, &script(&link.join(".agent-wrapped")));
        assert_eq!(
            wrapped(&program),
            vec![bin.join(".agent-wrapped").canonicalize().expect("it")]
        );
        assert_eq!(
            wrapped(&link.join("agent")),
            vec![bin.join(".agent-wrapped").canonicalize().expect("it")],
            "the program named through the link"
        );
        let _ = std::fs::remove_dir_all(&scratch);
    }

    #[test]
    fn a_program_that_runs_another_in_its_place_is_no_wrapper() {
        // What a program runs from another folder, by another name, or that
        // is not there, is not the program; nor is a file too large to be a
        // wrapper read as one, as the program itself is.
        let scratch =
            std::env::temp_dir().join(format!("flume-process-unwrapped-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        for dir in ["bin", "other"] {
            std::fs::create_dir_all(scratch.join(dir)).expect("a folder");
        }
        let (bin, program) = (scratch.join("bin"), scratch.join("bin/agent"));
        for file in ["other/agent", "other/.agent-wrapped", "bin/.agentx-wrapped"] {
            std::fs::write(scratch.join(file), "another program").expect("a file");
        }
        let execs =
            |runs: &Path| format!("#!/bin/sh\nexec -a \"$0\" \"{}\" \"$@\"\n", runs.display());
        for runs in [
            scratch.join("other/agent"),
            scratch.join("other/.agent-wrapped"),
            bin.join(".agentx-wrapped"),
            bin.join(".agent-wrapped"),
            bin.join("agent"),
        ] {
            std::fs::write(&program, execs(&runs)).expect("the program");
            assert_eq!(
                wrapped(&program),
                Vec::<PathBuf>::new(),
                "{}",
                runs.display()
            );
        }
        std::fs::write(bin.join(".agent-wrapped"), "the program").expect("a file");
        let mut large = execs(&bin.join(".agent-wrapped")).into_bytes();
        large.resize(usize::try_from(WRAPPER_MOST).expect("a size") + 1, b'\0');
        std::fs::write(&program, large).expect("the program");
        assert_eq!(wrapped(&program), Vec::<PathBuf>::new(), "a large program");
        assert_eq!(wrapped(&bin.join("missing")), Vec::<PathBuf>::new());
        let _ = std::fs::remove_dir_all(&scratch);
    }

    #[test]
    fn a_program_run_under_a_bound() {
        let run = |script: &str, bound: u64| {
            let mut command = Command::new("/bin/sh");
            command.args(["-c", script]);
            run_bounded(command, Duration::from_secs(bound)).expect("sh runs")
        };
        assert_eq!(
            run("echo 'no such app' >&2; exit 1", 5),
            Bounded::Exited {
                success: false,
                code: Some(1),
                errors: "no such app".into(),
            }
        );
        assert_eq!(
            run("exit 0", 5),
            Bounded::Exited {
                success: true,
                code: Some(0),
                errors: String::new(),
            }
        );
        assert_eq!(run("sleep 30; exit 0", 1), Bounded::Unanswered);
        assert!(run_bounded(Command::new("/no/such/program"), Duration::from_secs(1)).is_err());
    }

    #[test]
    fn this_process_and_a_child_are_listed() {
        // Only arguments every sleep takes: GNU's refuses a word that is no
        // interval and exits at once, its arguments gone from the table.
        let mut child = Command::new("sleep")
            .arg("600")
            .stdin(Stdio::null())
            .spawn()
            .expect("sleep");
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("after the epoch")
            .as_secs();
        let processes = listed().expect("the process table");
        let _ = child.kill();
        let _ = child.wait();
        let this = processes
            .iter()
            .find(|process| process.pid == std::process::id())
            .expect("this process listed");
        assert!(this.started <= now && this.started + 3600 > now, "{this:?}");
        let sleeping = processes
            .iter()
            .find(|process| process.pid == child.id())
            .expect("the child listed");
        assert_eq!(sleeping.args, ["sleep", "600"]);
        assert!(sleeping.started + 60 > now && sleeping.started <= now + 1);
    }

    #[test]
    fn a_childs_parent_and_a_parents_children_are_read() {
        let mut child = Command::new("sleep")
            .arg("600")
            .stdin(Stdio::null())
            .spawn()
            .expect("sleep");
        let parent_of_child = parent(child.id());
        let mine = children(std::process::id());
        let _ = child.kill();
        let _ = child.wait();
        assert_eq!(parent_of_child, Some(std::process::id()));
        assert!(
            mine.iter().any(|process| process.pid == child.id()),
            "the child among this process's children: {mine:?}"
        );
    }

    #[test]
    fn a_process_caught_in_its_exec_is_read_once_its_exec_lays_out_its_environment() {
        // The forced order: the read comes after the exec of process 41
        // gave it its new memory and before it laid out the environment
        // there, as a loaded host's child is read just after its start
        // returns. Its table shows it so until the read's first pause, and
        // the exec through after it.
        let table = std::env::temp_dir().join(format!("flume-process-exec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&table);
        let write = |pid: u32, vsize: u64, code: u64, environ: &str| {
            let folder = table.join(pid.to_string());
            std::fs::create_dir_all(&folder).expect("the process's folder");
            // Its fields from the third, the state, to the fifty-second.
            let (vsize, code) = (vsize.to_string(), code.to_string());
            let mut fields = vec!["0"; 50];
            fields[0] = "R";
            fields[23 - 3] = vsize.as_str();
            fields[26 - 3] = code.as_str();
            let stat = format!("{pid} (a) b) {}\n", fields.join(" "));
            std::fs::write(folder.join("stat"), stat).expect("its stat");
            std::fs::write(folder.join("environ"), environ).expect("its environ");
        };
        let caught = (4_096, 0, "");
        let through = (
            385_024,
            187_650_136_539_136,
            "FLUME_TEST_MARK=here\0HOME=/h\0",
        );
        write(41, caught.0, caught.1, caught.2);
        let mut pauses = 0;
        let read = environment_in(&table, 41, || {
            pauses += 1;
            write(41, through.0, through.1, through.2);
            true
        });
        let read = read.expect("the child's environment");
        assert_eq!(read, ["FLUME_TEST_MARK=here", "HOME=/h"]);
        assert_eq!(pauses, 1);
        // Read as none, and with no pause: an empty environment the exec
        // laid out, a process with no memory, and one not in the table.
        write(42, through.0, through.1, "");
        write(43, 0, 0, "");
        for pid in [42, 43, 44] {
            assert_eq!(
                environment_in(&table, pid, || panic!("a pause for {pid}")),
                None,
                "{pid}"
            );
        }
        // Read as none once the pause answers that the bound has passed.
        write(45, caught.0, caught.1, caught.2);
        let mut pauses = 0;
        let read = environment_in(&table, 45, || {
            pauses += 1;
            false
        });
        assert_eq!((read, pauses), (None, 1));
        let _ = std::fs::remove_dir_all(&table);
    }

    #[test]
    fn this_process_and_its_parent_are_read() {
        let this = executable(std::process::id()).expect("this process's program");
        assert_eq!(
            this.canonicalize().ok(),
            std::env::current_exe()
                .and_then(|exe| exe.canonicalize())
                .ok()
        );
        assert!(parent_executable().is_some(), "the parent's program");
    }
}
