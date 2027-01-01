//! A launch. The kinds seam reads the kind that the launch's text names.
//! flume resolves the name over the three declarations, or from the source
//! that the name gives: flume's own, the repository's, the launch's, or one
//! that the host declares. A kind of flume's own or of a host's source is
//! checked against the locks. The place keeps where its kind came from
//! (a-kinds-name-resolves-to-exactly-one-kind-by-its-identity). The launch
//! reads the binding, and the base's revision where the merge queue says
//! the base lives, else at origin after a fetch, and keeps where it read
//! the base for status
//! (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin).
//! It makes every refusal before it makes anything. Then it makes one
//! place, readies it, and starts its first stage, holds it, or leaves it
//! waiting on readiness. The repository's settings for the kind are read
//! with its kinds and kept. Every stage's agent is resolved with the host's
//! configuration as it stands, so a program that no agent profile runs
//! refuses the launch (flume-refuses-a-launch-that-asks-for-more-than-it-runs).
//! The place's recipients are the launch's, else the one that the caller's
//! environment names, else the address of the agent of the place it runs
//! in, else the address that the standing agent that
//! launched it holds, else the session that the terminal says launched it,
//! else the answerer behind its stream. The place keeps where they came
//! from. The launch is refused when it finds none, when it runs in the pane
//! of an agent that stands for several addresses, or when it names an
//! address that wakes nothing and no answerer stands behind its stream. A
//! role's run has no recipients, and its address names its agents' session
//! (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
//! The newest submission that the merge queue holds of the branch at the
//! launch is an earlier place's of the same name. The place keeps it, so
//! that submission is never read as this place's. When the launch is
//! refused after the place's held state is created, it undoes what it
//! made, so nothing is left (a-launch-makes-one-place-whole-or-leaves-nothing).
//! The place's stream is chosen once: the launch's, else the first the
//! host's selectors give, for its repository and kind, its kind, then its
//! repository (the-hosts-selectors-give-a-places-stream-and-label-in-one-order),
//! else its drive's own where an attachment of the host names its drive
//! (an-attached-drives-places-run-in-a-stream-of-the-drives-own), else
//! `default`. No record another place wrote, its intent's affinity among
//! them, chooses it. A place flume launches for another place, a base
//! place's fix or a place for the notes sent on an earlier place's work,
//! takes its stream by the same order, and no launch copies an origin's
//! stream (flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone).
//! A stream that is none of the host's streams, or whose
//! multiplexer names a terminal profile that flume does not carry, refuses
//! the launch (each-place-runs-in-one-stream-that-the-host-declares).
//! The place's intent is the launch's name, else its repository and base.
//! A base place, whose kind lands and has no stages, is launched as any
//! place until its held state is written. Then the merge queue opens its
//! branch, and nothing else is made: no worktree, no readiness and no start
//! (a-base-places-branch-is-the-merge-queues-to-make-and-close). A launch on
//! the branch of a live place is refused, unless that place is a base place
//! whose submission is not open and whose work is not over
//! (no-place-checks-out-its-base-and-no-two-live-places-share-a-branch).
//! A launch whose branch stands takes the branch up where it names the
//! branch's head now, whoever made the branch: the place is a worktree on
//! that branch at that head, no branch cut, and the record of a kept branch,
//! where the host's own documents hold one, goes with the take-up, before
//! readiness and the first stage. One that names no head, or another head,
//! is refused naming the branch and its head, and one that names a head
//! where no branch stands is refused naming both; each before anything is
//! made, the branch and its record left as they stood
//! (one-live-place-for-each-repository-kind-and-name).
//! A launch that the drive grants again names no head and takes its own
//! branch up: a base place's where the branch lives, on its remote or on
//! this computer, with nothing opened, and any other's where this computer
//! kept it (a-launch-granted-again-starts-from-its-base). So does a later
//! launch of the same planned work. A branch that this computer kept of
//! other planned work of the same drive moves aside to a name of its own.

use crate::context::{refused_rules, GOALS};
use crate::machine::asks::requests::SetupBegins;
use crate::machine::asks::runs::{PlaceLive, PlaceReadied, ReadyAndLive};
use crate::machine::decide::Decides;
use crate::own::Table;
use crate::reading::reads_change;
use crate::repository::kinds_unread;
use crate::settings::{cannot_run, kind_started, no_stage_lacking, refused};
use crate::standing::{Standing, StandingHere};
use crate::subject::{refused_elaboration, refused_title};
use crate::{atoms, Answer, Bound, Engine};
use flume_seams::*;
use std::collections::BTreeMap;

/// `readiness` with each step by a name that its event holds, since a step
/// may be a command with a path of the computer in it.
pub(crate) fn named_steps(mut readiness: Readiness) -> Readiness {
    for step in &mut readiness.steps {
        step.step = limits::StepName::told(&step.step).as_str().to_string();
    }
    readiness
}

impl Engine {
    /// Launches one place, or refuses naming why
    /// (a-launch-makes-one-place-whole-or-leaves-nothing). A launch that
    /// gives an id starts once for it ([`Engine::launch_once`]). A recipient
    /// that its caller names, by the flag or by the environment, and that no
    /// event could hold is refused before anything is asked or made.
    pub fn launch(&self, launch: &Launch) -> Answer {
        let rules = launch.rules.join("\n");
        for (what, text) in [
            ("brief", launch.brief.as_deref()),
            ("goals", launch.goals.as_deref()),
            ("intent's words", launch.intent_brief.as_deref()),
            ("rules", Some(rules.as_str())),
        ] {
            let what = format!("the {what} of {}", launch.name);
            if let Some(refused) = self.refused_secret(&what, text) {
                return refused;
            }
        }
        let named = match launch.recipients.is_empty() {
            true => self.recipient_set().map(drop),
            false => self.recipients_named(&launch.recipients).map(drop),
        };
        if let Err(reason) = named {
            return Answer::refused(reason);
        }
        if let Some(id) = &launch.id {
            return self.launch_once(id, launch);
        }
        self.settle_attended();
        self.launch_now(launch)
    }

    /// Makes the place of `launch`, whose ask was read, or refuses naming
    /// why.
    pub(crate) fn launch_now(&self, launch: &Launch) -> Answer {
        match self.make_place(launch, None, None, None, None) {
            Ok(held) => Answer::Launched {
                place: self.place_status(&held),
            },
            Err(unmade) => Answer::refused(unmade.words),
        }
    }

    /// The kind a launch names, as the kinds seam reads its text
    /// (flume-defines-no-field-of-the-kind-format). It comes with the
    /// settings that the repository gives a kind of its name that it does
    /// not declare, which join whichever source the name resolves to
    /// (a-kind-names-nothing-a-host-owns); with the settings that the
    /// repository gives every kind; and with where the kind came from
    /// (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them). A
    /// source named is the only one searched: `flume` is flume's own,
    /// `repo` the repository's declaration at the base's revision, `launch`
    /// the launch's declaration, and any other a source that the host
    /// declares. A fault of the host's source refuses the launch before its
    /// packages are read. A name with no source resolves over the launch's
    /// declaration, the repository's and flume's own alone, never a host's
    /// source. The launch's and the repository's declarations hold one
    /// version of a name, and a version named that the one resolved does
    /// not hold refuses the launch. Among flume's own and a host's source,
    /// the version named is taken, else the newest that the repository's
    /// lock records, else the newest that the host's lock records, else the
    /// newest held. A version not held refuses the launch, naming those held
    /// (a-kinds-name-resolves-to-exactly-one-kind-by-its-identity). A kind
    /// of flume's own or of a host's source reads both locks, and is checked
    /// against each lock that records it. A kind of a host's source runs
    /// only when a lock records it (nothing-from-outside-runs-unlocked). A
    /// host's source's package is read before its locks are checked. So a
    /// package that weir refuses is named with its field whether or not a
    /// lock records it, and the hash checked is the one just read
    /// (a-kinds-content-matches-its-locks-hash-at-each-launch).
    ///
    /// A kind that the host's settings do not take is refused in their words:
    /// one named with its source before anything of it is read, and any other
    /// by the identity that its name resolved to
    /// (a-launch-is-offered-only-to-hosts-that-can-take-it).
    pub(crate) fn resolve_kind(
        &self,
        launch: &Launch,
        revision: &Revision,
    ) -> Result<Resolved, Lacking> {
        self.takes_named(&launch.kind)?;
        let resolved = self
            .find_kind(launch, revision)
            .map_err(|words| Lack::Kind.of(words))?;
        let identity = &resolved.from.identity;
        let taken = self.host.kinds_taken();
        match taken.refuses(&identity.source, &identity.name, Some(identity.version)) {
            Some(words) => Err(Cause::Untaken.of(words)),
            None => Ok(resolved),
        }
    }

    /// Refuses the kind that `text` names with its source where the host's
    /// settings do not take it. It reads nothing but them, so an offer is
    /// judged before its repository's clone is looked for. A name with no
    /// source, or one that flume does not read, is judged where it resolves,
    /// and so is one with no version whose settings name a version.
    pub(crate) fn takes_named(&self, text: &str) -> Result<(), Lacking> {
        let taken = self.host.kinds_taken();
        if taken == KindsTaken::Every {
            return Ok(());
        }
        let Ok(named) = self.resolver.kinds().read_named(text) else {
            return Ok(());
        };
        let refused =
            (named.source).and_then(|source| taken.refuses(&source, &named.name, named.version));
        refused.map_or(Ok(()), |words| Err(Cause::Untaken.of(words)))
    }

    /// Why the host's settings, as they stand now, do not take the kind that
    /// `place` runs, none where they do: a place launched before they named
    /// its kind starts and resumes no stage, and keeps its work.
    pub(crate) fn untaken_here(&self, place: &PlaceRecord) -> Option<String> {
        let source = match (&place.kind_from, place.declared) {
            (Some(from), _) => from.identity.source.as_str(),
            (None, Declared::Flume) => OWN_SOURCE,
            (None, Declared::Repository) => REPO_SOURCE,
            (None, Declared::Launch) => LAUNCH_SOURCE,
            // A place whose launch kept no source: no list names it.
            (None, Declared::Host) => "",
        };
        self.host
            .kinds_taken()
            .refuses(source, &place.kind.name, Some(place.kind.version))
    }

    /// The kind that a launch names, whether or not the host's settings take
    /// it, as [`Engine::resolve_kind`] resolves it.
    pub(crate) fn find_kind(
        &self,
        launch: &Launch,
        revision: &Revision,
    ) -> Result<Resolved, String> {
        let kinds = self.resolver.kinds();
        let named = kinds.read_named(&launch.kind).map_err(|reason| {
            format!(
                "the kind {} names no kind flume reads: {reason} (154)",
                launch.kind
            )
        })?;
        let source = match named.source.as_deref() {
            None => Search::Bare,
            Some(OWN_SOURCE) => Search::Own,
            Some(REPO_SOURCE) => Search::Repository,
            Some(LAUNCH_SOURCE) => Search::Launch,
            Some(source) => Search::Host(self.host_source(source, &named)?),
        };
        let (declared, mut given, every_kind) = match kinds.read_kinds(&launch.repository, revision)
        {
            KindsRead::Read {
                kinds,
                settings,
                agents,
            } => (kinds, settings, *agents),
            KindsRead::CouldNotRead { reason } => {
                return Err(kinds_unread(
                    kinds.as_ref(),
                    &launch.repository,
                    revision,
                    &reason,
                ))
            }
        };
        let settings = given.remove(&named.name).unwrap_or_default();
        let resolved = |(kind, declared, from)| Resolved {
            kind,
            declared,
            settings: settings.clone(),
            every_kind: every_kind.clone(),
            from,
        };
        let repository = || {
            let by = format!("{} at {revision}", launch.repository);
            let from = self
                .declaration_from(REPO_SOURCE, &named, &declared)?
                .map(|from| KindFrom {
                    declaration_file: kinds.declaration_path(),
                    revision: Some(revision.clone()),
                    ..from
                });
            self.declared_kind(&named, &declared, &by, Declared::Repository, from)
        };
        let declaration = || -> Result<Option<_>, String> {
            let Some(file) = &launch.declaration else {
                return Ok(None);
            };
            let held = match kinds.read_declaration(file) {
                KindsRead::Read { kinds, .. } => kinds,
                KindsRead::CouldNotRead { reason } => {
                    return Err(format!(
                        "the launch's declaration {file} could not be read: {reason}"
                    ))
                }
            };
            let by = format!("the launch's declaration {file}");
            let from = self
                .declaration_from(LAUNCH_SOURCE, &named, &held)?
                .map(|from| KindFrom {
                    declaration_file: Some(file.clone()),
                    ..from
                });
            self.declared_kind(&named, &held, &by, Declared::Launch, from)
        };
        let found = match source {
            Search::Host(at) => {
                let (kind, from) = self.host_kind(&named, &at, &launch.repository, revision)?;
                (kind, Declared::Host, from)
            }
            Search::Own => self
                .own_kind(&named, &launch.repository, revision)?
                .ok_or_else(|| {
                    format!(
                        "the kind {} is not held: flume holds no {} (22, 154)",
                        named.spelled, named.name
                    )
                })?,
            Search::Repository => repository()?.ok_or_else(|| {
                format!(
                    "the kind {} is not held: {} declares no {} at {revision} (19, 154)",
                    named.spelled, launch.repository, named.name
                )
            })?,
            Search::Launch => match &launch.declaration {
                None => {
                    return Err(format!(
                        "the kind {} names the launch's declaration, and the launch carries none (19, 154)",
                        named.spelled
                    ))
                }
                Some(file) => declaration()?.ok_or_else(|| {
                    format!(
                        "the kind {} is not held: the launch's declaration {file} holds no {} (19, 154)",
                        named.spelled, named.name
                    )
                })?,
            },
            Search::Bare => match declaration()? {
                Some(found) => found,
                None => match repository()? {
                    Some(found) => found,
                    None => self
                        .own_kind(&named, &launch.repository, revision)?
                        .ok_or_else(|| self.resolves_to_none(launch, &named, revision))?,
                },
            },
        };
        Ok(resolved(found))
    }

    /// The kind of `named`'s name that a declaration holds, at the version
    /// named when one is, with where it came from. None when the
    /// declaration holds none of that name
    /// (a-kinds-name-resolves-to-exactly-one-kind-by-its-identity).
    fn declared_kind(
        &self,
        named: &KindNamed,
        kinds: &[Kind],
        by: &str,
        declared: Declared,
        from: Option<KindFrom>,
    ) -> Result<Option<(Kind, Declared, KindFrom)>, String> {
        let (Some(kind), Some(from)) = (kinds.iter().find(|kind| kind.name == named.name), from)
        else {
            return Ok(None);
        };
        let resolves = if named.source.is_none() {
            ", and resolves the name"
        } else {
            ""
        };
        match named.version {
            Some(version) if version != kind.version => Err(format!(
                "the kind {} is not held: {by} declares {} at version {}{resolves} (19, 154)",
                named.spelled, kind.name, kind.version
            )),
            _ => Ok(Some((kind.clone(), declared, from))),
        }
    }

    /// Where a kind of a declaration of `source`'s came from, its identity
    /// spelled by the kinds seam (flume-defines-no-field-of-the-kind-format).
    /// None when the declaration holds no kind of `named`'s name.
    fn declaration_from(
        &self,
        source: &str,
        named: &KindNamed,
        kinds: &[Kind],
    ) -> Result<Option<KindFrom>, String> {
        let Some(kind) = kinds.iter().find(|kind| kind.name == named.name) else {
            return Ok(None);
        };
        let identity = self
            .resolver
            .kinds()
            .identity_of(source, &kind.name, kind.version)
            .map_err(|reason| {
                format!(
                    "the kind {} has no identity flume reads: {reason} (154)",
                    named.spelled
                )
            })?;
        Ok(Some(KindFrom {
            identity,
            source: source.into(),
            source_file: None,
            kind_dir: None,
            declaration_file: None,
            revision: None,
            hash: None,
            lock_file: None,
        }))
    }

