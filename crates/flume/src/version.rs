//! What a flume says of itself: the revision its binary was built from
//! and the build that made it, in place of any version
//! (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`,
//! `timbers-binary-names-its-revision-and-its-build`), which `build.rs`
//! gives; and its version, which the package that installed it writes
//! beside its executable and a running flume reads
//! (`a-tool-reads-its-version-from-the-package-that-installed-it`): a
//! SemVer version with no build metadata, a prerelease among them, read
//! as weir-resident reads a version, [`Version::parse`], so that flume
//! reads its own version and every tool's by the family's one rule
//! (`a-rule-two-tools-apply-has-one-owner`).

use std::path::Path;
use std::sync::OnceLock;

pub use weir_resident::version::Version;

/// The revision this binary was built from: the build's `FLUME_REVISION`
/// where it was given one, else the commit its checkout was at, else
/// `unknown`. A host holding two builds tells them apart by it.
pub const REVISION: &str = env!("FLUME_REVISION");

/// The build that made these bytes: the compiler's `rustc -V` and the
/// target.
pub const BUILD: &str = env!("FLUME_BUILD");

/// What `flume --version` prints after the name: the revision the binary
/// was built from and the build that made it, and no version.
pub const LINE: &str = concat!(
    "revision ",
    env!("FLUME_REVISION"),
    ", built by ",
    env!("FLUME_BUILD")
);

/// This flume's version: the one `flume.version` gives beside its
/// executable, resolved through every link, read once per process; none
/// where its package names none
/// (`a-tool-reads-its-version-from-the-package-that-installed-it`).
pub fn own() -> Option<&'static str> {
    static OWN: OnceLock<Option<String>> = OnceLock::new();
    OWN.get_or_init(|| {
        std::env::current_exe()
            .ok()
            .and_then(|executable| beside(&executable, "flume"))
    })
    .as_deref()
}

/// The version that `<tool>.version` gives in the folder of `executable`,
/// the path resolved through every link, as [`Version`] writes it: the
/// file's one line, a trailing newline allowed, where [`Version::parse`]
/// takes it, a SemVer version with no build metadata, a prerelease among
/// them. Anything else, or no file, is no version
/// (`a-tool-reads-its-version-from-the-package-that-installed-it`).
pub fn beside(executable: &Path, tool: &str) -> Option<String> {
    let resolved = std::fs::canonicalize(executable).ok()?;
    let text = std::fs::read_to_string(resolved.parent()?.join(format!("{tool}.version"))).ok()?;
    let line = text.strip_suffix('\n').unwrap_or(&text);
    Version::parse(line).map(|version| version.to_string())
}

/// This flume's version as a word, empty where it has none, for each
/// place that writes a version as text
/// (`a-tool-reads-its-version-from-the-package-that-installed-it`).
pub fn word() -> &'static str {
    own().unwrap_or("")
}

/// The hello flume says first on a resident's socket, to flume host and
/// to the merge queue's resident: its version, empty where its package
/// names none, its revision and its build
/// (`a-tool-reads-its-version-from-the-package-that-installed-it`,
/// residents-speak-json-lines-over-a-unix-socket). A resident reads its
/// `hello` and passes over the fields it does not know.
pub fn hello() -> serde_json::Value {
    serde_json::json!({
        "hello": format!("flume/{}", word()),
        "revision": REVISION,
        "build": BUILD,
    })
}

