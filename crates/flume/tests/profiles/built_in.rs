//! The core over the profiles built in: the engine built over a scratch
//! state directory and host configuration, the resolver from a binding's
//! names to the profiles, the place bound with the merge queue's data,
//! and the terminal the host's configuration names; the host's
//! configuration as the flake's module renders it, which names the
//! profiles; and the hash of each version of flume's own kinds, which no
//! later release moves
//! (flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands).

use super::place_git_worktree::{equip_answer, stand_in_sluice};
use crate::common::*;
use flume::host::config::{self, HostConfig};
use flume::profiles::kinds::weir::{Weir, OWN_SOURCE};
use flume::profiles::{core_over, terminal, BuiltIn, DEFAULT_PROGRAM, SEND_BACKS};
use flume_core::Answer;
use flume_fakes::FakeTerminalRecords;
use flume_seams::*;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

/// The resolver, a place's steps run in a scratch home with the test's
/// own `PATH`, its terminals' records in memory.
fn built_in(scratch: &Scratch) -> BuiltIn {
    let path = std::env::var("PATH").unwrap_or_default();
    let home = scratch.path("home");
    std::fs::create_dir_all(&home).expect("a scratch home");
    BuiltIn::with_login(
        calls(),
        &[
            ("HOME", &home.to_string_lossy()),
            ("PATH", &path),
            ("LANG", "C"),
        ],
    )
    .with_terminal_records(FakeTerminalRecords::of_each())
}

/// A binding naming `merge_queue`, the place left to the one that needs
/// nothing beyond git.
fn binding(merge_queue: Option<&str>) -> Binding {
    Binding {
        merge_queue: merge_queue.map(str::to_string),
        ..Binding::default()
    }
}

/// A place of `repository` on `fix/<name>` made through `seam`, where
/// the seam says.
fn made(seam: &dyn Place, repository: &Repository, name: &str) -> PlaceRef {
    let place = PlaceRef {
        repository: repository.name(),
        location: seam
            .location(&repository.name(), &format!("fix--{name}"))
            .expect("the place's location"),
        branch: format!("fix/{name}"),
        base: "main".into(),
        drive: "local".into(),
    };
    let outcome = seam.make(
        &place.repository,
        &Revision::new(repository.head()),
        &place.branch,
        &place.location,
    );
    assert_eq!(outcome, MakeOutcome::Made, "make {name}");
    place
}

#[test]
fn the_engine_is_built_over_a_scratch_state_and_configuration() {
    let repository = Repository::new("built");
    let scratch = &repository.scratch;
    let state = scratch.path("state");
    let config = scratch.path("config.toml");
    std::fs::write(&config, "[host]\nagents = 2\n").expect("the host's configuration");
    let config = HostConfig::read(&config).expect("the configuration read");
    // No flume host runs, so the core reaches a fake of flume's store.
    let core = core_over(&state, config, None, built_in(scratch))
        .expect("the core")
        .with_drives(Arc::new(flume_fakes::FakeDriveStores::default()));

    assert_eq!(core.defaults().send_backs, SEND_BACKS);
    assert_eq!(
        core.defaults().settings.program.as_deref(),
        Some(DEFAULT_PROGRAM)
    );
    let Answer::Status { places, host, .. } = core.status(None) else {
        panic!("status answered otherwise");
    };
    assert!(places.is_empty());
    assert_eq!(host.bound, Some(2));

    // A kind that does not land, launched from a declaration the launch
    // carries: the binding is read, the place bound, the base read, the
    // kind resolved and its agent bound to Claude Code's profile, whose
    // command the printed terminal gives, its plugin written under the
    // login environment's home.
    std::fs::create_dir_all(scratch.path("kinds/prompts")).expect("prompts");
    std::fs::write(scratch.path("kinds/prompts/code.md"), "{{brief}}").expect("the prompt");
    std::fs::write(
        scratch.path("kinds/kinds.toml"),
        r#"[kinds.survey]
version = 1
branch = "survey"

[[kinds.survey.stages]]
name = "code"
prompt = "prompts/code.md"
deliverables = ["commits"]
agents = [{}]
"#,
    )
    .expect("the declaration");
    let answer = core.launch(&Launch {
        repository: repository.name(),
        kind: "survey".into(),
        name: "first".into(),
        base: "main".into(),
        brief: Some("look around".into()),
        declaration: Some(scratch.path("kinds/kinds.toml").to_string_lossy().into()),
        recipients: vec!["caller".into()],
        ..Launch::default()
    });
    let Answer::Launched { place } = answer else {
        panic!("the launch answered otherwise: {answer:?}");
    };
    // The place goes under flume's own data directory, the login
    // environment's, as every place does
    // (a-place-is-a-git-worktree-under-flumes-own-data-directory).
    let location = Path::new(&place.place.0).to_path_buf();
    assert!(location.is_dir(), "{}", location.display());
    assert!(
        location.starts_with(scratch.path("home/.local/share/flume/places")),
        "{}",
        location.display()
    );
    assert!(location.ends_with("survey--first"));
    let agent = place.agent.expect("the stage's agent");
    assert_eq!(agent.program, DEFAULT_PROGRAM);
    let printed = agent.printed.expect("the command printed");
    // The start is given its own view of the plugin, which leads to the one
    // written.
    assert!(printed.contains(" --plugin-dir "), "{printed}");
    assert!(printed.contains("/plugins/flume "), "{printed}");
    assert!(
        scratch.path("home/.local/share/flume/plugins").is_dir(),
        "{printed}"
    );
}