    /// flume's own kind of `named`'s name, at the version named, else the
    /// newest that a lock records, else the newest that flume holds. It is
    /// checked against each lock that records it
    /// (a-kinds-content-matches-its-locks-hash-at-each-launch). None when
    /// flume holds none of that name.
    fn own_kind(
        &self,
        named: &KindNamed,
        repository: &str,
        revision: &Revision,
    ) -> Result<Option<(Kind, Declared, KindFrom)>, String> {
        let mut own: Vec<Packaged> = self
            .resolver
            .kinds()
            .flumes_own()
            .into_iter()
            .filter(|own| own.kind.name == named.name)
            .collect();
        own.sort_by_key(|own| own.identity.version);
        let Some(newest) = own.last() else {
            return Ok(None);
        };
        let source = newest.identity.source.clone();
        let locks = self.locks(repository, revision)?;
        let (version, wanted) = locks.version(named, &source, newest.identity.version);
        let versions = format!(
            "version{} {}",
            if own.len() > 1 { "s" } else { "" },
            own.iter()
                .map(|own| own.identity.version.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
        let Some(package) = own.into_iter().find(|own| own.identity.version == version) else {
            return Err(format!(
                "the kind {wanted} is not held: flume holds {} at {versions} (22, 154)",
                named.name
            ));
        };
        let lock_file = locks.check(&package.identity, &package.hash, false)?;
        Ok(Some((
            package.kind,
            Declared::Flume,
            KindFrom {
                identity: package.identity,
                source,
                source_file: None,
                kind_dir: package.dir,
                declaration_file: None,
                revision: None,
                hash: Some(package.hash),
                lock_file,
            },
        )))
    }

    /// The source that the host declares under `source`, with its file and
    /// its packages' directory. The launch is refused, naming the file and
    /// why, when the host declares no source of that name or its file
    /// cannot be read
    /// (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing).
    pub(crate) fn host_source(&self, source: &str, named: &KindNamed) -> Result<SourceAt, String> {
        let sources = self.host.sources();
        match sources.get(source).map(|declared| &declared.read) {
            None => {
                let file = match self.host.sources_dir() {
                    Some(dir) => format!("no file {dir}/{source}.toml"),
                    None => format!("no file {source}.toml among its sources"),
                };
                let declares = if sources.is_empty() {
                    "the host declares no source".to_string()
                } else {
                    format!(
                        "the host declares {}",
                        and_list(sources.keys().cloned().collect())
                    )
                };
                Err(format!(
                    "the kind {} names the source {source}, which the host does not declare: {file}; {declares} (4, 154, 191)",
                    named.spelled
                ))
            }
            Some(HostSourceRead::CouldNotRead { reason }) => Err(format!(
                "the kind {} names the source {source}, whose file {} cannot be read: {reason} (4, 191)",
                named.spelled, sources[source].file
            )),
            Some(HostSourceRead::Read { kinds_dir, .. }) => Ok(SourceAt {
                name: source.into(),
                file: sources[source].file.clone(),
                kinds_dir: kinds_dir.clone(),
            }),
        }
    }

    /// The kind of `named`'s name that the host's source `at` holds as a
    /// package, at the version named, else the newest that a lock records,
    /// else the newest that the source holds. It is refused, naming what the
    /// source holds, when the source holds no such version. It is refused,
    /// naming the package and its fields, when its package cannot be read.
    /// It is refused when no lock records it, or when its content is not
    /// the lock's (nothing-from-outside-runs-unlocked).
    pub(crate) fn host_kind(
        &self,
        named: &KindNamed,
        at: &SourceAt,
        repository: &str,
        revision: &Revision,
    ) -> Result<(Kind, KindFrom), String> {
        let (package, locks) = self.package_of(named, at, || self.locks(repository, revision))?;
        let lock_file = locks.check(&package.identity, &package.hash, true)?;
        Ok((
            package.kind,
            KindFrom {
                identity: package.identity,
                source: at.name.clone(),
                source_file: Some(at.file.clone()),
                kind_dir: package.dir,
                declaration_file: None,
                revision: None,
                hash: Some(package.hash),
                lock_file,
            },
        ))
    }

    /// The package of `named`'s name that the host's source `at` holds, at
    /// the version named or the one that `locks` picks, with the locks it
    /// read (a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself).
    pub(crate) fn package_of(
        &self,
        named: &KindNamed,
        at: &SourceAt,
        locks: impl FnOnce() -> Result<Locks, String>,
    ) -> Result<(Packaged, Locks), String> {
        let kinds = self.resolver.kinds();
        let every = match kinds.read_source(&at.name, &at.kinds_dir) {
            SourceRead::Read { kinds } => kinds,
            SourceRead::CouldNotRead { reason } => {
                return Err(format!(
                "the kind {} names the source {}, whose packages cannot be read: {reason} (4, 159)",
                named.spelled, at.name
            ))
            }
        };
        let holds = |what: &str| {
            let every: Vec<String> = every.iter().map(|kind| kind.spelled.clone()).collect();
            let holds = if every.is_empty() {
                "nothing".to_string()
            } else {
                and_list(every)
            };
            format!(
                "the source {} holds no {what}: it holds {holds} in {} (4, 154, 159)",
                at.name, at.kinds_dir
            )
        };
        let mut held: Vec<&KindIdentity> = every
            .iter()
            .filter(|kind| kind.name == named.name)
            .collect();
        held.sort_by_key(|kind| kind.version);
        let Some(newest) = held.last() else {
            return Err(holds(&named.name));
        };
        let locks = locks()?;
        let (version, wanted) = locks.version(named, &at.name, newest.version);
        if !held.iter().any(|kind| kind.version == version) {
            return Err(holds(&wanted));
        }
        match kinds.read_package(&at.name, &at.kinds_dir, &named.name, version) {
            PackageRead::Read { package } => Ok((*package, locks)),
            PackageRead::CouldNotRead { reason } => Err(format!(
                "the kind {wanted} could not be read: {reason} (4, 157, 158)"
            )),
        }
    }

    /// The two locks that a launch reads when its kind is flume's own or a
    /// host's source's: the repository's at the base's revision, and the
    /// host's as it stands. A lock that cannot be read refuses the launch,
    /// naming the lock and why (nothing-from-outside-runs-unlocked).
    pub(crate) fn locks(&self, repository: &str, revision: &Revision) -> Result<Locks, String> {
        let kinds = self.resolver.kinds();
        let repository_file = kinds
            .lock_path()
            .unwrap_or_else(|| "the repository's lock".into());
        let at = match kinds.read_lock_at(repository, revision) {
            LockRead::None => vec![],
            LockRead::Read { entries } => entries,
            LockRead::CouldNotRead { reason } => {
                return Err(format!(
                    "the repository's lock {repository_file} at {revision} could not be read: {reason} (155)"
                ))
            }
        };
        let host_file = self.host.kinds_lock();
        let host = match &host_file {
            None => vec![],
            Some(file) => entries_of(kinds.read_lock_file(file), file)?,
        };
        Ok(Locks {
            repository: at,
            repository_file,
            revision: revision.clone(),
            host,
            host_file,
        })
    }

    /// Why a name that no declaration holds resolves to nothing: what each
    /// of the three holds, and each identity of that name that the host's
    /// sources hold, which a launch names by its source
    /// (a-kinds-name-resolves-to-exactly-one-kind-by-its-identity).
    fn resolves_to_none(&self, launch: &Launch, named: &KindNamed, revision: &Revision) -> String {
        let carried = match &launch.declaration {
            Some(file) => format!("the launch's declaration {file} holds none"),
            None => "the launch carries none".into(),
        };
        let kinds = self.resolver.kinds();
        let mut hosted = vec![];
        for (source, declared) in self.host.sources() {
            if let HostSourceRead::Read { kinds_dir, .. } = declared.read {
                if let SourceRead::Read { kinds } = kinds.read_source(&source, &kinds_dir) {
                    hosted.extend(
                        kinds
                            .into_iter()
                            .filter(|kind| kind.name == named.name)
                            .map(|kind| kind.spelled),
                    );
                }
            }
        }
        let hosted = if hosted.is_empty() {
            String::new()
        } else {
            format!(
                "; the host's sources hold {}, which a launch names by its source",
                and_list(hosted)
            )
        };
        format!(
            "the kind {} resolves to no declaration: {carried}, {} declares no {} at {revision}, flume holds none{hosted} (19, 154)",
            launch.kind, launch.repository, named.name
        )
    }

    /// The base's revision and where it was read, as `resolving` says: held,
    /// as an offer's decision reads it with no call to a remote; else now,
    /// as a launch, and a launch from a won take, reads it through the
    /// host's fetcher for a launch
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    pub(crate) fn base_read(
        &self,
        repository: &str,
        base: &str,
        queue: Option<&dyn MergeQueue>,
        resolving: Resolving,
    ) -> Result<(Revision, BaseFrom), Unmade> {
        match resolving {
            Resolving::Offered(_) => Ok(self.base_held(repository, base, queue)?),
            Resolving::Asked | Resolving::Taken(_) => {
                self.base_now(repository, base, queue, HeadFor::Launch)
            }
        }
    }

    /// The base's revision and where it was read as the host's copy holds
    /// it, with no call to a remote and no git process, as an offer's
    /// decision reads it: where the merge queue lands it, its `base_held`;
    /// else `origin/<base>` as the copy holds it; else the host's own
    /// branch, when the repository has no `origin` or the copy holds no
    /// `origin/<base>` (flumes-reads-start-no-git-process,
    /// a-host-fetches-only-for-an-act-even-under-load). A launch from a won
    /// take reads its base now, so a decision the copy got wrong is a take
    /// its launch refuses or a decline the next run of the lead decides
    /// again.
    pub(crate) fn base_held(
        &self,
        repository: &str,
        base: &str,
        queue: Option<&dyn MergeQueue>,
    ) -> Result<(Revision, BaseFrom), String> {
        let unread =
            |reason: String| format!("the base {base}'s revision could not be read: {reason}");
        if let Some(queue) = queue {
            match queue.base_held(repository, base) {
                BaseRevision::At { revision } => return Ok((revision, BaseFrom::MergeQueue)),
                BaseRevision::Refused { reason } => return Err(unread(reason)),
                BaseRevision::Unlanded => {}
            }
        }
        let from = match self.history.origin_held(repository, base) {
            OriginBranch::At { revision } => return Ok((revision, BaseFrom::Origin)),
            OriginBranch::Refused { reason } => return Err(unread(reason)),
            OriginBranch::NoOrigin => BaseFrom::NoOrigin,
            OriginBranch::Lacks => BaseFrom::OriginLacks,
        };
        self.history
            .head(repository, base)
            .map(|revision| (revision, from))
            .ok_or_else(|| format!("{repository} has no base {base}"))
    }

    /// The base's current revision and where it was read, for `act`, a
    /// launch or a move of a standing role's checkout
    /// (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin,
    /// flume-reads-whether-a-host-runs-sluice-from-one-fact).
    /// Where the merge queue's profile says the base lives on a remote, it
    /// is the host's fetcher's head of it there; in the host's own branch,
    /// that branch. Else it is the fetcher's head of `origin/<base>`, so no
    /// copy that the host holds is read while origin holds the base. Else
    /// it is the host's own branch, when the repository has no `origin` or
    /// `origin` holds no such branch. A head the fetcher refuses refuses
    /// the act, which [passes](Lacking::passes), and an engine built with no
    /// fetcher refuses every one.
    pub(crate) fn base_now(
        &self,
        repository: &str,
        base: &str,
        queue: Option<&dyn MergeQueue>,
        act: HeadFor,
    ) -> Result<(Revision, BaseFrom), Unmade> {
        let unread = |of: Unmade| Unmade {
            words: format!(
                "the base {base}'s current revision could not be read: {}",
                of.words
            ),
            ..of
        };
        let fetcher = self.fetcher().map_err(|reason| unread(reason.into()))?;
        if let Some(read) = self.where_lives(repository, base, queue, act, fetcher) {
            return read.map_err(unread);
        }
        let from = match fetcher.head(repository, ORIGIN, base, act) {
            RemoteHead::At { revision } => return Ok((revision, BaseFrom::Origin)),
            RemoteHead::Refused { reason } => {
                return Err(unread(Unmade::head_refused(base, ORIGIN, &reason)))
            }
            RemoteHead::NoRemote => BaseFrom::NoOrigin,
            RemoteHead::Lacks => BaseFrom::OriginLacks,
        };
        self.history
            .head(repository, base)
            .map(|revision| (revision, from))
            .ok_or_else(|| format!("{repository} has no base {base}").into())
    }

    /// The base's current revision where the merge queue says it lives,
    /// for `act`: on a remote, the fetcher's head of it there, refused
    /// where the remote lacks it, the repository lacks the remote or the
    /// fetcher refuses; in the host's own branch, that branch with no ask;
    /// refused where the merge queue cannot say. None where no merge queue
    /// is bound or it lands no such base, which the caller then reads as
    /// its act does (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    pub(crate) fn where_lives(
        &self,
        repository: &str,
        base: &str,
        queue: Option<&dyn MergeQueue>,
        act: HeadFor,
        fetcher: &dyn Fetcher,
    ) -> Option<Result<(Revision, BaseFrom), Unmade>> {
        let read = match queue?.base_lives(repository, base) {
            BaseLives::Remote { remote } => match fetcher.head(repository, &remote, base, act) {
                RemoteHead::At { revision } => Ok((revision, BaseFrom::MergeQueue)),
                RemoteHead::Lacks => Err(format!(
                    "the merge queue lands {base} on {remote}, which holds no branch {base}"
                )
                .into()),
                RemoteHead::NoRemote => Err(format!(
                    "the merge queue lands {base} on {remote}, and {repository} has no remote {remote}"
                )
                .into()),
                RemoteHead::Refused { reason } => {
                    Err(Unmade::head_refused(base, &remote, &reason))
                }
            },
            BaseLives::Local => self
                .history
                .head(repository, base)
                .map(|revision| (revision, BaseFrom::MergeQueue))
                .ok_or_else(|| format!("{repository} has no base {base}").into()),
            BaseLives::Refused { reason } => Err(reason.into()),
            BaseLives::Unlanded => return None,
        };
        Some(read)
    }

    /// Refuses a kind that asks for more than flume runs
    /// (flume-refuses-a-launch-that-asks-for-more-than-it-runs). A kind with
    /// no stages runs only when it lands, as a base place's kind does
    /// (a-base-place-is-a-branch-the-merge-queue-lands-on-and-nothing-more),
    /// or when it is a statechart kind, whose stages are its statechart's.
    /// A stage that delivers a report outside the place's own folder
    /// refuses it, naming the kind and the stage, a base place's fix kind
    /// among them (a-steps-report-is-written-where-no-gate-reads). So does
    /// a stage whose standing instructions ask for a part of a prompt, since
    /// flume fills none in them and each place's would differ
    /// (a-sessions-context-comes-in-layers-from-the-drive-to-the-piece-of-work).
    fn runs(kind: &Kind, identity: &KindIdentity) -> Result<(), String> {
        let named = format!("the kind {identity}");
        if kind.stages.is_empty() && !kind.lands && !kind.is_statechart() {
            return Err(format!("{named} has no stage"));
        }
        for stage in &kind.stages {
            if stage.agents.len() != 1 {
                return Err(format!(
                    "{named} asks for more than flume runs: its stage {} names {} agents, and flume runs one",
                    stage.name,
                    stage.agents.len()
                ));
            }
            let due = usize::from(!stage.talk());
            if stage.deliverables.len() != due {
                return Err(format!(
                    "{named} asks for more than flume runs: its stage {} names {} deliverables",
                    stage.name,
                    stage.deliverables.len()
                ));
            }
            if let Some(Deliverable::Unreadable { spelled }) = stage.deliverables.first() {
                return Err(format!(
                    "{named} names a deliverable flume cannot read: {spelled}, of its stage {}",
                    stage.name
                ));
            }
            reports_lie_in_the_own_folder(&stage.deliverables)
                .map_err(|why| format!("{named}'s stage {} {why}", stage.name))?;
        }
        let simple = kind
            .stages
            .iter()
            .map(|stage| (&stage.name, &stage.standing));
        let charted = kind
            .statechart
            .iter()
            .flat_map(|statechart| &statechart.stages)
            .map(|(path, stage)| (path, &stage.standing));
        for (stage, standing) in simple.chain(charted) {
            if let Some(part) = standing.as_deref().and_then(crate::prompt::part_asked) {
                return Err(format!(
                    "{named}'s stage {stage} asks for the part {} in its standing instructions, and flume fills none there: a stage's prompt asks for it",
                    part.name()
                ));
            }
        }
        Ok(())
    }

    /// The kind that a base place's fixes run as, when its kind names one.
    /// The name resolves as a launch's kind name resolves: over the
    /// launch's declaration, the repository's at the base's revision that
    /// the launch read, and flume's own. A source named counts only when a
    /// lock records it. It comes with where it came from. It is refused,
    /// naming the kind of its fixes and why, when it resolves to no kind, to
    /// one that does not land, to one with no stages, to one that flume does
    /// not run, or to one that reads a change while the repository binds no
    /// change profile. So the launch is refused before the merge queue opens
    /// anything
    /// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time,
    /// flume-refuses-a-launch-that-asks-for-more-than-it-runs).
    fn fix_kind_of(
        &self,
        launch: &Launch,
        kind: &Kind,
        identity: &KindIdentity,
        revision: &Revision,
        binds_change: bool,
    ) -> Result<Option<FixKind>, String> {
        let Some(fix) = &kind.fix else {
            return Ok(None);
        };
        let refused = |why: String| {
            format!(
                "the kind {identity} names {fix} the kind of its fixes, which flume could not launch on its branch: {why} (4, 23, 203)"
            )
        };
        let named = Launch {
            kind: fix.clone(),
            ..launch.clone()
        };
        let Resolved {
            kind: fixes, from, ..
        } = self
            .resolve_kind(&named, revision)
            .map_err(|lacking| refused(lacking.words))?;
        let at = &from.identity;
        if !fixes.lands {
            return Err(refused(format!(
                "the kind {at} does not land, so a fix of it would land nothing on the branch"
            )));
        }
        if fixes.stages.is_empty() {
            return Err(refused(format!(
                "the kind {at} has no stages, and a kind with no stages runs no fix"
            )));
        }
        Self::runs(&fixes, at).map_err(refused)?;
        doors::kind(&fixes).map_err(refused)?;
        if reads_change(&fixes) && !binds_change {
            return Err(refused(format!(
                "the kind {at} reads a change, and {} binds no change profile",
                launch.repository
            )));
        }
        Ok(Some(FixKind {
            identity: at.clone(),
            from,
        }))
    }

    /// Makes the launch's place. When `role` names the address it serves,
    /// the place is a role's run: the address names its agents' session, and
    /// it has no recipient of its own
    /// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
    /// When `checkouts` names its checkouts as its wake read them, the place
    /// is a standing role's. The first checkout is the launch's repository
    /// at its base's revision. Its kind is checked as a standing role's, and
    /// its place is made of those checkouts with no branch. When `fix_of`
    /// names a base place, the place is that base place's fix, which holds
    /// it. Its recipients are the base place's, as the launch carries them
    /// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
    /// When `notes_of` names the notes the person sent on what an earlier
    /// place proposed, the place is launched for them and keeps them, its
    /// recipients the earlier place's, as the launch carries them. Once the
    /// place is made, the origin it names is kept in its drive's notes
    /// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
    pub(crate) fn make_place(
        &self,
        launch: &Launch,
        role: Option<&str>,
        fix_of: Option<&FixOf>,
        notes_of: Option<&NotesOf>,
        checkouts: Option<&[CheckoutHeld]>,
    ) -> Result<HeldState, Unmade> {
        let held = self.make_place_whole(launch, role, fix_of, notes_of, checkouts)?;
        self.keep_origin(&held);
        Ok(held)
    }

    /// Makes the launch's place, as [`Engine::make_place`] says, its
    /// origin not yet kept.
    fn make_place_whole(
        &self,
        launch: &Launch,
        role: Option<&str>,
        fix_of: Option<&FixOf>,
        notes_of: Option<&NotesOf>,
        checkouts: Option<&[CheckoutHeld]>,
    ) -> Result<HeldState, Unmade> {
        let resolution =
            self.resolve_launch(launch, role, fix_of, notes_of, checkouts, Resolving::Asked)?;
        Ok(self.make_resolved(launch, resolution, None)?)
    }

    /// The repository's default branch for a launch: the one the host's
    /// copy names; else, where the copy names none, recorded from `origin`
    /// by one ask of the host's fetcher, so every later read finds it with
    /// no call, then read as an offer's decision reads it,
    /// [`Engine::decided_branch`]: the default branch the record set, else
    /// the branch the copy names. Refused only for the fetcher's words or a
    /// copy that names no branch at all, never for the copy naming no
    /// default branch alone. Only a launch, a person's, a role's, a
    /// standing role's checkouts or the one from a won take, reads it so;
    /// an offer's decision takes [`Engine::decided_branch`], and every
    /// other read [`History::default_branch`] alone
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact,
    /// a-host-fetches-only-for-an-act-even-under-load,
    /// flumes-reads-start-no-git-process).
    ///
    /// A record that the fetcher refuses says nothing of the repository, so
    /// it [passes](Lacking::passes), as the refusal of a base's head does.
    pub(crate) fn launch_default_branch(&self, repository: &str) -> Result<String, Unmade> {
        if let Ok(branch) = self.history.default_branch(repository) {
            return Ok(branch);
        }
        self.fetcher()?
            .record_default_branch(repository)
            .map_err(|words| Unmade {
                words,
                passes: true,
            })?;
        Ok(self.decided_branch(repository)?)
    }

    /// The branch an offer's decision reads the repository at, with no
    /// call to a remote and no git process: the default branch the host's
    /// copy names, else a branch the copy names, as
    /// [`History::named_branch`] gives it, so a copy that names no default
    /// branch is never a lack by itself; refused with the copy's words
    /// where it names no branch at all (flumes-reads-start-no-git-process).
    pub(crate) fn decided_branch(&self, repository: &str) -> Result<String, String> {
        self.history.default_branch(repository).or_else(|reason| {
            self.history
                .named_branch(repository)
                .ok_or_else(|| format!("{reason}, and it holds no branch"))
        })
    }

    /// The launch's own resolution, as a launch makes it before it writes
    /// anything: every refusal a launch makes before its place's first
    /// held state, with the first thing the host lacks that it names, and
    /// otherwise the place's first held state and what its making reads.
    /// It writes nothing. A launch from an offer, taken or decided, names
    /// no recipient and is not refused for naming none
    /// (a-place-launched-from-an-offer-names-no-recipient); an offer's
    /// decision reads its base as the host's copy holds it
    /// (a-host-fetches-only-for-an-act-even-under-load,
    /// flumes-reads-start-no-git-process). The order of the refusals runs
    /// from what lasts to what passes: the repository, the kind, then the
    /// stream (a-launch-is-offered-only-to-hosts-that-can-take-it).
    pub(crate) fn resolve_launch(
        &self,
        launch: &Launch,
        role: Option<&str>,
        fix_of: Option<&FixOf>,
        notes_of: Option<&NotesOf>,
        checkouts: Option<&[CheckoutHeld]>,
        resolving: Resolving,
    ) -> Result<Resolution, Lacking> {
        let repository = &launch.repository;
        limits::Name::asked("the launch's name", &launch.name)
            .map_err(|words| Cause::Name.of(words))?;
        if let Some(words) = launch.title.as_deref().and_then(refused_title) {
            return Err(Lack::Kind.of(words));
        }
        if let Some(words) = launch.elaboration.as_deref().and_then(refused_elaboration) {
            return Err(Lack::Kind.of(words));
        }
        if let Some(words) = refused_rules(&launch.rules) {
            return Err(Lack::Kind.of(words));
        }
        limits::Branch::asked("the launch's base", &launch.base)
            .map_err(|words| Cause::Base.of(words))?;
        self.takes_named(&launch.kind)?;
        let kinds = self.resolver.kinds();
        let read = match resolving {
            // A decision records nothing: it reads the binding at the
            // default branch the copy names, else at a branch the copy
            // names (flumes-reads-start-no-git-process).
            Resolving::Offered(_) => match self.history.default_branch(repository) {
                Ok(_) => kinds.read_binding(repository),
                Err(_) => match self.decided_branch(repository) {
                    Ok(branch) => kinds.read_binding_on(repository, &branch),
                    Err(reason) => BindingRead::CouldNotRead { reason },
                },
            },
            // The default branch the copy lacks is recorded before the
            // binding is read at it, so a launch never fails only because
            // the copy names none (a-host-fetches-only-for-an-act-even-under-load).
            Resolving::Asked | Resolving::Taken(_) => {
                self.launch_default_branch(repository)
                    .map_err(|unmade| Lacking {
                        passes: unmade.passes,
                        ..Cause::Base.of(format!(
                            "{repository} names no default branch, and a launch could not record it: {}",
                            unmade.words
                        ))
                    })?;
                kinds.read_binding(repository)
            }
        };
        let binding = match read {
            BindingRead::Read { binding } => binding,
            BindingRead::CouldNotRead { reason } => {
                return Err(Cause::Settings.of(format!(
                    "the binding of {repository} could not be read: {reason}"
                )))
            }
        };
        let Bound {
            place: place_seam,
            change,
            merge_queue,
            claims,
        } = self
            .bind(repository, &binding)
            .map_err(|reason| Cause::Settings.of(format!("{repository}'s binding: {reason}")))?;
        self.on_a_places_branch(repository, &launch.base)
            .map_err(|words| Cause::Base.of(words))?;
        // A standing role's base was read for its first checkout at its
        // wake, and is not read again.
        let (base_revision, base_from) = match checkouts.and_then(<[CheckoutHeld]>::first) {
            Some(first) => (
                first.revision.clone(),
                first.base_from.unwrap_or(BaseFrom::NoOrigin),
            ),
            None => self
                .base_read(repository, &launch.base, merge_queue.as_deref(), resolving)
                .map_err(|unmade| Lacking {
                    passes: unmade.passes,
                    ..Cause::Base.of(unmade.words)
                })?,
        };
        let kind_lacks = |words: String| Lack::Kind.of(words);
        let unfit = |words: String| Cause::Unfit.of(words);
        let Resolved {
            kind,
            declared,
            settings: repository_settings,
            every_kind: repository_agents,
            from,
        } = self.resolve_kind(launch, &base_revision)?;
        // The sources that a stage lists are read, and no command of theirs
        // is run, so no launch waits on one
        // (a-launch-answers-without-waiting-on-an-agent).
        let sources = match lists_context(&kind) {
            true => self.sources_of(repository).map_err(|reason| {
                Cause::Sources.of(format!(
                    "the sources of context of {repository} could not be read: {reason}"
                ))
            })?,
            false => BTreeMap::new(),
        };
        // The goals are the launch's, else those of the file that the
        // repository's default branch names, read once, here
        // (the-goals-and-briefs-are-the-callers-or-the-repositorys-and-never-a-kinds).
        let goals = given_text(&launch.goals, TextFrom::Launch).or_else(|| {
            // A host's file of the name is asked at each start, as each other
            // source is: the goals kept with the place are its repository's.
            let text = match sources.get(GOALS) {
                Some((Layer::Repository, source)) => match &source.gives {
                    ContextGives::File { text, .. } => Some(text.clone()),
                    ContextGives::Command { .. } => None,
                },
                _ => None,
            };
            given_text(&text, TextFrom::Repository)
        });
        // A fix keeps its base place's words of the intent as that place
        // does, their source and version with them.
        let intent_brief = fix_of
            .and_then(|fix| self.store.read(&fix.place))
            .and_then(|read| read.state.place.intent_brief.clone())
            .or_else(|| given_text(&launch.intent_brief, TextFrom::Launch));
        if intent_brief.is_some() && launch.intent.is_none() {
            return Err(Cause::Input.of(format!(
                "the launch of {} gives the words of an intent and names no intent: name it too",
                launch.name
            )));
        }
        limits::PlaceName::asked("the launch's name", &kind.name, &launch.name)
            .map_err(|words| Cause::Name.of(words))?;
        Self::runs(&kind, &from.identity).map_err(unfit)?;
        context_runs(&kind, &from.identity.to_string(), &sources).map_err(unfit)?;
        // Here and not where a file of kinds is read: an unfit one stops its
        // own launches alone.
        doors::kind(&kind).map_err(unfit)?;
        let chart = self.chart_runs(&kind, &from.identity).map_err(unfit)?;
        if let Some(address) = role {
            if let Some(reason) =
                crate::standing_role::refused(address, &kind, &from.identity, checkouts.is_some())
            {
                return Err(unfit(reason));
            }
        }
        let fixes_as = if crate::base::base_place(&kind) {
            self.fix_kind_of(
                launch,
                &kind,
                &from.identity,
                &base_revision,
                change.is_some(),
            )
            .map_err(unfit)?
        } else {
            None
        };
        no_stage_lacking(&kind, &launch.settings, &repository_settings).map_err(unfit)?;
        // Every layer's own settings that the launch read are checked
        // before anything is made or held, and kept as checked. The host's
        // are checked as each stage's agent is resolved below
        // (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
        let settings = launch
            .settings
            .iter()
            .map(|(stage, own)| {
                self.own_checked(own, &Table::stage(Layer::Launch, stage))
                    .map(|own| (stage.clone(), own))
            })
            .collect::<Result<BTreeMap<_, _>, _>>()
            .map_err(unfit)?;
        let every_stage = self
            .own_checked(&launch.every_stage, &Table::every_stage(Layer::Launch))
            .map_err(unfit)?;
        let repository_settings = self
            .own_checked_kind(&repository_settings, Layer::Repository)
            .map_err(unfit)?;
        let repository_agents = self
            .own_checked(
                &repository_agents,
                &Table::new(Layer::Repository, "for every kind"),
            )
            .map_err(unfit)?;
        let kind = self.own_checked_declaration(&kind).map_err(unfit)?;
        let named = format!("the kind {}", from.identity);
        if kind.lands && merge_queue.is_none() {
            return Err(Cause::Unbound.of(format!(
                "{named} lands, and {repository} binds no merge queue for it to land through"
            )));
        }
        let reads = reads_change(&kind);
        if reads && change.is_none() {
            return Err(Cause::Unbound.of(format!(
                "{named} reads a change, and {repository} binds no change profile"
            )));
        }
        let drive = self.drive_named(launch);
        can_propose(
            &kind,
            &named,
            repository,
            &binding,
            claims.as_deref(),
            &drive,
        )
        .map_err(unfit)?;
        // The one id that the place's claims carry. A place that neither an
        // elaboration nor an earlier place names one for has its own id in
        // flume's store, which its write gives it
        // (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
        let claims_origin = binding.claims.as_ref().and_then(|_| {
            let earlier = || notes_of.map(|of| of.origin.clone());
            launch.elaboration.clone().or_else(earlier)
        });
        // A launch for notes brings what was said before in its brief, and a
        // decision reads no claim store. What a later look can read refuses
        // nothing for good.
        let brief = match &launch.elaboration {
            Some(elaboration) if notes_of.is_none() && !resolving.decides() => self
                .brief_going_on(launch, elaboration, repository, &drive, claims.as_deref())
                .map_err(|words| Lacking {
                    passes: true,
                    ..kind_lacks(words)
                })?,
            _ => launch.brief.clone(),
        };
        let prompts = kind
            .stages
            .iter()
            .map(|stage| (stage.name.as_str(), stage.prompt.as_str()))
            .chain(kind.statechart.iter().flat_map(|statechart| {
                statechart.stages.iter().filter_map(|(path, stage)| {
                    stage
                        .prompt
                        .as_deref()
                        .map(|prompt| (path.as_str(), prompt))
                })
            }));
        for (stage, prompt) in prompts {
            if launch.brief.is_none() && crate::prompt::asks(prompt, PromptPart::Brief) {
                return Err(Cause::Input.of(format!(
                    "the stage {stage} asks for the brief, and the launch gives none"
                )));
            }
        }
        // A command that asks for the launch's parameters is never run
        // with a blank in their place
        // (a-prompt-is-filled-whole-and-never-sent-with-a-blank).
        if let (Some(charts), Some(statechart), None) = (&chart, &kind.statechart, &launch.params) {
            let asks = command_paths(&charts.chart).into_iter().find(|path| {
                statechart
                    .stages
                    .get(path)
                    .and_then(|stage| stage.command.as_ref())
                    .is_some_and(|command| command.words().any(|word| word.contains(PARAMS_PART)))
            });
            if let Some(path) = asks {
                return Err(Cause::Input.of(format!(
                    "the kind {} is here, and the launch brought no parameters: its command stage {path} asks for them, {PARAMS_PART} (223)",
                    from.identity
                )));
            }
        }
        let chart = match &chart {
            Some(charts) => {
                let unstarted = |refusal: weir_engine::Refusal| {
                    format!(
                        "the kind {} could not be started at {}: {} (176)",
                        from.identity, refusal.path, refusal.reason
                    )
                };
                let state =
                    weir_engine::start(&charts.chart, &charts.templates, time_at(self.host.now()))
                        .map_err(|refusal| unfit(unstarted(refusal)))?;
                let decisions = weir_engine::decisions(&charts.chart, &charts.templates, &state)
                    .map_err(|refusal| unfit(unstarted(refusal)))?;
                Some(ChartHeld {
                    again: None,
                    state: ObjectHeld::of(&state),
                    template: atoms::TEMPLATES.to_string(),
                    answers: vec![],
                    stages: BTreeMap::new(),
                    words: None,
                    over: false,
                    decisions: DecisionHeld::of(&decisions),
                    last: kind.statechart.as_ref().map_or_else(Vec::new, |of| {
                        crate::chart::last_at_work(of, charts, &state)
                    }),
                })
            }
            None => None,
        };
        // A standing role's place has no branch.
        let branch = match checkouts {
            Some(_) => String::new(),
            None => format!("{}/{}", kind.branch_prefix, launch.name),
        };
        if checkouts.is_none() && !self.history.valid_branch(&branch) {
            return Err(Cause::Name.of(format!(
                "the name {} gives no valid branch: {branch}",
                launch.name
            )));
        }
        let location = place_seam
            .location(repository, &format!("{}--{}", kind.name, launch.name))
            .map_err(|reason| {
                Cause::Folder.of(format!("the place's location could not be found: {reason}"))
            })?;
        let id = PlaceId::new(location.clone());
        // A branch that stands is taken up only where the launch names its
        // head, whoever made it; that is decided before anything is made
        // (one-live-place-for-each-repository-kind-and-name).
        let again = resolving.again();
        let queue = merge_queue.as_deref();
        // Whose branch stands is asked of an offer alone, since any other
        // launch names the head that it takes up.
        let held = match (resolving, checkouts) {
            (Resolving::Asked, _) | (_, Some(_)) => None,
            _ if again.here => self
                .history
                .branch_held(repository, &branch)
                .map_err(|why| branch_unread(&branch, &why))?,
            _ => self.history.head(repository, &branch),
        };
        let whose = match &held {
            Some(_) => self
                .whose_branch(launch, &location, &branch)
                .map_err(|why| branch_unread(&branch, &why))?,
            None => Whose::Unknown,
        };
        let aside = match (&whose, &held) {
            (Whose::Planned(lease), Some(head)) if !crate::base::base_place(&kind) => {
                self.aside(repository, &branch, head, lease)?
            }
            _ => None,
        };
        let earlier = queue.filter(|_| {
            let other = matches!(whose, Whose::Planned(_) | Whose::Foreign);
            crate::base::base_place(&kind) && again.began() && !other
        });
        let stands = |head| (Some(TakeUp { head, record: None }), false);
        let (take_up, branch_gone) = match (checkouts, &launch.take_up) {
            (None, None) if earlier.is_some() => {
                let queue = earlier.expect("a merge queue");
                match self.granted_branch(launch, &branch, queue, resolving)? {
                    GrantedBranch::At(head) => stands(head),
                    GrantedBranch::Gone => (None, true),
                    GrantedBranch::Unread => (None, false),
                }
            }
            (Some(_), Some(head)) => {
                return Err(Lack::Repository.of(format!(
                    "a standing role's place has no branch to take up at {head}"
                )))
            }
            (Some(_), None) => (None, false),
            (None, _) if aside.is_some() => (None, false),
            (None, named) => {
                // A launch granted again, and a later try of its work, goes
                // on from the branch that this computer kept of it, at its
                // head now (a-launch-granted-again-starts-from-its-base).
                let kept = match named {
                    None if matches!(whose, Whose::Own) => held,
                    named => named.clone(),
                };
                self.standing_branch(repository, &kind, &launch.name, &branch, &id, kept.as_ref())
                    .map(|take_up| (take_up, false))
                    .map_err(|lacking| {
                        // The make that was cut off left the branch too.
                        let left = place_seam.cut_off(&PlaceRef {
                            repository: repository.clone(),
                            location: location.clone(),
                            branch: branch.clone(),
                            base: launch.base.clone(),
                            drive: LOCAL_DRIVE.into(),
                        });
                        let words = match left {
                            Some(left) => format!("{}; at {location}, {left}", lacking.words),
                            None => lacking.words,
                        };
                        Lacking { words, ..lacking }
                    })?
            }
        };
        // The launch's parameters are kept whole in the place's own folder,
        // and the place records the file's path alone
        // (a-launch-carries-parameters-that-flume-never-reads).
        let params = launch
            .params
            .as_ref()
            .map(|_| format!("{}/{PARAMS_FILE}", self.store.folder(&id)));
        if reads {
            let change = change.as_ref().expect("bound");
            match change.read_change(repository, &base_revision, &launch.name) {
                ChangeRead::Read { facts } if facts.exists || facts.archived => {
                    return Err(Cause::Change.of(format!(
                        "the base {} already holds a change named {}",
                        launch.base, launch.name
                    )))
                }
                ChangeRead::Read { .. } => {}
                ChangeRead::CouldNotRead { reason } => {
                    return Err(Cause::ChangeUnread.of(format!(
                        "the change {} could not be read: {reason}",
                        launch.name
                    )))
                }
            }
            if let Some(other) = self.store.read_every().into_iter().find(|other| {
                let tidied = matches!(other.state.phase, Phase::Tidied { .. });
                let other = &other.state.place;
                !tidied
                    && other.repository == *repository
                    && other.name == launch.name
                    && reads_change(&other.kind)
            }) {
                return Err(Cause::ChangeLive.of(format!(
                    "the live place {} has the change name {}",
                    other.state.place.id, launch.name
                )));
            }
        }
        let intent = self.intent_of(launch);
        let named_as = self.repository_name(repository);
        let stream_lacks = |words: String| Lack::Stream.of(words);
        let stream = self
            .stream_of(launch, &named_as, &kind.name, &drive)
            .map_err(stream_lacks)?;
        // A stream whose multiplexer names a terminal profile that the
        // resolver does not carry runs no agent. So the launch is refused
        // before anything is made
        // (flume-refuses-a-launch-that-asks-for-more-than-it-runs).
        let stream_unfit = |words: String| Cause::StreamUnfit.of(words);
        self.stream_terminal(&stream.name).map_err(stream_unfit)?;
        // One that is named by what no event could hold is refused here too,
        // and every other stream goes on.
        if let Some(declared) = self.host_streams().get(&stream.name) {
            if let Some(unfit) = self.stream_unfit(&stream.name, declared) {
                return Err(stream_unfit(unfit));
            }
        }
        // The place's own submission is the one that is none of an earlier
        // place's of its name. Where that one cannot be read, its landing
        // would be taken for the new place's, whose work would never land.
        let before = match (&merge_queue, kind.lands) {
            (Some(queue), true) => match crate::submit::on_base(
                &launch.base,
                queue.read_submission(repository, &branch),
            ) {
                SubmissionRead::Found { submission } => Some(submission.id),
                SubmissionRead::None => None,
                SubmissionRead::CouldNotRead { reason } => {
                    let words = format!(
                        "the last submission of {branch} could not be read, and its end would be taken for the new place's: {reason}"
                    );
                    return Err(Lacking {
                        passes: true,
                        ..Cause::Submission.of(words)
                    });
                }
            },
            _ => None,
        };
        let (recipients, recipients_from) = match (fix_of, notes_of) {
            (Some(_), _) => (launch.recipients.clone(), Some(RecipientsFrom::BasePlace)),
            (None, Some(_)) => (
                launch.recipients.clone(),
                (!launch.recipients.is_empty()).then_some(RecipientsFrom::Launch),
            ),
            // The drive's members answer an offered place's questions by
            // moves in its store, and its end reaches planning as its
            // `PlaceEnded` (a-place-launched-from-an-offer-names-no-recipient).
            (None, None) if !matches!(resolving, Resolving::Asked) => (vec![], None),
            (None, None) => self
                .recipients_of(launch, role, &stream.name)
                .map_err(kind_lacks)?,
        };
        // The words of an intent that the launch gives by its name alone are
        // the claims store's, read once as the place is made and never for
        // an offer's decision, which is a read that asks no one
        // (an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again,
        // a-launch-is-offered-only-to-hosts-that-can-take-it).
        let intent_brief = match &launch.intent {
            Some(name) if intent_brief.is_none() && !resolving.decides() => {
                self.words_of_intent(name, claims.as_deref(), &drive, &launch.name)
            }
            _ => intent_brief,
        };
        let held = HeldState {
            place: PlaceRecord {
                id: id.clone(),
                repository: repository.clone(),
                address: named_as.address.and_then(crate::address::recorded),
                kind: kind.clone(),
                declared,
                kind_from: Some(from),
                name: launch.name.clone(),
                branch: branch.clone(),
                base: launch.base.clone(),
                base_revision: base_revision.clone(),
                base_from: Some(base_from),
                location: location.clone(),
                binding,
                brief,
                mark: launch.mark.clone(),
                settings,
                every_stage,
                repository_settings,
                repository_agents,
                recipients,
                recipients_from,
                stream,
                intent,
                fix_of: fix_of.cloned(),
                notes_of: notes_of.cloned(),
                fixes_as,
                token: Some(crate::deliveries::token(&self.host.secret())),
                checkouts: checkouts.map(<[CheckoutHeld]>::to_vec).unwrap_or_default(),
                drive,
                params: params.clone(),
                claims_origin,
                launch_id: launch.id.clone(),
                elaboration: launch.elaboration.clone(),
                take_up: take_up.as_ref().map(|of| of.head.clone()),
                title: launch.title.clone(),
                goals,
                intent_brief,
                rules: launch.rules.clone(),
            },
            phase: Phase::Making {
                by: self.host.command(),
            },
            readiness: Readiness::default(),
            stages: kind
                .stages
                .iter()
                .map(|stage| StageHeld {
                    name: stage.name.clone(),
                    state: StageState::NotReached,
                    starts: 0,
                    refused_part: None,
                    refused_setting: None,
                    end: None,
                    start: None,
                    since: None,
                    room: None,
                    wait_recorded: None,
                    made_from: None,
                    counts: None,
                    session: None,
                    round: None,
                    sent_back: None,
                    untaken: None,
                })
                .collect(),
            current: None,
            submission: SubmissionHeld {
                before,
                ..SubmissionHeld::default()
            },
            failures: vec![],
            priority: launch.priority,
            priority_from: PriorityHeld {
                from: launch.priority_from,
                control: None,
            },
            shown: None,
            ends: vec![],
            role: role.map(str::to_string),
            unwoken: Default::default(),
            moves: vec![],
            unsettled: vec![],
            uncarried: vec![],
            amendments: vec![],
            terminals: vec![],
            waiting: None,
            stall_after: launch.stall_after.unwrap_or(STALL_AFTER),
            fixes: vec![],
            contested: None,
            forecast: None,
            trace: None,
            waits: vec![],
            chart,
            done_moves: vec![],
            answered_controls: BTreeMap::new(),
            // A base place follows every take of its branch from its
            // launch
            // (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
            take: TakeHeld {
                follows: crate::base::base_place(&kind),
                ..TakeHeld::default()
            },
            start_holds: vec![],
            closed: None,
            asks: vec![],
        };
        // Each stage's agent resolved, and the stream's terminal asked
        // whether it starts the agent's program's kind, under no account's
        // environment, before anything is made
        // (flume-refuses-a-launch-that-asks-for-more-than-it-runs). A stream
        // whose multiplexer no profile carries is refused at its first
        // start, as before.
        let terminal = self
            .stream_terminal(&held.place.stream.name)
            .ok()
            .map(|(terminal, _)| terminal);
        // A stage whose layers name no program, on a pool its stream or the
        // host declares, is read for each program of that pool's accounts
        // and refused where none can run it; its terminal is asked at its
        // start, under its account's environment.
        let declared = self
            .host
            .pool_for(&held.place.stream.name)
            .and_then(|named| self.host.pool(&named.name).map(|pool| (named.name, pool)));
        let programs = kind
            .stages
            .iter()
            .map(|stage| {
                let resolved = self.resolve(&held.place, stage, None).map_err(kind_lacks)?;
                if let Some((pool_name, pool)) =
                    declared.as_ref().filter(|_| !resolved.names_program())
                {
                    let runs = self.runs_on(
                        &held.place,
                        stage,
                        pool.accounts.iter().map(|account| account.program.as_str()),
                    );
                    if runs.iter().all(|(_, resolution)| resolution.is_err()) {
                        return Err(stream_lacks(cannot_run(
                            &stage.name,
                            pool_name,
                            &refused(&runs),
                        )));
                    }
                    return Ok(None);
                }
                let resolution = self.checked(resolved, stage).map_err(kind_lacks)?;
                if let Some(terminal) = &terminal {
                    kind_started(
                        terminal.as_ref(),
                        &resolution,
                        &stage.name,
                        &BTreeMap::new(),
                    )
                    .map_err(stream_lacks)?;
                }
                Ok(resolution.resolved.settings.program)
            })
            .collect::<Result<Vec<_>, Lacking>>()?;
        for (stage, program) in kind.stages.iter().zip(&programs) {
            self.pool_runs(&held.place.stream.name, &stage.name, program.as_deref())
                .map_err(stream_lacks)?;
        }
        Ok(Resolution {
            held,
            place_seam,
            merge_queue,
            base_revision,
            branch,
            params,
            take_up,
            branch_gone,
            aside,
        })
    }

    /// Whose the branch `branch` is that stands in the repository of
    /// `launch`, an offer's: that of the newest place that this computer
    /// made at `location` on it, whatever its drive, a refused one aside,
    /// since that made none. It is the launch's own where the place was of
    /// the launch or of another try of its work, and other planned work's
    /// where both are of one drive and name their planned work, and the two
    /// differ. A place of another drive, a person's and one whose offer names
    /// no work left a branch that is foreign to the launch. Or why a store
    /// cannot be read (one-live-place-for-each-repository-kind-and-name).
    fn whose_branch(&self, launch: &Launch, location: &str, branch: &str) -> Result<Whose, String> {
        let (Some(of), Some(asked)) = (&launch.drive, &launch.id) else {
            return Ok(Whose::Unknown);
        };
        let records = self.drives.host_records();
        let made_here = |id: &str| -> Result<bool, String> {
            Ok(records.records_of(id)?.iter().any(|event| match event {
                host_store::Event::PlaceRegistered(of) => of.location_path.to_string() == location,
                _ => false,
            }))
        };
        let mut newest: Option<(Option<Seconds>, String, PlaceFacts)> = None;
        for drive in self.drives.drives()? {
            for place in self.drives.store(&drive).places()? {
                let ended = place.ended.as_ref();
                let refused = ended.is_some_and(|ended| ended.outcome == "refused");
                let at = rfc3339_read(&place.launch.launched_at);
                let older = newest.as_ref().is_some_and(|(newest, ..)| *newest > at);
                if place.launch.branch == branch && !refused && !older && made_here(&place.id)? {
                    newest = Some((at, drive.clone(), place));
                }
            }
        }
        let Some((_, drive, place)) = newest else {
            return Ok(Whose::Unknown);
        };
        // Two drives can give one name to two units that are both at work, so
        // only the launch's own drive says that a unit of the name is over.
        let Some(lease) = place.lease.filter(|_| drive == *of) else {
            return Ok(Whose::Foreign);
        };
        if lease.launch == *asked {
            return Ok(Whose::Own);
        }
        let store = self.drives.store(of);
        let (Some(ours), Some(theirs)) = (store.offer_of(asked)?, store.offer_of(&lease.launch)?)
        else {
            return Ok(Whose::Foreign);
        };
        if ours.tries_the_work_of(&theirs) {
            return Ok(Whose::Own);
        }
        let (ours, theirs) = (&ours.offer.planned_work, &theirs.offer.planned_work);
        Ok(match ours.is_some() && theirs.is_some() && ours != theirs {
            true => Whose::Planned(lease),
            false => Whose::Foreign,
        })
    }

    /// How the branch `branch` of `repository`, at `head`, which the lease
    /// `lease` of other work left, moves aside: to a name that adds the
    /// lease's launch and number. None where flume has no record that it
    /// kept the branch, since somebody else can have made it
    /// (one-live-place-for-each-repository-kind-and-name).
    fn aside(
        &self,
        repository: &str,
        branch: &str,
        head: &Revision,
        lease: &LeaseFacts,
    ) -> Result<Option<Aside>, Lacking> {
        let key = HostKey::Kept {
            repository: repository.to_string(),
            branch: branch.to_string(),
        };
        let read = self.store.read_host_or_why(&key);
        let read = read.map_err(|why| branch_unread(branch, &why))?;
        let Some(HostVersioned {
            version,
            document: HostDocument::Kept(kept),
        }) = read
        else {
            return Ok(None);
        };
        let to = format!("{branch}--{}-{}", lease.launch, lease.number);
        if !self.history.valid_branch(&to) {
            return Err(branch_refused(format!(
                "the branch {branch} of other work stands at {head}, and cannot move aside to {to}, which is no valid branch"
            )));
        }
        Ok(Some(Aside {
            to,
            version,
            kept: KeptBranch {
                head: head.clone(),
                ..kept
            },
        }))
    }

    /// Moves the branch of `place`, which other work left, aside as `aside`
    /// says, with every commit, and its record with it. Its record under the
    /// new name is written first, so a stop between the two loses neither.
    /// Or why it was not moved, with the branch where it stood.
    fn set_aside(
        &self,
        seam: &dyn Place,
        place: &PlaceRecord,
        aside: &Aside,
    ) -> Result<(), String> {
        let (repository, branch, to) = (&place.repository, &place.branch, &aside.to);
        let key = |branch: &str| HostKey::Kept {
            repository: repository.clone(),
            branch: branch.to_string(),
        };
        let write = |branch: &str, at: Option<u64>, document: Option<HostDocument>| match self
            .store
            .write_host_or_why(&key(branch), at, document.as_ref())?
        {
            Written::Written { .. } => Ok(()),
            Written::Moved => Err(format!("{} moved while it was written", key(branch))),
        };
        let version = |branch: &str| -> Result<Option<u64>, String> {
            let read = self.store.read_host_or_why(&key(branch))?;
            Ok(read.map(|read| read.version))
        };
        let unmoved = |why: String| {
            format!("the branch {branch} of other work was not moved aside to {to}: {why}")
        };
        let kept = HostDocument::Kept(aside.kept.clone());
        version(to)
            .and_then(|at| write(to, at, Some(kept)))
            .map_err(unmoved)?;
        let head = match seam.set_aside(repository, branch, to) {
            Ok(head) => head,
            Err(why) => {
                // No record is left of a branch that this did not make.
                if self.history.head(repository, to).is_none() {
                    if let Err(why) = version(to).and_then(|at| write(to, at, None)) {
                        self.log(&format!("{} was not removed: {why}", key(to)));
                    }
                }
                return Err(unmoved(why));
            }
        };
        self.history.anew();
        if let Err(why) = write(branch, Some(aside.version), None) {
            self.log(&format!("{} was not removed: {why}", key(branch)));
        }
        self.log(&format!(
            "the branch {branch}, which flume kept of other work, stands at {head} and is now {to}: the place {} takes its name",
            place.id
        ));
        Ok(())
    }

    /// The branch of `launch`, a base place's that the drive granted again,
    /// where the merge queue `queue` says that it lives: at its head, which
    /// holds each unit that landed; or gone, so that it is opened anew from
    /// its base. It is never opened anew while it stands, nor while that
    /// cannot be read. A launch from a won take reads a branch on a remote
    /// there through the host's fetcher, and a decision asks no remote and
    /// leaves that unread. A branch that lives on no remote is on the
    /// computer that made it alone, so a computer that lacks it, and that is
    /// not the only one the launch ran on, lacks the repository's branch
    /// (a-launch-granted-again-starts-from-its-base).
    fn granted_branch(
        &self,
        launch: &Launch,
        branch: &str,
        queue: &dyn MergeQueue,
        resolving: Resolving,
    ) -> Result<GrantedBranch, Lacking> {
        let repository = &launch.repository;
        let unread = |why: String| Err(branch_unread(branch, &why));
        let remote = match queue.branch_lives(repository, branch, &launch.base) {
            BaseLives::Remote { .. } if resolving.decides() => return Ok(GrantedBranch::Unread),
            BaseLives::Remote { remote } => remote,
            BaseLives::Local => {
                return match self.history.branch_held(repository, branch) {
                    Ok(Some(head)) => Ok(GrantedBranch::At(head)),
                    Ok(None) if resolving.again().elsewhere => Err(Cause::Elsewhere.of(format!(
                        "the branch {branch} of an earlier place of the launch lives on no remote, and another computer made it: it goes on there"
                    ))),
                    Ok(None) => Ok(GrantedBranch::Gone),
                    Err(why) => unread(why),
                };
            }
            // The merge queue refuses to open it, in its own words.
            BaseLives::Unlanded => return Ok(GrantedBranch::Unread),
            BaseLives::Refused { reason } => return unread(reason),
        };
        let fetcher = match self.fetcher() {
            Ok(fetcher) => fetcher,
            Err(why) => return unread(why.to_string()),
        };
        match fetcher.head(repository, &remote, branch, HeadFor::Launch) {
            RemoteHead::At { revision } => Ok(GrantedBranch::At(revision)),
            RemoteHead::Lacks => Ok(GrantedBranch::Gone),
            RemoteHead::NoRemote => unread(format!("{repository} has no remote {remote}")),
            RemoteHead::Refused { reason } => unread(reason),
        }
    }

    /// The branch that a launch of `kind` named `name` takes up on `branch`,
    /// for the place `id`: none where the branch does not stand and the
    /// launch names no head; the head, with the version of flume's record of
    /// the branch where it kept it, where the launch names the branch's head
    /// now, whoever made the branch; and otherwise a refusal, naming the
    /// branch and its head. A launch that names no head is left to the write
    /// of its first document where the host holds the place already, which
    /// refuses it naming the place, and to the merge queue where a base
    /// place's branch stands with no record. A record the store cannot read
    /// refuses the launch, naming it, and is never read as absent
    /// (one-live-place-for-each-repository-kind-and-name).
    fn standing_branch(
        &self,
        repository: &str,
        kind: &Kind,
        name: &str,
        branch: &str,
        id: &PlaceId,
        named: Option<&Revision>,
    ) -> Result<Option<TakeUp>, Lacking> {
        let refused = |words: String| Err(Cause::BranchUnread.of(words));
        let Some(standing) = self.history.head(repository, branch) else {
            return match named {
                Some(head) => refused(format!("no branch {branch} stands to take up at {head}")),
                None => Ok(None),
            };
        };
        let key = HostKey::Kept {
            repository: repository.to_string(),
            branch: branch.to_string(),
        };
        let record = match self.store.read_host_or_why(&key) {
            Err(why) => return refused(format!("{key} could not be read: {why}")),
            Ok(None) => None,
            Ok(Some(HostVersioned {
                version,
                document: HostDocument::Kept(kept),
            })) => Some((version, kept)),
            Ok(Some(_)) => {
                return refused(format!(
                    "{key} could not be read: the host's store holds another document under it"
                ))
            }
        };
        let only = "a launch takes it up only where it names that head";
        match (named, record) {
            (Some(head), record) if *head == standing => Ok(Some(TakeUp {
                head: standing,
                record: record.map(|(version, _)| version),
            })),
            (Some(head), _) => Err(branch_refused(format!(
                "the branch {branch} stands at {standing}, not at {head}; {only}"
            ))),
            (None, Some((_, kept))) => {
                // Its kind's whole identity, `<source>/<name>@<version>`, of
                // which a place's name has the kind's name alone.
                let kind = kept.kind.rsplit('/').next().unwrap_or_default();
                let kind = kind.split('@').next().unwrap_or_default();
                Err(branch_refused(format!(
                    "the branch {branch} that flume kept for {kind}--{} stands at {standing}; {only}",
                    kept.name
                )))
            }
            (None, None) if crate::base::base_place(kind) || self.store.read(id).is_some() => {
                Ok(None)
            }
            (None, None) => Err(branch_refused(format!(
                "the branch {branch} of {}--{name} stands at {standing}, and flume did not make it; {only}",
                kind.name
            ))),
        }
    }

    /// The first held state of the place `held` written, with its launch
    /// under `lease` where it is given, and its folder made, `params`
    /// written in it where it is given. What stands at the folder goes
    /// first, once no place stands at the place's path: it is of a place
    /// that was tidied or whose making was cut off. The host's lock over the
    /// place is held meanwhile, so no other launch at the path clears what
    /// this one wrote. A place that stands is left as it is, its folder too,
    /// and refuses the launch; a refusal leaves no folder. So does `stands`,
    /// what stands already where the launch makes its place, so what stands
    /// there once the launch is recorded is its own
    /// (a-launch-makes-one-place-whole-or-leaves-nothing).
    fn begin(
        &self,
        held: &HeldState,
        params: Option<(&str, &str)>,
        lease: Option<&LeaseFacts>,
        stands: impl Fn() -> Option<String>,
    ) -> Result<(), String> {
        let id = &held.place.id;
        if self.store.registered_at(id)?.is_some() {
            // Read before the lock is asked for, since a place that stands
            // can hold it for a whole settle.
            return self.create_under(held, lease).map(drop);
        }
        let _settling = self.settling(id, true);
        let writes = crate::joined::Writes {
            now: self.host.now(),
            cause: self.new_id(32),
            random: String::new(),
            known: Default::default(),
            with: vec![],
        };
        self.store.let_go_unlaunched(id, &writes)?;
        if self.store.registered_at(id)?.is_some() {
            return self.create_under(held, lease).map(drop);
        }
        if let Some(what) = stands() {
            return Err(what);
        }
        self.store.forget(id)?;
        let wrote = params
            .map_or(Ok(()), |(path, text)| {
                self.store.write_file(id, path, text).map_err(|reason| {
                    format!("the launch's parameters could not be kept in the place's own folder: {reason}")
                })
            })
            .and_then(|()| self.make_folder(id));
        let begun = wrote.and_then(|()| self.create_under(held, lease).map(drop));
        if begun.is_err() {
            let _ = self.store.forget(id);
        }
        begun
    }

    /// The folder of the place `id` made, where it does not stand, with the
    /// file `made.jsonl` that its agents append to, empty
    /// (a-stage-records-what-it-makes-and-flume-carries-it-as-written).
    pub(crate) fn make_folder(&self, id: &PlaceId) -> Result<(), String> {
        let made = self.store.create_file(id, &self.made_path(id), "");
        made.map(drop)
            .map_err(|why| format!("the folder of the place {id} could not be made: {why}"))
    }

    /// Makes the place that `resolution` resolved `launch` to: its folder
    /// made and its parameters kept, its launch committed under `lease` where it is
    /// given and its first held state written, then its worktree, its
    /// readiness and its first stage, as [`Engine::make_place`] says.
    pub(crate) fn make_resolved(
        &self,
        launch: &Launch,
        resolution: Resolution,
        lease: Option<&LeaseFacts>,
    ) -> Result<HeldState, String> {
        let Resolution {
            held,
            place_seam,
            merge_queue,
            base_revision,
            branch,
            params,
            take_up,
            branch_gone,
            aside,
        } = resolution;
        // Named before it is written, so a refusal ends this launch alone.
        let held = self.named(held);
        let repository = &launch.repository;
        let kind = held.place.kind.clone();
        let id = held.place.id.clone();
        let params = params.as_deref().zip(launch.params.as_deref());
        let base = crate::base::base_place(&kind);
        // What a base place takes up stands already, and a branch that its
        // remote no longer holds can stand in the host's copy still.
        let read = base && (take_up.is_some() || branch_gone);
        self.begin(&held, params, lease, || match (base, &merge_queue) {
            _ if read => None,
            (true, Some(queue)) => match queue.base_held(repository, &branch) {
                BaseRevision::At { .. } => Some(format!("the branch {branch} already exists")),
                BaseRevision::Refused { .. } | BaseRevision::Unlanded => None,
            },
            (true, None) => None,
            (false, _) => {
                let location = &held.place.location;
                if place_seam.stands(location) {
                    return Some(already_stands(place_seam.as_ref(), &held.place));
                }
                // Nothing stands of the other work but its branch, and the
                // launch is not recorded yet.
                let aside = aside.as_ref()?;
                self.set_aside(place_seam.as_ref(), &held.place, aside)
                    .err()
            }
        })?;
        if let (true, Some(queue)) = (crate::base::base_place(&kind), &merge_queue) {
            return self.open_base_place(&held, queue.as_ref());
        }
        if held.place.standing_role() {
            return self.open_standing_role(&held, place_seam.as_ref());
        }
        let head = take_up.as_ref().map(|take_up| &take_up.head);
        if let Some(reason) = worktree_refused(place_seam.as_ref(), &held.place, head) {
            return Err(self.refuse_launch(&held, reason));
        }
        self.stands_made(&id)?;
        // The record of a kept branch goes with its take-up. A removal that
        // does not land refuses nothing, since a record of a live place's
        // branch takes no launch: the place's location is taken.
        if let Some(TakeUp {
            record: Some(record),
            ..
        }) = &take_up
        {
            let key = HostKey::Kept {
                repository: repository.clone(),
                branch: branch.clone(),
            };
            let unremoved = |why: &str| {
                self.log(&format!(
                    "{key} was not removed once the place {id} took it up: {why}"
                ));
            };
            match self.store.write_host_or_why(&key, Some(*record), None) {
                Ok(Written::Written { .. }) => {}
                Ok(Written::Moved) => unremoved("it moved"),
                Err(why) => unremoved(&why),
            }
        }
        // flume host claims the worktree as the place's one submitter
        // before readiness and before any stage starts; a refused claim
        // refuses nothing of the launch
        // (a-worktree-names-its-one-submitter).
        self.claim_worktree(&id);
        self.make_ready(&id, &base_revision, place_seam.as_ref())
    }

    /// The readiness of the place `id`, whose worktree stands, at `base`,
    /// and its conclusion.
    pub(crate) fn make_ready(
        &self,
        id: &PlaceId,
        base: &Revision,
        seam: &dyn Place,
    ) -> Result<HeldState, String> {
        // Under flume host the readiness runs beside the place's task, and
        // its conclusion starts the stage that follows it, so the settle or
        // the act that made the place waits on none of it; the place is
        // being made meanwhile (a-readiness-runs-beside-its-places-task).
        if let Some(beside) = &self.beside {
            let (place, base) = (id.clone(), base.clone());
            beside(Box::new(move |core: &Engine| {
                core.ready_beside(&place, &base)
            }));
        }
        let held = self
            .store
            .read(id)
            .map(|read| read.state.into_owned())
            .ok_or_else(|| format!("the place {id} was removed while it was launched"))?;
        if self.beside.is_some() {
            return Ok(held);
        }
        self.making_written(id, SetupBegins)?;
        let readiness = crate::set_up::readied(seam, &held.place, base);
        self.conclude_ready(id, readiness)
    }

    /// The readiness of the place `id` that a launch made, run beside its
    /// place's task at `base`, then concluded as a launch concludes it,
    /// where the place is still being made; a place whose seams no longer
    /// bind is refused as a launch is
    /// (a-readiness-runs-beside-its-places-task).
    fn ready_beside(&self, id: &PlaceId, base: &Revision) {
        let Some(read) = self.store.read(id) else {
            return;
        };
        if !matches!(read.state.phase, Phase::Making { .. }) {
            return;
        }
        if let Err(why) = self.making_written(id, SetupBegins) {
            return self.log(&why);
        }
        let readiness = match self.bound(&read.state.place) {
            Ok(bound) => crate::set_up::readied(bound.place.as_ref(), &read.state.place, base),
            Err(reason) => {
                self.fix_refused(&read.state, &reason);
                let reason = self.refuse_launch(&read.state, reason);
                self.log(&format!("the launch of {id} was refused: {reason}"));
                return;
            }
        };
        if let Err(reason) = self.conclude_ready(id, readiness) {
            self.log(&reason);
        }
    }

    /// The conclusion of the readiness of the place `id`, made by a
    /// launch: `readiness` written, then, for a statechart place, the place
    /// live and settled once, its first tick starting its first stage; for
    /// any other, its first stage started unless that readiness failed and
    /// the kind waits on it, or the kind has the stage wait for its caller,
    /// and the place live. It gives the place's held state. Where a store
    /// refuses one of these writes, the place's settle takes the making over.
    pub(crate) fn conclude_ready(
        &self,
        id: &PlaceId,
        readiness: Readiness,
    ) -> Result<HeldState, String> {
        // A step of the readiness can have moved the branch.
        self.history.anew();
        let readiness = named_steps(readiness);
        let held = self
            .store
            .read(id)
            .map(|read| read.state)
            .ok_or_else(|| format!("the place {id} was removed while it was launched"))?;
        let id = id.clone();
        let kind = held.place.kind.clone();
        let failed = readiness.failed().is_some();
        if kind.is_statechart() {
            // A statechart place's first stage starts at its first tick, in
            // the one settle that its launch runs
            // (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
            self.making_written(&id, ReadyAndLive { readiness })?;
            let live = self.store.read(&id).map(|read| read.state.into_owned());
            self.settle_place(&id);
            return self
                .store
                .read(&id)
                .map(|read| read.state.into_owned())
                .or_else(|| self.done_and_gone(live?))
                .ok_or_else(|| format!("the place {id} was removed while it was launched"));
        }
        let waits = failed && !kind.starts_unready;
        self.making_written(&id, PlaceReadied { readiness, waits })?;
        if waits {
            self.made_live(&id);
        } else {
            self.start_first(&id);
        }
        self.store
            .read(&id)
            .map(|read| read.state.into_owned())
            .ok_or_else(|| format!("the place {id} was removed while it was launched"))
    }

    /// The place `live`, as its launch made it live, with its work over: its
    /// launch's own settle took its run to its kind's end, and nobody waits
    /// for its ends, so this computer let go of it. None where the store of
    /// its drive holds no such end
    /// (a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done).
    fn done_and_gone(&self, mut live: HeldState) -> Option<HeldState> {
        let id = crate::drive::store_id(live.trace.as_ref())?;
        let ended = self.drive_of(&live.place).place(&id).ok()??.ended?;
        if ended.outcome != "done" {
            return None;
        }
        live.phase = Phase::Over {
            over: Over::Done,
            kept: None,
        };
        Some(live)
    }

    /// Records that what the place `id` stands on is made, before anything
    /// is done in it. Or why that was not written, as
    /// [`Engine::making_written`] says.
    pub(crate) fn stands_made(&self, id: &PlaceId) -> Result<(), String> {
        let made = self.go(id, crate::machine::going::Going::Made);
        made.map_err(|why| self.making_left(id, &why))
    }

    /// Starts the first stage of the place `id`, whose setup ended, and the
    /// place is live.
    pub(crate) fn start_first(&self, id: &PlaceId) {
        self.start_stage(id, 0, None);
        self.made_live(id);
    }

    /// The place `id` made live. Its stage was started or waits, so the
    /// launch stands, and a settle ends one that the store refused.
    fn made_live(&self, id: &PlaceId) {
        if let Err(why) = self.making_written(id, PlaceLive) {
            self.log(&why);
        }
    }

    /// Asks `ask`, a write of the making of the place `id`. Where it was not
    /// written, this command makes the place no more: its next settle
    /// finishes or undoes it, as one whose maker is gone. Or why it was not
    /// (an-act-is-done-only-after-its-event-is-committed).
    pub(crate) fn making_written<A: Decides>(&self, id: &PlaceId, ask: A) -> Result<(), String> {
        let why = match self.ask_or_why(id, ask) {
            Ok(Some(_)) => return Ok(()),
            Ok(None) => "the place did not take it".to_string(),
            Err(why) => why,
        };
        Err(self.making_left(id, &why))
    }

    /// Leaves the making of the place `id`, which was not written, for `why`,
    /// to its settle, and says so.
    fn making_left(&self, id: &PlaceId, why: &str) -> String {
        self.store.let_go_making(id);
        self.store.leave_setup(id);
        format!("the making of the place {id} was not written, and is left to its settle: {why}")
    }
}

/// The words that something stands at the location of `place`, and where a make
/// was cut off there, how a person clears it.
pub(crate) fn already_stands(seam: &dyn Place, place: &PlaceRecord) -> String {
    let stands = format!("something already stands at {}", place.location);
    let cut_off = cut_off(seam, place);
    cut_off.map_or(stands.clone(), |words| format!("{stands}; {words}"))
}

/// What the place seam says of a make of `place` that was cut off: of its
/// worktree, or of a standing role's checkouts.
pub(crate) fn cut_off(seam: &dyn Place, place: &PlaceRecord) -> Option<String> {
    if !place.standing_role() {
        return seam.cut_off(&place.place_ref());
    }
    let of = |checkout: &CheckoutHeld| seam.cut_off(&checkout.place_ref(&place.location));
    place.checkouts.iter().find_map(of)
}

/// Makes the worktree of `place` through `seam`, and answers why it could
/// not: on its branch taken up at `head` where it is given, touching neither
/// the branch nor a record of it where that is refused, else on its branch
/// cut from the base's revision
/// (one-live-place-for-each-repository-kind-and-name).
pub(crate) fn worktree_refused(
    seam: &dyn Place,
    place: &PlaceRecord,
    head: Option<&Revision>,
) -> Option<String> {
    let (repository, branch, location) = (&place.repository, &place.branch, &place.location);
    let Some(head) = head else {
        return match seam.make(repository, &place.base_revision, branch, location) {
            MakeOutcome::Made => None,
            MakeOutcome::BranchExists => Some(format!("the branch {branch} already exists")),
            MakeOutcome::LocationExists => Some(already_stands(seam, place)),
            MakeOutcome::Refused { reason } => {
                Some(format!("the place could not be made: {reason}"))
            }
        };
    };
    match seam.take_up(repository, branch, head, location) {
        TakenUp::Made => None,
        TakenUp::NotAt { head: Some(at) } => Some(format!(
            "the branch {branch} stands at {at}, not at {head}, and was not taken up"
        )),
        TakenUp::NotAt { head: None } => {
            Some(format!("no branch {branch} stands to take up at {head}"))
        }
        TakenUp::LocationExists => Some(already_stands(seam, place)),
        TakenUp::Refused { reason } => Some(format!("the place could not be made: {reason}")),
    }
}

/// The branch of a base place whose launch the drive granted again.
enum GrantedBranch {
    /// It stands, at this head.
    At(Revision),
    /// It is gone from where it lived.
    Gone,
    /// A decision does not ask its remote, or no table lands it.
    Unread,
}

/// The refusal of a launch granted again while its `branch` cannot be read,
/// for `why`. It passes, so nothing is made beside a branch that may stand.
fn branch_unread(branch: &str, why: &str) -> Lacking {
    Lacking {
        passes: true,
        ..Cause::BranchUnread.of(format!(
            "the branch {branch} of an earlier place of the launch could not be read: {why}"
        ))
    }
}

/// The refusal of a launch over a branch that stands under its place's name
/// and that it may neither take up nor move, which `words` name
/// (one-live-place-for-each-repository-kind-and-name).
fn branch_refused(words: String) -> Lacking {
    Cause::Branch.of(words)
}

/// Where the earlier places of an offer's launch ran, those that a computer
/// refused aside: nowhere, for a launch offered once and for one that its
/// caller asks for (a-launch-granted-again-starts-from-its-base).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Again {
    /// One ran on this computer.
    pub here: bool,
    /// One was taken by another computer.
    pub elsewhere: bool,
}

