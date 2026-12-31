use crate::{lock, Gate, Log};
use flume_seams::{
    ClaimStore, IntentRead, IntentWords, NotesSent, RoundAct, RoundEnd, RoundNote, RoundRead,
    Seconds, SelectedWords, SendsRead, SentNote, VersionWithdrawal,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::PathBuf;
use std::sync::Mutex;

/// The repository that the fake makes every origin under.
pub const CLAIMS_REPOSITORY: &str = "acme";

/// The variable that the fake gives an agent, holding the id of its claims.
pub const CLAIMS_VARIABLE: &str = "CLAIMS_ORIGIN";

/// The kinds of claims the fake keeps where a test gives none.
pub const KEPT_KINDS: [&str; 7] = [
    "invariant",
    "decision",
    "assumption",
    "term",
    "context",
    "narrative",
    "outline",
];

/// The claim store seam as a test scripts it
/// (a-fake-is-proved-by-its-seams-suite-alone). It serves each repository,
/// or refuses one with the words it is given, and gives an agent
/// [`CLAIMS_VARIABLE`] with its id. Told that it is an older store, it gives
/// none. The origin of an id is `elaboration:acme/<id>`, or as a test gives
/// it. A round scripted under a read's id answers the read of a store that
/// takes one, which is logged by the id, else the round of its origin does.
/// It answers each origin's reads in turn
/// with the rounds a test scripts, the last answered again, and an origin
/// with none scripted as waiting on no version, as a store that holds no
/// version of it answers. It answers a read of the round on one version with
/// the round a test gives it, else with what the round that its origin's next
/// read answers says of the version, and it cannot read a version that none
/// names; while told it cannot read, each read could not
/// run, with its words. It keeps the sends a test gives for each drive,
/// with the drive's last entry, and answers a read with each send after
/// its position, the oldest first, a drive with none given reading no
/// send and the last entry 0; while told it cannot read a drive's sends,
/// each read of that drive could not run, with its words. It keeps the
/// kinds of claims a test gives, else [`KEPT_KINDS`]. It holds each intent a
/// test gives, and no other. While told it cannot read, a read of an
/// intent could not run either. Each call but `variables`
/// and `origin` is logged in order: `serves
/// <repository> <drive>`, `round <origin> <drive>`, `round_on
/// <version> <drive>`, `sends <drive>
/// <after>`, `proposed_in <version> <drive>`, `noted <version> <drive>`, `withdraw <version> <drive>
/// <reason>`, `intent <name> <drive>` and `kinds`. A version was proposed in the entry a test gives it, else past
/// every entry. It withdraws a version that a scripted round waits on, and
/// a round left with none ends withdrawn by its author; it withdraws
/// nothing that no round waits on, nor what a test says a person proposed,
/// and nothing while told it cannot read.
pub struct FakeClaimStore {
    /// The plugin that it names, as scripted once.
    plugin: std::sync::OnceLock<String>,
    state: Mutex<ClaimsState>,
    after_sends: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    ask_gate: Mutex<Option<Gate>>,
    pub log: Log,
}

#[derive(Default)]
struct ClaimsState {
    refused: BTreeMap<String, String>,
    rounds: BTreeMap<String, VecDeque<RoundRead>>,
    versions: BTreeMap<String, RoundRead>,
    unreadable: Option<String>,
    sends: BTreeMap<String, (Vec<NotesSent>, u64)>,
    unsendable: BTreeMap<String, String>,
    kinds: Option<Vec<String>>,
    intents: BTreeMap<String, IntentRead>,
    files: BTreeMap<String, Vec<PathBuf>>,
    proposed: BTreeMap<String, u64>,
    persons: BTreeSet<String>,
    noted: BTreeSet<String>,
    older: bool,
    origins: BTreeMap<String, String>,
}

impl Default for FakeClaimStore {
    fn default() -> Self {
        FakeClaimStore::new()
    }
}

impl FakeClaimStore {
    /// Each ask from now on waits at a gate until the test opens it, as those
    /// of a store whose host takes the connection and stays silent; it answers
    /// the gate.
    pub fn hold_asks(&self) -> Gate {
        let gate = Gate::default();
        *lock(&self.ask_gate) = Some(gate.clone());
        gate
    }

    fn held_up(&self) {
        let gate = lock(&self.ask_gate).clone();
        if let Some(gate) = gate {
            gate.pass();
        }
    }

    /// `files` change with each entry of the store of `drive`. The test
    /// writes them. It names none for any other drive.
    pub fn keeps_in(&self, drive: &str, files: &[PathBuf]) {
        let mut state = lock(&self.state);
        state.files.insert(drive.to_string(), files.to_vec());
    }

    /// It names `plugin` as the one that it gives an agent's program.
    pub fn names_plugin(&self, plugin: &str) {
        self.plugin.get_or_init(|| plugin.to_string());
    }

    pub fn new() -> FakeClaimStore {
        FakeClaimStore {
            plugin: Default::default(),
            state: Mutex::default(),
            after_sends: Mutex::default(),
            log: Log::default(),
            ask_gate: Mutex::default(),
        }
    }

    /// `act` runs once, inside the next read of a drive's sends, after it
    /// read them and before it answers.
    pub fn after_next_sends(&self, act: impl FnOnce() + Send + 'static) {
        *lock(&self.after_sends) = Some(Box::new(act));
    }

    /// The origin the fake makes of `id` where a test gives none.
    pub fn origin_of(id: &str) -> String {
        format!("elaboration:{CLAIMS_REPOSITORY}/{id}")
    }

    /// The fake takes no correlation id from now, as an older store does:
    /// it reads by the origin alone.
    pub fn take_no_correlation(&self) {
        lock(&self.state).older = true;
    }

    /// The fake makes `origin` of `id` from now.
    pub fn name_origin(&self, id: &str, origin: &str) {
        lock(&self.state).origins.insert(id.into(), origin.into());
    }

    /// The fake refuses `repository` with `reason` from now.
    pub fn refuse(&self, repository: &str, reason: &str) {
        lock(&self.state)
            .refused
            .insert(repository.into(), reason.into());
    }

    /// The reads of `origin` answer `rounds` in turn from now, the last
    /// again.
    pub fn script(&self, origin: &str, rounds: Vec<RoundRead>) {
        lock(&self.state)
            .rounds
            .insert(origin.into(), rounds.into());
    }

    /// The reads of `origin` answer `round` from now, again and again.
    pub fn answer(&self, origin: &str, round: RoundRead) {
        self.script(origin, vec![round]);
    }

    /// The round on `version` alone reads `round` from now, whatever the round
    /// on its origin reads.
    pub fn answer_on(&self, version: &str, round: RoundRead) {
        lock(&self.state).versions.insert(version.into(), round);
    }

    /// `version` was proposed in `entry` of the store's log.
    pub fn propose_in(&self, version: &str, entry: u64) {
        lock(&self.state).proposed.insert(version.into(), entry);
    }

    /// A person proposed `version`, and no agent.
    pub fn propose_by_person(&self, version: &str) {
        lock(&self.state).persons.insert(version.into());
    }

    /// A person wrote a note on `version` and did not send it.
    pub fn note_on(&self, version: &str) {
        lock(&self.state).noted.insert(version.into());
    }

    /// Each read could not run with `reason` until a test lets it read
    /// again with `None`; the scripted rounds wait meanwhile.
    pub fn cannot_read(&self, reason: Option<&str>) {
        lock(&self.state).unreadable = reason.map(Into::into);
    }

    /// The sends of `drive` are `sends` from now, each with its entry,
    /// and the drive's last entry is `last`.
    pub fn give_sends(&self, drive: &str, sends: Vec<NotesSent>, last: u64) {
        lock(&self.state).sends.insert(drive.into(), (sends, last));
    }

    /// Each read of the sends of `drive` could not run with `reason` until
    /// a test lets it read again with `None`.
    pub fn cannot_read_sends(&self, drive: &str, reason: Option<&str>) {
        let mut state = lock(&self.state);
        match reason {
            Some(reason) => state.unsendable.insert(drive.into(), reason.into()),
            None => state.unsendable.remove(drive),
        };
    }

    /// `person`'s send in `entry` at `at` of `notes`.
    pub fn sent(person: &str, entry: u64, at: Seconds, notes: Vec<SentNote>) -> NotesSent {
        NotesSent {
            entry,
            person: person.into(),
            at,
            notes,
        }
    }

    /// `person`'s note `name` on paragraph `paragraph` of `claim@version`,
    /// a version proposed under `origin` where given, with its words and,
    /// where given, its selected words between the words before and after
    /// them.
    #[allow(clippy::too_many_arguments)]
    pub fn sent_note(
        name: &str,
        claim: &str,
        version: &str,
        paragraph: u64,
        words: &str,
        person: &str,
        selected: Option<(&str, &str, &str)>,
        origin: Option<&str>,
    ) -> SentNote {
        let note = FakeClaimStore::note(name, claim, version, paragraph, words, selected);
        SentNote {
            name: note.name,
            claim: note.claim,
            version: note.version,
            paragraph: note.paragraph,
            words: note.words,
            person: person.into(),
            selected: note.selected,
            origin: origin.map(Into::into),
        }
    }

    /// The fake holds the intent `name` from now, on every drive: its
    /// accepted words with their version, none where no version is
    /// accepted, and each claim accepted under it.
    pub fn hold_intent(&self, name: &str, words: Option<(&str, &str)>, claims: &[&str]) {
        lock(&self.state).intents.insert(
            name.into(),
            IntentRead::Read {
                words: words.map(|(text, version)| IntentWords {
                    text: text.into(),
                    version: version.into(),
                }),
                claims: claims.iter().map(|claim| claim.to_string()).collect(),
            },
        );
    }

    /// The fake keeps `kinds` from now.
    pub fn keep_kinds(&self, kinds: &[&str]) {
        lock(&self.state).kinds = Some(kinds.iter().map(|kind| kind.to_string()).collect());
    }

    /// A round that waits on `versions`.
    pub fn waiting(versions: &[&str]) -> RoundRead {
        RoundRead::Waiting {
            versions: versions.iter().map(|version| version.to_string()).collect(),
        }
    }

    /// One act of a round: `act` by `person` in `entry` at `at`, closing
    /// `versions`, with no reason and no note.
    pub fn act(
        act: &str,
        person: Option<&str>,
        entry: u64,
        at: Seconds,
        versions: &[&str],
    ) -> RoundAct {
        RoundAct {
            act: act.into(),
            entry,
            person: person.map(Into::into),
            at,
            reason: None,
            versions: versions.iter().map(|version| version.to_string()).collect(),
            notes: vec![],
        }
    }

    /// A round ended `end` by `acts`.
    pub fn ended(end: RoundEnd, acts: Vec<RoundAct>) -> RoundRead {
        RoundRead::Ended { end, acts }
    }

    /// A round ended accepted by `person`'s one accept of `versions` in
    /// `entry` at `at`.
    pub fn accepted(person: &str, entry: u64, at: Seconds, versions: &[&str]) -> RoundRead {
        FakeClaimStore::ended(
            RoundEnd::Accepted,
            vec![FakeClaimStore::act(
                "accepted",
                Some(person),
                entry,
                at,
                versions,
            )],
        )
    }

    /// A round ended sent back by `person`'s one send back of `versions`
    /// in `entry` at `at`, naming `notes`.
    pub fn sent_back(
        person: &str,
        entry: u64,
        at: Seconds,
        versions: &[&str],
        notes: Vec<RoundNote>,
    ) -> RoundRead {
        let mut act = FakeClaimStore::act("sent_back", Some(person), entry, at, versions);
        act.notes = notes;
        FakeClaimStore::ended(RoundEnd::SentBack, vec![act])
    }

    /// A round ended dropped by `person`'s one drop of `versions` in
    /// `entry` at `at`.
    pub fn dropped(person: &str, entry: u64, at: Seconds, versions: &[&str]) -> RoundRead {
        FakeClaimStore::ended(
            RoundEnd::Dropped,
            vec![FakeClaimStore::act(
                "dropped",
                Some(person),
                entry,
                at,
                versions,
            )],
        )
    }

    /// A round ended dropped by its author's withdrawal of `versions` in
    /// `entry` at `at`, with `reason`.
    pub fn withdrawn(entry: u64, at: Seconds, versions: &[&str], reason: &str) -> RoundRead {
        let mut act = FakeClaimStore::act("withdrawn", None, entry, at, versions);
        act.reason = Some(reason.into());
        FakeClaimStore::ended(RoundEnd::Dropped, vec![act])
    }

    /// A note `name` on paragraph `paragraph` of `claim@version`, with its
    /// words and, where given, its selected words between the words
    /// before and after them.
    pub fn note(
        name: &str,
        claim: &str,
        version: &str,
        paragraph: u64,
        words: &str,
        selected: Option<(&str, &str, &str)>,
    ) -> RoundNote {
        RoundNote {
            name: name.into(),
            claim: claim.into(),
            version: version.into(),
            paragraph,
            words: words.into(),
            selected: selected.map(|(before, words, after)| SelectedWords {
                words: words.into(),
                before: before.into(),
                after: after.into(),
            }),
        }
    }
}

impl ClaimStore for FakeClaimStore {
    fn plugin(&self) -> Option<&str> {
        self.plugin.get().map(String::as_str)
    }

    fn serves(&self, repository: &str, drive: &str) -> Result<(), String> {
        self.held_up();
        self.log.push(format!("serves {repository} {drive}"));
        match lock(&self.state).refused.get(repository) {
            Some(reason) => Err(reason.clone()),
            None => Ok(()),
        }
    }

    fn variables(&self, id: &str) -> BTreeMap<String, String> {
        self.held_up();
        match lock(&self.state).older {
            true => BTreeMap::new(),
            false => BTreeMap::from([(CLAIMS_VARIABLE.to_string(), id.to_string())]),
        }
    }

    fn origin(&self, repository: &str, _drive: &str, id: &str) -> Result<Option<String>, String> {
        self.held_up();
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        let named = state.origins.get(id).cloned();
        let served = !state.refused.contains_key(repository);
        Ok(served.then(|| named.unwrap_or_else(|| FakeClaimStore::origin_of(id))))
    }

    fn round(&self, origin: &str, correlation: Option<&str>, drive: &str) -> RoundRead {
        self.held_up();
        let mut state = lock(&self.state);
        let origin = correlation
            .filter(|id| {
                let scripted = |of: &str| state.rounds.contains_key(of);
                !state.older && (scripted(id) || !scripted(origin))
            })
            .unwrap_or(origin);
        self.log.push(format!("round {origin} {drive}"));
        if let Some(reason) = &state.unreadable {
            return RoundRead::CouldNotRead {
                reason: reason.clone(),
            };
        }
        let Some(rounds) = state.rounds.get_mut(origin) else {
            return RoundRead::Waiting { versions: vec![] };
        };
        if rounds.len() > 1 {
            rounds.pop_front().expect("a scripted round")
        } else {
            rounds
                .front()
                .cloned()
                .unwrap_or(RoundRead::Waiting { versions: vec![] })
        }
    }

    fn round_on(&self, version: &str, drive: &str) -> RoundRead {
        self.held_up();
        self.log.push(format!("round_on {version} {drive}"));
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return RoundRead::CouldNotRead {
                reason: reason.clone(),
            };
        }
        if let Some(round) = state.versions.get(version) {
            return round.clone();
        }
        let named = |versions: &[String]| versions.iter().any(|one| one == version);
        for round in state.rounds.values().filter_map(VecDeque::front) {
            match round {
                RoundRead::Waiting { versions } if named(versions) => {
                    return FakeClaimStore::waiting(&[version]);
                }
                RoundRead::Ended { end, acts } => {
                    if let Some(act) = acts.iter().find(|act| named(&act.versions)) {
                        let mut act = act.clone();
                        act.versions = vec![version.into()];
                        return FakeClaimStore::ended(*end, vec![act]);
                    }
                }
                _ => {}
            }
        }
        RoundRead::CouldNotRead {
            reason: format!("no claim has the version {version}"),
        }
    }

    fn proposed_in(&self, version: &str, drive: &str) -> Result<u64, String> {
        self.held_up();
        self.log.push(format!("proposed_in {version} {drive}"));
        let state = lock(&self.state);
        match &state.unreadable {
            Some(reason) => Err(reason.clone()),
            None => Ok(state.proposed.get(version).copied().unwrap_or(u64::MAX)),
        }
    }

    fn withdraw(&self, version: &str, drive: &str, reason: &str) -> VersionWithdrawal {
        self.held_up();
        self.log
            .push(format!("withdraw {version} {drive} {reason}"));
        let mut state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return VersionWithdrawal::CouldNot {
                reason: reason.clone(),
            };
        }
        let waits = |round: &RoundRead| matches!(round, RoundRead::Waiting { versions } if versions.iter().any(|one| one == version));
        if !state.rounds.values().flatten().any(waits) {
            return VersionWithdrawal::Closed;
        }
        if state.persons.contains(version) {
            return VersionWithdrawal::APersons;
        }
        let acts = state
            .rounds
            .values()
            .flatten()
            .filter_map(|round| match round {
                RoundRead::Ended { acts, .. } => acts.iter().map(|act| act.entry).max(),
                _ => None,
            });
        let entry = acts.max().unwrap_or_default() + 1;
        for round in state.rounds.values_mut().flatten() {
            let RoundRead::Waiting { versions } = round else {
                continue;
            };
            let before = versions.len();
            versions.retain(|one| one != version);
            if versions.is_empty() && before > 0 {
                *round = FakeClaimStore::withdrawn(entry, 0, &[version], reason);
            }
        }
        VersionWithdrawal::Withdrawn
    }

    fn noted(&self, version: &str, drive: &str) -> Result<bool, String> {
        self.held_up();
        self.log.push(format!("noted {version} {drive}"));
        let state = lock(&self.state);
        if let Some(reason) = &state.unreadable {
            return Err(reason.clone());
        }
        let sends = state.sends.get(drive).map(|(sends, _)| sends.as_slice());
        let mut sent = sends.into_iter().flatten().flat_map(|sent| &sent.notes);
        let of = |note: &SentNote| format!("{}@{}", note.claim, note.version) == version;
        Ok(state.noted.contains(version) || sent.any(of))
    }

    fn sends(&self, drive: &str, after: u64) -> SendsRead {
        self.held_up();
        self.log.push(format!("sends {drive} {after}"));
        let state = lock(&self.state);
        if let Some(reason) = state.unsendable.get(drive) {
            return SendsRead::CouldNotRead {
                reason: reason.clone(),
            };
        }
        let (sends, last) = state.sends.get(drive).cloned().unwrap_or_default();
        // An act of a round that a test scripted stands in the log already.
        let acts = state
            .rounds
            .values()
            .flatten()
            .filter_map(|round| match round {
                RoundRead::Ended { acts, .. } => acts.iter().map(|act| act.entry).max(),
                _ => None,
            });
        let last = acts.max().unwrap_or_default().max(last);
        drop(state);
        let act = lock(&self.after_sends).take();
        if let Some(act) = act {
            act();
        }
        SendsRead::Read {
            last,
            sends: sends
                .into_iter()
                .filter(|sent| sent.entry > after)
                .collect(),
        }
    }

    fn intent(&self, name: &str, drive: &str) -> IntentRead {
        self.held_up();
        self.log.push(format!("intent {name} {drive}"));
        let state = lock(&self.state);
        match &state.unreadable {
            Some(reason) => IntentRead::CouldNotRead {
                reason: reason.clone(),
            },
            None => state
                .intents
                .get(name)
                .cloned()
                .unwrap_or(IntentRead::Unknown),
        }
    }

    fn kinds(&self) -> Vec<String> {
        self.held_up();
        self.log.push("kinds");
        lock(&self.state)
            .kinds
            .clone()
            .unwrap_or_else(|| KEPT_KINDS.iter().map(|kind| kind.to_string()).collect())
    }

    fn files(&self, drive: &str) -> Vec<PathBuf> {
        let state = lock(&self.state);
        state.files.get(drive).cloned().unwrap_or_default()
    }
}
