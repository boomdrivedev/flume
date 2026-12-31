//! The git processes that flume's reads start, counted over real git: a
//! `git` first on the test's own path appends the process ID of its
//! parent at each call, and runs the real `git`. The count is of the
//! calls whose parent is the test's own process, so a git that another
//! program runs, as `openspec` may, is not flume's. 100 rounds of each
//! read that status, a settle, a wake and an offer make of git's history
//! and of the place, change, kinds and merge queue profiles start none;
//! the sluice fetcher's head for a launch, which a stand-in sluice host
//! answers, starts none; an act, a checkout's move, starts git
//! (flumes-reads-start-no-git-process,
//! flume-reads-whether-a-host-runs-sluice-from-one-fact). A keep of the
//! main checkouts that makes, moves, records and removes nothing starts
//! none, and one that moves a main checkout starts the move's and the
//! records' calls alone
//! (flume-host-keeps-a-main-checkout-of-each-repository).
//!
//! It is a program of its own, with no libtest harness, so its `main` puts
//! the counting `git` first on the path before any thread starts: a change
//! of the environment races each thread that starts a process.

#[path = "../../common/mod.rs"]
mod common;

use common::refresh_host::RefreshHost;
use common::*;
use flume::host::history::GitHistory;
use flume::profiles::change::openspec::OpenSpec;
use flume::profiles::fetcher::sluice::SluiceFetcher;
use flume::profiles::kinds::weir::{Weir, DECLARATION};
use flume::profiles::merge_queue::sluice::{subscription, Sluice};
use flume::profiles::place::git_worktree::{GitWorktree, Login, PlaceData};
use flume_seams::*;
use std::collections::{BTreeMap, BTreeSet};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// The bolts origin holds, each a branch `train/<name>` the merge queue
/// lands on `origin`.
const BOLTS: [&str; 5] = ["one", "two", "three", "four", "five"];

/// The change the repository holds.
const CHANGE: &str = "plan";

/// The words the live place's worktree is locked with.
const LOCKED: &str = "a long job runs here";

/// The counting `git`: its folder, first on the path, and the file it
/// appends each call's parent to.
struct Counting {
    calls: PathBuf,
}

impl Counting {
    /// The counting `git` written in `scratch` over the real `git` the
    /// path finds, and its folder put first on the path. Only `main`
    /// calls it, before any thread starts.
    fn first_on_the_path(scratch: &Scratch) -> Counting {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let real = std::env::split_paths(&path)
            .map(|folder| folder.join("git"))
            .find(|candidate| {
                std::fs::metadata(candidate)
                    .is_ok_and(|held| held.is_file() && held.permissions().mode() & 0o111 != 0)
            })
            .expect("a git on the path");
        let bin = scratch.path("bin");
        std::fs::create_dir_all(&bin).expect("the counting git's folder");
        let calls = scratch.path("calls");
        let program = bin.join("git");
        std::fs::write(
            &program,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$PPID\" >>'{}'\nexec '{}' \"$@\"\n",
                calls.display(),
                real.display()
            ),
        )
        .expect("the counting git");
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
            .expect("the counting git runs");
        let mut folders = vec![bin];
        folders.extend(std::env::split_paths(&path));
        std::env::set_var(
            "PATH",
            std::env::join_paths(folders).expect("the path joined"),
        );
        Counting { calls }
    }

    /// The calls of git the test's own process made since the count
    /// began.
    fn count(&self) -> usize {
        let own = std::process::id().to_string();
        std::fs::read_to_string(&self.calls)
            .map(|calls| calls.lines().filter(|parent| *parent == own).count())
            .unwrap_or(0)
    }

    /// The count begun again.
    fn reset(&self) {
        let _ = std::fs::remove_file(&self.calls);
    }
}

