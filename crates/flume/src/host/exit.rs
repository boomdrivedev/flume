//! The operating system's notice of a process's exit, by its id and the
//! time it started, so a process of that id that started at another time,
//! one the id was reused for, is never watched: kqueue's `EVFILT_PROC` and
//! `NOTE_EXIT` on macOS, and a pidfd and `poll` on Linux
//! (an-agent-lives-until-its-machine-sends-its-exit). The start time is
//! read before and after the notice is registered, which closes the window
//! in which the id could be reused. A process that is not flume's child
//! gives no exit code to read, so its exit reads ended. One thread waits on
//! each notice, and dropping the notice stops it and ends that thread. No
//! tool is named here (code-outside-a-profile-names-no-tool).

use super::{files, process};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;

/// Why no notice was armed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unarmed {
    /// The process was gone when its notice was asked: it is absent, or a
    /// process of its id started at another time.
    Gone,
    /// The host could arm none now, in words, as where it may open no more
    /// files. Whether the process lives is not known.
    Lost(String),
}

impl Unarmed {
    /// Why a call that failed with `error` armed no notice: lost where the
    /// system opens no more files, and gone otherwise.
    fn of(error: &std::io::Error) -> Unarmed {
        let words = error.to_string();
        match files::passes(&words) {
            true => Unarmed::Lost(format!("no notice of its exit could be armed: {words}")),
            false => Unarmed::Gone,
        }
    }

    /// Why a process read absent, or started at another time, has no
    /// notice: lost where no file opens, since that read opens files on
    /// some systems and answers nothing without them.
    fn absent() -> Unarmed {
        match std::fs::File::open("/dev/null") {
            Ok(_) => Unarmed::Gone,
            Err(error) => Unarmed::of(&error),
        }
    }
}

/// A notice armed on one process's exit: it calls what it was given once
/// when the process exits, and stops when it is dropped.
pub struct Notice {
    exited: Arc<AtomicBool>,
    wait: Arc<Wait>,
    thread: Option<JoinHandle<()>>,
}

impl Notice {
    /// Whether the process exited.
    pub fn exited(&self) -> bool {
        self.exited.load(Ordering::SeqCst)
    }
}

