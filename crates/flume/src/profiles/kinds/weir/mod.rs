//! The kinds profile: every declaration, a repository's
//! `.config/flume.toml` at a revision, a launch's file and flume's own
//! built in, read through `weir-kinds`, with no reader of flume's own
//! (flume-defines-no-field-of-the-kind-format). The format's fields are
//! mapped onto the seam's types, and a declaration weir refuses is answered
//! as could not be read, naming every field that fails. A key that the
//! format does not name is refused too, with the closest that it does, but
//! for `doc` and `note`, words for a person, and a table close to no name,
//! which is another tool's and is passed over. An agents table is flume's
//! alone, so every key of it that flume does not read is refused
//! (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused,
//! flume-reads-only-the-places-and-stages-of-a-simple-kind). A held kind is
//! read back whatever keys it holds, so a place at work runs on
//! (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them). A kind that lands and declares `stages = []` is mapped
//! to a kind with no stages, which weir refuses on a kind that does not
//! land
//! (a-base-place-is-a-branch-the-merge-queue-lands-on-and-nothing-more).
//! Such a kind's `landing_fix`, the identity with its version of the kind
//! its fixes run as, and its `max_landing_fixes` are mapped onto the seam's
//! kind of its fixes and its bound, the identity spelled as weir's crate
//! spells it, which the core resolves at its place's launch as a launch's
//! name
//! (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats). A
//! kind's `lands_as`, the type that its places' work lands as, is given as
//! weir's crate reads it in both formats, and none where the kind gives
//! none (flume-lands-a-place-under-its-title-and-its-kinds-type). A
//! kind's `agents` table, and a `[kinds.<kind>]` table that gives settings
//! to a kind declared elsewhere, are weir's too: each is mapped onto the
//! seam's settings for every stage and for each stage it names, the latter
//! returned apart from the kinds
//! (a-kinds-agents-tables-are-returned-as-written); which declaration they
//! join, and whether the stages they name exist, are the core's to say.
//! Every agents table's `programs`, each program's own settings, is read by
//! flume's one reader of them, a file it names read as a prompt is
//! (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
//! A repository's `[context]` is flume's own table, each table in it a source
//! of context by its name: `run`, a command's words, or `file`, a path beside
//! the declaration, and `plugin`, the plugin that the source comes with. It is
//! read at the default branch alone
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
//! A prompt is a path relative to its declaration's file, read beside it:
//! at the same revision for a repository's, on disk for a launch's, and
//! from the binary for flume's own, whose versions are each a declaration
//! of its own with its prompts beside it, change@1 to change@15, chore@1
//! to chore@4, and fix@1 to fix@4 side by side, change@6 to change@15
//! statechart kinds.
//!
//! A statechart kind, a table holding `regions`, is read by weir-kinds into
//! its statechart
//! (a-statechart-kind-is-read-by-read-kinds-and-checked-whole) and mapped
//! onto the seam's kind with its statechart: its title, its table spelled
//! again as a declaration of it alone, and each state's stage parameters by
//! the state's path, a state's `prompt` in its `params` read beside the
//! declaration as a simple stage's prompt is, and its `standing`, the file
//! of its agents' standing instructions, the same way. `context`
//! beside them lists what its agents start with, in order, and an entry of a
//! simple stage's own `agents` gives it for that stage
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
//! `command` is the last key of `params` that weir does not name and the
//! profile reads: a command stage's program and its arguments as a list of words, its
//! program found beside the declaration as a prompt's path is, as the
//! repository's path in a repository's declaration and as the host's
//! absolute path beside a launch's file or in a package, and a word with no
//! `/` a program found by its name; `skills`, `tools`, `subagents` and
//! `plugins`, what the stage's sessions hold, are read there as an agents
//! table's are and added to those of each of its agents
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name);
//! every other key of `params` is the template's, and is not judged. A held statechart kind's text and the text of
//! the templates flume binds are read back by weir-kinds into the engine's
//! types at each settle, each statechart kind of the templates' text a
//! template by its name.
//!
//! flume's own kinds are packages, each read through weir-kinds' package
//! reader at its identity, `flume/<name>@<version>`, with its content's
//! hash over its declaration's and prompts' paths and bytes
//! (a-packages-content-hash-is-one-function). A kind as a launch or a role
//! names it is read by weir-kinds' reader of a kind's name, which spells it
//! back, and the identity of a kind of the repository's or a launch's,
//! which lies in no package, is read by weir-kinds' reader of an identity,
//! as is a package's (a-kinds-identity-is-its-source-name-and-version). The
//! repository's declaration is [`DECLARATION`] and its lock [`LOCK`], each
//! given the core by its path within the tree.
//!
//! A host's source is read through weir-kinds alone
//! (the-kind-format-is-weirs-and-read-through-weir-kinds-alone):
//!
//! - **Its listing**, read-source: every entry of its `kinds_dir`, through
//!   a link or not, that is a directory holding a `kind.toml` and whose
//!   name weir's reader reads, joined to the source's name by `/`, as a
//!   whole identity, in weir's order of identities; every entry of any
//!   other shape is ignored.
//! - **A package**, read-package: `<kinds_dir>/<name>@<version>/`, read by
//!   weir-kinds' reader of a package's folder at that identity, with its
//!   content's hash, each prompt read beside its `kind.toml`; a package
//!   weir refuses, or whose agents give an `env` or a program by a
//!   location, is answered as could not be read, naming the package and
//!   every field
//!   (a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself).
//! - **The repository's lock**, [`LOCK`] at a revision as git gives it, and
//!   **a lock on disk**, each read by weir-kinds' lock reader; no file is
//!   no lock.
//! - **A lock written**, spelled by weir-kinds' lock writer, written beside
//!   the lock and renamed over it, so a write that fails leaves the lock
//!   as it was and no reader sees half of one.
//!
//! [`source_fault`] says which names a host's source may not take: none
//! weir's reader refuses, and none of flume's own source, the repository's
//! or a launch's.
//!
//! The repository's binding is the declaration's `[profiles]` table at the
//! default branch as the host's copy holds it: the remote's as the copy
//! last fetched it, where the repository has a remote, and the local
//! default branch otherwise, with no call to a remote
//! (a-repositorys-kinds-are-read-at-its-bases-revision-and-its-binding-at-its-default-branch,
//! sluice-host-alone-fetches-and-only-when-an-act-asks).
//! No other tool's file is read to choose a profile
//! (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed). Beside
//! `[profiles]`, the repository's `[agents]` is flume's own table of its
//! declaration and no part of any kind: its settings for every kind it
//! runs, read from the sections weir returns unnamed with the kinds at
//! their revision, as a kind's agents table is but naming no stage, stream,
//! environment or pane. A launch's declaration and flume's own are not read
//! for it.

use crate::git::{self, tree_path, REMOTE};
use crate::own::{self, Reader};
use flume_seams::doors;
use flume_seams::{
    Binding, BindingHeld, BindingRead, ChartAgents, ChartStage, Charts, CommandProgram,
    ContextEntry, ContextRead, ContextSource, Deliverable, HeldFrom, Join, Kind, KindIdentity,
    KindNamed, KindSettings, KindStatechart, Kinds, KindsRead, LockEntry, LockRead, PackageRead,
    Packaged, Revision, Settings, SourceRead, Stage, StageCommand, CONTEXT_FROM,
};
use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use weir_kinds::toml::{Table, Value};
use weir_kinds::{Policy, Refusal, UnknownKey};

/// Where a repository declares its kinds and its binding, in its tree.
pub const DECLARATION: &str = ".config/flume.toml";

/// Where a repository's lock lies, in its tree and in a working copy.
pub const LOCK: &str = ".config/flume.lock";

/// The source of flume's own kinds: flume's name, as weir's identity
/// names a tool's own source (a-kinds-identity-is-its-source-name-and-version).
pub const OWN_SOURCE: &str = "flume";

/// One version of one of flume's own kinds, built into the binary: the
/// identity it is held at, as weir's reader is given it, its declaration
/// and each prompt it names by its path within the version's own
/// directory.
struct Own {
    identity: &'static str,
    declaration: &'static str,
    prompts: &'static [(&'static str, &'static str)],
}

/// Where a package declares its kind, at its root
/// (a-package-declares-one-kind-and-holds-no-symbolic-link).
const KIND_TOML: &str = "kind.toml";

