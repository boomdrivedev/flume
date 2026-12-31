//! The kinds profile over weir's kind format: the kinds seam's scenarios
//! against it on scratch repositories, among them a place that keeps its
//! kind's stages after its base declares the kind's next version, and a
//! repository that declares no binding; a stage's repeat, an agents
//! table's mode, a key and a tool that an agents table cannot have, a
//! working copy's kinds checked, an
//! elaboration section, a repository's goals and a stage's standing
//! instructions, the binding from the default branch, a place
//! profile flume does not hold, flume's own kinds, one declaration per
//! version with change@1 to change@15, chore@1 to chore@4, and fix@1 to
//! fix@4 side by side, change@6 to change@15 statechart kinds, what their
//! prompts ask, the newest's one way to ask and the mode they give
//! (flumes-own-kinds-give-their-agents-full-and-one-way-to-ask), change@5's
//! OpenSpec commands, change@6's archive check in a scratch copy of the
//! specs (open-changes-archive-cleanly), and change@7's run of the merge
//! queue's checks once, at verify
//! (a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once),
//! change@8's stop that needs an answer, change@9's pointer to Boom's
//! proposing-claims skill before a claim is proposed
//! (a-rule-two-tools-apply-has-one-owner), change@10's apply delivering
//! all its change names or stopping short
//! (a-stage-of-flumes-own-kinds-delivers-all-its-place-names-or-stops-short),
//! change@11's apply with no `partial:` line and its propose writing
//! tasks that cover all its change names or stopping short, change@12's
//! verify writing nothing inside the place while the checks run
//! (a-steps-report-is-written-where-no-gate-reads), change@13's
//! window for each stage (each-stage-of-a-kind-declares-its-agents-window),
//! change@14's one commit for each task
//! (flumes-kinds-make-one-commit-for-each-task-with-its-tick),
//! and fix@3's and chore@3's paragraph that leaves to the merge queue what
//! it checks, and the line of change@15, fix@4 and chore@4 on what is written
//! about a person;
//! a host's source's listing, its packages and their hashes wherever they
//! lie, the repository's lock at a revision, a lock written and read back,
//! and the packages refused at another identity, naming a part outside
//! them, an environment or a program by a location
//! (a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself);
//! and a kind that lands with no stages beside one that does not and a
//! table of settings; and such a kind naming its landing fix, by an
//! identity with its version, and its bound, in a repository's
//! declaration and a package, and what weir and flume refuse of them, and
//! a base place's launch holding it, or refused where it resolves to no
//! kind (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).

use crate::common::engine::{base_at, engine};
use crate::common::*;
use flume::profiles::kinds::weir::{Weir, DECLARATION, LOCK};
use flume_conformance::engine::repeating_stages::GROUPS;
use flume_conformance::engine::settling::{
    archive, change_at_verify, deliver_fix, fix_begun, write_change,
};
use flume_conformance::engine::statecharts;
use flume_conformance::engine::world::{launch, launched, refused, World, REPOSITORY};
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::kinds::{self, entry, KindsHarness, SourceDir};
use flume_core::Answer;
use flume_fakes::Plan;
use flume_seams::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A kind written in the format, each stage's prompt a file beside the
/// declaration under `prompts/`.
fn written(kinds: &[Kind]) -> (String, Vec<(String, String)>) {
    let mut text = String::new();
    let mut prompts = vec![];
    for kind in kinds {
        text.push_str(&format!(
            "[kinds.{}]\nversion = {}\nbranch = \"{}\"\nstarts_unready = {}\nlands = {}\n\n",
            kind.name, kind.version, kind.branch_prefix, kind.starts_unready, kind.lands
        ));
        for stage in &kind.stages {
            let prompt = format!("prompts/{}-{}.md", kind.name, stage.name);
            prompts.push((prompt.clone(), stage.prompt.clone()));
            text.push_str(&format!(
                "[[kinds.{}.stages]]\nname = \"{}\"\nprompt = \"{prompt}\"\n",
                kind.name, stage.name
            ));
            if stage.policy == Policy::Manual {
                text.push_str("policy = \"manual\"\n");
            }
            if !stage.deliverables.is_empty() {
                let spelled: Vec<String> = stage
                    .deliverables
                    .iter()
                    .map(|deliverable| {
                        format!(
                            "\"{}\"",
                            match deliverable {
                                Deliverable::Claims => "claims".into(),
                                Deliverable::Commits => "commits".to_string(),
                                Deliverable::ChangeWritten => "change".into(),
                                Deliverable::TasksTicked => "tasks".into(),
                                Deliverable::ChangeArchived => "archived".into(),
                                Deliverable::Report { path } => format!("report:{path}"),
                                Deliverable::CommittedReport { path } =>
                                    format!("committed:{path}"),
                                Deliverable::Unreadable { spelled } => spelled.clone(),
                            }
                        )
                    })
                    .collect();
                text.push_str(&format!("deliverables = [{}]\n", spelled.join(", ")));
            }
            let agents: Vec<String> = stage
                .agents
                .iter()
                .map(|agent| {
                    let mut fields = vec![];
                    for (name, value) in [
                        ("program", &agent.program),
                        ("model", &agent.model.as_ref().map(PerProgram::written)),
                        ("instructions", &agent.instructions),
                        ("beside", &agent.beside),
                    ] {
                        if let Some(value) = value {
                            fields.push(format!("{name} = \"{value}\""));
                        }
                    }
                    format!("{{ {} }}", fields.join(", "))
                })
                .collect();
            text.push_str(&format!("agents = [{}]\n", agents.join(", ")));
            if let Some(quiet) = stage.quiet_limit {
                text.push_str(&format!("quiet = \"{quiet}s\"\n"));
            }
            if let Some(to) = &stage.send_back_to {
                text.push_str(&format!("on_fail = \"{to}\"\n"));
            }
            if let Some(times) = stage.send_back_limit {
                text.push_str(&format!("max_send_backs = {times}\n"));
            }
            if !stage.makes.is_empty() {
                let names: Vec<String> = stage
                    .makes
                    .iter()
                    .map(|name| format!("\"{name}\""))
                    .collect();
                text.push_str(&format!("makes = [{}]\n", names.join(", ")));
            }
            if stage.repeats {
                text.push_str("repeat = \"per-task-group\"\n");
            }
            text.push('\n');
        }
    }
    (text, prompts)
}

/// Writes a declaration of `kinds`, with `more` after it, and its prompts
/// beside it at `file` under `root`.
fn write_declaration(root: &Path, file: &str, kinds: &[Kind], more: &str) {
    let (text, prompts) = written(kinds);
    let at = root.join(file);
    std::fs::create_dir_all(at.parent().expect("a directory")).expect("the directory");
    std::fs::write(&at, format!("{more}\n{text}")).expect("the declaration");
    for (prompt, body) in prompts {
        let path = at.parent().expect("a directory").join(prompt);
        std::fs::create_dir_all(path.parent().expect("a directory")).expect("the directory");
        std::fs::write(path, body).expect("the prompt");
    }
}

/// Writes each of `kinds` as a package of its own in `kinds_dir`, at
/// `<name>@<version>/` with its `kind.toml` and its prompts.
fn write_packages(kinds_dir: &Path, kinds: &[Kind]) {
    for kind in kinds {
        let at = format!("{}@{}/kind.toml", kind.name, kind.version);
        write_declaration(kinds_dir, &at, std::slice::from_ref(kind), "");
    }
}

/// Writes the package `entry`, `<name>@<version>`, in `kinds_dir`: its
/// `kind.toml` holding `declaration`, and each of `files` by its path
/// within it.
fn write_package(kinds_dir: &Path, entry: &str, declaration: &str, files: &[(&str, &str)]) {
    let dir = kinds_dir.join(entry);
    for (path, text) in std::iter::once(&("kind.toml", declaration)).chain(files) {
        let at = dir.join(path);
        std::fs::create_dir_all(at.parent().expect("a directory")).expect("the directory");
        std::fs::write(at, text).expect("the package's file");
    }
}

/// A lock's text recording `entries`, as weir's kind format spells one.
fn spelled_lock(entries: &[LockEntry]) -> String {
    entries
        .iter()
        .map(|entry| {
            format!(
                "[[kinds]]\nkind = \"{}\"\nhash = \"{}\"\n\n",
                entry.kind.spelled, entry.hash
            )
        })
        .collect()
}

/// A one-stage kind `name` at `version`, its prompt at `prompts/code.md`,
/// with `more` in its stage's table.
fn reviewing(name: &str, version: u32, more: &str) -> String {
    format!(
        "[kinds.{name}]\nversion = {version}\nbranch = \"{name}\"\n\n\
         [[kinds.{name}.stages]]\nname = \"code\"\nprompt = \"prompts/code.md\"\n\
         deliverables = [\"commits\"]\nagents = [{{}}]\n{more}"
    )
}

#[derive(Default)]
struct Harness {
    seam: Weir,
    kept: RefCell<Vec<Repository>>,
    scratch: RefCell<Vec<Scratch>>,
    /// Directories made read-only, made writable again before their
    /// scratch is removed.
    locked: RefCell<Vec<PathBuf>>,
}

impl Harness {
    fn keep(&self, repository: Repository) -> (String, Revision) {
        let named = (repository.name(), Revision::new(repository.head()));
        self.kept.borrow_mut().push(repository);
        named
    }

    /// A scratch directory kept while the harness lives, and the path
    /// `relative` within it.
    fn scratch(&self, label: &str, relative: &str) -> PathBuf {
        let scratch = Scratch::new(label);
        let path = scratch.path(relative);
        self.scratch.borrow_mut().push(scratch);
        path
    }

    /// A source `acme` whose directory is `kinds_dir`.
    fn acme(kinds_dir: &Path) -> SourceDir {
        SourceDir {
            source: "acme".into(),
            kinds_dir: kinds_dir.to_string_lossy().into_owned(),
        }
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        for dir in self.locked.borrow().iter() {
            let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755));
        }
    }
}

impl KindsHarness for Harness {
    type Seam = Weir;

    fn seam(&self) -> &Weir {
        &self.seam
    }

    fn declaring(&self, kinds: &[Kind]) -> (String, Revision) {
        let repository = Repository::new("kinds");
        write_declaration(&repository.dir, DECLARATION, kinds, "");
        repository.commit("the kinds declared");
        self.keep(repository)
    }

    fn launch_declaration(&self, kinds: &[Kind]) -> String {
        let scratch = Scratch::new("launch");
        write_declaration(&scratch.root, "launch/kinds.toml", kinds, "");
        let file = scratch.path("launch/kinds.toml");
        self.scratch.borrow_mut().push(scratch);
        file.to_string_lossy().into_owned()
    }

    fn unreadable(&self) -> (String, Revision) {
        let repository = Repository::new("unreadable");
        repository.write(
            DECLARATION,
            "[kinds.bump]\nversion = 0\n\n[[kinds.bump.stages]]\nname = \"code\"\n",
        );
        repository.commit("a declaration weir refuses");
        self.keep(repository)
    }

    fn binding(&self, binding: &Binding) -> String {
        let repository = Repository::new("binding");
        repository.write(DECLARATION, &profiles(binding));
        repository.commit("the binding");
        self.keep(repository).0
    }

    fn source(&self, kinds: &[Kind]) -> Option<SourceDir> {
        let kinds_dir = self.scratch("source", "kinds/acme");
        write_packages(&kinds_dir, kinds);
        Some(Harness::acme(&kinds_dir))
    }

    fn unreadable_source(&self) -> Option<SourceDir> {
        let kinds_dir = self.scratch("unreadable-source", "kinds/acme");
        std::fs::create_dir_all(kinds_dir.parent().expect("a directory")).unwrap();
        std::fs::write(&kinds_dir, "a file, which lists nothing").unwrap();
        Some(Harness::acme(&kinds_dir))
    }

    fn refused_package(&self) -> Option<(SourceDir, String, u32)> {
        let kinds_dir = self.scratch("refused-package", "kinds/acme");
        write_package(
            &kinds_dir,
            "bump@2",
            &reviewing("bump", 1, ""),
            &[("prompts/code.md", "{{brief}}")],
        );
        Some((Harness::acme(&kinds_dir), "bump".into(), 2))
    }

    fn lock_at(&self, entries: &[LockEntry]) -> Option<(String, Revision)> {
        let repository = Repository::new("lock-at");
        repository.write(LOCK, &spelled_lock(entries));
        repository.commit("the lock");
        Some(self.keep(repository))
    }

    fn no_lock_at(&self) -> Option<(String, Revision)> {
        Some(self.keep(Repository::new("no-lock-at")))
    }

    fn lock_file(&self, entries: &[LockEntry]) -> Option<String> {
        let path = self.scratch("lock-file", "flume/flume.lock");
        std::fs::create_dir_all(path.parent().expect("a directory")).unwrap();
        std::fs::write(&path, spelled_lock(entries)).unwrap();
        Some(path.to_string_lossy().into_owned())
    }

    fn no_lock_file(&self) -> Option<String> {
        let path = self.scratch("no-lock-file", "flume/flume.lock");
        Some(path.to_string_lossy().into_owned())
    }

    fn unreadable_lock_file(&self) -> Option<String> {
        let path = self.scratch("unreadable-lock", "flume.lock");
        std::fs::write(&path, "[[kinds]\nkind = ").unwrap();
        Some(path.to_string_lossy().into_owned())
    }

    fn unwritable_lock(&self, entries: &[LockEntry]) -> Option<String> {
        let path = self.scratch("unwritable-lock", "flume/flume.lock");
        let dir = path.parent().expect("a directory").to_path_buf();
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, spelled_lock(entries)).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
        self.locked.borrow_mut().push(dir);
        Some(path.to_string_lossy().into_owned())
    }
}

fn profiles(binding: &Binding) -> String {
    let mut text = String::from("[profiles]\n");
    for (seam, name) in [
        ("place", &binding.place),
        ("change", &binding.change),
        ("merge_queue", &binding.merge_queue),
    ] {
        if let Some(name) = name {
            text.push_str(&format!("{seam} = \"{name}\"\n"));
        }
    }
    text
}

#[test]
fn the_kinds_profile_passes_the_kinds_scenarios() {
    pass_all("kinds", &kinds::scenarios(), Harness::default);
}

/// A declaration of `train`, landing with no stages and `more` in its
/// table, and `mend` at version 1, landing with one code stage delivering
/// commits, its prompt at `prompts/code.md`.
fn trained(more: &str) -> String {
    format!(
        "[kinds.train]\nbranch = \"train\"\nlands = true\nstages = []\n{more}\n\n\
         [kinds.mend]\nversion = 1\nbranch = \"mend\"\nlands = true\n\n\
         [[kinds.mend.stages]]\nname = \"code\"\nprompt = \"prompts/code.md\"\n\
         deliverables = [\"commits\"]\nagents = [{{}}]\n"
    )
}

/// `repository` declaring `declaration`, mend's prompt beside it,
/// committed as `message`; the revision.
fn declaring_trained(repository: &Repository, declaration: &str, message: &str) -> Revision {
    repository.write(DECLARATION, declaration);
    repository.write(".config/prompts/code.md", "{{brief}}");
    Revision::new(repository.commit(message))
}

/// A scratch repository `label` binding the fakes' merge queue by the
/// name the world binds it by, and declaring `train` naming `landing_fix`
/// its landing fix with a bound of 2 beside `mend` at version 1; and the
/// launch of `train--spring` on `main` for the recipient `ops`, a session
/// that asks nothing, through the kinds profile, with the world it was
/// launched in and its answer.
fn spring_through_the_profile(label: &str, landing_fix: &str) -> (Repository, World, Answer) {
    let repository = Repository::new(label);
    let revision = declaring_trained(
        &repository,
        &format!(
            "[profiles]\nmerge_queue = \"queue\"\n\n{}",
            trained(&format!(
                "landing_fix = \"{landing_fix}\"\nmax_landing_fixes = 2"
            ))
        ),
        "train names its landing fix",
    );
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    base_at(&world, &repository.name(), &revision.0);
    let spring = Launch {
        repository: repository.name(),
        recipients: vec!["ops".into()],
        ..launch("train", "spring", None)
    };
    let answer = engine(&world, Arc::new(Weir)).launch(&spring);
    (repository, world, answer)
}

#[test]
fn a_base_places_launch_holds_the_landing_fix_the_profile_reads() {
    // The landing fix held through the profile: the core resolves the
    // landing fix the profile read as a launch's whole identity, holds it
    // with where it came from, and status gives it with the kind's bound
    // (status-gives-each-fact-of-each-place-with-where-it-came-from).
    let (repository, world, answer) = spring_through_the_profile("landing-fix-held", "repo/mend@1");
    launched(&answer).expect("the launch taken");
    let id = PlaceId::new(flume_fakes::place_location(
        &repository.name(),
        "train--spring",
    ));
    let held = world.held(&id).expect("the base place held");
    let fixes_as = held.place.fixes_as.expect("the kind of its fixes held");
    assert_eq!(fixes_as.identity.spelled, "repo/mend@1");
    assert_eq!(fixes_as.from.source, REPO_SOURCE, "where it came from");
    assert_eq!(
        (
            fixes_as.from.declaration_file.as_deref(),
            fixes_as.from.revision.clone()
        ),
        (Some(DECLARATION), Some(Revision::new(repository.head()))),
        "the repository's declaration at the launch's revision"
    );
    let places = match engine(&world, Arc::new(Weir)).status(Some(&id)) {
        Answer::Status { places, .. } => places,
        other => panic!("status answered {other:?}"),
    };
    assert_eq!(
        places
            .iter()
            .map(|place| (place.fix_kind.clone(), place.fix_limit))
            .collect::<Vec<_>>(),
        vec![(Some(fixes_as), Some(2))],
        "train--spring's fix kind and its bound in status"
    );
}

#[test]
fn a_landing_fix_at_a_version_not_declared_refuses_the_launch() {
    // A landing fix at a version the repository does not declare: the
    // identity resolves at the version it names, so `repo/mend@2` beside
    // `mend` at version 1 refuses the launch before the merge queue opens
    // anything, and nothing is held
    // (a-kinds-name-resolves-to-exactly-one-kind-by-its-identity).
    let (_repository, world, answer) =
        spring_through_the_profile("landing-fix-undeclared", "repo/mend@2");
    let reason = refused(&answer).expect("the launch refused");
    assert!(
        reason.contains("repo/mend@2") && reason.contains("declares mend at version 1"),
        "the refusal names neither the landing fix nor the version declared: {reason}"
    );
    assert_eq!(world.queue.log.count("open"), 0, "the merge queue's opens");
    assert!(world.store.places().is_empty(), "held state was left");
}

/// A declaration of `kind` whose stage `code` delivers `delivers` and
/// repeats per task group, beside stages that declare no repeat.
fn repeating(kind: &str, delivers: &str) -> String {
    format!(
        r#"[kinds.{kind}]

[[kinds.{kind}.stages]]
name = "construct"
prompt = "prompts/construct.md"
deliverables = ["change"]
agents = [{{}}]

[[kinds.{kind}.stages]]
name = "code"
prompt = "prompts/code.md"
deliverables = ["{delivers}"]
agents = [{{}}]
repeat = "per-task-group"

[[kinds.{kind}.stages]]
name = "verify"
prompt = "prompts/verify.md"
deliverables = ["archived"]
agents = [{{}}]
"#
    )
}

/// A scratch repository declaring `declaration`, each stage's prompt
/// beside it, and its head.
fn declaring_repeat(name: &str, declaration: &str) -> (Repository, String) {
    let repository = Repository::new(name);
    repository.write(DECLARATION, declaration);
    for stage in ["construct", "code", "verify"] {
        repository.write(
            &format!(".config/prompts/{stage}.md"),
            "{{brief}}\n\n{{needs}}",
        );
    }
    let head = repository.commit("a stage that repeats per task group");
    (repository, head)
}

#[test]
fn a_repeating_stage_is_read_through_weirs_crate() {
    let (repository, head) = declaring_repeat("repeat", &repeating("build", "tasks"));
    let KindsRead::Read { kinds, .. } = Weir.read_kinds(&repository.name(), &Revision::new(head))
    else {
        panic!("the declaration did not read");
    };
    let repeats: Vec<(&str, bool)> = kinds[0]
        .stages
        .iter()
        .map(|stage| (stage.name.as_str(), stage.repeats))
        .collect();
    assert_eq!(
        repeats,
        vec![("construct", false), ("code", true), ("verify", false)],
        "the stage delivering tasks repeats, and every other stage not"
    );
}

#[test]
fn a_repeat_on_a_stage_of_commits_refuses_the_launch_naming_the_field() {
    let (repository, head) = declaring_repeat("repeat-commits", &repeating("build", "commits"));
    let name = repository.name();
    match Weir.read_kinds(&name, &Revision::new(head.clone())) {
        KindsRead::CouldNotRead { reason } => assert!(
            reason.contains("kinds.build.stages[1].repeat"),
            "the read names not the stage's repeat: {reason}"
        ),
        other => panic!("a repeat on a stage of commits read as {other:?}"),
    }
    let world = World::new();
    base_at(&world, &name, &head);
    let mut build = launch("build", "one", Some("x"));
    build.repository = name;
    let reason =
        refused(&engine(&world, Arc::new(Weir)).launch(&build)).expect("the launch refused");
    assert!(
        reason.contains("kinds.build.stages[1].repeat"),
        "the refusal names not the stage's repeat: {reason}"
    );
    assert_eq!(world.place.log.count("make"), 0, "places made");
    assert!(world.store.places().is_empty(), "held state was left");
}

/// The kinds-profile spec's "A file of the default branch": a source's file is
/// read beside the declaration at the default branch's head, whatever another
/// branch holds, and one that cannot be read names its key
/// (the-goals-and-briefs-are-the-callers-or-the-repositorys-and-never-a-kinds).
#[test]
fn a_repositorys_file_of_context_is_read_at_its_default_branch() {
    const GOALS: &str = "# Goals\n\nEach page is quick for {{brief}}.\n";
    let declaring = |file: &str| {
        let kinds = reviewing("bump", 1, "");
        format!("[context.goals]\nfile = {file}\n\n{kinds}")
    };
    let repository = Repository::new("goals");
    repository.write(".config/prompts/code.md", "{{brief}}");
    repository.write("GOALS.md", GOALS);
    repository.write(DECLARATION, &declaring("\"../GOALS.md\""));
    let head = repository.commit("the goals");
    match Weir.read_kinds(&repository.name(), &Revision::new(&head)) {
        KindsRead::Read { kinds, .. } => assert_eq!(kinds.len(), 1, "the kinds beside it"),
        other => panic!("the kinds read as {other:?}"),
    }
    repository.git(&["checkout", "--quiet", "-b", "work"]);
    repository.write("GOALS.md", "Goals that the work wrote.\n");
    repository.commit("other goals on a branch");
    // With no remote, the default branch is the one checked out.
    repository.git(&["checkout", "--quiet", "main"]);
    let goals = ContextSource {
        gives: ContextGives::File {
            path: "GOALS.md".into(),
            text: GOALS.into(),
        },
        plugin: None,
        set_in: Some(".config/flume.toml".into()),
    };
    assert_eq!(
        Weir.read_context(&repository.name()),
        ContextRead::Read {
            sources: BTreeMap::from([("goals".into(), goals)])
        }
    );
    for (file, says) in [
        ("3", "a string"),
        ("\"nowhere.md\"", ".config/nowhere.md is not in"),
        ("\"../../GOALS.md\"", "lies outside the repository"),
    ] {
        repository.write(DECLARATION, &declaring(file));
        repository.commit(&format!("file = {file}"));
        match Weir.read_context(&repository.name()) {
            ContextRead::CouldNotRead { reason } => assert!(
                reason.contains("context.goals.file: ") && reason.contains(says),
                "file = {file}: {reason}"
            ),
            other => panic!("file = {file} read as {other:?}"),
        }
    }
}

/// The stage-context spec's "A worktree on another branch" and "A clone on
/// another branch": a repository's context and its binding are read at its
/// default branch, by the repository's folder and by a worktree's of it alike,
/// and at origin's where it has a remote
/// (a-repositorys-kinds-are-read-at-its-bases-revision-and-its-binding-at-its-default-branch).
#[test]
fn a_repositorys_context_is_read_at_its_default_branch_from_each_worktree() {
    let declaring = |place: &str, run: &str| {
        format!(
            "[profiles]\nplace = \"{place}\"\n\n[context.goals]\nfile = \"../GOALS.md\"\n\n[context.boom]\nrun = [\"{run}\"]\n"
        )
    };
    let repository = Repository::new("context-worktree");
    repository.write("GOALS.md", "The goals.\n");
    repository.write(DECLARATION, &declaring("git-worktree", "boom"));
    repository.commit("the context");
    let name = repository.name();
    let worktree = repository.scratch.path("worktree");
    let worktree = worktree.to_string_lossy().into_owned();
    repository.git(&["worktree", "add", "--quiet", "-b", "work", &worktree]);
    let in_worktree = Path::new(&worktree);
    std::fs::write(in_worktree.join("GOALS.md"), "Other goals.\n").expect("the goals");
    std::fs::write(
        in_worktree.join(DECLARATION),
        declaring("another", "another"),
    )
    .expect("the declaration");
    repository.git(&["-C", &worktree, "commit", "--quiet", "-am", "another"]);

    let source = |gives| ContextSource {
        gives,
        plugin: None,
        set_in: Some(".config/flume.toml".into()),
    };
    let goals = source(ContextGives::File {
        path: "GOALS.md".into(),
        text: "The goals.\n".into(),
    });
    let boom = source(ContextGives::Command {
        run: vec!["boom".into()],
    });
    let read = ContextRead::Read {
        sources: BTreeMap::from([("goals".into(), goals), ("boom".into(), boom)]),
    };
    for folder in [&name, &worktree] {
        assert_eq!(Weir.read_context(folder), read, "{folder}");
    }
    let binding = Weir.read_binding(&name);
    assert!(matches!(binding, BindingRead::Read { .. }), "{binding:?}");
    assert_eq!(Weir.read_binding(&worktree), binding);

    // With a remote it is origin's, whatever the clone itself has checked out.
    let remote = repository.bare_remote();
    let clone = Repository::clone_of(&remote, Scratch::new("context-clone"));
    clone.git(&["checkout", "--quiet", "work"]);
    assert_eq!(Weir.read_context(&clone.name()), read, "origin's");
    assert_eq!(Weir.read_binding(&clone.name()), binding, "origin's");
}

/// The kinds-profile spec's "Both formats" and "A file that the revision
/// lacks", of a stage's standing instructions.
#[test]
fn a_stages_standing_instructions_are_read() {
    const STANDING: &str = "Write no {{word}} twice.\n";
    let simple = |standing: &str| {
        format!(
            "[kinds.bump]\n\n[[kinds.bump.stages]]\nname = \"code\"\nprompt = \"p.md\"\nstanding = \"{standing}\"\ndeliverables = [\"commits\"]\nagents = [{{}}]\n\n[[kinds.bump.stages]]\nname = \"check\"\nprompt = \"p.md\"\ndeliverables = [\"commits\"]\nagents = [{{}}]\n"
        )
    };
    let state = |standing: &str, to: &str| {
        format!(
            "machine = \"stage\"\nparams = {{ agents = [{{}}], deliverables = [\"commits\"], prompt = \"p.md\"{standing} }}\ntransitions = [{{ when = {{ final = \"passed\" }}, to = \"{to}\" }}]\n"
        )
    };
    let chart = |standing: &str| {
        format!(
            "[kinds.persona]\nversion = 1\ntitle = \"Persona\"\nbranch = \"persona\"\nlands = false\n\n[kinds.persona.regions.main]\ninitial = \"build\"\n\n[kinds.persona.regions.main.states.build]\n{}\n[kinds.persona.regions.main.states.test]\n{}\n[kinds.persona.regions.main.states.done]\nfinal = true\n",
            state(&format!(", standing = \"{standing}\""), "test"),
            state("", "done"),
        )
    };
    let repository = Repository::new("standing");
    repository.write(".config/p.md", "{{brief}}");
    repository.write(".config/standing.md", STANDING);
    let read = |declaration: &str| {
        repository.write(DECLARATION, declaration);
        let head = repository.commit("standing instructions");
        Weir.read_kinds(&repository.name(), &Revision::new(head))
    };
    let both = format!("{}\n{}", simple("standing.md"), chart("standing.md"));
    let KindsRead::Read { kinds, .. } = read(&both) else {
        panic!("the declaration did not read: {:?}", read(&both));
    };
    let of = |name: &str| kinds.iter().find(|kind| kind.name == name).expect(name);
    let stages: Vec<Option<&str>> = of("bump")
        .stages
        .iter()
        .map(|stage| stage.standing.as_deref())
        .collect();
    assert_eq!(stages, [Some(STANDING), None], "the simple kind's");
    let stages = &of("persona").statechart.as_ref().expect("a chart").stages;
    assert_eq!(stages["main.build"].standing.as_deref(), Some(STANDING));
    assert_eq!(stages["main.test"].standing, None);
    for (declaration, field) in [
        (simple("nowhere.md"), "kinds.bump.stages[0].standing: "),
        (
            chart("nowhere.md"),
            "kinds.persona.regions.main.states.build.params.standing: ",
        ),
    ] {
        match read(&declaration) {
            KindsRead::CouldNotRead { reason } => assert!(
                reason.contains(field) && reason.contains("nowhere.md"),
                "{field} is not named in {reason}"
            ),
            other => panic!("a standing file that is absent read as {other:?}"),
        }
    }
}

/// The kinds-profile spec's "A stage's policy read" and "A policy weir
/// refuses": a stage's `policy` and its deliverable `claims` are read from
/// weir's `Stage` alone, and a policy that weir refuses refuses the launch
/// naming the stage's field, nothing made
/// (a-stages-end-takes-the-policy-auto-or-manual,
/// flume-defines-no-field-of-the-kind-format).
#[test]
fn a_stages_policy_is_read_through_weirs_crate() {
    let repository = Repository::new("policy");
    repository.write(
        DECLARATION,
        r#"[kinds.study]

[[kinds.study.stages]]
name = "gather"
prompt = "prompts/gather.md"
deliverables = ["commits"]
agents = [{}]

[[kinds.study.stages]]
name = "review"
prompt = "prompts/review.md"
deliverables = ["claims"]
policy = "manual"
agents = [{}]

[[kinds.study.stages]]
name = "conclude"
prompt = "prompts/conclude.md"
policy = "manual"
agents = [{}]
"#,
    );
    for stage in ["gather", "review", "conclude"] {
        repository.write(
            &format!(".config/prompts/{stage}.md"),
            "{{brief}}\n\n{{needs}}",
        );
    }
    let head = repository.commit("a stage that proposes");
    let KindsRead::Read { kinds, .. } = Weir.read_kinds(&repository.name(), &Revision::new(head))
    else {
        panic!("the declaration did not read");
    };
    let read: Vec<(&str, Policy, &[Deliverable])> = kinds[0]
        .stages
        .iter()
        .map(|stage| (stage.name.as_str(), stage.policy, &stage.deliverables[..]))
        .collect();
    assert_eq!(
        read,
        vec![
            ("gather", Policy::Auto, &[Deliverable::Commits][..]),
            ("review", Policy::Manual, &[Deliverable::Claims][..]),
            ("conclude", Policy::Manual, &[][..]),
        ],
        "each stage's policy and deliverable"
    );

    let reason = launch_refused(
        "a-policy-weir-lacks",
        r#"[[kinds.bump.stages]]
name = "code"
prompt = "prompts/bump-code.md"
deliverables = ["commits"]
agents = [{}]
policy = "sometimes"
"#,
        "bump",
    );
    assert!(
        reason.contains("kinds.bump.stages[0].policy"),
        "the refusal names not the stage's proposes: {reason}"
    );
}

/// The kinds-profile spec's "flume's own kinds propose nothing".
#[test]
fn flumes_own_kinds_end_each_stage_by_itself() {
    for kind in own_kinds() {
        for stage in &kind.stages {
            assert!(
                stage.policy == Policy::Auto && !stage.proposes(),
                "{}@{}'s {}: {:?} {:?}",
                kind.name,
                kind.version,
                stage.name,
                stage.policy,
                stage.deliverables
            );
        }
    }
}