/// The origin: main binding sluice and declaring the kind `research`, its
/// policy landing main and each `train/*` on `origin`, a change at work,
/// and each bolt a commit past main; bare, beside it.
fn origin() -> (Repository, PathBuf) {
    let origin = Repository::new("reads-origin");
    origin.write(
        DECLARATION,
        "[profiles]\nplace = \"git-worktree\"\nchange = \"openspec\"\nmerge_queue = \"sluice\"\n\n\
         [kinds.research]\nversion = 1\nbranch = \"research\"\n\n\
         [[kinds.research.stages]]\nname = \"code\"\nprompt = \"prompts/code.md\"\n\
         deliverables = [\"commits\"]\nagents = [{}]\n",
    );
    origin.write(".config/prompts/code.md", "Do {{brief}}.\n");
    origin.write(
        ".config/sluice.toml",
        "[branches.main]\nremote = \"origin\"\n\n[branches.\"train/*\"]\nremote = \"origin\"\n",
    );
    origin.write("openspec/config.yaml", "schema: spec-driven\n");
    origin.write("openspec/specs/.keep", "");
    let folder = format!("openspec/changes/{CHANGE}");
    origin.write(&format!("{folder}/.openspec.yaml"), "schema: spec-driven\n");
    origin.write(&format!("{folder}/proposal.md"), "# Proposal\n");
    origin.write(&format!("{folder}/specs/one/spec.md"), "# One\n");
    origin.write(&format!("{folder}/design.md"), "# Design\n");
    origin.write(
        &format!("{folder}/tasks.md"),
        "# Tasks\n\n## 1. One\n\n- [x] 1.1 the first\n- [ ] 1.2 the second\n",
    );
    origin.commit("the merge queue bound, the kinds declared and a change planned");
    for bolt in BOLTS {
        origin.git(&[
            "checkout",
            "--quiet",
            "-b",
            &format!("train/{bolt}"),
            "main",
        ]);
        origin.write(&format!("{bolt}.txt"), "work\n");
        origin.commit(&format!("work on {bolt}"));
    }
    origin.git(&["checkout", "--quiet", "main"]);
    let remote = origin.scratch.path("origin.git");
    git(
        &origin.scratch.root,
        &[
            "clone",
            "--quiet",
            "--bare",
            &origin.name(),
            &remote.to_string_lossy(),
        ],
    );
    (origin, remote)
}

/// What one round of reads gives, each read's answer, compared across
/// the rounds and with what the copy holds.
#[derive(Debug, PartialEq)]
struct Round {
    heads: Vec<Option<Revision>>,
    since: (bool, Vec<Revision>, Option<Touch>, bool),
    files: Vec<String>,
    common: Option<String>,
    default: Option<String>,
    valid: (bool, bool),
    origin: (Option<String>, OriginBranch),
    refs: Result<BTreeMap<String, BranchRefs>, String>,
    location: Result<String, String>,
    place: PlaceRead,
    change: ChangeRead,
    kinds: Vec<String>,
    lock: LockRead,
    binding: (BindingRead, BindingHeld),
    bases: Vec<BaseRevision>,
    lands: LandsOn,
    forecast: bool,
    unanswered: Unanswered,
}

/// The reads that git cannot answer: a revision the clone does not hold,
/// a path the revision lacks and a folder that holds no repository.
#[derive(Debug, PartialEq)]
struct Unanswered {
    head: Option<Revision>,
    files: Vec<String>,
    touch: Option<Touch>,
    kinds: bool,
    change: bool,
    common: Option<String>,
    default: Option<String>,
    place: bool,
}

struct World {
    clone: Repository,
    remote: PathBuf,
    place: PlaceRef,
    profile: GitWorktree,
    openspec: OpenSpec,
    sluice: Sluice,
    start: Revision,
    head: Revision,
    nowhere: PathBuf,
}

