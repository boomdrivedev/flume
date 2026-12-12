//! The change profile over OpenSpec: the change seam's scenarios against
//! it on scratch repositories, planning complete read through the pinned
//! `openspec status` for every schema
//! (a-changes-planning-is-complete-as-openspec-reads-it), a change that
//! skips specs among them, and the other facts read from the files, all
//! held to `openspec` at five revisions of one change
//! (a-fact-of-a-change-agrees-with-the-changes-own-reader). A change is
//! read through `openspec` once for the files its `status` reads, and what
//! a read killed before its end left is gone by the next read.

use crate::common::*;
use flume::git::Git;
use flume::profiles::change::openspec::OpenSpec;
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::change::{self, ChangeHarness};
use flume_seams::*;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::process::{Command, Stdio};

/// The profile keeping its readings and checkouts in a cache folder of
/// the test's own, in the scratch it is given with.
fn profile() -> (Scratch, OpenSpec) {
    let cache = Scratch::new("openspec-cache");
    let openspec = OpenSpec::cached_in(cache.path("cache"), &calls());
    (cache, openspec)
}

/// What stands in the checkouts of the profile's cache folder in `cache`,
/// each by its name.
fn checkouts(cache: &Scratch) -> BTreeSet<String> {
    std::fs::read_dir(cache.path("cache/checkouts"))
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default()
}

/// Writes the change `name` so that it stands as `facts` say: its folder
/// where it exists, its archive's where it is archived, the artifacts
/// before the tasks where its planning is complete, and its tasks.
fn write_change(repository: &Repository, name: &str, facts: &ChangeFacts) {
    let mut folders = vec![];
    if facts.exists {
        folders.push(format!("openspec/changes/{name}"));
    }
    if facts.archived {
        folders.push(format!("openspec/changes/archive/2026-10-28-{name}"));
    }
    for folder in folders {
        repository.write(&format!("{folder}/.openspec.yaml"), "schema: spec-driven\n");
        if facts.planning_complete {
            repository.write(&format!("{folder}/proposal.md"), "# Proposal\n");
            repository.write(&format!("{folder}/specs/one/spec.md"), "# One\n");
            repository.write(&format!("{folder}/design.md"), "# Design\n");
        }
        if facts.planning_complete || !facts.tasks.is_empty() {
            repository.write(&format!("{folder}/tasks.md"), &tasks_file(facts));
        }
    }
}

/// A `tasks.md` holding the change's tasks: those in a group with no
/// number or title, or in none, above every heading, then each group's
/// `## <n>. <title>` heading and its tasks.
fn tasks_file(facts: &ChangeFacts) -> String {
    let line = |task: &Task| {
        format!(
            "- [{}] {}\n",
            if task.ticked { "x" } else { " " },
            task.text
        )
    };
    let headed = |task: &Task| {
        task.group
            .and_then(|group| facts.groups.get(group))
            .is_some_and(|group| group.number.is_some())
    };
    let mut text = String::from("# Tasks\n\n");
    text.extend(facts.tasks.iter().filter(|task| !headed(task)).map(line));
    for (at, group) in facts.groups.iter().enumerate() {
        if let (Some(number), Some(title)) = (&group.number, &group.title) {
            text.push_str(&format!("\n## {number}. {title}\n\n"));
            text.extend(facts.tasks_of(at).map(line));
        }
    }
    text
}

struct Harness {
    _cache: Scratch,
    seam: OpenSpec,
    kept: RefCell<Vec<Repository>>,
}

impl Harness {
    fn new() -> Harness {
        let (_cache, seam) = profile();
        Harness {
            _cache,
            seam,
            kept: RefCell::default(),
        }
    }
}

impl ChangeHarness for Harness {
    type Seam = OpenSpec;

    fn seam(&self) -> &OpenSpec {
        &self.seam
    }

    fn committed(&self, name: &str, facts: &ChangeFacts) -> (String, Revision) {
        let repository = Repository::new("change");
        write_change(&repository, name, facts);
        let revision = Revision::new(repository.commit("the change"));
        let named = (repository.name(), revision);
        self.kept.borrow_mut().push(repository);
        named
    }
}

#[test]
fn the_change_profile_passes_the_change_scenarios() {
    pass_all("change", &change::scenarios(), Harness::new);
}

#[test]
fn the_change_lies_at_its_folder() {
    assert_eq!(
        OpenSpec::new(&calls()).path("plan"),
        "openspec/changes/plan"
    );
}

