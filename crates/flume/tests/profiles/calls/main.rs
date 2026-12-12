//! The calls to a remote that flume's reads make over real git, counted
//! where the remote answers them: each clone's `origin` runs a counting
//! `upload-pack`, which every fetch and every `git ls-remote` of it runs
//! once. The reads that status, each settle, each wake and each decision
//! of an offer make of a repository, its default branch, its binding as a
//! launch and as status read it, whether its merge queue lands its default
//! branch, the head of each bolt where the merge queue lands it and its
//! default branch at origin as an offer's decision reads it, read the
//! host's copy and make no call
//! (sluice-host-alone-fetches-and-only-when-an-act-asks,
//! a-host-fetches-only-for-an-act-even-under-load).

#[path = "../../common/mod.rs"]
mod common;

use common::*;
use flume::host::history::GitHistory;
use flume::profiles::kinds::weir::{Weir, DECLARATION};
use flume::profiles::merge_queue::sluice::Sluice;
use flume_seams::*;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// The bolts origin holds, each a branch `train/<name>` the merge queue
/// lands on `origin`.
const BOLTS: [&str; 5] = ["one", "two", "three", "four", "five"];

/// A remote that counts each call made of it, and the host's clones of
/// it.
struct Counted {
    scratch: Scratch,
    /// The file the counting `upload-pack` writes a line to at each call.
    calls: PathBuf,
    /// The program each clone's `origin` runs for `upload-pack`.
    program: PathBuf,
}

impl Counted {
    fn new() -> Counted {
        let scratch = Scratch::new("calls");
        let calls = scratch.path("calls");
        let program = scratch.path("upload-pack");
        std::fs::write(
            &program,
            format!(
                "#!/bin/sh\nprintf 'call\\n' >>'{}'\nexec git upload-pack \"$@\"\n",
                calls.display()
            ),
        )
        .expect("the counting upload-pack");
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
            .expect("it runs");
        Counted {
            scratch,
            calls,
            program,
        }
    }

    /// The calls the remote answered since the count began.
    fn count(&self) -> usize {
        std::fs::read_to_string(&self.calls)
            .map(|calls| calls.lines().count())
            .unwrap_or(0)
    }

    /// The child call of the count's reads: a `Direct` on the scratch's
    /// own state folder.
    fn calls(&self) -> flume::git::ChildCall {
        flume::profiles::direct(&self.scratch.path("state")).expect("the count's child call")
    }

    /// The count begun again.
    fn reset(&self) {
        let _ = std::fs::remove_file(&self.calls);
    }

    /// The host's clone of `remote` as `<root>/<name>/<name>.git`, the
    /// bare layout flume host reads, its `origin` running the counting
    /// `upload-pack`, fetched once to make it, with no `origin/HEAD`
    /// where `head` is false; the folder that holds it, as flume names the
    /// repository.
    fn clone_of(&self, remote: &Path, name: &str, head: bool) -> String {
        let folder = self.scratch.path(&format!("clones/{name}"));
        let bare = folder.join(format!("{name}.git"));
        std::fs::create_dir_all(&bare).expect("the clone's folder");
        git(
            &bare,
            &["init", "--quiet", "--bare", "--initial-branch=main"],
        );
        git(
            &bare,
            &["remote", "add", "origin", &remote.to_string_lossy()],
        );
        git(
            &bare,
            &[
                "config",
                "remote.origin.uploadpack",
                &self.program.to_string_lossy(),
            ],
        );
        let follow = if head { "always" } else { "never" };
        git(
            &bare,
            &[
                "-c",
                &format!("remote.origin.followRemoteHEAD={follow}"),
                "fetch",
                "--quiet",
                "origin",
            ],
        );
        if head {
            git(&bare, &["remote", "set-head", "origin", "main"]);
        }
        folder.to_string_lossy().into_owned()
    }
}

/// The remote: main binding sluice, whose policy lands main and each
/// `train/*` on `origin`, and each bolt a commit past main.
fn remote(counted: &Counted) -> PathBuf {
    let origin = Repository::new("calls-origin");
    origin.write(DECLARATION, "[profiles]\nmerge_queue = \"sluice\"\n");
    origin.write(
        ".config/sluice.toml",
        "[branches.main]\nremote = \"origin\"\n\n[branches.\"train/*\"]\nremote = \"origin\"\n",
    );
    origin.commit("the merge queue bound");
    for bolt in BOLTS {
        origin.git(&[
            "checkout",
            "--quiet",
            "-b",
            &format!("train/{bolt}"),
            "main",
        ]);
        origin.commit(&format!("work on {bolt}"));
    }
    origin.git(&["checkout", "--quiet", "main"]);
    let remote = counted.scratch.path("origin.git");
    git(
        &counted.scratch.root,
        &[
            "clone",
            "--quiet",
            "--bare",
            &origin.name(),
            &remote.to_string_lossy(),
        ],
    );
    remote
}