#[test]
fn the_resolver_names_the_profiles_built_in() {
    let scratch = Scratch::new("names");
    let resolver = built_in(&scratch);
    assert_eq!(resolver.place_profiles(), vec!["git-worktree".to_string()]);
    let named = |place: &str| Binding {
        place: Some(place.into()),
        ..Binding::default()
    };
    assert!(resolver.place("/r", &named("git-worktree")).is_some());
    assert!(resolver.place("/r", &Binding::default()).is_some());
    assert!(resolver.place("/r", &named("worktrunk")).is_none());
    assert!(resolver.change("openspec").is_some());
    assert!(resolver.change("other").is_none());
    assert!(resolver.merge_queue("sluice").is_some());
    assert!(resolver.merge_queue("other").is_none());
    assert!(resolver.agent(DEFAULT_PROGRAM).is_some());
    assert!(resolver.agent("nonesuch").is_none());
}

/// The agent-programs spec's scenario "Every entry bound".
#[test]
fn the_built_in_resolver_binds_every_entry() {
    let scratch = Scratch::new("entries");
    let resolver = built_in(&scratch);
    for entry in flume::profiles::agent::programs::PROGRAMS {
        let agent = resolver
            .agent(entry.name)
            .unwrap_or_else(|| panic!("no profile binds {}", entry.name));
        assert_eq!(agent.kind(), Some(entry.kind), "{}", entry.name);
        // Claude Code's own profile takes every model name and builds every
        // part; the common profile names no way to give a model and builds
        // none.
        let claude = entry.name == DEFAULT_PROGRAM;
        assert_eq!(agent.model("opus").is_ok(), claude, "{}", entry.name);
        assert_eq!(
            agent.parts().degraded().is_empty(),
            claude,
            "{}",
            entry.name
        );
    }
    let amp = resolver.agent("/opt/amp/bin/amp").expect("amp by its path");
    assert_eq!(amp.kind(), Some("amp"));
    assert!(amp
        .model("opus")
        .is_err_and(|words| words.contains("`amp`")));
    assert!(resolver.agent("nonesuch").is_none());
    assert!(resolver.agent("/usr/bin/nonesuch").is_none());
}

#[test]
fn a_terminal_the_host_names_is_bound_or_refused() {
    let scratch = Scratch::new("terminal");
    let state = scratch.path("state");
    let records = FakeTerminalRecords::of_each();
    for name in [None, Some("printed"), Some("herdr")] {
        assert!(terminal(name, &state, &records, None).is_ok(), "{name:?}");
    }
    let Err(reason) = terminal(Some("tmux"), &state, &records, None) else {
        panic!("a terminal no profile is named was bound");
    };
    assert!(
        reason.contains("tmux") && reason.contains("printed, herdr"),
        "{reason}"
    );
    let config = HostConfig {
        terminal: Some("tmux".into()),
        ..HostConfig::default()
    };
    assert!(core_over(&state, config, None, built_in(&scratch)).is_err());
}

#[test]
fn terminals_and_windows_are_given_by_name() {
    // The terminals and windows built in: the host's own terminal the
    // engine's very one, the Rex profile by its name, built without
    // starting a server, each window profile by its name, and none for a
    // name no profile holds
    // (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
    let scratch = Scratch::new("by-name");
    let state = scratch.path("state");
    let resolver = built_in(&scratch).over(&state);
    let herdr = resolver.terminal("herdr").expect("herdr by its name");
    let again = resolver.terminal("herdr").expect("herdr again");
    assert!(Arc::ptr_eq(&herdr, &again), "one herdr for the command");
    let rex = resolver.terminal("rex").expect("Rex by its name");
    assert!(rex.sends(), "the Rex profile types into a running agent");
    assert!(
        !state.join("terminal/rex").exists(),
        "building the Rex profile made something under the state"
    );
    assert!(resolver.terminal("cmux").is_none());
    assert_eq!(resolver.terminal_profiles(), ["printed", "herdr", "rex"]);
    assert_eq!(
        resolver.window_profiles(),
        ["ghostty", "terminal", "printed"]
    );
    for name in ["ghostty", "terminal", "printed"] {
        assert!(resolver.window(name).is_some(), "{name}");
    }
    assert!(resolver.window("kitty").is_none());
    let printed = resolver.window("printed").expect("the printed window");
    let command = ViewCommand {
        program: "/bin/herdr".into(),
        arguments: vec!["session".into(), "attach".into(), "w".into()],
        ..ViewCommand::default()
    };
    assert_eq!(
        printed.show(&command, "Work Herdr"),
        WindowShown::Printed {
            line: "/bin/herdr session attach w".into()
        }
    );
}