/// The kinds-profile spec's "Both formats" of a stage's `context`: a
/// statechart's state gives it in its params, a simple kind's stage in an
/// entry of its own agents, in the order written, an empty list stays one, and
/// a stage that gives none has none.
#[test]
fn a_stage_lists_its_context() {
    let simple = |entry: &str| {
        let stage = |name: &str, entry: &str| {
            format!(
                "[[kinds.bump.stages]]\nname = \"{name}\"\nprompt = \"p.md\"\ndeliverables = [\"commits\"]\nagents = [{{ {entry} }}]\n\n"
            )
        };
        stage("code", entry) + &stage("check", "") + &stage("end", "context = []")
    };
    let chart = |more: &str| {
        let state = |name: &str, to: &str, more: &str| {
            format!(
                "[kinds.plan.regions.main.states.{name}]\nmachine = \"stage\"\nparams = {{ agents = [{{}}], deliverables = [\"commits\"], prompt = \"p.md\"{more} }}\ntransitions = [{{ when = {{ final = \"passed\" }}, to = \"{to}\" }}]\n\n"
            )
        };
        format!(
            "[kinds.plan]\ntitle = \"Plan\"\nlands = false\n\n[kinds.plan.regions.main]\ninitial = \"first\"\n\n{}{}{}[kinds.plan.regions.main.states.done]\nfinal = true\n",
            state("first", "second", more),
            state("second", "third", ""),
            state("third", "done", ", context = []"),
        )
    };
    let read = |declaration: &str| {
        let repository = Repository::new("context");
        repository.write(DECLARATION, declaration);
        repository.write(".config/p.md", "Work.\n\n{{needs}}\n");
        let at = Revision::new(repository.commit("kinds"));
        Weir.read_kinds(&repository.name(), &at)
    };
    const LIST: &str = "context = [\"goals\", { from = \"boom\", of = \"work\", kinds = [\"invariant\"], most = 3, whole = true }]";
    let listed = vec![
        ContextEntry::Name("goals".into()),
        ContextEntry::Asks(BTreeMap::from([
            ("from".to_string(), "boom".into()),
            ("of".to_string(), "work".into()),
            ("kinds".to_string(), serde_json::json!(["invariant"])),
            ("most".to_string(), 3.into()),
            ("whole".to_string(), true.into()),
        ])),
    ];
    let kinds = match read(&(simple(LIST) + &chart(&format!(", {LIST}")))) {
        KindsRead::Read { kinds, .. } => kinds,
        refused => panic!("the declaration did not read: {refused:?}"),
    };
    let of = |name: &str| {
        let kind = kinds.iter().find(|kind| kind.name == name);
        contexts(kind.expect("the kind"))
            .into_iter()
            .map(|(_, context)| context)
            .collect::<Vec<_>>()
    };
    let due = vec![Some(listed), None, Some(vec![])];
    assert_eq!(of("bump"), due, "a simple kind's stages");
    assert_eq!(of("plan"), due, "a statechart's states");
    let at_agent = "kinds.bump.stages[0].agents[0].context";
    let at_params = "kinds.plan.regions.main.states.first.params.context";
    for (list, fault) in [
        ("context = \"goals\"", ": must be a list"),
        ("context = [3]", "[0]: must be a name, or a table"),
        (
            "context = [\"goals\", \"\"]",
            "[1]: must be a name, or a table",
        ),
        ("context = [{ of = \"work\" }]", "[0]: must name the source"),
        ("context = [{ from = 3 }]", "[0]: must name the source"),
        (
            "context = [{ from = \"boom\", since = 2026-12-27 }]",
            "[0]: 2026-12-27 is a time",
        ),
    ] {
        for (declaration, at) in [
            (simple(list), at_agent),
            (chart(&format!(", {list}")), at_params),
        ] {
            match read(&declaration) {
                KindsRead::CouldNotRead { reason } => {
                    assert!(reason.contains(&format!("{at}{fault}")), "{list}: {reason}")
                }
                read => panic!("{list} read: {read:?}"),
            }
        }
    }
    // An agents table that is no stage's own says how agents run, and not
    // what a stage starts with.
    let everywhere = format!("[kinds.bump.agents]\n{LIST}\n\n{}", simple(""));
    match read(&everywhere) {
        KindsRead::CouldNotRead { reason } => assert!(
            reason.contains("kinds.bump.agents.context: a stage lists its context itself"),
            "{reason}"
        ),
        read => panic!("a list for every stage read: {read:?}"),
    }
}

/// Each stage of `kind`, a statechart's by its path, with its context.
fn contexts(kind: &Kind) -> Vec<(String, Option<Vec<ContextEntry>>)> {
    let charted = kind
        .statechart
        .iter()
        .flat_map(|chart| &chart.stages)
        .map(|(path, stage)| (path.clone(), stage.context.clone()));
    let simple = kind
        .stages
        .iter()
        .map(|stage| (stage.name.clone(), stage.context.clone()));
    simple.chain(charted).collect()
}

/// The kinds-profile spec's "The lists of flume's own kinds": the two newest of
/// each list what the family's decision gives the stage, in its one order,
/// and no earlier version lists any
/// (a-stage-that-plans-holds-the-context-and-a-stage-that-builds-from-a-plan-holds-the-plan).
#[test]
fn flumes_own_stages_list_their_context() {
    let name = |of: &str| ContextEntry::Name(of.into());
    let asks = |of: &str, kinds: &[&str]| {
        ContextEntry::Asks(BTreeMap::from([
            ("from".to_string(), "boom".into()),
            ("of".to_string(), of.into()),
            ("kinds".to_string(), serde_json::json!(kinds)),
        ]))
    };
    let repository = asks("repository", &["invariant", "decision", "assumption"]);
    let work = asks("work", &["invariant", "decision"]);
    let whole = vec![
        name("goals"),
        repository,
        name("intent"),
        name("brief"),
        work.clone(),
    ];
    let builds = vec![name("goals"), name("intent"), name("brief"), work];
    let due = |named: &str| match named {
        "change@14's main.propose"
        | "change@14's main.verify"
        | "change@15's main.propose"
        | "change@15's main.verify" => Some(whole.clone()),
        "change@14's main.apply" | "change@15's main.apply" => Some(vec![]),
        "chore@3's code" | "fix@3's code" | "chore@4's code" | "fix@4's code" => {
            Some(builds.clone())
        }
        _ => None,
    };
    let mut lists = 0;
    for kind in own_kinds() {
        for (stage, context) in contexts(&kind) {
            let named = format!("{}@{}'s {stage}", kind.name, kind.version);
            lists += usize::from(context.is_some());
            assert_eq!(context, due(&named), "{named}");
        }
    }
    assert_eq!(lists, 10, "the stages that list a context");
}

#[test]
fn a_launchs_declaration_reads_its_settings_file_on_disk() {
    // A launch's declaration's file is read beside it on disk, as its
    // prompts are.
    let scratch = Scratch::new("launch-own");
    let dir = scratch.path("launch");
    std::fs::create_dir_all(dir.join("prompts")).unwrap();
    std::fs::write(dir.join("prompts/bump-code.md"), "{{brief}}").unwrap();
    std::fs::write(dir.join("claude.toml"), "tui = \"fullscreen\"\n").unwrap();
    let file = dir.join("kinds.toml");
    std::fs::write(
        &file,
        "[kinds.bump.agents.programs.claude]\nfile = \"claude.toml\"\n\n[[kinds.bump.stages]]\nname = \"code\"\nprompt = \"prompts/bump-code.md\"\ndeliverables = [\"commits\"]\n",
    )
    .unwrap();
    let KindsRead::Read { kinds, .. } = Weir.read_declaration(&file.to_string_lossy()) else {
        panic!("the launch's declaration did not read");
    };
    let named = kinds[0].agents.every_stage.programs["claude"]
        .file
        .clone()
        .expect("the file");
    assert_eq!(named.read, dir.join("claude.toml").display().to_string());
    assert_eq!(named.keys["tui"], serde_json::json!("fullscreen"));
}

/// The words a declaration's `keep_open` is refused in
/// (a-kind-names-nothing-a-host-owns).
const KEEP_OPEN_REFUSED: &str =
    "how long an agent is kept open for an answer is the host's or the launch's to give";

#[test]
fn hibernate_through_weir_flumes_own_kinds_declare_none() {
    // No stage of any of flume's own kinds, at any version, hibernates.
    for kind in own_kinds() {
        for stage in &kind.stages {
            assert!(
                !stage.hibernates,
                "{}@{}'s {} hibernates",
                kind.name, kind.version, stage.name
            );
        }
    }
}

#[test]
fn a_packages_keep_open_refuses_its_read_naming_the_stages_field() {
    // A package whose kind's stage gives `keep_open` in its `agents` entry
    // cannot be read, naming the stage's field
    // (a-kind-names-nothing-a-host-owns). A package that cannot be read
    // refuses its launch, with nothing made, as the kind-source scenarios
    // prove over the fakes.
    let scratch = Scratch::new("packaged-keep-open");
    let kinds_dir = scratch.path("kinds/acme");
    write_package(
        &kinds_dir,
        "lint@1",
        &reviewing("lint", 1, "").replace("agents = [{}]", "agents = [{ keep_open = \"5m\" }]"),
        &[("prompts/code.md", "{{brief}}")],
    );
    let field = "kinds.lint.stages[0].agents[0].keep_open";
    let reason = package_refused(&kinds_dir, "lint", 1);
    assert!(
        reason.contains("acme/lint@1") && reason.contains(&format!("{field}: {KEEP_OPEN_REFUSED}")),
        "{reason}"
    );
}

/// The words a declaration's `drive_variables` is refused in
/// (an-agents-settings-give-it-its-places-drive).
const DRIVE_VARIABLES_REFUSED: &str =
    "the variables set to the place's drive are the host's to give";

/// The refusal of a launch of `kind` in a scratch repository declaring
/// `declaration`, with nothing made.
fn launch_refused(name: &str, declaration: &str, kind: &str) -> String {
    let repository = Repository::new(name);
    repository.write(DECLARATION, declaration);
    repository.write(".config/prompts/bump-code.md", "{{brief}}");
    let head = repository.commit("drive variables in a declaration");
    let world = World::new();
    base_at(&world, &repository.name(), &head);
    let mut given = launch(kind, "one", Some("x"));
    given.repository = repository.name();
    let reason =
        refused(&engine(&world, Arc::new(Weir)).launch(&given)).expect("the launch refused");
    assert_eq!(world.place.log.count("make"), 0, "places made");
    assert!(world.store.places().is_empty(), "held state was left");
    reason
}

/// The kinds-profile spec's "A repository's drive variables": a
/// repository's settings for a kind it does not declare, and for every
/// kind, that give `drive_variables` fail its read, naming the field and
/// that the host gives it, so a launch of a fix is refused whole.
#[test]
fn a_repositorys_drive_variables_refuse_the_launch_naming_the_field() {
    for (name, declaration, field) in [
        (
            "drive-variables-kind",
            "[kinds.fix.agents]\ndrive_variables = [\"TOOL_DRIVE\"]\n",
            "kinds.fix.agents.drive_variables",
        ),
        (
            "drive-variables-every-kind",
            "[agents]\ndrive_variables = [\"TOOL_DRIVE\"]\n",
            "agents.drive_variables",
        ),
    ] {
        let reason = launch_refused(name, declaration, "fix");
        assert!(
            reason.contains(&format!("{field}: {DRIVE_VARIABLES_REFUSED}")),
            "{name}: {reason}"
        );
    }
}

/// The kinds-profile spec's "A kind's drive variables": a kind's stage
/// whose `agents` entry gives `drive_variables`, in a package and in a
/// repository's declaration, fails its read naming the stage's field, and
/// a launch of that kind is refused whole; a kind's agents table for
/// every stage is refused the same way.
#[test]
fn a_kinds_drive_variables_refuse_the_launch_naming_the_field() {
    let scratch = Scratch::new("packaged-drive-variables");
    let kinds_dir = scratch.path("kinds/acme");
    write_package(
        &kinds_dir,
        "lint@1",
        &reviewing("lint", 1, "").replace(
            "agents = [{}]",
            "agents = [{ drive_variables = [\"TOOL_DRIVE\"] }]",
        ),
        &[("prompts/code.md", "{{brief}}")],
    );
    let field = "kinds.lint.stages[0].agents[0].drive_variables";
    let reason = package_refused(&kinds_dir, "lint", 1);
    assert!(
        reason.contains("acme/lint@1")
            && reason.contains(&format!("{field}: {DRIVE_VARIABLES_REFUSED}")),
        "{reason}"
    );
    for (name, declaration, field) in [
        (
            "drive-variables-stage",
            r#"[[kinds.bump.stages]]
name = "code"
prompt = "prompts/bump-code.md"
deliverables = ["commits"]
agents = [{ drive_variables = ["TOOL_DRIVE"] }]
"#,
            "kinds.bump.stages[0].agents[0].drive_variables",
        ),
        (
            "drive-variables-every-stage",
            r#"[kinds.bump.agents]
drive_variables = ["TOOL_DRIVE"]

[[kinds.bump.stages]]
name = "code"
prompt = "prompts/bump-code.md"
deliverables = ["commits"]
agents = [{}]
"#,
            "kinds.bump.agents.drive_variables",
        ),
    ] {
        let reason = launch_refused(name, declaration, "bump");
        assert!(
            reason.contains(&format!("{field}: {DRIVE_VARIABLES_REFUSED}")),
            "{name}: {reason}"
        );
    }
}

/// kinds-profile's "A package": a package whose kind holds a key that its
/// form lacks is refused, in each format, naming the package, its file, the
/// key and the closest one.
#[test]
fn a_package_with_a_key_its_kind_lacks_is_refused() {
    let scratch = Scratch::new("packaged-unknown-key");
    let kinds_dir = scratch.path("kinds/acme");
    write_package(
        &kinds_dir,
        "bump@1",
        &reviewing("bump", 1, "polcy = \"manual\"\n"),
        &[("prompts/code.md", "{{brief}}")],
    );
    write_package(
        &kinds_dir,
        "lint@1",
        &charting("lint", 1, "commits", "auto").replacen(
            "title = \"Chart\"",
            "title = \"Chart\"\nlables = \"x\"",
            1,
        ),
        &[("prompts/build.md", "{{brief}}")],
    );
    for (name, key) in [
        (
            "bump",
            "kinds.bump.stages[0].polcy: is no key of kinds.bump.stages[0]; the closest is policy",
        ),
        (
            "lint",
            "kinds.lint.lables: is no key of kinds.lint; the closest is label",
        ),
    ] {
        let file = kinds_dir.join(format!("{name}@1")).join("kind.toml");
        assert_eq!(
            package_refused(&kinds_dir, name, 1),
            format!("the package acme/{name}@1 at {}: {key}", file.display())
        );
    }
}

/// The kind `bump` with a misspelled key on its own table and one on its
/// stage's.
const MISSPELLED: &str = r#"[kinds.bump]
brnch = "bump"

[[kinds.bump.stages]]
name = "code"
prompt = "prompts/bump-code.md"
deliverables = ["commits"]
agents = [{}]
polcy = "manual"
"#;

/// How [`MISSPELLED`] is refused, after the file and its revision.
const MISSPELLED_REFUSED: &str = "could not be read: \
    kinds.bump.brnch: is no key of kinds.bump; the closest is branch; \
    kinds.bump.stages[0].polcy: is no key of kinds.bump.stages[0]; the closest is policy";

/// kinds-profile's "A launch of a kind with a misspelled key".
#[test]
fn a_misspelled_key_refuses_the_launch_and_makes_nothing() {
    let reason = launch_refused("misspelled-key", MISSPELLED, "bump");
    assert!(
        reason.contains(&format!(" declares in {DECLARATION} at "))
            && reason.contains(MISSPELLED_REFUSED),
        "{reason}"
    );
}

/// kinds-profile's "Status of a repository with a misspelled key": the
/// repository's kinds are refused in one entry, and flume's own stand beside
/// it as they did.
#[test]
fn status_names_a_misspelled_key_of_a_repositorys_kinds() {
    let repository = Repository::new("misspelled-status");
    repository.write(DECLARATION, MISSPELLED);
    repository.write(".config/prompts/bump-code.md", "{{brief}}");
    let head = repository.commit("a misspelled key");
    let world = World::new();
    base_at(&world, &repository.name(), &head);
    let status = engine(&world, Arc::new(Weir)).repository(&repository.name());
    let declared: Vec<_> = status
        .kinds
        .iter()
        .filter(|kind| kind.kind.starts_with("repo/"))
        .collect();
    let [declared] = declared[..] else {
        panic!("one entry for the repository's kinds: {declared:?}");
    };
    let refused = declared.refused.as_deref().expect("the kinds refused");
    assert!(
        refused.contains(&format!(" declares in {DECLARATION} at {head} "))
            && refused.contains(MISSPELLED_REFUSED),
        "{refused}"
    );
    assert!(
        status
            .kinds
            .iter()
            .any(|kind| kind.kind == "flume/fix@4" && kind.lands == Some(true)),
        "flume's own kinds: {:?}",
        status.kinds
    );
}

/// A repository that gives each agents table a key that flume does not know
/// and a tool that is not on the list.
const SLIPS: &str = r#"[agents]
modle = "opus"

[kinds.change.agents]
efort = "high"

[kinds.change.agents.stages.verify]
subagent = ["Explore"]

[kinds.bump.agents]
colour = "red"
doc = "Words for a person."

[[kinds.bump.stages]]
name = "code"
prompt = "prompts/bump-code.md"
deliverables = ["commits"]
agents = [{ tool = ["search"], tools = ["serch", "fetch", "mcp__docs__find"], note = "Words." }]
"#;

/// How each slip of [`SLIPS`] is refused.
const SLIPS_REFUSED: [&str; 6] = [
    "agents.modle: is no key of agents; the closest is model",
    "kinds.change.agents.efort: is no key of kinds.change.agents; the closest is effort",
    "kinds.change.agents.stages.verify.subagent: is no key of kinds.change.agents.stages.verify; the closest is subagents",
    "kinds.bump.agents.colour: is no key of kinds.bump.agents; take it out, or keep its words in a note",
    "kinds.bump.stages[0].agents[0].tool: is no key of kinds.bump.stages[0].agents[0]; the closest is tools",
    "kinds.bump.stages[0].agents[0].tools: `serch` is no tool on flume's list for Claude Code ",
];

/// Asserts that `reason` names each slip of [`SLIPS`], and neither `doc` nor
/// `note`.
fn names_each_slip(reason: &str) {
    for slip in SLIPS_REFUSED.iter().chain(&[
        "; the closest is `search`; the list has `shell`",
        "`mcp__docs__find` is a tool of the server `docs`, which the stage does not list",
    ]) {
        assert!(reason.contains(slip), "{slip}\nnot in: {reason}");
    }
    for held in ["agents.doc", "].note", "`fetch` is no"] {
        assert!(!reason.contains(held), "{held}\nin: {reason}");
    }
}

/// kinds-profile's "A misspelled key in each agents table" and
/// session-contents' "A misspelled tool": a launch is refused, naming the
/// file, each table, key and tool and the closest one, and makes nothing.
#[test]
fn a_slip_in_an_agents_table_refuses_the_launch_and_makes_nothing() {
    let reason = launch_refused("agents-slips", SLIPS, "bump");
    assert!(
        reason.contains(&format!(" declares in {DECLARATION} at ")),
        "{reason}"
    );
    names_each_slip(&reason);
}

/// kinds-profile's "A table in an agents table": it is no other tool's, so
/// it is refused as any other key is, also in a statechart's stage.
#[test]
fn a_table_that_an_agents_table_lacks_refuses_a_package() {
    let scratch = Scratch::new("agents-table");
    let kinds_dir = scratch.path("kinds/acme");
    write_package(
        &kinds_dir,
        "lint@1",
        &charting("lint", 1, "commits", "auto")
            .replace("agents = [{}]", "agents = [{ dashboard = { x = 1 } }]"),
        &[("prompts/build.md", "{{brief}}")],
    );
    let reason = package_refused(&kinds_dir, "lint", 1);
    let at = "kinds.lint.regions.stages.states.build.params.agents[0]";
    assert!(
        reason.contains(&format!(
            "kind.toml: {at}.dashboard: is no key of {at}; take it out"
        )),
        "{reason}"
    );
}

/// kinds-profile's "A key that the host gives": each is refused, with whose
/// it is to give.
#[test]
fn a_key_of_the_hosts_in_an_agents_table_says_whose_it_is() {
    for (name, key) in [
        ("session", "session = \"x\""),
        ("servers", "servers = \"account\""),
    ] {
        let reason = launch_refused(
            &format!("agents-{name}"),
            &format!("[kinds.fix.agents]\n{key}\n"),
            "fix",
        );
        assert!(
            reason.contains(&format!("kinds.fix.agents.{name}: "))
                && reason.contains("to give, and no declaration gives"),
            "{reason}"
        );
    }
}

/// command-line's "A working copy's kinds" and "Each fault at once": the
/// files are read as they stand, with no commit, and a package by its folder
/// or by the folder that holds it.
#[test]
fn a_working_copys_kinds_are_checked_as_they_stand() {
    use flume::profiles::kinds::weir::check;
    let scratch = Scratch::new("checked");
    let top = scratch.path("copy");
    std::fs::create_dir_all(top.join(".config/prompts")).expect("the folders");
    let reason = check(&top, &[]).expect_err("nothing to check");
    assert!(reason.contains(DECLARATION), "{reason}");

    let kinds_dir = top.join("kinds");
    write_package(
        &kinds_dir,
        "review@2",
        &reviewing("review", 2, ""),
        &[("prompts/code.md", "{{brief}}")],
    );
    let packages = [kinds_dir.clone(), kinds_dir.join("review@2")];
    for folder in &packages {
        let read = check(&top, std::slice::from_ref(folder));
        assert_eq!(read, Ok(vec!["repo/review@2".to_string()]));
    }

    std::fs::write(top.join(".config/prompts/bump-code.md"), "{{brief}}").expect("a prompt");
    std::fs::write(top.join(DECLARATION), SLIPS).expect("the declaration");
    write_package(
        &kinds_dir,
        "lint@1",
        &reviewing("lint", 1, "").replace("agents = [{}]", "agents = [{ modl = \"x\" }]"),
        &[("prompts/code.md", "{{brief}}")],
    );
    let reason = check(&top, &packages[..1]).expect_err("slips");
    names_each_slip(&reason);
    assert!(
        reason.contains(&top.join(DECLARATION).display().to_string())
            && reason.contains("kinds.lint.stages[0].agents[0].modl"),
        "{reason}"
    );
    let empty = top.join(".config");
    let reason = check(&top, std::slice::from_ref(&empty)).expect_err("no package");
    assert!(reason.contains("is no package and holds none"), "{reason}");
}

#[test]
fn an_elaboration_section_is_ignored() {
    let scratch = Scratch::new("elaboration");
    std::fs::create_dir_all(scratch.path("prompts")).expect("prompts");
    std::fs::write(scratch.path("prompts/round.md"), "{{brief}}\n\n{{needs}}").expect("prompt");
    std::fs::write(
        scratch.path("kinds.toml"),
        r#"[kinds.sounding]
version = 3
branch = "sounding"

[kinds.sounding.elaboration]
rounds = 2
asks = ["a person", "a model"]

[[kinds.sounding.stages]]
name = "round"
prompt = "prompts/round.md"
deliverables = ["report:{{state}}/conclusion.md"]
agents = [{ program = "agent", effort = "high" }]
makes = ["preview"]
"#,
    )
    .expect("the declaration");
    let read = Weir.read_declaration(&scratch.path("kinds.toml").to_string_lossy());
    let KindsRead::Read { kinds, .. } = read else {
        panic!("an elaboration kind read as {read:?}");
    };
    assert_eq!(kinds.len(), 1);
    let kind = &kinds[0];
    assert_eq!((kind.name.as_str(), kind.version), ("sounding", 3));
    assert!(!kind.lands);
    assert_eq!(
        kind.stages[0].deliverables,
        vec![Deliverable::Report {
            path: "{{state}}/conclusion.md".into()
        }]
    );
    assert_eq!(kind.stages[0].agents[0].program.as_deref(), Some("agent"));
    assert_eq!(
        kind.stages[0].agents[0]
            .effort
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("high"),
        "the stage's effort, read as written (197)"
    );
    assert_eq!(kind.stages[0].prompt, "{{brief}}\n\n{{needs}}");
}

/// The kinds-profile spec's "Origin moved after the copy's last fetch":
/// the binding is read at the copy's `origin/main`, with no call to the
/// remote, reachable or not
/// (sluice-host-alone-fetches-and-only-when-an-act-asks).
#[test]
fn the_binding_is_read_at_origin_as_the_copy_holds_it() {
    let origin = Repository::new("origin");
    origin.write(DECLARATION, "[profiles]\nplace = \"git-worktree\"\n");
    origin.commit("a binding");
    let remote = origin.bare_remote();
    let clone = Repository::clone_of(&remote, Scratch::new("clone"));
    origin.write(
        DECLARATION,
        "[profiles]\nplace = \"git-worktree\"\nmerge_queue = \"sluice\"\n",
    );
    origin.commit("the merge queue bound");
    origin.git(&["push", "--quiet", &remote.to_string_lossy(), "main"]);
    let fetched = clone.git(&["rev-parse", "origin/main"]);
    let copy = BindingRead::Read {
        binding: Binding {
            place: Some("git-worktree".into()),
            ..Binding::default()
        },
    };
    assert_eq!(
        Weir.read_binding(&clone.name()),
        copy,
        "the binding at the copy's origin/main, which origin moved past"
    );
    clone.git(&["remote", "set-url", "origin", "/nowhere/remote.git"]);
    assert_eq!(
        Weir.read_binding(&clone.name()),
        copy,
        "the same with origin out of reach"
    );
    assert_eq!(
        clone.git(&["rev-parse", "origin/main"]),
        fetched,
        "the tracking ref moved"
    );
}

#[test]
fn the_binding_held_is_read_at_origin_as_last_fetched_and_fetches_nothing() {
    let origin = Repository::new("held-origin");
    origin.write(DECLARATION, "[profiles]\nplace = \"git-worktree\"\n");
    origin.commit("a binding");
    let remote = origin.bare_remote();
    let clone = Repository::clone_of(&remote, Scratch::new("held-clone"));
    let fetched = clone.git(&["rev-parse", "origin/main"]).trim().to_string();
    origin.write(
        DECLARATION,
        "[profiles]\nplace = \"git-worktree\"\nmerge_queue = \"sluice\"\n",
    );
    origin.commit("the merge queue bound");
    origin.git(&["push", "--quiet", &remote.to_string_lossy(), "main"]);
    clone.git(&["remote", "set-url", "origin", "/nowhere/remote.git"]);
    assert_eq!(
        Weir.read_binding_held(&clone.name()),
        BindingHeld::Read {
            branch: "main".into(),
            revision: Revision::new(fetched.clone()),
            from: HeldFrom::Origin,
            declaration: Some(DECLARATION.into()),
            binding: Binding {
                place: Some("git-worktree".into()),
                ..Binding::default()
            },
        },
        "origin's main as the clone last fetched it, with no fetch, which would fail"
    );
    assert_eq!(
        clone.git(&["rev-parse", "origin/main"]).trim(),
        fetched,
        "the tracking ref is not moved"
    );
}

/// seam-contracts' "A binding read at a branch the copy names": a clone
/// whose copy names no default branch of origin reads its binding at
/// none, and at `main` reads origin's `main` as the copy holds it, with
/// origin out of reach and no tracking ref moved
/// (flumes-reads-start-no-git-process).
#[test]
fn the_binding_is_read_at_a_branch_the_copy_names() {
    let origin = Repository::new("named-origin");
    origin.write(DECLARATION, "[profiles]\nplace = \"git-worktree\"\n");
    origin.commit("a binding");
    let remote = origin.bare_remote();
    let clone = Repository::clone_of(&remote, Scratch::new("named-clone"));
    clone.git(&["remote", "set-head", "origin", "--delete"]);
    clone.git(&["remote", "set-url", "origin", "/nowhere/remote.git"]);
    let fetched = clone.git(&["rev-parse", "origin/main"]);
    match Weir.read_binding(&clone.name()) {
        BindingRead::CouldNotRead { reason } => assert!(
            reason.contains("names no default branch"),
            "the binding at the default branch the copy lacks: {reason}"
        ),
        read => panic!("a copy with no origin/HEAD read its binding as {read:?}"),
    }
    assert_eq!(
        Weir.read_binding_on(&clone.name(), "main"),
        BindingRead::Read {
            binding: Binding {
                place: Some("git-worktree".into()),
                ..Binding::default()
            },
        },
        "the binding at origin's main as the copy holds it"
    );
    assert_eq!(
        clone.git(&["rev-parse", "origin/main"]),
        fetched,
        "the tracking ref moved"
    );
}

#[test]
fn the_binding_held_with_no_origin_is_the_own_branch_and_may_have_no_declaration() {
    let repository = Repository::new("held-local");
    repository.write("README", "x\n");
    let head = repository.commit("no declaration");
    assert_eq!(
        Weir.read_binding_held(&repository.name()),
        BindingHeld::Read {
            branch: "main".into(),
            revision: Revision::new(head),
            from: HeldFrom::Local,
            declaration: None,
            binding: Binding::default(),
        }
    );
    repository.write(DECLARATION, "[profiles]\nmerge_queue = 3\n");
    repository.commit("a binding flume cannot read");
    match Weir.read_binding_held(&repository.name()) {
        BindingHeld::CouldNotRead { reason } => {
            assert!(
                reason.contains(DECLARATION) && reason.contains("profiles.merge_queue"),
                "{reason}"
            )
        }
        other => panic!("an unreadable binding read as {other:?}"),
    }
}

#[test]
fn the_binding_is_read_beside_a_bare_repository() {
    let origin = Repository::new("bare-layout");
    origin.write(DECLARATION, "[profiles]\nchange = \"openspec\"\n");
    origin.commit("a binding");
    let holder = origin.scratch.path("project");
    std::fs::create_dir_all(&holder).expect("the project's directory");
    git(
        &origin.scratch.root,
        &[
            "clone",
            "--quiet",
            "--bare",
            &origin.name(),
            &holder.join("project.git").to_string_lossy(),
        ],
    );
    git(&holder.join("project.git"), &["remote", "remove", "origin"]);
    assert_eq!(
        Weir.read_binding(&holder.to_string_lossy()),
        BindingRead::Read {
            binding: Binding {
                change: Some("openspec".into()),
                ..Binding::default()
            }
        }
    );
}

/// The kinds-profile spec's "A bare repository's HEAD on a branch never
/// made": with no `origin/HEAD` in the copy, the binding could not be
/// read, naming it, and no call is made to the remote; once a fetch set
/// it, the binding at the remote's default branch, though the bare
/// repository's own `HEAD` names a branch never made; with no remote, that
/// `HEAD` names no default branch, and the binding is not read as empty
/// (a-repositorys-kinds-are-read-at-its-bases-revision-and-its-binding-at-its-default-branch).
#[test]
fn the_binding_is_read_at_the_remotes_default_branch_beside_a_bare_repository() {
    let origin = Repository::new("remote-default");
    origin.write(DECLARATION, "[profiles]\nmerge_queue = \"sluice\"\n");
    origin.commit("the merge queue bound");
    let remote = origin.bare_remote();
    let container = Container::of(&remote, Scratch::new("container"));
    match Weir.read_binding(&container.name()) {
        BindingRead::CouldNotRead { reason } => {
            assert!(reason.contains("origin/HEAD"), "{reason}")
        }
        other => panic!("a binding read with no origin/HEAD in the copy: {other:?}"),
    }
    assert_eq!(container.origin_head(), "", "origin/HEAD set");
    container.git(&[
        "symbolic-ref",
        "refs/remotes/origin/HEAD",
        "refs/remotes/origin/main",
    ]);
    assert_eq!(
        Weir.read_binding(&container.name()),
        BindingRead::Read {
            binding: Binding {
                merge_queue: Some("sluice".into()),
                ..Binding::default()
            }
        },
        "the binding at origin's main"
    );
    container.git(&["remote", "remove", "origin"]);
    match Weir.read_binding(&container.name()) {
        BindingRead::CouldNotRead { reason } => {
            assert!(reason.contains("master"), "{reason}")
        }
        other => panic!("a binding read where HEAD names no commit: {other:?}"),
    }
}

/// The kinds-profile spec's "A source named" and "A source of another form":
/// the sources are the default branch's, a repository's kinds and binding read
/// as they do without them, and a value or a key of another form could not be
/// read, naming it.
#[test]
fn a_repositorys_sources_of_context_are_read() {
    let none = ContextRead::Read {
        sources: BTreeMap::new(),
    };
    let bare = Repository::new("context-undeclared");
    bare.write("README.md", "no declaration\n");
    bare.commit("no declaration");
    assert_eq!(Weir.read_context(&bare.name()), none, "no file");

    let declared = |sources: &str| {
        format!("[profiles]\nplace = \"git-worktree\"\n\n[agents]\nmodel = \"one\"\n{sources}")
    };
    let repository = Repository::new("sources");
    repository.write(DECLARATION, &declared(""));
    let before = Revision::new(repository.commit("no table"));
    let name = repository.name();
    let kinds = Weir.read_kinds(&name, &before);
    assert!(matches!(kinds, KindsRead::Read { .. }), "{kinds:?}");
    let bound = || match Weir.read_binding(&name) {
        BindingRead::Read { binding } => binding,
        other => panic!("the binding read as {other:?}"),
    };
    let binding = bound();
    assert_eq!(Weir.read_context(&name), none, "no [context]");

    let named = |source: &str| declared(&format!("\n[context.boom]\n{source}\n"));
    repository.write(
        DECLARATION,
        &named("run = [\"boom\", \"rules\"]\nplugin = \"boom\""),
    );
    let at = Revision::new(repository.commit("a source"));
    repository.git(&["checkout", "--quiet", "-b", "other"]);
    repository.write(DECLARATION, &named("run = [\"another\"]"));
    repository.commit("another command on a branch");
    // With no remote, the default branch is the one checked out.
    repository.git(&["checkout", "--quiet", "main"]);
    assert_eq!(
        Weir.read_context(&name),
        boom_rules(),
        "the default branch's"
    );
    assert_eq!(Weir.read_kinds(&name, &at), kinds, "the kinds beside it");
    assert_eq!(bound(), binding, "the binding beside it");

    for (declaration, field) in [
        (named("run = \"boom rules\""), "context.boom.run"),
        (named("run = [\"./rules.sh\"]"), "context.boom.run"),
        (named("command = [\"boom\"]"), "context.boom.command"),
        (named("plugin = \"boom\""), "context.boom"),
        (
            format!("context = \"boom rules\"\n\n{}", declared("")),
            "context",
        ),
    ] {
        repository.write(DECLARATION, &declaration);
        repository.commit("another form");
        match Weir.read_context(&name) {
            ContextRead::CouldNotRead { reason } => assert!(
                reason.contains(DECLARATION) && reason.contains(&format!(": {field}: ")),
                "{field}: {reason}"
            ),
            read => panic!("{declaration} read as {read:?}"),
        }
    }
}