impl Again {
    fn began(self) -> bool {
        self.here || self.elsewhere
    }
}

/// What a launch's resolution is made for: an act, which reads its base
/// where the remote holds it, or an offer's decision, which writes
/// nothing and reads it as the host's copy holds it
/// (a-host-fetches-only-for-an-act-even-under-load).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Resolving {
    /// A launch its caller asks for.
    Asked,
    /// A launch from the host's won take of an offer, naming no
    /// recipient (a-place-launched-from-an-offer-names-no-recipient).
    Taken(Again),
    /// The decision of an offer, naming no recipient.
    Offered(Again),
}

impl Resolving {
    /// Whether it is an offer's decision, which writes nothing.
    pub(crate) fn decides(self) -> bool {
        matches!(self, Resolving::Offered(_))
    }

    /// Where the earlier places of the launch ran.
    fn again(self) -> Again {
        match self {
            Resolving::Asked => Again::default(),
            Resolving::Taken(again) | Resolving::Offered(again) => again,
        }
    }
}

/// Why a host cannot take a launch, as its decline names it: it lacks its
/// clone of the repository, a kind it can run there, or a stream it can run,
/// something else stops the start, or there is no room, in the order flume
/// host names the first of them, from what lasts to what passes
/// (a-launch-is-offered-only-to-hosts-that-can-take-it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lack {
    Repository,
    Kind,
    Stream,
    /// The host has the repository and the kind, and something else stands in
    /// the way.
    Blocked,
    Room,
}