#[test]
fn a_place_is_readied_as_the_merge_queue_equips_it() {
    let repository = Repository::new("readied");
    repository.write(".config/sluice.toml", "[branches.main]\n");
    repository.commit("a policy");
    let (path, _) = stand_in_sluice(
        &repository.scratch,
        &equip_answer(&[("toolchain", true)]),
        0,
    );
    let home = repository.scratch.path("home");
    std::fs::create_dir_all(&home).expect("a scratch home");
    let resolver = BuiltIn::with_login(
        calls(),
        &[
            ("HOME", &home.to_string_lossy()),
            ("PATH", &path),
            ("LANG", "C"),
        ],
    );

    let queued = resolver
        .place(&repository.name(), &binding(Some("sluice")))
        .expect("the place bound with sluice's data");
    let place = made(queued.as_ref(), &repository, "queued");
    let readiness = queued.ready(&place, &Revision::new(repository.head()));
    let steps: Vec<(&str, bool)> = readiness
        .steps
        .iter()
        .map(|step| (step.step.as_str(), step.passed))
        .collect();
    assert_eq!(steps, vec![("toolchain", true)], "{readiness:?}");

    let unqueued = resolver
        .place(&repository.name(), &binding(None))
        .expect("the place with no merge queue");
    let place = made(unqueued.as_ref(), &repository, "unqueued");
    assert!(unqueued
        .ready(&place, &Revision::new(repository.head()))
        .steps
        .is_empty());
    assert_eq!(unqueued.remove(&place), Removed::Removed);
}

#[test]
fn a_branch_is_judged_against_the_base_where_the_policy_lands_it() {
    let origin = Repository::new("landing-origin");
    origin.write(
        ".config/sluice.toml",
        "[branches.main]\nremote = \"origin\"\n",
    );
    origin.commit("a policy landing main on origin");
    let remote = origin.bare_remote();
    let repository = Repository::clone_of(&remote, Scratch::new("landing-clone"));
    let resolver = built_in(&repository.scratch);
    let local = resolver
        .place(&repository.name(), &binding(None))
        .expect("the place with no merge queue");
    let landing = resolver
        .place(&repository.name(), &binding(Some("sluice")))
        .expect("the place bound with sluice's data");

    let place = made(local.as_ref(), &repository, "landed");
    let dir = Path::new(&place.location);
    std::fs::write(dir.join("landed.rs"), "work\n").expect("the work");
    git(dir, &["add", "landed.rs"]);
    git(dir, &["commit", "--quiet", "-m", "landed.rs"]);
    let commit = git(dir, &["rev-parse", "HEAD"]);
    assert_eq!(local.remove(&place), Removed::Removed);
    repository.git(&["cherry-pick", &commit]);
    repository.git(&["push", "--quiet", "origin", "main"]);
    repository.git(&["reset", "--quiet", "--hard", "HEAD~1"]);
    repository.fetch("origin", &[]);

    assert!(matches!(
        local.remove_branch(&repository.name(), "fix/landed", "main", None),
        BranchRemoved::Kept { .. }
    ));
    assert_eq!(
        landing.remove_branch(&repository.name(), "fix/landed", "main", None),
        BranchRemoved::Removed
    );
}