/// The one source `boom`, a command of Boom's, with Boom's plugin.
fn boom_rules() -> ContextRead {
    let boom = ContextSource {
        gives: ContextGives::Command {
            run: vec!["boom".into(), "rules".into()],
        },
        plugin: Some("boom".into()),
        set_in: Some(".config/flume.toml".into()),
    };
    ContextRead::Read {
        sources: BTreeMap::from([("boom".into(), boom)]),
    }
}

#[test]
fn this_repository_names_the_source_of_its_rules() {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(DECLARATION);
    let repository = Repository::new("own-sources");
    repository.write(
        DECLARATION,
        &std::fs::read_to_string(own).expect("this repository's declaration"),
    );
    repository.commit("this repository's declaration");
    assert_eq!(Weir.read_context(&repository.name()), boom_rules());
}

/// The kinds-profile spec's "A repository that binds boom", "A repository
/// that binds no claims profile" and "A claims profile that is no name":
/// the binding takes `claims` from the `[profiles]` table as it takes
/// `merge_queue`, a table that names none leaves it unbound, and a value
/// that is no profile's name is refused naming `profiles.claims`
/// (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
#[test]
fn the_binding_names_a_claims_profile() {
    let read = |name: &str, table: &str| {
        let repository = Repository::new(name);
        repository.write(DECLARATION, table);
        repository.commit("a binding");
        Weir.read_binding(&repository.name())
    };
    assert_eq!(
        read("claims-boom", "[profiles]\nclaims = \"boom\"\n"),
        BindingRead::Read {
            binding: Binding {
                claims: Some("boom".into()),
                ..Binding::default()
            }
        },
        "the binding names the claims profile boom"
    );
    assert_eq!(
        read(
            "claims-none",
            "[profiles]\nplace = \"git-worktree\"\nmerge_queue = \"sluice\"\n"
        ),
        BindingRead::Read {
            binding: Binding {
                place: Some("git-worktree".into()),
                change: None,
                merge_queue: Some("sluice".into()),
                claims: None,
            }
        },
        "the binding names no claims profile"
    );
    match read("claims-number", "[profiles]\nclaims = 3\n") {
        BindingRead::CouldNotRead { reason } => assert!(
            reason.contains("profiles.claims"),
            "the refusal names not profiles.claims: {reason}"
        ),
        other => panic!("a claims profile that is no name read as {other:?}"),
    }
}

/// A kind's name, version, branch prefix, whether it starts unready and
/// lands, and its stages with their deliverables and whether each
/// repeats.
type Summary = (
    String,
    u32,
    String,
    bool,
    bool,
    Vec<(String, Vec<Deliverable>, bool)>,
);

#[test]
fn flumes_own_kinds_are_built_in() {
    // change@1 to change@15, chore@1 to chore@4, and fix@1 to fix@4, all
    // landing (flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands);
    // change@1 to change@5 each construct, code and verify, change@2's code
    // stage repeating per task group and change@1's, change@3's, change@4's
    // and change@5's not, and each simple version's last stage's `on_fail`
    // `code`; change@6 to change@15 the statechart kinds of propose, apply
    // and verify, with no simple stage
    // (each-next-version-of-a-family-kind-is-a-statechart-kind). Every
    // stage of change@4 to change@15, chore@2 to chore@4 and fix@2 to fix@4
    // gives one agent `full` and nothing else, but change@13's to
    // change@15's its window too
    // (each-stage-of-a-kind-declares-its-agents-window), and change@14's,
    // change@15's, and chore's and fix's from version 3 the skills and the tools that it names, and every earlier
    // version's one agent no setting
    // (flumes-own-kinds-give-their-agents-full-and-one-way-to-ask).
    let own = own_kinds();
    let summary: Vec<Summary> = own
        .iter()
        .map(|kind| {
            (
                kind.name.clone(),
                kind.version,
                kind.branch_prefix.clone(),
                kind.starts_unready,
                kind.lands,
                kind.stages
                    .iter()
                    .map(|stage| {
                        (
                            stage.name.clone(),
                            stage.deliverables.clone(),
                            stage.repeats,
                        )
                    })
                    .collect(),
            )
        })
        .collect();
    let one_stage = |name: &str, version: u32| -> Summary {
        (
            name.into(),
            version,
            name.into(),
            true,
            true,
            vec![("code".to_string(), vec![Deliverable::Commits], false)],
        )
    };
    let change = |version: u32, repeats: bool| -> Summary {
        (
            "change".into(),
            version,
            "change".into(),
            false,
            true,
            vec![
                ("construct".into(), vec![Deliverable::ChangeWritten], false),
                ("code".into(), vec![Deliverable::TasksTicked], repeats),
                ("verify".into(), vec![Deliverable::ChangeArchived], false),
            ],
        )
    };
    assert_eq!(
        summary,
        vec![
            change(1, false),
            change(2, true),
            change(3, false),
            change(4, false),
            change(5, false),
            ("change".into(), 6, "change".into(), false, true, vec![]),
            ("change".into(), 7, "change".into(), false, true, vec![]),
            ("change".into(), 8, "change".into(), false, true, vec![]),
            ("change".into(), 9, "change".into(), false, true, vec![]),
            ("change".into(), 10, "change".into(), false, true, vec![]),
            ("change".into(), 11, "change".into(), false, true, vec![]),
            ("change".into(), 12, "change".into(), false, true, vec![]),
            ("change".into(), 13, "change".into(), false, true, vec![]),
            ("change".into(), 14, "change".into(), false, true, vec![]),
            ("change".into(), 15, "change".into(), false, true, vec![]),
            one_stage("chore", 1),
            one_stage("chore", 2),
            one_stage("chore", 3),
            one_stage("chore", 4),
            one_stage("fix", 1),
            one_stage("fix", 2),
            one_stage("fix", 3),
            one_stage("fix", 4),
        ]
    );
    let full = Settings {
        mode: Some(ModeSetting::Flume(Mode::Full)),
        ..Settings::default()
    };
    let charts: Vec<String> = own
        .iter()
        .filter(|kind| kind.is_statechart())
        .map(|kind| format!("{}@{}", kind.name, kind.version))
        .collect();
    assert_eq!(
        charts,
        [
            "change@6",
            "change@7",
            "change@8",
            "change@9",
            "change@10",
            "change@11",
            "change@12",
            "change@13",
            "change@14",
            "change@15"
        ],
        "the statechart kinds of flume's own"
    );
    for kind in own.iter().filter(|kind| kind.is_statechart()) {
        let at = format!("{}@{}", kind.name, kind.version);
        let chart = kind.statechart.as_ref().expect("its statechart");
        assert_eq!(
            chart.stages.keys().collect::<Vec<_>>(),
            vec!["main.apply", "main.propose", "main.verify"],
            "{at}'s stages"
        );
        for (path, stage) in &chart.stages {
            assert!(
                stage
                    .prompt
                    .as_deref()
                    .is_some_and(|prompt| prompt.contains("{{needs}}")),
                "{at}'s {path}"
            );
            let given = match kind.version {
                14 | 15 => naming(windowed(&full, path), skills_of(path)),
                13 => windowed(&full, path),
                _ => full.clone(),
            };
            assert_eq!(
                stage.agents,
                ChartAgents::Entries(vec![given]),
                "{at}'s {path}'s agents"
            );
        }
    }
    for kind in own.iter().filter(|kind| !kind.is_statechart()) {
        let last = kind.stages.last().expect("a stage");
        assert_eq!(last.send_back_to.as_deref(), Some("code"), "{}", kind.name);
        let newest = matches!(
            (kind.name.as_str(), kind.version),
            ("change", 4 | 5) | ("chore" | "fix", 2..=4)
        );
        for stage in &kind.stages {
            let at = format!("{}@{}'s {}", kind.name, kind.version, stage.name);
            assert!(stage.prompt.contains("{{needs}}"), "{at}");
            let expected = match (kind.name.as_str(), kind.version) {
                ("chore" | "fix", 3 | 4) => naming(full.clone(), skills_of("code")),
                _ if newest => full.clone(),
                _ => Settings::default(),
            };
            assert_eq!(stage.agents, vec![expected], "{at}'s agents");
        }
    }
}

/// `settings` with the auto-compact window change@13 to change@15 give the stage at
/// `path`: 600000 for propose and verify, which compare, and 400000 for
/// apply, which builds (each-stage-of-a-kind-declares-its-agents-window).
fn windowed(settings: &Settings, path: &str) -> Settings {
    let window = match path {
        "main.propose" | "main.verify" => 600_000,
        "main.apply" => 400_000,
        other => panic!("change@13 has no stage {other}"),
    };
    let mut settings = settings.clone();
    settings.programs.insert(
        "claude".into(),
        ProgramSettings {
            file: None,
            settings: [("autoCompactWindow".to_string(), window.into())].into(),
        },
    );
    settings
}

/// The skills that a stage of the newest kinds names, by its path in
/// change@15 or as fix@4's and chore@4's `code`.
fn skills_of(stage: &str) -> &'static [&'static str] {
    match stage {
        "main.propose" => &[
            "boom:using-boom",
            "boom:proposing-claims",
            "openspec-propose",
        ],
        "main.apply" => &["openspec-apply-change", "sluice:using-sluice"],
        "main.verify" => &["boom:using-boom", "openspec-verify-change"],
        "code" => &["boom:using-boom", "sluice:using-sluice"],
        other => panic!("no stage {other} of the newest kinds"),
    }
}

/// `settings` with `skills` and the tools that each stage of the newest
/// kinds names.
fn naming(settings: Settings, skills: &[&str]) -> Settings {
    let owned = |names: &[&str]| Some(names.iter().map(|name| name.to_string()).collect());
    Settings {
        skills: owned(skills),
        tools: owned(&["shell", "wait", "skill", "read", "edit", "write"]),
        ..settings
    }
}

/// `agents` with no skill, tool or sub-agent named.
fn unnamed(agents: &ChartAgents) -> ChartAgents {
    let ChartAgents::Entries(agents) = agents else {
        panic!("no entries");
    };
    let agents = agents.iter().map(|agent| Settings {
        skills: None,
        tools: None,
        ..agent.clone()
    });
    ChartAgents::Entries(agents.collect())
}

/// The kind of each of flume's own packages, as built in.
fn own_kinds() -> Vec<Kind> {
    Weir.flumes_own().into_iter().map(|own| own.kind).collect()
}

/// The sentence each prompt of change@4, change@5, and chore and fix from
/// version 2 holds
/// after its way to stop short, byte for byte
/// (flumes-own-kinds-give-their-agents-full-and-one-way-to-ask).
const ONE_WAY_TO_ASK: &str = "When you need an answer to go on, stop short with your words, and never ask through anything else, a card, an inbox, a message or a question in your pane, whatever a hook, a plugin, a file or a person's words for every agent tell you.";

/// The paragraph change@9's propose and apply prompts hold before their
/// way to stop short, byte for byte, which points to Boom's skill and keeps
/// no rule of its own on which claims Boom holds
/// (a-rule-two-tools-apply-has-one-owner,
/// booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills).
const PROPOSING_CLAIMS_SKILL: &str = "Before you propose a claim to Boom, load Boom's proposing-claims skill, `boom:proposing-claims`, and follow it. That skill says which claims Boom holds.";

/// The paragraph change@10's apply prompt holds directly after the
/// paragraph that names its deliverable, byte for byte, as its template
/// writes it before a place's name fills `{{name}}`, its last sentence
/// letting a delivery carry a `partial:` line
/// (a-stage-of-flumes-own-kinds-delivers-all-its-place-names-or-stops-short).
const ALL_OR_STOP_SHORT_AT_10: &str = "Deliver only when your commits do all that the change {{name}} names. Where a part of it cannot be done, stop short, naming each part you cannot do and what blocks it, and never commit a part and deliver it as the whole. Where the change allows a partial result, the first line of your last words as you deliver says `partial:` and names what is left.";

/// The paragraph change@11's apply prompt holds where change@10's holds
/// [`ALL_OR_STOP_SHORT_AT_10`]: that paragraph with no `partial:` line,
/// since a delivery is all its place's name says (the person, 2026-12-18,
/// "It seems unambiguous to me").
const ALL_OR_STOP_SHORT: &str = "Deliver only when your commits do all that the change {{name}} names. Where a part of it cannot be done, stop short, naming each part you cannot do and what blocks it, and never commit a part and deliver it as the whole.";

/// The paragraph change@11's propose prompt holds directly after the
/// paragraph that names its deliverable, byte for byte, as its template
/// writes it before a place's name fills `{{name}}`.
const COVER_ALL_OR_STOP_SHORT: &str = "Write a change whose tasks cover all that the change {{name}} names, as the brief spells it out. Where a part of it cannot be covered, stop short, naming each part you cannot cover and what blocks it, and never write a change that covers a part and deliver it as the whole.";

/// The paragraph change@12's verify prompt holds directly after the
/// paragraph that runs `{{checks}}`, byte for byte: a stage's report is
/// written where no gate reads it
/// (a-steps-report-is-written-where-no-gate-reads).
const WRITE_NOTHING_WHILE_THE_CHECKS_RUN: &str = "While the checks run, write nothing inside this place, your report among it: the merge queue records their run only where the place holds exactly the head that the run read. Wait for the run to end before you write the report.";

/// The paragraph fix@3's and chore@3's code prompt holds before its way to
/// stop short, byte for byte: its agent runs nothing that the merge queue
/// runs on the place's submission.
const LEAVE_TO_THE_QUEUE: &str = "Leave to the merge queue what the merge queue checks. Format what you changed. Where your change has tests, run the tests of what you touched alone, the smallest first. Run nothing that the merge queue runs on your submission anyway, no lint, no types, no archive and no whole gate: the repository's `.config/sluice.toml` names those checks under `required`. What the merge queue does not run, such as a repository's tests, run once for what you touched. A change of text alone runs its formatter and nothing else. Then commit and end: where the merge queue finds something, its words come back to you here. This paragraph stands over what the repository's own files for agents say of a whole gate.";

/// The paragraph each of change@14's prompts holds directly before the
/// paragraph that gives its way to stop short, byte for byte: a stage hands
/// on what it wrote, never what its agent remembers.
const HANDS_ON: &str = "A stage hands on what it wrote, never what its agent remembers: the next agent starts fresh and reads the branch, not your session. Before you are quiet, see that what it needs is written there, and that `git status` shows nothing of yours left uncommitted.";

/// The paragraph each prompt of flume's own newest kinds holds directly after
/// the launch's brief where its stage plans or builds, byte for byte. It names
/// no tool: what to read comes with the brief.
const READ_THE_BRIEF: &str = "Before you write, read what the brief tells you to read, and say in a few lines what your work is for and what binds it.";

/// What fix@3's and chore@3's code says of the texts that its agent starts
/// with, as a paragraph of its own, byte for byte. No prompt of the newest
/// kinds places one of them
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
const BUILDS_WITH: &str = "You start with the texts that this work was given, in this order: the goals, the intent, the brief of this work, and each rule that the brief names. A text that nobody gave is not there.";

/// What change@14's propose and verify say of the texts that their agents
/// start with, as a paragraph of its own, byte for byte.
const JUDGES_WITH: &str = "You start with the texts that this work was given, in this order: the goals, the rules of the repository, the intent, the brief of this work, and each rule that the brief names. A text that nobody gave is not there.";

/// What change@14's propose and verify say directly after [`JUDGES_WITH`], byte
/// for byte, since a harness gives a subagent no standing prompt
/// (a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository).
const SUBAGENTS_HOLD_NO_RULE: &str = "A subagent that you start holds no rule. Hold its work against the rules yourself, or name to it each rule that it must apply.";

/// The four lines that each prompt of flume's own newest kinds holds, each on
/// a line of its own, byte for byte: directly after [`READ_THE_BRIEF`] and the
/// line on searching the rules, and in change@14's apply and verify after the
/// first paragraph
/// (an-agent-ends-only-the-processes-it-started,
/// an-agent-in-a-place-calls-no-git-remote-where-sluice-runs).
const STANDING_LINES: [&str; 4] = [
    "End a process only by the ID that your shell gave you, never by its name.",
    TAKE_THE_BASE_IN,
    "Ask no git remote for anything, since the place shares its clone with every other: where sluice runs, `sluice refresh` brings the newest state.",
    "A shell command whose text names a command that lands work is refused, in a heredoc too: write such text to a file with the file tool.",
];

/// The line that each prompt of flume's own newest kinds holds directly after
/// [`STANDING_LINES`], byte for byte, and the one thing that sets it apart from
/// the version before.
const ABOUT_A_PERSON: &str = "Write about a person only what they, a member or the repository says. That holds for a pronoun too: where nobody gave one, use the person's name, or `they`. A name doesn't tell you a pronoun.";

/// The newest version of each of flume's own kinds, whose bare name runs it.
const NEWEST: [&str; 3] = ["change@15", "chore@4", "fix@4"];

/// The version before each of [`NEWEST`], which says the same but for
/// [`ABOUT_A_PERSON`].
const BEFORE_THE_NEWEST: [&str; 3] = ["change@14", "chore@3", "fix@3"];

/// The one line of flume's own prompts that speaks of a merge with no
/// conflict's words.
const TAKE_THE_BASE_IN: &str = "Take the base in with a merge, and never rebase.";

/// The line that change@14's propose alone holds on a spec's changed
/// requirement.
const CHANGED_REQUIREMENT: &str = "A changed requirement of a spec keeps every scenario that it had, and stays under 500 characters.";

/// The line by which change@14's propose alone has its agent name the rules
/// (a-plan-and-a-brief-name-each-rule-that-their-work-must-keep).
const NAME_THE_RULES: &str = "Name in the proposal and the design each rule that the work must keep, as `<name>@<version>`, with what the work does to keep it.";

/// The line by which fix@3's and chore@3's code has its agent search the
/// rules where its brief names none. It names no tool.
const SEARCH_THE_RULES: &str = "Where the brief names no rule, search the repository's rules for the subject of your work before you write, and say that you did and what you found.";

/// What change@14's verify says of the launch's brief, as a paragraph of
/// its own, byte for byte.
const THE_BRIEF_OF_THE_WORK: &str = "The change was written from the brief that you start with. It says what the work is for, and asks you to build none of it.";

/// What change@14's verify says of the artifacts that the brief names, as a
/// paragraph of its own, byte for byte
/// (an-agents-start-links-each-file-that-its-rules-came-from).
const OPEN_THE_ARTIFACTS: &str = "Open each artifact that the brief names as showing what the work builds, whatever its kind, with the command that the brief gives for it, and hold what was built against what the artifact shows. Name each difference in the report, with the rule that asks for it: a rule goes before an artifact, and a difference that no rule asks for is found work. Name in the report each artifact that did not open.";

/// What change@14's apply says of its tasks, as a paragraph of its own, byte
/// for byte
/// (a-stage-that-plans-holds-the-context-and-a-stage-that-builds-from-a-plan-holds-the-plan).
const THE_TASKS_SAY_ALL: &str = "The tasks say all that you do. Where a task leaves something open, stop short having found work, and name what is missing: the propose stage mends the change. Never search for a rule or guess.";

/// What change@14's propose says the change must hold, as a paragraph of its
/// own, byte for byte.
const THE_CHANGE_HOLDS_ALL: &str = "The agent that builds sees this change and nothing else. Put into its specs, design and tasks all that binds the work: what each rule demands, in the task that must keep it. A task that follows a mockup or another artifact names it, with the command that opens it. Each task says how one sees that it is done.";

/// What change@14's verify holds the change against, as a paragraph of its
/// own, byte for byte.
const HOLD_AGAINST_THE_RULES: &str = "Then hold the change against the rules that you start with and the artifacts that they came from, and name each demand that no task carried.";

/// What change@14's verify does with a demand that no task carried, as a
/// paragraph of its own, byte for byte.
const A_DEMAND_NO_TASK_CARRIED: &str = "A demand that no task carried is found work too: archive nothing, and give it first in your words, as a demand that no task carried. The apply stage hands it on as it stands, and the propose stage mends the change.";

/// What change@14's apply does with such a demand among its words, as a
/// paragraph of its own, byte for byte.
const HAND_THE_DEMAND_ON: &str = "Where the words name a demand that no task carried, build nothing and commit nothing: stop short having found work with those words as they stand, and the propose stage mends the change.";

/// The paragraph of [`STANDING_LINES`], with the blank line after it.
fn standing() -> String {
    format!("{}\n\n", STANDING_LINES.join("\n"))
}

/// What change@14's propose adds to what it says of a task's check, byte
/// for byte, so a test that the change breaks is run by its coder where the
/// merge queue would run none.
const NAME_THE_TESTS: &str =
    " Where the merge queue runs no tests, name in the tasks the tests of what the change touches.";

/// What change@14's prompts say of commits, byte for byte, by the stage's
/// path: change@13's words, then change@14's in their place
/// (flumes-kinds-make-one-commit-for-each-task-with-its-tick).
const COMMITS_WORDS: [(&str, &[(&str, &str)]); 3] = [
    (
        "main.propose",
        &[(
            "Commit the change on {{branch}} only once the strict check and the archive check both pass.",
            "Commit the change on {{branch}} only once the strict check and the archive check both pass, in one commit that holds its proposal, specs, design and tasks. Where you are started again with the change already committed, what you mend is one commit more. Each commit's message is a Conventional Commit that says what the commit does.",
        )],
    ),
    (
        "main.apply",
        &[
            (
                "Commit as you go on {{branch}}.",
                "Once a task is ticked, commit it on {{branch}} in one commit that holds its code, its test and its tick, before you begin the next. Never commit a tick, a report or a document alone, unless it is all that the task made. Never squash or amend a commit, and never rebase. Each commit's message is a Conventional Commit that says what the commit does.",
            ),
            (
                "Commit what you wrote only once each check passes.",
                "Commit what you wrote with the task it serves, and only once each check passes.",
            ),
            (
                "ticked once that check passes.",
                "ticked once that check passes, and commit the fix, its test and that task in one commit.",
            ),
        ],
    ),
    (
        "main.verify",
        &[
            (
                "the checks' outcome and OpenSpec's among it, and commit it on {{branch}}.",
                "the checks' outcome and OpenSpec's among it, and leave it uncommitted until you know which of the two commits below holds it.",
            ),
            (
                "commit the archive on {{branch}}, the report and every spec it wrote with it.",
                "make one commit on {{branch}} that holds the archive, the report and every spec the archive wrote. Its message is a Conventional Commit that says what the commit does.",
            ),
            (
                "archive nothing, leaving {{branch}} as your report's commit left it: stop short",
                "archive nothing, and commit the report alone on {{branch}}, its message a Conventional Commit that says what the commit does: stop short",
            ),
        ],
    ),
];

/// change@1's code prompt as flume held it before change@2.
const CHANGE_1_CODE: &str = "You are the code stage of the change {{name}}, working in the place {{place}} on the branch {{branch}}, which was cut from {{base}}.\n\n{{#words}}This stage has been sent back to you with these words:\n\n{{words}}\n\nWhere the words name files contested and the base's revision the merge queue tested against, take that revision in before anything else: run `git merge <the revision the words name>` in this place, which merges it into {{branch}}, resolve each of the files contested, and commit the merge. Never rebase, and never rewrite a commit already on {{branch}}.\n\nWhere the change has been archived on {{branch}}, move it back out of the archive to {{change}} first. Then fix what the words name, and record the fix as a task of the change, ticked.\n\n{{/words}}Build the change at {{change}}: work through its tasks in order, tick each task in its tasks file as it is done, and commit as you go on {{branch}}. Your deliverable is the tasks ticked: the stage is done once a commit on {{branch}} holds every task of the change ticked and you are quiet. Leave the branch where your last commit puts it; what happens to it after this stage is not yours to do.\n\nIf you cannot go on without an answer, stop short: {{needs}}\n";

/// flume's own kind `name` at `version`, as built in.
fn own(name: &str, version: u32) -> Kind {
    own_kinds()
        .into_iter()
        .find(|kind| kind.name == name && kind.version == version)
        .unwrap_or_else(|| panic!("flume holds no {name}@{version}"))
}