#[test]
fn reading_writes_nothing() {
    let (_cache, openspec) = profile();
    let repository = Repository::new("untouched");
    write_change(
        &repository,
        "plan",
        &ChangeFacts {
            exists: true,
            planning_complete: true,
            tasks: vec![Task {
                text: "1.1 one".into(),
                ticked: false,
                group: Some(0),
            }],
            archived: false,
            groups: vec![TaskGroup {
                number: Some("1".into()),
                title: Some("One".into()),
            }],
        },
    );
    let revision = Revision::new(repository.commit("the change"));
    let before = repository.git(&["status", "--porcelain", "--ignored"]);
    let refs = repository.git(&["for-each-ref"]);
    let worktrees = repository.git(&["worktree", "list", "--porcelain"]);
    openspec.read_change(&repository.name(), &revision, "plan");
    assert_eq!(
        repository.git(&["status", "--porcelain", "--ignored"]),
        before
    );
    assert_eq!(repository.git(&["for-each-ref"]), refs);
    assert_eq!(
        repository.git(&["worktree", "list", "--porcelain"]),
        worktrees
    );
}

/// What the pinned `openspec` gives of the change in the checkout: its
/// existence and planning complete from `status`, its tasks from
/// `instructions apply`, each task's text and whether it is ticked, since
/// OpenSpec gives no task its group.
fn openspec_reads(dir: &std::path::Path, name: &str) -> (bool, bool, Vec<(String, bool)>) {
    let run = |args: &[&str]| {
        let output = Command::new("openspec")
            .args(args)
            .current_dir(dir)
            .env("OPENSPEC_TELEMETRY", "0")
            .env("OPENSPEC_NO_UPDATE_CHECK", "1")
            .env("NO_COLOR", "1")
            .output()
            .expect("the pinned openspec runs");
        serde_json::from_slice::<serde_json::Value>(&output.stdout).ok()
    };
    let status = run(&["status", "--change", name, "--json"]);
    let planning = status
        .as_ref()
        .and_then(|status| status.get("isPlanningComplete"))
        .and_then(|complete| complete.as_bool());
    let exists = planning.is_some();
    let tasks = run(&["instructions", "apply", "--change", name, "--json"])
        .and_then(|apply| apply.get("tasks").cloned())
        .and_then(|tasks| tasks.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .map(|task| {
            (
                task["description"].as_str().unwrap_or_default().to_string(),
                task["done"].as_bool().unwrap_or_default(),
            )
        })
        .collect();
    (exists, planning.unwrap_or(false), tasks)
}

#[test]
fn the_file_reading_agrees_with_openspec_at_five_revisions() {
    let (_cache, openspec) = profile();
    let repository = Repository::new("agreement");
    repository.write("openspec/config.yaml", "schema: spec-driven\n");
    repository.write("openspec/specs/.keep", "");
    let folder = "openspec/changes/plan";
    let mut revisions = vec![];

    repository.write(&format!("{folder}/.openspec.yaml"), "schema: spec-driven\n");
    repository.write(&format!("{folder}/proposal.md"), "# Proposal\n");
    revisions.push(repository.commit("created"));

    repository.write(&format!("{folder}/specs/one/spec.md"), "# One\n");
    repository.write(&format!("{folder}/design.md"), "# Design\n");
    revisions.push(repository.commit("specified"));

    repository.write(
        &format!("{folder}/tasks.md"),
        "# Tasks\n\n## 1. One\n\n- [ ] 1.1 the first\n- [ ] 1.2 the second\n\n## 2. Two\n\n- [ ] 2.1 the third\n",
    );
    revisions.push(repository.commit("planned"));

    repository.write(
        &format!("{folder}/tasks.md"),
        "# Tasks\n\n## 1. One\n\n- [x] 1.1 the first\n- [ ] 1.2 the second\n\n## 2. Two\n\n- [ ] 2.1 the third\n",
    );
    revisions.push(repository.commit("one ticked"));

    std::fs::create_dir_all(repository.dir.join("openspec/changes/archive")).expect("the archive");
    std::fs::rename(
        repository.dir.join(folder),
        repository
            .dir
            .join("openspec/changes/archive/2026-10-28-plan"),
    )
    .expect("archived");
    revisions.push(repository.commit("archived"));

    for (n, revision) in revisions.iter().enumerate() {
        let read = match openspec.read_change(&repository.name(), &Revision::new(revision), "plan")
        {
            ChangeRead::Read { facts } => facts,
            other => panic!("revision {n} read as {other:?}"),
        };
        repository.git(&["checkout", "--quiet", revision]);
        let (exists, planning, tasks) = openspec_reads(&repository.dir, "plan");
        assert_eq!(read.exists, exists, "existence at revision {n}");
        if exists {
            assert_eq!(
                read.planning_complete, planning,
                "planning complete at revision {n}"
            );
            assert_eq!(
                read.tasks
                    .iter()
                    .map(|task| (task.text.clone(), task.ticked))
                    .collect::<Vec<_>>(),
                tasks,
                "the tasks at revision {n}"
            );
            if n >= 2 {
                assert_eq!(read.groups.len(), 2, "the groups at revision {n}");
                assert_eq!(read.first_unticked_group(), Some(0), "at revision {n}");
            }
        }
        assert_eq!(read.archived, n == 4, "archived at revision {n}");
    }
    repository.git(&["checkout", "--quiet", "main"]);
}

#[test]
fn a_change_of_another_schema_is_read_through_openspec() {
    let (cache, openspec) = profile();
    let repository = Repository::new("other-schema");
    let git = Git::at(&repository.name(), &calls());
    let folder = "openspec/changes/plan";
    repository.write(&format!("{folder}/.openspec.yaml"), "schema: spec-driven\n");
    repository.write(&format!("{folder}/proposal.md"), "# Proposal\n");
    let revision = Revision::new(repository.commit("created"));
    assert_eq!(openspec.status(&git, &revision, "plan"), Ok(Some(false)));
    assert_eq!(openspec.status(&git, &revision, "absent"), Ok(None));
    repository.write(
        &format!("{folder}/.openspec.yaml"),
        "schema: a-schema-of-its-own\n",
    );
    let revision = Revision::new(repository.commit("another schema"));
    let read = openspec.read_change(&repository.name(), &revision, "plan");
    match read {
        ChangeRead::Read { facts } => assert!(facts.exists, "{facts:?}"),
        ChangeRead::CouldNotRead { reason } => assert!(
            reason.contains("openspec"),
            "a change of another schema not read through openspec: {reason}"
        ),
    }
    let left = checkouts(&cache);
    assert!(
        left.is_empty(),
        "a checkout for the read was left: {left:?}"
    );
}

#[test]
fn a_change_that_skips_specs_is_planned_as_openspec_reads_it() {
    let (_cache, openspec) = profile();
    let repository = Repository::new("skips-specs");
    repository.write("openspec/config.yaml", "schema: spec-driven\n");
    repository.write("openspec/specs/.keep", "");
    let folder = "openspec/changes/plan";
    repository.write(&format!("{folder}/proposal.md"), "# Proposal\n");
    repository.write(&format!("{folder}/design.md"), "# Design\n");
    repository.write(
        &format!("{folder}/tasks.md"),
        "# Tasks\n\n## 1. One\n\n- [ ] 1.1 the first\n",
    );
    for (marker, planned) in [
        ("schema: spec-driven\nskip_specs: true\n", true),
        ("schema: spec-driven\n", false),
        ("schema: spec-driven\nskip_specs: yes\n", false),
    ] {
        repository.write(&format!("{folder}/.openspec.yaml"), marker);
        let revision = repository.commit(marker);
        let read = match openspec.read_change(&repository.name(), &Revision::new(&revision), "plan")
        {
            ChangeRead::Read { facts } => facts,
            other => panic!("{marker:?} read as {other:?}"),
        };
        repository.git(&["checkout", "--quiet", &revision]);
        let (_, reads, _) = openspec_reads(&repository.dir, "plan");
        repository.git(&["checkout", "--quiet", "main"]);
        assert!(read.exists, "the change standing with {marker:?}");
        assert_eq!(
            read.planning_complete, reads,
            "planning complete with {marker:?} as openspec reads it"
        );
        assert_eq!(
            read.planning_complete, planned,
            "planning complete with {marker:?}"
        );
    }
}

/// Whether `openspec` reads the change `plan` planned at `revision`.
fn planned(openspec: &OpenSpec, repository: &Repository, revision: &Revision) -> bool {
    match openspec.read_change(&repository.name(), revision, "plan") {
        ChangeRead::Read { facts } => facts.planning_complete,
        other => panic!("read as {other:?}"),
    }
}

/// Sets the mode of `folder`, so that a file can be made in it or not.
fn mode(folder: &std::path::Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(mode)).expect("its mode");
}