/// The content hash of each version of flume's own kinds as this release
/// records it, the first five as the first release that reads locks
/// recorded them, change@4, chore@2 and fix@2 as the release that holds
/// them, change@5 as the release that holds it, change@6 as the release
/// that holds it, change@7 as the release that holds it, change@8 as the
/// release that holds it, change@9 as the release that holds it,
/// change@10 as the release that holds it, change@11 as the release that
/// holds it, change@12 as the release that holds it, change@13 as the
/// release that holds it, change@14 as the release that holds it,
/// chore@3 and fix@3 as the release that holds them, and change@15, chore@4
/// and fix@4 as the release that holds them. A version keeps its
/// content in every later release, so a change to what one holds is a
/// version of its own, as change@15 is of change@14
/// (flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands).
const OWN_HASHES: [(&str, &str); 23] = [
    (
        "flume/change@1",
        "sha256:2dbf6a11e877872619f56a51c192292b306dc7a8f1b7c2728cccdb8992e7d883",
    ),
    (
        "flume/change@2",
        "sha256:c47df4b93a579d76b62c1cf284af218bbc724ae81be67099c678a2cf5765e8ec",
    ),
    (
        "flume/change@3",
        "sha256:faf88896b4bf2be5e0ae9980bc5e17265909f8a6eea3468393548b483c8cb5d3",
    ),
    (
        "flume/change@4",
        "sha256:8a726543782e0fe0942128701618308aa1c53e400d27dff524f6be72b8853bc7",
    ),
    (
        "flume/change@5",
        "sha256:ec5bd96306859ccf8a7bbeeab5412978c4e9e503387ee9d291bd49e34da742bf",
    ),
    (
        "flume/change@6",
        "sha256:264158ab3f8b807b3d7cae3902e01311becd5c81b1e5b4fd790bc46c3884bfa2",
    ),
    (
        "flume/change@7",
        "sha256:e98a8ca349f98e4e4ae040226601134f714edfcafebd97c4a3aef252af96a5c0",
    ),
    (
        "flume/change@8",
        "sha256:c77602893c71a2ca19097a4698d988746b68ea8b0bcbd1b334ce9f9b87ff7917",
    ),
    (
        "flume/change@9",
        "sha256:65bebe5bed34a2b1fd06f4a2630d950ef1d5571ced4de141fbc132d27e5e1023",
    ),
    (
        "flume/change@10",
        "sha256:9fd17f01f8b48b34abb50fbf004772ff05ac574fa4b427a1c6a933d41c1310d8",
    ),
    (
        "flume/change@11",
        "sha256:d46fd239b6ad195cd2b14bd3ef1206fcb420d205a870ff1e0ab1cdfa35560a24",
    ),
    (
        "flume/change@12",
        "sha256:6f56bfab8865ca8b4da5481680ef8c6dd02d52dae1fd791362dd41ccbf77ed11",
    ),
    (
        "flume/change@13",
        "sha256:3bc2242fa93226b317ecac3c8070641ae88cd9c6f26fe52374463c7f32b02b02",
    ),
    (
        "flume/change@14",
        "sha256:71061150efcdf1c50b210ce3cd65def44d59ff26a6494d64689f168bdf802a09",
    ),
    (
        "flume/change@15",
        "sha256:63b1f6950d4bea9e93ff0d81afdb31356707bc1978c88c8ce416e56e3402c17c",
    ),
    (
        "flume/chore@1",
        "sha256:49c9a204c18d27348d6ed0c1bb6dbb894bc8816a9ae05c1de3ce7d65e4b61fda",
    ),
    (
        "flume/chore@2",
        "sha256:d8f79c6fad766e62153df8ee308d72282de28b02c5999d0e2bc567d57752f112",
    ),
    (
        "flume/chore@3",
        "sha256:750fa25f1ac10ea393b2f32d2e6391dc391366167060c69d7d40880664d6d309",
    ),
    (
        "flume/chore@4",
        "sha256:b38bcd3400943ec0b9b78c913b3a52728370a1a53b7b951facdebc70ac48104b",
    ),
    (
        "flume/fix@1",
        "sha256:59dee7a3e1c11f8f0f20abe807812e31cb2398cce047c2a2066636d0e8bfdcf8",
    ),
    (
        "flume/fix@2",
        "sha256:199d4f15f587f825e8a2ea3dd49ef164817ade98707cdb35d363735ca1e798bb",
    ),
    (
        "flume/fix@3",
        "sha256:2d314f0482ea4d93a1d5ffb1cff715862a67c02222cfd2ecba29cb7aff5c9db1",
    ),
    (
        "flume/fix@4",
        "sha256:a0e3e16a0c766a990e928941a82f32ed372e2deac309eea52981f6b9d523588c",
    ),
];