/// The build script's reading of a checkout's revision, which the tests
/// run: included at the file's level, as a `#[path]` inside `tests`
/// resolves under `src/version/`.
#[cfg(test)]
#[path = "../build/revision.rs"]
mod build_revision;

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use super::build_revision as revision;

    /// git with none of the user's configuration, the fence of the tests'
    /// git as its global one, and no credential, which finds no repository
    /// above the test's scratch folder.
    fn git() -> Command {
        let mut command = Command::new("git");
        for name in [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_COMMON_DIR",
            "GIT_OBJECT_DIRECTORY",
            "GIT_ALTERNATE_OBJECT_DIRECTORIES",
            "GIT_ASKPASS",
            "SSH_ASKPASS",
        ] {
            command.env_remove(name);
        }
        crate::git_fence::fenced(&mut command)
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir())
            .args(["-c", "credential.helper="]);
        command
    }

    /// A scratch folder of its own for `test`, under the system's
    /// temporary folder, which no checkout holds.
    fn scratch(test: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fv-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the test's scratch");
        std::fs::canonicalize(&dir).expect("the scratch's path")
    }

    /// git run in `dir` by the tests' own user, giving what it prints.
    fn git_in(dir: &Path, args: &[&str]) -> String {
        let out = git()
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=flume tests"])
            .args(["-c", "user.email=tests@flume.invalid"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// A commit on `dir`'s checkout, and its id.
    fn commit(dir: &Path, message: &str) -> String {
        git_in(dir, &["commit", "-q", "--allow-empty", "-m", message]);
        git_in(dir, &["rev-parse", "HEAD"])
    }

    /// A build names the revision it is given, else its checkout's commit,
    /// else `unknown`.
    #[test]
    fn a_revision_is_given_or_the_checkouts_or_unknown() {
        let dir = scratch("given");
        let checkout_dir = dir.join("checkout");
        std::fs::create_dir_all(&checkout_dir).unwrap();
        git_in(&checkout_dir, &["init", "-q", "-b", "main"]);
        let c = commit(&checkout_dir, "C");
        assert_eq!(c.len(), 40, "a commit: {c}");
        let d = "0123456789abcdef0123456789abcdef01234567";

        assert_eq!(revision::chosen(None, git, &checkout_dir), c);
        assert_eq!(revision::chosen(Some(d), git, &checkout_dir), d);
        assert_eq!(revision::chosen(Some(""), git, &checkout_dir), c);

        let outside = dir.join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        assert_eq!(revision::chosen(None, git, &outside), "unknown");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A build watches HEAD's file and the branch's, so a commit on the
    /// branch or a checkout of another builds the line again; on a
    /// detached HEAD it watches HEAD's file alone.
    #[test]
    fn a_commit_or_a_checkout_builds_the_line_again() {
        let dir = scratch("watched");
        git_in(&dir, &["init", "-q", "-b", "main"]);
        let c = commit(&dir, "C");
        let d = commit(&dir, "D");
        assert_ne!(c, d);
        assert_eq!(revision::head(git, &dir), Some(d));

        let git_dir = dir.join(".git");
        assert_eq!(
            revision::watched(git, &dir),
            vec![git_dir.join("HEAD"), git_dir.join("refs/heads/main")]
        );

        git_in(&dir, &["checkout", "-q", "--detach", &c]);
        assert_eq!(revision::head(git, &dir), Some(c));
        assert_eq!(revision::watched(git, &dir), vec![git_dir.join("HEAD")]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `flume --version` and `flume -V` print the revision the binary was
    /// built from and the build that made it, and no version.
    #[test]
    fn the_version_line_names_the_revision_and_the_build() {
        let env = |_: &str| None;
        let build = || Err("no core".to_string());
        let reach = || Ok(());
        for flag in ["--version", "-V"] {
            let outcome = crate::commands::run(["flume", flag], &env, &build, &reach);
            assert_eq!(outcome.code, 0, "{flag}: {outcome:?}");
            assert_eq!(
                outcome.text,
                format!(
                    "flume revision {}, built by {}\n",
                    super::REVISION,
                    super::BUILD
                ),
                "{flag}"
            );
            assert!(!outcome.text.contains("0.0.0"), "{flag}: {}", outcome.text);
        }
        assert!(
            super::REVISION == "unknown"
                || (super::REVISION.len() == 40
                    && super::REVISION.chars().all(|c| c.is_ascii_hexdigit())),
            "the revision is a commit or unknown: {}",
            super::REVISION
        );
        let (compiler, target) = super::BUILD
            .rsplit_once(" for ")
            .expect("the build names its target after ` for `");
        assert!(compiler.starts_with("rustc "), "the compiler: {compiler}");
        let os = match std::env::consts::OS {
            "macos" => "darwin",
            os => os,
        };
        assert!(
            target.starts_with(std::env::consts::ARCH) && target.contains(os),
            "the build's target {target} is this build's"
        );
    }

    /// A version is the one line of a SemVer version with no build
    /// metadata, a prerelease among them, in `<tool>.version` beside the
    /// executable, read through a link from another folder; anything
    /// else, or no file, is none (the `versioning` spec's "The line of the
    /// file").
    #[test]
    fn a_version_is_read_beside_an_executable() {
        let dir = scratch("beside");
        let package = dir.join("package");
        std::fs::create_dir_all(&package).unwrap();
        let executable = package.join("flume");
        std::fs::write(&executable, "").unwrap();

        assert_eq!(super::beside(&executable, "flume"), None, "no file");

        std::fs::write(package.join("flume.version"), "9.8.7\n").unwrap();
        assert_eq!(
            super::beside(&executable, "flume").as_deref(),
            Some("9.8.7")
        );
        assert_eq!(super::beside(&executable, "boom"), None, "another tool's");

        let elsewhere = dir.join("bin");
        std::fs::create_dir_all(&elsewhere).unwrap();
        let link = elsewhere.join("flume");
        std::os::unix::fs::symlink(&executable, &link).unwrap();
        assert_eq!(
            super::beside(&link, "flume").as_deref(),
            Some("9.8.7"),
            "through a link"
        );

        for version in ["9.8.7", "9.8.7-pre.1", "0.45.3-pre.2"] {
            for written in [version.to_string(), format!("{version}\n")] {
                std::fs::write(package.join("flume.version"), &written).unwrap();
                assert_eq!(
                    super::beside(&executable, "flume").as_deref(),
                    Some(version),
                    "{written:?}"
                );
            }
        }
        for none in [
            "9.8",
            "9.8\n",
            "9.8.7.6",
            "v9.8.7",
            " 9.8.7",
            "01.2.3",
            "9.8.7+build.1",
            "9.8.7\n\n",
            "",
        ] {
            std::fs::write(package.join("flume.version"), none).unwrap();
            assert_eq!(super::beside(&executable, "flume"), None, "{none:?}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