#[test]
fn each_versions_prompts_are_its_own() {
    // Each of flume's own versions is a declaration of its own, under
    // `own/<name>@<version>/`, whose prompts lie beside it; what the binary
    // holds is what each directory holds, read as a launch's declaration is
    // read from disk; change@1's and change@2's prompts are as before,
    // change@3's three are none of theirs, each of change@4's is change@3's
    // with the one way to ask after the line holding its way to stop short,
    // change@5's three, change@6's three and change@7's three are none of an
    // earlier version's, change@8's propose is change@7's and its apply and
    // verify add to change@7's, change@9's verify is change@8's and its
    // propose and apply add to change@8's, change@10's propose and verify
    // are change@9's and its apply adds to change@9's, change@11's verify
    // is change@10's, its apply change@10's with no `partial:` line and its
    // propose adds to change@10's, change@12's propose and apply are
    // change@11's and its verify adds to change@11's, change@13's three are
    // change@12's, change@14's three are change@13's with its commits' words
    // and the paragraph on handing on, its propose's with the sentence on
    // the tests that its tasks name too, its apply's with the brief, its
    // propose's and apply's with the sentence on reading what the brief
    // names, and fix@2's and chore@2's are equal, fix@1's with "or you find work this stage cannot deliver past, "
    // taken out of its last line and the one way to ask after it, and
    // fix@3's and chore@3's are fix@2's with that sentence, the line on
    // searching the rules, the standing lines and the one paragraph on the
    // merge queue added, and a retry's words last; change@15's three, fix@4's
    // and chore@4's are the version's before them with the one line on what is
    // written about a person
    // (flumes-own-kinds-give-their-agents-full-and-one-way-to-ask).
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/profiles/kinds/weir/own");
    let mut versions: Vec<String> = std::fs::read_dir(&dir)
        .expect("flume's own kinds' directory")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    // By name, then by version as a number, so change@10 to change@15
    // follow change@9.
    versions.sort_by_key(|version| {
        let (name, number) = version.split_once('@').expect("<name>@<version>");
        (
            name.to_string(),
            number.parse::<u32>().expect("a version's number"),
        )
    });
    assert_eq!(
        versions,
        [
            "change@1",
            "change@2",
            "change@3",
            "change@4",
            "change@5",
            "change@6",
            "change@7",
            "change@8",
            "change@9",
            "change@10",
            "change@11",
            "change@12",
            "change@13",
            "change@14",
            "change@15",
            "chore@1",
            "chore@2",
            "chore@3",
            "chore@4",
            "fix@1",
            "fix@2",
            "fix@3",
            "fix@4"
        ]
    );
    let mut read = vec![];
    for version in &versions {
        let declaration = dir.join(version).join("kind.toml");
        match Weir.read_declaration(&declaration.to_string_lossy()) {
            KindsRead::Read { kinds, .. } => {
                let named: Vec<String> = kinds
                    .iter()
                    .map(|kind| format!("{}@{}", kind.name, kind.version))
                    .collect();
                assert_eq!(named, [version.as_str()], "{version}'s one kind");
                read.extend(kinds);
            }
            KindsRead::CouldNotRead { reason } => panic!("{version}: {reason}"),
        }
    }
    assert_eq!(read, own_kinds(), "the kinds built in, as on disk");
    let one = own("change", 1);
    let two = own("change", 2);
    assert_eq!(
        one.stages[1].prompt, CHANGE_1_CODE,
        "change@1's code prompt"
    );
    assert_ne!(
        two.stages[1].prompt, CHANGE_1_CODE,
        "change@2's code prompt"
    );
    for stage in [0, 2] {
        assert_eq!(
            one.stages[stage].prompt, two.stages[stage].prompt,
            "change@2's {} is change@1's",
            one.stages[stage].name
        );
    }
    let three = own("change", 3);
    for (stage, prompt) in three
        .stages
        .iter()
        .map(|stage| (&stage.name, &stage.prompt))
    {
        for earlier in one.stages.iter().chain(&two.stages) {
            assert_ne!(
                prompt, &earlier.prompt,
                "change@3's {stage} is an earlier version's {}",
                earlier.name
            );
        }
    }
    let four = own("change", 4);
    let five = own("change", 5);
    for (stage, prompt) in five.stages.iter().map(|stage| (&stage.name, &stage.prompt)) {
        for earlier in one
            .stages
            .iter()
            .chain(&two.stages)
            .chain(&three.stages)
            .chain(&four.stages)
        {
            assert_ne!(
                prompt, &earlier.prompt,
                "change@5's {stage} is an earlier version's {}",
                earlier.name
            );
        }
    }
    let six = own("change", 6);
    let six = six.statechart.expect("change@6's statechart");
    assert_eq!(six.stages.len(), 3, "change@6's stages");
    for (path, stage) in &six.stages {
        let prompt = stage.prompt.as_deref().expect("a prompt");
        for earlier in one
            .stages
            .iter()
            .chain(&two.stages)
            .chain(&three.stages)
            .chain(&four.stages)
            .chain(&five.stages)
        {
            assert_ne!(
                prompt, earlier.prompt,
                "change@6's {path} is an earlier version's {}",
                earlier.name
            );
        }
    }
    let seven = own("change", 7);
    let seven = seven.statechart.expect("change@7's statechart");
    assert_eq!(
        seven.stages.keys().collect::<Vec<_>>(),
        six.stages.keys().collect::<Vec<_>>(),
        "change@7's stages"
    );
    for (path, stage) in &seven.stages {
        let prompt = stage.prompt.as_deref().expect("a prompt");
        for earlier in one
            .stages
            .iter()
            .chain(&two.stages)
            .chain(&three.stages)
            .chain(&four.stages)
            .chain(&five.stages)
        {
            assert_ne!(
                prompt, earlier.prompt,
                "change@7's {path} is an earlier version's {}",
                earlier.name
            );
        }
        for (earlier, at) in &six.stages {
            assert_ne!(
                Some(prompt),
                at.prompt.as_deref(),
                "change@7's {path} is change@6's {earlier}"
            );
        }
    }
    // change@8's propose is change@7's, and its apply and verify are
    // change@7's with the stop that needs an answer added, so none is the
    // same as change@7's (a-kinds-content-matches-its-locks-hash-at-each-launch).
    let eight = own("change", 8);
    let eight = eight.statechart.expect("change@8's statechart");
    assert_eq!(
        eight.stages.keys().collect::<Vec<_>>(),
        seven.stages.keys().collect::<Vec<_>>(),
        "change@8's stages"
    );
    for (path, stage) in &eight.stages {
        let prompt = stage.prompt.as_deref();
        let seventh = seven.stages[path].prompt.as_deref();
        if path == "main.propose" {
            assert_eq!(prompt, seventh, "change@8's propose is change@7's");
        } else {
            let (prompt, seventh) = (prompt.expect("a prompt"), seventh.expect("a prompt"));
            let added = prompt
                .find("A question only your caller can settle")
                .unwrap_or_else(|| panic!("change@8's {path} asks its caller: {prompt}"));
            let end = added + prompt[added..].find("\n\n").expect("the paragraph's end") + 2;
            assert_eq!(
                format!("{}{}", &prompt[..added], &prompt[end..]),
                seventh,
                "change@8's {path} is change@7's with the one paragraph added"
            );
        }
    }
    // change@9's stages are change@8's, its verify prompt change@8's, and
    // its propose and apply prompts change@8's with the pointer to Boom's
    // proposing-claims skill before the way to stop short, so neither is the
    // same as change@8's
    // (booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills,
    // a-kinds-content-matches-its-locks-hash-at-each-launch).
    let nine = own("change", 9);
    let nine = nine.statechart.expect("change@9's statechart");
    assert_eq!(
        nine.stages.keys().collect::<Vec<_>>(),
        eight.stages.keys().collect::<Vec<_>>(),
        "change@9's stages"
    );
    for (path, stage) in &nine.stages {
        let prompt = stage.prompt.as_deref().expect("a prompt");
        let cut = if path == "main.verify" {
            prompt.to_string()
        } else {
            let added = prompt
                .find("Before you propose a claim to Boom")
                .unwrap_or_else(|| panic!("change@9's {path} points to Boom's skill: {prompt}"));
            let end = added + prompt[added..].find("\n\n").expect("the paragraph's end") + 2;
            assert_eq!(
                &prompt[added..end - 2],
                PROPOSING_CLAIMS_SKILL,
                "change@9's {path}'s paragraph"
            );
            format!("{}{}", &prompt[..added], &prompt[end..])
        };
        assert_eq!(
            ChartStage {
                prompt: Some(cut),
                ..stage.clone()
            },
            eight.stages[path],
            "change@9's {path} is change@8's, its propose and apply with the one paragraph added"
        );
    }
    // change@10's stages are change@9's, its propose and verify prompts
    // change@9's, and its apply prompt change@9's with the paragraph that
    // delivers all the change names or stops short directly after the
    // paragraph that names its deliverable
    // (a-stage-of-flumes-own-kinds-delivers-all-its-place-names-or-stops-short,
    // a-kinds-content-matches-its-locks-hash-at-each-launch).
    let ten = own("change", 10);
    let ten = ten.statechart.expect("change@10's statechart");
    assert_eq!(
        ten.stages.keys().collect::<Vec<_>>(),
        nine.stages.keys().collect::<Vec<_>>(),
        "change@10's stages"
    );
    for (path, stage) in &ten.stages {
        let prompt = stage.prompt.as_deref().expect("a prompt");
        let cut = if path == "main.apply" {
            let paragraph = format!("{ALL_OR_STOP_SHORT_AT_10}\n\n");
            assert_eq!(
                prompt.matches(&paragraph).count(),
                1,
                "change@10's apply holds the paragraph once: {prompt}"
            );
            prompt.replacen(&paragraph, "", 1)
        } else {
            prompt.to_string()
        };
        assert_eq!(
            ChartStage {
                prompt: Some(cut),
                ..stage.clone()
            },
            nine.stages[path],
            "change@10's {path} is change@9's, its apply with the one paragraph added"
        );
    }
    // change@11's stages are change@10's, its verify prompt change@10's,
    // its apply prompt change@10's with no `partial:` line, and its propose
    // prompt change@10's with the paragraph that covers all the change
    // names or stops short directly after the paragraph that names its
    // deliverable (the person, 2026-12-18, "It seems unambiguous to me";
    // a-kinds-content-matches-its-locks-hash-at-each-launch).
    let eleven = own("change", 11);
    let eleven = eleven.statechart.expect("change@11's statechart");
    assert_eq!(
        eleven.stages.keys().collect::<Vec<_>>(),
        ten.stages.keys().collect::<Vec<_>>(),
        "change@11's stages"
    );
    for (path, stage) in &eleven.stages {
        let prompt = stage.prompt.as_deref().expect("a prompt");
        assert!(!prompt.contains("partial:"), "change@11's {path}: {prompt}");
        let before = match path.as_str() {
            "main.apply" => prompt.replacen(ALL_OR_STOP_SHORT, ALL_OR_STOP_SHORT_AT_10, 1),
            "main.propose" => {
                let paragraph = format!("{COVER_ALL_OR_STOP_SHORT}\n\n");
                assert_eq!(
                    prompt.matches(&paragraph).count(),
                    1,
                    "change@11's propose holds the paragraph once: {prompt}"
                );
                prompt.replacen(&paragraph, "", 1)
            }
            _ => prompt.to_string(),
        };
        assert_eq!(
            ChartStage {
                prompt: Some(before),
                ..stage.clone()
            },
            ten.stages[path],
            "change@11's {path} is change@10's, its apply with no partial line and its propose with the one paragraph added"
        );
    }
    // change@12's stages are change@11's, its propose and apply prompts
    // change@11's, and its verify prompt change@11's with the paragraph that
    // writes nothing inside the place while the checks run directly after
    // the paragraph that runs them
    // (a-steps-report-is-written-where-no-gate-reads,
    // a-kinds-content-matches-its-locks-hash-at-each-launch).
    let twelve = own("change", 12);
    let twelve = twelve.statechart.expect("change@12's statechart");
    assert_eq!(
        twelve.stages.keys().collect::<Vec<_>>(),
        eleven.stages.keys().collect::<Vec<_>>(),
        "change@12's stages"
    );
    for (path, stage) in &twelve.stages {
        let prompt = stage.prompt.as_deref().expect("a prompt");
        let paragraph = format!("{WRITE_NOTHING_WHILE_THE_CHECKS_RUN}\n\n");
        let cut = if path == "main.verify" {
            let checks = "with no command after it";
            let at = prompt
                .find(&paragraph)
                .unwrap_or_else(|| panic!("change@12's verify holds no paragraph: {prompt}"));
            assert_eq!(
                prompt.matches(&paragraph).count(),
                1,
                "change@12's verify holds the paragraph once: {prompt}"
            );
            let preceding = prompt[..at].trim_end_matches('\n').rsplit("\n\n").next();
            assert!(
                preceding.is_some_and(|preceding| preceding.contains(checks)),
                "change@12's paragraph lies directly after the one that runs the checks: {prompt}"
            );
            prompt.replacen(&paragraph, "", 1)
        } else {
            assert!(
                !prompt.contains(WRITE_NOTHING_WHILE_THE_CHECKS_RUN),
                "change@12's {path}: {prompt}"
            );
            prompt.to_string()
        };
        assert_eq!(
            ChartStage {
                prompt: Some(cut),
                ..stage.clone()
            },
            eleven.stages[path],
            "change@12's {path} is change@11's, its verify with the one paragraph added"
        );
    }
    // change@13's stages are change@12's, prompts and all, with each
    // stage's window (each-stage-of-a-kind-declares-its-agents-window,
    // a-kinds-content-matches-its-locks-hash-at-each-launch).
    let thirteen = own("change", 13);
    let thirteen = thirteen.statechart.expect("change@13's statechart");
    let expected: Vec<(String, ChartStage)> = twelve
        .stages
        .iter()
        .map(|(path, stage)| {
            let ChartAgents::Entries(agents) = &stage.agents else {
                panic!("change@12's {path} gives no entries");
            };
            let agents = agents.iter().map(|agent| windowed(agent, path)).collect();
            (
                path.clone(),
                ChartStage {
                    agents: ChartAgents::Entries(agents),
                    ..stage.clone()
                },
            )
        })
        .collect();
    assert_eq!(
        thirteen.stages.clone().into_iter().collect::<Vec<_>>(),
        expected,
        "change@13's stages are change@12's with their windows"
    );
    // change@14's stages are change@13's, each prompt change@13's once its
    // commits' words are put back and what it adds is cut: its paragraph on
    // handing on, which lies directly before the one that gives its way to
    // stop short, its standing lines, and the paragraphs of each stage alone.
    // Apply alone lacks something, the pointer to Boom's skill
    // (flumes-kinds-make-one-commit-for-each-task-with-its-tick,
    // a-kinds-content-matches-its-locks-hash-at-each-launch).
    let fourteen = own("change", 14);
    let fourteen = fourteen.statechart.expect("change@14's statechart");
    assert_eq!(
        fourteen.stages.keys().collect::<Vec<_>>(),
        thirteen.stages.keys().collect::<Vec<_>>(),
        "change@14's stages"
    );
    for (path, words) in COMMITS_WORDS {
        let stage = &fourteen.stages[path];
        let prompt = stage.prompt.as_deref().expect("a prompt");
        let paragraph = format!("{HANDS_ON}\n\n");
        assert_eq!(
            prompt.matches(&paragraph).count(),
            1,
            "change@14's {path} holds the paragraph on handing on once: {prompt}"
        );
        let following = prompt
            .split(&paragraph)
            .nth(1)
            .and_then(|after| after.split("\n\n").next());
        assert!(
            following.is_some_and(|following| following.contains("{{needs}}")),
            "change@14's {path} hands on directly before its way to stop short: {prompt}"
        );
        assert_eq!(
            prompt.matches(NAME_THE_TESTS).count(),
            usize::from(path == "main.propose"),
            "change@14's propose alone has its tasks name the tests, once: {path}: {prompt}"
        );
        let mut put_back = prompt
            .replacen(&paragraph, "", 1)
            .replacen(NAME_THE_TESTS, "", 1)
            .replacen(&format!("{READ_THE_BRIEF}\n\n"), "", 1)
            .replacen(&standing(), "", 1);
        // What the agent starts with stands in change@13's propose as its
        // brief, and in its verify not at all.
        let starts = format!("{JUDGES_WITH}\n\n{SUBAGENTS_HOLD_NO_RULE}\n\n");
        assert_eq!(
            prompt.matches(&starts).count(),
            usize::from(path != "main.apply"),
            "change@14's propose and verify say what they start with: {path}: {prompt}"
        );
        assert!(!prompt.contains("{{brief}}"), "{path}: {prompt}");
        let before = match path {
            "main.propose" => "{{brief}}\n\n",
            _ => "",
        };
        put_back = put_back.replacen(&starts, before, 1);
        if path == "main.propose" {
            let lines = format!("{NAME_THE_RULES}\n{CHANGED_REQUIREMENT}\n\n");
            put_back = put_back.replacen(&lines, "", 1);
            put_back = put_back.replacen(&format!("{THE_CHANGE_HOLDS_ALL}\n\n"), "", 1);
        }
        if path == "main.apply" {
            for added in [THE_TASKS_SAY_ALL, HAND_THE_DEMAND_ON] {
                put_back = put_back.replacen(&format!("{added}\n\n"), "", 1);
            }
            // The pointer stands where change@13 has it, before the
            // paragraph on writing anything of the change.
            assert!(!prompt.contains("proposing-claims"), "{prompt}");
            put_back = with_the_pointer(&put_back, &thirteen.stages[path]);
        }
        if path == "main.verify" {
            for added in [
                THE_BRIEF_OF_THE_WORK,
                HOLD_AGAINST_THE_RULES,
                OPEN_THE_ARTIFACTS,
                A_DEMAND_NO_TASK_CARRIED,
            ] {
                put_back = put_back.replacen(&format!("{added}\n\n"), "", 1);
            }
        }
        for (earlier, words) in words {
            assert_eq!(
                put_back.matches(words).count(),
                1,
                "change@14's {path} holds {words:?} once: {prompt}"
            );
            put_back = put_back.replacen(words, earlier, 1);
        }
        assert_eq!(
            ChartStage {
                prompt: Some(put_back),
                agents: unnamed(&stage.agents),
                context: None,
                ..stage.clone()
            },
            thirteen.stages[path],
            "change@14's {path} is change@13's with its commits' words and what it adds"
        );
    }
    assert_eq!(
        own("fix", 1).stages[0].prompt,
        own("chore", 1).stages[0].prompt
    );
    assert_eq!(four.stages.len(), three.stages.len(), "change@4's stages");
    for (earlier, stage) in three.stages.iter().zip(&four.stages) {
        let needs = earlier.prompt.find("{{needs}}\n").unwrap_or_else(|| {
            panic!(
                "change@3's {} has no line ending in its needs",
                earlier.name
            )
        }) + "{{needs}}\n".len();
        let expected = format!(
            "{}\n{ONE_WAY_TO_ASK}\n{}",
            &earlier.prompt[..needs],
            &earlier.prompt[needs..]
        );
        assert_eq!(
            stage.prompt, expected,
            "change@4's {} is change@3's with the one way to ask",
            stage.name
        );
    }
    let fix_1 = own("fix", 1).stages[0].prompt.clone();
    let found = "or you find work this stage cannot deliver past, ";
    assert_eq!(fix_1.matches(found).count(), 1, "fix@1's last line");
    let expected = format!("{}\n{ONE_WAY_TO_ASK}\n", fix_1.replace(found, ""));
    assert_eq!(
        own("fix", 2).stages[0].prompt,
        expected,
        "fix@2's code is fix@1's"
    );
    assert_eq!(
        own("chore", 2).stages[0].prompt,
        own("fix", 2).stages[0].prompt,
        "chore@2's code is fix@2's"
    );
    let stop_short = "If you cannot go on without an answer, stop short: ";
    let fix_2 = own("fix", 2).stages[0].prompt.clone();
    assert_eq!(fix_2.matches(stop_short).count(), 1, "fix@2's way to stop");
    let expected = fix_2
        .replace(stop_short, &format!("{LEAVE_TO_THE_QUEUE}\n\n{stop_short}"))
        .replace(
            "{{brief}}\n\n",
            &format!(
                "{BUILDS_WITH}\n\n{READ_THE_BRIEF}\n\n{SEARCH_THE_RULES}\n\n{}",
                standing()
            ),
        );
    // The words of a retry stand last, each of their paragraphs as it was.
    let (before, rest) = expected.split_once("{{#words}}").expect("the words");
    let (words, after) = rest.split_once("\n\n{{/words}}").expect("the words' end");
    let expected = format!("{before}{after}{{{{#words}}}}\n\n{words}\n{{{{/words}}}}\n");
    for name in ["fix", "chore"] {
        assert_eq!(
            own(name, 3).stages[0].prompt,
            expected,
            "{name}@3's code is fix@2's with what it adds, and a retry's words last"
        );
    }
}

/// `prompt` with [`ABOUT_A_PERSON`] on a line of its own directly after the
/// last of [`STANDING_LINES`], once.
fn with_the_line_on_a_person(prompt: &str) -> String {
    let last = format!("\n{}\n", STANDING_LINES[3]);
    assert_eq!(prompt.matches(&last).count(), 1, "{prompt}");
    prompt.replacen(&last, &format!("{last}{ABOUT_A_PERSON}\n"), 1)
}

/// The kinds-profile spec's scenario "The one line more".
#[test]
fn the_newest_kinds_are_the_versions_before_with_the_line_on_a_person() {
    // Each of change@15, chore@4 and fix@4 is the version before it, every
    // setting, list and stage among it, but for its version and the one line
    // in each stage's prompt
    // (a-kinds-content-matches-its-locks-hash-at-each-launch).
    for (name, version) in [("change", 14), ("chore", 3), ("fix", 3)] {
        let mut expected = own(name, version);
        expected.version += 1;
        for stage in &mut expected.stages {
            stage.prompt = with_the_line_on_a_person(&stage.prompt);
        }
        let mut newest = own(name, version + 1);
        if let Some(chart) = expected.statechart.as_mut() {
            for stage in chart.stages.values_mut() {
                let prompt = stage.prompt.as_deref().expect("a prompt");
                stage.prompt = Some(with_the_line_on_a_person(prompt));
            }
            // The statechart's text is its declaration's, whose version alone
            // moved.
            let text = |of: &str| -> toml::Table { of.parse().expect("the statechart's text") };
            let mut before = text(&chart.text);
            before["kinds"][name]["version"] = toml::Value::Integer(i64::from(version) + 1);
            let held = newest.statechart.as_mut().expect("its statechart");
            assert_eq!(
                text(&held.text),
                before,
                "{name}@{}'s statechart",
                version + 1
            );
            held.text.clone_from(&chart.text);
        }
        assert_eq!(newest, expected, "{name}@{}", version + 1);
    }
    for kind in own_kinds() {
        let named = format!("{}@{}", kind.name, kind.version);
        let charted = kind
            .statechart
            .iter()
            .flat_map(|chart| chart.stages.values());
        let prompts = charted
            .filter_map(|stage| stage.prompt.as_deref())
            .chain(kind.stages.iter().map(|stage| stage.prompt.as_str()));
        for prompt in prompts {
            assert_eq!(
                prompt.contains("Write about a person"),
                NEWEST.contains(&named.as_str()),
                "{named}: {prompt}"
            );
        }
    }
}

/// `prompt` with the paragraph of `earlier`'s that points to Boom's
/// proposing-claims skill put back before the paragraph that follows it
/// there.
fn with_the_pointer(prompt: &str, earlier: &ChartStage) -> String {
    let earlier = earlier.prompt.as_deref().expect("a prompt");
    let paragraphs: Vec<&str> = earlier.split("\n\n").collect();
    let at = paragraphs
        .iter()
        .position(|paragraph| paragraph.contains("proposing-claims"))
        .expect("the pointer");
    let following = paragraphs[at + 1];
    assert_eq!(prompt.matches(following).count(), 1, "{prompt}");
    prompt.replacen(following, &format!("{}\n\n{following}", paragraphs[at]), 1)
}

/// flume's own kinds with `change` at `version` alone and `fix` and
/// `chore` at their first, as a flume that held that version of change and
/// no other.
fn own_at(version: u32) -> Vec<Kind> {
    own_kinds()
        .into_iter()
        .filter(|kind| {
            if kind.name == "change" {
                kind.version == version
            } else {
                kind.version == 1
            }
        })
        .collect()
}

/// A world whose own kinds are the profile's built in, `change` at
/// `version`, its fake agent mapping `full` to `all`, so change@4's and
/// change@5's agents start
/// (an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly).
fn world_with_own_kinds(version: u32) -> World {
    let world = World::new();
    world.kinds.set_own(own_at(version));
    world.agent.map_mode(Mode::Full, "all");
    world
}

/// A world whose own kinds are every version the profile builds in, as
/// its packages, its fake agent mapping `full` to `all` and `edits` to
/// `edit-files`, so the newest versions' agents start
/// (an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly).
fn world_with_every_own_version() -> World {
    let world = World::new();
    world.kinds.set_own_packages(Weir.flumes_own());
    world.agent.map_mode(Mode::Full, "all");
    world.agent.map_mode(Mode::Edits, "edit-files");
    world
}

/// kinds-profile's "A fix onto the default branch".
#[test]
fn flumes_own_fix_lands_on_main_as_a_fix() {
    // A bare fix, flume/fix@4, is submitted to main as `fix` and its title,
    // the launch's or its name in words; a place of fix@2, as an older flume
    // launched, and a bare chore stay `chore`
    // (flume-lands-a-place-under-its-title-and-its-kinds-type).
    const TITLE: &str = "The export keeps its header";
    const NAME: &str = "the-export-keeps-its-header";
    for (kind, runs, title, subject) in [
        (
            "fix",
            "flume/fix@4",
            Some(TITLE),
            "fix: The export keeps its header",
        ),
        (
            "fix",
            "flume/fix@4",
            None,
            "fix: the export keeps its header",
        ),
        (
            "fix@2",
            "flume/fix@2",
            Some(TITLE),
            "chore: The export keeps its header",
        ),
        (
            "chore",
            "flume/chore@4",
            Some(TITLE),
            "chore: The export keeps its header",
        ),
    ] {
        let world = world_with_every_own_version();
        let asked = Launch {
            title: title.map(str::to_string),
            ..launch(kind, NAME, Some("x"))
        };
        let id = launched(&world.engine.launch(&asked))
            .expect("launched")
            .place;
        world.settle(&id);
        assert_eq!(
            world.status(&id).expect("status").identity.as_deref(),
            Some(runs),
            "the kind of a launch of {kind}"
        );
        let branch = kind.split('@').next().expect("a name");
        world.commit(&format!("{branch}/{NAME}"), &["work.rs"]);
        world.settle(&id);
        let subjects: Vec<_> = world
            .queue
            .asked_as()
            .into_iter()
            .map(|of| of.subject)
            .collect();
        assert_eq!(
            subjects,
            [Some(subject.to_string())],
            "the subject of {runs} titled {title:?}"
        );
    }
}

/// The prompts of a fix's code, a chore's code and a change's construct,
/// code and verify, or a statechart change's propose, apply and verify,
/// each rendered for a place launched by its bare name in `world`, named by
/// the version its place runs and its stage.
fn rendered_own(world: &World) -> Vec<(String, String)> {
    fix_begun(world, "one").expect("a fix begun");
    launched(
        &world
            .engine
            .launch(&launch("chore", "two", Some("tidy the lock"))),
    )
    .expect("a chore launched");
    world.settle(&World::id("chore", "two"));
    let mut prompts = vec![];
    if own_change_is_a_statechart(world) {
        chart_change_at_verify(world, "plan", "change", newest_own_change(world));
    } else {
        change_at_verify(world, "plan").expect("a change at verify");
    }
    for (kind, name, stages) in [
        ("fix", "one", &["code"][..]),
        ("chore", "two", &["code"][..]),
    ] {
        let version = world
            .held(&World::id(kind, name))
            .expect("the place")
            .place
            .kind
            .version;
        for stage in stages {
            prompts.push((
                format!("{kind}@{version}'s {stage}"),
                opened(world, kind, name, stage, 1),
            ));
        }
    }
    let held = world.held(&World::id("change", "plan")).expect("the place");
    let version = held.place.kind.version;
    if held.place.kind.is_statechart() {
        for stage in ["propose", "apply", "verify"] {
            prompts.push((
                format!("change@{version}'s {stage}"),
                chart_opened(world, "plan", &format!("main.{stage}#1/1")),
            ));
        }
    } else {
        for stage in ["construct", "code", "verify"] {
            prompts.push((
                format!("change@{version}'s {stage}"),
                opened(world, "change", "plan", stage, 1),
            ));
        }
    }
    prompts
}

/// The version of the newest `change` of flume's own that `world` holds,
/// which a bare change runs.
fn newest_own_change(world: &World) -> u32 {
    world
        .kinds
        .flumes_own()
        .into_iter()
        .filter(|own| own.kind.name == "change")
        .map(|own| own.kind.version)
        .max()
        .expect("a change of flume's own")
}

/// Whether the newest `change` of flume's own that `world` holds is a
/// statechart kind, so a bare change runs propose, apply and verify.
fn own_change_is_a_statechart(world: &World) -> bool {
    world
        .kinds
        .flumes_own()
        .into_iter()
        .filter(|own| own.kind.name == "change")
        .max_by_key(|own| own.kind.version)
        .is_some_and(|own| own.kind.is_statechart())
}

/// The value the command of the start under `identity` passed for its
/// mode, none where it passed none.
fn mode_passed(world: &World, identity: &Identity) -> Option<String> {
    let (command, _) = world
        .terminal
        .opened(identity)
        .unwrap_or_else(|| panic!("{identity} was not opened"));
    command
        .args
        .windows(2)
        .find(|pair| pair[0] == "--mode")
        .map(|pair| pair[1].clone())
}

/// The prompt the start `n` of the place's stage was opened with.
fn opened(world: &World, kind: &str, name: &str, stage: &str, n: u32) -> String {
    let id = World::id(kind, name);
    world
        .prompt(&id, &World::identity(kind, name, stage, n))
        .unwrap_or_else(|| panic!("{kind} {name}'s {stage} did not start {n}"))
}

/// What no prompt of flume's own asks for, and the way to stop short that
/// each gives (each-prompt-gives-its-agent-the-one-way-to-stop-short).
fn asks_nothing_it_may_not(prompt: &str) {
    let lower = prompt.to_lowercase();
    for word in ["submit", "push", "land the", "wt "] {
        assert!(!lower.contains(word), "the prompt asks {word:?}: {prompt}");
    }
    for line in lower.lines() {
        if line.contains("rebase") {
            assert!(
                line.contains("never rebase"),
                "a rebase not ruled out: {line}"
            );
        }
    }
    assert!(
        prompt.contains("flume needs"),
        "no way to stop short: {prompt}"
    );
}

/// Whether `words` ask for a merge: "merge" anywhere but in "merge queue",
/// which the verify of change@12 to change@15 names as the tool whose record its
/// report keeps clear of (a-steps-report-is-written-where-no-gate-reads), and
/// in [`TAKE_THE_BASE_IN`], the one line that says how the base comes in.
fn asks_a_merge(words: &str) -> bool {
    words
        .to_lowercase()
        .replace(&TAKE_THE_BASE_IN.to_lowercase(), "")
        .replace("merge queue", "")
        .contains("merge")
}

#[test]
fn no_prompt_of_flumes_own_asks_to_submit() {
    // Every prompt of fix@1, chore@1, change@1 to change@5, and change@6's
    // to change@15's propose, apply and verify among them, rendered for a
    // place; change@12's to change@15's verify name the merge queue and
    // ask no merge.
    let mut prompts = vec![];
    for version in 1..=15 {
        let world = world_with_own_kinds(version);
        fix_begun(&world, "one").expect("a fix begun");
        prompts.push(opened(&world, "fix", "one", "code", 1));
        launched(
            &world
                .engine
                .launch(&launch("chore", "two", Some("tidy the lock"))),
        )
        .expect("a chore launched");
        world.settle(&World::id("chore", "two"));
        prompts.push(opened(&world, "chore", "two", "code", 1));
        let change: Vec<String> = if version >= 6 {
            chart_change_at_verify(&world, "plan", &format!("change@{version}"), version);
            ["main.propose#1/1", "main.apply#1/1", "main.verify#1/1"]
                .iter()
                .map(|session| chart_opened(&world, "plan", session))
                .collect()
        } else {
            change_at_verify(&world, "plan").expect("a change at verify");
            ["construct", "code", "verify"]
                .iter()
                .map(|stage| opened(&world, "change", "plan", stage, 1))
                .collect()
        };
        assert!(change[0].contains("change written"), "change@{version}");
        assert!(change[1].contains("tasks ticked"), "change@{version}");
        assert!(
            change[2].contains("verify.md") && change[2].contains("archive"),
            "change@{version}"
        );
        prompts.extend(change);
    }
    for prompt in &prompts {
        asks_nothing_it_may_not(prompt);
        assert!(
            !asks_a_merge(prompt),
            "a merge asked with no conflict's words: {prompt}"
        );
    }
    assert!(prompts[0].contains("commits") && prompts[1].contains("commits"));
}

#[test]
fn the_newest_own_prompts_say_their_one_way_to_ask() {
    // The newest versions a bare name runs, change@15's propose, apply and
    // verify and fix@4's and chore@4's code, rendered for a place each hold
    // the way to stop short and, after it, the one way to ask, and ask
    // nothing the earlier versions' may not, as change@4's three and
    // change@5's three do rendered at their versions; no prompt of
    // change@3, fix@1 or chore@1 holds that sentence
    // (flumes-own-kinds-give-their-agents-full-and-one-way-to-ask).
    // change@15's propose and apply hold the pointer to Boom's
    // proposing-claims skill, which names no merge, submit or push
    // (booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills),
    // its apply the paragraph that delivers all the change names or stops
    // short, and its propose the paragraph that covers all of them or stops
    // short, which name none of them either; no prompt a bare name runs
    // holds a `partial:` line (the person, 2026-12-18, "It seems
    // unambiguous to me"). change@15's verify alone holds the paragraph
    // that writes nothing inside the place while the checks run, which
    // names the merge queue and asks no merge, submit or push
    // (a-steps-report-is-written-where-no-gate-reads), and each of its three
    // the paragraph on handing on, which names none of them. fix@4's and
    // chore@4's code alone hold the paragraph that leaves to the merge queue
    // what it checks, which asks no merge, submit or push either.
    let newest = rendered_own(&world_with_every_own_version());
    let named: Vec<&str> = newest.iter().map(|(named, _)| named.as_str()).collect();
    assert_eq!(
        named,
        [
            "fix@4's code",
            "chore@4's code",
            "change@15's propose",
            "change@15's apply",
            "change@15's verify"
        ],
        "the versions a bare name runs"
    );
    for (paragraph, words) in [
        ("the pointer to Boom's skill", PROPOSING_CLAIMS_SKILL),
        ("the paragraph of all or stopping short", ALL_OR_STOP_SHORT),
        (
            "the paragraph of covering all or stopping short",
            COVER_ALL_OR_STOP_SHORT,
        ),
        (
            "the paragraph that writes nothing while the checks run",
            WRITE_NOTHING_WHILE_THE_CHECKS_RUN,
        ),
        (
            "the paragraph that leaves the checks to the merge queue",
            LEAVE_TO_THE_QUEUE,
        ),
        ("the paragraph on handing on", HANDS_ON),
        ("the paragraph on reading the brief", READ_THE_BRIEF),
        ("the line on a person", ABOUT_A_PERSON),
    ] {
        let lower = words.to_lowercase();
        assert!(!asks_a_merge(words), "{paragraph} asks a merge");
        for asked in ["submit", "push"] {
            assert!(!lower.contains(asked), "{paragraph} names {asked}");
        }
    }
    let all_or_stop_short = ALL_OR_STOP_SHORT.replace("{{name}}", "plan");
    let cover_all = COVER_ALL_OR_STOP_SHORT.replace("{{name}}", "plan");
    for (named, prompt) in &newest {
        assert_eq!(
            prompt.contains(PROPOSING_CLAIMS_SKILL),
            *named == "change@15's propose",
            "{named} and the pointer to Boom's skill: {prompt}"
        );
        assert_eq!(
            prompt.contains(&all_or_stop_short),
            *named == "change@15's apply",
            "{named} and the paragraph of all or stopping short: {prompt}"
        );
        assert_eq!(
            prompt.contains(&cover_all),
            *named == "change@15's propose",
            "{named} and the paragraph of covering all or stopping short: {prompt}"
        );
        assert_eq!(
            prompt.contains(WRITE_NOTHING_WHILE_THE_CHECKS_RUN),
            *named == "change@15's verify",
            "{named} and the paragraph that writes nothing while the checks run: {prompt}"
        );
        assert_eq!(
            prompt.contains(LEAVE_TO_THE_QUEUE),
            *named == "fix@4's code" || *named == "chore@4's code",
            "{named} and the paragraph that leaves the checks to the merge queue: {prompt}"
        );
        assert_eq!(
            prompt.contains(HANDS_ON),
            named.starts_with("change@15's"),
            "{named} and the paragraph on handing on: {prompt}"
        );
        assert!(!prompt.contains("partial:"), "{named}: {prompt}");
        assert!(!prompt.contains("{{"), "{named}: a part left unfilled");
        asks_nothing_it_may_not(prompt);
        assert!(
            !asks_a_merge(prompt),
            "{named}: a merge asked with no conflict's words: {prompt}"
        );
        let needs = prompt
            .find("flume needs")
            .unwrap_or_else(|| panic!("{named} has no way to stop short: {prompt}"));
        let ask = prompt
            .find(ONE_WAY_TO_ASK)
            .unwrap_or_else(|| panic!("{named} says not its one way to ask: {prompt}"));
        assert!(needs < ask, "{named}: the one way to ask before its needs");
    }
    for version in [4, 5] {
        let rendered = rendered_own(&world_with_own_kinds(version));
        let named: Vec<&str> = rendered
            .iter()
            .filter(|(named, _)| named.starts_with("change@"))
            .map(|(named, _)| named.as_str())
            .collect();
        let expected =
            ["construct", "code", "verify"].map(|stage| format!("change@{version}'s {stage}"));
        assert_eq!(named, expected, "change@{version} named");
        for (named, prompt) in rendered
            .iter()
            .filter(|(named, _)| named.starts_with("change@"))
        {
            let needs = prompt
                .find("flume needs")
                .unwrap_or_else(|| panic!("{named} has no way to stop short: {prompt}"));
            let ask = prompt
                .find(ONE_WAY_TO_ASK)
                .unwrap_or_else(|| panic!("{named} says not its one way to ask: {prompt}"));
            assert!(needs < ask, "{named}: the one way to ask before its needs");
        }
    }
    let earlier = rendered_own(&world_with_own_kinds(3));
    let named: Vec<&str> = earlier.iter().map(|(named, _)| named.as_str()).collect();
    assert_eq!(
        named,
        [
            "fix@1's code",
            "chore@1's code",
            "change@3's construct",
            "change@3's code",
            "change@3's verify"
        ],
        "the earlier versions"
    );
    for (named, prompt) in &earlier {
        assert!(
            !prompt.contains(ONE_WAY_TO_ASK),
            "{named} holds the one way to ask: {prompt}"
        );
    }
}

#[test]
fn flumes_newest_own_kinds_give_full_from_the_kind() {
    // With the profile's own kinds and the fake agent mapping `full`, a
    // bare fix runs flume/fix@4, its agent's command carrying full's value,
    // its start's settings giving `full` and its record that value, and
    // status `full` from `kind`; a bare change runs flume/change@15, each
    // session of its propose, apply and verify passing full's value, its
    // start giving `full` and its record that value; the host's `[agents]
    // mode = "edits"` comes first, from `host`; and fix@1 named starts with
    // no mode
    // (flumes-own-kinds-give-their-agents-full-and-one-way-to-ask).
    let world = world_with_every_own_version();
    let id = chart_change_at_verify(&world, "plan", "change", 15);
    assert_eq!(
        world.status(&id).expect("status").identity.as_deref(),
        Some("flume/change@15"),
        "a bare change"
    );
    let held = world.held(&id).expect("the place");
    for session in ["main.propose#1/1", "main.apply#1/1", "main.verify#1/1"] {
        let identity = World::identity("change", "plan", session, 1);
        assert_eq!(
            mode_passed(&world, &identity).as_deref(),
            Some("all"),
            "{session}'s value passed"
        );
        let start = held
            .stages
            .iter()
            .find(|stage| stage.name == session)
            .and_then(|stage| stage.start.as_ref())
            .unwrap_or_else(|| panic!("{session}'s start"));
        assert_eq!(
            (start.settings.mode.clone(), start.start_record.mode.clone()),
            (
                Some(ModeSetting::Flume(Mode::Full)),
                Some("all".to_string())
            ),
            "{session}'s start's mode and its record's"
        );
    }

    let world = world_with_every_own_version();
    let id = fix_begun(&world, "one").expect("a fix begun");
    let code = World::identity("fix", "one", "code", 1);
    let status = world.status(&id).expect("status");
    assert_eq!(
        status.identity.as_deref(),
        Some("flume/fix@4"),
        "a bare fix"
    );
    assert_eq!(
        mode_passed(&world, &code).as_deref(),
        Some("all"),
        "the value passed"
    );
    let held = world.held(&id).expect("the place");
    let start = held.stages[0].start.as_ref().expect("code's start");
    assert_eq!(
        (start.settings.mode.clone(), start.start_record.mode.clone()),
        (
            Some(ModeSetting::Flume(Mode::Full)),
            Some("all".to_string())
        ),
        "the start's mode and its record's"
    );
    assert_eq!(
        status.agent.expect("an agent").settings.from.get("mode"),
        Some(&Given {
            layer: Layer::Kind,
            value: "full".into(),
            file: None,
        }),
        "where the mode came from"
    );

    let world = world_with_every_own_version();
    world.host.set_every_agent(Settings {
        mode: Some(ModeSetting::Flume(Mode::Edits)),
        ..Settings::default()
    });
    let id = fix_begun(&world, "one").expect("a fix begun");
    assert_eq!(
        mode_passed(&world, &code).as_deref(),
        Some("edit-files"),
        "the host's value passed"
    );
    assert_eq!(
        world
            .status(&id)
            .expect("status")
            .agent
            .expect("an agent")
            .settings
            .from
            .get("mode"),
        Some(&Given {
            layer: Layer::Host,
            value: "edits".into(),
            file: None,
        }),
        "the host's mode over the kind's"
    );

    let world = world_with_every_own_version();
    launched(&world.engine.launch(&launch("fix@1", "one", Some("x")))).expect("fix@1 launched");
    let id = World::id("fix", "one");
    world.settle(&id);
    let status = world.status(&id).expect("status");
    assert_eq!(status.identity.as_deref(), Some("flume/fix@1"), "fix@1");
    assert_eq!(mode_passed(&world, &code), None, "fix@1's value passed");
    let held = world.held(&id).expect("the place");
    let start = held.stages[0].start.as_ref().expect("code's start");
    assert_eq!(start.start_record.mode, None, "fix@1's record's mode");
    assert!(
        !status
            .agent
            .expect("an agent")
            .settings
            .from
            .contains_key("mode"),
        "status names a layer of fix@1's mode"
    );
}

