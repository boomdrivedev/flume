//! How many files flume host may hold open: the limit it raises as it
//! starts, how many it may still open, and the error of a system that
//! opens no more, which passes once some are closed. A supervisor's low
//! default, launchd's 256 among them, is raised with the crate that the
//! merge queue raises its own by, so neither tool has its host set a
//! limit for it. No tool is named here
//! (code-outside-a-profile-names-no-tool).

/// The most files that one place's settle holds open at one time, by which
/// flume host takes no more settles than the system lets it open files for:
/// the pipes of a git process and of a terminal's call, and the files that
/// a read of a repository opens.
pub const EACH: usize = 16;

/// The words of the operating system's errors `EMFILE` and `ENFILE`, whole
/// or as their start, which each error's own words hold.
const SHORT: &str = "Too many open files";

/// Raises this process's soft limit on open files to its hard limit, as
/// far as the system lets one process open. The processes it starts get
/// the raised limit. A limit already there is left as it is. Where the
/// system refuses, it answers the words, and the limit stays.
pub fn raise() -> Result<(), String> {
    rlimit::increase_nofile_limit(u64::MAX)
        .map(drop)
        .map_err(|error| error.to_string())
}

/// How many more files this process may open now: its soft limit less
/// those it holds open. None where the count itself finds no file free,
/// and no bound where the system gives no limit or no count.
pub fn free() -> usize {
    let Ok((soft, _)) = rlimit::getrlimit(rlimit::Resource::NOFILE) else {
        return usize::MAX;
    };
    match std::fs::read_dir("/dev/fd") {
        Ok(open) => usize::try_from(soft)
            .unwrap_or(usize::MAX)
            .saturating_sub(open.count()),
        Err(error) if passes(&error.to_string()) => 0,
        Err(_) => usize::MAX,
    }
}

/// Whether `words`, an error's, say that the system opened no more files,
/// which passes once some are closed.
pub fn passes(words: &str) -> bool {
    words.contains(SHORT)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::process::Command;

    /// Runs the ignored test `test`, named by its whole path, in a process
    /// of its own that may open `limit` files and raise that by none, so
    /// the limit holds no other test.
    pub(crate) fn under(limit: usize, test: &str) {
        let ran = Command::new("/bin/sh")
            .args(["-c", "ulimit -n \"$0\" && exec \"$@\""])
            .arg(limit.to_string())
            .arg(std::env::current_exe().expect("the running tests"))
            .args(["--exact", test, "--ignored", "--nocapture"])
            .output()
            .expect("the tests run again");
        let said = String::from_utf8_lossy(&ran.stdout);
        assert!(
            ran.status.success() && said.contains("1 passed"),
            "{test} under {limit} open files: {said}{}",
            String::from_utf8_lossy(&ran.stderr)
        );
    }

    #[test]
    fn a_lack_of_files_is_read_by_its_words() {
        for errno in [libc::EMFILE, libc::ENFILE] {
            let error = std::io::Error::from_raw_os_error(errno);
            assert!(super::passes(&format!("reading a file: {error}")));
        }
        let error = std::io::Error::from_raw_os_error(libc::ENOENT);
        assert!(!super::passes(&error.to_string()));
    }

    /// A process whose hard limit is higher raises its soft one.
    #[test]
    fn the_limit_is_raised_to_the_hard_one() {
        under(256, "host::files::tests::raises_what_it_was_given");
    }

    #[test]
    #[ignore = "it moves the limit of its process: the_limit_is_raised_to_the_hard_one runs it"]
    fn raises_what_it_was_given() {
        let (_, hard) = rlimit::getrlimit(rlimit::Resource::NOFILE).expect("the limit");
        rlimit::setrlimit(rlimit::Resource::NOFILE, 64, hard).expect("a low limit");
        assert!(super::free() < 64, "{}", super::free());
        super::raise().expect("the limit raised");
        let raised = rlimit::getrlimit(rlimit::Resource::NOFILE).expect("the limit");
        assert_eq!(raised, (hard, hard));
    }
}