impl Lack {
    /// The word of a decline's `reason` for it: `repository`, `kind`,
    /// `stream`, `blocked` or `room`.
    pub fn word(self) -> &'static str {
        match self {
            Lack::Repository => "repository",
            Lack::Kind => "kind",
            Lack::Stream => "stream",
            Lack::Blocked => "blocked",
            Lack::Room => "room",
        }
    }

    /// The refusal `words`, naming this lack.
    pub(crate) fn of(self, words: String) -> Lacking {
        Lacking {
            lack: self,
            words,
            passes: false,
            cause: None,
        }
    }
}

/// What stands in the way of a launch where the host lacks nothing, one for
/// each thing that is cleared by itself, since a lease is declined once for
/// each (a-host-declines-an-offer-once-for-each-lack-it-names). A decline
/// has one word for several of these, [`Cause::lack`], and flume's words say
/// the cause first, apart from a missing repository, a missing kind and no
/// room (a-launch-is-offered-only-to-hosts-that-can-take-it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// A branch stands under the place's name, and is not the launch's to
    /// take up or to move. It stands until a person moves it, so a later try
    /// of planned work ends by it.
    Branch,
    /// The branch under the place's name, or flume's record of it, could not
    /// be read or is not there to take up.
    BranchUnread,
    /// The launch's branch is on another computer alone.
    Elsewhere,
    /// The offer goes on from a saved commit, which flume cannot fetch.
    Saved,
    /// The base is none that a place can start from now, or was not read.
    Base,
    /// The repository's binding could not be read or bound.
    Settings,
    /// The repository's sources of context could not be read.
    Sources,
    /// The place's folder could not be found.
    Folder,
    /// The merge queue could not say what was last submitted of the branch.
    Submission,
    /// The base already holds a change of the name.
    Change,
    /// A live place works on a change of the name.
    ChangeLive,
    /// Whether the base holds a change of the name was not read.
    ChangeUnread,
    /// An older place of the launch, or of an earlier try of its work, still
    /// stands on this computer.
    Earlier,
    /// The launch's name makes no place or no branch.
    Name,
    /// The offer asks for its submission to be held.
    Hold,
    /// The kind asks for what the offer does not bring.
    Input,
    /// The kind needs a profile that the repository does not bind.
    Unbound,
    /// The kind cannot run with what it, the repository and the host declare.
    Unfit,
    /// The host's settings do not take the kind, whatever the host holds.
    Untaken,
    /// The stream is declared, and can run no agent.
    StreamUnfit,
}