#[test]
fn the_hashes_recorded() {
    // Each version of flume's own hashes to the value this release
    // records, built in as its directory under `own/` reads as a package,
    // and a version whose hash moves is named.
    let own_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/profiles/kinds/weir/own");
    let own = Weir.flumes_own();
    let mut faults = vec![];
    for package in &own {
        let identity = &package.identity;
        match Weir.read_package(
            OWN_SOURCE,
            &own_dir.to_string_lossy(),
            &identity.name,
            identity.version,
        ) {
            PackageRead::Read { package: read } if read.hash == package.hash => {}
            PackageRead::Read { package: read } => faults.push(format!(
                "{identity} is built in at {} and its directory hashes to {}: the binary holds \
                 another content than own/ does",
                package.hash, read.hash
            )),
            PackageRead::CouldNotRead { reason } => {
                faults.push(format!("{identity}'s directory: {reason}"))
            }
        }
        match OWN_HASHES
            .iter()
            .find(|(recorded, _)| *recorded == identity.spelled)
        {
            Some((_, hash)) if *hash == package.hash => {}
            Some((_, hash)) => faults.push(format!(
                "{identity} hashes to {} where this release records {hash}: a version's content \
                 never changes, so what it holds now is a version of its own (156)",
                package.hash
            )),
            None => faults.push(format!(
                "{identity} hashes to {}, and no hash of it is recorded here",
                package.hash
            )),
        }
    }
    for (recorded, _) in OWN_HASHES {
        if !own
            .iter()
            .any(|package| package.identity.spelled == recorded)
        {
            faults.push(format!(
                "{recorded} is recorded here and flume holds it no more"
            ));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn flumes_own_kinds_declare_no_label() {
    // A label is the host's to give flume's own kinds, and none of them
    // declares one, in the seam's kind or in its declaration
    // (a-label-is-a-share-of-its-streams-agents-and-nothing-more). The
    // declaration is read as TOML, so a label the seam never carries is
    // found too. And no stage of change@4, chore@2 to chore@4 or fix@2
    // to fix@4 names standing instructions, which flume does not yet read.
    use flume::profiles::kinds::weir::Weir;
    let own = Weir.flumes_own();
    assert!(!own.is_empty(), "flume holds no kind of its own");
    for package in &own {
        assert_eq!(
            package.kind.label, None,
            "{} declares a label",
            package.identity
        );
    }
    let own_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/profiles/kinds/weir/own");
    let mut read = 0;
    for entry in std::fs::read_dir(&own_dir).expect("flume's own kinds' directory") {
        let version = entry.expect("an entry").path();
        let at = version.join("kind.toml");
        let text = std::fs::read_to_string(&at)
            .unwrap_or_else(|error| panic!("{}: {error}", at.display()));
        let declaration: toml::Table = text
            .parse()
            .unwrap_or_else(|error| panic!("{}: {error}", at.display()));
        let named = version
            .file_name()
            .expect("a version's name")
            .to_string_lossy()
            .into_owned();
        let newest = [
            "change@4", "chore@2", "chore@3", "chore@4", "fix@2", "fix@3", "fix@4",
        ]
        .contains(&named.as_str());
        let kinds = declaration
            .get("kinds")
            .and_then(toml::Value::as_table)
            .unwrap_or_else(|| panic!("{named} declares no kinds"));
        for (name, kind) in kinds {
            let kind = kind
                .as_table()
                .unwrap_or_else(|| panic!("{named}'s {name} is no table"));
            assert!(
                !kind.contains_key("label"),
                "{named}'s [kinds.{name}] gives a label"
            );
            if !newest {
                continue;
            }
            let stages = kind
                .get("stages")
                .and_then(toml::Value::as_array)
                .unwrap_or_else(|| panic!("{named}'s {name} has no stages"));
            for stage in stages {
                let stage = stage.as_table().expect("a stage's table");
                assert!(
                    !stage.contains_key("standing"),
                    "{named}'s stage {:?} names standing instructions",
                    stage.get("name")
                );
            }
        }
        read += 1;
    }
    assert_eq!(read, own.len(), "a declaration for each kind built in");
}

#[test]
fn flumes_own_change_lands_as_feat_and_its_fix_as_fix() {
    // change@14 and fix@3, and change@15 and fix@4 after them, give the type
    // their landing's subject takes,
    // `feat` and `fix`, beside `lands = true`, and no other version of flume's own gives one, since
    // what a version holds never changes
    // (flume-lands-a-place-under-its-title-and-its-kinds-type,
    // a-kinds-content-matches-its-locks-hash-at-each-launch). Each
    // declaration is read as TOML, and the kinds profile gives the same.
    let own_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/profiles/kinds/weir/own");
    let mut gives = vec![];
    let mut read = 0;
    for entry in std::fs::read_dir(&own_dir).expect("flume's own kinds' directory") {
        let at = entry.expect("an entry").path().join("kind.toml");
        let text = std::fs::read_to_string(&at)
            .unwrap_or_else(|error| panic!("{}: {error}", at.display()));
        let declaration: toml::Table = text
            .parse()
            .unwrap_or_else(|error| panic!("{}: {error}", at.display()));
        let kinds = declaration["kinds"].as_table().expect("the kinds' table");
        for (name, kind) in kinds {
            if let Some(lands_as) = kind.get("lands_as") {
                gives.push((
                    format!("{name}@{}", kind["version"]),
                    lands_as.as_str().map(str::to_string),
                    kind.get("lands").and_then(toml::Value::as_bool),
                ));
            }
        }
        read += 1;
    }
    gives.sort();
    assert_eq!(
        read,
        Weir.flumes_own().len(),
        "a declaration for each kind built in"
    );
    assert_eq!(
        gives,
        [
            (
                "change@14".to_string(),
                Some("feat".to_string()),
                Some(true)
            ),
            (
                "change@15".to_string(),
                Some("feat".to_string()),
                Some(true)
            ),
            ("fix@3".to_string(), Some("fix".to_string()), Some(true)),
            ("fix@4".to_string(), Some("fix".to_string()), Some(true)),
        ],
        "the versions that name their landing's type"
    );
    let given: Vec<_> = Weir
        .flumes_own()
        .into_iter()
        .filter_map(|own| Some((own.identity.to_string(), own.kind.lands_as?)))
        .collect();
    assert_eq!(
        given,
        [
            ("flume/change@14".to_string(), "feat".to_string()),
            ("flume/change@15".to_string(), "feat".to_string()),
            ("flume/fix@3".to_string(), "fix".to_string()),
            ("flume/fix@4".to_string(), "fix".to_string()),
        ],
        "the types that the kinds profile gives"
    );
}

/// The report the walk of 2026-11-26 lacked: a repository with no
/// declaration, then one naming sluice with no policy, then one whose
/// policy lands its default branch, each read with no launch and every
/// one of flume's own kinds landing
/// (status-reads-a-repositorys-binding-as-it-holds-its-default-branch-and-fetches-nothing).
#[test]
fn a_repositorys_binding_names_what_is_missing_until_its_merge_queue_lands_it() {
    let repository = Repository::new("bound");
    repository.write("README", "x\n");
    repository.commit("no declaration");
    let scratch = &repository.scratch;
    let config = scratch.path("config.toml");
    std::fs::write(&config, "").expect("the host's configuration");
    let config = HostConfig::read(&config).expect("the configuration read");
    let core = core_over(&scratch.path("state"), config, None, built_in(scratch))
        .expect("the core")
        .with_drives(Arc::new(flume_fakes::FakeDriveStores::default()));
    let read = |words: &str| {
        let status = core.repository(&repository.name());
        assert!(!status.kinds.is_empty(), "flume's own kinds");
        for kind in &status.kinds {
            assert_eq!(kind.lands, Some(true), "{} lands", kind.kind);
        }
        if words.is_empty() {
            assert!(status.merge_queue.ready, "{:?}", status.merge_queue);
            assert!(status.kinds.iter().all(|kind| kind.refused.is_none()));
        } else {
            let said = status.merge_queue.words.clone().unwrap_or_default();
            assert!(!status.merge_queue.ready);
            assert!(said.contains(words), "{said}");
            assert!(status.kinds.iter().all(|kind| kind
                .refused
                .as_deref()
                .is_some_and(|refused| refused.contains(words))));
        }
        status
    };
    let status = read("holds no .config/flume.toml");
    assert_eq!(status.merge_queue.profile, None);

    repository.write(
        ".config/flume.toml",
        "[profiles]\nmerge_queue = \"sluice\"\n",
    );
    repository.commit("sluice bound");
    let status = read("no .config/sluice.toml at main");
    assert_eq!(status.merge_queue.profile.as_deref(), Some("sluice"));

    repository.write(".config/sluice.toml", "[branches.bolt]\n");
    repository.commit("a policy for another branch");
    read(".config/sluice.toml names no table for main");

    repository.write(".config/sluice.toml", "[branches.main]\n");
    repository.commit("a policy for main");
    let status = core.repository(&repository.name());
    assert!(status.merge_queue.ready, "{:?}", status.merge_queue);
    let change = status
        .kinds
        .iter()
        .find(|kind| kind.kind.starts_with("flume/change@"))
        .expect("flume's change");
    assert!(
        change
            .refused
            .as_deref()
            .is_some_and(|words| words.contains("binds no change profile")),
        "{change:?}"
    );

    repository.write(
        ".config/flume.toml",
        "[profiles]\nmerge_queue = \"sluice\"\nchange = \"openspec\"\n",
    );
    repository.commit("openspec bound");
    let status = read("");
    let json = serde_json::to_value(&status).expect("its JSON");
    assert_eq!(json["merge_queue"]["profile"], "sluice");
    assert_eq!(json["binding"]["read"]["from"], "local");
    assert_eq!(json["binding"]["read"]["declaration"], ".config/flume.toml");
}

/// The files the flake's module renders from `settings`, directly under
/// `nix/tests/files`: each read whole by flume's own reader of the host's
/// configuration, its named files read beside it in a scratch folder, and
/// the folder `sources/` passed over, as a configuration directory's is.
/// The files name the profile of the host's fetcher, so the test sits
/// with the profiles (code-outside-a-profile-names-no-tool).
#[test]
fn the_modules_files_read_whole() {
    let files = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../nix/tests/files");
    let scratch = Scratch::new("module-files");
    std::fs::write(
        scratch.path("people-settings.json"),
        "{ \"spinnerTipsEnabled\": false }\n",
    )
    .unwrap();
    let mut read = BTreeMap::new();
    for entry in std::fs::read_dir(&files).expect("nix/tests/files") {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name == config::SOURCES && path.is_dir() {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let config = HostConfig::parse_in(&text, &scratch.root)
            .unwrap_or_else(|fault| panic!("nix/tests/files/{name} reads with a fault: {fault}"));
        read.insert(name, config);
    }
    assert_eq!(
        read.keys().map(String::as_str).collect::<Vec<_>>(),
        ["empty.toml", "every-key.toml"]
    );
    assert_eq!(read["empty.toml"], HostConfig::default());

    // every-key.nix's settings, under the names the file gives each key.
    let config = &read["every-key.toml"];
    assert_eq!(config.servers, Servers::Account, "whose setup agents hold");
    assert_eq!(
        config.context["claims"],
        ContextSource {
            gives: ContextGives::Command {
                run: vec!["claims".into(), "print".into()]
            },
            plugin: Some("review".into()),
            set_in: None,
        },
        "the host's source of context"
    );
    assert_eq!(
        config.plugins["review"], "/opt/agent-plugins/review",
        "where a plugin stands"
    );
    assert_eq!(
        config.kinds_taken.words().as_deref(),
        Some("this computer's settings take only flume/fix and timber/apply"),
        "the kinds that the host takes"
    );
    assert_eq!(config.agents, Some(8));
    assert_eq!(config.ends_expire, 48 * 60 * 60, "ends_expire, 48 hours");
    assert_eq!(
        config.max_settles, 4,
        "max_settles, the places settled at once"
    );
    assert_eq!(config.terminal.as_deref(), Some("printed"));
    assert_eq!(config.view, Some(View::Terminal));
    assert_eq!(config.terminal_app.as_deref(), Some("printed"));
    assert_eq!(config.pool.as_deref(), Some("work"));
    assert_eq!(
        config.clones,
        Some(format!("{}/.local/share/boomdrive/repositories", home())),
        "clones, the root of the host's clones under the home"
    );
    assert_eq!(
        config.main_checkouts,
        Some(format!("{}/Code", home())),
        "main_checkouts, the root of the host's main checkouts under the home"
    );
    assert_eq!(
        config.fetcher.as_deref(),
        Some("sluice"),
        "the host's fetcher"
    );
    assert_eq!(
        config.inbox.as_deref(),
        Some("millpond"),
        "the host's inbox"
    );
    assert_eq!(
        config.source_drives,
        ["drv-a"],
        "the drives whose sources the host runs"
    );
    assert_eq!(
        config
            .streams
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["default", "personal", "work"]
    );
    assert_eq!(config.streams["personal"], Stream::default());
    let work = &config.streams["work"];
    assert_eq!(work.agents, Some(5));
    assert_eq!(work.priority, 10);
    assert_eq!(work.pool.as_deref(), Some("work"));
    assert_eq!(work.threshold, Some(60));
    assert_eq!(work.session.as_deref(), Some("work"));
    assert_eq!(work.multiplexer.as_deref(), Some("printed"));
    assert_eq!(work.view, Some(View::App));
    assert_eq!(work.terminal_app.as_deref(), Some("printed"));
    assert_eq!(work.title.as_deref(), Some("Work"));
    assert_eq!(
        work.labels,
        BTreeMap::from([
            (
                "construction".to_string(),
                Share {
                    owed: 2,
                    reserved: 0,
                    unknown: vec![],
                }
            ),
            (
                "operation".to_string(),
                Share {
                    owed: 2,
                    reserved: 1,
                    unknown: vec![],
                }
            ),
        ])
    );
    assert_eq!(
        work.kinds,
        BTreeMap::from([(
            "research".to_string(),
            KindSessions {
                session: Some("work-design".into()),
                stages: BTreeMap::from([(
                    "review".to_string(),
                    StageSession {
                        session: Some("work-review".into()),
                        unknown: vec![],
                    }
                )]),
                unknown: vec![],
            }
        )])
    );

    let pool = &config.pools["work"];
    assert_eq!(config.pools.keys().collect::<Vec<_>>(), ["work"]);
    assert_eq!(pool.strategy, Strategy::MostLeft);
    assert_eq!(pool.threshold, Some(90));
    assert_eq!(
        pool.accounts,
        vec![
            Account {
                name: "work-1".into(),
                program: "scribe".into(),
                env: BTreeMap::from([("SCRIBE_HOME".into(), "$HOME/.scribe-work-1".into())]),
                agents: Some(4),
                usage: None,
            },
            Account {
                name: "work-2".into(),
                program: "scribe".into(),
                env: BTreeMap::from([("SCRIBE_HOME".into(), "~/.scribe-work-2".into())]),
                agents: None,
                usage: None,
            },
        ]
    );

    // Each selector keyed by its match as read, a repository's `~` the
    // home, with its match as written, its stream and its label
    // (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
    let fork = format!("{}/Code/upstream-fork", home());
    let acme = "acme/acme".to_string();
    let selector = |repository: Option<&str>,
                    written: Option<&str>,
                    kind: Option<&str>,
                    stream: Option<&str>,
                    label: Option<&str>| {
        let matching = |repository: Option<&str>| SelectorMatch {
            repository: repository.map(str::to_string),
            kind: kind.map(str::to_string),
        };
        (
            matching(repository),
            config::Selector {
                written: matching(written.or(repository)),
                stream: stream.map(str::to_string),
                label: label.map(str::to_string),
            },
        )
    };
    assert_eq!(
        config.selectors,
        BTreeMap::from([
            selector(
                None,
                None,
                Some("change"),
                Some("work"),
                Some("construction")
            ),
            selector(None, None, Some("research"), None, Some("inception")),
            selector(Some("acme/acme"), None, None, Some("work"), None),
            selector(
                Some("acme/acme"),
                None,
                Some("fix"),
                Some("personal"),
                Some("operation")
            ),
            selector(
                Some(&fork),
                Some("~/Code/upstream-fork"),
                None,
                Some("personal"),
                None
            ),
        ])
    );

    let change = &config.kinds["change"];
    assert_eq!(
        change
            .every_stage
            .model
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("opus")
    );
    assert_eq!(
        change
            .every_stage
            .effort
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("high")
    );
    assert_eq!(
        change.every_stage.mode,
        Some(ModeSetting::Flume(Mode::Edits))
    );
    assert_eq!(change.every_stage.keep_open.as_deref(), Some("30m"));
    assert_eq!(
        change.every_stage.instructions.as_deref(),
        Some("Say \"done\" when the tasks are ticked.")
    );
    let scribe = &change.every_stage.programs["scribe"];
    let file = scribe.file.as_ref().expect("the program's named file");
    assert_eq!(file.written, "people-settings.json");
    assert_eq!(
        file.keys,
        BTreeMap::from([("spinnerTipsEnabled".to_string(), serde_json::json!(false))])
    );
    assert_eq!(
        scribe.settings,
        BTreeMap::from([
            ("cleanupPeriodDays".to_string(), serde_json::json!(30)),
            (
                "hooks".to_string(),
                serde_json::json!({ "Stop": [{ "matcher": "", "hooks": [{ "type": "command", "command": "true" }] }] })
            ),
            ("includeCoAuthoredBy".to_string(), serde_json::json!(false)),
            (
                "mixed".to_string(),
                serde_json::json!(["a", { "b": 1 }, [2]])
            ),
            (
                "permissions".to_string(),
                serde_json::json!({ "allow": ["Bash(git status)", "Read"] })
            ),
            ("sampleRate".to_string(), serde_json::json!(0.5)),
        ])
    );
    let code = &change.stages["code"];
    assert_eq!(
        code.model.as_ref().and_then(flume_seams::PerProgram::one),
        Some("sonnet")
    );
    assert_eq!(
        code.mode,
        Some(ModeSetting::Programs(BTreeMap::from([(
            "scribe".to_string(),
            "ask-first".to_string()
        )])))
    );
    assert_eq!(
        config.kinds.keys().collect::<Vec<_>>(),
        ["change"],
        "research's label is a selector's, and it has no table"
    );
    assert_eq!(
        config.repos_agents[&acme]
            .effort
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("medium")
    );
    let fix = &config.repos[&acme]["fix"];
    assert_eq!(
        fix.every_stage
            .effort
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("low")
    );
    assert_eq!(
        fix.stages["code"]
            .model
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("sonnet")
    );
    assert_eq!(
        config.repos.keys().collect::<Vec<_>>(),
        [&acme],
        "the fork's stream is a selector's, and it has no table"
    );
    assert_eq!(
        config
            .every_agent
            .model
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("opus")
    );
    assert_eq!(config.every_agent.keep_open.as_deref(), Some("1h"));
    assert_eq!(
        config.every_agent.programs["scribe"].settings,
        BTreeMap::from([("theme".to_string(), serde_json::json!("dark"))])
    );
    assert_eq!(
        config.streams_agents["work"]
            .effort
            .as_ref()
            .and_then(flume_seams::PerProgram::one),
        Some("high")
    );

    // `[telemetry]` as set, sending to the host's loopback with one
    // attribute.
    assert_eq!(
        config.telemetry,
        Some(TelemetryTable {
            send: true,
            collector: Some("http://localhost:4318".into()),
            service: "flume".into(),
            traces: true,
            metrics: true,
            logs: false,
            attributes: BTreeMap::from([("deployment.environment".into(), "lab".into())]),
        })
    );

    // `[set]` as set, its version and each tool's, as the set's module
    // writes them (host-module's "A set rendered and read";
    // flume-reads-the-sets-versions-from-its-managed-layers-set-table).
    assert_eq!(
        config.set,
        Some(SetVersions {
            version: "0.55.4".into(),
            tools: BTreeMap::from([
                ("boom".into(), "0.38.0".into()),
                ("sluice".into(), "0.125.0".into()),
            ]),
        })
    );
}

/// The host user's home, as `~` is read.
fn home() -> String {
    std::env::var("HOME").expect("a home")
}

/// This repository's own declaration names Boom's plugin as the one that
/// comes with the source of its rules, and names no plugin for every stage
/// (booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills).
#[test]
fn this_repository_names_booms_plugin() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.config/flume.toml");
    let text = std::fs::read_to_string(&file).expect("this repository's declaration");
    let repository = Repository::new("this-repositorys-plugin");
    repository.write(".config/flume.toml", &text);
    let revision = Revision::new(repository.commit("its declaration"));
    let boom = ContextSource {
        gives: ContextGives::Command {
            run: vec!["boom".into(), "rules".into()],
        },
        plugin: Some("boom".into()),
        set_in: Some(".config/flume.toml".into()),
    };
    assert_eq!(
        Weir.read_context(&repository.name()),
        ContextRead::Read {
            sources: BTreeMap::from([("boom".into(), boom)])
        }
    );
    let agents = match Weir.read_kinds(&repository.name(), &revision) {
        KindsRead::Read { agents, .. } => agents,
        KindsRead::CouldNotRead { reason } => panic!("{reason}"),
    };
    assert_eq!(agents.plugins, None);
}

/// The skill that sets flume up asks whether agents remember, in the words of
/// the claude-code-plugin spec's scenario "The skill holds the question".
#[test]
fn the_setup_guide_asks_whether_agents_remember() {
    let (_, skill) = flume::profiles::agent::claude::PLUGIN
        .iter()
        .find(|(path, _)| *path == "skills/setting-up-flume/SKILL.md")
        .expect("the skill");
    let skill = skill.split_whitespace().collect::<Vec<_>>().join(" ");
    for words in [
        // The question, whole.
        "\"Should your agents remember things from one piece of work to the next? Off is the default.\"",
        // What each answer does.
        "Yes: each agent reads the notes that its program saved in earlier sessions, and saves more.",
        "No: each agent starts with none of them and saves none. The notes on disk stay.",
        // The line for a yes, and the tables that it may stand in.
        "memories = \"program\"",
        "`[agents]`",
        "`[agents.streams.<stream>]`",
        "`[kinds.<kind>.agents]`",
        "`[repos.\"<repository>\".agents]`",
        // A no writes nothing.
        "Where the answer is no, write nothing",
    ] {
        assert!(skill.contains(words), "the skill holds no {words}");
    }
    assert_eq!(skill.matches("memories = ").count(), 1, "the one line");
}