impl World {
    /// One round of each read that status, a settle, a wake and an offer
    /// make.
    fn round(&self) -> Round {
        let clone = self.clone.name();
        let history = GitHistory::new();
        let missing = Revision::new("0123456789012345678901234567890123456789");
        let nowhere = self.nowhere.to_string_lossy().into_owned();
        let changes = format!("openspec/changes/{CHANGE}/tasks.md");
        let kinds = match Weir.read_kinds(&clone, &self.head) {
            KindsRead::Read { kinds, .. } => kinds.into_iter().map(|kind| kind.name).collect(),
            other => vec![format!("{other:?}")],
        };
        Round {
            heads: ["main", "fix/work"]
                .iter()
                .map(|branch| history.head(&clone, branch))
                .collect(),
            since: (
                history.holds_since(&clone, &self.head, &self.start),
                history.commits_since(&clone, &self.head, &self.start),
                history.newest_touching(&clone, &self.head, &self.start, &changes),
                history.in_commit_since(&clone, &self.head, &self.start, &changes),
            ),
            files: history.files(&clone, &self.head),
            common: history.common_dir(&clone),
            default: history.default_branch(&clone).ok(),
            valid: (
                history.valid_branch("fix/work"),
                history.valid_branch("fix..work"),
            ),
            origin: (
                history.origin_url(&clone),
                history.origin_held(&clone, "main"),
            ),
            refs: history.refs_held(&clone, &BTreeSet::from(["main".to_string()])),
            location: self.profile.location(&clone, "fix--work"),
            place: self.profile.read(&self.place),
            change: self.openspec.read_change(&clone, &self.head, CHANGE),
            kinds,
            lock: Weir.read_lock_at(&clone, &self.head),
            binding: (Weir.read_binding(&clone), Weir.read_binding_held(&clone)),
            bases: BOLTS
                .iter()
                .map(|bolt| self.sluice.base_held(&clone, &format!("train/{bolt}")))
                .collect(),
            lands: self.sluice.lands_on(&clone, "main"),
            forecast: matches!(
                self.sluice.forecast(&clone, "train/one", "main"),
                Forecast::CouldNotRead { .. }
            ),
            unanswered: Unanswered {
                head: history.head(&clone, "absent"),
                files: history.files(&clone, &missing),
                touch: history.newest_touching(&clone, &self.head, &self.start, "no/such/path"),
                kinds: matches!(
                    Weir.read_kinds(&clone, &missing),
                    KindsRead::CouldNotRead { .. }
                ),
                change: matches!(
                    self.openspec.read_change(&nowhere, &self.head, CHANGE),
                    ChangeRead::CouldNotRead { .. }
                ),
                common: history.common_dir(&nowhere),
                default: history.default_branch(&nowhere).ok(),
                place: matches!(
                    self.profile.read(&PlaceRef {
                        repository: nowhere.clone(),
                        ..self.place.clone()
                    }),
                    PlaceRead::CouldNotRead { .. } | PlaceRead::Gone
                ),
            },
        }
    }
}

