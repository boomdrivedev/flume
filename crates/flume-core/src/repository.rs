//! What flume reads of a repository for a caller about to launch there,
//! with no launch: its binding as it holds its default branch, whether
//! the merge queue it binds lands that branch, and each kind flume would
//! run there with whether it lands and what of the binding refuses it.
//! Status gives it for each repository its caller names, read where it
//! lives at each read, fetching and writing nothing, with the age
//! of each copy of it that its merge queue keeps, or the host's fetcher
//! where it binds none
//! (status-reads-a-repositorys-binding-as-it-holds-its-default-branch-and-fetches-nothing,
//! a-host-fetches-only-for-an-act-even-under-load,
//! flume-reads-whether-a-host-runs-sluice-from-one-fact).
//!
//! flume host keeps a part for each repository that a client names. A change
//! heard in the repository's merge queue names it. flume host then reads
//! again what the merge queue says of it, and its binding and kinds only
//! where its default branch stands at another commit. It reads all of it when
//! a client first names it, and once a minute
//! (flume-host-answers-status-from-the-status-it-keeps).

use crate::reading::reads_change;
use crate::status::{merge_queue_by, CopiesReading};
use crate::Engine;
use flume_seams::{
    BindingHeld, HeldFrom, History, Kind, KindIdentity, Kinds, KindsRead, LandsOn, Launch,
    LockRead, OriginBranch, Revision, Seconds, LAUNCH_SOURCE, OWN_SOURCE, REPO_SOURCE,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The words for the kinds that `repository` declares at `revision` where
/// they could not be read, for `reason`, naming the file that declares them
/// where the kinds profile reads one
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
pub(crate) fn kinds_unread(
    kinds: &dyn Kinds,
    repository: &str,
    revision: &Revision,
    reason: &str,
) -> String {
    let file = kinds
        .declaration_path()
        .map(|path| format!(" in {path}"))
        .unwrap_or_default();
    format!("the kinds {repository} declares{file} at {revision} could not be read: {reason}")
}

/// One repository a caller named, as status reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepositoryStatus {
    /// The repository's folder, as the caller named it.
    pub repository: String,
    /// Its binding as it holds its default branch, or why it could not be
    /// read.
    pub binding: BindingHeld,
    /// The merge queue it binds and whether that queue lands its default
    /// branch.
    pub merge_queue: MergeQueueBound,
    /// Each kind flume would run there: flume's own, the repository's at
    /// its default branch, and each its lock records from a host's
    /// source.
    pub kinds: Vec<KindLands>,
    /// Each source of context that a stage there may ask, the repository's
    /// own over the host's, with the file that sets it and the program that
    /// its name finds
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub context: Vec<crate::ContextSourceStatus>,
    /// Why the repository's sources could not be read, none where they were.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_unread: Option<String>,
    /// The copies of the repository that the merge queue it binds keeps,
    /// or the host's fetcher where it binds none, beside its binding, each
    /// with its age at the ask; none where it binds a merge queue flume
    /// does not carry
    /// (a-host-fetches-only-for-an-act-even-under-load).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copies: Option<crate::CopiesStatus>,
    /// That the merge queue's part, the copies, is as last read, with
    /// its age at the ask and why none is newer; none where it answered
    /// in time, and where nothing was read before
    /// (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_read: Option<crate::LastReadStatus>,
}

/// The merge queue a repository binds: its profile's name, none where it
/// names none; whether flume carries that profile and it lands the
/// default branch; and, where not, the words saying what is missing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeQueueBound {
    pub profile: Option<String>,
    pub ready: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
}

/// A kind flume would run in a repository: its identity, whether it lands
/// (none where flume could not read the kind), and the words a launch of
/// it there is refused with by the host's settings, which do not take it, or
/// by the repository's binding, none where neither refuses it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KindLands {
    pub kind: String,
    pub lands: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
}

impl Engine {
    /// `repository` as it holds its default branch, asked alone.
    pub fn repository(&self, repository: &str) -> RepositoryStatus {
        let half = self.queued_half(repository, Arc::new(self.committed(repository)));
        let named = [(repository, &half.committed.binding)];
        let mut reads = self.repository_reads(&[], &named, merge_queue_by());
        half.part(reads.named.remove(0), self.host.now()).status()
    }