#[test]
fn a_change_is_read_through_openspec_once_for_the_files_its_status_reads() {
    let (cache, openspec) = profile();
    let repository = Repository::new("read-once");
    repository.write("openspec/config.yaml", "schema: spec-driven\n");
    repository.write("openspec/specs/one/spec.md", "# One\n");
    let folder = "openspec/changes/plan";
    repository.write(&format!("{folder}/.openspec.yaml"), "schema: spec-driven\n");
    repository.write(&format!("{folder}/proposal.md"), "# Proposal\n");
    let created = Revision::new(repository.commit("created"));
    assert!(
        !planned(&openspec, &repository, &created),
        "openspec reads a change with its proposal alone not planned"
    );

    // The reading kept is given a word openspec never gave this change,
    // and no checkout can be made: a read that gives that word ran no
    // openspec, and a read that unpacked anything would be refused.
    let readings: Vec<_> = std::fs::read_dir(cache.path("cache/readings"))
        .expect("the readings")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    assert_eq!(readings.len(), 1, "one reading kept: {readings:?}");
    std::fs::write(&readings[0], "true").expect("the reading");
    let unpacking = cache.path("cache/checkouts");
    mode(&unpacking, 0o555);
    let again = planned(&openspec, &repository, &created);
    // A revision whose change is the same and whose specs, other changes
    // and archive are not: files `openspec status --change` does not read.
    repository.write("openspec/specs/one/spec.md", "# One, again\n");
    repository.write("openspec/specs/two/spec.md", "# Two\n");
    repository.write("openspec/changes/other/proposal.md", "# Other\n");
    repository.write(
        "openspec/changes/archive/2026-10-28-old/proposal.md",
        "# Old\n",
    );
    let elsewhere = Revision::new(repository.commit("elsewhere"));
    let at_another_revision = planned(&openspec, &repository, &elsewhere);
    mode(&unpacking, 0o755);
    assert!(again, "a second read of the revision runs no openspec");
    assert!(
        at_another_revision,
        "a read of the same files at another revision runs no openspec"
    );

    // A file of the change is read through openspec again.
    repository.write(&format!("{folder}/design.md"), "# Design\n");
    let designed = Revision::new(repository.commit("designed"));
    assert!(
        !planned(&openspec, &repository, &designed),
        "a change whose files changed is read through openspec"
    );
    assert_eq!(checkouts(&cache), BTreeSet::new(), "no checkout left");
}