impl Cause {
    const ALL: [Cause; 20] = [
        Cause::Branch,
        Cause::BranchUnread,
        Cause::Elsewhere,
        Cause::Saved,
        Cause::Base,
        Cause::Settings,
        Cause::Sources,
        Cause::Folder,
        Cause::Submission,
        Cause::Change,
        Cause::ChangeLive,
        Cause::ChangeUnread,
        Cause::Earlier,
        Cause::Name,
        Cause::Hold,
        Cause::Input,
        Cause::Unbound,
        Cause::Unfit,
        Cause::Untaken,
        Cause::StreamUnfit,
    ];

    /// The cause that the words of one of flume's own declines open with, or
    /// none where they name what the host lacks itself.
    pub(crate) fn opening(words: &str) -> Option<Cause> {
        let opens = |cause: &Cause| {
            // The settings' words are the cause's own, and say what is taken.
            let then = match cause {
                Cause::Untaken => " ",
                _ => ": ",
            };
            words
                .strip_prefix(cause.words())
                .is_some_and(|rest| rest.starts_with(then))
        };
        Cause::ALL.into_iter().find(opens)
    }

    /// The word that a decline has for it.
    pub fn lack(self) -> Lack {
        match self {
            Cause::Branch
            | Cause::BranchUnread
            | Cause::Elsewhere
            | Cause::Saved
            | Cause::Base
            | Cause::Settings
            | Cause::Sources
            | Cause::Folder
            | Cause::Submission
            | Cause::Change
            | Cause::ChangeLive
            | Cause::ChangeUnread
            | Cause::Earlier => Lack::Blocked,
            Cause::Name
            | Cause::Hold
            | Cause::Input
            | Cause::Unbound
            | Cause::Unfit
            | Cause::Untaken => Lack::Kind,
            Cause::StreamUnfit => Lack::Stream,
        }
    }