/// The code prompt a conflict sends `kind`'s place back with, and the
/// base's revision the conflict names.
fn sent_back_with_a_conflict(world: &World, kind: &str, name: &str) -> (String, Revision) {
    world.commit("main", &["src/lib.rs"]);
    let base = world.git.branch_head(REPOSITORY, "main").expect("the base");
    world.queue.plan_submits(vec![Plan::Conflict(
        vec!["src/lib.rs".into(), "Cargo.lock".into()],
        "src/lib.rs conflicts with main".into(),
    )]);
    let id = World::id(kind, name);
    world.settle(&id);
    (opened(world, kind, name, "code", 2), base)
}

#[test]
fn a_code_prompt_sent_back_with_a_conflict_merges_the_base_never_rebasing() {
    // fix@1's, chore@1's, change@2's, change@3's, fix@2's, chore@2's,
    // change@4's and change@5's code prompts, and change@6's apply prompt,
    // sent back with a conflict's words.
    let world = world_with_own_kinds(2);
    let mut prompts = vec![];

    let fix = fix_begun(&world, "one").expect("a fix begun");
    deliver_fix(&world, &fix);
    prompts.push(("fix", sent_back_with_a_conflict(&world, "fix", "one")));

    launched(
        &world
            .engine
            .launch(&launch("chore", "two", Some("tidy the lock"))),
    )
    .expect("a chore launched");
    world.settle(&World::id("chore", "two"));
    world.commit("chore/two", &["chore.rs"]);
    prompts.push(("chore", sent_back_with_a_conflict(&world, "chore", "two")));

    change_at_verify(&world, "plan").expect("a change at verify");
    archive(&world, "plan");
    prompts.push((
        "change@2",
        sent_back_with_a_conflict(&world, "change", "plan"),
    ));

    let world = world_with_own_kinds(3);
    change_at_verify(&world, "plan").expect("a change@3 at verify");
    archive(&world, "plan");
    prompts.push((
        "change@3",
        sent_back_with_a_conflict(&world, "change", "plan"),
    ));

    let world = world_with_every_own_version();
    let fix = fix_begun(&world, "one").expect("a fix@4 begun");
    deliver_fix(&world, &fix);
    prompts.push(("fix@4", sent_back_with_a_conflict(&world, "fix", "one")));
    launched(
        &world
            .engine
            .launch(&launch("chore", "two", Some("tidy the lock"))),
    )
    .expect("a chore@4 launched");
    world.settle(&World::id("chore", "two"));
    world.commit("chore/two", &["chore.rs"]);
    prompts.push(("chore@4", sent_back_with_a_conflict(&world, "chore", "two")));

    for version in [4, 5] {
        let world = world_with_own_kinds(version);
        change_at_verify(&world, "plan")
            .unwrap_or_else(|e| panic!("a change@{version} at verify: {e}"));
        archive(&world, "plan");
        prompts.push((
            if version == 4 { "change@4" } else { "change@5" },
            sent_back_with_a_conflict(&world, "change", "plan"),
        ));
    }
    let world = world_with_every_own_version();
    let id = change_6_at_verify(&world, "plan");
    archive(&world, "plan");
    world.commit("main", &["src/lib.rs"]);
    let base = world.git.branch_head(REPOSITORY, "main").expect("the base");
    world.queue.plan_submits(vec![Plan::Conflict(
        vec!["src/lib.rs".into(), "Cargo.lock".into()],
        "src/lib.rs conflicts with main".into(),
    )]);
    settled_to(&world, &id, "main.apply#2/1");
    prompts.push((
        "change@6",
        (chart_opened(&world, "plan", "main.apply#2/1"), base),
    ));
    for (kind, (prompt, base)) in prompts {
        asks_nothing_it_may_not(&prompt);
        for named in [
            "git merge",
            "src/lib.rs, Cargo.lock",
            &base.to_string(),
            "resolve",
            "commit the merge",
            "before anything else",
            "Never rebase",
        ] {
            assert!(
                prompt.contains(named),
                "{kind}'s code or apply prompt names not {named:?}: {prompt}"
            );
        }
        let merge = prompt.find("git merge").expect("the merge");
        let fix = prompt.find("Then fix").expect("the fix");
        assert!(merge < fix, "{kind}: the merge comes after the fix");
    }
}

/// A change place carried to its verify by a flume holding change@3, and
/// the prompts its construct, code and verify were opened with.
fn change_3_rendered() -> (World, PlaceId, [String; 3]) {
    let world = world_with_own_kinds(3);
    let id = change_at_verify(&world, "plan").expect("a change@3 at verify");
    assert_eq!(
        world.held(&id).expect("the place").place.kind.version,
        3,
        "the place's kind"
    );
    let prompts =
        ["construct", "code", "verify"].map(|stage| opened(&world, "change", "plan", stage, 1));
    for prompt in &prompts {
        assert!(!prompt.contains("{{"), "a part left unfilled: {prompt}");
    }
    (world, id, prompts)
}

/// Asserts `prompt`, `stage`'s, names each of `named`; `stage` names its
/// version too, as `change@3's code`.
fn names_each(stage: &str, prompt: &str, named: &[&str]) {
    for named in named {
        assert!(
            prompt.contains(named),
            "{stage} prompt names not {named:?}: {prompt}"
        );
    }
}

#[test]
fn change_3s_construct_prompt_gives_each_task_its_own_check() {
    // change@3's construct prompt rendered for a place asks each task for
    // the narrowest check that shows it done, and rules out a task running
    // the repository's whole checks or a task group's
    // (one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify).
    let (_, _, [construct, _, _]) = change_3_rendered();
    names_each(
        "change@3's construct",
        &construct,
        &[
            "Give each task the narrowest check that shows that task done",
            "one test by name, one package's tests, or a lint of the files the task touches",
            "No task runs the repository's whole checks",
            "no task checks a task group",
            "the task groups are headings for reading",
            "the verify stage runs the repository's whole checks once",
        ],
    );
}

#[test]
fn change_3s_code_prompt_runs_each_tasks_own_check_alone() {
    // change@3's code prompt rendered for a place has its one agent build
    // the whole change, run each task's own check before its tick, and
    // rules out the repository's whole checks and a task group's
    // (one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify);
    // it names no group and no notes, as change@2's does.
    let (_, _, [_, code, _]) = change_3_rendered();
    names_each(
        "change@3's code",
        &code,
        &[
            "You build the whole change, every task of it",
            "Work through its tasks in order, the task groups only headings",
            "run the check it names as it names it",
            "tick the task in the change's tasks file once its check passes",
            "Run no check but a task's own",
            "not the repository's whole checks",
            "not a task group's",
            "tasks ticked",
        ],
    );
    let check = code.find("run the check it names").expect("the check");
    let tick = code.find("tick the task").expect("the tick");
    assert!(check < tick, "the tick comes before the check: {code}");
    for named in ["The notes: ", "repetition", "Group 1"] {
        assert!(
            !code.contains(named),
            "{named:?} in change@3's code: {code}"
        );
    }
}

#[test]
fn change_3s_code_prompt_puts_a_retrys_words_last() {
    // change@3's code prompt rendered for one place without words, and
    // again with its verify's words: the two are equal up to the first
    // character of the words' section, and the second holds the words and
    // asks the fix be recorded as a task naming its own check.
    let (world, id, [_, first, _]) = change_3_rendered();
    let verify = world.held(&id).expect("the place").stages[2]
        .start
        .clone()
        .expect("verify's start");
    let findings = "Task 2.1 is ticked and its test fails.";
    let stopped = world.engine.needs(
        &verify.identity.to_string(),
        &verify.secret.0,
        findings,
        StopKind::FoundWork,
    );
    assert!(stopped.refusal().is_none(), "the stop-short: {stopped:?}");
    world.settle(&id);
    let second = opened(&world, "change", "plan", "code", 2);
    let words = second
        .find("This stage was started again with these words:")
        .expect("the words' section");
    assert_eq!(first, &second[..words], "the prompts up to the words");
    names_each(
        "change@3's code",
        &second[words..],
        &[
            findings,
            "record the fix as a task of the change naming its own check, ticked once that \
             check passes",
        ],
    );
}

#[test]
fn change_3s_verify_prompt_runs_the_whole_checks_once_first() {
    // change@3's verify prompt rendered for a place runs the repository's
    // whole checks once, as the repository's instructions name them, before
    // it checks the specs and the tasks, names their outcome in
    // `verify.md`, and archives the change only where both hold
    // (one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify);
    // it names no tool, serving any host's repository.
    let (_, _, [_, _, verify]) = change_3_rendered();
    names_each(
        "change@3's verify",
        &verify,
        &[
            "First run the repository's whole checks once",
            "as the repository's instructions name them",
            "run them no second time",
            "every requirement and scenario of its specs met, and every task ticked done",
            "verify.md",
            "the whole checks' outcome among it",
            "Where the whole checks pass and the work holds, archive the change",
            "Where the whole checks fail or the work falls short, archive nothing",
            "stop short having found work",
        ],
    );
    let checks = verify.find("whole checks once").expect("the whole checks");
    let specs = verify.find("its specs met").expect("the specs");
    assert!(checks < specs, "the specs checked before the whole checks");
    let lower = verify.to_lowercase();
    for tool in ["sluice", "moon", "cargo", "devenv", "openspec"] {
        assert!(!lower.contains(tool), "change@3's verify names {tool}");
    }
}

/// A change place named `plan` carried to its verify by a flume holding
/// change@5, and the prompts its construct, code and verify were opened
/// with.
fn change_5_rendered() -> (World, PlaceId, [String; 3]) {
    let world = world_with_own_kinds(5);
    let id = change_at_verify(&world, "plan").expect("a change@5 at verify");
    assert_eq!(
        world.held(&id).expect("the place").place.kind.version,
        5,
        "the place's kind"
    );
    let prompts =
        ["construct", "code", "verify"].map(|stage| opened(&world, "change", "plan", stage, 1));
    for prompt in &prompts {
        assert!(!prompt.contains("{{"), "a part left unfilled: {prompt}");
    }
    (world, id, prompts)
}

#[test]
fn change_5s_prompts_name_openspec_alone() {
    // change@5's construct, code and verify rendered for a place named
    // `plan` each name `openspec` and say to run it as the repository's
    // instructions run its tools, and none names another tool, a runner or
    // an agent program's command for OpenSpec.
    let (_, _, prompts) = change_5_rendered();
    for (stage, prompt) in ["construct", "code", "verify"].iter().zip(&prompts) {
        names_each(
            &format!("change@5's {stage}"),
            prompt,
            &[
                "`openspec ",
                "run as the repository's instructions run its tools",
            ],
        );
        let lower = prompt.to_lowercase();
        for tool in ["sluice", "moon", "cargo", "devenv", "/opsx"] {
            assert!(
                !lower.contains(tool),
                "change@5's {stage} names {tool}: {prompt}"
            );
        }
    }
}

#[test]
fn change_5s_prompts_say_their_one_way_to_ask() {
    // change@5's construct, code and verify rendered for a place each
    // hold, after `flume needs`, that an agent that needs an answer stops
    // short with its words and never asks through anything else
    // (flumes-own-kinds-give-their-agents-full-and-one-way-to-ask).
    let (_, _, prompts) = change_5_rendered();
    for (stage, prompt) in ["construct", "code", "verify"].iter().zip(&prompts) {
        let needs = prompt
            .find("flume needs")
            .unwrap_or_else(|| panic!("change@5's {stage} has no way to stop short: {prompt}"));
        let ask = prompt
            .find(ONE_WAY_TO_ASK)
            .unwrap_or_else(|| panic!("change@5's {stage} says not its one way to ask: {prompt}"));
        assert!(
            needs < ask,
            "change@5's {stage}: the one way to ask before its needs"
        );
    }
}

#[test]
fn change_5s_construct_prompt_writes_through_openspec() {
    // change@5's construct prompt rendered for a place named `plan` makes
    // the change with OpenSpec, reads its status and writes each part from
    // its instructions, asks each task for the narrowest check that shows
    // it done, and rules out a task running the repository's whole checks
    // or a task group's
    // (one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify).
    let (_, _, [construct, _, _]) = change_5_rendered();
    names_each(
        "change@5's construct",
        &construct,
        &[
            "`openspec new change plan`",
            "`openspec status --change plan --json`",
            "`openspec instructions <part> --change plan --json`",
            "until it reads the change's planning complete",
            "Give each task the narrowest check that shows that task done",
            "one test by name, one package's tests, or a lint of the files the task touches",
            "No task runs the repository's whole checks",
            "no task checks a task group",
        ],
    );
    let new = construct.find("openspec new change").expect("the new");
    let status = construct.find("openspec status").expect("the status");
    let part = construct
        .find("openspec instructions <part>")
        .expect("the part's instructions");
    assert!(
        new < status && status < part,
        "the change made, its status read and each part written, in that order: {construct}"
    );
}

#[test]
fn change_5s_construct_prompt_commits_once_the_strict_check_passes() {
    // change@5's construct prompt rendered for a place named `plan` names
    // OpenSpec's strict check before the change's commit, and gives its
    // deliverable as the change with its planning complete and passing that
    // check.
    let (_, _, [construct, _, _]) = change_5_rendered();
    names_each(
        "change@5's construct",
        &construct,
        &[
            "`openspec validate plan --strict`",
            "fix the change until it passes",
            "Commit the change on change/plan only once it passes",
            "holds the change with its planning complete and passing `openspec validate plan \
             --strict`",
        ],
    );
    let strict = construct
        .find("openspec validate plan --strict")
        .expect("the strict check");
    let commit = construct.find("Commit the change on").expect("the commit");
    assert!(
        strict < commit,
        "the commit asked before the strict check: {construct}"
    );
}

#[test]
fn change_5s_code_prompt_works_through_the_apply_instructions() {
    // change@5's code prompt rendered for a place named `plan` takes its
    // tasks from OpenSpec's apply instructions, runs each task's own check
    // before its tick at the line the instructions give, holds any other
    // write to the change to the strict check before its commit, and rules
    // out the repository's whole checks and a task group's
    // (one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify).
    let (_, _, [_, code, _]) = change_5_rendered();
    names_each(
        "change@5's code",
        &code,
        &[
            "You build the whole change, every task of it",
            "`openspec instructions apply --change plan --json`",
            "the task groups only headings",
            "run the check it names as it names it",
            "tick the task at the line the instructions give",
            "Run no check but a task's own",
            "not the repository's whole checks",
            "not a task group's",
            "run `openspec validate plan --strict` and commit what you wrote only once it passes",
            "tasks ticked",
        ],
    );
    let apply = code.find("openspec instructions apply").expect("the apply");
    let check = code.find("run the check it names").expect("the check");
    let tick = code.find("tick the task at the line").expect("the tick");
    assert!(
        apply < check && check < tick,
        "the apply instructions read, each task's check run and its tick, in that order: {code}"
    );
    let strict = code
        .find("openspec validate plan --strict")
        .expect("the strict check");
    let commit = code
        .find("commit what you wrote only once it passes")
        .expect("the commit");
    assert!(
        strict < commit,
        "the commit before the strict check: {code}"
    );
    for named in ["The notes: ", "repetition", "Group 1"] {
        assert!(
            !code.contains(named),
            "{named:?} in change@5's code: {code}"
        );
    }
}

/// change@5's code prompt opened without words and then with a verify's
/// `findings`, by the verify stopping short having found work.
fn change_5s_code_sent_back(findings: &str) -> (String, String) {
    let (world, id, [_, first, _]) = change_5_rendered();
    let verify = world.held(&id).expect("the place").stages[2]
        .start
        .clone()
        .expect("verify's start");
    let stopped = world.engine.needs(
        &verify.identity.to_string(),
        &verify.secret.0,
        findings,
        StopKind::FoundWork,
    );
    assert!(stopped.refusal().is_none(), "the stop-short: {stopped:?}");
    world.settle(&id);
    (first, opened(&world, "change", "plan", "code", 2))
}

#[test]
fn change_5s_code_prompt_puts_a_retrys_words_last() {
    // change@5's code prompt rendered for one place without words, and
    // again with its verify's words: the two are equal up to the first
    // character of the words' section, and the second holds the words and
    // asks the fix be recorded as a task naming its own check.
    let findings = "Task 2.1 is ticked and its test fails.";
    let (first, second) = change_5s_code_sent_back(findings);
    let words = second
        .find("This stage was started again with these words:")
        .expect("the words' section");
    assert_eq!(first, &second[..words], "the prompts up to the words");
    names_each(
        "change@5's code",
        &second[words..],
        &[
            findings,
            "record the fix as a task of the change naming its own check, ticked once that \
             check passes",
        ],
    );
}

#[test]
fn change_5s_code_prompt_undoes_an_archive_whole() {
    // change@5's code prompt rendered for a place with a verify's words
    // asks that a change archived on its branch have its archive undone
    // first, in one commit, the change moved back to its directory and
    // every spec the archive wrote returned to what it held before.
    let (_, second) = change_5s_code_sent_back("The archive refused spec flume.");
    let words = second
        .find("This stage was started again with these words:")
        .expect("the words' section");
    let words = &second[words..];
    names_each(
        "change@5's code",
        words,
        &[
            "Where the change has been archived on change/plan, undo its archive first, in one \
             commit",
            "move the change back out of the archive to ",
            "return every spec the archive wrote to what it held before the archive",
        ],
    );
    let undo = words.find("undo its archive first").expect("the undo");
    let fix = words.find("Then fix").expect("the fix");
    assert!(undo < fix, "the fix before the archive's undoing: {words}");
}

#[test]
fn change_5s_verify_prompt_archives_through_openspec() {
    // change@5's verify prompt rendered for a place named `plan` runs the
    // repository's whole checks once before it reads the tasks through
    // OpenSpec's apply instructions and the strict check
    // (one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify),
    // names the whole checks' outcome and OpenSpec's in `verify.md`, and
    // archives by OpenSpec's own archive after the report, never by moving
    // the change or writing its specs itself.
    let (_, _, [_, _, verify]) = change_5_rendered();
    names_each(
        "change@5's verify",
        &verify,
        &[
            "First run the repository's whole checks once",
            "run them no second time",
            "`openspec instructions apply --change plan --json`",
            "`openspec validate plan --strict`",
            "every requirement and scenario of its specs met by the work",
            "verify.md",
            "the whole checks' outcome and OpenSpec's among it",
            "`openspec archive plan --yes`",
            "never by moving the change or writing its specs yourself",
            "the report and every spec it wrote with it",
        ],
    );
    let checks = verify.find("whole checks once").expect("the whole checks");
    let apply = verify
        .find("openspec instructions apply")
        .expect("the apply instructions");
    let strict = verify
        .find("openspec validate plan --strict")
        .expect("the strict check");
    let report = verify.find("verify.md").expect("the report");
    let archive = verify
        .find("openspec archive plan --yes")
        .expect("the archive");
    assert!(
        checks < apply && checks < strict,
        "OpenSpec read before the whole checks: {verify}"
    );
    assert!(report < archive, "the archive before the report: {verify}");
}

#[test]
fn change_5s_verify_prompt_archives_nothing_where_the_archive_refuses() {
    // change@5's verify prompt rendered for a place asks that where the
    // whole checks fail, the work falls short or the archive refuses,
    // nothing be archived and the agent stop short having found work,
    // naming what fails.
    let (_, _, [_, _, verify]) = change_5_rendered();
    names_each(
        "change@5's verify",
        &verify,
        &[
            "Where the whole checks fail, the work falls short or the archive refuses, archive \
             nothing",
            "stop short having found work, naming what fails",
            "so the change goes back to its code stage with your words",
        ],
    );
}

#[test]
fn change_6_is_read_as_a_statechart_kind() {
    // change@6 is change@5 as a statechart kind on `change/` that lands and
    // names no landing fix: one region `main` starting at propose, its
    // stages propose, apply and verify each one agent in `full` from the
    // kind, delivering what change@5's construct, code and verify deliver,
    // each sent back at most three times
    // (each-next-version-of-a-family-kind-is-a-statechart-kind,
    // flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands,
    // flumes-own-kinds-give-their-agents-full-and-one-way-to-ask).
    let six = own("change", 6);
    assert!(six.is_statechart(), "change@6 is no statechart kind");
    assert_eq!(
        (
            six.branch_prefix.as_str(),
            six.lands,
            six.fix.as_deref(),
            six.stages.len()
        ),
        ("change", true, None, 0),
        "change@6's branch, landing, landing fix and simple stages"
    );
    let chart = six.statechart.clone().expect("change@6's statechart");
    assert_eq!(chart.title, "Change");
    let read = Weir
        .read_statechart(&chart, flume_core::atoms::TEMPLATES)
        .expect("change@6's statechart reads back");
    assert_eq!(
        read.chart.regions.keys().collect::<Vec<_>>(),
        vec!["main"],
        "change@6's regions"
    );
    assert_eq!(read.chart.regions["main"].initial, "propose");
    // The fake's change@6 runs the same statechart, so the run-through
    // scenarios over the fake hold the profile's transitions
    // (a-fake-is-proved-by-its-seams-suite-alone).
    let fake = weir_kinds::read_kinds(flume_conformance::fake_harness::CHANGE_6)
        .expect("the fake's change@6 reads");
    let fake = &fake.statecharts["change"].statechart.regions["main"];
    let main = &read.chart.regions["main"];
    assert_eq!(
        main.states.keys().collect::<Vec<_>>(),
        fake.states.keys().collect::<Vec<_>>(),
        "the states of change@6's region main"
    );
    for (name, state) in &main.states {
        assert_eq!(
            (&state.transitions, &state.decision, state.is_final),
            (
                &fake.states[name].transitions,
                &fake.states[name].decision,
                fake.states[name].is_final
            ),
            "change@6's {name} as the fake's"
        );
    }
    let full = Settings {
        mode: Some(ModeSetting::Flume(Mode::Full)),
        ..Settings::default()
    };
    let stages: Vec<(&str, &ChartAgents, &[Deliverable], Option<u32>)> = chart
        .stages
        .iter()
        .map(|(path, stage)| {
            (
                path.as_str(),
                &stage.agents,
                stage.deliverables.as_slice(),
                stage.send_back_limit,
            )
        })
        .collect();
    let one_full = ChartAgents::Entries(vec![full]);
    assert_eq!(
        stages,
        vec![
            (
                "main.apply",
                &one_full,
                &[Deliverable::TasksTicked][..],
                Some(3)
            ),
            (
                "main.propose",
                &one_full,
                &[Deliverable::ChangeWritten][..],
                Some(3)
            ),
            (
                "main.verify",
                &one_full,
                &[Deliverable::ChangeArchived][..],
                Some(3)
            ),
        ],
        "change@6's stages"
    );
    for (path, stage) in &chart.stages {
        let prompt = stage.prompt.as_deref().unwrap_or_default();
        assert!(prompt.contains("{{needs}}"), "{path}'s prompt: {prompt}");
    }
}

#[test]
fn change_7_is_read_as_a_statechart_kind() {
    // change@7 is change@6's statechart at version 7: on `change/`, landing
    // and naming no landing fix, its region `main` starting at propose with
    // change@6's states and transitions, its stages propose, apply and
    // verify each one agent in `full` delivering what change@6's deliver,
    // each sent back at most three times; each of its three prompts as
    // written asks for `{{checks}}` and names no merge queue
    // (flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands,
    // a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once,
    // code-outside-a-profile-names-no-tool).
    let seven = own("change", 7);
    let six = own("change", 6);
    assert!(seven.is_statechart(), "change@7 is no statechart kind");
    assert_eq!(
        (
            seven.branch_prefix.as_str(),
            seven.lands,
            seven.fix.as_deref(),
            seven.stages.len()
        ),
        ("change", true, None, 0),
        "change@7's branch, landing, landing fix and simple stages"
    );
    let chart = seven.statechart.clone().expect("change@7's statechart");
    let sixs = six.statechart.clone().expect("change@6's statechart");
    assert_eq!(chart.title, "Change");
    let read = Weir
        .read_statechart(&chart, flume_core::atoms::TEMPLATES)
        .expect("change@7's statechart reads back");
    let read_six = Weir
        .read_statechart(&sixs, flume_core::atoms::TEMPLATES)
        .expect("change@6's statechart reads back");
    assert_eq!(
        read.chart.regions.keys().collect::<Vec<_>>(),
        vec!["main"],
        "change@7's regions"
    );
    let (main, main_six) = (&read.chart.regions["main"], &read_six.chart.regions["main"]);
    assert_eq!(main.initial, "propose");
    assert_eq!(
        main.states.keys().collect::<Vec<_>>(),
        main_six.states.keys().collect::<Vec<_>>(),
        "the states of change@7's region main"
    );
    for (name, state) in &main.states {
        assert_eq!(
            (&state.transitions, &state.decision, state.is_final),
            (
                &main_six.states[name].transitions,
                &main_six.states[name].decision,
                main_six.states[name].is_final
            ),
            "change@7's {name} as change@6's"
        );
    }
    let full = ChartAgents::Entries(vec![Settings {
        mode: Some(ModeSetting::Flume(Mode::Full)),
        ..Settings::default()
    }]);
    type Staged = (String, ChartAgents, Vec<Deliverable>, Option<u32>);
    let stages = |chart: &KindStatechart| -> Vec<Staged> {
        chart
            .stages
            .iter()
            .map(|(path, stage)| {
                (
                    path.clone(),
                    stage.agents.clone(),
                    stage.deliverables.clone(),
                    stage.send_back_limit,
                )
            })
            .collect()
    };
    assert_eq!(
        stages(&chart),
        vec![
            (
                "main.apply".to_string(),
                full.clone(),
                vec![Deliverable::TasksTicked],
                Some(3)
            ),
            (
                "main.propose".to_string(),
                full.clone(),
                vec![Deliverable::ChangeWritten],
                Some(3)
            ),
            (
                "main.verify".to_string(),
                full,
                vec![Deliverable::ChangeArchived],
                Some(3)
            ),
        ],
        "change@7's stages"
    );
    assert_eq!(
        stages(&chart),
        stages(&sixs),
        "change@7's stages as change@6's"
    );
    for (path, stage) in &chart.stages {
        let prompt = stage.prompt.as_deref().unwrap_or_default();
        assert!(
            prompt.contains("{{checks}}"),
            "change@7's {path} asks not for the checks: {prompt}"
        );
        assert!(
            !prompt.to_lowercase().contains("sluice"),
            "change@7's {path} names sluice: {prompt}"
        );
        assert!(prompt.contains("{{needs}}"), "{path}'s prompt: {prompt}");
    }
}

/// The prompt the session `session` of the change place `name`, a
/// statechart place's `<path>#<entry>/<n>`, was opened with.
fn chart_opened(world: &World, name: &str, session: &str) -> String {
    let id = World::id("change", name);
    world
        .prompt(&id, &World::identity("change", name, session, 1))
        .unwrap_or_else(|| panic!("change {name}'s session {session} did not start"))
}

/// Settles the place until its session `session` is begun and live, a
/// stage boundary of a statechart place taking a few settles.
fn settled_to(world: &World, id: &PlaceId, session: &str) {
    for _ in 0..8 {
        if statecharts::session(world, id, session) == Some((StageState::Begun, true)) {
            return;
        }
        world.settle(id);
    }
    panic!(
        "the session {session} is not begun: {:?}",
        statecharts::regions(world, id)
    );
}

/// The change place `name` launched at `change@6` in `world`, carried to
/// its verify's first session begun: propose writes the change and apply
/// ticks its one task.
fn change_6_at_verify(world: &World, name: &str) -> PlaceId {
    chart_change_at_verify(world, name, "change@6", 6)
}

/// The change place `name` launched as `kind`, `change` or a version of
/// it, and run at `version`, a statechart version, carried to its verify's
/// first session begun: propose writes the change and apply ticks its one
/// task.
fn chart_change_at_verify(world: &World, name: &str, kind: &str, version: u32) -> PlaceId {
    chart_launch_at_verify(world, &launch(kind, name, Some("plan it")), version)
}

/// The change place that `asked` launches, run at `version` and carried to
/// its verify as `chart_change_at_verify` says.
fn chart_launch_at_verify(world: &World, asked: &Launch, version: u32) -> PlaceId {
    let name = asked.name.as_str();
    launched(&world.engine.launch(asked)).expect("a change launched");
    let id = World::id("change", name);
    assert_eq!(
        world.held(&id).expect("the place").place.kind.version,
        version,
        "the place's kind"
    );
    settled_to(world, &id, "main.propose#1/1");
    write_change(world, name);
    settled_to(world, &id, "main.apply#1/1");
    world.tick(&format!("change/{name}"), name, 1, 1);
    settled_to(world, &id, "main.verify#1/1");
    id
}

/// A change place launched at `change@6` and carried to its verify by a
/// flume holding every version of flume's own, and the prompts its
/// propose, apply and verify were opened with, each part filled.
fn change_6_rendered() -> (World, PlaceId, [String; 3]) {
    let world = world_with_every_own_version();
    let id = change_6_at_verify(&world, "plan");
    let prompts = ["main.propose#1/1", "main.apply#1/1", "main.verify#1/1"]
        .map(|session| chart_opened(&world, "plan", session));
    for prompt in &prompts {
        assert!(!prompt.contains("{{"), "a part left unfilled: {prompt}");
    }
    (world, id, prompts)
}

/// standing-prompt's "flume's own kinds": with goals and an intent's words
/// set, propose, verify, a fix and a chore start with both and the brief, and apply, which
/// builds from the change that propose wrote, with neither
/// (a-stage-that-plans-holds-the-context-and-a-stage-that-builds-from-a-plan-holds-the-plan).
#[test]
fn flumes_own_stages_start_with_the_goals_and_the_intent_but_for_apply() {
    let world = world_with_every_own_version();
    let given = |kind: &str, name: &str| Launch {
        goals: Some("Each page is quick.".into()),
        intent: Some("ship".into()),
        intent_brief: Some("Checkout takes under a minute.".into()),
        ..launch(kind, name, Some("do it"))
    };
    chart_launch_at_verify(&world, &given("change", "plan"), newest_own_change(&world));
    for (kind, name) in [("fix", "one"), ("chore", "two")] {
        launched(&world.engine.launch(&given(kind, name))).expect("a launch");
        world.settle(&World::id(kind, name));
    }
    for (kind, name, stage, takes) in [
        ("change", "plan", "main.propose#1/1", true),
        ("change", "plan", "main.apply#1/1", false),
        ("change", "plan", "main.verify#1/1", true),
        ("fix", "one", "code", true),
        ("chore", "two", "code", true),
    ] {
        let identity = World::identity(kind, name, stage, 1);
        let (command, _) = world.terminal.opened(&identity).expect(stage);
        let at = command.args.iter().position(|arg| arg == "--instructions");
        let standing = at.map(|at| command.args[at + 1].as_str());
        let all = "Each page is quick.\n\n---\n\nCheckout takes under a minute.\n\n---\n\ndo it";
        assert_eq!(standing, takes.then_some(all), "{kind}'s {stage}");
        let prompt = world.prompt(&World::id(kind, name), &identity);
        assert_eq!(
            prompt.expect("a prompt").contains("flume intent"),
            takes,
            "whether the prompt of {kind}'s {stage} names flume intent"
        );
    }
}

#[test]
fn change_6s_propose_prompt_checks_the_archive_in_a_scratch_copy() {
    // change@6's propose prompt rendered for a place named `plan`, after
    // OpenSpec's strict check, copies the place's `openspec` folder into a
    // scratch folder outside the place, archives the change there and
    // validates each spec its deltas write as a spec, strictly; it fixes
    // each fault in the place's change, never in the copy or the place's
    // own specs, and commits only once each check passes
    // (open-changes-archive-cleanly,
    // a-change-place-checks-its-specs-as-they-would-archive-before-it-commits-them).
    let (_, _, [propose, _, _]) = change_6_rendered();
    names_each(
        "change@6's propose",
        &propose,
        &[
            "`openspec validate plan --strict`",
            "Copy the place's `openspec` folder whole into a new scratch folder outside the place",
            "`openspec archive plan --yes`",
            "`openspec validate <spec> --type spec --strict` for each spec named by a folder \
             under ",
            "/specs",
            "fix the change at ",
            "never the copy and never the place's own specs",
            "check again in a fresh copy",
            "Commit the change on change/plan only once the strict check and the archive check \
             both pass",
            "archiving cleanly into a copy of the specs",
        ],
    );
    let at = |named: &str| {
        propose
            .find(named)
            .unwrap_or_else(|| panic!("change@6's propose names not {named:?}: {propose}"))
    };
    let order = [
        at("openspec validate plan --strict"),
        at("Copy the place's `openspec` folder"),
        at("openspec archive plan --yes"),
        at("--type spec --strict"),
        at("Commit the change on"),
    ];
    assert!(
        order.windows(2).all(|pair| pair[0] < pair[1]),
        "the strict check, the copy, its archive, each spec's check and the commit, in that \
         order: {propose}"
    );
}

#[test]
fn change_6s_propose_prompt_is_the_agents_alone() {
    // Every part of change@6's propose prompt is filled from flume's own
    // vocabulary, no profile filling a part of the archive check; it names
    // no command of the repository's own and no merge queue's, and propose
    // delivers the change written, as change@5's construct does
    // (code-outside-a-profile-names-no-tool,
    // each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
    let (_, _, [propose, _, _]) = change_6_rendered();
    let lower = propose.to_lowercase();
    for named in ["moon", "sluice", "cargo", "devenv", "/opsx", "{{check}}"] {
        assert!(
            !lower.contains(named),
            "change@6's propose names {named}: {propose}"
        );
    }
    names_each(
        "change@6's propose",
        &propose,
        &["Your deliverable is the change written"],
    );
    let six = own("change", 6);
    let stages = six.statechart.expect("change@6's statechart").stages;
    assert_eq!(
        stages["main.propose"].deliverables,
        vec![Deliverable::ChangeWritten],
        "propose's deliverable"
    );
    assert_eq!(
        stages["main.propose"].deliverables,
        own("change", 5).stages[0].deliverables,
        "propose delivers what change@5's construct does"
    );
}