    /// What the commit that `repository`'s default branch stands at gives:
    /// its binding, and each kind flume would run there.
    pub(crate) fn committed(&self, repository: &str) -> Committed {
        let kinds = self.resolver.kinds();
        let binding = kinds.read_binding_held(repository);
        let change = self.change_words(repository, &binding);
        let mut read = vec![];
        for own in kinds.flumes_own() {
            read.push((own.identity.spelled, Ok(own.kind)));
        }
        if let BindingHeld::Read { revision, .. } = &binding {
            read.extend(self.repositorys_kinds(repository, revision));
            read.extend(self.locked_kinds(repository, revision));
        }
        Committed {
            binding,
            change,
            kinds: read,
        }
    }

    /// Whether the default branch of `part`'s repository stands at the
    /// commit that its binding was read at still, by the rule that the
    /// binding is read by: `origin`'s branch where the copy holds it, else
    /// the repository's own. Never where the binding could not be read.
    pub(crate) fn stands_at_its_commit(&self, part: &RepositoryPart) -> bool {
        let BindingHeld::Read {
            branch,
            revision,
            from,
            ..
        } = &part.committed.binding
        else {
            return false;
        };
        let repository = &part.repository;
        if self.history.default_branch(repository).as_ref() != Ok(branch) {
            return false;
        }
        match self.history.origin_held(repository, branch) {
            OriginBranch::At { revision: at } => *from == HeldFrom::Origin && at == *revision,
            _ => {
                *from == HeldFrom::Local
                    && self.history.head(repository, branch).as_ref() == Some(revision)
            }
        }
    }

    /// The part of `repository` that `committed` begins, with what its merge
    /// queue answers of its default branch, and its copies still to read.
    pub(crate) fn queued_half(&self, repository: &str, committed: Arc<Committed>) -> HalfRead {
        HalfRead {
            repository: repository.to_string(),
            merge_queue: self.merge_queue_bound(repository, &committed.binding),
            untaken: self.untaken_of(&committed),
            committed,
            context: (self.sources_of(repository)).map(|sources| self.sources_shown(&sources)),
        }
    }

    /// Each kind of `committed` that the host's settings do not take, as they
    /// stand now, by its identity, with their words. They change with no
    /// commit, so each read of the part reads them.
    fn untaken_of(&self, committed: &Committed) -> BTreeMap<String, String> {
        let kinds = committed.kinds.iter().map(|(kind, _)| kind);
        kinds
            .filter_map(|kind| Some((kind.clone(), self.takes_named(kind).err()?.words)))
            .collect()
    }

    /// The merge queue `binding` names, and whether it lands the default
    /// branch the binding was read at.
    fn merge_queue_bound(&self, repository: &str, binding: &BindingHeld) -> MergeQueueBound {
        let unready = |profile: Option<String>, words: String| MergeQueueBound {
            profile,
            ready: false,
            words: Some(words),
        };
        let (branch, revision, declaration, named) = match binding {
            BindingHeld::Read {
                branch,
                revision,
                declaration,
                binding,
                ..
            } => (branch, revision, declaration, &binding.merge_queue),
            BindingHeld::CouldNotRead { reason } => {
                return unready(
                    None,
                    format!("the binding of {repository} could not be read: {reason}"),
                )
            }
        };
        let Some(name) = named else {
            let words = match (declaration, self.resolver.kinds().declaration_path()) {
                (Some(declaration), _) => {
                    format!("{declaration} at {branch} ({revision}) names no merge_queue in its [profiles]")
                }
                (None, Some(path)) => {
                    format!("{branch} ({revision}) holds no {path}, so nothing binds a merge queue")
                }
                (None, None) => format!(
                    "its kinds profile reads no declaration, so {repository} binds no merge queue"
                ),
            };
            return unready(None, words);
        };
        let Some(merge_queue) = self.resolver.merge_queue(name) else {
            return unready(
                Some(name.clone()),
                format!("no merge queue profile is named {name}"),
            );
        };
        match merge_queue.lands_on(repository, branch) {
            LandsOn::Lands => MergeQueueBound {
                profile: Some(name.clone()),
                ready: true,
                words: None,
            },
            LandsOn::Not { reason } => unready(
                Some(name.clone()),
                format!("{name} does not land {branch}: {reason}"),
            ),
            LandsOn::CouldNotRead { reason } => unready(
                Some(name.clone()),
                format!("{name} could not say whether it lands {branch}: {reason}"),
            ),
        }
    }