    /// The cause in the words that open a decline's.
    pub fn words(self) -> &'static str {
        match self {
            Cause::Branch => {
                "a branch is in the way, and the repository is here: rename that branch, or remove it once nobody needs its work"
            }
            Cause::BranchUnread => "a branch could not be read, and the repository is here",
            Cause::Elsewhere => "its branch is on another computer, and the repository is here",
            Cause::Saved => "its saved commit cannot be fetched, and the repository is here",
            Cause::Base => "its base cannot be used, and the repository is here",
            Cause::Settings => {
                "the repository's settings for flume cannot be used, and the repository is here"
            }
            Cause::Sources => {
                "the repository's sources of context cannot be read, and the repository is here"
            }
            Cause::Folder => "its folder could not be found, and the repository is here",
            Cause::Submission => "its merge queue could not be read, and the repository is here",
            Cause::Change => "a change of its name is in the way, and the kind is here",
            Cause::ChangeLive => {
                "a live place works on a change of its name, and the kind is here"
            }
            Cause::ChangeUnread => {
                "a change of its name could not be read, and the kind is here"
            }
            Cause::Earlier => {
                "an earlier place of its work still stands on this computer, and the repository is here"
            }
            Cause::Name => "its name cannot be used, whatever its kind",
            Cause::Hold => "it asks for a hold, which flume has for no kind",
            Cause::Input => "the kind is here, and the launch does not bring what it asks for",
            Cause::Unbound => {
                "the kind is here, and its repository binds no profile that it needs"
            }
            Cause::Unfit => "the kind is here, and cannot run as it is set up",
            Cause::Untaken => KINDS_TAKEN,
            Cause::StreamUnfit => "the stream is here, and can run no agent",
        }
    }

    /// The refusal `words`, for this cause.
    pub(crate) fn of(self, words: String) -> Lacking {
        Lacking {
            cause: Some(self),
            ..self.lack().of(words)
        }
    }
}

/// A refusal of a launch's own resolution: its words, and the first thing
/// the host lacks that they name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lacking {
    pub lack: Lack,
    pub words: String,
    /// Whether it says nothing of the launch, but of something that could
    /// not be read now. What flume launches by itself is then asked again, and
    /// an offer is declined for it only once it stood for [`STANDS_AFTER`].
    ///
    /// [`STANDS_AFTER`]: crate::offers::STANDS_AFTER
    pub passes: bool,
    /// What stands in the way where the host lacks nothing, or none where it
    /// lacks what `lack` names.
    pub cause: Option<Cause>,
}

impl Lacking {
    /// Whether `decline`, one of this host's, named the same thing, whatever
    /// else its words say
    /// (a-host-declines-an-offer-once-for-each-lack-it-names).
    pub(crate) fn was_told_by(&self, decline: &DeclineFacts) -> bool {
        decline.reason == self.lack.word() && Cause::opening(&decline.words) == self.cause
    }

    /// Its words as an offer's decision says them, the cause first where the
    /// lack's word alone would send a reader to the wrong place.
    pub fn said(&self) -> String {
        match self.cause {
            // Its words open with it.
            Some(Cause::Untaken) | None => self.words.clone(),
            Some(cause) => format!("{}: {}", cause.words(), self.words),
        }
    }
}

/// Why a launch made no place, and whether it [passes](Lacking::passes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Unmade {
    pub words: String,
    pub passes: bool,
}

impl Unmade {
    /// The fetcher refused the head of `base` on `remote`, which says nothing
    /// of the base itself.
    fn head_refused(base: &str, remote: &str, reason: &str) -> Unmade {
        Unmade {
            words: format!("the head of {base} on {remote} was refused: {reason}"),
            passes: true,
        }
    }
}

impl From<Lacking> for Unmade {
    fn from(of: Lacking) -> Unmade {
        Unmade {
            words: of.words,
            passes: of.passes,
        }
    }
}

impl From<String> for Unmade {
    fn from(words: String) -> Unmade {
        Unmade {
            words,
            passes: false,
        }
    }
}

/// What a launch's own resolution makes, with no write: the place's first
/// held state, and what the making of its place reads.
pub(crate) struct Resolution {
    pub held: HeldState,
    pub place_seam: std::sync::Arc<dyn Place>,
    pub merge_queue: Option<std::sync::Arc<dyn MergeQueue>>,
    pub base_revision: Revision,
    pub branch: String,
    pub params: Option<String>,
    /// The branch the place takes up, none where it cuts its branch.
    pub take_up: Option<TakeUp>,
    /// Whether the branch of a base place granted again was read gone from
    /// where it lived, whatever the host's copy names.
    pub branch_gone: bool,
    /// How a branch of other work under the place's name moves aside, before
    /// the place is made.
    pub aside: Option<Aside>,
}

/// Whose a branch is that stands under the name that an offer's launch gives
/// its place (one-live-place-for-each-repository-kind-and-name).
enum Whose {
    /// The launch's own, or that of an earlier try of its work.
    Own,
    /// Of other planned work of the launch's drive, whose place ran under
    /// this lease. No two units of a drive share a name while one is queued,
    /// at work or came back, so that work merged or was dropped.
    Planned(LeaseFacts),
    /// Of another drive's work, or of a launch that names no planned work, a
    /// person's among them. It is never moved or taken up.
    Foreign,
    /// Of no place that this computer made.
    Unknown,
}

/// A kept branch of other work to move aside: the name it takes, the version
/// its record was read at, and the record under its new name.
pub(crate) struct Aside {
    pub to: String,
    pub version: u64,
    pub kept: KeptBranch,
}

/// A branch a launch takes up: the head it names, the branch's head now,
/// and, where flume kept the branch, the version its record was read at,
/// which the take-up removes
/// (one-live-place-for-each-repository-kind-and-name).
pub(crate) struct TakeUp {
    pub head: Revision,
    pub record: Option<u64>,
}