#[test]
fn change_6s_apply_prompt_checks_the_archive_where_it_writes_specs() {
    // change@6's apply prompt rendered for a place named `plan` works
    // every task as change@5's code does, and wherever its agent writes
    // the change's specs runs OpenSpec's strict check and the same archive
    // check in a scratch copy of the place's `openspec` folder, committing
    // what it wrote only once each passes
    // (a-change-place-checks-its-specs-as-they-would-archive-before-it-commits-them,
    // one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify).
    let (_, _, [_, apply, _]) = change_6_rendered();
    names_each(
        "change@6's apply",
        &apply,
        &[
            "You are the apply stage",
            "You build the whole change, every task of it",
            "`openspec instructions apply --change plan --json`",
            "Run no check but a task's own",
            "`openspec validate plan --strict`",
            "Where what you wrote touches the change's specs",
            "copy the place's `openspec` folder whole into a new scratch folder outside the place",
            "`openspec archive plan --yes`",
            "--type spec --strict` for each spec named by a folder under ",
            "never the copy and never the place's own specs",
            "Commit what you wrote only once each check passes",
            "tasks ticked",
        ],
    );
    let at = |named: &str| {
        apply
            .find(named)
            .unwrap_or_else(|| panic!("change@6's apply names not {named:?}: {apply}"))
    };
    let order = [
        at("openspec validate plan --strict"),
        at("copy the place's `openspec` folder"),
        at("openspec archive plan --yes"),
        at("--type spec --strict"),
        at("Commit what you wrote only once"),
    ];
    assert!(
        order.windows(2).all(|pair| pair[0] < pair[1]),
        "the strict check, the copy, its archive, each spec's check and the commit, in that \
         order: {apply}"
    );
}

#[test]
fn change_6s_apply_prompt_undoes_an_archive_whole() {
    // change@6's apply prompt rendered for a place named `plan` with a
    // verify's words, its verify having stopped short with found work,
    // undoes the change's archive first, in one commit, then fixes what
    // the words name and records the fix as a ticked task naming its own
    // check.
    let findings = "The archive refused spec flume.";
    let (world, id, [_, first, _]) = change_6_rendered();
    statecharts::stops_short(
        &world,
        ("change", "plan"),
        "main.verify#1/1",
        findings,
        StopKind::FoundWork,
    )
    .expect("verify stops short");
    settled_to(&world, &id, "main.apply#2/1");
    let second = chart_opened(&world, "plan", "main.apply#2/1");
    let words = second
        .find("This stage was started again with these words:")
        .expect("the words' section");
    assert_eq!(first, &second[..words], "the prompts up to the words");
    let words = &second[words..];
    names_each(
        "change@6's apply",
        words,
        &[
            findings,
            "Where the change has been archived on change/plan, undo its archive first, in one \
             commit",
            "move the change back out of the archive to ",
            "return every spec the archive wrote to what it held before the archive",
            "record the fix as a task of the change naming its own check, ticked once that \
             check passes",
        ],
    );
    let undo = words.find("undo its archive first").expect("the undo");
    let fix = words.find("Then fix").expect("the fix");
    assert!(undo < fix, "the fix before the archive's undoing: {words}");
}

#[test]
fn change_6s_verify_prompt_archives_or_stops_short() {
    // change@6's verify prompt rendered for a place named `plan` runs the
    // repository's whole checks once, commits `verify.md` in the change's
    // directory, and archives the change by OpenSpec's own archive where
    // the checks pass and the work holds; otherwise it archives nothing
    // and stops short having found work, so the change goes back to apply
    // (one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify).
    let (_, _, [_, _, verify]) = change_6_rendered();
    names_each(
        "change@6's verify",
        &verify,
        &[
            "You are the verify stage",
            "First run the repository's whole checks once",
            "run them no second time",
            "what fails is the apply stage's to fix",
            "/verify.md",
            "`openspec archive plan --yes`",
            "never by moving the change or writing its specs yourself",
            "Where the whole checks fail, the work falls short or the archive refuses, archive \
             nothing",
            "stop short having found work, naming what fails",
            "so the change goes back to its apply stage with your words",
        ],
    );
    assert!(
        !verify.contains("code stage"),
        "change@6's verify names a code stage: {verify}"
    );
    let checks = verify.find("whole checks once").expect("the whole checks");
    let report = verify.find("verify.md").expect("the report");
    let archive = verify
        .find("openspec archive plan --yes")
        .expect("the archive");
    assert!(
        checks < report && report < archive,
        "the whole checks, the report and the archive, in that order: {verify}"
    );
}

/// A change place launched at change@7 by its identity, and carried to
/// its verify by a flume holding every version of flume's own, its
/// repository binding the fake merge queue, and the prompts its propose,
/// apply and verify were opened with, each part filled.
fn change_7_rendered() -> (World, PlaceId, [String; 3]) {
    change_rendered("change@7", 7)
}

/// A change place launched at change@8 by its identity, as
/// `change_7_rendered` carries change@7's.
fn change_8_rendered() -> (World, PlaceId, [String; 3]) {
    change_rendered("change@8", 8)
}

/// A change place launched at change@9 by its identity, as
/// `change_7_rendered` carries change@7's.
fn change_9_rendered() -> (World, PlaceId, [String; 3]) {
    change_rendered("change@9", 9)
}

/// A change place launched at change@10 by its identity, as
/// `change_7_rendered` carries change@7's.
fn change_10_rendered() -> (World, PlaceId, [String; 3]) {
    change_rendered("change@10", 10)
}

/// A change place launched at change@11 by its identity, as
/// `change_7_rendered` carries change@7's.
fn change_11_rendered() -> (World, PlaceId, [String; 3]) {
    change_rendered("change@11", 11)
}

/// A change place launched at change@12 by its identity, as
/// `change_7_rendered` carries change@7's.
fn change_12_rendered() -> (World, PlaceId, [String; 3]) {
    change_rendered("change@12", 12)
}

/// A change place launched at change@13 by its identity, as
/// `change_7_rendered` carries change@7's.
fn change_13_rendered() -> (World, PlaceId, [String; 3]) {
    change_rendered("change@13", 13)
}

/// A change place launched at change@14 by its identity, as
/// `change_7_rendered` carries change@7's.
fn change_14_rendered() -> (World, PlaceId, [String; 3]) {
    change_rendered("change@14", 14)
}

/// A change place launched as `kind`, run at `version`, carried to its
/// verify as `change_7_rendered` says.
fn change_rendered(kind: &str, version: u32) -> (World, PlaceId, [String; 3]) {
    let world = world_with_every_own_version();
    let id = chart_change_at_verify(&world, "plan", kind, version);
    let prompts = ["main.propose#1/1", "main.apply#1/1", "main.verify#1/1"]
        .map(|session| chart_opened(&world, "plan", session));
    for prompt in &prompts {
        assert!(!prompt.contains("{{"), "a part left unfilled: {prompt}");
        // The standing line on a git remote alone names it.
        assert!(
            !prompt
                .replace(STANDING_LINES[2], "")
                .to_lowercase()
                .contains("sluice"),
            "a prompt names sluice: {prompt}"
        );
    }
    (world, id, prompts)
}

/// The fake merge queue's checks for a place on `main`.
const QUEUE_CHECKS: &str = "queue-checks main";

#[test]
fn change_7s_verify_prompt_runs_the_merge_queues_checks_once() {
    // change@7's verify prompt rendered for a place named `plan` on `main`
    // whose repository binds the fake merge queue runs the merge queue's
    // checks, `queue-checks main`, once, with no command after it, and no
    // wider suite or layer of its own choosing; it fixes nothing and runs
    // them no second time, and never asks for the repository's whole
    // checks (a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once).
    let (world, _, [_, _, verify]) = change_7_rendered();
    names_each(
        "change@7's verify",
        &verify,
        &[
            "First run `queue-checks main` once in this place, on change/plan as it stands, \
             with no command after it",
            "the checks the repository names for what the head of change/plan touched against \
             main",
            "Run no wider suite or layer of your own choosing",
            "Fix nothing yourself and run it no second time",
            "what fails is the apply stage's to fix",
        ],
    );
    assert_eq!(
        verify.matches(QUEUE_CHECKS).count(),
        1,
        "the checks named once: {verify}"
    );
    assert!(
        !verify.contains("whole checks"),
        "change@7's verify asks for the whole checks: {verify}"
    );
    assert!(
        world
            .queue
            .log
            .calls()
            .iter()
            .all(|call| !call.contains("checks")),
        "the merge queue was asked for its checks: {:?}",
        world.queue.log.calls()
    );
}

#[test]
fn change_7s_verify_prompt_archives_or_stops_short() {
    // change@7's verify prompt rendered for a place named `plan` commits
    // `verify.md` in the change's directory with the checks' outcome, and
    // archives the change by OpenSpec's own archive where the checks pass
    // and the work holds; otherwise it archives nothing and stops short
    // having found work, so the change goes back to apply, as change@6's
    // verify does (one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify).
    let (_, _, [_, _, verify]) = change_7_rendered();
    names_each(
        "change@7's verify",
        &verify,
        &[
            "You are the verify stage",
            "/verify.md",
            "the checks' outcome and OpenSpec's among it",
            "Where the checks pass and the work holds, archive the change",
            "`openspec archive plan --yes`",
            "never by moving the change or writing its specs yourself",
            "Where the checks fail, the work falls short or the archive refuses, archive nothing",
            "stop short having found work, naming what fails",
            "so the change goes back to its apply stage with your words",
        ],
    );
    let checks = verify.find(QUEUE_CHECKS).expect("the checks");
    let report = verify.find("verify.md").expect("the report");
    let archive = verify
        .find("openspec archive plan --yes")
        .expect("the archive");
    assert!(
        checks < report && report < archive,
        "the checks, the report and the archive, in that order: {verify}"
    );
}

#[test]
fn change_7s_propose_prompt_gives_no_task_the_checks() {
    // change@7's propose prompt rendered for a place named `plan` on `main`
    // whose repository binds the fake merge queue gives each task the
    // narrowest check, one test by name, one package's tests or a lint, no
    // task the merge queue's checks, a suite or a layer, and says verify
    // runs the checks once after every task is done; it keeps change@6's
    // archive check in a scratch copy of the specs
    // (a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once,
    // a-change-place-checks-its-specs-as-they-would-archive-before-it-commits-them).
    let (_, _, [propose, _, _]) = change_7_rendered();
    names_each(
        "change@7's propose",
        &propose,
        &[
            "Give each task the narrowest check that shows that task done",
            "one test by name, one package's tests, or a lint of the files the task touches",
            "No task runs `queue-checks main`, a suite or a layer of the repository's checks",
            "the verify stage runs `queue-checks main` once, after every task is done",
            "Copy the place's `openspec` folder whole into a new scratch folder outside the place",
            "`openspec archive plan --yes`",
            "check again in a fresh copy",
            "Commit the change on change/plan only once the strict check and the archive check \
             both pass",
        ],
    );
    assert!(
        !propose.contains("whole checks"),
        "change@7's propose names the whole checks: {propose}"
    );
}

#[test]
fn change_7s_apply_prompt_runs_only_its_tasks_checks() {
    // change@7's apply prompt rendered for a place named `plan` on `main`
    // whose repository binds the fake merge queue runs each task's own
    // check as the task names it, allows one test by name while its agent
    // codes, runs neither the merge queue's checks nor a suite or layer of
    // its own choosing, and says verify runs the checks once after it
    // (a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once).
    let (_, _, [_, apply, _]) = change_7_rendered();
    names_each(
        "change@7's apply",
        &apply,
        &[
            "run the check it names as it names it",
            "Run no check but a task's own, and while you code one test by name",
            "never `queue-checks main`, a suite or a layer of your own choosing",
            "The verify stage runs `queue-checks main` once, after you",
            "Where what you wrote touches the change's specs",
            "tasks ticked",
        ],
    );
    assert!(
        !apply.contains("whole checks"),
        "change@7's apply names the whole checks: {apply}"
    );
}

#[test]
fn change_7s_apply_prompt_sent_back_merges_and_undoes_an_archive() {
    // change@7's apply prompt rendered for a place named `plan` with a
    // conflict's words merges the base's revision they name first and never
    // rebases, and with a verify's words undoes the change's archive in one
    // commit before the fix, as change@6's apply does.
    let (world, id, [_, first, _]) = change_7_rendered();
    archive(&world, "plan");
    world.commit("main", &["src/lib.rs"]);
    let base = world.git.branch_head(REPOSITORY, "main").expect("the base");
    world.queue.plan_submits(vec![Plan::Conflict(
        vec!["src/lib.rs".into(), "Cargo.lock".into()],
        "src/lib.rs conflicts with main".into(),
    )]);
    settled_to(&world, &id, "main.apply#2/1");
    let conflict = chart_opened(&world, "plan", "main.apply#2/1");
    asks_nothing_it_may_not(&conflict);
    names_each(
        "change@7's apply",
        &conflict,
        &[
            "git merge",
            "src/lib.rs, Cargo.lock",
            &base.to_string(),
            "resolve",
            "commit the merge",
            "before anything else",
            "Never rebase",
            "Where the change has been archived on change/plan, undo its archive first, in one \
             commit",
        ],
    );
    let merge = conflict.find("git merge").expect("the merge");
    let undo = conflict.find("undo its archive first").expect("the undo");
    let fix = conflict.find("Then fix").expect("the fix");
    assert!(
        merge < undo && undo < fix,
        "the merge, the archive undone and the fix, in that order: {conflict}"
    );

    let findings = "The archive refused spec flume.";
    let (world, id, _) = change_7_rendered();
    statecharts::stops_short(
        &world,
        ("change", "plan"),
        "main.verify#1/1",
        findings,
        StopKind::FoundWork,
    )
    .expect("verify stops short");
    settled_to(&world, &id, "main.apply#2/1");
    let second = chart_opened(&world, "plan", "main.apply#2/1");
    let words = second
        .find("This stage was started again with these words:")
        .expect("the words' section");
    assert_eq!(first, &second[..words], "the prompts up to the words");
    let words = &second[words..];
    names_each(
        "change@7's apply",
        words,
        &[
            findings,
            "Where the change has been archived on change/plan, undo its archive first, in one \
             commit",
            "move the change back out of the archive to ",
            "return every spec the archive wrote to what it held before the archive",
            "record the fix as a task of the change naming its own check, ticked once that \
             check passes",
        ],
    );
    let undo = words.find("undo its archive first").expect("the undo");
    let fix = words.find("Then fix").expect("the fix");
    assert!(undo < fix, "the fix before the archive's undoing: {words}");
}

/// That `prompt`, the prompt of `stage`, a stage of change@8 or of a
/// version after it, says after its way to stop short that a question only its caller can settle is a stop that
/// needs an answer, and keeps found work for what `before`, the stage its
/// found work goes back to, settles itself
/// (a-question-for-the-caller-needs-an-answer-and-found-work-is-what-a-stage-before-settles,
/// an-agent-that-needs-an-answer-is-kept-open-for-a-time).
fn asks_its_caller_by_a_stop_that_needs_an_answer(stage: &str, prompt: &str, before: &str) {
    let found =
        format!("stop short having found work only for what the {before} stage settles itself");
    let said = [
        "A question only your caller can settle, a design choice, a ruling or a fact outside \
         the repository, needs an answer",
        "stop short with it as needing an answer, never as found work",
        "The place then waits on its answer, with you kept open for it",
        &format!("Found work goes back to the {before} stage with no answer"),
        &found,
    ];
    names_each(stage, prompt, &said);
    let way = prompt.find("flume needs").expect("the way to stop short");
    let question = prompt.find(said[0]).expect("the question");
    assert!(
        way < question,
        "{stage} says which stop asks before its way to stop short: {prompt}"
    );
}

#[test]
fn change_8s_apply_prompt_asks_its_caller_by_a_stop_that_needs_an_answer() {
    // change@8's apply prompt gives a question only its caller can settle
    // as a stop that needs an answer, the place waiting with its agent kept
    // open, and keeps found work, which goes back to propose with no
    // answer, for what propose settles itself; change@7's, as released,
    // says none of it.
    let (_, _, [_, apply, _]) = change_8_rendered();
    asks_its_caller_by_a_stop_that_needs_an_answer("change@8's apply", &apply, "propose");
    let (_, _, [_, released, _]) = change_7_rendered();
    assert!(
        !released.contains("A question only your caller can settle"),
        "change@7's apply as released: {released}"
    );
}

#[test]
fn change_8s_verify_prompt_asks_its_caller_by_a_stop_that_needs_an_answer() {
    // change@8's verify prompt gives a question only its caller can settle
    // as a stop that needs an answer, and keeps found work, which goes back
    // to apply with no answer, for what apply settles itself; change@7's,
    // as released, says none of it.
    let (_, _, [_, _, verify]) = change_8_rendered();
    asks_its_caller_by_a_stop_that_needs_an_answer("change@8's verify", &verify, "apply");
    let (_, _, [_, _, released]) = change_7_rendered();
    assert!(
        !released.contains("A question only your caller can settle"),
        "change@7's verify as released: {released}"
    );
}

/// That `prompt`, the prompt of `stage`, a stage of change@9, holds the
/// pointer to Boom's proposing-claims skill whole as a paragraph of its own,
/// directly before the paragraph that gives its way to stop short
/// (booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills).
fn points_to_booms_proposing_claims_skill(stage: &str, prompt: &str) {
    let paragraph =
        format!("\n\n{PROPOSING_CLAIMS_SKILL}\n\nIf you cannot go on without an answer");
    assert_eq!(
        prompt.matches(&paragraph).count(),
        1,
        "{stage} points to Boom's skill, as a paragraph of its own, before its way to stop short: {prompt}"
    );
    let pointer = prompt.find(PROPOSING_CLAIMS_SKILL).expect("the pointer");
    let way = prompt.find("flume needs").expect("the way to stop short");
    assert!(
        pointer < way,
        "{stage} points to Boom's skill before its way to stop short: {prompt}"
    );
}

#[test]
fn change_9s_propose_prompt_points_to_booms_proposing_claims_skill() {
    // change@9's propose prompt, rendered for a place launched as
    // change@9, has its agent load and follow Boom's proposing-claims skill
    // before it proposes a claim, and says nothing of its own on which
    // claims Boom holds (a-rule-two-tools-apply-has-one-owner); change@8's,
    // as released, says none of it.
    let (_, _, [propose, _, _]) = change_9_rendered();
    points_to_booms_proposing_claims_skill("change@9's propose", &propose);
    let (_, _, [released, _, _]) = change_8_rendered();
    assert!(
        !released.contains("Before you propose a claim"),
        "change@8's propose as released: {released}"
    );
}

#[test]
fn change_9s_apply_prompt_points_to_booms_proposing_claims_skill() {
    // change@9's apply prompt points to Boom's proposing-claims skill as its
    // propose does, and keeps change@8's question for its caller after its
    // way to stop short; change@8's, as released, points to no skill.
    let (_, _, [_, apply, _]) = change_9_rendered();
    points_to_booms_proposing_claims_skill("change@9's apply", &apply);
    asks_its_caller_by_a_stop_that_needs_an_answer("change@9's apply", &apply, "propose");
    let (_, _, [_, released, _]) = change_8_rendered();
    assert!(
        !released.contains("Before you propose a claim"),
        "change@8's apply as released: {released}"
    );
}

#[test]
fn change_9s_verify_prompt_is_change_8s() {
    // change@9's verify prompt is change@8's rendered for the same place,
    // and points to no skill: verify proposes no claim.
    let (_, _, [_, _, verify]) = change_9_rendered();
    let (_, _, [_, _, eighth]) = change_8_rendered();
    assert_eq!(verify, eighth, "change@9's verify is change@8's");
    assert!(
        !verify.contains("Before you propose a claim"),
        "change@9's verify: {verify}"
    );
}

#[test]
fn a_bare_change_runs_change_8_where_its_lock_records_it() {
    // A repository whose lock records flume/change@8, at the hash of the
    // profile's built-in change@8, runs change@8 for a bare change, its
    // propose and apply pointing to no skill, and change@7 named runs as
    // released, its apply and verify asking no question of their caller
    // (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them,
    // a-kinds-content-matches-its-locks-hash-at-each-launch).
    let world = world_with_every_own_version();
    let hash = Weir
        .flumes_own()
        .into_iter()
        .find(|own| own.identity.spelled == "flume/change@8")
        .map(|own| own.hash)
        .expect("flume holds change@8");
    world
        .kinds
        .set_lock(REPOSITORY, vec![entry("flume", "change", 8, &hash)]);

    let bare = chart_change_at_verify(&world, "plan", "change", 8);
    assert_eq!(
        world.status(&bare).expect("status").identity.as_deref(),
        Some("flume/change@8"),
        "a bare change where the lock records change@8"
    );
    for session in ["main.propose#1/1", "main.apply#1/1"] {
        let prompt = chart_opened(&world, "plan", session);
        assert!(
            !prompt.contains("Before you propose a claim to Boom"),
            "change@8's {session} points to Boom's skill: {prompt}"
        );
    }

    let named = chart_change_at_verify(&world, "seven", "change@7", 7);
    assert_eq!(
        world.status(&named).expect("status").identity.as_deref(),
        Some("flume/change@7"),
        "change@7 named"
    );
    for session in ["main.apply#1/1", "main.verify#1/1"] {
        let prompt = chart_opened(&world, "seven", session);
        assert!(
            !prompt.contains("A question only your caller can settle"),
            "change@7's {session} as released asks its caller: {prompt}"
        );
    }
}

#[test]
fn change_10s_apply_prompt_delivers_all_its_change_names_or_stops_short() {
    // change@10's apply prompt, rendered for a place launched as
    // change@10, has its agent deliver only all that the change names, stop
    // short naming each part it cannot do and what blocks it, and begin
    // its last words `partial:` where the change allows a partial result,
    // as a paragraph of its own directly after the paragraph that names its
    // deliverable; it keeps change@9's pointer to Boom's skill and question
    // for its caller; change@9's, as released, says none of it
    // (a-stage-of-flumes-own-kinds-delivers-all-its-place-names-or-stops-short).
    let (_, _, [_, apply, _]) = change_10_rendered();
    let paragraph = ALL_OR_STOP_SHORT_AT_10.replace("{{name}}", "plan");
    assert_eq!(
        apply
            .matches(&format!(
                "is not yours to do.\n\n{paragraph}\n\n{PROPOSING_CLAIMS_SKILL}\n\n"
            ))
            .count(),
        1,
        "change@10's apply holds the paragraph after its deliverable's: {apply}"
    );
    points_to_booms_proposing_claims_skill("change@10's apply", &apply);
    asks_its_caller_by_a_stop_that_needs_an_answer("change@10's apply", &apply, "propose");
    let (_, _, [_, released, _]) = change_9_rendered();
    assert!(
        !released.contains("Deliver only when"),
        "change@9's apply as released: {released}"
    );
}

#[test]
fn change_10s_propose_and_verify_are_change_9s() {
    // change@10's propose and verify prompts are change@9's rendered for the
    // same place, and hold no paragraph of all or stopping short.
    let (_, _, [propose, _, verify]) = change_10_rendered();
    let (_, _, [ninth_propose, _, ninth_verify]) = change_9_rendered();
    assert_eq!(propose, ninth_propose, "change@10's propose is change@9's");
    assert_eq!(verify, ninth_verify, "change@10's verify is change@9's");
    for prompt in [&propose, &verify] {
        assert!(!prompt.contains("Deliver only when"), "{prompt}");
    }
}

#[test]
fn change_11s_apply_prompt_delivers_all_its_change_names_or_stops_short_with_no_partial_line() {
    // change@11's apply prompt, rendered for a place launched at
    // change@11, holds change@10's paragraph of all or stopping short with no
    // `partial:` line, directly after the paragraph that names its
    // deliverable: a delivery is all its place's name says, never a part of
    // it (the person, 2026-12-18, "It seems unambiguous to me"). It keeps
    // change@10's pointer to Boom's skill and question for its caller.
    let (_, _, [_, apply, _]) = change_11_rendered();
    let paragraph = ALL_OR_STOP_SHORT.replace("{{name}}", "plan");
    assert_eq!(
        apply
            .matches(&format!(
                "is not yours to do.\n\n{paragraph}\n\n{PROPOSING_CLAIMS_SKILL}\n\n"
            ))
            .count(),
        1,
        "change@11's apply holds the paragraph after its deliverable's: {apply}"
    );
    assert!(
        !apply.contains("partial"),
        "change@11's apply lets a delivery carry a part: {apply}"
    );
    points_to_booms_proposing_claims_skill("change@11's apply", &apply);
    asks_its_caller_by_a_stop_that_needs_an_answer("change@11's apply", &apply, "propose");
}

#[test]
fn change_11s_propose_prompt_covers_all_its_change_names_or_stops_short() {
    // change@11's propose prompt, rendered for a place launched at
    // change@11, has its agent write a change whose tasks cover all the change
    // names, as its brief spells it out, and stop short naming each part it
    // cannot cover, as a paragraph of its own directly after the paragraph
    // that names its deliverable and before the pointer to Boom's skill;
    // change@10's, as released, says none of it.
    let (_, _, [propose, _, _]) = change_11_rendered();
    let paragraph = COVER_ALL_OR_STOP_SHORT.replace("{{name}}", "plan");
    assert_eq!(
        propose
            .matches(&format!(
                "and you are quiet.\n\n{paragraph}\n\n{PROPOSING_CLAIMS_SKILL}\n\n"
            ))
            .count(),
        1,
        "change@11's propose holds the paragraph after its deliverable's: {propose}"
    );
    let (_, _, [released, _, _]) = change_10_rendered();
    assert!(
        !released.contains("Write a change whose tasks cover"),
        "change@10's propose as released: {released}"
    );
}

#[test]
fn change_11s_verify_is_change_10s() {
    // change@11's verify prompt is change@10's rendered for the same place.
    let (_, _, [_, _, verify]) = change_11_rendered();
    let (_, _, [_, _, tenth_verify]) = change_10_rendered();
    assert_eq!(verify, tenth_verify, "change@11's verify is change@10's");
}

#[test]
fn change_12s_verify_writes_nothing_inside_the_place_while_the_checks_run() {
    // change@12's verify prompt, rendered for a place named `plan` launched
    // at change@12, holds the paragraph that writes nothing inside the
    // place while the checks run, the report among it, directly after the
    // paragraph that runs the fake merge queue's checks and before the one
    // that writes `verify.md`: the merge queue records a run only where the
    // place holds exactly the head that the run read
    // (a-steps-report-is-written-where-no-gate-reads,
    // a-session-run-is-recorded-only-when-its-worktree-holds-exactly-its-head).
    let (_, _, [_, _, verify]) = change_12_rendered();
    assert_eq!(
        verify
            .matches(&format!(
                "what fails is the apply stage's to fix.\n\n{WRITE_NOTHING_WHILE_THE_CHECKS_RUN}\n\nThen check the work on change/plan"
            ))
            .count(),
        1,
        "change@12's verify holds the paragraph after the checks': {verify}"
    );
    let checks = verify.find(QUEUE_CHECKS).expect("the checks");
    let paragraph = verify
        .find(WRITE_NOTHING_WHILE_THE_CHECKS_RUN)
        .expect("the paragraph");
    let report = verify.find("verify.md").expect("the report");
    assert!(
        checks < paragraph && paragraph < report,
        "the checks, the paragraph and the report, in that order: {verify}"
    );
    let (_, _, [_, _, eleventh_verify]) = change_11_rendered();
    assert!(
        !eleventh_verify.contains("write nothing inside this place"),
        "change@11's verify as released: {eleventh_verify}"
    );
}

#[test]
fn change_12s_propose_and_apply_are_change_11s() {
    // change@12's propose and apply prompts are change@11's rendered for
    // the same place (a-kinds-content-matches-its-locks-hash-at-each-launch).
    let (_, _, [propose, apply, _]) = change_12_rendered();
    let (_, _, [eleventh_propose, eleventh_apply, _]) = change_11_rendered();
    assert_eq!(
        propose, eleventh_propose,
        "change@12's propose is change@11's"
    );
    assert_eq!(apply, eleventh_apply, "change@12's apply is change@11's");
}

#[test]
fn each_stage_that_plans_or_builds_holds_the_brief_and_reads_it_first() {
    // The newest version of each of flume's own kinds says to each stage that
    // plans, or builds with no plan before it, that it starts with the brief,
    // which its context gives, and directly after it has the agent read what
    // the brief names before it writes. A stage that builds from a change gets
    // neither, and one that archives not the paragraph.
    let mut newest: BTreeMap<String, Kind> = BTreeMap::new();
    for kind in own_kinds() {
        let held = newest.get(&kind.name).map_or(0, |held| held.version);
        if kind.version > held {
            newest.insert(kind.name.clone(), kind);
        }
    }
    let mut held = vec![];
    for (name, kind) in &newest {
        let stages: Vec<(String, Vec<Deliverable>, String)> = match &kind.statechart {
            Some(chart) => chart
                .stages
                .iter()
                .map(|(path, stage)| {
                    let prompt = stage.prompt.clone().expect("a prompt");
                    (path.clone(), stage.deliverables.clone(), prompt)
                })
                .collect(),
            None => kind
                .stages
                .iter()
                .map(|stage| {
                    let delivers = stage.deliverables.clone();
                    (stage.name.clone(), delivers, stage.prompt.clone())
                })
                .collect(),
        };
        for (stage, delivers, prompt) in stages {
            if delivers.contains(&Deliverable::ChangeArchived)
                || delivers.contains(&Deliverable::TasksTicked)
            {
                assert!(!prompt.contains(READ_THE_BRIEF), "{stage}: {prompt}");
                continue;
            }
            let named = format!("{name}@{}'s {stage}", kind.version);
            assert!(!prompt.contains("{{brief}}"), "{named}: {prompt}");
            let starts = match name.as_str() {
                "change" => format!("{JUDGES_WITH}\n\n{SUBAGENTS_HOLD_NO_RULE}"),
                _ => BUILDS_WITH.to_string(),
            };
            assert_eq!(
                prompt
                    .matches(&format!("\n\n{starts}\n\n{READ_THE_BRIEF}\n\n"))
                    .count(),
                1,
                "{named} reads what the brief names first: {prompt}"
            );
            held.push(named);
        }
    }
    assert_eq!(
        held,
        ["change@15's main.propose", "chore@4's code", "fix@4's code"],
        "the stages that plan, or build with no plan"
    );
}

/// The kinds-profile spec's scenario "The skills of each stage", the same in the
/// version before each of the newest, and that no earlier version names a skill, a tool, a sub-agent or a plugin.
#[test]
fn the_newest_kinds_name_their_skills_and_tools() {
    for kind in own_kinds() {
        let named = format!("{}@{}", kind.name, kind.version);
        let names = NEWEST
            .iter()
            .chain(&BEFORE_THE_NEWEST)
            .any(|of| *of == named);
        let stages: Vec<(String, Vec<Settings>)> = match &kind.statechart {
            Some(chart) => chart
                .stages
                .iter()
                .map(|(path, stage)| match &stage.agents {
                    ChartAgents::Entries(agents) => (path.clone(), agents.clone()),
                    other => panic!("{named}'s {path}: {other:?}"),
                })
                .collect(),
            None => kind
                .stages
                .iter()
                .map(|stage| (stage.name.clone(), stage.agents.clone()))
                .collect(),
        };
        for (stage, agents) in stages {
            for agent in agents {
                let expected = if names {
                    naming(agent.clone(), skills_of(&stage))
                } else {
                    Settings {
                        skills: None,
                        tools: None,
                        ..agent.clone()
                    }
                };
                assert_eq!(agent, expected, "{named}'s {stage}");
                assert_eq!(agent.subagents, None, "{named}'s {stage}");
                assert_eq!(agent.plugins, None, "{named}'s {stage}");
            }
        }
    }
}

/// Prompts, each with the name of what holds it.
type Prompts = Vec<(String, String)>;

/// The three newest kinds' prompts, each by its version and its stage, as a
/// place's agents get them, and those of the versions before, but for
/// [`BEFORE_THE_NEWEST`], which say all but one line of the same.
fn newest_and_earlier() -> (Prompts, Prompts) {
    let newest = rendered_own(&world_with_every_own_version());
    assert_eq!(newest.len(), 5, "the newest kinds' prompts");
    let mut earlier = vec![];
    for kind in own_kinds() {
        let named = format!("{}@{}", kind.name, kind.version);
        if NEWEST
            .iter()
            .chain(&BEFORE_THE_NEWEST)
            .any(|of| *of == named)
        {
            continue;
        }
        let prompts: Vec<String> = match &kind.statechart {
            Some(chart) => chart
                .stages
                .values()
                .filter_map(|stage| stage.prompt.clone())
                .collect(),
            None => kind
                .stages
                .iter()
                .map(|stage| stage.prompt.clone())
                .collect(),
        };
        earlier.extend(prompts.into_iter().map(|prompt| (named.clone(), prompt)));
    }
    (newest, earlier)
}

/// How many lines of `prompt` are `line`.
fn lines_that_are(prompt: &str, line: &str) -> usize {
    prompt.lines().filter(|each| *each == line).count()
}

/// The kinds-profile spec's scenarios "The four lines" and "The line in
/// propose alone".
#[test]
fn the_newest_prompts_hold_the_standing_lines() {
    let (newest, earlier) = newest_and_earlier();
    for (named, prompt) in &newest {
        for line in STANDING_LINES.into_iter().chain([ABOUT_A_PERSON]) {
            assert_eq!(lines_that_are(prompt, line), 1, "{named}: {line}: {prompt}");
        }
        assert_eq!(
            lines_that_are(prompt, CHANGED_REQUIREMENT),
            usize::from(named == "change@15's propose"),
            "{named}: {prompt}"
        );
    }
    for (named, prompt) in &earlier {
        for line in STANDING_LINES.into_iter().chain([CHANGED_REQUIREMENT]) {
            assert!(!prompt.contains(line), "{named} holds {line}");
        }
    }
}