    /// The words a kind that reads a change is refused with by `binding`,
    /// none where it binds a change profile flume carries.
    fn change_words(&self, repository: &str, binding: &BindingHeld) -> Option<String> {
        match binding {
            BindingHeld::Read { binding, .. } => match &binding.change {
                Some(name) if self.resolver.change(name).is_some() => None,
                Some(name) => Some(format!("no change profile is named {name}")),
                None => Some(format!("{repository} binds no change profile")),
            },
            BindingHeld::CouldNotRead { reason } => Some(format!(
                "the binding of {repository} could not be read: {reason}"
            )),
        }
    }

    /// Each kind the repository declares at `revision`, by its identity.
    fn repositorys_kinds(
        &self,
        repository: &str,
        revision: &Revision,
    ) -> Vec<(String, Result<Kind, String>)> {
        let kinds = self.resolver.kinds();
        match kinds.read_kinds(repository, revision) {
            KindsRead::Read {
                kinds: declared, ..
            } => declared
                .into_iter()
                .map(|kind| {
                    let spelled = kinds
                        .identity_of(REPO_SOURCE, &kind.name, kind.version)
                        .map_or_else(
                            |_| format!("{REPO_SOURCE}/{}@{}", kind.name, kind.version),
                            |identity: KindIdentity| identity.spelled,
                        );
                    (spelled, Ok(kind))
                })
                .collect(),
            KindsRead::CouldNotRead { reason } => vec![(
                format!("{REPO_SOURCE}/*"),
                Err(kinds_unread(kinds.as_ref(), repository, revision, &reason)),
            )],
        }
    }

    /// Each kind the repository's lock at `revision` records from a
    /// source of the host's, resolved as a launch of it would be.
    fn locked_kinds(
        &self,
        repository: &str,
        revision: &Revision,
    ) -> Vec<(String, Result<Kind, String>)> {
        let entries = match self.resolver.kinds().read_lock_at(repository, revision) {
            LockRead::Read { entries } => entries,
            LockRead::None | LockRead::CouldNotRead { .. } => return vec![],
        };
        entries
            .into_iter()
            .filter(|entry| {
                ![OWN_SOURCE, REPO_SOURCE, LAUNCH_SOURCE].contains(&entry.kind.source.as_str())
            })
            .map(|entry| {
                let launch = Launch {
                    repository: repository.to_string(),
                    kind: entry.kind.spelled.clone(),
                    ..Launch::default()
                };
                let kind = self
                    .find_kind(&launch, revision)
                    .map(|resolved| resolved.kind);
                (entry.kind.spelled, kind)
            })
            .collect()
    }
}

/// What one commit of a repository's default branch gives of it: its
/// binding, with the revision that it was read at, the words that refuse a
/// kind that reads a change, and each kind by its identity.
pub(crate) struct Committed {
    pub binding: BindingHeld,
    change: Option<String>,
    kinds: Vec<(String, Result<Kind, String>)>,
}

/// The sources of context that a repository and its host set, as they are read
/// now, or why the repository's could not be. The host's file and its programs
/// change with no commit, so each read of the part reads them.
type ContextShown = Result<Vec<crate::ContextSourceStatus>, String>;

/// A repository's part whose copies are still to read.
pub(crate) struct HalfRead {
    pub repository: String,
    pub committed: Arc<Committed>,
    merge_queue: MergeQueueBound,
    untaken: BTreeMap<String, String>,
    context: ContextShown,
}

impl HalfRead {
    /// The part with `copies`, read at the host's clock `read_at`.
    pub(crate) fn part(self, copies: CopiesReading, read_at: Seconds) -> RepositoryPart {
        RepositoryPart {
            repository: self.repository,
            committed: self.committed,
            merge_queue: self.merge_queue,
            untaken: self.untaken,
            context: self.context,
            copies,
            read_at,
        }
    }
}