impl Engine {
    /// A launch's recipients and where they came from: the first of these
    /// six that gives any. They are the recipients it names;
    /// `FLUME_RECIPIENT` in the launching command's environment; the
    /// address of the agent of the place that its `FLUME_PLACE` names, a
    /// role's or the place's own, so what an agent launches reports to it
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice);
    /// the address
    /// that a source gives the standing agent that the launching command
    /// runs in, with that agent and its source; the session that the
    /// launching command runs in, as the terminal names it; or the answerer
    /// behind the place's stream, as the host's sources declare it. A
    /// role's run has none
    /// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
    /// Before anything is made, these launches are refused: one from the
    /// pane of an agent that its sources give several addresses, naming the
    /// agent, each address and `--recipient`; one that finds none of the
    /// six, as a command in no session that finds no standing agent's pane;
    /// one whose stream two roles stand behind, when it comes to the sixth;
    /// and one whose recipients hold a role's address that no source
    /// declares, or that two declare, when no answerer stands behind its
    /// stream. An address that a source declares carried, or gives a
    /// standing agent, is taken
    /// (the-answerer-behind-a-stream-gets-each-stall-of-its-places). The
    /// sources' roles are read once, and only when a step needs them.
    fn recipients_of(
        &self,
        launch: &Launch,
        role: Option<&str>,
        stream: &str,
    ) -> Result<(Vec<String>, Option<RecipientsFrom>), String> {
        if role.is_some() {
            return Ok((vec![], None));
        }
        let read = std::cell::OnceCell::new();
        let roles = || read.get_or_init(|| self.host.roles());
        let standing = || self.standing_here(Standing::of(roles()));
        let (recipients, from) = if !launch.recipients.is_empty() {
            let named = self.recipients_named(&launch.recipients)?;
            (named, RecipientsFrom::Launch)
        } else if let Some(recipient) = self.recipient_set()? {
            (vec![recipient], RecipientsFrom::Environment)
        } else if let Some((address, role)) = self.address_here(launch.from_place.as_ref()) {
            let from = if role {
                RecipientsFrom::RoleRun
            } else {
                RecipientsFrom::PlaceAgent
            };
            (vec![address], from)
        } else if let StandingHere::One {
            address,
            agent,
            source,
        } = standing()?.refused()?
        {
            (vec![address], RecipientsFrom::Standing { agent, source })
        } else if let Some(session) = self.caller_session()? {
            (vec![session], RecipientsFrom::Session)
        } else {
            match roles().answerer(stream) {
                Some(StreamAnswerer::Stands(by)) => (
                    vec![by.address.clone()],
                    RecipientsFrom::Answerer {
                        source: by.source.clone(),
                    },
                ),
                Some(StreamAnswerer::Contested { roles }) => {
                    return Err(format!(
                        "the launch names no recipient, and no one role stands behind the stream \
                         {stream} to answer it: {} each stand behind it; name a recipient by \
                         --recipient",
                        roles
                            .iter()
                            .map(|by| format!("{}, declared by {}", by.address, by.source))
                            .collect::<Vec<_>>()
                            .join(" and ")
                    ))
                }
                None => {
                    return Err(format!(
                        "the launch finds no one to answer it: it names no --recipient, \
                         $FLUME_RECIPIENT is unset, the terminal names no session it runs in, \
                         and no source of the host declares a role standing behind the stream \
                         {stream}; give it one of the four"
                    ))
                }
            }
        };
        for recipient in &recipients {
            limits::Address::asked("the launch's recipient", recipient)?;
        }
        for address in recipients.iter().filter(|name| is_address(name)) {
            let Err(reason) = roles().declared(address) else {
                continue;
            };
            if !matches!(roles().answerer(stream), Some(StreamAnswerer::Stands(_))) {
                return Err(format!(
                    "the recipient {address} wakes nothing: {reason}; and no role stands behind \
                     the stream {stream} to take its questions"
                ));
            }
        }
        Ok((recipients, Some(from)))
    }

    /// The stream that a launch's place runs in, chosen once from
    /// declared settings alone
    /// (each-place-runs-in-one-stream-that-the-host-declares,
    /// flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone).
    /// It is the launch's, else the first that the host's selectors give
    /// the repository, by `name`, and `kind`, in their one order, else the
    /// own stream of the place's drive `drive` where an attachment of the
    /// host names it
    /// (an-attached-drives-places-run-in-a-stream-of-the-drives-own), else
    /// `default`. No affinity is read. A launch flume makes for another
    /// place, a base place's fix or a place for notes, names no stream, so
    /// it comes here by the same order, and no launch copies an origin's
    /// stream. The stream it takes goes through [`Engine::stream_taken`],
    /// the one check that a launch and a live control's move share, whose
    /// refusal refuses the launch.
    fn stream_of(
        &self,
        launch: &Launch,
        name: &RepositoryName,
        kind: &str,
        drive: &str,
    ) -> Result<StreamHeld, String> {
        self.stream_taken(
            self.stream_asked(launch.stream.as_deref(), name, kind, drive),
            drive,
        )
    }

    /// The stream that a launch naming `asked`, or none, asks for, in
    /// [`Engine::stream_of`]'s order, whether or not a place can take it: a
    /// take that flume refuses holds it too.
    pub(crate) fn stream_asked(
        &self,
        asked: Option<&str>,
        name: &RepositoryName,
        kind: &str,
        drive: &str,
    ) -> StreamHeld {
        match asked {
            Some(name) => StreamHeld {
                name: name.to_string(),
                from: StreamFrom::Launch,
                selector: None,
                control: None,
            },
            None => self
                .host
                .stream_for(name, kind)
                .or_else(|| {
                    (drive != crate::drive::LOCAL_DRIVE)
                        .then(|| self.drive_stream(drive))
                        .flatten()
                        .map(|name| StreamHeld {
                            name,
                            from: StreamFrom::Drive,
                            selector: None,
                            control: None,
                        })
                })
                .unwrap_or_else(|| StreamHeld {
                    name: DEFAULT_STREAM.into(),
                    from: StreamFrom::Default,
                    selector: None,
                    control: None,
                }),
        }
    }

    /// `stream`, where a place of the drive `drive` can take it: the one
    /// check of a place's stream, which a launch's stream and a live
    /// control's move each go through
    /// (flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone,
    /// a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
    /// A stream that is none of the host's streams, neither one its
    /// configuration declares, an attached drive's own nor `default`, is
    /// refused, naming the stream and what asked it: the selector that gave
    /// it, the launch, the drive or the live control whose move asks it. A
    /// stream that a live control drains for `drive` is refused too, naming
    /// the stream and the control, and so is one while the drive's live
    /// controls cannot be read, with why
    /// (a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place).
    pub(crate) fn stream_taken(
        &self,
        stream: StreamHeld,
        drive: &str,
    ) -> Result<StreamHeld, String> {
        if self.host_streams().contains_key(&stream.name) {
            let controls = self.drive_controls(drive).map_err(|why| {
                format!(
                    "whether the stream {} drains for the drive {drive}'s places on this host cannot be read: {why}",
                    stream.name
                )
            })?;
            if let Some(draining) = controls.draining(&stream.name) {
                return Err(format!(
                    "the stream {} drains for the drive {drive}'s places on this host, by the live control {}: it takes no new place of the drive",
                    stream.name, draining.control
                ));
            }
            return Ok(stream);
        }
        let named = match (&stream.selector, stream.from, &stream.control) {
            (Some(selector), _, _) => format!("the host's selector {selector} gives"),
            (None, StreamFrom::Launch, _) => "the launch names".to_string(),
            (None, StreamFrom::Drive, _) => "the place's drive names".to_string(),
            (None, StreamFrom::Move, Some(control)) => {
                format!("that the live control {control}'s move asks")
            }
            (None, _, _) => "the place takes".to_string(),
        };
        Err(format!(
            "the stream {} {named} is not declared by the host's configuration (143)",
            stream.name
        ))
    }

    /// The repository in `folder` as the host's configuration names it:
    /// its address, read from its clone's origin with the URL dropped, else
    /// its folder alone.
    pub(crate) fn repository_name(&self, folder: &str) -> RepositoryName {
        RepositoryName {
            address: self
                .history
                .origin_url(folder)
                .as_deref()
                .and_then(crate::address::of_origin),
            folder: folder.to_string(),
        }
    }

    /// The words that `claims` holds of the intent `name`, with their
    /// version, for the launch of `place`. Where no store is bound, or it
    /// holds no words of that intent or cannot be read, there are none, the
    /// launch goes on, and flume's log says why
    /// (an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
    fn words_of_intent(
        &self,
        name: &str,
        claims: Option<&dyn ClaimStore>,
        drive: &str,
        place: &str,
    ) -> Option<GivenText> {
        let why = match claims.map(|claims| claims.intent(name, drive)) {
            Some(IntentRead::Read {
                words: Some(words), ..
            }) if !words.text.trim().is_empty() => {
                return Some(GivenText {
                    from: TextFrom::Claims,
                    text: words.text,
                    version: Some(words.version),
                })
            }
            Some(IntentRead::Read { .. }) => "no version of it is accepted".to_string(),
            Some(IntentRead::Unknown) => "the claims store holds no intent of that name".into(),
            Some(IntentRead::CouldNotRead { reason }) => {
                format!("the claims store could not be read: {reason}")
            }
            None => "its repository binds no claims store".into(),
        };
        self.log(&format!(
            "the launch of {place} starts its agents without the words of its intent {name}: {why}"
        ));
        None
    }

    /// The intent that `place` serves, as an agent asks for it again: the
    /// words that the place keeps, else the claims store's now, and each
    /// claim accepted under it now. A place that serves no named intent is
    /// refused. It changes nothing
    /// (an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
    pub fn intent(&self, place: &PlaceId) -> Answer {
        let Some(read) = self.store.read(place) else {
            return Answer::refused(self.no_place(place));
        };
        let held = &read.state.place;
        let IntentKey::Launch { name, .. } = &held.intent else {
            return Answer::refused(format!(
                "the place {place} serves no named intent: its launch named none"
            ));
        };
        let kept = held.intent_brief.clone();
        let (words, claims, claims_unread) = match self.bound(held) {
            Err(reason) => (
                None,
                vec![],
                Some(format!(
                    "the repository's binding could not be bound: {reason}"
                )),
            ),
            Ok(Bound { claims: None, .. }) => (
                None,
                vec![],
                Some(format!("{} binds no claims store", held.repository)),
            ),
            Ok(Bound {
                claims: Some(store),
                ..
            }) => match store.intent(name, &held.drive) {
                IntentRead::Read { words, claims } => (
                    words.map(|words| GivenText {
                        from: TextFrom::Claims,
                        text: words.text,
                        version: Some(words.version),
                    }),
                    claims,
                    None,
                ),
                IntentRead::Unknown => (
                    None,
                    vec![],
                    Some(format!("the claims store holds no intent named {name}")),
                ),
                IntentRead::CouldNotRead { reason } => (
                    None,
                    vec![],
                    Some(format!("the claims store could not be read: {reason}")),
                ),
            },
        };
        Answer::Intent {
            place: place.clone(),
            name: name.clone(),
            words: kept.or(words),
            claims,
            claims_unread,
        }
    }

    /// The intent that a launch's place serves: the launch's name, else the
    /// repository and base, each with its document's digest.
    fn intent_of(&self, launch: &Launch) -> IntentKey {
        match &launch.intent {
            Some(name) => IntentKey::Launch {
                name: name.clone(),
                digest: sha256(&format!("name:{name}")),
            },
            None => IntentKey::Base {
                repository: launch.repository.clone(),
                base: launch.base.clone(),
                digest: sha256(&format!(
                    "base:{}:{}",
                    self.repository_id_of(&launch.repository),
                    launch.base
                )),
            },
        }
    }
}

/// `text` as a launch keeps it, taken `from` there; none where it is of
/// white space alone.
fn given_text(text: &Option<String>, from: TextFrom) -> Option<GivenText> {
    text.as_ref()
        .filter(|text| !text.trim().is_empty())
        .map(|text| GivenText {
            from,
            text: text.clone(),
            version: None,
        })
}