fn main() {
    isolate();
    let scratch = Scratch::new("reads");
    let counting = Counting::first_on_the_path(&scratch);

    let (_origin, remote) = origin();
    let clone = Repository::clone_of(&remote, Scratch::new("reads-clone"));
    let start = Revision::new(clone.head());
    let home = scratch.path("home");
    std::fs::create_dir_all(&home).expect("a scratch home");
    let calls = common::direct(&scratch.path("child-call"));
    let profile = GitWorktree::with_login(
        PlaceData::default(),
        Login::given(&[("HOME", &home.to_string_lossy()), ("LANG", "C")]),
        &calls,
    )
    .with_own(&scratch.path("data/flume"));
    let place = PlaceRef {
        repository: clone.name(),
        location: profile
            .location(&clone.name(), "fix--work")
            .expect("the place's location"),
        branch: "fix/work".into(),
        base: "main".into(),
        drive: "local".into(),
    };
    assert_eq!(
        profile.make(&place.repository, &start, &place.branch, &place.location),
        MakeOutcome::Made,
        "the live place made"
    );
    let at = PathBuf::from(&place.location);
    let at = at.as_path();
    std::fs::write(at.join("work.txt"), "committed work\n").expect("the place's work");
    git(at, &["add", "work.txt"]);
    git(at, &["commit", "--quiet", "-m", "the place's work"]);
    let head = Revision::new(git(at, &["rev-parse", "HEAD"]));
    std::fs::write(at.join("README"), "changed and not committed\n").expect("uncommitted work");
    std::fs::write(at.join("notes.txt"), "neither committed nor ignored\n")
        .expect("untracked work");
    git(at, &["worktree", "lock", "--reason", LOCKED, "."]);
    let checkouts = scratch.path("data/flume/places/standing");
    let checkout = Checkout {
        repository: clone.name(),
        folder: "clone".into(),
        revision: start.clone(),
    };
    assert_eq!(
        profile.make_checkouts(
            &checkouts.to_string_lossy(),
            std::slice::from_ref(&checkout)
        ),
        MakeOutcome::Made,
        "a standing role's checkout made"
    );
    let nowhere = scratch.path("nowhere");
    std::fs::create_dir_all(&nowhere).expect("a folder in no repository");
    let state = scratch.path("state");
    std::fs::create_dir_all(state.join("sluice")).expect("a state folder no sluice host serves");
    let world = World {
        sluice: Sluice::new()
            .with_env("XDG_STATE_HOME", Some(&state.to_string_lossy()))
            .with_env(
                subscription::USER_SCRATCH,
                Some(&scratch.root.to_string_lossy()),
            ),
        openspec: OpenSpec::cached_in(scratch.path("cache")),
        clone,
        remote,
        place,
        profile,
        start,
        head,
        nowhere,
    };
    // The change read once, through `openspec`, whose reading is kept.
    let first = world.round();

    counting.reset();
    let mut rounds = vec![];
    for _ in 0..100 {
        rounds.push(world.round());
    }
    assert_eq!(
        counting.count(),
        0,
        "the git processes of 100 rounds of reads"
    );
    assert!(
        rounds.iter().all(|round| *round == first),
        "a round read otherwise than the first"
    );

    let clone = world.clone.name();
    let remote = |revision: &str| Revision::new(git(&world.remote, &["rev-parse", revision]));
    assert_eq!(
        first.bases,
        BOLTS
            .iter()
            .map(|bolt| BaseRevision::At {
                revision: remote(&format!("train/{bolt}")),
            })
            .collect::<Vec<_>>(),
        "each bolt's head as the copy holds it"
    );
    assert_eq!(first.lands, LandsOn::Lands, "the policy lands main");
    assert!(first.forecast, "a forecast with no sluice host could read");
    assert_eq!(
        first.place,
        PlaceRead::Live {
            branch: "fix/work".into(),
            head: world.head.clone(),
            holds: Holds {
                uncommitted: vec!["README".into()],
                untracked: vec!["notes.txt".into()],
                lock: Some(LOCKED.into()),
            },
        },
        "the place's branch, head and work"
    );
    match &first.change {
        ChangeRead::Read { facts } => {
            assert!(facts.exists && facts.planning_complete, "{facts:?}");
            assert_eq!(
                facts
                    .tasks
                    .iter()
                    .map(|task| (task.text.as_str(), task.ticked))
                    .collect::<Vec<_>>(),
                vec![("1.1 the first", true), ("1.2 the second", false)],
                "the change's tasks"
            );
        }
        other => panic!("the change read as {other:?}"),
    }
    assert_eq!(first.kinds, vec!["research".to_string()], "the kinds");
    assert_eq!(
        first.binding.0,
        BindingRead::Read {
            binding: Binding {
                place: Some("git-worktree".into()),
                change: Some("openspec".into()),
                merge_queue: Some("sluice".into()),
                claims: None,
            }
        },
        "the binding"
    );
    assert_eq!(first.default, Some("main".into()), "the default branch");
    assert_eq!(
        first.origin.1,
        OriginBranch::At {
            revision: remote("main")
        },
        "main at origin as the copy holds it"
    );
    let refs = BTreeMap::from([
        ("refs/heads/main".to_string(), Ok(world.start.clone())),
        ("refs/remotes/origin/main".to_string(), Ok(remote("main"))),
    ]);
    assert_eq!(
        first.refs,
        Ok(BTreeMap::from([("main".to_string(), refs)])),
        "main's own ref and origin's"
    );
    assert_eq!(
        first.heads,
        vec![Some(world.start.clone()), Some(world.head.clone())],
        "the clone's main and the place's branch"
    );
    assert!(
        first.since.0 && first.since.1 == vec![world.head.clone()],
        "the place's commit since its start: {:?}",
        first.since
    );
    assert_eq!(
        first.unanswered,
        Unanswered {
            head: None,
            files: vec![],
            touch: None,
            kinds: true,
            change: true,
            common: None,
            default: None,
            place: true,
        },
        "the reads git cannot answer"
    );
    assert_eq!(first.lock, LockRead::None, "a lock the revision lacks");

    // The sluice fetcher's head of main for a launch, a stand-in sluice
    // host answering its refresh, starts no git: git-reads' "The sluice
    // fetcher starts no git".
    let served = scratch.path("served");
    std::fs::create_dir_all(served.join("sluice")).expect("the stand-in's state folder");
    let user = common::resident::user_scratch();
    let socket = subscription::socket_from(|name| match name {
        "XDG_STATE_HOME" => Some(served.clone().into()),
        subscription::USER_SCRATCH => Some(user.clone().into()),
        _ => None,
    })
    .expect("the stand-in's socket");
    let host = RefreshHost::serve(&socket, "0.129.0");
    let fetcher = SluiceFetcher::over(
        Sluice::new()
            .with_env("XDG_STATE_HOME", Some(&served.to_string_lossy()))
            .with_env(subscription::USER_SCRATCH, Some(&user.to_string_lossy())),
    );
    let main = remote("main");
    counting.reset();
    let head = fetcher.head(&clone, "origin", "main", HeadFor::Launch);
    assert_eq!(
        head,
        RemoteHead::At { revision: main },
        "main at origin, as sluice host's stand-in answers its refresh"
    );
    assert_eq!(
        counting.count(),
        0,
        "the git processes of the sluice fetcher's head"
    );
    assert_eq!(host.asks().len(), 1, "the stand-in's asks");
    let _ = std::fs::remove_dir_all(&user);

    // An act starts git: the standing role's checkout moved to a bolt.
    let bolt = remote("train/one");
    let moved = PlaceRef {
        repository: clone.clone(),
        location: checkouts.join("clone").to_string_lossy().into_owned(),
        branch: String::new(),
        base: String::new(),
        drive: "local".into(),
    };
    assert_eq!(
        world.profile.move_checkout(&moved, &bolt),
        Moved::Moved,
        "the checkout moved"
    );
    assert!(
        counting.count() > 0,
        "a checkout's move started no git: the count counts nothing"
    );
    match world.profile.read(&moved) {
        PlaceRead::Live { head, .. } => assert_eq!(head, bolt, "the checkout's revision"),
        other => panic!("the moved checkout read as {other:?}"),
    }
    git(at, &["worktree", "unlock", "."]);

    main_checkouts(&counting);
    println!(
        "reads: 100 rounds of reads started no git process; a checkout's move started git; \
         a quiet keep of the main checkouts started none, and a main checkout's move started git"
    );
}