/// The kinds-profile spec's scenarios "The line on naming rules" and "The
/// line on searching the rules".
#[test]
fn the_newest_prompts_name_and_search_the_rules() {
    let (newest, earlier) = newest_and_earlier();
    for (named, prompt) in &newest {
        let builds = ["chore@4's code", "fix@4's code"];
        for (line, held) in [
            (NAME_THE_RULES, named == "change@15's propose"),
            (SEARCH_THE_RULES, builds.contains(&named.as_str())),
        ] {
            assert_eq!(
                lines_that_are(prompt, line),
                usize::from(held),
                "{named}: {line}: {prompt}"
            );
        }
    }
    for (named, prompt) in &earlier {
        for line in [NAME_THE_RULES, SEARCH_THE_RULES] {
            assert!(!prompt.contains(line), "{named} holds {line}");
        }
    }
}

/// The kinds-profile spec's scenario "The artifacts that the brief names".
#[test]
fn the_newest_verify_opens_each_artifact_that_the_brief_names() {
    let (newest, earlier) = newest_and_earlier();
    for (named, prompt) in newest.iter().chain(&earlier) {
        let held = usize::from(named == "change@15's verify");
        for line in [THE_BRIEF_OF_THE_WORK, OPEN_THE_ARTIFACTS] {
            assert_eq!(lines_that_are(prompt, line), held, "{named}: {prompt}");
        }
    }
}

/// The kinds-profile spec's scenarios "Sent back with words" and "Not sent
/// back". fix@2 and chore@2 keep their place for the words.
#[test]
fn fix_3s_and_chore_3s_code_prompts_put_a_retrys_words_last() {
    const SENT_BACK: &str = "This stage has been sent back to you with these words:";
    let world = world_with_every_own_version();
    for (kind, name) in [("fix", "one"), ("chore", "two")] {
        let id = World::id(kind, name);
        launched(
            &world
                .engine
                .launch(&launch(&format!("{kind}@3"), name, Some("mend it"))),
        )
        .unwrap_or_else(|error| panic!("the {kind} launched: {error}"));
        world.settle(&id);
        let first = opened(&world, kind, name, "code", 1);
        assert!(!first.contains("sent back"), "{kind}@3: {first}");

        world.commit(&format!("{kind}/{name}"), &["src/lib.rs"]);
        world
            .queue
            .plan_submits(vec![Plan::Fail("the lint fails".into())]);
        world.settle(&id);
        let again = opened(&world, kind, name, "code", 2);
        let words = again.find(SENT_BACK).expect("the words' section");
        assert!(again[words..].contains("the lint fails"), "{again}");
        let ask = again.find(ONE_WAY_TO_ASK).expect("the one way to ask");
        assert!(again.find("flume needs").expect("the way to stop short") < words);
        assert!(
            ask < words,
            "{kind}@3's words before its way to ask: {again}"
        );
        assert!(
            again.trim_end().ends_with("Then fix what the words name."),
            "more follows {kind}@3's words: {again}"
        );
        let before = own(kind, 2).stages[0].prompt.clone();
        let words = before.find(SENT_BACK).expect("the words' section");
        assert!(
            words < before.find("{{needs}}").expect("the way to stop short"),
            "{kind}@2's words"
        );
    }
}

/// The kinds-profile spec's scenario "What the change must hold".
#[test]
fn the_newest_propose_writes_all_that_binds_the_work() {
    let (newest, earlier) = newest_and_earlier();
    for (named, prompt) in newest.iter().chain(&earlier) {
        assert_eq!(
            lines_that_are(prompt, THE_CHANGE_HOLDS_ALL),
            usize::from(named == "change@15's propose"),
            "{named}: {prompt}"
        );
    }
}

/// The kinds-profile spec's scenarios "The first prompt of an apply" and
/// "apply rendered with a brief": a change launched with a brief that names a
/// rule starts its apply with the change's path, and with nothing of the
/// brief or of Boom.
#[test]
fn an_apply_starts_with_the_change_alone() {
    const RULE: &str = "a-branchs-history-is-never-rewritten@0123456789ab";
    let brief = format!("plan it\n\nWhat it is for: a calmer page.\n\nRules to keep: {RULE}");
    let world = world_with_every_own_version();
    launched(&world.engine.launch(&launch("change", "plan", Some(&brief))))
        .expect("a change launched");
    let id = World::id("change", "plan");
    settled_to(&world, &id, "main.propose#1/1");
    let propose = chart_opened(&world, "plan", "main.propose#1/1");
    let standing = |stage: &str| {
        let identity = World::identity("change", "plan", stage, 1);
        let (command, _) = world.terminal.opened(&identity).expect("an agent");
        let at = command.args.iter().position(|arg| arg == "--instructions");
        at.map(|at| command.args[at + 1].clone())
    };
    assert_eq!(standing("main.propose#1/1"), Some(brief.clone()));
    assert!(!propose.contains(&brief), "{propose}");
    write_change(&world, "plan");
    settled_to(&world, &id, "main.apply#1/1");
    let apply = chart_opened(&world, "plan", "main.apply#1/1");
    assert_eq!(standing("main.apply#1/1"), None, "what apply starts with");
    assert!(apply.contains("Read the change at plans/plan,"), "{apply}");
    assert_eq!(lines_that_are(&apply, THE_TASKS_SAY_ALL), 1, "{apply}");
    for word in ["plan it", "What it is for", RULE, "Rules to keep"] {
        assert!(!apply.contains(word), "apply holds {word}: {apply}");
    }
    assert!(!apply.to_lowercase().contains("boom"), "{apply}");
    assert_eq!(lines_that_are(&propose, THE_TASKS_SAY_ALL), 0, "{propose}");
    let (_, _, [_, released, _]) = change_13_rendered();
    assert!(!released.contains("plan it"), "{released}");
}

/// The place's propose started again as its second entry, with `words` in its
/// prompt and nobody asked for an answer.
fn propose_mends(world: &World, id: &PlaceId, words: &str) {
    settled_to(world, id, "main.propose#2/1");
    let again = chart_opened(world, "plan", "main.propose#2/1");
    assert!(again.contains(words), "propose's words: {again}");
    let status = world.status(id).expect("status");
    assert_eq!(status.waiting_on, None, "an answer asked for: {status:?}");
}

/// The kinds-profile spec's scenario "A task left open".
#[test]
fn a_task_left_open_starts_propose_again() {
    const OPEN: &str = "task 2 names no colour";
    let world = world_with_every_own_version();
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )
    .expect("a change launched");
    let id = World::id("change", "plan");
    settled_to(&world, &id, "main.propose#1/1");
    write_change(&world, "plan");
    settled_to(&world, &id, "main.apply#1/1");
    statecharts::stops_short(
        &world,
        ("change", "plan"),
        "main.apply#1/1",
        OPEN,
        StopKind::FoundWork,
    )
    .expect("apply stops short");
    propose_mends(&world, &id, OPEN);
}

/// The kinds-profile spec's scenarios "The words of both prompts" and "From
/// verify to propose".
#[test]
fn a_demand_that_no_task_carried_reaches_propose() {
    const DEMAND: &str = "a demand that no task carried: the page says who signed";
    let (world, id, [propose, first, verify]) = change_14_rendered();
    let at = |line: &str| {
        assert_eq!(lines_that_are(&verify, line), 1, "{line}: {verify}");
        verify.find(line).expect("the line")
    };
    assert!(
        at(HOLD_AGAINST_THE_RULES) < at(THE_BRIEF_OF_THE_WORK),
        "{verify}"
    );
    at(A_DEMAND_NO_TASK_CARRIED);
    for prompt in [&propose, &first] {
        assert!(!prompt.contains(HOLD_AGAINST_THE_RULES), "{prompt}");
        assert!(!prompt.contains(HAND_THE_DEMAND_ON), "{prompt}");
    }
    let stops = |session: &str| {
        statecharts::stops_short(
            &world,
            ("change", "plan"),
            session,
            DEMAND,
            StopKind::FoundWork,
        )
        .expect("the stage stops short");
    };
    stops("main.verify#1/1");
    settled_to(&world, &id, "main.apply#2/1");
    let handed = chart_opened(&world, "plan", "main.apply#2/1");
    let words = handed.find(DEMAND).expect("verify's words");
    let hands_on = handed.find(HAND_THE_DEMAND_ON).expect("the handing on");
    assert!(words < hands_on, "{handed}");
    stops("main.apply#2/1");
    propose_mends(&world, &id, DEMAND);
}

#[test]
fn change_14s_propose_prompt_names_the_tests_no_merge_queue_runs() {
    // change@14's propose prompt, rendered for a place named `plan`, has
    // the tasks name the tests of what the change touches where the merge
    // queue runs none, with what it says of each task's check.
    let (_, _, [propose, apply, verify]) = change_14_rendered();
    let checks = propose
        .split("\n\n")
        .find(|paragraph| paragraph.starts_with("Give each task the narrowest check"))
        .expect("the paragraph on a task's check");
    assert!(
        checks.ends_with(NAME_THE_TESTS),
        "the tests the tasks name: {checks}"
    );
    for prompt in [apply, verify] {
        assert!(!prompt.contains(NAME_THE_TESTS), "{prompt}");
    }
}

#[test]
fn change_14s_propose_prompt_asks_for_one_commit() {
    // change@14's propose prompt, rendered for a place named `plan`, asks
    // for one commit that holds the whole change, made once the strict
    // check and the archive check pass, and for one more where the stage is
    // started again with the change committed
    // (flumes-kinds-make-one-commit-for-each-task-with-its-tick).
    let (_, _, [propose, _, _]) = change_14_rendered();
    names_each(
        "change@14's propose",
        &propose,
        &[
            "Commit the change on change/plan only once the strict check and the archive check \
             both pass, in one commit that holds its proposal, specs, design and tasks.",
            "Where you are started again with the change already committed, what you mend is one \
             commit more.",
            "Each commit's message is a Conventional Commit",
        ],
    );
    let strict = propose
        .find("openspec validate plan --strict")
        .expect("the strict check");
    let archive = propose
        .find("openspec archive plan --yes")
        .expect("the archive check");
    let commit = propose.find("in one commit").expect("the commit");
    assert!(
        strict < archive && archive < commit,
        "the strict check, the archive check and the commit, in that order: {propose}"
    );
}

#[test]
fn change_14s_apply_prompt_asks_for_one_commit_for_each_task() {
    // change@14's apply prompt, rendered for a place named `plan`, asks for
    // one commit for each task, with its code, its test and its tick, made
    // before the next task begins, and rules out a commit of a tick, a
    // report or a document alone unless it is all that the task made;
    // change@13's, as released, says only to commit as it goes
    // (flumes-kinds-make-one-commit-for-each-task-with-its-tick,
    // a-branchs-history-is-never-rewritten).
    let (_, _, [_, apply, _]) = change_14_rendered();
    names_each(
        "change@14's apply",
        &apply,
        &[
            "Once a task is ticked, commit it on change/plan in one commit that holds its code, \
             its test and its tick, before you begin the next.",
            "Never commit a tick, a report or a document alone, unless it is all that the task \
             made.",
            "Never squash or amend a commit, and never rebase.",
            "Each commit's message is a Conventional Commit",
            "Commit what you wrote with the task it serves, and only once each check passes.",
        ],
    );
    assert!(
        !apply.contains("Commit as you go"),
        "change@14's apply commits as it goes: {apply}"
    );
    let (_, _, [_, released, _]) = change_13_rendered();
    assert!(
        released.contains("Commit as you go on change/plan."),
        "change@13's apply as released: {released}"
    );
}

#[test]
fn change_14s_apply_prompt_sent_back_commits_its_fix_whole() {
    // change@14's apply prompt, rendered for a place named `plan` with a
    // conflict's words, merges the base's revision they name and commits
    // the merge first, undoes the change's archive in one commit, and
    // commits the fix, its test and its ticked task in one; it never
    // rebases, and asks no submit or push
    // (flumes-kinds-make-one-commit-for-each-task-with-its-tick).
    let (world, id, [_, first, _]) = change_14_rendered();
    archive(&world, "plan");
    world.commit("main", &["src/lib.rs"]);
    let base = world.git.branch_head(REPOSITORY, "main").expect("the base");
    world.queue.plan_submits(vec![Plan::Conflict(
        vec!["src/lib.rs".into(), "Cargo.lock".into()],
        "src/lib.rs conflicts with main".into(),
    )]);
    settled_to(&world, &id, "main.apply#2/1");
    let conflict = chart_opened(&world, "plan", "main.apply#2/1");
    asks_nothing_it_may_not(&conflict);
    let words = conflict
        .find("This stage was started again with these words:")
        .expect("the words' section");
    assert_eq!(first, &conflict[..words], "the prompts up to the words");
    let words = &conflict[words..];
    names_each(
        "change@14's apply",
        words,
        &[
            "src/lib.rs, Cargo.lock",
            &base.to_string(),
            "take that revision in before anything else",
            "commit the merge",
            "Never rebase",
            "undo its archive first, in one commit",
            "record the fix as a task of the change naming its own check, ticked once that \
             check passes, and commit the fix, its test and that task in one commit.",
        ],
    );
    let merge = words.find("commit the merge").expect("the merge");
    let undo = words.find("undo its archive first").expect("the undo");
    let fix = words
        .find("commit the fix, its test and that task")
        .expect("the fix");
    assert!(
        merge < undo && undo < fix,
        "the merge, the archive undone and the fix, in that order: {words}"
    );
}

#[test]
fn change_14s_verify_prompt_asks_for_one_commit() {
    // change@14's verify prompt, rendered for a place named `plan`, leaves
    // its report uncommitted until it knows how the work stands, then asks
    // for one commit: the archive, the report and every spec the archive
    // wrote, or, where the work goes back, the report alone, which the next
    // apply reads on the branch
    // (flumes-kinds-make-one-commit-for-each-task-with-its-tick).
    let (_, _, [_, _, verify]) = change_14_rendered();
    names_each(
        "change@14's verify",
        &verify,
        &[
            "leave it uncommitted until you know which of the two commits below holds it",
            "make one commit on change/plan that holds the archive, the report and every spec \
             the archive wrote. Its message is a Conventional Commit",
            "archive nothing, and commit the report alone on change/plan, its message a \
             Conventional Commit that says what the commit does: stop short having found work",
        ],
    );
    assert!(
        !verify.contains("commit it on change/plan"),
        "change@14's verify commits its report apart: {verify}"
    );
    let report = verify.find("leave it uncommitted").expect("the report");
    let whole = verify.find("make one commit").expect("the one commit");
    let alone = verify
        .find("commit the report alone")
        .expect("the report alone");
    assert!(
        report < whole && whole < alone,
        "the report, the one commit and the report alone, in that order: {verify}"
    );
}

#[test]
fn change_14s_prompts_each_say_a_stage_hands_on_what_it_wrote() {
    // Each of change@14's three prompts, rendered for a place named `plan`,
    // says once, as a paragraph of its own before its way to stop short,
    // that a stage hands on what it wrote and never what its agent
    // remembers; no prompt of change@13, as released, says it.
    let (_, _, prompts) = change_14_rendered();
    for prompt in &prompts {
        assert_eq!(
            prompt.matches(&format!("\n\n{HANDS_ON}\n\n")).count(),
            1,
            "the paragraph on handing on once: {prompt}"
        );
        let hands_on = prompt.find(HANDS_ON).expect("the paragraph");
        let needs = prompt.find("flume needs").expect("the way to stop short");
        assert!(hands_on < needs, "handing on after its needs: {prompt}");
    }
    let (_, _, released) = change_13_rendered();
    for prompt in &released {
        assert!(
            !prompt.contains("A stage hands on what it wrote"),
            "a prompt of change@13 as released: {prompt}"
        );
    }
}

#[test]
fn a_bare_change_runs_change_12_to_14_where_its_lock_records_it() {
    // A repository whose lock records flume/change@12, flume/change@13 or
    // flume/change@14, at the hash of the profile's built-in version, runs
    // that version for a bare change, each session's agent in `full` from its
    // kind and no prompt with what a later version adds: change@14's
    // paragraph on handing on, or change@15's line on a person
    // (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them,
    // a-kinds-content-matches-its-locks-hash-at-each-launch).
    for (version, added) in [(12, HANDS_ON), (13, HANDS_ON), (14, ABOUT_A_PERSON)] {
        let world = world_with_every_own_version();
        let identity = format!("flume/change@{version}");
        let hash = Weir
            .flumes_own()
            .into_iter()
            .find(|own| own.identity.spelled == identity)
            .map(|own| own.hash)
            .unwrap_or_else(|| panic!("flume holds no {identity}"));
        world
            .kinds
            .set_lock(REPOSITORY, vec![entry("flume", "change", version, &hash)]);
        let bare = chart_change_at_verify(&world, "plan", "change", version);
        assert_eq!(
            world.status(&bare).expect("status").identity.as_deref(),
            Some(identity.as_str()),
            "a bare change where the lock records {identity}"
        );
        for session in ["main.propose#1/1", "main.apply#1/1", "main.verify#1/1"] {
            assert_eq!(
                mode_passed(&world, &World::identity("change", "plan", session, 1)).as_deref(),
                Some("all"),
                "{identity}'s {session}'s value passed"
            );
            let prompt = chart_opened(&world, "plan", session);
            assert!(
                !prompt.contains(added),
                "{identity}'s {session} as released: {prompt}"
            );
        }
    }
}

#[test]
fn a_bare_change_runs_change_11_where_its_lock_records_it() {
    // A repository whose lock records flume/change@11, at the hash of the
    // profile's built-in change@11, runs change@11 for a bare change, its
    // verify holding no paragraph that writes nothing inside the place while
    // the checks run
    // (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them,
    // a-kinds-content-matches-its-locks-hash-at-each-launch).
    let world = world_with_every_own_version();
    let hash = Weir
        .flumes_own()
        .into_iter()
        .find(|own| own.identity.spelled == "flume/change@11")
        .map(|own| own.hash)
        .expect("flume holds change@11");
    world
        .kinds
        .set_lock(REPOSITORY, vec![entry("flume", "change", 11, &hash)]);
    let bare = chart_change_at_verify(&world, "plan", "change", 11);
    assert_eq!(
        world.status(&bare).expect("status").identity.as_deref(),
        Some("flume/change@11"),
        "a bare change where the lock records change@11"
    );
    let verify = chart_opened(&world, "plan", "main.verify#1/1");
    assert!(
        !verify.contains(WRITE_NOTHING_WHILE_THE_CHECKS_RUN),
        "change@11's verify holds the paragraph that writes nothing while the checks run: {verify}"
    );
}

#[test]
fn a_bare_change_runs_change_10_where_its_lock_records_it() {
    // A repository whose lock records flume/change@10, at the hash of the
    // profile's built-in change@10, runs change@10 for a bare change, its
    // apply holding the paragraph as released, `partial:` line and all
    // (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them,
    // a-kinds-content-matches-its-locks-hash-at-each-launch).
    let world = world_with_every_own_version();
    let hash = Weir
        .flumes_own()
        .into_iter()
        .find(|own| own.identity.spelled == "flume/change@10")
        .map(|own| own.hash)
        .expect("flume holds change@10");
    world
        .kinds
        .set_lock(REPOSITORY, vec![entry("flume", "change", 10, &hash)]);
    let bare = chart_change_at_verify(&world, "plan", "change", 10);
    assert_eq!(
        world.status(&bare).expect("status").identity.as_deref(),
        Some("flume/change@10"),
        "a bare change where the lock records change@10"
    );
    let apply = chart_opened(&world, "plan", "main.apply#1/1");
    assert!(
        apply.contains(&ALL_OR_STOP_SHORT_AT_10.replace("{{name}}", "plan")),
        "change@10's apply as released: {apply}"
    );
}

#[test]
fn a_bare_change_runs_change_9_where_its_lock_records_it() {
    // A repository whose lock records flume/change@9, at the hash of the
    // profile's built-in change@9, runs change@9 for a bare change, its
    // apply holding no paragraph of all or stopping short
    // (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them,
    // a-kinds-content-matches-its-locks-hash-at-each-launch).
    let world = world_with_every_own_version();
    let hash = Weir
        .flumes_own()
        .into_iter()
        .find(|own| own.identity.spelled == "flume/change@9")
        .map(|own| own.hash)
        .expect("flume holds change@9");
    world
        .kinds
        .set_lock(REPOSITORY, vec![entry("flume", "change", 9, &hash)]);
    let bare = chart_change_at_verify(&world, "plan", "change", 9);
    assert_eq!(
        world.status(&bare).expect("status").identity.as_deref(),
        Some("flume/change@9"),
        "a bare change where the lock records change@9"
    );
    let apply = chart_opened(&world, "plan", "main.apply#1/1");
    assert!(
        !apply.contains("Deliver only when"),
        "change@9's apply holds the paragraph of all or stopping short: {apply}"
    );
}

/// The change place `name` launched at the change flume holds, written as
/// `GROUPS` none ticked, and code's first start begun.
fn change_code_begun(world: &World, name: &str) -> PlaceId {
    launched(
        &world
            .engine
            .launch(&launch("change", name, Some("plan it"))),
    )
    .expect("a change launched");
    let id = World::id("change", name);
    world.settle(&id);
    world.tick_groups(&format!("change/{name}"), name, GROUPS, 0);
    world.settle(&id);
    assert_eq!(world.stage_state(&id, "code"), Some(StageState::Begun));
    id
}

#[test]
fn two_repetitions_prompts_are_equal_up_to_the_group() {
    // change@2's code prompt rendered for group 1 and, by a retry with an
    // answer, for group 2: the texts are equal, byte for byte, up to the
    // first character of the group, and the words come after it
    // (a-repetitions-prompt-differs-from-the-others-only-in-its-last-parts).
    let world = world_with_own_kinds(2);
    let id = change_code_begun(&world, "plan");
    let first = opened(&world, "change", "plan", "code", 1);
    world.tick_groups("change/plan", "plan", GROUPS, 2);
    world.settle(&id);
    let second = world.held(&id).expect("the place").stages[1]
        .start
        .clone()
        .expect("code's second start");
    let stopped = world.engine.needs(
        &second.identity.to_string(),
        &second.secret.0,
        "Which schema does task 2.1 mean?",
        StopKind::NeedsAnswer,
    );
    assert!(stopped.refusal().is_none(), "the stop-short: {stopped:?}");
    world.settle(&id);
    // The asking agent stopped, so the retry starts a fresh agent rather
    // than answering its session
    // (a-retry-runs-the-stage-it-names-afresh-with-its-words).
    let ended = world.engine.stop(&id, false);
    assert!(ended.refusal().is_none(), "the stop: {ended:?}");
    let retried = world.engine.retry(
        &id,
        flume_core::Retry::Stage("code".into()),
        Some("the one in design 3".into()),
        false,
    );
    assert!(retried.refusal().is_none(), "the retry: {retried:?}");
    let third = opened(&world, "change", "plan", "code", 3);

    let one = first.find("Group 1. One").expect("group 1 in the first");
    let two = third.find("Group 2. Two").expect("group 2 in the third");
    assert_eq!(one, two, "where each prompt's group begins");
    assert_eq!(&first[..one], &third[..two], "the prompts up to the group");
    assert!(!first[..one].contains("{{"), "a part left unfilled");
    let answer = third.find("the one in design 3").expect("the answer");
    assert!(answer > two, "the retry's words come before the group");
    assert!(
        first[one..].contains("The notes: ") && first.find("flume needs") < Some(one),
        "the way to stop short before the group, the notes after: {first}"
    );
}

#[test]
fn a_place_launched_at_change_1_keeps_it() {
    // A place launched by a flume holding change@1 alone is settled by one
    // holding change@1 and change@2; it keeps change@1's stages, its code
    // stage one agent for the whole change, and status names change@1
    // (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    let world = world_with_own_kinds(1);
    let id = change_code_begun(&world, "old");
    world.kinds.set_own_packages(Weir.flumes_own());
    world.tick_groups("change/old", "old", GROUPS, 2);
    world.settle(&id);
    let held = world.held(&id).expect("the place");
    assert_eq!(held.place.kind.version, 1, "the place's kind");
    assert!(!held.place.kind.stages[1].repeats, "code repeats");
    assert_eq!(held.stages[1].starts, 1, "code's starts");
    assert_eq!(world.stage_state(&id, "code"), Some(StageState::Begun));
    let status = world.status(&id).expect("status");
    assert_eq!((status.kind.as_str(), status.version), ("change", 1));
    assert_eq!(status.stages[1].group, None, "a group named for change@1");
    world.tick_groups("change/old", "old", GROUPS, 5);
    world.settle(&id);
    world.settle(&id);
    assert_eq!(world.stage_state(&id, "verify"), Some(StageState::Begun));
    assert_eq!(world.held(&id).expect("the place").stages[1].starts, 1);
}

#[test]
fn a_place_launched_at_change_2_keeps_it() {
    // A place launched by a flume holding change@1 and change@2 alone is
    // settled by one holding every version; it keeps change@2's stages, its
    // code stage repeating per task group, and status names change@2
    // (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    let world = World::new();
    world.kinds.set_own(
        own_kinds()
            .into_iter()
            .filter(|kind| kind.name != "change" || kind.version <= 2)
            .collect(),
    );
    let id = change_code_begun(&world, "old");
    world.kinds.set_own_packages(Weir.flumes_own());
    world.tick_groups("change/old", "old", GROUPS, 2);
    world.settle(&id);
    let held = world.held(&id).expect("the place");
    assert_eq!(held.place.kind.version, 2, "the place's kind");
    assert!(held.place.kind.stages[1].repeats, "code repeats not");
    assert_eq!(held.stages[1].starts, 2, "code's starts");
    assert_eq!(world.stage_state(&id, "code"), Some(StageState::Begun));
    let status = world.status(&id).expect("status");
    assert_eq!(
        (
            status.kind.as_str(),
            status.version,
            status.identity.as_deref()
        ),
        ("change", 2, Some("flume/change@2"))
    );
    assert_eq!(
        status.stages[1]
            .group
            .as_ref()
            .map(|group| (group.place, group.of, group.number.clone())),
        Some((2, 3, Some("2".to_string()))),
        "the group status names"
    );
}

#[test]
fn a_place_launched_at_change_3_keeps_it() {
    // A place launched by a flume holding change@1, change@2 and change@3
    // alone is settled by one holding change@4 and change@5 too; it keeps
    // change@3's stages and prompts as its launch read them, its kind
    // giving its agents no mode, and status names change@3
    // (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them). The
    // world's fake agent maps no mode, so a start in change@4's or
    // change@5's `full` would be refused.
    let world = World::new();
    world.kinds.set_own(
        own_kinds()
            .into_iter()
            .filter(|kind| kind.name != "change" || kind.version <= 3)
            .collect(),
    );
    let id = change_code_begun(&world, "old");
    world.kinds.set_own_packages(Weir.flumes_own());
    world.tick_groups("change/old", "old", GROUPS, 5);
    world.settle(&id);
    world.settle(&id);
    assert_eq!(world.stage_state(&id, "verify"), Some(StageState::Begun));
    let held = world.held(&id).expect("the place");
    assert_eq!(held.place.kind.version, 3, "the place's kind");
    let stages = |kind: &Kind| -> Vec<(String, String, Vec<Settings>)> {
        kind.stages
            .iter()
            .map(|stage| {
                (
                    stage.name.clone(),
                    stage.prompt.clone(),
                    stage.agents.clone(),
                )
            })
            .collect()
    };
    assert_eq!(
        stages(&held.place.kind),
        stages(&own("change", 3)),
        "change@3's stages and prompts as its launch read them"
    );
    assert_eq!(held.stages[1].starts, 1, "code's starts");
    for stage in &held.stages {
        if let Some(start) = &stage.start {
            assert_eq!(
                (&start.settings.mode, &start.start_record.mode),
                (&None, &None),
                "{}'s start's mode",
                stage.name
            );
        }
    }
    let verify = opened(&world, "change", "old", "verify", 1);
    assert!(
        !verify.contains("openspec"),
        "change@5's verify opened: {verify}"
    );
    let status = world.status(&id).expect("status");
    assert_eq!(
        (
            status.kind.as_str(),
            status.version,
            status.identity.as_deref()
        ),
        ("change", 3, Some("flume/change@3"))
    );
}

#[test]
fn a_place_launched_at_change_5_keeps_it() {
    // A place launched by a flume holding change@1 to change@5 alone is
    // settled by one holding change@6 too; it keeps change@5's construct,
    // code and verify as its launch read them, no tick of a statechart is
    // made for it, and status names change@5
    // (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them,
    // flume-reads-and-runs-both-kind-formats-side-by-side).
    let world = World::new();
    world.agent.map_mode(Mode::Full, "all");
    world.kinds.set_own_packages(
        Weir.flumes_own()
            .into_iter()
            .filter(|own| own.kind.name != "change" || own.kind.version <= 5)
            .collect(),
    );
    let id = change_code_begun(&world, "old");
    world.kinds.set_own_packages(Weir.flumes_own());
    world.tick_groups("change/old", "old", GROUPS, 5);
    world.settle(&id);
    world.settle(&id);
    assert_eq!(world.stage_state(&id, "verify"), Some(StageState::Begun));
    let held = world.held(&id).expect("the place");
    assert_eq!(held.place.kind.version, 5, "the place's kind");
    assert!(
        held.place.kind.statechart.is_none(),
        "the place's kind is a statechart kind"
    );
    assert!(
        held.chart.is_none(),
        "a statechart was ticked for the place"
    );
    let stages = |kind: &Kind| -> Vec<(String, String, Vec<Settings>)> {
        kind.stages
            .iter()
            .map(|stage| {
                (
                    stage.name.clone(),
                    stage.prompt.clone(),
                    stage.agents.clone(),
                )
            })
            .collect()
    };
    assert_eq!(
        stages(&held.place.kind),
        stages(&own("change", 5)),
        "change@5's construct, code and verify as its launch read them"
    );
    let names: Vec<&str> = held
        .stages
        .iter()
        .map(|stage| stage.name.as_str())
        .collect();
    assert_eq!(names, ["construct", "code", "verify"], "the place's stages");
    assert_eq!(held.stages[1].starts, 1, "code's starts");
    let verify = opened(&world, "change", "old", "verify", 1);
    assert!(
        verify.contains("You are the verify stage")
            && verify.contains("goes back to its code stage"),
        "change@5's verify not opened: {verify}"
    );
    let status = world.status(&id).expect("status");
    assert_eq!(
        (
            status.kind.as_str(),
            status.version,
            status.identity.as_deref()
        ),
        ("change", 5, Some("flume/change@5"))
    );
}

#[test]
fn a_place_launched_at_change_6_keeps_it() {
    // A place launched by a flume holding change@1 to change@6 alone is
    // settled by one holding change@7 too; it keeps change@6's statechart
    // and prompts as its launch read them, its verify asking for the whole
    // checks and not the merge queue's, and status names change@6
    // (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    let world = World::new();
    world.agent.map_mode(Mode::Full, "all");
    world.kinds.set_own_packages(
        Weir.flumes_own()
            .into_iter()
            .filter(|own| own.kind.name != "change" || own.kind.version <= 6)
            .collect(),
    );
    launched(
        &world
            .engine
            .launch(&launch("change", "old", Some("plan it"))),
    )
    .expect("a change launched");
    let id = World::id("change", "old");
    settled_to(&world, &id, "main.propose#1/1");
    world.kinds.set_own_packages(Weir.flumes_own());
    write_change(&world, "old");
    settled_to(&world, &id, "main.apply#1/1");
    world.tick("change/old", "old", 1, 1);
    settled_to(&world, &id, "main.verify#1/1");
    let held = world.held(&id).expect("the place");
    assert_eq!(held.place.kind.version, 6, "the place's kind");
    assert_eq!(
        held.place.kind.statechart,
        own("change", 6).statechart,
        "change@6's statechart and prompts as its launch read them"
    );
    let verify = chart_opened(&world, "old", "main.verify#1/1");
    assert!(
        verify.contains("First run the repository's whole checks once")
            && !verify.contains("queue-checks"),
        "change@6's verify not opened: {verify}"
    );
    let status = world.status(&id).expect("status");
    assert_eq!(
        (
            status.kind.as_str(),
            status.version,
            status.identity.as_deref()
        ),
        ("change", 6, Some("flume/change@6"))
    );
}

/// The package `<name>@<version>` of the source `acme` in `kinds_dir`,
/// read; panics naming why where it could not be.
fn package_at(kinds_dir: &Path, name: &str, version: u32) -> Packaged {
    match Weir.read_package("acme", &kinds_dir.to_string_lossy(), name, version) {
        PackageRead::Read { package } => *package,
        PackageRead::CouldNotRead { reason } => panic!("{name}@{version} not read: {reason}"),
    }
}

/// Why the package `<name>@<version>` of the source `acme` in `kinds_dir`
/// could not be read; panics where it was.
fn package_refused(kinds_dir: &Path, name: &str, version: u32) -> String {
    match Weir.read_package("acme", &kinds_dir.to_string_lossy(), name, version) {
        PackageRead::CouldNotRead { reason } => reason,
        PackageRead::Read { package } => panic!("{name}@{version} read as {package:?}"),
    }
}