/// flume's own kinds, one declaration per version, each in a directory of
/// its own under `own/`, `<name>@<version>/kind.toml` with its prompts
/// beside it under `prompts/`: change@1 to change@15 side by side, then
/// chore@1 to chore@4, then fix@1 to fix@4, each name's versions in
/// ascending order so its last is its newest. change@4 to change@15, chore@2 to
/// chore@4 and fix@2 to fix@4 give each stage's agent `full` and say in each prompt that
/// stopping short is its one way to ask
/// (flumes-own-kinds-give-their-agents-full-and-one-way-to-ask), change@5
/// to change@15 work each change through OpenSpec's own commands,
/// change@6 is change@5 as a statechart kind, its stages propose, apply and
/// verify
/// (each-next-version-of-a-family-kind-is-a-statechart-kind), change@7
/// is change@6's statechart whose prompts run the place's merge queue's
/// checks once, at verify, and never at a task
/// (a-stage-of-flumes-own-kinds-runs-the-checks-its-head-affects-once),
/// change@8 is change@7 whose apply and verify ask their caller by a
/// stop that needs an answer
/// (a-question-for-the-caller-needs-an-answer-and-found-work-is-what-a-stage-before-settles),
/// change@9 is change@8 whose propose and apply have their agent load
/// and follow Boom's proposing-claims skill before it proposes a claim
/// (a-rule-two-tools-apply-has-one-owner,
/// booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills),
/// change@10 is change@9 whose apply delivers only work that does all the
/// change names, or stops short naming each part it cannot do, and begins
/// its last words `partial:` where the change allows a partial result
/// (a-stage-of-flumes-own-kinds-delivers-all-its-place-names-or-stops-short),
/// change@11 is change@10 whose apply carries no `partial:` line and
/// whose propose writes a change whose tasks cover all the change names, or
/// stops short naming each part it cannot cover: a delivery is all its
/// place's name says, never a part of it (the person, 2026-12-18, "It seems
/// unambiguous to me"), change@12 is change@11 whose verify writes
/// nothing inside the place while the checks run, its report among it
/// (a-steps-report-is-written-where-no-gate-reads),
/// change@13 is change@12 whose stages each give their agent's program
/// its own auto-compact window, a larger one for propose and verify, which
/// compare, than for apply, which builds
/// (each-stage-of-a-kind-declares-its-agents-window),
/// and change@14 is change@13 whose agents make one commit for the proposal,
/// one for each task and one for the archive
/// (flumes-kinds-make-one-commit-for-each-task-with-its-tick), whose propose
/// has its tasks name the tests of what the change touches where the merge
/// queue runs none, and holds the launch's brief and reads what it names
/// before it writes, and whose landing is a `feat`
/// (flume-lands-a-place-under-its-title-and-its-kinds-type). chore@3 and
/// fix@3 are chore@2 and fix@2 whose prompt has its agent leave to the merge
/// queue what the merge queue checks, read what the brief names before it
/// writes and search the rules where the brief names none, and gives a
/// retry's words last, and a landing of fix@3 is a `fix`. Each stage of these
/// three names the skills and the tools that its session starts with, and
/// each lists the context that its agent starts with, change@14's apply none
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
/// Each of their prompts holds four standing lines
/// (an-agent-ends-only-the-processes-it-started,
/// an-agent-in-a-place-calls-no-git-remote-where-sluice-runs). change@14's
/// propose has its agent name each rule that the work must keep
/// (a-plan-and-a-brief-name-each-rule-that-their-work-must-keep) and put all
/// that binds the work into the change. Its apply starts with the change
/// alone, and stops short where a task leaves something open. Its verify
/// holds the brief, and has its agent hold the change against the rules and
/// open each artifact that the brief names
/// (a-stage-that-plans-holds-the-context-and-a-stage-that-builds-from-a-plan-holds-the-plan,
/// an-agents-start-links-each-file-that-its-rules-came-from).
/// change@15, chore@4 and fix@4 are change@14, chore@3 and fix@3, each of
/// whose prompts says in one line more, after its standing lines, that its
/// agent writes about a person only what was said, a pronoun too.
/// A released version's content never changes
/// (a-kinds-content-matches-its-locks-hash-at-each-launch).
const OWN: &[Own] = &[
    Own {
        identity: "flume/change@1",
        declaration: include_str!("own/change@1/kind.toml"),
        prompts: &[
            (
                "prompts/change-construct.md",
                include_str!("own/change@1/prompts/change-construct.md"),
            ),
            (
                "prompts/change-code.md",
                include_str!("own/change@1/prompts/change-code.md"),
            ),
            (
                "prompts/change-verify.md",
                include_str!("own/change@1/prompts/change-verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/change@2",
        declaration: include_str!("own/change@2/kind.toml"),
        prompts: &[
            (
                "prompts/change-construct.md",
                include_str!("own/change@2/prompts/change-construct.md"),
            ),
            (
                "prompts/change-code.md",
                include_str!("own/change@2/prompts/change-code.md"),
            ),
            (
                "prompts/change-verify.md",
                include_str!("own/change@2/prompts/change-verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/change@3",
        declaration: include_str!("own/change@3/kind.toml"),
        prompts: &[
            (
                "prompts/change-construct.md",
                include_str!("own/change@3/prompts/change-construct.md"),
            ),
            (
                "prompts/change-code.md",
                include_str!("own/change@3/prompts/change-code.md"),
            ),
            (
                "prompts/change-verify.md",
                include_str!("own/change@3/prompts/change-verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/change@4",
        declaration: include_str!("own/change@4/kind.toml"),
        prompts: &[
            (
                "prompts/change-construct.md",
                include_str!("own/change@4/prompts/change-construct.md"),
            ),
            (
                "prompts/change-code.md",
                include_str!("own/change@4/prompts/change-code.md"),
            ),
            (
                "prompts/change-verify.md",
                include_str!("own/change@4/prompts/change-verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/change@5",
        declaration: include_str!("own/change@5/kind.toml"),
        prompts: &[
            (
                "prompts/change-construct.md",
                include_str!("own/change@5/prompts/change-construct.md"),
            ),
            (
                "prompts/change-code.md",
                include_str!("own/change@5/prompts/change-code.md"),
            ),
            (
                "prompts/change-verify.md",
                include_str!("own/change@5/prompts/change-verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/change@6",
        declaration: include_str!("own/change@6/kind.toml"),
        prompts: &[
            (
                "prompts/propose.md",
                include_str!("own/change@6/prompts/propose.md"),
            ),
            (
                "prompts/apply.md",
                include_str!("own/change@6/prompts/apply.md"),
            ),
            (
                "prompts/verify.md",
                include_str!("own/change@6/prompts/verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/change@7",
        declaration: include_str!("own/change@7/kind.toml"),
        prompts: &[
            (
                "prompts/propose.md",
                include_str!("own/change@7/prompts/propose.md"),
            ),
            (
                "prompts/apply.md",
                include_str!("own/change@7/prompts/apply.md"),
            ),
            (
                "prompts/verify.md",
                include_str!("own/change@7/prompts/verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/change@8",
        declaration: include_str!("own/change@8/kind.toml"),
        prompts: &[
            (
                "prompts/propose.md",
                include_str!("own/change@8/prompts/propose.md"),
            ),
            (
                "prompts/apply.md",
                include_str!("own/change@8/prompts/apply.md"),
            ),
            (
                "prompts/verify.md",
                include_str!("own/change@8/prompts/verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/change@9",
        declaration: include_str!("own/change@9/kind.toml"),
        prompts: &[
            (
                "prompts/propose.md",
                include_str!("own/change@9/prompts/propose.md"),
            ),
            (
                "prompts/apply.md",
                include_str!("own/change@9/prompts/apply.md"),
            ),
            (
                "prompts/verify.md",
                include_str!("own/change@9/prompts/verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/change@10",
        declaration: include_str!("own/change@10/kind.toml"),
        prompts: &[
            (
                "prompts/propose.md",
                include_str!("own/change@10/prompts/propose.md"),
            ),
            (
                "prompts/apply.md",
                include_str!("own/change@10/prompts/apply.md"),
            ),
            (
                "prompts/verify.md",
                include_str!("own/change@10/prompts/verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/change@11",
        declaration: include_str!("own/change@11/kind.toml"),
        prompts: &[
            (
                "prompts/propose.md",
                include_str!("own/change@11/prompts/propose.md"),
            ),
            (
                "prompts/apply.md",
                include_str!("own/change@11/prompts/apply.md"),
            ),
            (
                "prompts/verify.md",
                include_str!("own/change@11/prompts/verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/change@12",
        declaration: include_str!("own/change@12/kind.toml"),
        prompts: &[
            (
                "prompts/propose.md",
                include_str!("own/change@12/prompts/propose.md"),
            ),
            (
                "prompts/apply.md",
                include_str!("own/change@12/prompts/apply.md"),
            ),
            (
                "prompts/verify.md",
                include_str!("own/change@12/prompts/verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/change@13",
        declaration: include_str!("own/change@13/kind.toml"),
        prompts: &[
            (
                "prompts/propose.md",
                include_str!("own/change@13/prompts/propose.md"),
            ),
            (
                "prompts/apply.md",
                include_str!("own/change@13/prompts/apply.md"),
            ),
            (
                "prompts/verify.md",
                include_str!("own/change@13/prompts/verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/change@14",
        declaration: include_str!("own/change@14/kind.toml"),
        prompts: &[
            (
                "prompts/propose.md",
                include_str!("own/change@14/prompts/propose.md"),
            ),
            (
                "prompts/apply.md",
                include_str!("own/change@14/prompts/apply.md"),
            ),
            (
                "prompts/verify.md",
                include_str!("own/change@14/prompts/verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/change@15",
        declaration: include_str!("own/change@15/kind.toml"),
        prompts: &[
            (
                "prompts/propose.md",
                include_str!("own/change@15/prompts/propose.md"),
            ),
            (
                "prompts/apply.md",
                include_str!("own/change@15/prompts/apply.md"),
            ),
            (
                "prompts/verify.md",
                include_str!("own/change@15/prompts/verify.md"),
            ),
        ],
    },
    Own {
        identity: "flume/chore@1",
        declaration: include_str!("own/chore@1/kind.toml"),
        prompts: &[(
            "prompts/code.md",
            include_str!("own/chore@1/prompts/code.md"),
        )],
    },
    Own {
        identity: "flume/chore@2",
        declaration: include_str!("own/chore@2/kind.toml"),
        prompts: &[(
            "prompts/code.md",
            include_str!("own/chore@2/prompts/code.md"),
        )],
    },
    Own {
        identity: "flume/chore@3",
        declaration: include_str!("own/chore@3/kind.toml"),
        prompts: &[(
            "prompts/code.md",
            include_str!("own/chore@3/prompts/code.md"),
        )],
    },
    Own {
        identity: "flume/chore@4",
        declaration: include_str!("own/chore@4/kind.toml"),
        prompts: &[(
            "prompts/code.md",
            include_str!("own/chore@4/prompts/code.md"),
        )],
    },
    Own {
        identity: "flume/fix@1",
        declaration: include_str!("own/fix@1/kind.toml"),
        prompts: &[("prompts/code.md", include_str!("own/fix@1/prompts/code.md"))],
    },
    Own {
        identity: "flume/fix@2",
        declaration: include_str!("own/fix@2/kind.toml"),
        prompts: &[("prompts/code.md", include_str!("own/fix@2/prompts/code.md"))],
    },
    Own {
        identity: "flume/fix@3",
        declaration: include_str!("own/fix@3/kind.toml"),
        prompts: &[("prompts/code.md", include_str!("own/fix@3/prompts/code.md"))],
    },
    Own {
        identity: "flume/fix@4",
        declaration: include_str!("own/fix@4/kind.toml"),
        prompts: &[("prompts/code.md", include_str!("own/fix@4/prompts/code.md"))],
    },
];

/// The kinds profile over weir's kind format.
#[derive(Clone, Copy, Debug, Default)]
pub struct Weir;

impl Kinds for Weir {
    /// Each file of the kinds read at the revision in flume's own
    /// process, with no git process (flumes-reads-start-no-git-process).
    fn read_kinds(&self, repository: &str, revision: &Revision) -> KindsRead {
        let reader = git::Reader::at(repository);
        if let Err(reason) = reader.commit(&revision.0) {
            return KindsRead::CouldNotRead { reason };
        }
        let text = match reader.file(&revision.0, DECLARATION) {
            Ok(Some(text)) => text,
            Ok(None) => {
                return KindsRead::Read {
                    kinds: vec![],
                    settings: BTreeMap::new(),
                    agents: Box::default(),
                }
            }
            Err(reason) => return KindsRead::CouldNotRead { reason },
        };
        read_in_tree(
            &text,
            &|at| reader.file(&revision.0, at),
            &revision.to_string(),
        )
    }

    fn read_declaration(&self, declaration: &str) -> KindsRead {
        let file = Path::new(declaration);
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) => {
                return KindsRead::CouldNotRead {
                    reason: format!("{declaration} could not be read: {error}"),
                }
            }
        };
        let directory = file.parent().unwrap_or(Path::new(""));
        read(&text, Whose::Launch, &|path| {
            let at = directory.join(path);
            std::fs::read_to_string(&at)
                .map(|text| (at.display().to_string(), text))
                .map_err(|error| format!("{} could not be read: {error}", at.display()))
        })
    }

    /// Each version of flume's own kinds as a package, read through
    /// weir-kinds' package reader over its declaration and prompts by
    /// their paths within its version's directory, at the identity it is
    /// held at, with its content's hash over those paths and bytes; thirteen
    /// versions of `change` and three each of `chore` and `fix` among them.
    fn flumes_own(&self) -> Vec<Packaged> {
        OWN.iter()
            .map(|own| {
                own_package(own).unwrap_or_else(|reason| {
                    panic!(
                        "flume's own {} is built in and reads: {reason}",
                        own.identity
                    )
                })
            })
            .collect()
    }

    /// `.config/flume.toml`'s `[profiles]` at the default branch as the
    /// host's copy holds it, as [`Kinds::read_binding_held`] reads it,
    /// with no call to a remote
    /// (sluice-host-alone-fetches-and-only-when-an-act-asks).
    fn read_binding(&self, repository: &str) -> BindingRead {
        match binding_held(repository) {
            Ok(BindingHeld::Read { binding, .. }) => BindingRead::Read { binding },
            Ok(BindingHeld::CouldNotRead { reason }) | Err(reason) => {
                BindingRead::CouldNotRead { reason }
            }
        }
    }

    /// `.config/flume.toml`'s `[profiles]` at `branch` as the host's copy
    /// holds it, `origin/<branch>` as the last fetch left it, else the
    /// repository's own branch, with no call to a remote
    /// (flumes-reads-start-no-git-process).
    fn read_binding_on(&self, repository: &str, branch: &str) -> BindingRead {
        match binding_on(&git::Reader::at(repository), branch.to_string()) {
            Ok(BindingHeld::Read { binding, .. }) => BindingRead::Read { binding },
            Ok(BindingHeld::CouldNotRead { reason }) | Err(reason) => {
                BindingRead::CouldNotRead { reason }
            }
        }
    }

    /// `.config/flume.toml`'s `[profiles]` at the default branch as the
    /// repository holds it, fetching nothing: `origin/<branch>` as the
    /// last fetch left it, else the repository's own branch
    /// (status-reads-a-repositorys-binding-as-it-holds-its-default-branch-and-fetches-nothing).
    fn read_binding_held(&self, repository: &str) -> BindingHeld {
        match binding_held(repository) {
            Ok(held) => held,
            Err(reason) => BindingHeld::CouldNotRead { reason },
        }
    }

    /// `.config/flume.toml`'s `[context]` and each file that it names, at the
    /// default branch as the host's copy holds it, with no call to a remote
    /// (flumes-reads-start-no-git-process).
    fn read_context(&self, repository: &str) -> ContextRead {
        match sources_held(repository) {
            Ok(sources) => ContextRead::Read { sources },
            Err(reason) => ContextRead::CouldNotRead { reason },
        }
    }

    /// The held text and the stage template's, each read by weir-kinds to
    /// exactly one statechart kind, the template keyed by its name; refused
    /// naming which could not be read and why.
    fn read_statechart(&self, kind: &KindStatechart, template: &str) -> Result<Charts, String> {
        let chart = one_statechart(&kind.text)
            .map_err(|why| format!("the held statechart kind \"{}\" {why}", kind.title))?;
        let templates =
            every_statechart(template).map_err(|why| format!("the templates' text {why}"))?;
        doors::chart(&chart)?;
        Ok(Charts { chart, templates })
    }

    fn read_named(&self, text: &str) -> Result<KindNamed, String> {
        let named: weir_kinds::NamedKind = text
            .parse()
            .map_err(|refusal: weir_kinds::NameRefusal| refusal.to_string())?;
        let version = named
            .version()
            .map(|version| {
                u32::try_from(version)
                    .map_err(|_| format!("`{text}` names a version more than flume counts"))
            })
            .transpose()?;
        Ok(KindNamed {
            source: named.source().map(str::to_string),
            name: named.name().to_string(),
            version,
            spelled: named.to_string(),
        })
    }

    fn identity_of(&self, source: &str, name: &str, version: u32) -> Result<KindIdentity, String> {
        let held = held_at(source, &format!("{name}@{version}"))?;
        let mut problems = vec![];
        let identity = map_identity(&held, &mut problems);
        if problems.is_empty() {
            Ok(identity)
        } else {
            Err(problems.join("; "))
        }
    }

    fn declaration_path(&self) -> Option<String> {
        Some(DECLARATION.into())
    }

    fn lock_path(&self) -> Option<String> {
        Some(LOCK.into())
    }

    fn read_source(&self, source: &str, kinds_dir: &str) -> SourceRead {
        let dir = Path::new(kinds_dir);
        let unread = |words: String| SourceRead::CouldNotRead {
            reason: format!("{kinds_dir}, the directory of the source {source}, {words}"),
        };
        if let Err(refusal) = weir_kinds::check_name(source) {
            return SourceRead::CouldNotRead {
                reason: format!("the source {refusal}"),
            };
        }
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return unread("does not exist".into())
            }
            Err(error) => return unread(format!("could not be read: {error}")),
        };
        let mut held = BTreeSet::new();
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => return unread(format!("could not be read: {error}")),
            };
            let Some(name) = entry.file_name().to_str().map(str::to_string) else {
                continue;
            };
            let Ok(identity) = held_at(source, &name) else {
                continue;
            };
            if entry.path().join(KIND_TOML).is_file() {
                held.insert(identity);
            }
        }
        let kinds = held
            .iter()
            .filter_map(|identity| {
                let mut problems = vec![];
                let identity = map_identity(identity, &mut problems);
                problems.is_empty().then_some(identity)
            })
            .collect();
        SourceRead::Read { kinds }
    }

    fn read_package(&self, source: &str, kinds_dir: &str, name: &str, version: u32) -> PackageRead {
        let unread = |reason: String| PackageRead::CouldNotRead { reason };
        let entry = format!("{name}@{version}");
        let held = match held_at(source, &entry) {
            Ok(held) => held,
            Err(reason) => return unread(reason),
        };
        let dir = Path::new(kinds_dir).join(&entry);
        if !dir.exists() {
            return unread(format!(
                "the source {source} holds no {entry}: {} does not exist",
                dir.display()
            ));
        }
        let refused_at = |problems: String| {
            unread(format!(
                "the package {held} at {}: {problems}",
                dir.display()
            ))
        };
        let package = match weir_kinds::read_package_dir(&dir, &held) {
            Ok(package) => package,
            Err(refusal) => return refused_at(refused(&refusal)),
        };
        let mut problems = vec![];
        let identity = map_identity(&package.identity, &mut problems);
        let beside = |path: &str| in_package(&dir, path);
        let kind = map_package_kind(&package.kind, &beside, &mut problems);
        if !problems.is_empty() {
            return unread(format!(
                "the package {held} at {}: {}",
                dir.join(KIND_TOML).display(),
                problems.join("; ")
            ));
        }
        PackageRead::Read {
            package: Box::new(Packaged {
                identity,
                kind,
                hash: package.hash.to_string(),
                dir: Some(dir.to_string_lossy().into_owned()),
            }),
        }
    }

    fn read_lock_at(&self, repository: &str, revision: &Revision) -> LockRead {
        let reader = git::Reader::at(repository);
        if let Err(reason) = reader.commit(&revision.0) {
            return LockRead::CouldNotRead { reason };
        }
        match reader.file(&revision.0, LOCK) {
            Ok(None) => LockRead::None,
            Ok(Some(text)) => lock_read(&text, &format!("{LOCK} at {revision}")),
            Err(reason) => LockRead::CouldNotRead { reason },
        }
    }

    fn read_lock_file(&self, path: &str) -> LockRead {
        match std::fs::read_to_string(path) {
            Ok(text) => lock_read(&text, path),
            Err(error) if error.kind() == ErrorKind::NotFound => LockRead::None,
            Err(error) => LockRead::CouldNotRead {
                reason: format!("{path} could not be read: {error}"),
            },
        }
    }

    fn write_lock(&self, path: &str, entries: &[LockEntry]) -> Result<(), String> {
        let mut lock = weir_kinds::Lock::default();
        for entry in entries {
            let identity: weir_kinds::Identity = entry
                .kind
                .spelled
                .parse()
                .map_err(|refusal: weir_kinds::NameRefusal| refusal.to_string())?;
            let hash: weir_kinds::ContentHash = entry
                .hash
                .parse()
                .map_err(|refusal: weir_kinds::HashRefusal| refusal.to_string())?;
            if let Some(given) = lock
                .entries
                .get(&identity)
                .filter(|given| given.hash != hash)
            {
                return Err(format!(
                    "{identity} is given at two hashes, {} and {hash}, and a lock records an identity once",
                    given.hash
                ));
            }
            lock.entries.insert(
                identity,
                weir_kinds::LockEntry {
                    hash,
                    sections: Table::new(),
                },
            );
        }
        write_beside(Path::new(path), &weir_kinds::spell_lock(&lock))
            .map_err(|reason| format!("the lock {path} could not be written: {reason}"))
    }
}

/// The kind that `text` names by its source and its name, as `flume/fix`,
/// or by its version too, as `flume/fix@3`, read by weir's reader of a
/// kind's name; refused where it names no source.
pub fn named_with_source(text: &str) -> Result<KindNamed, String> {
    let named = Weir.read_named(text)?;
    if named.source.is_none() {
        return Err(format!(
            "`{text}` names no source: a kind stands here by its source and its name, as `flume/fix`, or by its version too, as `flume/fix@3`"
        ));
    }
    Ok(named)
}

/// Why `name` cannot be the name of a source the host declares: one weir's
/// reader refuses as a name, or the source of flume's own kinds, the
/// repository's or a launch's; none where it can be.
pub fn source_fault(name: &str) -> Option<String> {
    if let Err(refusal) = weir_kinds::check_name(name) {
        return Some(format!("its name {refusal}"));
    }
    let whose = match name {
        OWN_SOURCE => "flume's own kinds",
        weir_kinds::REPO => "the repository's kinds",
        weir_kinds::LAUNCH => "a launch's kinds",
        _ => return None,
    };
    Some(format!(
        "its name `{name}` is the source of {whose}, which no host declares"
    ))
}

/// The identity a package of the source `source` is held at, its
/// directory named `entry`, `<name>@<version>`, as weir's reader reads the
/// two joined (a-kinds-identity-is-its-source-name-and-version).
fn held_at(source: &str, entry: &str) -> Result<weir_kinds::Identity, String> {
    format!("{source}/{entry}")
        .parse()
        .map_err(|refusal: weir_kinds::NameRefusal| refusal.to_string())
}

/// A lock's text, `named` as its reader names it, read by weir's lock
/// reader (a-lock-of-kinds-records-each-identity-once-with-its-hash).
fn lock_read(text: &str, named: &str) -> LockRead {
    let lock = match weir_kinds::read_lock(text) {
        Ok(lock) => lock,
        Err(refusal) => {
            return LockRead::CouldNotRead {
                reason: format!("{named}: {}", refused(&refusal)),
            }
        }
    };
    let mut problems = vec![];
    let entries = lock
        .entries
        .iter()
        .map(|(identity, entry)| LockEntry {
            kind: map_identity(identity, &mut problems),
            hash: entry.hash.to_string(),
        })
        .collect();
    if problems.is_empty() {
        LockRead::Read { entries }
    } else {
        LockRead::CouldNotRead {
            reason: format!("{named}: {}", problems.join("; ")),
        }
    }
}

/// `text` written whole at `file`: written beside it, under a name of its
/// own that begins with `.`, and renamed over it, its directory made where
/// it is missing; the file as it was where any step fails.
fn write_beside(file: &Path, text: &str) -> Result<(), String> {
    let name = file
        .file_name()
        .ok_or_else(|| format!("{} names no file", file.display()))?;
    if let Some(dir) = file.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    }
    let beside = file.with_file_name(format!(
        ".{}.{}.tmp",
        name.to_string_lossy(),
        std::process::id()
    ));
    let written = std::fs::write(&beside, text)
        .and_then(|()| std::fs::rename(&beside, file))
        .map_err(|error| error.to_string());
    if written.is_err() {
        let _ = std::fs::remove_file(&beside);
    }
    written
}

/// One version of flume's own kinds read as a package.
fn own_package(own: &Own) -> Result<Packaged, String> {
    let held: weir_kinds::Identity = own
        .identity
        .parse()
        .map_err(|refusal: weir_kinds::NameRefusal| refusal.to_string())?;
    let files = std::iter::once((KIND_TOML, own.declaration)).chain(own.prompts.iter().copied());
    let package = weir_kinds::read_package(files, &held).map_err(|refusal| refused(&refusal))?;
    let mut problems = vec![];
    let identity = map_identity(&package.identity, &mut problems);
    let beside = |path: &str| {
        std::iter::once(&(KIND_TOML, own.declaration))
            .chain(own.prompts)
            .find(|(at, _)| *at == path)
            .map(|(at, text)| (at.to_string(), text.to_string()))
            .ok_or_else(|| format!("{path} is not built in"))
    };
    let kind = map_package_kind(&package.kind, &beside, &mut problems);
    if !problems.is_empty() {
        return Err(problems.join("; "));
    }
    Ok(Packaged {
        identity,
        kind,
        hash: package.hash.to_string(),
        dir: None,
    })
}

/// A file of the package at `dir` by its path within it, with the path
/// read: a path that leaves the package, by `..`, an absolute path or a
/// link, is refused, so a prompt or a program's settings file reads
/// nothing outside it
/// (a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself).
fn in_package(dir: &Path, path: &str) -> Result<(String, String), String> {
    let outside = || format!("{path} lies outside the package");
    if Path::new(path).is_absolute() {
        return Err(outside());
    }
    let within = tree_path("", path).ok_or_else(outside)?;
    let at = dir.join(within);
    let unread = |error: std::io::Error| format!("{} could not be read: {error}", at.display());
    let real = at.canonicalize().map_err(unread)?;
    let root = dir.canonicalize().map_err(unread)?;
    if !real.starts_with(&root) {
        return Err(outside());
    }
    std::fs::read_to_string(&real)
        .map(|text| (at.display().to_string(), text))
        .map_err(unread)
}

/// An identity as weir's reader gave it, mapped onto the seam's with its
/// parts and weir's spelling.
fn map_identity(identity: &weir_kinds::Identity, problems: &mut Vec<String>) -> KindIdentity {
    let version = u32::try_from(identity.version()).unwrap_or_else(|_| {
        problems.push(format!("{identity}: its version is more than flume counts"));
        0
    });
    KindIdentity {
        source: identity.source().to_string(),
        name: identity.name().to_string(),
        version,
        spelled: identity.to_string(),
    }
}

/// The binding at the default branch as the repository holds it, with
/// the declaration's path where that revision holds one: `origin`'s as
/// the copy last fetched it, else the repository's own branch, with no
/// call to a remote, read in flume's own process with no git process
/// (flumes-reads-start-no-git-process).
fn binding_held(repository: &str) -> Result<BindingHeld, String> {
    let (reader, branch) = at_default(repository)?;
    binding_on(&reader, branch)
}

/// A reader of `repository` and its default branch. It reads in the common
/// git directory, as [`crate::host::history::GitHistory`] does, so a worktree
/// of the repository names the same branch as the repository, whatever branch
/// the worktree is on.
fn at_default(repository: &str) -> Result<(git::Reader, String), String> {
    let none = |reason| format!("{repository} names no default branch: {reason}");
    let common = git::Reader::at(repository).common_dir().map_err(none)?;
    let reader = git::Reader::at(&common);
    let branch = reader.default_branch().map_err(none)?;
    Ok((reader, branch))
}

/// The declaration read at `branch` as the copy holds it, `origin`'s as the
/// copy last fetched it, else the repository's own branch, with no call to a
/// remote: the revision, which of the two it is, and the text, none where
/// the revision holds no declaration.
fn declared_on(
    reader: &git::Reader,
    branch: &str,
) -> Result<(Revision, HeldFrom, Option<String>), String> {
    let tracking = format!("refs/remotes/{REMOTE}/{branch}");
    let origin = reader.remotes()?.iter().any(|remote| remote == REMOTE);
    let (revision, from) = match reader.commit(&tracking) {
        Ok(revision) if origin => (revision, HeldFrom::Origin),
        _ => (
            reader.commit(&format!("refs/heads/{branch}"))?,
            HeldFrom::Local,
        ),
    };
    let text = reader.file(&revision, DECLARATION)?;
    Ok((Revision(revision), from, text))
}

/// `.config/flume.toml`'s `[profiles]` read at `branch`, as [`declared_on`]
/// reads the declaration.
fn binding_on(reader: &git::Reader, branch: String) -> Result<BindingHeld, String> {
    let (revision, from, text) = declared_on(reader, &branch)?;
    let binding = match &text {
        Some(text) => {
            profiles(text).map_err(|reason| format!("{DECLARATION} at {revision}: {reason}"))?
        }
        None => Binding::default(),
    };
    Ok(BindingHeld::Read {
        branch,
        revision,
        from,
        declaration: text.map(|_| DECLARATION.to_string()),
        binding,
    })
}

/// The sources that `.config/flume.toml` names at the default branch, as
/// [`declared_on`] reads the declaration, each file's text read at the same
/// revision.
fn sources_held(repository: &str) -> Result<BTreeMap<String, ContextSource>, String> {
    let (reader, branch) = at_default(repository)?;
    let (revision, _, text) = declared_on(&reader, &branch)?;
    let Some(text) = text else {
        return Ok(BTreeMap::new());
    };
    let beside = |path: &str| {
        let in_tree = tree_path(&declarations_folder(), path)
            .ok_or_else(|| format!("{path} lies outside the repository"))?;
        let text = reader
            .file(&revision.0, &in_tree)?
            .ok_or_else(|| format!("{in_tree} is not in the revision"))?;
        Ok((in_tree, text))
    };
    let mut sources = root_of(&text)
        .and_then(|root| crate::context::sources_of(root.get("context"), &beside))
        .map_err(|reason| format!("{DECLARATION} at {revision}: {reason}"))?;
    for source in sources.values_mut() {
        source.set_in = Some(DECLARATION.to_string());
    }
    Ok(sources)
}

/// The folder of the declaration in a repository's tree, which each path
/// that it names is relative to.
fn declarations_folder() -> String {
    Path::new(DECLARATION)
        .parent()
        .map(|parent| parent.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A declaration's tables.
fn root_of(text: &str) -> Result<Table, String> {
    text.parse()
        .map_err(|error: weir_kinds::toml::de::Error| error.message().trim().to_string())
}

/// The binding a declaration's `[profiles]` table names. The table is
/// flume's own, beside the kinds, so it is read whether or not the kinds
/// read.
fn profiles(text: &str) -> Result<Binding, String> {
    let root = root_of(text)?;
    let Some(table) = root.get("profiles") else {
        return Ok(Binding::default());
    };
    let Some(table) = table.as_table() else {
        return Err("profiles: must be a table naming a profile for each seam".into());
    };
    let mut problems = vec![];
    let mut named = |seam: &str| match table.get(seam) {
        None => None,
        Some(Value::String(name)) if !name.is_empty() => Some(name.clone()),
        Some(_) => {
            problems.push(format!("profiles.{seam}: must be a profile's name"));
            None
        }
    };
    let binding = Binding {
        place: named("place"),
        change: named("change"),
        merge_queue: named("merge_queue"),
        claims: named("claims"),
    };
    if problems.is_empty() {
        Ok(binding)
    } else {
        Err(problems.join("; "))
    }
}

/// Whose declaration is read: a repository's, which alone gives
/// `[agents]` for every kind, or a launch's; flume's own and a host's
/// source's are packages, read by weir's package reader.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Whose {
    Repository,
    Launch,
}

/// A repository's kinds from its declaration's `text`, each file the
/// declaration names read by `file` from its path in the repository's tree
/// at the revision `at` names; a path outside the tree, or one the
/// revision lacks, fails the read naming it.
fn read_in_tree(
    text: &str,
    file: &dyn Fn(&str) -> Result<Option<String>, String>,
    at: &str,
) -> KindsRead {
    let directory = declarations_folder();
    read(text, Whose::Repository, &|path| {
        let in_tree = tree_path(&directory, path)
            .ok_or_else(|| format!("{path} lies outside the repository"))?;
        let text = file(&in_tree)?.ok_or_else(|| format!("{in_tree} is not in {at}"))?;
        Ok((in_tree, text))
    })
}

/// What the working copy at `top` declares, read from its files as they
/// stand and with what a launch would refuse of them: the kinds of its
/// declaration, where it has one, with the settings beside them, and each
/// package at `packages`, a package's folder or a folder that holds
/// packages. The identity of each kind, or every fault. It starts nothing,
/// writes nothing and calls no other process.
pub fn check(top: &Path, packages: &[PathBuf]) -> Result<Vec<String>, String> {
    let mut kinds = vec![];
    let mut faults = vec![];
    let declaration = top.join(DECLARATION);
    match in_folder(top, DECLARATION) {
        Ok(None) if packages.is_empty() => faults.push(format!(
            "{} does not exist, and no package is named",
            declaration.display()
        )),
        Ok(None) => {}
        Ok(Some(text)) => match read_in_tree(
            &text,
            &|path| in_folder(top, path),
            &top.display().to_string(),
        ) {
            KindsRead::Read { kinds: read, .. } => kinds.extend(
                read.iter()
                    .map(|kind| format!("{}/{}@{}", weir_kinds::REPO, kind.name, kind.version)),
            ),
            KindsRead::CouldNotRead { reason } => {
                faults.push(format!("{}: {reason}", declaration.display()));
            }
        },
        Err(reason) => faults.push(reason),
    }
    for folder in packages {
        match packages_at(folder) {
            Err(reason) => faults.push(reason),
            Ok(held) => {
                for (dir, name, version) in held {
                    match Weir.read_package(weir_kinds::REPO, &dir, &name, version) {
                        PackageRead::Read { package } => kinds.push(package.identity.spelled),
                        PackageRead::CouldNotRead { reason } => faults.push(reason),
                    }
                }
            }
        }
    }
    match faults.is_empty() {
        true => Ok(kinds),
        false => Err(faults.join("; ")),
    }
}

/// The file at `path` under the folder `top`, none where there is none.
fn in_folder(top: &Path, path: &str) -> Result<Option<String>, String> {
    let file = top.join(path);
    match std::fs::read_to_string(&file) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{} could not be read: {error}", file.display())),
    }
}

/// The packages at `folder`, each by the folder that holds it, its name and
/// its version: the one that `folder` is, where it holds a `kind.toml`, else
/// each that it holds; refused where there is none.
fn packages_at(folder: &Path) -> Result<Vec<(String, String, u32)>, String> {
    let shown = |dir: &Path| dir.to_string_lossy().into_owned();
    if folder.join(KIND_TOML).is_file() {
        let real = folder
            .canonicalize()
            .map_err(|error| format!("{} could not be read: {error}", folder.display()))?;
        let entry = real
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut problems = vec![];
        let identity = held_at(weir_kinds::REPO, &entry)
            .map(|held| map_identity(&held, &mut problems))
            .map_err(|reason| {
                format!(
                    "{} is no folder of a package, which is named <name>@<version>: {reason}",
                    folder.display()
                )
            })?;
        if !problems.is_empty() {
            return Err(problems.join("; "));
        }
        let dir = shown(real.parent().unwrap_or(Path::new("/")));
        return Ok(vec![(dir, identity.name, identity.version)]);
    }
    let dir = shown(folder);
    match Weir.read_source(weir_kinds::REPO, &dir) {
        SourceRead::CouldNotRead { reason } => Err(reason),
        SourceRead::Read { kinds } if kinds.is_empty() => Err(format!(
            "{dir} is no package and holds none, a folder <name>@<version> with a {KIND_TOML}"
        )),
        SourceRead::Read { kinds } => Ok(kinds
            .into_iter()
            .map(|kind| (dir.clone(), kind.name, kind.version))
            .collect()),
    }
}

/// Every kind a declaration's text holds, its prompts and its agents
/// tables' settings files read by `beside` from their paths, the settings
/// it gives kinds it does not declare, and, for a repository's, its
/// settings for every kind; or every field that fails it.
fn read(text: &str, whose: Whose, beside: Reader) -> KindsRead {
    let declaration = match weir_kinds::read_kinds(text) {
        Ok(declaration) => declaration,
        Err(refusal) => {
            return KindsRead::CouldNotRead {
                reason: refused(&refusal),
            }
        }
    };
    let mut problems = vec![];
    let mut kinds: Vec<Kind> = declaration
        .kinds
        .values()
        .map(|kind| map_kind(kind, beside, &mut problems))
        .collect();
    if !declaration.statecharts.is_empty() {
        let tables = weir_kinds::toml::from_str::<Table>(text).unwrap_or_default();
        kinds.extend(declaration.statecharts.values().map(|kind| {
            let tree = whose == Whose::Repository;
            map_statechart(kind, &tables, beside, tree, &mut problems)
        }));
        kinds.sort_by(|a, b| a.name.cmp(&b.name));
    }
    let settings = declaration
        .settings
        .values()
        .map(|given| {
            refuse_unknown(&given.unknown_keys(), &mut problems);
            let at = format!("kinds.{}.agents", given.name);
            (
                given.name.clone(),
                map_agents(&given.agents, &at, beside, &mut problems),
            )
        })
        .collect();
    let agents = match whose {
        Whose::Repository => every_kind(&declaration.sections, beside, &mut problems),
        Whose::Launch => Settings::default(),
    };
    if problems.is_empty() {
        KindsRead::Read {
            kinds,
            settings,
            agents: Box::new(agents),
        }
    } else {
        KindsRead::CouldNotRead {
            reason: problems.join("; "),
        }
    }
}

/// A repository's `[agents]`, its settings for every kind it runs, among
/// the declaration's `sections`: read as a kind's agents table is, with a
/// `stages`, a `streams`, an `env` or a `beside` failing it naming the
/// field, since a stage's name is its kind's, a stream and an environment
/// the host's and a pane the launch's (a-kind-names-nothing-a-host-owns).
fn every_kind(sections: &Table, beside: Reader, problems: &mut Vec<String>) -> Settings {
    let Some(agents) = sections.get("agents") else {
        return Settings::default();
    };
    let Some(agents) = agents.as_table() else {
        problems.push("agents: must be a table of settings for every kind".into());
        return Settings::default();
    };
    for (key, words) in [
        (
            "stages",
            "a repository's settings for every kind name no stage, since a stage's name is its kind's: a stage's settings go in [kinds.<kind>.agents.stages.<stage>]",
        ),
        (
            "streams",
            "a repository's settings name no stream, since a stream is the host's: a stream's settings go in the host's [agents.streams.<stream>]",
        ),
        (
            "beside",
            "a repository's settings for every kind name no pane to open beside, which is the launch's to name",
        ),
    ] {
        if agents.contains_key(key) {
            problems.push(format!("agents.{key}: {words}"));
        }
    }
    // The keys refused above are named once.
    let mut agents = agents.clone();
    agents.retain(|key, _| !["stages", "streams", "beside"].contains(&key));
    map_settings(&agents, "agents", beside, problems)
}

fn refused(refusal: &Refusal) -> String {
    refusal
        .problems
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("; ")
}

/// The keys that hold words for a person in any table of a kind.
const FOR_A_PERSON: [&str; 2] = ["doc", "note"];

/// Pushes onto `problems` each of `unknown`, the keys of a kind that weir's
/// format does not name, with the table that holds it and what to write:
/// never its value, which may be a secret
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
/// `doc` and `note` stand, and so does a table with no close name, which is
/// another tool's. An `agents` is on the list only in a statechart kind,
/// whose stages alone take one, so it is never another tool's.
fn refuse_unknown(unknown: &[UnknownKey], problems: &mut Vec<String>) {
    for key in unknown {
        let what = match key.suggestion {
            _ if FOR_A_PERSON.contains(&key.key.as_str()) => continue,
            _ if key.key == "agents" => {
                "a stage's agents stand in its state's params, as params = { agents = [{ … }] }"
                    .to_string()
            }
            Some(closest) => format!("the closest is {closest}"),
            None if key.is_table => continue,
            None => "take it out, or keep its words in a note".to_string(),
        };
        problems.push(format!("{key}: is no key of {}; {what}", key.table));
    }
}

/// The seam's kind of a package's one kind, of either format, as weir-kinds
/// reads it (`a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself`):
/// a simple kind as a declaration's is mapped, and a statechart kind with
/// its table taken from the package's `kind.toml`, read by `beside` as a
/// prompt is.
fn map_package_kind(
    kind: &weir_kinds::PackageKind,
    beside: Reader,
    problems: &mut Vec<String>,
) -> Kind {
    match kind {
        weir_kinds::PackageKind::Simple(kind) => map_kind(kind, beside, problems),
        weir_kinds::PackageKind::Statechart(kind) => {
            let tables = beside(KIND_TOML)
                .map_err(|reason| problems.push(format!("{KIND_TOML}: {reason}")))
                .ok()
                .and_then(|(_, text)| weir_kinds::toml::from_str::<Table>(&text).ok())
                .unwrap_or_default();
            map_statechart(kind, &tables, beside, false, problems)
        }
    }
}

/// The seam's kind of a kind weir-kinds read, every problem it finds
/// pushed onto `problems`. Its label is none: a simple kind's label waits
/// on weir's format naming the field and weir-kinds reading it, since
/// weir names none for a simple kind and gives a statechart kind's
/// `label` another meaning, and flume reads no field of the format
/// itself; until then only the host's configuration gives a place a
/// label (flume-defines-no-field-of-the-kind-format). Its kind of fixes is
/// the kind's `landing_fix` as weir-kinds reads it, an identity with its
/// version spelled by weir's `Display`, and its bound is the kind's
/// `max_landing_fixes`, a count past what flume counts a problem naming
/// the field; nothing else feeds either
/// (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
/// Each key that the format does not name is a problem, `fix` and
/// `max_fixes` among them (see [`refuse_unknown`]).
fn map_kind(kind: &weir_kinds::Kind, beside: Reader, problems: &mut Vec<String>) -> Kind {
    refuse_unknown(&kind.unknown_keys(), problems);
    let at = format!("kinds.{}", kind.name);
    let version = u32::try_from(kind.version).unwrap_or_else(|_| {
        problems.push(format!("{at}.version: is more than flume counts"));
        0
    });
    Kind {
        name: kind.name.clone(),
        version,
        branch_prefix: kind.branch.clone(),
        starts_unready: kind.starts_unready,
        lands: kind.lands,
        lands_as: kind.lands_as.clone(),
        agents: map_agents(&kind.agents, &format!("{at}.agents"), beside, problems),
        stages: kind
            .stages
            .iter()
            .enumerate()
            .map(|(n, stage)| map_stage(stage, &format!("{at}.stages[{n}]"), beside, problems))
            .collect(),
        label: None,
        fix: kind.landing_fix.as_ref().map(ToString::to_string),
        fix_limit: kind.max_landing_fixes.map(|times| {
            u32::try_from(times).unwrap_or_else(|_| {
                problems.push(format!("{at}.max_landing_fixes: is more than flume counts"));
                0
            })
        }),
        statechart: None,
    }
}

/// The seam's kind of a statechart kind weir-kinds read, every problem it
/// finds pushed onto `problems`: its title, label, branch, whether its first
/// stage starts in a place that could not be made ready, whether it
/// lands, its landing fix spelled as a simple kind's is and its bound; its
/// table, taken from `tables`, the declaration as parsed, spelled again as
/// a declaration of it alone, which the kinds seam reads back into the
/// engine's types at each settle; and each state's stage parameters by its
/// path, its entries' settings read as a simple stage's agents are, its
/// deliverables as a simple stage's, and its `prompt`, a string in the
/// state's own `params`, read beside the declaration as a simple stage's
/// prompt is, `<at>.params.prompt` named where it cannot be read, and its
/// `standing` the same way. Each key that the format does not name, in any
/// of its tables, is a problem (see [`refuse_unknown`]); every
/// other key of `params` is the template's, and is not judged. Its stages
/// are none, and it has no settings of its own
/// (flume-defines-no-field-of-the-kind-format).
fn map_statechart(
    kind: &weir_kinds::StatechartKind,
    tables: &Table,
    beside: Reader,
    tree: bool,
    problems: &mut Vec<String>,
) -> Kind {
    refuse_unknown(&kind.unknown_keys(), problems);
    let name = kind.name();
    let at = format!("kinds.{name}");
    let version = u32::try_from(kind.version()).unwrap_or_else(|_| {
        problems.push(format!("{at}.version: is more than flume counts"));
        0
    });
    let table = tables
        .get("kinds")
        .and_then(Value::as_table)
        .and_then(|kinds| kinds.get(name))
        .and_then(Value::as_table)
        .cloned()
        .unwrap_or_default();
    let alone = Table::from_iter([(
        "kinds".to_string(),
        Value::Table(Table::from_iter([(name.to_string(), Value::Table(table))])),
    )]);
    let text = weir_kinds::toml::to_string(&alone).unwrap_or_else(|error| {
        problems.push(format!("{at}: could not be spelled again: {error}"));
        String::new()
    });
    let stages = kind
        .params
        .iter()
        .map(|(path, params)| {
            let at = state_at(&at, path);
            let state = state_of(&kind.statechart, path);
            let stage = map_chart_stage(params, state, &at, beside, tree, problems);
            (path.clone(), stage)
        })
        .collect();
    Kind {
        name: name.to_string(),
        version,
        branch_prefix: kind.branch.clone(),
        starts_unready: kind.starts_unready,
        lands: kind.lands,
        lands_as: kind.lands_as.clone(),
        agents: KindSettings::default(),
        stages: vec![],
        label: kind.label.clone(),
        fix: kind.landing_fix.as_ref().map(ToString::to_string),
        fix_limit: kind.max_landing_fixes.map(|times| {
            u32::try_from(times).unwrap_or_else(|_| {
                problems.push(format!("{at}.max_landing_fixes: is more than flume counts"));
                0
            })
        }),
        statechart: Some(KindStatechart {
            title: kind.title.clone(),
            text,
            stages,
        }),
    }
}

/// Every statechart kind of `text`, the templates flume binds, by its
/// name; refused where the text cannot be read, holds a kind that is no
/// statechart kind, or holds none.
fn every_statechart(
    text: &str,
) -> Result<BTreeMap<String, weir_kinds::weir_engine::Statechart>, String> {
    let declaration = weir_kinds::read_kinds(text).map_err(|refusal| {
        let problems: Vec<String> = refusal.problems.iter().map(ToString::to_string).collect();
        format!("could not be read: {}", problems.join("; "))
    })?;
    if !declaration.kinds.is_empty() || declaration.statecharts.is_empty() {
        return Err("holds other than statechart kinds".into());
    }
    Ok(declaration
        .statecharts
        .into_iter()
        .map(|(name, kind)| (name, kind.statechart))
        .collect())
}

/// The one statechart kind `text` declares, read by weir-kinds; or why it
/// gives none: refused by weir, or declaring other than one statechart
/// kind.
fn one_statechart(text: &str) -> Result<weir_kinds::weir_engine::Statechart, String> {
    let declaration = weir_kinds::read_kinds(text)
        .map_err(|refusal| format!("could not be read: {}", refused(&refusal)))?;
    let mut statecharts = declaration.statecharts.into_values();
    match (
        statecharts.next(),
        statecharts.next(),
        declaration.kinds.is_empty(),
    ) {
        (Some(kind), None, true) => Ok(kind.statechart),
        _ => Err("holds other than one statechart kind".into()),
    }
}

/// Where the state at `path`, `<region>.<state>` and so on down, lies in
/// its kind's table at `at`: `kinds.persona` and `stages.test` give
/// `kinds.persona.regions.stages.states.test`.
fn state_at(at: &str, path: &str) -> String {
    let mut spelled = at.to_string();
    for (n, part) in path.split('.').enumerate() {
        let field = if n % 2 == 0 { "regions" } else { "states" };
        spelled.push_str(&format!(".{field}.{part}"));
    }
    spelled
}

/// The state at `path` in `chart`, through its states' own regions.
fn state_of<'a>(
    chart: &'a weir_kinds::weir_engine::Statechart,
    path: &str,
) -> Option<&'a weir_kinds::weir_engine::State> {
    let parts: Vec<&str> = path.split('.').collect();
    let mut regions = &chart.regions;
    let mut found = None;
    for pair in parts.chunks(2) {
        let [region, state] = pair else {
            return None;
        };
        let state = regions.get(*region)?.states.get(*state)?;
        regions = &state.regions;
        found = Some(state);
    }
    found
}

/// A state's stage parameters at `at`, its `prompt`, its `standing` and its
/// `command` read from the state's own `params` by `beside`, a command's program found
/// in the repository's tree where `tree` says the declaration is a
/// repository's. What it names for its sessions is each of its agents'
/// before the agent's own.
fn map_chart_stage(
    params: &weir_kinds::Params,
    state: Option<&weir_kinds::weir_engine::State>,
    at: &str,
    beside: Reader,
    tree: bool,
    problems: &mut Vec<String>,
) -> ChartStage {
    let names = state
        .and_then(|state| state.params.as_ref())
        .map(|given| crate::names::read(given, &format!("{at}.params"), problems))
        .unwrap_or_default();
    let agents = match &params.agents {
        None => ChartAgents::Entries(vec![]),
        Some(weir_kinds::ParamAgents::Entries(entries)) => ChartAgents::Entries(
            entries
                .iter()
                .enumerate()
                .map(|(n, agent)| {
                    let at = format!("{at}.params.agents[{n}]");
                    names.under(&map_agent(agent, &at, beside, problems))
                })
                .collect(),
        ),
        Some(weir_kinds::ParamAgents::Rule { rule, pattern }) => ChartAgents::Rule {
            rule: rule.clone(),
            pattern: pattern.clone(),
            names: Box::new(names),
        },
    };
    let join = match params.join {
        None | Some(weir_kinds::Join::All) => Join::All,
        Some(weir_kinds::Join::Any) => Join::Any,
        Some(weir_kinds::Join::Count(n)) => Join::Count(u32::try_from(n).unwrap_or_else(|_| {
            problems.push(format!("{at}.params.join: is more than flume counts"));
            0
        })),
    };
    let send_back_limit = params.max_send_backs.map(|times| {
        u32::try_from(times).unwrap_or_else(|_| {
            problems.push(format!(
                "{at}.params.max_send_backs: is more than flume counts"
            ));
            0
        })
    });
    let mut text = |key: &str, what: &str| match state
        .and_then(|state| state.params.as_ref())
        .and_then(|params| params.get(key))
    {
        None => None,
        Some(Value::String(path)) => match beside(path) {
            Ok((_, text)) => Some(text),
            Err(reason) => {
                problems.push(format!("{at}.params.{key}: {reason}"));
                None
            }
        },
        Some(_) => {
            problems.push(format!(
                "{at}.params.{key}: must be the path of the {what} file, a string"
            ));
            None
        }
    };
    let prompt = text("prompt", "prompt's");
    let standing = text("standing", "standing instructions'");
    let command = state
        .and_then(|state| state.params.as_ref())
        .and_then(|params| params.get("command"))
        .and_then(|command| {
            map_command(
                command,
                &format!("{at}.params.command"),
                beside,
                tree,
                problems,
            )
        });
    let context = state
        .and_then(|state| state.params.as_ref())
        .and_then(|params| context_in(params, &format!("{at}.params"), problems));
    ChartStage {
        command,
        agents,
        join,
        deliverables: params
            .deliverables
            .iter()
            .flatten()
            .map(map_deliverable)
            .collect(),
        prompt,
        on_fail: params.on_fail.clone(),
        send_back_limit,
        standing,
        context,
        policy: map_policy(params.policy),
    }
}

fn map_policy(policy: Policy) -> flume_seams::Policy {
    match policy {
        Policy::Auto => flume_seams::Policy::Auto,
        Policy::Manual => flume_seams::Policy::Manual,
    }
}

/// A command stage's `command` at `at`, read raw as weir names it not: a
/// list of words, the first its program. A program word that holds `/` is
/// found beside the declaration as a prompt's path is, by `beside`: in the
/// repository's tree at the base's revision, given by its path from the
/// repository's root, where `tree` says so, and otherwise beside a
/// launch's file or in a package, given by its absolute path on the host;
/// one that is absolute or goes through `..` lies outside the
/// declaration's folder, and is a problem. A word with no `/` is a program
/// the host user's login environment finds by its name. The arguments are
/// kept as written, their parts unfilled. A command that is no list of
/// words, or whose program file is absent, is a problem naming `at`
/// (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
fn map_command(
    command: &Value,
    at: &str,
    beside: Reader,
    tree: bool,
    problems: &mut Vec<String>,
) -> Option<StageCommand> {
    let words: Option<Vec<&str>> = command
        .as_array()
        .map(|words| words.iter().map(Value::as_str).collect())
        .unwrap_or_default();
    let Some(words) = words else {
        problems.push(format!(
            "{at}: must be a list of words, the program and then its arguments"
        ));
        return None;
    };
    let Some((program, arguments)) = words.split_first() else {
        return Some(StageCommand {
            program: CommandProgram::Named(String::new()),
            arguments: vec![],
        });
    };
    let arguments: Vec<String> = arguments.iter().map(|word| word.to_string()).collect();
    let written = Path::new(program);
    let program = if !program.contains('/') {
        CommandProgram::Named(program.to_string())
    } else if written.is_absolute()
        || written
            .components()
            .any(|part| matches!(part, std::path::Component::ParentDir))
    {
        problems.push(format!(
            "{at}: its program {program} lies outside its declaration's folder: a program is a file beside its declaration, or a program found by its name"
        ));
        return None;
    } else {
        match beside(program) {
            Ok((found, _)) if tree => CommandProgram::Repository(found),
            Ok((found, _)) => CommandProgram::Host(
                std::path::absolute(&found)
                    .map(|path| path.display().to_string())
                    .unwrap_or(found),
            ),
            Err(reason) => {
                problems.push(format!("{at}: its program {reason}"));
                return None;
            }
        }
    };
    Some(StageCommand { program, arguments })
}

fn map_stage(
    stage: &weir_kinds::Stage,
    at: &str,
    beside: Reader,
    problems: &mut Vec<String>,
) -> Stage {
    let text = beside(&stage.prompt)
        .map(|(_, text)| text)
        .unwrap_or_else(|reason| {
            problems.push(format!("{at}.prompt: {reason}"));
            String::new()
        });
    let standing = stage.standing.as_ref().and_then(|path| {
        beside(path)
            .map(|(_, text)| text)
            .map_err(|reason| problems.push(format!("{at}.standing: {reason}")))
            .ok()
    });
    let send_back_limit = stage.max_send_backs.map(|times| {
        u32::try_from(times).unwrap_or_else(|_| {
            problems.push(format!("{at}.max_send_backs: is more than flume counts"));
            0
        })
    });
    Stage {
        name: stage.name.clone(),
        prompt: text,
        policy: map_policy(stage.policy),
        deliverables: stage.deliverable.iter().map(map_deliverable).collect(),
        agents: stage
            .agents
            .iter()
            .enumerate()
            .map(|(n, agent)| map_agent(agent, &format!("{at}.agents[{n}]"), beside, problems))
            .collect(),
        quiet_limit: stage.quiet.map(|quiet| quiet.as_secs()),
        send_back_to: stage.on_fail.clone(),
        send_back_limit,
        makes: stage.makes.clone(),
        // weir has refused a repeat on a stage that does not deliver tasks;
        // a way of repeating weir names and flume does not run fails here
        // to compile, never to read as not repeating.
        repeats: match stage.repeat {
            None => false,
            Some(weir_kinds::Repeat::PerTaskGroup) => true,
        },
        // weir gives `hibernate` as written, `None` where it is left out,
        // since the format gives no default; flume reads a stage that
        // leaves it out as not hibernating, and never reads its sections
        // for it (flume-defines-no-field-of-the-kind-format).
        hibernates: stage.hibernate.unwrap_or(false),
        context: context_in_entries(&stage.agents, &format!("{at}.agents"), problems),
        standing,
    }
}

/// The `context` of `table` at `at`, a state's `params` or an entry of a
/// stage's own `agents`, each of which weir gives as written, since it is its
/// reader's. So flume names no field of the format
/// (flume-defines-no-field-of-the-kind-format). None where the table gives
/// none. An entry that is neither a name nor an ask of a source is a problem
/// naming it.
fn context_in(table: &Table, at: &str, problems: &mut Vec<String>) -> Option<Vec<ContextEntry>> {
    let at = format!("{at}.{CONTEXT}");
    let Some(list) = table.get(CONTEXT)?.as_array() else {
        problems.push(format!(
            "{at}: must be a list of what the stage's agent starts with, each a name or a table that asks a source"
        ));
        return None;
    };
    let entries = list.iter().enumerate().filter_map(|(n, entry)| {
        context_entry(entry)
            .map_err(|reason| problems.push(format!("{at}[{n}]: {reason}")))
            .ok()
    });
    Some(entries.collect())
}

fn context_entry(entry: &Value) -> Result<ContextEntry, String> {
    match entry {
        Value::String(name) if !name.trim().is_empty() => Ok(ContextEntry::Name(name.clone())),
        Value::Table(words) => {
            let from = words.get(CONTEXT_FROM).and_then(Value::as_str);
            if from.is_none_or(|from| from.trim().is_empty()) {
                return Err(format!(
                    "must name the source that it asks, as `{CONTEXT_FROM}`"
                ));
            }
            words
                .iter()
                .map(|(word, value)| Ok((word.clone(), as_json(value)?)))
                .collect::<Result<_, String>>()
                .map(ContextEntry::Asks)
        }
        _ => Err("must be a name, or a table that asks a source".into()),
    }
}

/// `value` as the JSON that a source reads of it.
fn as_json(value: &Value) -> Result<serde_json::Value, String> {
    Ok(match value {
        Value::String(text) => text.clone().into(),
        Value::Integer(number) => (*number).into(),
        Value::Float(number) if number.is_finite() => (*number).into(),
        Value::Float(number) => return Err(format!("{number} is no number of JSON")),
        Value::Boolean(yes) => (*yes).into(),
        Value::Datetime(at) => {
            return Err(format!(
                "{at} is a time, which JSON has none of: write it as a string"
            ))
        }
        Value::Array(values) => values.iter().map(as_json).collect::<Result<_, _>>()?,
        Value::Table(words) => serde_json::Value::Object(
            words
                .iter()
                .map(|(word, value)| Ok((word.clone(), as_json(value)?)))
                .collect::<Result<_, String>>()?,
        ),
    })
}

/// The context that a stage's own `agents` at `at` give, one list at most:
/// a stage has one, whichever of its agents runs.
fn context_in_entries(
    entries: &[Table],
    at: &str,
    problems: &mut Vec<String>,
) -> Option<Vec<ContextEntry>> {
    let mut lists: Vec<_> = entries
        .iter()
        .enumerate()
        .filter_map(|(n, entry)| context_in(entry, &format!("{at}[{n}]"), problems))
        .collect();
    if lists.len() > 1 {
        problems.push(format!("{at}: gives {CONTEXT} in more than one entry"));
    }
    lists.pop()
}

/// The settings `table` at `at`, an agents table that is no stage's own,
/// which says how agents run and not what a stage gets: a `context` in it is
/// a problem naming the field.
fn map_settings(table: &Table, at: &str, beside: Reader, problems: &mut Vec<String>) -> Settings {
    if table.contains_key(CONTEXT) {
        problems.push(format!(
            "{at}.{CONTEXT}: a stage lists its context itself, in its params or in an entry of its own agents, and no other table gives it"
        ));
    }
    map_agent(table, at, beside, problems)
}

/// The keys of an agents table that flume reads.
const AGENTS_KEYS: [&str; 13] = [
    "program",
    "model",
    "effort",
    "mode",
    "instructions",
    "memories",
    "skills",
    "tools",
    "subagents",
    "plugins",
    "programs",
    "beside",
    CONTEXT,
];

/// The keys that flume knows and that no declaration gives, each with why.
const NOT_A_DECLARATIONS: [(&str, &str); 6] = [
    (
        "env",
        "an agent's environment is its account's to give, and no declaration gives one",
    ),
    (
        "keep_open",
        "how long an agent is kept open for an answer is the host's or the launch's to give, and no declaration gives one",
    ),
    (
        "hibernate_after",
        "how long a conversation may idle before it hibernates is the host's or the launch's to give, and no declaration gives one",
    ),
    // The variables set to the place's drive name tools of the host
    // (an-agents-settings-give-it-its-places-drive).
    (
        "drive_variables",
        "the variables set to the place's drive are the host's to give, in its configuration's agents tables, and no declaration gives them",
    ),
    // A kind names nothing a host owns, a session among it
    // (a-kind-names-nothing-a-host-owns).
    (
        "session",
        "the session that an agent opens in is its stream's or the launch's to give, and no declaration gives one",
    ),
    (
        "servers",
        "whose servers an agent has is the host's to give, and no declaration gives them",
    ),
];

/// Pushes onto `problems` each key of the agents table `agent` at `at` that
/// a declaration cannot give: one that is another's to give, with whose it
/// is, and one that flume does not know, as [`refuse_unknown`] names a
/// kind's. The table is flume's alone, so a table in it is refused as any
/// other key is
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
fn refuse_agents_keys(agent: &Table, at: &str, problems: &mut Vec<String>) {
    let mut unknown = vec![];
    for key in agent.keys() {
        if let Some((_, why)) = NOT_A_DECLARATIONS.iter().find(|(name, _)| name == key) {
            problems.push(format!("{at}.{key}: {why}"));
        } else if !AGENTS_KEYS.contains(&key.as_str()) {
            unknown.push(UnknownKey {
                table: at.to_string(),
                key: key.clone(),
                is_table: false,
                suggestion: weir_policy::closest(key, AGENTS_KEYS),
            });
        }
    }
    refuse_unknown(&unknown, problems);
}

/// The key by which a stage lists what its agent starts with.
const CONTEXT: &str = "context";

fn map_deliverable(deliverable: &weir_kinds::Deliverable) -> Deliverable {
    match deliverable {
        weir_kinds::Deliverable::Commits => Deliverable::Commits,
        weir_kinds::Deliverable::Change => Deliverable::ChangeWritten,
        weir_kinds::Deliverable::Tasks => Deliverable::TasksTicked,
        weir_kinds::Deliverable::Archived => Deliverable::ChangeArchived,
        weir_kinds::Deliverable::Report(path) => Deliverable::Report { path: path.clone() },
        weir_kinds::Deliverable::Committed(path) => {
            Deliverable::CommittedReport { path: path.clone() }
        }
        weir_kinds::Deliverable::Claims => Deliverable::Claims,
    }
}

/// A kind's `agents` table: the settings for every stage, and for each
/// stage its `stages` table names (a-kinds-agents-tables-are-returned-as-written).
fn map_agents(
    agents: &weir_kinds::KindAgents,
    at: &str,
    beside: Reader,
    problems: &mut Vec<String>,
) -> KindSettings {
    KindSettings {
        every_stage: map_settings(&agents.every_stage, at, beside, problems),
        stages: agents
            .stages
            .iter()
            .map(|(stage, table)| {
                let at = format!("{at}.stages.{stage}");
                (stage.clone(), map_settings(table, &at, beside, problems))
            })
            .collect(),
    }
}

/// An agent's settings, its table as written: `program`, `model`,
/// `effort`, `instructions`, `beside`, `mode` and `programs`, the effort
/// its program's own word, kept as written for the agent's profile to
/// take or refuse, any other value, a table of programs among it, failing
/// it naming the field, the mode one of flume's four or a table of
/// programs, read as the host's configuration reads it, any other failing
/// it naming the field, and `programs` each program's own settings, read
/// by flume's one reader of them, a file an entry names read by `beside`
/// as a prompt is, so never outside the repository or the package, any
/// part not as it reads them failing it naming the field, and `skills`,
/// `tools`, `subagents` and `plugins`, what its session holds, read by
/// [`crate::names::read`], and `memories` one of its two words. A program
/// named by a location, a `/` in it, fails it, since a location is the
/// host's (a-kind-names-nothing-a-host-owns), and so does every other key
/// but `doc` and `note` ([`refuse_agents_keys`]).
fn map_agent(agent: &Table, at: &str, beside: Reader, problems: &mut Vec<String>) -> Settings {
    let mut text = |name: &str| match agent.get(name) {
        None => None,
        Some(Value::String(value)) => Some(value.clone()),
        Some(_) => {
            problems.push(format!("{at}.{name}: must be a string"));
            None
        }
    };
    let program = text("program");
    let instructions = text("instructions");
    let pane = text("beside");
    let mut per_program = |name: &str| {
        agent.get(name).and_then(|value| {
            crate::per_program::read(value)
                .map_err(|reason| problems.push(format!("{at}.{name}: {reason}")))
                .ok()
        })
    };
    let model = per_program("model");
    let effort = per_program("effort");
    let mode = agent.get("mode").and_then(|mode| {
        crate::mode::read(mode)
            .map_err(|reason| problems.push(format!("{at}.mode: {reason}")))
            .ok()
    });
    let programs = agent
        .get("programs")
        .and_then(|programs| {
            own::read(programs, at, beside)
                .map_err(|fault| problems.push(fault))
                .ok()
        })
        .unwrap_or_default();
    let names = crate::names::read(agent, at, problems);
    let memories = crate::names::memories(agent)
        .map_err(|reason| problems.push(format!("{at}.memories: {reason}")))
        .ok()
        .flatten();
    refuse_agents_keys(agent, at, problems);
    if let Some(program) = program.as_deref().filter(|program| program.contains('/')) {
        problems.push(format!(
            "{at}.program: `{program}` names a program by a location, which is the host's, and a declaration names its program by name"
        ));
    }
    Settings {
        program,
        model,
        effort,
        instructions,
        beside: pane,
        mode,
        // A kind names nothing a host owns, a session among it
        // (a-kind-names-nothing-a-host-owns).
        session: None,
        programs,
        // Nor how long an agent is kept open for an answer, nor how long a
        // conversation may idle before it hibernates, each refused above.
        keep_open: None,
        hibernate_after: None,
        // Nor the variables flume sets to the place's drive, which only
        // the host's agents tables give
        // (an-agents-settings-give-it-its-places-drive).
        drive_variables: None,
        memories,
        ..names
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_seams::{Mode, ModeSetting, NamedFile};
    use std::cell::RefCell;

    /// A repository's tree for the declaration's reading: files written as a
    /// working tree holds them, and what each commit took, which a read
    /// gives.
    #[derive(Default)]
    struct Tree {
        written: RefCell<BTreeMap<String, String>>,
        committed: RefCell<BTreeMap<String, String>>,
    }

    impl Tree {
        fn new(_label: &str) -> Tree {
            Tree::default()
        }

        fn write(&self, path: &str, text: &str) {
            self.written.borrow_mut().insert(path.into(), text.into());
        }

        /// Takes what is written as the tree's revision, and names it.
        fn commit(&self, _message: &str) -> String {
            *self.committed.borrow_mut() = self.written.borrow().clone();
            "the-revision".into()
        }

        /// The repository's kinds as its declaration reads at the revision.
        fn read(&self) -> KindsRead {
            let tree = self.committed.borrow();
            let Some(text) = tree.get(DECLARATION) else {
                return KindsRead::Read {
                    kinds: vec![],
                    settings: BTreeMap::new(),
                    agents: Box::default(),
                };
            };
            read_in_tree(text, &|at| Ok(tree.get(at).cloned()), "the-revision")
        }

        fn could_not_read(&self) -> String {
            match self.read() {
                KindsRead::CouldNotRead { reason } => reason,
                other => panic!("the declaration read as {other:?}"),
            }
        }
    }

    /// The words a declaration's `keep_open` is refused in.
    const KEEP_OPEN_REFUSED: &str =
        "how long an agent is kept open for an answer is the host's or the launch's to give";

    /// The words a declaration's `hibernate_after` is refused in.
    const HIBERNATE_AFTER_REFUSED: &str =
    "how long a conversation may idle before it hibernates is the host's or the launch's to give";

    /// weir's example persona kind, its test stage's rule flume's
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

    /// persona beside a simple kind `bump`, in one repository's declaration.
    fn declaring_persona(name: &str) -> Tree {
        let repository = Tree::new(name);
        repository.write(
        DECLARATION,
        &format!(
            "{PERSONA}\n[kinds.bump]\n\n[[kinds.bump.stages]]\nname = \"code\"\nprompt = \"prompts/build.md\"\ndeliverables = [\"commits\"]\nagents = [{{}}]\n"
        ),
    );
        repository.write(".config/prompts/build.md", "Build the personas. {{brief}}");
        repository.write(".config/prompts/test.md", "Test {{file}}.");
        repository.commit("persona beside bump");
        repository
    }

    #[test]
    fn a_declaration_weir_refuses_names_every_field_that_fails() {
        let repository = Tree::new("refused");
        repository.write(
        DECLARATION,
        "[kinds.bump]\nversion = 0\n\n[[kinds.bump.stages]]\nname = \"code\"\nprompt = \"p.md\"\nquiet = \"1h30m\"\n",
    );
        repository.commit("refused");
        match repository.read() {
            KindsRead::CouldNotRead { reason } => {
                for field in [
                    "kinds.bump.version",
                    "kinds.bump.stages[0].deliverables",
                    "kinds.bump.stages[0].quiet",
                ] {
                    assert!(reason.contains(field), "{field} is not named in {reason}");
                }
            }
            other => panic!("a refused declaration read as {other:?}"),
        }
    }

    #[test]
    fn a_repositorys_agents_table_naming_a_stage_or_an_environment_refuses_the_launch() {
        // `stages`, `streams`, `env` and `beside` in a repository's
        // `[agents]` each fail the read naming the field, and the launch is
        // refused with nothing made.
        for (given, field) in [
            ("stages = { code = { model = \"opus\" } }", "agents.stages"),
            (
                "streams = { work = { model = \"opus\" } }",
                "agents.streams",
            ),
            ("env = { X = \"1\" }", "agents.env"),
            ("beside = \"pane\"", "agents.beside"),
        ] {
            let repository = Tree::new("every-kind-refused");
            repository.write(DECLARATION, &format!("[agents]\n{given}\n"));
            repository.commit("a repository's agents flume refuses");
            let reason = repository.could_not_read();
            assert!(reason.contains(&format!("{field}:")), "{given}: {reason}");
        }
    }

    #[test]
    fn an_effort_for_every_kind_of_a_repository() {
        // The repository's `[agents]` gives an effort for every kind, apart
        // from its table for fix, which gives its own, a table of programs.
        let repository = Tree::new("every-kind-effort");
        repository.write(
            DECLARATION,
            r#"[agents]
effort = "medium"

[kinds.fix.agents]
effort = { claude = "high" }
"#,
        );
        repository.commit("the repository's efforts");
        let KindsRead::Read {
            settings, agents, ..
        } = repository.read()
        else {
            panic!("the declaration did not read");
        };
        assert_eq!(
            agents
                .effort
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("medium")
        );
        assert_eq!(
            settings["fix"].every_stage.effort,
            Some(flume_seams::PerProgram::Programs(
                std::collections::BTreeMap::from([("claude".to_string(), "high".to_string())])
            ))
        );
    }

    #[test]
    fn an_effort_for_every_stage_and_one_for_a_stage() {
        // A kind's agents table gives an effort for every stage, and a
        // stage's agents another, each its program's own word kept as
        // written.
        let repository = Tree::new("declared-effort");
        repository.write(
            DECLARATION,
            r#"[kinds.bump.agents]
effort = "high"

[[kinds.bump.stages]]
name = "code"
prompt = "prompts/bump-code.md"
deliverables = ["commits"]
agents = [{ effort = "xhigh" }]
"#,
        );
        repository.write(".config/prompts/bump-code.md", "{{brief}}");
        repository.commit("an effort for bump and one for its code");
        let KindsRead::Read { kinds, .. } = repository.read() else {
            panic!("the declaration did not read");
        };
        let bump = &kinds[0];
        assert_eq!(
            bump.agents
                .every_stage
                .effort
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("high")
        );
        assert_eq!(
            bump.stages[0].agents[0]
                .effort
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("xhigh")
        );
    }

    #[test]
    fn a_repositorys_keep_open_refuses_the_launch_naming_the_field() {
        // `keep_open` in a repository's table for a kind it does not
        // declare fails the read naming the field and that the host or the
        // launch gives it, and a launch of a fix is refused with nothing
        // made; so does one in its table for every kind, and in a kind's
        // own and a stage's of a kind it declares.
        for (given, _, field) in [
            (
                "[kinds.fix.agents]\nkeep_open = \"2h\"\n",
                "fix",
                "kinds.fix.agents.keep_open",
            ),
            ("[agents]\nkeep_open = \"2h\"\n", "fix", "agents.keep_open"),
            (
                "[kinds.bump.agents.stages.code]\nkeep_open = \"2h\"\n\n\
             [[kinds.bump.stages]]\nname = \"code\"\nprompt = \"prompts/bump-code.md\"\n\
             deliverables = [\"commits\"]\n",
                "bump",
                "kinds.bump.agents.stages.code.keep_open",
            ),
        ] {
            let repository = Tree::new("declared-keep-open");
            repository.write(DECLARATION, given);
            repository.write(".config/prompts/bump-code.md", "{{brief}}");
            repository.commit("a keep_open in the declaration");
            let reason = repository.could_not_read();
            assert!(
                reason.contains(&format!("{field}: {KEEP_OPEN_REFUSED}")),
                "{given}: {reason}"
            );
        }
    }

    #[test]
    fn a_mode_for_every_stage_and_a_table_for_one() {
        // A kind's agents table gives one of flume's four for every stage,
        // and a stage's a table of programs, kept as written.
        let repository = Tree::new("declared-mode");
        repository.write(
            DECLARATION,
            r#"[kinds.bump.agents]
mode = "edits"

[[kinds.bump.stages]]
name = "code"
prompt = "prompts/bump-code.md"
deliverables = ["commits"]
agents = [{ mode = { claude = "auto" } }]
"#,
        );
        repository.write(".config/prompts/bump-code.md", "{{brief}}");
        repository.commit("a mode for bump and a table for its code");
        let KindsRead::Read { kinds, .. } = repository.read() else {
            panic!("the declaration did not read");
        };
        let bump = &kinds[0];
        assert_eq!(
            bump.agents.every_stage.mode,
            Some(ModeSetting::Flume(Mode::Edits))
        );
        assert_eq!(
            bump.stages[0].agents[0].mode,
            Some(ModeSetting::Programs(BTreeMap::from([(
                "claude".to_string(),
                "auto".to_string()
            )])))
        );
    }

    #[test]
    fn an_entry_flume_cannot_take_refuses_the_launch_naming_the_field() {
        // An entry that is no table, and a program's own key beside its
        // file rather than under `settings`, each fail the read naming the
        // field, and the launch is refused with nothing made.
        let repository = Tree::new("own-entry");
        repository.write(
            DECLARATION,
            r#"[kinds.change.agents]
programs = { claude = "x" }

[[kinds.bump.stages]]
name = "code"
prompt = "prompts/bump-code.md"
deliverables = ["commits"]
agents = [{ programs = { claude = { tui = "fullscreen" } } }]
"#,
        );
        repository.write(".config/prompts/bump-code.md", "{{brief}}");
        repository.commit("entries flume cannot take");
        let reason = repository.could_not_read();
        for field in [
            "kinds.change.agents.programs.claude:",
            "kinds.bump.stages[0].agents[0].programs.claude.tui:",
            "go under settings",
        ] {
            assert!(
                reason.contains(field),
                "the read names not {field}: {reason}"
            );
        }
    }

    #[test]
    fn an_effort_that_is_no_word_refuses_the_launch_naming_the_field() {
        // A number, a table naming no program and a table whose entry is
        // no string each fail the read, naming the table's `effort`, in a
        // repository's table for every kind, in its table for a kind it
        // does not declare, in a stage's of a kind's own and in its agents;
        // the launch is refused with nothing made.
        let repository = Tree::new("declared-bad-effort");
        repository.write(
            DECLARATION,
            r#"[agents]
effort = {}

[kinds.change.agents]
effort = 3

[kinds.bump.agents.stages.code]
effort = { claude = 3 }

[[kinds.bump.stages]]
name = "code"
prompt = "prompts/bump-code.md"
deliverables = ["commits"]
agents = [{ effort = 3 }]
"#,
        );
        repository.write(".config/prompts/bump-code.md", "{{brief}}");
        repository.commit("efforts that are no word");
        let reason = repository.could_not_read();
        for field in [
            "agents.effort:",
            "kinds.change.agents.effort",
            "kinds.bump.agents.stages.code.effort",
            "kinds.bump.stages[0].agents[0].effort",
        ] {
            assert!(
                reason.contains(field),
                "the read names not {field}: {reason}"
            );
        }
    }

    #[test]
    fn hibernate_through_weir_a_conversation_read() {
        // A declaration whose conversation stage gives `hibernate = true`
        // is read, through weir's `Stage`, with that stage hibernating, and
        // the stage that writes `false` and the one that leaves it out not.
        let repository = Tree::new("declared-hibernate");
        repository.write(
            DECLARATION,
            "[[kinds.research.stages]]\nname = \"talk\"\n\
         prompt = \"prompts/talk.md\"\npolicy = \"manual\"\nhibernate = true\n\n\
         [[kinds.research.stages]]\nname = \"code\"\n\
         prompt = \"prompts/code.md\"\ndeliverables = [\"commits\"]\n\
         agents = [{}]\nhibernate = false\n\n\
         [[kinds.research.stages]]\nname = \"review\"\n\
         prompt = \"prompts/review.md\"\ndeliverables = [\"commits\"]\n\
         agents = [{}]\n",
        );
        for stage in ["talk", "code", "review"] {
            repository.write(&format!(".config/prompts/{stage}.md"), "{{brief}}");
        }
        repository.commit("a conversation that hibernates");
        let KindsRead::Read { kinds, .. } = repository.read() else {
            panic!("the declaration did not read");
        };
        let research = kinds
            .iter()
            .find(|kind| kind.name == "research")
            .expect("research declared");
        let hibernates: Vec<(&str, bool)> = research
            .stages
            .iter()
            .map(|stage| (stage.name.as_str(), stage.hibernates))
            .collect();
        assert_eq!(
            hibernates,
            vec![("talk", true), ("code", false), ("review", false)],
            "the conversation that writes hibernate hibernates, and every other stage not"
        );
    }

    #[test]
    fn a_repositorys_hibernate_after_refuses_the_launch_naming_the_field() {
        // `hibernate_after` in a declared kind's own agents table fails the
        // read naming the field and that the host or the launch gives it,
        // and a launch of that kind is refused with nothing made; so does
        // one in a stage's table of a kind it declares, in a repository's
        // table for a kind it does not declare, and in its table for every
        // kind.
        let research = "[[kinds.research.stages]]\nname = \"talk\"\n\
         prompt = \"prompts/talk.md\"\npolicy = \"manual\"\n";
        for (given, _, field) in [
            (
                format!("[kinds.research.agents]\nhibernate_after = \"2h\"\n\n{research}"),
                "research",
                "kinds.research.agents.hibernate_after",
            ),
            (
                format!(
                    "[kinds.research.agents.stages.talk]\nhibernate_after = \"2h\"\n\n{research}"
                ),
                "research",
                "kinds.research.agents.stages.talk.hibernate_after",
            ),
            (
                "[kinds.fix.agents]\nhibernate_after = \"2h\"\n".to_string(),
                "fix",
                "kinds.fix.agents.hibernate_after",
            ),
            (
                "[agents]\nhibernate_after = \"2h\"\n".to_string(),
                "fix",
                "agents.hibernate_after",
            ),
        ] {
            let repository = Tree::new("declared-hibernate-after");
            repository.write(DECLARATION, &given);
            repository.write(".config/prompts/talk.md", "{{brief}}");
            repository.commit("a hibernate_after in the declaration");
            let reason = repository.could_not_read();
            assert!(
                reason.contains(&format!("{field}: {HIBERNATE_AFTER_REFUSED}")),
                "{given}: {reason}"
            );
        }
    }

    #[test]
    fn a_kind_that_lands_with_no_stages_beside_one_that_does_not_and_settings() {
        // Three tables over a scratch repository: weir's crate reads
        // `stages = []` on a kind that lands as a kind with no stages,
        // refuses it on one that does not, naming its stages, and reads a
        // table that leaves `stages` out and holds `agents` alone as
        // settings for a kind declared elsewhere, flume's own fix; a refusal
        // refuses the declaration whole
        // (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
        let repository = Tree::new("no-stages");
        let declared = "[kinds.train]\nbranch = \"train\"\nlands = true\nstages = []\n\n\
                    [kinds.fix.agents]\nmodel = \"opus\"\n";
        repository.write(DECLARATION, declared);
        repository.commit("a kind that lands with no stages");
        let KindsRead::Read {
            kinds, settings, ..
        } = repository.read()
        else {
            panic!("a kind that lands with no stages did not read");
        };
        assert_eq!(
            kinds
                .iter()
                .map(|kind| (kind.name.as_str(), kind.lands, kind.stages.len()))
                .collect::<Vec<_>>(),
            vec![("train", true, 0)],
            "train, a kind that lands with no stages"
        );
        assert_eq!(kinds[0].branch_prefix, "train");
        assert_eq!(
            settings.keys().collect::<Vec<_>>(),
            vec!["fix"],
            "fix's table, settings for a kind declared elsewhere"
        );
        assert_eq!(
            settings["fix"]
                .every_stage
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("opus")
        );
        repository.write(
            DECLARATION,
            &format!("{declared}\n[kinds.idle]\nlands = false\nstages = []\n"),
        );
        repository.commit("a kind that does not land with none");
        match repository.read() {
            KindsRead::CouldNotRead { reason } => {
                assert!(reason.contains("kinds.idle.stages"), "{reason}");
                assert!(
                    !reason.contains("kinds.train") && !reason.contains("kinds.fix"),
                    "a table that reads named in {reason}"
                );
            }
            other => panic!("a kind that does not land with no stages read as {other:?}"),
        }
    }

    #[test]
    fn a_repositorys_agents_for_every_kind() {
        // The repository's `[agents]`, beside `[profiles]` and no part of
        // any kind, gives its settings for every kind, apart from its
        // settings for one kind; a launch's declaration is not read for it.
        let repository = Tree::new("every-kind");
        let declaration = r#"[profiles]
place = "git-worktree"

[agents]
model = "opus"
mode = "edits"
instructions = "Mind the tagline."

[agents.programs.claude.settings]
attribution = { commit = "Assisted-by: Claude Code", pr = "" }

[kinds.fix.agents]
model = "sonnet"
"#;
        repository.write(DECLARATION, declaration);
        repository.commit("the repository's agents");
        let KindsRead::Read {
            kinds,
            settings,
            agents,
        } = repository.read()
        else {
            panic!("the declaration did not read");
        };
        assert!(kinds.is_empty());
        assert_eq!(
            agents.model.as_ref().and_then(flume_seams::PerProgram::one),
            Some("opus")
        );
        assert_eq!(agents.mode, Some(ModeSetting::Flume(Mode::Edits)));
        assert_eq!(agents.instructions.as_deref(), Some("Mind the tagline."));
        assert_eq!(
            agents.programs["claude"].settings["attribution"],
            serde_json::json!({ "commit": "Assisted-by: Claude Code", "pr": "" })
        );
        assert_eq!(
            settings["fix"]
                .every_stage
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("sonnet")
        );
        assert!(settings["fix"].every_stage.programs.is_empty(), "apart");
        let launched = read(
            &format!("{declaration}\n[agents.stages.code]\nmodel = \"x\"\n"),
            Whose::Launch,
            &|path| Err(format!("{path} is not read")),
        );
        let KindsRead::Read { agents, .. } = launched else {
            panic!("the launch's declaration did not read");
        };
        assert_eq!(
            *agents,
            Settings::default(),
            "a launch's [agents] is not read"
        );
    }

    #[test]
    fn own_settings_for_every_stage_and_for_one() {
        // A kind's agents table, a stage's agents and a repository's table
        // for a kind it does not declare each give `programs`, kept as JSON
        // values, a stage's file read beside the declaration at the
        // revision, not as the working tree holds it.
        let repository = Tree::new("own-settings");
        repository.write(
            DECLARATION,
            r#"[kinds.change.agents.stages.verify.programs.claude.settings]
statusLine = { type = "command", command = "verify-line" }

[kinds.bump.agents.programs.claude.settings]
tui = "fullscreen"

[[kinds.bump.stages]]
name = "code"
prompt = "prompts/bump-code.md"
deliverables = ["commits"]
agents = [{ programs = { claude = { file = "claude-bump.json" } } }]
"#,
        );
        repository.write(".config/prompts/bump-code.md", "{{brief}}");
        repository.write(
            ".config/claude-bump.json",
            r#"{ "statusLine": { "type": "command", "command": "bump-line" } }"#,
        );
        repository.commit("own settings for bump and its code");
        repository.write(".config/claude-bump.json", r#"{ "tui": "default" }"#);
        let KindsRead::Read {
            kinds, settings, ..
        } = repository.read()
        else {
            panic!("the declaration did not read");
        };
        let bump = &kinds[0];
        assert_eq!(
            bump.agents.every_stage.programs["claude"].settings,
            BTreeMap::from([("tui".to_string(), serde_json::json!("fullscreen"))])
        );
        let code = &bump.stages[0].agents[0].programs["claude"];
        assert!(code.settings.is_empty(), "{code:?}");
        assert_eq!(
            code.file,
            Some(NamedFile {
                written: "claude-bump.json".into(),
                read: ".config/claude-bump.json".into(),
                keys: BTreeMap::from([(
                    "statusLine".to_string(),
                    serde_json::json!({ "type": "command", "command": "bump-line" })
                )]),
                left_out: vec![],
            }),
            "read at the revision"
        );
        assert_eq!(
            settings["change"].for_stage("verify").programs["claude"].settings["statusLine"],
            serde_json::json!({ "type": "command", "command": "verify-line" })
        );
    }

    #[test]
    fn a_session_in_an_agents_table_refuses_the_declaration() {
        // A kind names nothing a host owns, a session among it: `session`
        // in an agents table, for every stage and for one, in a
        // repository's table for a kind it does not declare and in a
        // stage's agents, fails the read naming each.
        let repository = Tree::new("declared-session");
        repository.write(
            DECLARATION,
            r#"[kinds.change.agents]
session = "x"

[kinds.change.agents.stages.verify]
session = "y"

[[kinds.bump.stages]]
name = "code"
prompt = "prompts/bump-code.md"
deliverables = ["commits"]
agents = [{ session = "z" }]
"#,
        );
        repository.write(".config/prompts/bump-code.md", "{{brief}}");
        repository.commit("a session for every stage and for one");
        let reason = repository.could_not_read();
        for field in [
            "kinds.change.agents.session: ",
            "kinds.change.agents.stages.verify.session: ",
            "kinds.bump.stages[0].agents[0].session: ",
        ] {
            assert!(reason.contains(field), "{field} not in: {reason}");
        }
    }

    #[test]
    fn a_repositorys_settings_for_a_kind_it_does_not_declare_and_a_kinds_own() {
        let repository = Tree::new("settings");
        repository.write(
            DECLARATION,
            r#"[kinds.change.agents]
model = "opus"

[kinds.change.agents.stages.verify]
instructions = "Read every task."

[kinds.bump.agents]
program = "agent"
model = "sonnet"

[kinds.bump.agents.stages.code]
model = "haiku"

[[kinds.bump.stages]]
name = "code"
prompt = "prompts/bump-code.md"
deliverables = ["commits"]
agents = [{ instructions = "keep it short" }]
"#,
        );
        repository.write(".config/prompts/bump-code.md", "{{brief}}");
        repository.commit("settings for change@1, and bump's own");
        let KindsRead::Read {
            kinds, settings, ..
        } = repository.read()
        else {
            panic!("the declaration did not read");
        };
        assert_eq!(
            kinds
                .iter()
                .map(|kind| kind.name.as_str())
                .collect::<Vec<_>>(),
            vec!["bump"],
            "settings declare no kind"
        );
        assert_eq!(
            settings.keys().collect::<Vec<_>>(),
            vec!["change"],
            "settings apart from the kinds"
        );
        let change = &settings["change"];
        assert_eq!(
            change
                .every_stage
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("opus")
        );
        assert_eq!(
            change.for_stage("verify").instructions.as_deref(),
            Some("Read every task.")
        );
        let bump = &kinds[0];
        assert_eq!(bump.agents.every_stage.program.as_deref(), Some("agent"));
        assert_eq!(
            bump.agents
                .for_stage("code")
                .model
                .as_ref()
                .and_then(flume_seams::PerProgram::one),
            Some("haiku")
        );
        assert_eq!(
            bump.stages[0].agents[0].instructions.as_deref(),
            Some("keep it short"),
            "the stage's own beside the kind's"
        );
    }

    /// kinds-profile's "A statechart kind that starts unready".
    #[test]
    fn a_statechart_kind_starts_unready_where_it_says_so() {
        let read = |key: &str| {
            let text = format!(
                "[kinds.tend]\ntitle = \"Tend\"\n{key}\n[kinds.tend.regions.main]\ninitial = \"done\"\n\n\
                 [kinds.tend.regions.main.states.done]\nfinal = true\n"
            );
            let read = weir_kinds::read_kinds(&text).expect("the declaration reads");
            let tables: Table = text.parse().expect("the declaration parses");
            let mut problems = vec![];
            let kind = &read.statecharts["tend"];
            let kind = map_statechart(kind, &tables, &|at| Err(at.into()), false, &mut problems);
            assert_eq!(problems, Vec::<String>::new());
            kind.starts_unready
        };
        assert!(read("starts_unready = true\n"));
        assert!(!read("starts_unready = false\n"));
        assert!(!read(""));
    }

    #[test]
    fn a_statechart_kind_is_read_through_weirs_crate() {
        // weir's crate reads persona beside a simple kind, each in its
        // format, its statechart's text the kind's table alone, and refuses
        // a table holding both `stages` and `regions`, naming the field
        // (flume-reads-and-runs-both-kind-formats-side-by-side).
        let repository = declaring_persona("persona");
        let KindsRead::Read { kinds, .. } = repository.read() else {
            panic!("persona did not read");
        };
        assert_eq!(
            kinds
                .iter()
                .map(|kind| (kind.name.as_str(), kind.is_statechart()))
                .collect::<Vec<_>>(),
            vec![("bump", false), ("persona", true)],
            "each kind in its format"
        );
        let persona = &kinds[1];
        assert_eq!(
            (
                persona.branch_prefix.as_str(),
                persona.lands,
                persona.version
            ),
            ("persona", true, 1)
        );
        assert!(persona.stages.is_empty(), "{:?}", persona.stages);
        let chart = persona.statechart.as_ref().expect("persona's statechart");
        assert_eq!(chart.title, "Persona test");
        assert!(
            chart.text.contains("[kinds.persona]") && !chart.text.contains("[kinds.bump"),
            "{}",
            chart.text
        );
        assert_eq!(
            chart.stages.keys().collect::<Vec<_>>(),
            vec!["stages.build", "stages.test"]
        );
        let build = &chart.stages["stages.build"];
        match &build.agents {
            ChartAgents::Entries(entries) => {
                assert_eq!(
                    entries
                        .iter()
                        .map(|agent| agent.model.as_ref().and_then(flume_seams::PerProgram::one))
                        .collect::<Vec<_>>(),
                    vec![Some("opus")]
                );
            }
            other => panic!("build's agents read as {other:?}"),
        }
        assert_eq!(build.deliverables, vec![Deliverable::Commits]);
        assert_eq!(
            (build.on_fail.as_deref(), build.send_back_limit),
            (Some("build"), Some(2))
        );
        let test = &chart.stages["stages.test"];
        assert_eq!(
            test.agents,
            ChartAgents::Rule {
                rule: "every-file".into(),
                pattern: Some("personas/*.md".into()),
                names: Box::default(),
            }
        );
        assert_eq!(test.join, Join::All);
        assert_eq!(
            test.deliverables,
            vec![Deliverable::CommittedReport {
                path: "tests/personas.md".into()
            }]
        );
        assert_eq!(test.prompt.as_deref(), Some("Test {{file}}."));
        // A table holding both stages and regions.
        repository.write(
        DECLARATION,
        "[kinds.both]\nstages = []\nlands = true\n\n[kinds.both.regions.r]\ninitial = \"s\"\n\n[kinds.both.regions.r.states.s]\nfinal = true\n",
    );
        repository.commit("stages and regions");
        match repository.read() {
            KindsRead::CouldNotRead { reason } => {
                assert!(reason.contains("kinds.both.regions"), "{reason}");
            }
            other => panic!("a table of stages and regions read as {other:?}"),
        }
    }

    /// The kind `train`, landing with no stages, `more` its further
    /// fields, beside its landing fix `mend`, a one-stage kind.
    fn trained(more: &str) -> String {
        format!(
            "[kinds.train]\nbranch = \"train\"\nlands = true\nstages = []\n{more}\n\n\
             [kinds.mend]\nversion = 1\nbranch = \"mend\"\nlands = true\n\n\
             [[kinds.mend.stages]]\nname = \"code\"\nprompt = \"prompts/code.md\"\n\
             deliverables = [\"commits\"]\nagents = [{{}}]\n"
        )
    }

    /// A tree whose declaration is `declaration`, its stages' prompt
    /// beside it, committed.
    fn declaring_trained(declaration: &str) -> Tree {
        let repository = Tree::new("trained");
        repository.write(DECLARATION, declaration);
        repository.write(".config/prompts/code.md", "{{brief}}");
        repository.commit("the declaration");
        repository
    }

    /// Each kind's landing fix and its bound, by the kind's name.
    fn landing_fixes(repository: &Tree) -> BTreeMap<String, (Option<String>, Option<u32>)> {
        match repository.read() {
            KindsRead::Read { kinds, .. } => kinds
                .into_iter()
                .map(|kind| (kind.name, (kind.fix, kind.fix_limit)))
                .collect(),
            other => panic!("the declaration read as {other:?}"),
        }
    }

    #[test]
    fn a_kind_with_no_stages_names_its_landing_fix_and_its_bound() {
        // weir's crate reads a kind's `landing_fix` and
        // `max_landing_fixes`, and the profile maps them onto the kind of
        // its fixes, spelled as weir spells the identity, and its bound; a
        // kind that gives neither names neither
        // (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
        let declared = format!(
            "{}\n[kinds.yard]\nbranch = \"yard\"\nlands = true\nstages = []\n",
            trained("landing_fix = \"repo/mend@1\"\nmax_landing_fixes = 2")
        );
        let none = (None, None);
        assert_eq!(
            landing_fixes(&declaring_trained(&declared)),
            BTreeMap::from([
                ("mend".to_string(), none.clone()),
                (
                    "train".to_string(),
                    (Some("repo/mend@1".to_string()), Some(2))
                ),
                ("yard".to_string(), none),
            ]),
            "each kind's landing fix and its bound"
        );
    }

    /// kinds-profile's "Both formats, given and left out".
    #[test]
    fn a_kind_gives_what_it_lands_as() {
        let given = |repository: &Tree| match repository.read() {
            KindsRead::Read { kinds, .. } => kinds
                .into_iter()
                .map(|kind| (kind.name, kind.lands_as))
                .collect::<BTreeMap<_, _>>(),
            other => panic!("the declaration read as {other:?}"),
        };
        let feat = Some("feat".to_string());
        assert_eq!(
            given(&declaring_trained(&trained("lands_as = \"feat\""))),
            BTreeMap::from([
                ("mend".to_string(), None),
                ("train".to_string(), feat.clone())
            ]),
            "a simple kind that gives it and one that does not"
        );
        let repository = declaring_persona("lands-as");
        assert_eq!(given(&repository)["persona"], None, "a statechart kind's");
        repository.write(
            DECLARATION,
            &PERSONA.replacen("lands = true\n", "lands = true\nlands_as = \"feat\"\n", 1),
        );
        repository.commit("persona lands as a feature");
        assert_eq!(given(&repository)["persona"], feat, "a statechart kind's");
    }

    #[test]
    fn a_landing_fix_weir_refuses_is_named_in_weirs_words() {
        // A bare name, a name with no version, and either field on a kind
        // with stages are answered as could not be read in weir's words,
        // naming the field.
        for named in ["mend", "repo/mend"] {
            let reason =
                declaring_trained(&trained(&format!("landing_fix = \"{named}\""))).could_not_read();
            assert!(
                reason.contains("kinds.train.landing_fix") && reason.contains("is no identity"),
                "{named} not refused as no identity: {reason}"
            );
        }
        let reason = declaring_trained(&format!(
            "{}\n[kinds.bump]\nbranch = \"bump\"\n\
             landing_fix = \"flume/fix@1\"\nmax_landing_fixes = 1\n\n\
             [[kinds.bump.stages]]\nname = \"code\"\nprompt = \"prompts/code.md\"\n\
             deliverables = [\"commits\"]\nagents = [{{}}]\n",
            trained("")
        ))
        .could_not_read();
        for field in ["kinds.bump.landing_fix", "kinds.bump.max_landing_fixes"] {
            assert!(
                reason.contains(&format!("{field}: is on a kind with stages")),
                "{field} not refused as on a kind with stages: {reason}"
            );
        }
    }

    #[test]
    fn a_landing_fix_bound_past_what_flume_counts_is_refused() {
        // weir reads the count, and the profile refuses a bound past what
        // flume counts, naming the field.
        let reason = declaring_trained(&trained(
            "landing_fix = \"repo/mend@1\"\nmax_landing_fixes = 4294967296",
        ))
        .could_not_read();
        assert!(
            reason.contains("kinds.train.max_landing_fixes: is more than flume counts"),
            "{reason}"
        );
    }

    /// The one-stage kind `bump`, `kind` further keys of its own table and
    /// `stage` of its stage's.
    fn bumped(kind: &str, stage: &str) -> String {
        format!(
            "[kinds.bump]\nbranch = \"bump\"\n{kind}\n\n[[kinds.bump.stages]]\n\
             name = \"code\"\nprompt = \"prompts/code.md\"\n\
             deliverables = [\"commits\"]\nagents = [{{}}]\n{stage}\n"
        )
    }

    /// The statechart kind `ship`, `kind` further keys of its own table,
    /// `region` of its region's, `state` of its first state's and
    /// `transition` of that state's transition's.
    fn shipped(kind: &str, region: &str, state: &str, transition: &str) -> String {
        format!(
            "[kinds.ship]\ntitle = \"Ship\"\n{kind}\n\n[kinds.ship.regions.main]\n\
             initial = \"build\"\n{region}\n\n[kinds.ship.regions.main.states.build]\n\
             machine = \"stage\"\n\
             params = {{ agents = [{{}}], deliverables = [\"commits\"], prompt = \"prompts/code.md\" }}\n\
             transitions = [{{ when = {{ final = \"passed\" }}, to = \"done\"{transition} }}]\n{state}\n\n\
             [kinds.ship.regions.main.states.done]\nfinal = true\n"
        )
    }

    /// kinds-profile's "A key that a kind's form lacks refuses the kind",
    /// "A refusal of a key says what to write" and "A statechart's agents
    /// table is never another tool's": each refusal whole, with no value of
    /// the file.
    #[test]
    fn a_key_a_kind_lacks_says_what_to_write() {
        const NOTE: &str = "take it out, or keep its words in a note";
        const AGENTS: &str =
            "a stage's agents stand in its state's params, as params = { agents = [{ … }] }";
        let build = "kinds.ship.regions.main.states.build";
        let refused = |table: &str, key: &str, what: &str| {
            format!("{table}.{key}: is no key of {table}; {what}")
        };
        for (named, declaration, reasons) in [
            (
                "a close key of a stage",
                bumped("", "polcy = \"manual\""),
                vec![refused(
                    "kinds.bump.stages[0]",
                    "polcy",
                    "the closest is policy",
                )],
            ),
            (
                "a key close to none, and a close one",
                bumped("owner = \"docs\"", "quite = \"45m\""),
                vec![
                    refused("kinds.bump", "owner", NOTE),
                    refused("kinds.bump.stages[0]", "quite", "the closest is quiet"),
                ],
            ),
            (
                "the landing fix's old spellings",
                trained("fix = \"repo/mend@1\"\nmax_fixes = 2"),
                vec![
                    refused("kinds.train", "fix", "the closest is landing_fix"),
                    refused(
                        "kinds.train",
                        "max_fixes",
                        "the closest is max_landing_fixes",
                    ),
                ],
            ),
            (
                "a misspelled table",
                bumped("elaboraton = { rounds = 2 }", ""),
                vec![refused(
                    "kinds.bump",
                    "elaboraton",
                    "the closest is elaboration",
                )],
            ),
            (
                "an array of tables",
                bumped("", "[[kinds.bump.widgets]]\nname = \"x\""),
                vec![refused("kinds.bump", "widgets", NOTE)],
            ),
            (
                "settings beside misspelled stages",
                "[kinds.tidy.agents]\nmodel = \"opus\"\n\n[[kinds.tidy.stagse]]\nname = \"x\"\n"
                    .to_string(),
                vec![refused("kinds.tidy", "stagse", "the closest is stages")],
            ),
            (
                "agents of a statechart kind",
                shipped("agents = { model = \"opus\" }", "", "", ""),
                vec![refused("kinds.ship", "agents", AGENTS)],
            ),
            (
                "agents of a state",
                shipped(
                    "",
                    "",
                    "agents = { rule = \"every-file\", pattern = \"*.md\" }",
                    "",
                ),
                vec![refused(build, "agents", AGENTS)],
            ),
            (
                "a key in each table of a statechart",
                shipped(
                    "lables = \"x\"",
                    "intial = \"build\"",
                    "machin = \"stage\"\n\
                     entry = [{ do = \"x\", arg = 1 }]\n\
                     decision = { kind = \"stalled\", answers = [\"retry\"], answer = \"x\" }",
                    ", efects = []",
                ),
                vec![
                    refused("kinds.ship", "lables", "the closest is label"),
                    refused(
                        "kinds.ship.regions.main",
                        "intial",
                        "the closest is initial",
                    ),
                    refused(build, "machin", "the closest is machine"),
                    refused(
                        &format!("{build}.decision"),
                        "answer",
                        "the closest is answers",
                    ),
                    refused(&format!("{build}.entry[0]"), "arg", "the closest is args"),
                    refused(
                        &format!("{build}.transitions[0]"),
                        "efects",
                        "the closest is effects",
                    ),
                ],
            ),
        ] {
            assert_eq!(
                declaring_trained(&declaration).could_not_read(),
                reasons.join("; "),
                "{named}"
            );
        }
        // Beside a fault that the profile finds itself.
        let reason = declaring_trained(
            &bumped("brnch = \"b\"", "polcy = \"manual\"").replace("code.md", "gone.md"),
        )
        .could_not_read();
        for field in [
            "kinds.bump.brnch: ",
            "kinds.bump.stages[0].polcy: ",
            "kinds.bump.stages[0].prompt: ",
        ] {
            assert!(reason.contains(field), "{field} is not named in {reason}");
        }
    }

    /// kinds-profile's "Words for a person stand in a kind" and "Another
    /// tool's table in a kind is passed over".
    #[test]
    fn words_for_a_person_and_another_tools_table_stand_in_a_kind() {
        let kinds = |declaration: String| match declaring_trained(&declaration).read() {
            KindsRead::Read { kinds, .. } => kinds,
            other => panic!("{declaration} read as {other:?}"),
        };
        let words = "doc = \"What it is for.\"\nnote = [\"a\", \"b\"]";
        assert_eq!(kinds(bumped(words, words)), kinds(bumped("", "")));
        assert_eq!(
            kinds(bumped(
                "elaboration = { rounds = 2 }\ndashboard = { colour = \"red\" }",
                "dashboard = { colour = \"red\" }"
            )),
            kinds(bumped("", "")),
            "another tool's tables"
        );
        let mut told = kinds(shipped(words, words, words, ", note = \"n\""));
        let mut bare = kinds(shipped("", "", "", ""));
        for kind in told.iter_mut().chain(&mut bare) {
            kind.statechart.as_mut().expect("a statechart").text.clear();
        }
        assert_eq!(told, bare, "but for the statechart's text");
    }

    /// kinds-profile's "A held kind is read back whatever keys it holds": a
    /// place launched before such a key was refused runs on.
    #[test]
    fn a_held_kind_with_a_key_its_form_lacks_reads_back() {
        let held = |text: String| {
            let kind = KindStatechart {
                title: "Ship".into(),
                text,
                stages: BTreeMap::new(),
            };
            let template = "[kinds.stage]\ntitle = \"A stage\"\n\n[kinds.stage.regions.run]\n\
                            initial = \"over\"\n\n[kinds.stage.regions.run.states.over]\nfinal = true\n";
            Weir.read_statechart(&kind, template)
                .expect("a held kind reads back")
        };
        let given = held(shipped("lables = \"x\"", "", "colour = \"red\"", ""));
        let bare = held(shipped("", "", "", ""));
        assert_eq!(
            given.chart.regions["main"]
                .states
                .keys()
                .collect::<Vec<_>>(),
            bare.chart.regions["main"].states.keys().collect::<Vec<_>>()
        );
        assert_eq!(
            given.chart.regions["main"].states["build"].transitions,
            bare.chart.regions["main"].states["build"].transitions
        );
    }

    #[test]
    fn a_mode_that_is_neither_refuses_the_read_naming_the_field() {
        // A program's own value given bare, a list and a table naming no
        // program each fail the read, naming the table's `mode`, in a
        // repository's table for a kind it does not declare, in a stage's
        // of a kind's own and in its agents table.
        let repository = Tree::new("declared-bad-mode");
        repository.write(
            DECLARATION,
            "[kinds.change.agents]\nmode = \"auto\"\n\n[kinds.bump.agents.stages.code]\nmode = {}\n\n\
             [[kinds.bump.stages]]\nname = \"code\"\nprompt = \"prompts/bump-code.md\"\n\
             deliverables = [\"commits\"]\nagents = [{ mode = [\"edits\"] }]\n",
        );
        repository.write(".config/prompts/bump-code.md", "{{brief}}");
        repository.commit("modes that are neither");
        let reason = repository.could_not_read();
        for field in [
            "kinds.change.agents.mode",
            "kinds.bump.agents.stages.code.mode",
            "kinds.bump.stages[0].agents[0].mode",
            "`auto`",
        ] {
            assert!(
                reason.contains(field),
                "the read names not {field}: {reason}"
            );
        }
    }

    #[test]
    fn an_environment_in_any_declaration_refuses_the_read_naming_the_field() {
        // An agent's environment is its account's alone, so an `env` in a
        // repository's agents table for a kind it does not declare, in a
        // kind's own, or in a launch's declaration fails the read, naming
        // the field (a-kind-names-nothing-a-host-owns).
        let repository = Tree::new("declared-env");
        repository.write(
            DECLARATION,
            "[kinds.change.agents]\nenv = { A = \"b\" }\n\n\
             [[kinds.bump.stages]]\nname = \"code\"\nprompt = \"prompts/bump-code.md\"\n\
             deliverables = [\"commits\"]\nagents = [{ env = { B = \"c\" } }]\n",
        );
        repository.write(".config/prompts/bump-code.md", "{{brief}}");
        repository.commit("environments in the declaration");
        let reason = repository.could_not_read();
        for field in [
            "kinds.change.agents.env",
            "kinds.bump.stages[0].agents[0].env",
        ] {
            assert!(
                reason.contains(field),
                "the read names not {field}: {reason}"
            );
        }
        let launched = read(
            "[kinds.bump.agents.stages.code]\nenv = { C = \"d\" }\n\n[[kinds.bump.stages]]\nname = \"code\"\nprompt = \"prompts/bump-code.md\"\ndeliverables = [\"commits\"]\n",
            Whose::Launch,
            &|path| Ok((path.to_string(), "{{brief}}".to_string())),
        );
        match launched {
            KindsRead::CouldNotRead { reason } => assert!(
                reason.contains("kinds.bump.agents.stages.code.env"),
                "the launch's declaration's read names not the field: {reason}"
            ),
            other => panic!("a launch's declaration giving an environment read as {other:?}"),
        }
    }

    #[test]
    fn a_prompt_the_revision_lacks_is_named() {
        // A stage's prompt the declaration's revision lacks fails the read,
        // naming the field and the prompt's path in the tree.
        let repository = Tree::new("no-prompt");
        repository.write(
            DECLARATION,
            "[kinds.bump]\n\n[[kinds.bump.stages]]\nname = \"code\"\nprompt = \"prompts/gone.md\"\ndeliverables = [\"commits\"]\nagents = [{}]\n",
        );
        repository.commit("no prompt");
        let reason = repository.could_not_read();
        assert!(
            reason.contains("kinds.bump.stages[0].prompt")
                && reason.contains(".config/prompts/gone.md"),
            "{reason}"
        );
    }

    #[test]
    fn a_repository_with_no_declaration_declares_no_kind() {
        let repository = Tree::new("none");
        repository.commit("nothing declared");
        assert_eq!(
            repository.read(),
            KindsRead::Read {
                kinds: vec![],
                settings: Default::default(),
                agents: Box::default(),
            }
        );
    }

    #[test]
    fn a_binding_names_each_seams_profile_as_written() {
        // `[profiles]` names each seam's profile as written, a profile
        // flume does not hold among them, which the core refuses at the
        // launch naming those there are; a declaration with no `[profiles]`
        // binds none; and flume's own repository binds git-worktree,
        // openspec and sluice.
        assert_eq!(
            profiles("[profiles]\nplace = \"worktrunk\"\n\n[kinds.notes]\n"),
            Ok(Binding {
                place: Some("worktrunk".into()),
                ..Binding::default()
            })
        );
        assert_eq!(profiles("[kinds.notes]\n"), Ok(Binding::default()));
        assert_eq!(
            profiles("[profiles]\nplace = 3\n"),
            Err("profiles.place: must be a profile's name".into())
        );
        assert_eq!(
            profiles(include_str!("../../../../../../.config/flume.toml")),
            Ok(Binding {
                place: Some("git-worktree".into()),
                change: Some("openspec".into()),
                merge_queue: Some("sluice".into()),
                claims: None,
            })
        );
    }

    #[test]
    fn a_settings_file_outside_the_repository_or_not_at_the_revision_fails_the_read() {
        // A file by `..` past the repository's root, and one the revision
        // does not hold though the working tree does, each fail the read
        // naming the field and the file.
        let repository = Tree::new("own-file");
        repository.write(
            DECLARATION,
            "[kinds.change.agents.programs.claude]\nfile = \"../../claude.json\"\n\n\
             [kinds.bump.agents.programs.claude]\nfile = \"claude-bump.json\"\n\n\
             [[kinds.bump.stages]]\nname = \"code\"\nprompt = \"prompts/bump-code.md\"\n\
             deliverables = [\"commits\"]\n",
        );
        repository.write(".config/prompts/bump-code.md", "{{brief}}");
        repository.commit("files flume cannot read");
        repository.write(".config/claude-bump.json", "{}");
        let reason = repository.could_not_read();
        for field in [
            "kinds.change.agents.programs.claude.file: ../../claude.json lies outside the repository",
            "kinds.bump.agents.programs.claude.file: .config/claude-bump.json is not in",
        ] {
            assert!(reason.contains(field), "the read names not {field}: {reason}");
        }
    }

    #[test]
    fn a_statechart_stages_prompt_the_revision_lacks_is_named() {
        // A stage's `prompt` is read beside the declaration at the revision
        // as a simple stage's is, and named by its path where it cannot be
        // read; a key of `params` weir does not name is the template's, and
        // ignored.
        let repository = Tree::new("persona-no-prompt");
        repository.write(
            DECLARATION,
            &PERSONA.replace(
                "prompt = \"prompts/build.md\"",
                "prompt = \"prompts/build.md\", colour = \"blue\"",
            ),
        );
        repository.write(".config/prompts/build.md", "Build.");
        repository.commit("persona with no test prompt");
        let reason = repository.could_not_read();
        assert!(
            reason.contains("kinds.persona.regions.stages.states.test.params.prompt")
                && reason.contains(".config/prompts/test.md"),
            "{reason}"
        );
        assert!(
            !reason.contains("colour") && !reason.contains("states.build"),
            "{reason}"
        );
    }

    /// kinds-profile's "Every own kind read": no declaration or prompt of
    /// any version of flume's own kinds names a call to a remote, since a
    /// conflict's fix merges the revision the merge queue names, which the
    /// host's clone holds
    /// (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs); change@1
    /// to change@14, chore@1 to chore@3 and fix@1 to fix@3 among them.
    #[test]
    fn no_own_kind_tells_an_agent_to_call_a_remote() {
        let read: Vec<&str> = OWN.iter().map(|own| own.identity).collect();
        assert!(
            read.contains(&"flume/change@14"),
            "change@14 among the versions read: {read:?}"
        );
        for own in OWN {
            let files =
                std::iter::once((KIND_TOML, own.declaration)).chain(own.prompts.iter().copied());
            for (path, text) in files {
                // The calls as text, never an argument list, which the
                // fence of git's calls to a remote reads as a call
                // (a-host-fetches-only-for-an-act-even-under-load).
                for call in "git fetch\ngit pull\ngit ls-remote\ngit remote update".lines() {
                    assert!(
                        !text.contains(call),
                        "{}'s {path} names {call}",
                        own.identity
                    );
                }
            }
        }
    }
}