impl Drop for Notice {
    fn drop(&mut self) {
        self.wait.stop();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// A notice on the exit of the process `pid`, which started at `started`
/// seconds since the epoch, calling `on_exit` once when it exits; gone
/// where it is absent, or started at another time, before or once the
/// notice is registered, and lost where the host can arm none now.
pub fn notice(
    pid: u32,
    started: u64,
    on_exit: impl FnOnce() + Send + 'static,
) -> Result<Notice, Unarmed> {
    if process::started(pid) != Some(started) {
        return Err(Unarmed::absent());
    }
    let wait = Arc::new(Wait::register(pid)?);
    if process::started(pid) != Some(started) {
        return Err(Unarmed::absent());
    }
    let exited = Arc::new(AtomicBool::new(false));
    let thread = {
        let (wait, exited) = (wait.clone(), exited.clone());
        std::thread::Builder::new()
            .name(format!("exit of {pid}"))
            .spawn(move || {
                if wait.until_exit() {
                    exited.store(true, Ordering::SeqCst);
                    on_exit();
                }
            })
            .map_err(|error| Unarmed::Lost(format!("no thread could wait for its exit: {error}")))?
    };
    Ok(Notice {
        exited,
        wait,
        thread: Some(thread),
    })
}

/// The kernel's wait on one process's exit: a kqueue holding the process's
/// exit and a user event that stops it.
#[cfg(target_os = "macos")]
struct Wait {
    kqueue: libc::c_int,
}

#[cfg(target_os = "macos")]
impl Wait {
    /// The ident of the user event that stops the wait.
    const STOP: libc::uintptr_t = 1;

    fn change(ident: libc::uintptr_t, filter: i16, flags: u16, fflags: u32) -> libc::kevent {
        libc::kevent {
            ident,
            filter,
            flags,
            fflags,
            data: 0,
            udata: std::ptr::null_mut(),
        }
    }

    fn register(pid: u32) -> Result<Wait, Unarmed> {
        // SAFETY: kqueue takes no argument and gives a descriptor or -1.
        let kqueue = unsafe { libc::kqueue() };
        if kqueue < 0 {
            return Err(Unarmed::of(&std::io::Error::last_os_error()));
        }
        let wait = Wait { kqueue };
        let changes = [
            Wait::change(
                pid as libc::uintptr_t,
                libc::EVFILT_PROC,
                libc::EV_ADD | libc::EV_ONESHOT,
                libc::NOTE_EXIT,
            ),
            Wait::change(
                Wait::STOP,
                libc::EVFILT_USER,
                libc::EV_ADD | libc::EV_CLEAR,
                0,
            ),
        ];
        for change in &changes {
            // SAFETY: one change of a valid kevent, and no event asked back.
            let added = unsafe {
                libc::kevent(
                    kqueue,
                    std::ptr::from_ref(change),
                    1,
                    std::ptr::null_mut(),
                    0,
                    std::ptr::null(),
                )
            };
            if added < 0 {
                return Err(Unarmed::of(&std::io::Error::last_os_error()));
            }
        }
        Ok(wait)
    }

    /// Waits until the process exits, true, or the wait is stopped, false.
    fn until_exit(&self) -> bool {
        loop {
            let mut event = Wait::change(0, 0, 0, 0);
            // SAFETY: room for one event, and no change.
            let got = unsafe {
                libc::kevent(
                    self.kqueue,
                    std::ptr::null(),
                    0,
                    &raw mut event,
                    1,
                    std::ptr::null(),
                )
            };
            if got < 0 {
                if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                return false;
            }
            if got == 1 {
                return event.filter == libc::EVFILT_PROC;
            }
        }
    }

    fn stop(&self) {
        let trigger = Wait::change(Wait::STOP, libc::EVFILT_USER, 0, libc::NOTE_TRIGGER);
        // SAFETY: one change of a valid kevent, and no event asked back.
        unsafe {
            libc::kevent(
                self.kqueue,
                &raw const trigger,
                1,
                std::ptr::null_mut(),
                0,
                std::ptr::null(),
            );
        }
    }
}

#[cfg(target_os = "macos")]
impl Drop for Wait {
    fn drop(&mut self) {
        // SAFETY: the descriptor is the wait's own, closed once.
        unsafe {
            libc::close(self.kqueue);
        }
    }
}

/// The kernel's wait on one process's exit: a pidfd, which reads ready
/// once the process exits, and a pipe whose write stops the wait.
#[cfg(target_os = "linux")]
struct Wait {
    pidfd: libc::c_int,
    stop_read: libc::c_int,
    stop_write: libc::c_int,
}

#[cfg(target_os = "linux")]
impl Wait {
    fn register(pid: u32) -> Result<Wait, Unarmed> {
        let pid = libc::pid_t::try_from(pid).map_err(|_| Unarmed::Gone)?;
        // SAFETY: pidfd_open takes a process id and no flags, and gives a
        // descriptor or -1.
        let pidfd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
        let pidfd = libc::c_int::try_from(pidfd).map_err(|_| Unarmed::Gone)?;
        if pidfd < 0 {
            return Err(Unarmed::of(&std::io::Error::last_os_error()));
        }
        let mut pipe = [0 as libc::c_int; 2];
        // SAFETY: room for the pipe's two descriptors.
        if unsafe { libc::pipe2(pipe.as_mut_ptr(), libc::O_CLOEXEC) } < 0 {
            let unarmed = Unarmed::of(&std::io::Error::last_os_error());
            // SAFETY: the descriptor is this call's own.
            unsafe {
                libc::close(pidfd);
            }
            return Err(unarmed);
        }
        Ok(Wait {
            pidfd,
            stop_read: pipe[0],
            stop_write: pipe[1],
        })
    }

    /// Waits until the process exits, true, or the wait is stopped, false.
    fn until_exit(&self) -> bool {
        loop {
            let mut ready = [
                libc::pollfd {
                    fd: self.pidfd,
                    events: libc::POLLIN,
                    revents: 0,
                },
                libc::pollfd {
                    fd: self.stop_read,
                    events: libc::POLLIN,
                    revents: 0,
                },
            ];
            // SAFETY: two pollfds, as the call is told, waiting with no bound.
            let got = unsafe { libc::poll(ready.as_mut_ptr(), 2, -1) };
            if got < 0 {
                if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                return false;
            }
            if ready[1].revents != 0 {
                return false;
            }
            if ready[0].revents != 0 {
                return true;
            }
        }
    }

    fn stop(&self) {
        let byte = [1u8];
        // SAFETY: one byte written to the wait's own pipe.
        unsafe {
            libc::write(self.stop_write, byte.as_ptr().cast(), 1);
        }
    }
}

#[cfg(target_os = "linux")]
impl Drop for Wait {
    fn drop(&mut self) {
        // SAFETY: the descriptors are the wait's own, each closed once.
        unsafe {
            libc::close(self.pidfd);
            libc::close(self.stop_read);
            libc::close(self.stop_write);
        }
    }
}

/// The wait on a system whose exit notice flume does not read: every
/// process reads gone, so its watch falls back to what else it reads.
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
struct Wait;

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
impl Wait {
    fn register(_pid: u32) -> Result<Wait, Unarmed> {
        Err(Unarmed::Gone)
    }

    fn until_exit(&self) -> bool {
        false
    }

    fn stop(&self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Child, Command};
    use std::sync::mpsc;
    use std::time::Duration;

    fn sleeper() -> Child {
        Command::new("/bin/sleep")
            .arg("30")
            .spawn()
            .expect("a sleep started")
    }

    fn started_of(child: &Child) -> u64 {
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(started) = process::started(child.id()) {
                return started;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "the child's start time"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn an_exit_notice_hears_its_process_end() {
        let mut child = sleeper();
        let started = started_of(&child);
        let (told, heard) = mpsc::channel();
        let notice = notice(child.id(), started, move || {
            let _ = told.send(());
        })
        .expect("a notice on a running process");
        assert!(!notice.exited(), "exited before its end");
        child.kill().expect("the child killed");
        heard
            .recv_timeout(Duration::from_secs(5))
            .expect("the exit heard within five seconds");
        assert!(notice.exited());
        child.wait().expect("the child reaped");
    }

    #[test]
    fn an_exit_notice_on_an_ended_process_is_gone() {
        let mut child = sleeper();
        let started = started_of(&child);
        child.kill().expect("the child killed");
        child.wait().expect("the child reaped");
        assert!(notice(child.id(), started, || {}).is_err(), "gone");
    }

    #[test]
    fn an_exit_notice_on_another_start_time_is_gone() {
        let mut child = sleeper();
        let started = started_of(&child);
        assert!(
            notice(child.id(), started + 1_000, || {}).is_err(),
            "a process of that id started at another time"
        );
        child.kill().expect("the child killed");
        child.wait().expect("the child reaped");
    }

    #[test]
    fn an_exit_notice_dropped_ends_its_thread() {
        let mut child = sleeper();
        let started = started_of(&child);
        let notice = notice(child.id(), started, || {}).expect("a notice");
        drop(notice);
        child.kill().expect("the child killed");
        child.wait().expect("the child reaped");
    }

    /// A process that lives is never heard gone for want of a file.
    #[test]
    fn a_notice_that_no_file_is_left_for_is_lost() {
        files::tests::under(64, "host::exit::tests::no_file_is_left");
    }

    #[test]
    #[ignore = "it takes every file of its process: a_notice_that_no_file_is_left_for_is_lost runs it"]
    fn no_file_is_left() {
        let own = std::process::id();
        let started = process::started(own).expect("this process's start");
        let mut held = vec![];
        while let Ok(file) = std::fs::File::open("/dev/null") {
            held.push(file);
        }
        let armed = notice(own, started, || {});
        drop(held);
        assert!(
            matches!(&armed, Err(Unarmed::Lost(why)) if files::passes(why)),
            "{:?}",
            armed.err()
        );
        assert!(
            notice(own, started, || {}).is_ok(),
            "armed once files are free"
        );
    }
}