/// A repository as status read it, in two halves: what its commit gives, and
/// what its merge queue answers of it
/// (flume-host-answers-status-from-the-status-it-keeps).
pub struct RepositoryPart {
    repository: String,
    pub(crate) committed: Arc<Committed>,
    merge_queue: MergeQueueBound,
    untaken: BTreeMap<String, String>,
    context: ContextShown,
    copies: CopiesReading,
    pub(crate) read_at: Seconds,
}

impl RepositoryPart {
    /// The repository's status, each age as it was at the read.
    pub(crate) fn status(&self) -> RepositoryStatus {
        let committed = &self.committed;
        let kinds = committed
            .kinds
            .iter()
            .map(|(kind, read)| match read {
                Ok(declared) => KindLands {
                    refused: self.untaken.get(kind).cloned().or_else(|| {
                        refused(
                            kind,
                            declared,
                            &self.merge_queue,
                            committed.change.as_deref(),
                        )
                    }),
                    kind: kind.clone(),
                    lands: Some(declared.lands),
                },
                Err(words) => KindLands {
                    kind: kind.clone(),
                    lands: None,
                    refused: Some(words.clone()),
                },
            })
            .collect();
        RepositoryStatus {
            repository: self.repository.clone(),
            binding: committed.binding.clone(),
            merge_queue: self.merge_queue.clone(),
            kinds,
            context: self.context.clone().unwrap_or_default(),
            context_unread: self.context.as_ref().err().cloned(),
            copies: self.copies.copies.clone(),
            last_read: self.copies.last_read.clone(),
        }
    }
}