/// git-reads' "A quiet keep starts no git process" and "A main
/// checkout's move starts git": the main checkouts of a clone whose view
/// stands at origin's tip, another's that holds a change and is left, and
/// a dropped repository's that holds a commit, kept twice under the
/// counting `git`, start no git; once origin's `main` of the first moves
/// and its clone is fetched, a keep starts the move's call and the
/// records' two, and the view stands at origin's new tip.
fn main_checkouts(counting: &Counting) {
    use common::checkouts::{keeping, Host};
    use flume::host::checkouts::Outcome;
    let host = Host::new();
    let flume = host.origin("agentplot/flume");
    let eddy = host.origin("agentplot/eddy");
    host.origin("agentplot/gone");
    let (outcome, _) = host.keep(&keeping(&[
        "agentplot/flume",
        "agentplot/eddy",
        "agentplot/gone",
    ]));
    assert_eq!(outcome, Outcome::Kept, "the main checkouts made");
    let view = |address: &str| host.home.join("Code").join(address);
    std::fs::write(view("agentplot/eddy").join("README"), "mine\n").expect("a change");
    eddy.land("main", "README", "two\n");
    let gone = view("agentplot/gone");
    std::fs::write(gone.join("README"), "mine\n").expect("a commit's change");
    git(&gone, &["commit", "--quiet", "--all", "-m", "mine"]);
    let kept = keeping(&["agentplot/flume", "agentplot/eddy"]);

    counting.reset();
    for _ in 0..2 {
        let (outcome, _) = host.keep(&kept);
        assert_eq!(outcome, Outcome::Kept, "a quiet keep");
    }
    assert_eq!(
        counting.count(),
        0,
        "the git processes of two quiet keeps of the main checkouts"
    );
    assert!(
        gone.exists(),
        "the dropped view holding a commit is removed"
    );

    let landed = flume.land("main", "README", "two\n");
    counting.reset();
    let (outcome, lines) = host.keep(&kept);
    assert_eq!(outcome, Outcome::Kept, "{lines:?}");
    assert_eq!(
        counting.count(),
        3,
        "the git processes of a main checkout's move and its records: {lines:?}"
    );
    assert_eq!(
        git(&view("agentplot/flume"), &["rev-parse", "HEAD"]),
        landed,
        "the main checkout at origin's new tip"
    );
}