#[test]
fn what_a_read_killed_before_its_end_left_is_gone_by_the_next_read() {
    let (cache, openspec) = profile();
    let repository = Repository::new("killed");
    repository.write("openspec/changes/plan/proposal.md", "# Proposal\n");
    let revision = Revision::new(repository.commit("created"));
    planned(&openspec, &repository, &revision);
    let unpacking = cache.path("cache/checkouts");
    let checkout = |id: &str| {
        let made = unpacking.join(id).join("openspec/changes/plan");
        std::fs::create_dir_all(&made).expect("a checkout");
        std::fs::write(made.join("proposal.md"), "# Proposal\n").expect("its file");
    };

    // A read that runs: its checkout and its lock, held by a process of
    // its own until it is killed, which lets the lock go with it.
    checkout("running");
    let lock = std::fs::File::create(unpacking.join("running.lock")).expect("its lock");
    lock.lock().expect("the lock taken");
    let mut running = Command::new("sleep")
        .arg("600")
        .stdin(Stdio::from(lock))
        .spawn()
        .expect("a process to hold the lock");
    // What reads cut short left: a checkout and its lock, which no process
    // holds; a lock whose checkout was removed; and a checkout whose lock
    // was removed.
    checkout("killed");
    std::fs::write(unpacking.join("killed.lock"), "").expect("its lock");
    std::fs::write(unpacking.join("removed.lock"), "").expect("a lock alone");
    checkout("cut-short");

    planned(&openspec, &repository, &revision);
    let left = checkouts(&cache);
    running.kill().expect("the read killed");
    running.wait().expect("the read ended");
    assert_eq!(
        left,
        BTreeSet::from(["running".to_string(), "running.lock".to_string()]),
        "the next read removes what reads cut short left, and no read that runs"
    );
    planned(&openspec, &repository, &revision);
    assert_eq!(
        checkouts(&cache),
        BTreeSet::new(),
        "the read killed left nothing past the next read"
    );
}