/// The SHA-256 of `text`, in hex.
pub(crate) fn sha256(text: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A launch's kind resolved: the kind, the declaration it came from, the
/// settings that the repository gives a kind of its name that it does not
/// declare, and where it came from
/// (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
pub(crate) struct Resolved {
    pub(crate) kind: Kind,
    declared: Declared,
    settings: KindSettings,
    every_kind: Settings,
    from: KindFrom,
}

/// Each stage of `kind`, a statechart's among them, by its name, with its
/// context and its prompt.
pub(crate) fn contexts(kind: &Kind) -> impl Iterator<Item = (&str, Option<&[ContextEntry]>, &str)> {
    let simple = kind.stages.iter().map(|stage| {
        let prompt = stage.prompt.as_str();
        (stage.name.as_str(), stage.context.as_deref(), prompt)
    });
    let charted = kind
        .statechart
        .iter()
        .flat_map(|statechart| &statechart.stages)
        .map(|(path, stage)| {
            let prompt = stage.prompt.as_deref().unwrap_or_default();
            (path.as_str(), stage.context.as_deref(), prompt)
        });
    simple.chain(charted)
}

/// Whether a stage of `kind` lists an entry of context.
fn lists_context(kind: &Kind) -> bool {
    contexts(kind).any(|(_, list, _)| list.is_some_and(|list| !list.is_empty()))
}

/// Refuses `kind`, the kind `identity`, where the context of one of its
/// stages starts no agent.
fn context_runs(
    kind: &Kind,
    identity: &str,
    sources: &crate::context::Named,
) -> Result<(), String> {
    match contexts(kind)
        .find_map(|(name, list, prompt)| crate::context::refused(name, list, prompt, sources))
    {
        Some(why) => Err(format!("the kind {identity} cannot run: {why}")),
        None => Ok(()),
    }
}

/// Where a kind named with its source, or with none, is searched
/// (a-kinds-name-resolves-to-exactly-one-kind-by-its-identity).
enum Search {
    Bare,
    Own,
    Repository,
    Launch,
    Host(SourceAt),
}

/// A source that the host declares, its file read: its name, its file and
/// its packages' directory
/// (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing).
pub(crate) struct SourceAt {
    pub name: String,
    pub file: String,
    pub kinds_dir: String,
}

/// The repository's lock at a revision and the host's, each with its file
/// and every entry it records. None when no lock lies there
/// (nothing-from-outside-runs-unlocked).
pub(crate) struct Locks {
    repository: Vec<LockEntry>,
    repository_file: String,
    revision: Revision,
    host: Vec<LockEntry>,
    host_file: Option<String>,
}

impl Locks {
    /// No lock read, for an act that names its version whole and checks
    /// no lock.
    pub(crate) fn none() -> Locks {
        Locks {
            repository: vec![],
            repository_file: String::new(),
            revision: Revision::new(""),
            host: vec![],
            host_file: None,
        }
    }

    /// The version that a launch of `named`, of `source`, takes, with the
    /// identity it is named by: the version named, else the newest that the
    /// repository's lock records, else the newest that the host's records,
    /// else `newest`, the newest held
    /// (a-kinds-name-resolves-to-exactly-one-kind-by-its-identity).
    fn version(&self, named: &KindNamed, source: &str, newest: u32) -> (u32, String) {
        if let Some(version) = named.version {
            return (version, named.spelled.clone());
        }
        let recorded = |entries: &[LockEntry], file: &str| {
            entries
                .iter()
                .filter(|entry| entry.kind.source == source && entry.kind.name == named.name)
                .max_by_key(|entry| entry.kind.version)
                .map(|entry| {
                    (
                        entry.kind.version,
                        format!("{}, the newest {file} records", entry.kind),
                    )
                })
        };
        let host_file = self.host_file.clone().unwrap_or_default();
        recorded(&self.repository, &self.repository_named())
            .or_else(|| recorded(&self.host, &format!("the host's lock {host_file}")))
            .unwrap_or_else(|| (newest, named.spelled.clone()))
    }

    /// The lock that records `identity` at `hash`: the repository's when it
    /// does, else the host's, none when neither does. It is refused when the
    /// two give it two hashes, or when the one that records it gives another
    /// hash (a-kinds-content-matches-its-locks-hash-at-each-launch). For a
    /// kind from outside flume, it is refused when neither records it
    /// (nothing-from-outside-runs-unlocked).
    fn check(
        &self,
        identity: &KindIdentity,
        hash: &str,
        outside: bool,
    ) -> Result<Option<String>, String> {
        let at = |entries: &[LockEntry]| {
            entries
                .iter()
                .find(|entry| same(&entry.kind, identity))
                .map(|entry| entry.hash.clone())
        };
        let host_file = self.host_file.clone().unwrap_or_default();
        let repository = at(&self.repository);
        let host = at(&self.host);
        if let (Some(theirs), Some(hosts)) = (&repository, &host) {
            if theirs != hosts {
                return Err(format!(
                    "the locks give the kind {identity} two hashes: {} records {theirs}, and the host's lock {host_file} records {hosts} (155)",
                    self.repository_named()
                ));
            }
        }
        let recorded = repository
            .map(|recorded| {
                (
                    recorded,
                    self.repository_named(),
                    self.repository_file.clone(),
                )
            })
            .or_else(|| {
                host.map(|recorded| {
                    (
                        recorded,
                        format!("the host's lock {host_file}"),
                        host_file.clone(),
                    )
                })
            });
        match recorded {
            Some((recorded, named, _)) if recorded != hash => Err(format!(
                "the kind {identity}'s content is not what {named} records: it hashes to {hash}, and the lock records {recorded}; a change to a kind's content is a new version (156)"
            )),
            Some((_, _, file)) => Ok(Some(file)),
            None if outside => Err(format!(
                "the kind {identity} is recorded in no lock: record it by `flume kinds lock {identity}` in the repository, committed on its base, or by `flume kinds lock --host {identity}` (155; core.34)"
            )),
            None => Ok(None),
        }
    }

    /// The repository's lock as a refusal names it, at its revision.
    fn repository_named(&self) -> String {
        format!("{} at {}", self.repository_file, self.revision)
    }
}

/// Whether two identities name one kind at one version
/// (a-kinds-name-resolves-to-exactly-one-kind-by-its-identity).
pub(crate) fn same(a: &KindIdentity, b: &KindIdentity) -> bool {
    a.source == b.source && a.name == b.name && a.version == b.version
}

/// The entries of the host's lock at `file`, none when no lock lies there.
/// When the lock cannot be read, it answers why.
pub(crate) fn entries_of(read: LockRead, file: &str) -> Result<Vec<LockEntry>, String> {
    match read {
        LockRead::None => Ok(vec![]),
        LockRead::Read { entries } => Ok(entries),
        LockRead::CouldNotRead { reason } => Err(format!(
            "the host's lock {file} could not be read: {reason} (155)"
        )),
    }
}

/// `items` as a sentence lists them: `a`, `a and b`, `a, b and c`.
pub(crate) fn and_list(mut items: Vec<String>) -> String {
    match items.len() {
        0 => String::new(),
        1 => items.remove(0),
        _ => {
            let last = items.pop().unwrap_or_default();
            format!("{} and {last}", items.join(", "))
        }
    }
}

impl Engine {
    /// Refuses a statechart kind that asks for what flume does not bind or
    /// run, before anything is made, naming what it asks for
    /// (a-statechart-kind-composes-the-templates-rules-and-atoms-flume-binds).
    /// It refuses a landing fix, until how one lands beside the
    /// statechart's own place is designed; and a held text that the kinds
    /// seam cannot read back. By `weir_engine::names` over the statechart,
    /// it refuses a template other than `stage` and `command`, an evidence
    /// other than the kind's four, and any effect
    /// (each-atom-is-bound-to-one-operation-of-one-seam). For each state
    /// that runs the stage template, it refuses no stage parameters, no
    /// prompt, no agent listed, no deliverable or one that flume cannot
    /// read, a rule other than `every-file` or one with no pattern,
    /// `{{file}}` in a deliverable while its agents are listed, and a count
    /// above the agents it lists. For each state that runs the command
    /// template, it refuses what [`chart_command_runs`] refuses. It gives
    /// its statechart read back. A simple kind passes with none
    /// (flume-reads-and-runs-both-kind-formats-side-by-side).
    pub(crate) fn chart_runs(
        &self,
        kind: &Kind,
        identity: &KindIdentity,
    ) -> Result<Option<Charts>, String> {
        let Some(statechart) = &kind.statechart else {
            return Ok(None);
        };
        let named = format!("the kind {identity}");
        if let Some(fix) = &kind.fix {
            return Err(format!(
                "{named} names its landing_fix, {fix}, and how a statechart kind's landing fix lands beside its place waits on a change of its own (4, 175)"
            ));
        }
        let charts = self
            .resolver
            .kinds()
            .read_statechart(statechart, atoms::TEMPLATES)
            .map_err(|reason| format!("{named} could not be read back: {reason}"))?;
        let names = weir_engine::names(&charts.chart);
        if let Some(machine) = names
            .machines
            .iter()
            .find(|machine| *machine != atoms::TEMPLATE && *machine != atoms::COMMAND)
        {
            return Err(format!(
                "{named} runs the template `{machine}`, which flume does not bind: flume binds `{}` and `{}` (4, 175, 223)",
                atoms::TEMPLATE,
                atoms::COMMAND
            ));
        }
        if let Some(ev) = names
            .evidence
            .iter()
            .find(|ev| !atoms::KIND_EVIDENCE.contains(&ev.as_str()))
        {
            return Err(format!(
                "{named} reads the evidence `{ev}`, an atom flume does not bind: a kind reads {} (4, 178)",
                atoms::KIND_EVIDENCE.join(", ")
            ));
        }
        if let Some(effect) = names.effects.iter().next() {
            return Err(format!(
                "{named} performs the effect `{effect}`, an atom flume does not bind: a kind names no effect (4, 178)"
            ));
        }
        let commands = command_paths(&charts.chart);
        for path in stage_paths(&charts.chart) {
            let at = format!("{named}'s stage {path}");
            let machine = if commands.contains(&path) {
                atoms::COMMAND
            } else {
                atoms::TEMPLATE
            };
            let Some(stage) = statechart.stages.get(&path) else {
                return Err(format!(
                    "{at} runs `{machine}` and gives no stage parameters (4, 175)"
                ));
            };
            if machine == atoms::TEMPLATE {
                chart_stage_runs(stage, &at)?;
            } else {
                chart_command_runs(stage, &at)?;
            }
        }
        Ok(Some(charts))
    }
}

/// The path of every state of `chart` that runs one of `machines`,
/// through its states' own regions, in path order.
fn paths_running(chart: &weir_engine::Statechart, machines: &[&str]) -> Vec<String> {
    fn walk(
        regions: &BTreeMap<String, weir_engine::Region>,
        above: &str,
        machines: &[&str],
        paths: &mut Vec<String>,
    ) {
        for (name, region) in regions {
            let region_path = if above.is_empty() {
                name.clone()
            } else {
                format!("{above}.{name}")
            };
            for (state_name, state) in &region.states {
                let path = format!("{region_path}.{state_name}");
                if state
                    .machine
                    .as_deref()
                    .is_some_and(|machine| machines.contains(&machine))
                {
                    paths.push(path.clone());
                }
                walk(&state.regions, &path, machines, paths);
            }
        }
    }
    let mut paths = vec![];
    walk(&chart.regions, "", machines, &mut paths);
    paths.sort();
    paths
}

/// The path of every state of `chart` that runs the stage template or the
/// command template, through its states' own regions, in path order.
pub(crate) fn stage_paths(chart: &weir_engine::Statechart) -> Vec<String> {
    paths_running(chart, &[atoms::TEMPLATE, atoms::COMMAND])
}

/// The path of every state of `chart` that runs the command template, a
/// command stage, in path order
/// (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
pub(crate) fn command_paths(chart: &weir_engine::Statechart) -> Vec<String> {
    paths_running(chart, &[atoms::COMMAND])
}

/// The part that a command takes: the path of the place's parameters
/// (a-launch-carries-parameters-that-flume-never-reads).
pub(crate) const PARAMS_PART: &str = "{{params}}";

/// The file of the place's own folder that keeps its launch's parameters
/// whole (a-launch-carries-parameters-that-flume-never-reads).
pub const PARAMS_FILE: &str = "params";

/// Each part `{{<name>}}` a word names, as written, in order.
pub(crate) fn parts_of(word: &str) -> Vec<String> {
    let mut parts = vec![];
    let mut rest = word;
    while let Some(open) = rest.find("{{") {
        let Some(close) = rest[open..].find("}}") else {
            break;
        };
        parts.push(rest[open..open + close + 2].to_string());
        rest = &rest[open + close + 2..];
    }
    parts
}

/// Refuses a command stage that flume cannot run, naming it as `at`
/// (flume-refuses-a-launch-that-asks-for-more-than-it-runs). It refuses a
/// stage that names no command or an empty one; one whose program is named
/// by an absolute path or a path through `..`, since a program lies beside
/// its declaration or is found by its name; one with a word that names a
/// part other than `{{params}}`; and one that gives a parameter of the
/// stage template, `agents`, `join`, `deliverables`, `prompt` or
/// `on_fail`, which a command stage does not take. The kinds profile's read
/// refuses a program file that is not where its declaration's folder puts
/// it (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
fn chart_command_runs(stage: &ChartStage, at: &str) -> Result<(), String> {
    let no_command = || {
        format!(
            "{at} runs `{}` and names no `command`, the program it runs and its arguments (4, 223)",
            atoms::COMMAND
        )
    };
    let command = stage.command.as_ref().ok_or_else(no_command)?;
    let program = command.program.word();
    if program.is_empty() {
        return Err(no_command());
    }
    // A repository's program is its path from the repository's root, and
    // a host's the absolute path the kinds profile found beside its
    // declaration: neither goes through `..`, and a repository's is never
    // absolute.
    let written = std::path::Path::new(program);
    let through = written
        .components()
        .any(|part| matches!(part, std::path::Component::ParentDir));
    let outside = match &command.program {
        CommandProgram::Repository(_) => written.is_absolute() || through,
        CommandProgram::Host(_) => through,
        CommandProgram::Named(_) => false,
    };
    if outside {
        return Err(format!(
            "{at} runs the program {program}, which lies outside its declaration's folder: a command's program is a file beside its declaration, or a program found by its name (4, 223)"
        ));
    }
    if let Some(part) = command
        .words()
        .flat_map(parts_of)
        .find(|part| part != PARAMS_PART)
    {
        return Err(format!(
            "{at} names {part} in its command, a part a command does not take: a command takes {PARAMS_PART} alone (4, 223)"
        ));
    }
    let given = [
        (
            "agents",
            !matches!(&stage.agents, ChartAgents::Entries(entries) if entries.is_empty()),
        ),
        ("join", stage.join != Join::All),
        ("deliverables", !stage.deliverables.is_empty()),
        ("prompt", stage.prompt.is_some()),
        ("on_fail", stage.on_fail.is_some()),
    ];
    if let Some((parameter, _)) = given.iter().find(|(_, given)| *given) {
        return Err(format!(
            "{at} gives `{parameter}`, a parameter of the stage template, which a command stage does not take: it runs its command in place of an agent (4, 223)"
        ));
    }
    Ok(())
}

/// The place's own folder, as a report's path names it.
const OWN_FOLDER: &str = "{{state}}";

/// Refuses a stage's `report:<path>` that does not lie in the place's own
/// folder: one whose path does not start `{{state}}/`, or whose rest is
/// empty, starts `/` or holds a `..` part. Every other form passes,
/// `committed:<path>` among them, which lies inside the place in a commit
/// (a-steps-report-is-written-where-no-gate-reads).
fn reports_lie_in_the_own_folder(deliverables: &[Deliverable]) -> Result<(), String> {
    for deliverable in deliverables {
        let Deliverable::Report { path } = deliverable else {
            continue;
        };
        let inside = path
            .strip_prefix(OWN_FOLDER)
            .and_then(|rest| rest.strip_prefix('/'))
            .is_some_and(|rest| {
                !rest.is_empty()
                    && !rest.starts_with('/')
                    && !rest.split('/').any(|part| part == "..")
            });
        if !inside {
            return Err(format!(
                "delivers the report {path}, which lies outside the place's own folder: a report lies in the place's own folder, as report:{OWN_FOLDER}/<path>, where no gate reads it (4, 24, 128)"
            ));
        }
    }
    Ok(())
}

/// Refuses a stage that the stage template runs and flume cannot run,
/// naming it as `at`, a report outside the place's own folder among it
/// (a-statechart-kind-composes-the-templates-rules-and-atoms-flume-binds,
/// a-steps-report-is-written-where-no-gate-reads).
fn chart_stage_runs(stage: &ChartStage, at: &str) -> Result<(), String> {
    if stage.prompt.is_none() {
        return Err(format!("{at} names no prompt for its sessions (4, C.2)"));
    }
    if stage.deliverables.is_empty() {
        return Err(format!("{at} names no deliverable (4, 175)"));
    }
    if let Some(Deliverable::Unreadable { spelled }) = stage
        .deliverables
        .iter()
        .find(|deliverable| matches!(deliverable, Deliverable::Unreadable { .. }))
    {
        return Err(format!(
            "{at} names a deliverable flume cannot read: {spelled} (4, 24)"
        ));
    }
    reports_lie_in_the_own_folder(&stage.deliverables).map_err(|why| format!("{at} {why}"))?;
    match &stage.agents {
        ChartAgents::Rule { rule, pattern, .. } => {
            if rule != atoms::EVERY_FILE {
                return Err(format!(
                    "{at} names its agents by the rule `{rule}`, which flume does not bind: flume binds `{}` alone (4, 175)",
                    atoms::EVERY_FILE
                ));
            }
            if pattern.is_none() {
                return Err(format!(
                    "{at} names its agents by `{rule}` with no pattern of the files it matches (4, 175)"
                ));
            }
        }
        ChartAgents::Entries(entries) => {
            if entries.is_empty() {
                return Err(format!("{at} lists no agent for its sessions (4, 175)"));
            }
            let file = format!("{{{{{}}}}}", PromptPart::File.name());
            if stage
                .deliverables
                .iter()
                .any(|deliverable| match deliverable {
                    Deliverable::Report { path } | Deliverable::CommittedReport { path } => {
                        path.contains(&file)
                    }
                    _ => false,
                })
            {
                return Err(format!(
                    "{at} names {file} in a deliverable, and its agents are listed, so no rule gives a session a file (4, C.2)"
                ));
            }
            if let Join::Count(count) = stage.join {
                if count as usize > entries.len() {
                    return Err(format!(
                        "{at} joins by {}, above the {} agents it lists (4, 175)",
                        stage.join,
                        entries.len()
                    ));
                }
            }
        }
    }
    Ok(())
}

impl Engine {
    /// The drive a place launched by `launch` takes: the one the launch
    /// names, where an attachment of the host names it, as the host's
    /// attachments stand at the launch; `local` otherwise
    /// (a-places-drive-is-the-one-its-launch-names).
    pub(crate) fn drive_named(&self, launch: &Launch) -> String {
        launch
            .drive
            .as_deref()
            .filter(|named| {
                self.host
                    .attached_drives()
                    .iter()
                    .any(|held| held.id == *named)
            })
            .unwrap_or(crate::drive::LOCAL_DRIVE)
            .to_string()
    }
}

/// Whether each stage of `kind` that delivers claims can propose them. A
/// launch of a kind with such a stage, a statechart kind's among them, is
/// refused before anything is made, naming the kind and the stage, where
/// that stage repeats, where the repository binds no claims profile, and
/// where the profile does not serve the repository; a kind that delivers
/// none asks the profile nothing
/// (a-stages-end-takes-the-policy-auto-or-manual,
/// a-stage-that-proposes-waits-on-the-persons-round-in-boom,
/// flume-refuses-a-launch-that-asks-for-more-than-it-runs).
fn can_propose(
    kind: &Kind,
    named: &str,
    repository: &str,
    binding: &Binding,
    claims: Option<&dyn ClaimStore>,
    drive: &str,
) -> Result<(), String> {
    let simple = kind.stages.iter().filter(|stage| stage.proposes());
    let charted = kind.statechart.iter().flat_map(|chart| &chart.stages);
    let mut proposing = simple.map(|stage| stage.name.as_str()).chain(
        charted
            .filter(|(_, stage)| stage.deliverables.contains(&Deliverable::Claims))
            .map(|(path, _)| path.as_str()),
    );
    let Some(first) = proposing.next() else {
        return Ok(());
    };
    let mut repeating = kind.stages.iter().filter(|stage| stage.repeats);
    if let Some(stage) = repeating.find(|stage| stage.proposes()) {
        return Err(format!(
            "{named}'s stage {} repeats per task group and proposes claims, and flume runs no repeating stage that proposes: a round of each repetition has no ruling (4)",
            stage.name,
        ));
    }
    let (Some(claims), Some(profile)) = (claims, binding.claims.as_deref()) else {
        return Err(format!(
            "{named}'s stage {} proposes claims, and {repository} binds no claims profile for it to propose through (4)",
            first,
        ));
    };
    claims.serves(repository, drive).map_err(|reason| {
        format!("{named}'s stage {first} proposes through the claims profile {profile}, which does not serve {repository}: {reason} (4)")
    })
}

#[cfg(test)]
mod tests {
    use crate::{Defaults, Engine};
    use flume_fakes::*;
    use flume_seams::{Binding, Launch, Settings};
    use std::sync::Arc;

    /// An engine over fresh fakes, `/r` holding `main` and bound to no
    /// merge queue, with the fake fetcher where `fetcher`.
    struct World {
        engine: Engine,
        git: Arc<FakeGit>,
        place: Arc<FakePlace>,
        fetcher: Arc<FakeFetcher>,
    }

    fn world(fetcher: bool) -> World {
        let git = FakeGit::new();
        git.init("/r", "main");
        let host = Arc::new(FakeHost::default());
        let kinds = Arc::new(FakeKinds::default());
        kinds.set_binding("/r", Binding::default());
        let resolver = Arc::new(FakeResolver::new(kinds));
        let place = Arc::new(FakePlace::new(git.clone()));
        resolver.bind_no_tool_place(place.clone());
        let fake_fetcher = Arc::new(FakeFetcher::new(git.clone(), host.clone()));
        let engine = Engine::new(
            resolver,
            Arc::new(FakeTerminal::new(host.clone())),
            Arc::new(FakeStore::default()),
            Arc::new(FakeDriveStores::default()),
            Arc::new(FakeHistory::new(git.clone())),
            host,
            Defaults {
                settings: Settings::default(),
                send_backs: 2,
            },
        );
        let engine = if fetcher {
            engine.with_fetcher(fake_fetcher.clone())
        } else {
            engine
        };
        World {
            engine,
            git,
            place,
            fetcher: fake_fetcher,
        }
    }

    /// launching's "An engine built with no fetcher": a launch through an
    /// engine built with none is refused, naming it, and nothing is made
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    #[test]
    fn an_engine_with_no_fetcher_reads_no_base() {
        let world = world(false);
        let answer = world.engine.launch(&Launch {
            repository: "/r".into(),
            kind: "fix".into(),
            name: "one".into(),
            base: "main".into(),
            ..Launch::default()
        });
        let refusal = answer.refusal().expect("the launch is refused");
        assert!(
            refusal.contains("no fetcher") && refusal.contains("main"),
            "{refusal}"
        );
        assert!(
            !world.place.exists(&place_location("/r", "fix--one")),
            "nothing is made"
        );
        assert!(world.engine.every_held().is_empty(), "no place is held");
        assert!(world.fetcher.log.calls().is_empty());
        world.git.default_unrecorded("/r");
        let refused = world
            .engine
            .launch_default_branch("/r")
            .expect_err("no record is asked of no fetcher");
        assert!(refused.words.contains("no fetcher"), "{refused:?}");
        assert!(!refused.passes, "a host with no fetcher has none later");
    }

    /// A launch's default branch where the copy names none: one record
    /// asked of the fetcher, then the default branch the record set, else
    /// the branch the copy names; refused only for the fetcher's words
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    #[test]
    fn a_launch_takes_the_branch_the_copy_names_after_its_record() {
        let world = world(true);
        assert_eq!(world.engine.launch_default_branch("/r"), Ok("main".into()));
        assert!(
            world.fetcher.log.calls().is_empty(),
            "a copy that names the default branch asks no record"
        );
        world.git.default_unrecorded("/r");
        assert_eq!(world.engine.launch_default_branch("/r"), Ok("main".into()));
        assert_eq!(
            world.fetcher.log.calls(),
            vec!["record_default_branch /r"],
            "one record, which set the default branch"
        );
        world.fetcher.log.clear();
        assert_eq!(world.engine.launch_default_branch("/r"), Ok("main".into()));
        assert!(world.fetcher.log.calls().is_empty(), "the record stands");

        world.git.init("/s", "main");
        world.git.default_unrecorded("/s");
        world.git.record_sets_none("/s");
        assert_eq!(
            world.engine.launch_default_branch("/s"),
            Ok("main".into()),
            "a record that sets none takes the branch the copy names"
        );
        assert_eq!(world.fetcher.log.calls(), vec!["record_default_branch /s"]);

        world.git.init("/t", "main");
        world.git.default_unrecorded("/t");
        world
            .fetcher
            .refuse("/t", "origin", "could not read from remote");
        assert_eq!(
            world.engine.launch_default_branch("/t"),
            Err(super::Unmade {
                words: "could not read from remote".into(),
                passes: true,
            }),
            "refused for the fetcher's words, which pass"
        );
    }

    /// A report lies in the place's own folder, as
    /// `report:{{state}}/<path>`, and a committed report inside the place
    /// (a-steps-report-is-written-where-no-gate-reads).
    #[test]
    fn a_report_lies_in_the_places_own_folder() {
        use super::reports_lie_in_the_own_folder;
        use flume_seams::Deliverable;
        let report = |path: &str| {
            vec![Deliverable::Report {
                path: path.to_string(),
            }]
        };
        for path in ["{{state}}/notes.md", "{{state}}/out/notes.md"] {
            assert_eq!(
                reports_lie_in_the_own_folder(&report(path)),
                Ok(()),
                "{path}"
            );
        }
        let committed = vec![Deliverable::CommittedReport {
            path: "notes.md".into(),
        }];
        assert_eq!(reports_lie_in_the_own_folder(&committed), Ok(()));
        for path in [
            "notes.md",
            "out/notes.md",
            "/tmp/notes.md",
            "{{state}}",
            "{{state}}/",
            "{{state}}notes.md",
            "{{state}}/../notes.md",
        ] {
            let refused = reports_lie_in_the_own_folder(&report(path))
                .expect_err(&format!("{path} is refused"));
            assert!(
                refused.contains(&format!("report {path},"))
                    && refused.contains("report:{{state}}/<path>")
                    && refused.contains("own folder")
                    && refused.contains("no gate reads it"),
                "{refused}"
            );
        }
    }
}