/// The a-host-fetches-only-for-an-act-even-under-load count over real
/// git: 100 rounds of the reads that status, each settle, each wake and
/// each decision of an offer make, of a clone with its five bolts, of a
/// clone with no `origin/HEAD`, and of a clone whose `origin` cannot be
/// reached, make no call to a remote, and give what the copy holds.
#[test]
fn reads_of_status_settles_wakes_and_offers_call_no_remote() {
    let counted = Counted::new();
    let remote = remote(&counted);
    let held = counted.clone_of(&remote, "held", true);
    let headless = counted.clone_of(&remote, "headless", false);
    // An origin that is a folder and no repository: each call runs the
    // counting upload-pack, which git refuses, as an origin whose clone
    // holds no ref of it answers.
    let unreached = counted.clone_of(&remote, "unreached", false);
    let nothing = counted.scratch.path("nothing");
    std::fs::create_dir_all(&nothing).expect("the unreachable origin");
    git(
        Path::new(&format!("{unreached}/unreached.git")),
        &["remote", "set-url", "origin", &nothing.to_string_lossy()],
    );
    let calls = counted.calls();
    let history = GitHistory::new(calls.clone());
    let weir = Weir::new(&calls);
    let sluice = Sluice::new(&calls);
    counted.reset();
    for _ in 0..100 {
        for repository in [&held, &headless, &unreached] {
            let _ = history.default_branch(repository);
            weir.read_binding(repository);
            weir.read_binding_held(repository);
            sluice.lands_on(repository, "main");
            sluice.base_held(repository, "main");
            history.origin_branch_held(repository, "main");
        }
        for bolt in BOLTS {
            sluice.base_held(&held, &format!("train/{bolt}"));
        }
    }
    assert_eq!(
        counted.count(),
        0,
        "the calls to a remote of 100 rounds of reads"
    );
    for bolt in BOLTS {
        let branch = format!("train/{bolt}");
        assert_eq!(
            sluice.base_held(&held, &branch),
            BaseRevision::At {
                revision: Revision::new(git(&remote, &["rev-parse", &branch])),
            },
            "{branch} as the clone's fetch left it"
        );
    }
    assert_eq!(
        weir.read_binding(&held),
        BindingRead::Read {
            binding: Binding {
                merge_queue: Some("sluice".into()),
                ..Binding::default()
            }
        },
        "the binding at the copy's origin/main"
    );
    let main = Revision::new(git(&remote, &["rev-parse", "main"]));
    for repository in [&held, &unreached] {
        assert_eq!(
            history.origin_branch_held(repository, "main"),
            OriginBranch::At {
                revision: main.clone()
            },
            "{repository}'s main at origin as its fetch left it"
        );
    }
    assert_eq!(history.default_branch(&held), Ok("main".into()));
    match history.default_branch(&headless) {
        Err(why) => assert!(why.contains("origin/HEAD"), "{why}"),
        Ok(branch) => panic!("a copy with no origin/HEAD names {branch} its default branch"),
    }
    match weir.read_binding(&headless) {
        BindingRead::CouldNotRead { reason } => {
            assert!(reason.contains("origin/HEAD"), "{reason}")
        }
        other => panic!("a binding read with no origin/HEAD: {other:?}"),
    }
    assert_eq!(counted.count(), 0, "the calls to a remote of the reads");
}

/// A bolt that origin gained after the clone's last fetch is unlanded as
/// the copy holds it, since the copy holds no policy at its revision, with
/// no call to a remote: the merge-queue-profile spec's "A bolt the copy
/// lacks".
#[test]
fn a_bolt_the_copy_lacks_is_unlanded_with_no_call() {
    let counted = Counted::new();
    let remote = remote(&counted);
    let held = counted.clone_of(&remote, "held", true);
    let work = Repository::clone_of(&remote, Scratch::new("calls-later"));
    work.git(&["checkout", "--quiet", "-b", "train/later"]);
    work.commit("a later bolt");
    work.git(&["push", "--quiet", "origin", "train/later"]);
    counted.reset();
    assert_eq!(
        Sluice::new(&counted.calls()).base_held(&held, "train/later"),
        BaseRevision::Unlanded,
        "a bolt the copy holds no policy for"
    );
    assert_eq!(counted.count(), 0, "the calls to a remote");
}