/// The words a launch of `kind` is refused with by the repository's
/// binding, none where it refuses nothing.
fn refused(
    identity: &str,
    kind: &Kind,
    merge_queue: &MergeQueueBound,
    change: Option<&str>,
) -> Option<String> {
    if kind.lands && !merge_queue.ready {
        let words = merge_queue.words.as_deref().unwrap_or_default();
        return Some(format!(
            "the kind {identity} lands, and no merge queue lands it: {words}"
        ));
    }
    match change {
        Some(words) if reads_change(kind) => {
            Some(format!("the kind {identity} reads a change, and {words}"))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Answer, Defaults};
    use flume_fakes::*;
    use flume_seams::{Binding, Deliverable, HeldFrom, Policy, Settings, Stage};
    use std::sync::Arc;

    /// An engine over fresh fakes, with its kinds, resolver and the merge
    /// queue `queue` it carries.
    struct World {
        engine: Engine,
        kinds: Arc<FakeKinds>,
        queue: Arc<FakeMergeQueue>,
        fetcher: Arc<FakeFetcher>,
        git: Arc<FakeGit>,
        host: Arc<FakeHost>,
    }

    fn world() -> World {
        let git = FakeGit::new();
        let host = Arc::new(FakeHost::default());
        let kinds = Arc::new(FakeKinds::default());
        let resolver = Arc::new(FakeResolver::new(kinds.clone()));
        let queue = Arc::new(FakeMergeQueue::new(git.clone()));
        resolver.bind_merge_queue("queue", queue.clone());
        resolver.bind_change("change", Arc::new(FakeChange::new(git.clone())));
        let fetcher = Arc::new(FakeFetcher::new(git.clone(), host.clone()));
        let engine = Engine::new(
            resolver,
            Arc::new(FakeTerminal::new(host.clone())),
            Arc::new(FakeStore::default()),
            Arc::new(FakeDriveStores::default()),
            Arc::new(FakeHistory::new(git.clone())),
            host.clone(),
            Defaults {
                settings: Settings::default(),
                send_backs: 2,
            },
        )
        .with_fetcher(fetcher.clone());
        kinds.set_own(vec![kind("fix", true, false)]);
        World {
            engine,
            kinds,
            queue,
            fetcher,
            git,
            host,
        }
    }

    /// The kind `name`@1, landing where `lands`, its one stage writing a
    /// change where `change`.
    fn kind(name: &str, lands: bool, change: bool) -> Kind {
        let mut kind = crate::tests::record(Binding::default()).kind;
        kind.name = name.into();
        kind.lands = lands;
        kind.stages = vec![Stage {
            name: "work".into(),
            prompt: String::new(),
            policy: Policy::Auto,
            deliverables: if change {
                vec![Deliverable::ChangeWritten]
            } else {
                vec![Deliverable::Commits]
            },
            agents: vec![],
            quiet_limit: None,
            send_back_to: None,
            send_back_limit: None,
            makes: vec![],
            repeats: false,
            hibernates: false,
            standing: None,
            context: None,
        }];
        kind
    }

    fn bound(merge_queue: Option<&str>, change: Option<&str>) -> Binding {
        Binding {
            place: None,
            change: change.map(str::to_string),
            merge_queue: merge_queue.map(str::to_string),
            claims: None,
        }
    }

    fn held(declaration: bool, binding: Binding) -> BindingHeld {
        BindingHeld::Read {
            branch: "main".into(),
            revision: flume_fakes::commit(1),
            from: HeldFrom::Origin,
            declaration: declaration.then(|| ".config/flume.toml".to_string()),
            binding,
        }
    }

    #[test]
    fn a_repository_with_no_declaration_binds_no_merge_queue_and_names_the_file() {
        let world = world();
        world
            .kinds
            .set_binding_held("/r", held(false, Binding::default()));
        let status = world.engine.repository("/r");
        assert_eq!(status.merge_queue.profile, None);
        assert!(!status.merge_queue.ready);
        let words = status.merge_queue.words.unwrap();
        assert_eq!(
            words,
            "main (c000000000000000000000000000000000000001) holds no .config/flume.toml, so nothing binds a merge queue"
        );
        assert_eq!(
            status.kinds,
            vec![KindLands {
                kind: "flume/fix@1".into(),
                lands: Some(true),
                refused: Some(format!(
                    "the kind flume/fix@1 lands, and no merge queue lands it: {words}"
                )),
            }]
        );
    }

    #[test]
    fn a_declaration_naming_no_merge_queue_is_named() {
        let world = world();
        world
            .kinds
            .set_binding_held("/r", held(true, bound(None, Some("change"))));
        let status = world.engine.repository("/r");
        assert_eq!(
            status.merge_queue.words.as_deref(),
            Some(".config/flume.toml at main (c000000000000000000000000000000000000001) names no merge_queue in its [profiles]")
        );
    }

    #[test]
    fn a_bound_queue_that_lands_the_default_branch_is_ready_and_refuses_no_kind() {
        let world = world();
        world
            .kinds
            .set_binding_held("/r", held(true, bound(Some("queue"), Some("change"))));
        world.kinds.set_kinds_at(
            "/r",
            &flume_fakes::commit(1),
            vec![kind("spike", false, true)],
        );
        let status = world.engine.repository("/r");
        assert_eq!(
            status.merge_queue,
            MergeQueueBound {
                profile: Some("queue".into()),
                ready: true,
                words: None,
            }
        );
        assert_eq!(
            status.kinds,
            vec![
                KindLands {
                    kind: "flume/fix@1".into(),
                    lands: Some(true),
                    refused: None,
                },
                KindLands {
                    kind: "repo/spike@1".into(),
                    lands: Some(false),
                    refused: None,
                },
            ]
        );
        assert!(
            world
                .queue
                .log
                .calls()
                .contains(&"lands_on /r main".to_string()),
            "the queue is asked of the default branch"
        );
    }

    #[test]
    fn a_queue_that_does_not_land_the_branch_gives_its_words() {
        let world = world();
        world
            .kinds
            .set_binding_held("/r", held(true, bound(Some("queue"), None)));
        world.queue.set_lands_on(
            "/r",
            "main",
            LandsOn::Not {
                reason: "no policy at main".into(),
            },
        );
        world.kinds.set_kinds_at(
            "/r",
            &flume_fakes::commit(1),
            vec![kind("spec", false, true)],
        );
        let status = world.engine.repository("/r");
        assert_eq!(
            status.merge_queue,
            MergeQueueBound {
                profile: Some("queue".into()),
                ready: false,
                words: Some("queue does not land main: no policy at main".into()),
            }
        );
        assert_eq!(
            status.kinds[1].refused.as_deref(),
            Some("the kind repo/spec@1 reads a change, and /r binds no change profile"),
            "a kind that lands not is refused only for the change it reads"
        );
    }

    #[test]
    fn a_profile_flume_does_not_carry_is_no_merge_queue() {
        let world = world();
        world
            .kinds
            .set_binding_held("/r", held(true, bound(Some("other"), None)));
        let status = world.engine.repository("/r");
        assert_eq!(
            status.merge_queue,
            MergeQueueBound {
                profile: Some("other".into()),
                ready: false,
                words: Some("no merge queue profile is named other".into()),
            }
        );
    }

    #[test]
    fn a_binding_that_cannot_be_read_lists_flumes_own_kinds_refused() {
        let world = world();
        world.kinds.set_binding_held(
            "/r",
            BindingHeld::CouldNotRead {
                reason: "no default branch".into(),
            },
        );
        let status = world.engine.repository("/r");
        assert_eq!(
            status.merge_queue.words.as_deref(),
            Some("the binding of /r could not be read: no default branch")
        );
        assert_eq!(status.kinds.len(), 1);
        assert!(status.kinds[0].refused.is_some());
    }

    #[test]
    fn status_reads_each_repository_named_and_none_unnamed() {
        let world = world();
        world
            .kinds
            .set_binding_held("/r", held(false, Binding::default()));
        world
            .kinds
            .set_binding_held("/s", held(true, bound(Some("queue"), None)));
        let Answer::Status { repositories, .. } = world
            .engine
            .status_of(None, &["/r".to_string(), "/s".to_string()])
        else {
            panic!("a status");
        };
        assert_eq!(
            repositories
                .iter()
                .map(|status| (status.repository.as_str(), status.merge_queue.ready))
                .collect::<Vec<_>>(),
            vec![("/r", false), ("/s", true)]
        );
        let Answer::Status { repositories, .. } = world.engine.status(None) else {
            panic!("a status");
        };
        assert!(repositories.is_empty());
        let json = world.engine.status(None).to_json();
        assert!(!json.contains("repositories"), "{json}");
    }

    #[test]
    fn a_repository_read_fetches_and_launches_nothing() {
        let world = world();
        world
            .kinds
            .set_binding_held("/r", held(true, bound(Some("queue"), None)));
        world.engine.repository("/r");
        let kinds = world.kinds.log.calls();
        assert!(
            !kinds.iter().any(|entry| entry.starts_with("read_binding ")),
            "the launch's read is not made: {kinds:?}"
        );
        assert_eq!(
            world.queue.log.calls(),
            vec!["lands_on /r main".to_string(), "copies /r".to_string()],
            "the queue is asked whether it lands main and for its copies, and nothing else"
        );
    }

    /// place-status' "A repository that binds no merge queue": the copies
    /// a repository's status gives where its binding names no merge queue
    /// are the host's fetcher's, read with no call, with their age at the
    /// ask (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    #[test]
    fn a_repository_that_binds_no_queue_gives_the_fetchers_copies() {
        use flume_seams::{Fetcher, HeadFor, Host};
        let world = world();
        let main = world.git.init("/r", "main");
        world.git.set_origin("/r", "main", &main);
        world
            .kinds
            .set_binding_held("/r", held(true, bound(None, None)));
        let fetched = world.host.now();
        world.fetcher.head("/r", "origin", "main", HeadFor::Launch);
        world.fetcher.log.clear();
        world.host.advance(30);
        let status = world.engine.repository("/r");
        assert_eq!(
            status.copies,
            Some(crate::CopiesStatus::Read(vec![crate::CopyStatus {
                remote: "origin".into(),
                began: Some(flume_seams::rfc3339_of(fetched)),
                ended: Some(flume_seams::rfc3339_of(fetched)),
                refused: None,
                age: Some(30),
            }]))
        );
        assert_eq!(
            world.fetcher.log.calls(),
            vec!["copies /r".to_string()],
            "the fetcher is asked for its copies alone, with no call"
        );
        assert!(
            world.queue.log.calls().is_empty(),
            "no merge queue is asked"
        );
        world
            .kinds
            .set_binding_held("/r", held(true, bound(Some("queue"), None)));
        world.fetcher.log.clear();
        let status = world.engine.repository("/r");
        assert_eq!(
            status.copies,
            Some(crate::CopiesStatus::Read(vec![])),
            "a repository that binds a merge queue gives the queue's copies"
        );
        assert!(world.fetcher.log.calls().is_empty());
    }
}