/// A statechart kind `<name>` at `version`, its one stage `build` naming
/// `deliverable`, the prompt `prompts/build.md` and `policy`, who ends it.
fn charting(name: &str, version: u32, deliverable: &str, policy: &str) -> String {
    format!(
        "[kinds.{name}]\nversion = {version}\ntitle = \"Chart\"\nbranch = \"{name}\"\nlands = true\n\n\
         [kinds.{name}.regions.stages]\ninitial = \"build\"\n\n\
         [kinds.{name}.regions.stages.states.build]\nmachine = \"stage\"\n\
         params = {{ agents = [{{}}], join = \"all\", deliverables = [\"{deliverable}\"], prompt = \"prompts/build.md\", policy = \"{policy}\" }}\n\
         transitions = [{{ when = {{ final = \"passed\" }}, to = \"passed\" }}, {{ when = {{ final = \"stopped\" }}, to = \"passed\" }}]\n\n\
         [kinds.{name}.regions.stages.states.passed]\nfinal = true\n"
    )
}

#[test]
fn a_statechart_kinds_package_is_read_with_its_statechart() {
    // `a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself`:
    // a package holds a kind in either format, so a package whose one kind
    // is a statechart kind reads with its statechart and each state's
    // stage, its prompt read from within the package.
    let scratch = Scratch::new("packaged-statechart");
    let kinds_dir = scratch.path("kinds/acme");
    write_package(
        &kinds_dir,
        "chart@1",
        &charting("chart", 1, "commits", "auto"),
        &[("prompts/build.md", "Build. {{brief}}")],
    );
    let package = match Weir.read_package("acme", &kinds_dir.to_string_lossy(), "chart", 1) {
        PackageRead::Read { package } => package,
        PackageRead::CouldNotRead { reason } => panic!("chart@1 could not be read: {reason}"),
    };
    assert_eq!(
        (package.kind.name.as_str(), package.kind.version),
        ("chart", 1)
    );
    let chart = package.kind.statechart.expect("chart@1's statechart");
    let build = &chart.stages["stages.build"];
    assert_eq!(build.deliverables, vec![Deliverable::Commits]);
    assert_eq!(build.prompt.as_deref(), Some("Build. {{brief}}"));
}

#[test]
fn a_claims_deliverable_of_a_statechart() {
    // `each-deliverable-is-one-of-seven-forms-read-where-it-lives`. A person
    // answers claims, so the stage is manual
    // (a-stages-end-takes-the-policy-auto-or-manual).
    let scratch = Scratch::new("packaged-claims");
    let kinds_dir = scratch.path("kinds/acme");
    write_package(
        &kinds_dir,
        "chart@1",
        &charting("chart", 1, "claims", "manual"),
        &[("prompts/build.md", "Propose. {{brief}}")],
    );
    let package = match Weir.read_package("acme", &kinds_dir.to_string_lossy(), "chart", 1) {
        PackageRead::Read { package } => package,
        PackageRead::CouldNotRead { reason } => panic!("chart@1 could not be read: {reason}"),
    };
    let chart = package.kind.statechart.expect("chart@1's statechart");
    assert_eq!(
        chart.stages["stages.build"].deliverables,
        vec![Deliverable::Claims]
    );
}

#[test]
fn a_packages_hash_wherever_it_lies() {
    // One package copied to two directories, one reached through a link,
    // reads the same kind at the same hash, and a byte of one prompt moves
    // its hash (a-packages-content-hash-is-one-function).
    let scratch = Scratch::new("hash-wherever");
    let here = scratch.path("here/kinds");
    let there = scratch.path("there/kinds");
    for kinds_dir in [&here, &there] {
        write_package(
            kinds_dir,
            "review@1",
            &reviewing("review", 1, ""),
            &[("prompts/code.md", "Review {{brief}}.\n")],
        );
    }
    let linked = scratch.path("linked");
    std::os::unix::fs::symlink(scratch.path("there"), &linked).unwrap();
    let first = package_at(&here, "review", 1);
    let second = package_at(&linked.join("kinds"), "review", 1);
    assert_eq!(
        (&first.identity, &first.kind, &first.hash),
        (&second.identity, &second.kind, &second.hash),
        "one package in two places"
    );
    assert_eq!(
        (first.dir.as_deref(), second.dir.as_deref()),
        (
            here.join("review@1").to_str(),
            linked.join("kinds/review@1").to_str()
        ),
        "each package's directory as read"
    );
    assert_eq!(first.identity.spelled, "acme/review@1");
    assert_eq!(first.kind.stages[0].prompt, "Review {{brief}}.\n");
    assert_eq!(first.hash.len(), "sha256:".len() + 64, "{}", first.hash);
    std::fs::write(here.join("review@1/prompts/code.md"), "Review {{brief}}!\n").unwrap();
    let edited = package_at(&here, "review", 1);
    assert_ne!(edited.hash, first.hash, "a prompt's byte changed its hash");
    assert_eq!(edited.kind.stages[0].prompt, "Review {{brief}}!\n");
    assert_eq!(package_at(&linked.join("kinds"), "review", 1), second);
}

#[test]
fn a_packages_kind_names_its_landing_fix() {
    // A package's landing fix: the package's kind is mapped by the same
    // reader as a repository's, naming the kind of its fixes and its bound
    // (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
    let scratch = Scratch::new("package-landing-fix");
    let kinds_dir = scratch.path("kinds");
    write_package(
        &kinds_dir,
        "train@1",
        "[kinds.train]\nversion = 1\nbranch = \"train\"\nlands = true\nstages = []\n\
         landing_fix = \"flume/fix@1\"\nmax_landing_fixes = 1\n",
        &[],
    );
    let package = package_at(&kinds_dir, "train", 1);
    assert_eq!(package.identity.spelled, "acme/train@1");
    assert_eq!(
        (package.kind.fix.as_deref(), package.kind.fix_limit),
        (Some("flume/fix@1"), Some(1)),
        "the package's landing fix and its bound"
    );
}

#[test]
fn a_sources_listing() {
    // The directories holding a `kind.toml` under a name weir reads as
    // `<name>@<version>`, and no other entry.
    let scratch = Scratch::new("listing");
    let kinds_dir = scratch.path("kinds/acme");
    for version in [2, 1] {
        write_package(
            &kinds_dir,
            &format!("review@{version}"),
            &reviewing("review", version, ""),
            &[("prompts/code.md", "{{brief}}")],
        );
    }
    std::fs::create_dir_all(kinds_dir.join("notes")).unwrap();
    std::fs::create_dir_all(kinds_dir.join("lint@x")).unwrap();
    std::fs::write(kinds_dir.join("lint@x/README"), "no kind").unwrap();
    std::fs::create_dir_all(kinds_dir.join("lint@1/prompts")).unwrap();
    std::fs::write(kinds_dir.join("lint@1/prompts/code.md"), "{{brief}}").unwrap();
    std::fs::write(kinds_dir.join("fmt@1"), "a file, which is no package").unwrap();
    let read = Weir.read_source("acme", &kinds_dir.to_string_lossy());
    assert_eq!(
        read,
        SourceRead::Read {
            kinds: vec![
                kinds::identity_of("acme", "review", 1),
                kinds::identity_of("acme", "review", 2),
            ],
        }
    );
    let SourceRead::CouldNotRead { reason } =
        Weir.read_source("acme", &scratch.path("kinds/beta").to_string_lossy())
    else {
        panic!("a directory that does not exist read");
    };
    assert!(
        reason.contains("kinds/beta") && reason.contains("does not exist"),
        "{reason}"
    );
}

#[test]
fn the_repositorys_lock_at_a_revision() {
    // `.config/flume.lock` at each revision as git gives it, none at a
    // revision that holds none.
    let change = Weir
        .flumes_own()
        .into_iter()
        .find(|own| own.identity.spelled == "flume/change@1")
        .expect("flume's own change@1");
    let repository = Repository::new("lock-revisions");
    let before = Revision::new(repository.head());
    let recorded = vec![entry("flume", "change", 1, &change.hash)];
    repository.write(LOCK, &spelled_lock(&recorded));
    let locked = Revision::new(repository.commit("change@1 locked"));
    repository.write(LOCK, "");
    let emptied = Revision::new(repository.commit("the lock emptied"));
    std::fs::write(repository.dir.join(LOCK), "not a lock [").unwrap();
    let name = repository.name();
    assert_eq!(
        Weir.read_lock_at(&name, &locked),
        LockRead::Read { entries: recorded }
    );
    assert_eq!(
        Weir.read_lock_at(&name, &emptied),
        LockRead::Read { entries: vec![] }
    );
    assert_eq!(Weir.read_lock_at(&name, &before), LockRead::None);
}

#[test]
fn a_lock_written_and_read_back() {
    // A lock of acme/review@1 and acme/review@2 written and read as
    // written, a lock beside nothing left, and a write that fails leaving
    // the file as it was
    // (a-lock-of-kinds-records-each-identity-once-with-its-hash).
    let scratch = Scratch::new("lock-written");
    let path = scratch.path("flume/flume.lock");
    let file = path.to_string_lossy().into_owned();
    let written = vec![
        entry("acme", "review", 1, &kinds::hash_of('1')),
        entry("acme", "review", 2, &kinds::hash_of('2')),
    ];
    Weir.write_lock(&file, &written).expect("the lock written");
    assert_eq!(
        Weir.read_lock_file(&file),
        LockRead::Read {
            entries: written.clone()
        }
    );
    let beside: Vec<_> = std::fs::read_dir(scratch.path("flume"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(
        beside,
        ["flume.lock"],
        "what the write left beside the lock"
    );
    let text = std::fs::read_to_string(&path).unwrap();
    let dir = scratch.path("flume");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
    let failed = Weir.write_lock(&file, &written[..1]);
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
    let reason = failed.expect_err("a write into a directory that takes none");
    assert!(reason.contains(&file), "{reason}");
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        text,
        "the lock moved"
    );
    let twice = vec![
        written[0].clone(),
        entry("acme", "review", 1, &kinds::hash_of('3')),
    ];
    let reason = Weir
        .write_lock(&file, &twice)
        .expect_err("one identity at two hashes");
    assert!(reason.contains("acme/review@1"), "{reason}");
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        text,
        "the lock moved"
    );
}

#[test]
fn flumes_own_as_packages() {
    // Each version of flume's own a package at its identity, with its
    // hash.
    let own: Vec<(String, usize)> = Weir
        .flumes_own()
        .into_iter()
        .map(|own| {
            assert!(own.hash.starts_with("sha256:"), "{}", own.hash);
            (own.identity.spelled, own.hash.len())
        })
        .collect();
    let length = "sha256:".len() + 64;
    assert_eq!(
        own,
        [
            ("flume/change@1".to_string(), length),
            ("flume/change@2".to_string(), length),
            ("flume/change@3".to_string(), length),
            ("flume/change@4".to_string(), length),
            ("flume/change@5".to_string(), length),
            ("flume/change@6".to_string(), length),
            ("flume/change@7".to_string(), length),
            ("flume/change@8".to_string(), length),
            ("flume/change@9".to_string(), length),
            ("flume/change@10".to_string(), length),
            ("flume/change@11".to_string(), length),
            ("flume/change@12".to_string(), length),
            ("flume/change@13".to_string(), length),
            ("flume/change@14".to_string(), length),
            ("flume/change@15".to_string(), length),
            ("flume/chore@1".to_string(), length),
            ("flume/chore@2".to_string(), length),
            ("flume/chore@3".to_string(), length),
            ("flume/chore@4".to_string(), length),
            ("flume/fix@1".to_string(), length),
            ("flume/fix@2".to_string(), length),
            ("flume/fix@3".to_string(), length),
            ("flume/fix@4".to_string(), length),
        ]
    );
}

#[test]
fn a_package_at_another_identity_is_refused_naming_both_versions() {
    // acme's `review@2/kind.toml` declaring review at version 1.
    let scratch = Scratch::new("another-identity");
    let kinds_dir = scratch.path("kinds/acme");
    write_package(
        &kinds_dir,
        "review@2",
        &reviewing("review", 1, ""),
        &[("prompts/code.md", "{{brief}}")],
    );
    let reason = package_refused(&kinds_dir, "review", 2);
    for named in ["acme/review@1", "acme/review@2", "kinds.review.version"] {
        assert!(reason.contains(named), "{named} not in: {reason}");
    }
    let reason = package_refused(&kinds_dir, "review", 3);
    assert!(
        reason.contains("review@3") && reason.contains("does not exist"),
        "{reason}"
    );
}

#[test]
fn a_part_outside_the_package_an_environment_and_a_program_by_a_location() {
    // Standing instructions at `../shared/standing.md`, an agents table's
    // `env`, and a program named by its path, each refusing the package
    // naming the field
    // (a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself,
    // a-kind-names-nothing-a-host-owns).
    let scratch = Scratch::new("outside");
    let kinds_dir = scratch.path("kinds/acme");
    std::fs::create_dir_all(kinds_dir.join("shared")).unwrap();
    std::fs::write(kinds_dir.join("shared/standing.md"), "Stand.").unwrap();
    let code = [("prompts/code.md", "{{brief}}")];
    write_package(
        &kinds_dir,
        "review@1",
        &reviewing("review", 1, "standing = \"../shared/standing.md\"\n"),
        &code,
    );
    write_package(
        &kinds_dir,
        "lint@1",
        &format!(
            "{}\n[kinds.lint.agents]\nenv = {{ A = \"b\" }}\n",
            reviewing("lint", 1, "")
        ),
        &code,
    );
    write_package(
        &kinds_dir,
        "fmt@1",
        &reviewing("fmt", 1, "").replace(
            "agents = [{}]",
            "agents = [{ program = \"/opt/agents/bin/agent\" }]",
        ),
        &code,
    );
    let reason = package_refused(&kinds_dir, "review", 1);
    assert!(
        reason.contains("acme/review@1")
            && reason.contains("kinds.review.stages[0].standing")
            && reason.contains("../shared/standing.md"),
        "{reason}"
    );
    let reason = package_refused(&kinds_dir, "lint", 1);
    assert!(
        reason.contains("acme/lint@1") && reason.contains("kinds.lint.agents.env"),
        "{reason}"
    );
    let reason = package_refused(&kinds_dir, "fmt", 1);
    assert!(
        reason.contains("kinds.fmt.stages[0].agents[0].program")
            && reason.contains("/opt/agents/bin/agent"),
        "{reason}"
    );
}

#[test]
fn a_packages_settings_file_is_read_within_it_and_never_outside() {
    // A host's source's package names its program's settings file by a
    // path within it, read there
    // (a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself);
    // one by
    // `..` or by an absolute path refuses the package naming the field and
    // the path, and one through a link is refused by weir's reader, which
    // takes no link into a package.
    let scratch = Scratch::new("package-own");
    let kinds_dir = scratch.path("kinds/acme");
    std::fs::create_dir_all(kinds_dir.join("shared")).unwrap();
    let outside = kinds_dir.join("shared/claude.json");
    std::fs::write(&outside, "{ \"tui\": \"outside\" }").unwrap();
    let code = [("prompts/code.md", "{{brief}}")];
    let naming = |name: &str, file: &str| {
        format!(
            "{}\n[kinds.{name}.agents.programs.claude]\nfile = \"{file}\"\n",
            reviewing(name, 1, "")
        )
    };
    write_package(
        &kinds_dir,
        "review@1",
        &naming("review", "claude.json"),
        &[code[0], ("claude.json", "{ \"tui\": \"fullscreen\" }")],
    );
    write_package(
        &kinds_dir,
        "up@1",
        &naming("up", "../shared/claude.json"),
        &code,
    );
    let absolute = outside.display().to_string();
    write_package(&kinds_dir, "abs@1", &naming("abs", &absolute), &code);
    write_package(
        &kinds_dir,
        "linked@1",
        &naming("linked", "claude.json"),
        &code,
    );
    std::os::unix::fs::symlink(&outside, kinds_dir.join("linked@1/claude.json")).unwrap();
    let package = package_at(&kinds_dir, "review", 1);
    let named = package.kind.agents.every_stage.programs["claude"]
        .file
        .clone()
        .expect("the file");
    assert_eq!(named.written, "claude.json");
    assert_eq!(named.keys["tui"], serde_json::json!("fullscreen"));
    for (name, path) in [("up", "../shared/claude.json"), ("abs", absolute.as_str())] {
        let reason = package_refused(&kinds_dir, name, 1);
        assert!(
            reason.contains(&format!("kinds.{name}.agents.programs.claude.file"))
                && reason.contains(&format!("{path} lies outside the package"))
                && !reason.contains("outside\\\""),
            "{name}: {reason}"
        );
    }
    let reason = package_refused(&kinds_dir, "linked", 1);
    assert!(
        reason.contains("claude.json") && reason.contains("symbolic link"),
        "{reason}"
    );
}

/// The persona kind of weir's kind format, its test stage's rule flume's
/// `every-file`, with a prompt beside each stage's parameters under
/// `prompts/`.
const PERSONA: &str = r#"[kinds.persona]
version = 1
title = "Persona test"
branch = "persona"
lands = true

[kinds.persona.regions.stages]
initial = "build"

[kinds.persona.regions.stages.states.build]
machine = "stage"
params = { agents = [{ model = "opus" }], join = "all", on_fail = "build", max_send_backs = 2, deliverables = ["commits"], prompt = "prompts/build.md" }
transitions = [
  { when = { final = "passed" }, to = "test" },
  { when = { final = "stopped" }, to = "stopped" },
]

[kinds.persona.regions.stages.states.test]
machine = "stage"
params = { agents = { rule = "every-file", pattern = "personas/*.md" }, join = "all", on_fail = "build", max_send_backs = 2, deliverables = ["committed:tests/personas.md"], prompt = "prompts/test.md" }
transitions = [
  { when = { final = "passed" }, to = "passed" },
  { when = { final = "sent-back" }, to = "build" },
  { when = { final = "stopped" }, to = "stopped" },
]

[kinds.persona.regions.stages.states.passed]
final = true

[kinds.persona.regions.stages.states.stopped]
decision = { kind = "stalled", answers = ["retry", "drop"] }
transitions = [
  { when = { response = "retry" }, to = "build" },
  { when = { response = "drop" }, to = "dropped" },
]

[kinds.persona.regions.stages.states.dropped]
final = true
"#;

/// A scratch repository declaring persona beside a simple kind, `bump`,
/// with each prompt beside the declaration
/// (flume-reads-and-runs-both-kind-formats-side-by-side).
fn declaring_persona(name: &str) -> (Repository, Revision) {
    let repository = Repository::new(name);
    repository.write(
        DECLARATION,
        &format!(
            "{PERSONA}\n[kinds.bump]\n\n[[kinds.bump.stages]]\nname = \"code\"\nprompt = \"prompts/build.md\"\ndeliverables = [\"commits\"]\nagents = [{{}}]\n"
        ),
    );
    repository.write(".config/prompts/build.md", "Build the personas. {{brief}}");
    repository.write(".config/prompts/test.md", "Test {{file}}.");
    let revision = Revision::new(repository.commit("persona beside bump"));
    (repository, revision)
}

#[test]
fn the_stage_template_names_the_atoms_flume_binds() {
    // The stage template is a statechart kind in weir's format, `stage`,
    // final at passed, sent-back and stopped, which reads and runs only
    // the template's atoms flume binds
    // (a-statechart-kind-composes-the-templates-rules-and-atoms-flume-binds).
    use flume_core::atoms;
    let declaration =
        weir_kinds::read_kinds(atoms::STAGE_TEMPLATE).expect("the stage template reads");
    assert!(declaration.kinds.is_empty(), "{:?}", declaration.kinds);
    assert_eq!(
        declaration.statecharts.keys().collect::<Vec<_>>(),
        vec![atoms::TEMPLATE]
    );
    let template = &declaration.statecharts[atoms::TEMPLATE].statechart;
    let run = &template.regions[atoms::TEMPLATE_REGION];
    assert_eq!(run.initial, "working");
    let finals: Vec<&str> = run
        .states
        .iter()
        .filter(|(_, state)| state.is_final)
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(
        finals,
        vec![atoms::PASSED, atoms::SENT_BACK, atoms::STOPPED]
    );
    let names = weir_kinds::weir_engine::names(template);
    assert_eq!(
        names
            .evidence
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec![atoms::STAGE_END]
    );
    assert_eq!(
        names.effects.iter().map(String::as_str).collect::<Vec<_>>(),
        vec![atoms::START_SESSIONS]
    );
    assert!(names.machines.is_empty(), "{:?}", names.machines);
    assert!(atoms::TEMPLATE_EVIDENCE.contains(&atoms::STAGE_STARTED));
}

#[test]
fn a_held_statechart_reads_back_the_same() {
    // Read back twice: persona's held text and the templates' text read
    // back give the same statechart each time, the one read-kinds gave at
    // the launch, and the templates `stage` and `command`. The stage
    // template's text alone: a place held before flume bound `command`
    // reads back with the template `stage` alone, and the same statechart.
    // A text holding no statechart kind is refused naming why
    // (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    let (repository, revision) = declaring_persona("persona-back");
    let KindsRead::Read { kinds, .. } = Weir.read_kinds(&repository.name(), &revision) else {
        panic!("persona did not read");
    };
    let held = kinds[1].statechart.clone().expect("persona's statechart");
    let templates = flume_core::atoms::TEMPLATES;
    let first = Weir.read_statechart(&held, templates).expect("read back");
    let second = Weir
        .read_statechart(&held, templates)
        .expect("read back again");
    assert_eq!(first, second, "the same texts give the same statechart");
    let launched = weir_kinds::read_kinds(PERSONA).expect("persona reads");
    assert_eq!(first.chart, launched.statecharts["persona"].statechart);
    assert_eq!(
        first.templates.keys().collect::<Vec<_>>(),
        vec!["command", "stage"]
    );
    let template = flume_core::atoms::STAGE_TEMPLATE;
    let alone = Weir
        .read_statechart(&held, template)
        .expect("read back with the stage template alone");
    assert_eq!(alone.chart, first.chart, "the same statechart");
    assert_eq!(alone.templates.keys().collect::<Vec<_>>(), vec!["stage"]);
    assert_eq!(alone.templates["stage"], first.templates["stage"]);
    let words = Weir
        .read_statechart(&held, "[kinds.bump]\nstages = []\nlands = true\n")
        .expect_err("a template that is no statechart kind read");
    assert!(words.contains("templates"), "{words}");
    let unreadable = KindStatechart {
        text: "[kinds.persona".into(),
        ..held
    };
    let words = Weir
        .read_statechart(&unreadable, template)
        .expect_err("an unreadable held text read");
    assert!(words.contains("Persona test"), "{words}");
}

/// update@1's declaration: its state `main.move` runs the command
/// template with `command`, as written, and its `main.fix` the stage
/// template with one agent.
fn updating(command: &str) -> String {
    format!(
        "[kinds.update]\nversion = 1\ntitle = \"An update's move\"\nbranch = \"update\"\nlands = true\n\n\
         [kinds.update.regions.main]\ninitial = \"move\"\n\n\
         [kinds.update.regions.main.states.move]\nmachine = \"command\"\n\
         params = {{ command = {command}, max_send_backs = 1 }}\n\
         transitions = [{{ when = {{ final = \"passed\" }}, to = \"passed\" }}, {{ when = {{ final = \"failed\" }}, to = \"fix\" }}]\n\n\
         [kinds.update.regions.main.states.fix]\nmachine = \"stage\"\n\
         params = {{ agents = [{{}}], deliverables = [\"commits\"], prompt = \"prompts/fix.md\" }}\n\
         transitions = [{{ when = {{ final = \"passed\" }}, to = \"passed\" }}]\n\n\
         [kinds.update.regions.main.states.passed]\nfinal = true\n"
    )
}

#[test]
fn a_command_stages_program_is_read_beside_its_declaration() {
    // A command stage's command read through weir's crate, beside its
    // declaration
    // (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
    let path = "kinds.update.regions.main.states.move.params.command";

    // A program in the repository: found at the base's revision, given by
    // its path from the repository's root, its argument unfilled.
    let repository = Repository::new("update-repository");
    repository.write(DECLARATION, &updating(r#"["bin/move", "{{params}}"]"#));
    repository.write(".config/prompts/fix.md", "Fix the move. {{brief}}");
    repository.write(".config/bin/move", "#!/bin/sh\nexit 0\n");
    let revision = Revision::new(repository.commit("update@1 with its move"));
    let KindsRead::Read { kinds, .. } = Weir.read_kinds(&repository.name(), &revision) else {
        panic!("update@1 did not read");
    };
    let chart = kinds[0].statechart.clone().expect("update@1's statechart");
    assert_eq!(
        chart.stages["main.move"].command,
        Some(StageCommand {
            program: CommandProgram::Repository(".config/bin/move".into()),
            arguments: vec!["{{params}}".into()],
        })
    );
    assert_eq!(chart.stages["main.move"].send_back_limit, Some(1));
    assert_eq!(chart.stages["main.fix"].command, None);

    // A program in a host's package: given by its absolute path in the
    // package's folder.
    let scratch = Scratch::new("packaged-update");
    let kinds_dir = scratch.path("kinds/acme");
    write_package(
        &kinds_dir,
        "update@1",
        &updating(r#"["bin/move", "--level", "{{params}}"]"#),
        &[
            ("prompts/fix.md", "Fix the move. {{brief}}"),
            ("bin/move", "#!/bin/sh\nexit 0\n"),
        ],
    );
    let package = package_at(&kinds_dir, "update", 1);
    let chart = package.kind.statechart.expect("update@1's statechart");
    let Some(StageCommand {
        program: CommandProgram::Host(program),
        arguments,
    }) = chart.stages["main.move"].command.clone()
    else {
        panic!(
            "the package's program is not the host's: {:?}",
            chart.stages["main.move"].command
        );
    };
    assert!(Path::new(&program).is_absolute(), "{program}");
    assert_eq!(
        Path::new(&program).canonicalize().expect("the program"),
        kinds_dir
            .join("update@1/bin/move")
            .canonicalize()
            .expect("the package's program")
    );
    assert_eq!(arguments, ["--level", "{{params}}"]);

    // A repository whose base's revision holds no `.config/bin/move`: could
    // not be read, naming the command.
    let lacking = Repository::new("update-lacking");
    lacking.write(DECLARATION, &updating(r#"["bin/move", "{{params}}"]"#));
    lacking.write(".config/prompts/fix.md", "Fix the move. {{brief}}");
    let revision = Revision::new(lacking.commit("update@1 with no move"));
    let KindsRead::CouldNotRead { reason } = Weir.read_kinds(&lacking.name(), &revision) else {
        panic!("update@1 read with no program");
    };
    assert!(reason.contains(path), "{reason}");

    // A command that is no list of words: could not be read, naming it.
    let worded = Repository::new("update-worded");
    worded.write(DECLARATION, &updating(r#""bin/move {{params}}""#));
    worded.write(".config/prompts/fix.md", "Fix the move. {{brief}}");
    worded.write(".config/bin/move", "#!/bin/sh\nexit 0\n");
    let revision = Revision::new(worded.commit("update@1 with its command in words"));
    let KindsRead::CouldNotRead { reason } = Weir.read_kinds(&worded.name(), &revision) else {
        panic!("a command that is no list of words read");
    };
    assert!(reason.contains(path), "{reason}");

    // A program found by its name is named.
    let named = Repository::new("update-named");
    named.write(DECLARATION, &updating(r#"["move", "{{params}}"]"#));
    named.write(".config/prompts/fix.md", "Fix the move. {{brief}}");
    let revision = Revision::new(named.commit("update@1 with a named move"));
    let KindsRead::Read { kinds, .. } = Weir.read_kinds(&named.name(), &revision) else {
        panic!("update@1 did not read");
    };
    let chart = kinds[0].statechart.clone().expect("update@1's statechart");
    assert_eq!(
        chart.stages["main.move"]
            .command
            .as_ref()
            .map(|command| &command.program),
        Some(&CommandProgram::Named("move".into()))
    );
}

/// The kinds-profile spec's "Named in params" and "No word of flume's": a
/// stage of a statechart kind names what its sessions hold in its `params`
/// and in each of its agents, whose own come after, and one whose agents a
/// rule finds gives it to each; a simple kind's stage names it in its
/// agents table; and a tool that is no word of flume's, a list that is none
/// and a plugin that is no folder's name each fail the read, naming the
/// field.
#[test]
fn a_stage_names_what_its_session_holds() {
    let names = |names: &[&str]| Some(names.iter().map(|name| name.to_string()).collect());
    let declared = |name: &str, build: &str, test: &str, bump: &str| {
        let repository = Repository::new(name);
        let persona = PERSONA
            .replace(
                "params = { agents = [{ model = \"opus\" }]",
                &format!("params = {{ {build}"),
            )
            .replace(
                "params = { agents = { rule",
                &format!("params = {{ {test}agents = {{ rule"),
            );
        repository.write(
            DECLARATION,
            &format!(
                "{persona}\n[kinds.bump]\n\n[[kinds.bump.stages]]\nname = \"code\"\nprompt = \"prompts/build.md\"\ndeliverables = [\"commits\"]\nagents = [{{ {bump} }}]\n"
            ),
        );
        repository.write(".config/prompts/build.md", "Build. {{brief}}");
        repository.write(".config/prompts/test.md", "Test {{file}}.");
        let revision = Revision::new(repository.commit("stages that name what they hold"));
        (repository, revision)
    };
    let (repository, revision) = declared(
        "names-in-params",
        r#"skills = ["one"], tools = ["search"], agents = [{ skills = ["two"], plugins = ["queue"] }]"#,
        r#"subagents = ["Explore"], "#,
        r#"skills = ["one", "queue:using"], tools = ["search", "fetch"]"#,
    );
    let kinds = match Weir.read_kinds(&repository.name(), &revision) {
        KindsRead::Read { kinds, .. } => kinds,
        other => panic!("the declaration did not read: {other:?}"),
    };
    let of = |name: &str| kinds.iter().find(|kind| kind.name == name).expect(name);
    let chart = of("persona").statechart.as_ref().expect("a statechart");
    let ChartAgents::Entries(agents) = &chart.stages["stages.build"].agents else {
        panic!("build lists its agents");
    };
    assert_eq!(agents[0].skills, names(&["one", "two"]));
    assert_eq!(agents[0].tools, names(&["search"]));
    assert_eq!(agents[0].plugins, names(&["queue"]));
    let ChartAgents::Rule { names: ruled, .. } = &chart.stages["stages.test"].agents else {
        panic!("a rule finds test's agents");
    };
    assert_eq!(ruled.subagents, names(&["Explore"]));
    let code = &of("bump").stages[0].agents[0];
    assert_eq!(code.skills, names(&["one", "queue:using"]));
    assert_eq!(code.tools, names(&["search", "fetch"]));

    for (name, build, field, words) in [
        (
            "tool-in-params",
            r#"tools = ["Bash"], agents = [{}]"#,
            "kinds.persona.regions.stages.states.build.params.tools",
            vec!["`Bash`", "`shell`", "`fetch`"],
        ),
        (
            "tool-in-an-agent",
            r#"agents = [{ tools = ["Bash"] }]"#,
            "kinds.persona.regions.stages.states.build.params.agents[0].tools",
            vec!["`Bash`", "`shell`"],
        ),
        (
            "no-list",
            r#"skills = "one", agents = [{}]"#,
            "kinds.persona.regions.stages.states.build.params.skills",
            vec!["must be a list of names"],
        ),
        (
            "no-plugin",
            r#"plugins = ["../queue"], agents = [{}]"#,
            "kinds.persona.regions.stages.states.build.params.plugins",
            vec!["`../queue`"],
        ),
    ] {
        let (repository, revision) = declared(name, build, "", "");
        let KindsRead::CouldNotRead { reason } = Weir.read_kinds(&repository.name(), &revision)
        else {
            panic!("{name} read");
        };
        for word in [field].iter().chain(&words) {
            assert!(reason.contains(word), "{name} names not {word}: {reason}");
        }
    }
}

/// The kinds-profile spec's "A model for every stage and a table for
/// one" and "A model that is neither": a kind's agents table gives a model
/// for every stage, and a stage's agents a table of programs, each kept as
/// written; a number, a table naming no program and a table whose entry
/// is no string each fail the read, naming the table's `model`.
#[test]
fn a_declaration_gives_a_model_or_a_table_of_programs() {
    let repository = Repository::new("declared-model");
    repository.write(
        DECLARATION,
        r#"[kinds.bump.agents]
model = "sonnet"

[[kinds.bump.stages]]
name = "code"
prompt = "prompts/bump-code.md"
deliverables = ["commits"]
agents = [{ model = { claude = "opus", codex = "gpt-5.5" } }]
"#,
    );
    repository.write(".config/prompts/bump-code.md", "{{brief}}");
    let revision = Revision::new(repository.commit("a model for bump and a table for its code"));
    let KindsRead::Read { kinds, .. } = Weir.read_kinds(&repository.name(), &revision) else {
        panic!("the declaration did not read");
    };
    let bump = &kinds[0];
    assert_eq!(bump.agents.every_stage.model, Some("sonnet".into()));
    assert_eq!(
        bump.stages[0].agents[0].model,
        Some(PerProgram::Programs(std::collections::BTreeMap::from([
            ("claude".to_string(), "opus".to_string()),
            ("codex".to_string(), "gpt-5.5".to_string()),
        ])))
    );

    let repository = Repository::new("declared-bad-model");
    repository.write(
        DECLARATION,
        r#"[agents]
model = 3

[kinds.change.agents]
model = {}

[[kinds.bump.stages]]
name = "code"
prompt = "prompts/bump-code.md"
deliverables = ["commits"]
agents = [{ model = { claude = 3 } }]
"#,
    );
    repository.write(".config/prompts/bump-code.md", "{{brief}}");
    let revision = Revision::new(repository.commit("models that are neither"));
    let KindsRead::CouldNotRead { reason } = Weir.read_kinds(&repository.name(), &revision) else {
        panic!("models that are neither were read");
    };
    for field in [
        "agents.model:",
        "kinds.change.agents.model",
        "kinds.bump.stages[0].agents[0].model",
    ] {
        assert!(
            reason.contains(field),
            "the read names not {field}: {reason}"
        );
    }
}
