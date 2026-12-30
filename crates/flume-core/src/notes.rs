//! The notes the person sent on what a place proposed
//! (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work).
//! A launch that names a claims origin keeps it in its drive's notes, a
//! document of the host's own that outlives the place, with what launching
//! its kind again needs; each watch keeps the origin of each held place
//! that names one and has none kept. Each watch then reads the sends of
//! each drive the host serves whose notes keep an origin, once through
//! each claims profile those origins name, after flume's own position
//! (a-reader-keeps-its-own-position). A read that could not run keeps its
//! words and holds back no other drive
//! (no-drive-delays-another-drives-work). Each send's notes are grouped by
//! the origin of the version each is on, and each origin kept owes one
//! launch, written in one compare-and-set with the read's last entry as the
//! position before any launch is made. Each owed launch is made once, as
//! its earlier place's, and taken out once its place stands or flume's
//! store holds it launched (every-act-of-flume-is-safe-to-repeat). A launch
//! whose brief cannot be filled stays owed, and one refused otherwise is
//! held with its words and never launched again.

use crate::joined::SharedState;
use crate::machine::words;
use crate::{DriveNotesStatus, Engine, NotesLaunchStatus, NotesReadStatus, Step};
use flume_seams::limits::PlaceName;
use flume_seams::*;
use std::collections::{BTreeMap, BTreeSet};

/// How many times a write of a drive's notes reads them again where their
/// version moved.
const TRIES: usize = 8;

/// The key of the notes of `drive`.
fn notes_key(drive: &str) -> HostKey {
    HostKey::Notes {
        drive: drive.to_string(),
    }
}

/// The origin `held`'s place names, and what launching its kind again
/// needs, as its launch fixed it, and no stream, which the place launched
/// for notes takes by the host's order
/// (flume-keeps-each-origin-on-its-host-and-reads-the-sends-at-each-watch);
/// none where it names no origin, its
/// repository binds no claims profile, or it holds no kind's source.
/// `now` is when it was launched where its trace gives no time.
pub(crate) fn origin_kept(held: &HeldState, now: Seconds) -> Option<(String, OriginKept)> {
    let place = &held.place;
    let origin = place.claims_origin.clone()?;
    let profile = place.binding.claims.clone()?;
    let from = place.kind_from.as_ref()?;
    let kept = OriginKept {
        profile,
        repository: place.repository.clone(),
        address: place.address.clone(),
        place: place.id.clone(),
        source: from.identity.source.clone(),
        kind: from.identity.name.clone(),
        declaration: (from.source == LAUNCH_SOURCE)
            .then(|| from.declaration_file.clone())
            .flatten(),
        name: place.name.clone(),
        stem: place
            .notes_of
            .as_ref()
            .map_or_else(|| place.name.clone(), |of| of.stem.clone()),
        base: place.base.clone(),
        priority: held.priority,
        recipients: place.recipients.clone(),
        intent: match &place.intent {
            IntentKey::Launch { name, .. } => Some(words::name(name)),
            IntentKey::Base { .. } => None,
        },
        launched_at: held.trace.as_ref().map_or(now, |trace| trace.from),
    };
    Some((origin, kept))
}

/// The name of the place launched for the notes of the send `entry` on what
/// `kept` holds, made once here and found by it. A kind that leaves no room
/// for one keeps the whole, and its launch is refused by the name.
fn notes_name(kept: &OriginKept, entry: u64) -> String {
    let whole = format!("{}-notes-{entry}", kept.stem);
    PlaceName::made(&kept.kind, &whole).map_or(whole, |name| name.as_str().to_string())
}

/// Each launch a read of the sends owes on a drive whose notes are
/// `notes`, through the claims profile `profile`: for each send after
/// `from`, the oldest first, one for each origin its notes are on that
/// the notes keep under `profile`, with that origin's notes in the order
/// written, and none already owed or refused. A note on a version of no
/// origin, or of one not kept, launches nothing.
pub(crate) fn owed_by(
    notes: &DriveNotes,
    profile: &str,
    sends: &[NotesSent],
    from: u64,
) -> Vec<NotesLaunch> {
    let mut owed: Vec<NotesLaunch> = vec![];
    for sent in sends.iter().filter(|sent| sent.entry > from) {
        let mut groups: Vec<(&str, Vec<SentNote>)> = vec![];
        for note in &sent.notes {
            let Some(origin) = note.origin.as_deref() else {
                continue;
            };
            match groups.iter_mut().find(|(of, _)| *of == origin) {
                Some((_, noted)) => noted.push(note.clone()),
                None => groups.push((origin, vec![note.clone()])),
            }
        }
        for (origin, noted) in groups {
            let Some(kept) = notes
                .origins
                .get(origin)
                .filter(|kept| kept.profile == profile)
            else {
                continue;
            };
            let owes = |launch: &NotesLaunch| launch.entry == sent.entry && launch.origin == origin;
            if notes.launches.iter().chain(&owed).any(owes) {
                continue;
            }
            owed.push(NotesLaunch {
                entry: sent.entry,
                person: sent.person.clone(),
                at: sent.at,
                origin: origin.to_string(),
                name: notes_name(kept, sent.entry),
                notes: noted,
                refused: None,
            });
        }
    }
    owed
}

/// A note as the brief gives it: its claim and version, its paragraph,
/// its selected words between the words before and after them, its
/// person and its words.
fn note_words(note: &SentNote) -> String {
    let on = match &note.selected {
        Some(selected) => format!(
            ", on the words \"{}\" in \"{}{}{}\"",
            selected.words, selected.before, selected.words, selected.after
        ),
        None => String::new(),
    };
    format!(
        "- {}@{}, paragraph {}{on}, by {}: {}",
        note.claim, note.version, note.paragraph, note.person, note.words
    )
}

/// Each version of `round` as the brief gives it: with the act that
/// closed it and who made it, or waiting on the person's round; none
/// where the round gives no version.
fn proposed_words(round: &RoundRead) -> Vec<String> {
    match round {
        RoundRead::Waiting { versions } => versions
            .iter()
            .map(|version| format!("- {version}, waiting on the person's round"))
            .collect(),
        RoundRead::Ended { acts, .. } => acts
            .iter()
            .flat_map(|act| {
                let by = act.person.as_deref().map_or_else(
                    || "by its author".to_string(),
                    |person| format!("by {person}"),
                );
                let reason = act
                    .reason
                    .as_deref()
                    .map(|reason| format!(" ({reason})"))
                    .unwrap_or_default();
                act.versions.iter().map(move |version| {
                    format!(
                        "- {version}, {} {by} in entry {}{reason}",
                        act.act.replace('_', " "),
                        act.entry
                    )
                })
            })
            .collect(),
        RoundRead::CouldNotRead { .. } => vec![],
    }
}

/// The brief of the place launched for `owed`, the notes sent on what the
/// earlier place `earlier` proposed under `origin`, which proposed
/// `proposed`: one line asking for new versions that answer each note
/// as `own` says, for the new place, then each note, then the earlier
/// place and its origin with what it proposed, each written whole.
fn brief_of(
    earlier: &str,
    origin: &str,
    owed: &NotesLaunch,
    proposed: &[String],
    own: &str,
) -> String {
    let notes: Vec<String> = owed.notes.iter().map(note_words).collect();
    format!(
        "{} sent notes on what {earlier} proposed under {origin}: propose new versions of the claims that answer each note, {own}.\n\n{}\n\n{earlier} proposed under {origin}, as the claim store's last round on it gives:\n{}",
        owed.person,
        notes.join("\n"),
        proposed.join("\n")
    )
}

impl Engine {
    /// The notes of `drive` as the host holds them, none where it holds
    /// none.
    pub(crate) fn drive_notes(&self, drive: &str) -> Option<DriveNotes> {
        match self.store.read_host(&notes_key(drive))?.document {
            HostDocument::Notes(notes) => Some(notes),
            _ => None,
        }
    }

    /// Reads `drive`'s notes, none read as empty, lets `decide` change
    /// them, and writes them whole by compare-and-set at the version read,
    /// reading them again where it moved. None where they could not be read
    /// or written, or moved each time, which flume's log says.
    fn update_notes<T>(
        &self,
        drive: &str,
        mut decide: impl FnMut(&mut DriveNotes) -> Step<T>,
    ) -> Option<T> {
        let key = notes_key(drive);
        let unwritten = |why: String| {
            self.log(&format!(
                "the notes of the drive {drive} were not written: {why}"
            ));
            None
        };
        for _ in 0..TRIES {
            let read = match self.store.read_host_or_why(&key) {
                Ok(read) => read,
                Err(why) => return unwritten(why),
            };
            let at = read.as_ref().map(|read| read.version);
            let mut notes = match read.map(|read| read.document) {
                Some(HostDocument::Notes(notes)) => notes,
                _ => DriveNotes::default(),
            };
            match decide(&mut notes) {
                Step::Keep(answer) => return Some(answer),
                Step::Write(answer) => {
                    let next = HostDocument::Notes(notes);
                    match self.store.write_host_or_why(&key, at, Some(&next)) {
                        Ok(Written::Written { .. }) => return Some(answer),
                        Ok(Written::Moved) => {}
                        Err(why) => return unwritten(why),
                    }
                }
            }
        }
        unwritten(format!("their version moved {TRIES} times"))
    }

    /// Keeps the origin `held`'s place names in its drive's notes, with
    /// what launching its kind again needs, replacing an entry of the same
    /// origin. A place whose kind has no stage that proposes names none,
    /// and nothing is written.
    pub(crate) fn keep_origin(&self, held: &HeldState) {
        let Some((origin, kept)) = origin_kept(held, self.host.now()) else {
            return;
        };
        self.update_notes(&held.place.drive, |notes| {
            notes.origins.insert(origin.clone(), kept.clone());
            Step::Write(())
        });
    }

    /// Keeps the origin of each place of `every` that names one and
    /// has none kept in its drive's notes, as its launch keeps it: a place
    /// whose command died between its make and its keep. Of two places of
    /// one origin, the later launched is kept. A drive whose notes keep
    /// each is not written.
    fn keep_held_origins(&self, every: &[SharedState]) {
        let now = self.host.now();
        let mut by_drive: BTreeMap<String, BTreeMap<String, OriginKept>> = BTreeMap::new();
        for held in every {
            let Some((origin, kept)) = origin_kept(held, now) else {
                continue;
            };
            let origins = by_drive.entry(held.place.drive.clone()).or_default();
            if origins
                .get(&origin)
                .is_none_or(|other| other.launched_at <= kept.launched_at)
            {
                origins.insert(origin, kept);
            }
        }
        for (drive, held) in by_drive {
            let kept = self.drive_notes(&drive).unwrap_or_default();
            if held.keys().all(|origin| kept.origins.contains_key(origin)) {
                continue;
            }
            self.update_notes(&drive, |notes| {
                let mut added = false;
                for (origin, kept) in &held {
                    if !notes.origins.contains_key(origin) {
                        notes.origins.insert(origin.clone(), kept.clone());
                        added = true;
                    }
                }
                if added {
                    Step::Write(())
                } else {
                    Step::Keep(())
                }
            });
        }
    }

    /// The drives flume host serves: each its attachments name, each of
    /// `held`, those the held places name, and `local`
    /// (flume-host-serves-each-drive-an-attachment-or-a-held-place-names).
    fn served_drives(&self, held: &BTreeSet<String>) -> BTreeSet<String> {
        let mut drives: BTreeSet<String> = self
            .host
            .attached_drives()
            .into_iter()
            .map(|drive| drive.id)
            .collect();
        drives.insert(crate::drive::LOCAL_DRIVE.to_string());
        drives.extend(held.iter().cloned());
        drives
    }

    /// A watch's read of the person's sends, after it settled the pending
    /// places: first the origin of each held place none of whose drive's
    /// notes keep it; then, for each drive the host serves whose notes keep
    /// an origin, one read of the sends after its position through each
    /// claims profile the origins name, resolved as a launch resolves it,
    /// waiting for nothing; then each launch owed on the drive. A drive
    /// whose notes keep no origin, or that the host no longer serves,
    /// reaches no claim store. A read that could not run records its words
    /// for its profile and changes nothing else, and holds back no other
    /// drive (no-drive-delays-another-drives-work).
    pub(crate) fn read_sends(&self) {
        self.keep_held_origins(&self.known());
        for drive in self.served_drives(&self.known_drives()) {
            let Some(notes) = self.drive_notes(&drive) else {
                continue;
            };
            if notes.origins.is_empty() {
                continue;
            }
            let profiles: BTreeSet<&str> = notes
                .origins
                .values()
                .map(|kept| kept.profile.as_str())
                .collect();
            for profile in profiles {
                self.read_drive(&drive, profile, &notes);
            }
            self.launch_owed(&drive);
        }
    }

    /// One read of `drive`'s sends through the claims profile `profile`,
    /// after the position `notes` keep for it, or entry 0 where they keep
    /// none. Could not read records its words and when, and nothing else.
    /// Read writes, in one compare-and-set, the read's last entry as the
    /// position, clears the words, and adds each launch owed: of a send
    /// after the position the notes hold at the write, so where another
    /// settle moved the position past this read's, this one adds nothing
    /// of the sends it took.
    fn read_drive(&self, drive: &str, profile: &str, notes: &DriveNotes) {
        let after = notes
            .reads
            .get(profile)
            .and_then(|read| read.position)
            .unwrap_or(0);
        let read = match self.resolver.claims(profile) {
            Some(claims) => match claims.sends(drive, after) {
                SendsRead::Read { last, sends } => self
                    .with_origins_kept(drive, notes, sends)
                    .map(|sends| SendsRead::Read { last, sends })
                    .unwrap_or_else(|reason| SendsRead::CouldNotRead { reason }),
                unread => unread,
            },
            None => SendsRead::CouldNotRead {
                reason: format!("no claims profile is named {profile}"),
            },
        };
        let now = self.host.now();
        let fresh = || NotesRead {
            position: None,
            unread: None,
            read_at: now,
        };
        match read {
            SendsRead::CouldNotRead { reason } => {
                self.update_notes(drive, |notes| {
                    let read = notes.reads.entry(profile.to_string()).or_insert_with(fresh);
                    read.unread = Some(reason.clone());
                    read.read_at = now;
                    Step::Write(())
                });
            }
            SendsRead::Read { last, sends } => {
                self.update_notes(drive, |notes| {
                    let from = notes
                        .reads
                        .get(profile)
                        .and_then(|read| read.position)
                        .unwrap_or(0);
                    let owed = owed_by(notes, profile, &sends, from);
                    notes.launches.extend(owed);
                    let read = notes.reads.entry(profile.to_string()).or_insert_with(fresh);
                    read.position = Some(from.max(last));
                    read.unread = None;
                    read.read_at = now;
                    Step::Write(())
                });
            }
        }
    }

    /// `sends` with each note on a version of a correlation id on the origin
    /// that `notes` keep of the place of that id, since a launch owed is kept
    /// by the origin. A store of claims that names a version by such an id
    /// gives it no origin. Or why flume's store of `drive` cannot be read,
    /// and then nothing of the read counts.
    fn with_origins_kept(
        &self,
        drive: &str,
        notes: &DriveNotes,
        mut sends: Vec<NotesSent>,
    ) -> Result<Vec<NotesSent>, String> {
        let mut unknown: Vec<&mut String> = sends
            .iter_mut()
            .flat_map(|sent| &mut sent.notes)
            .filter_map(|note| note.origin.as_mut())
            .filter(|origin| !notes.origins.contains_key(*origin))
            .collect();
        if unknown.is_empty() {
            return Ok(sends);
        }
        let places = self.drives.store(drive).places()?;
        for (origin, kept) in &notes.origins {
            let Some(id) = self.correlation_kept(drive, &places, origin, kept)? else {
                continue;
            };
            for named in unknown.iter_mut().filter(|named| ***named == id) {
                (**named).clone_from(origin);
            }
        }
        Ok(sends)
    }

    /// The correlation id of what the place that `kept` holds proposed under
    /// `origin`, as its launch in flume's store of `drive` gives it, whose
    /// places are `places`, the newest launch of that origin; none where the
    /// store holds none. Or why
    /// the store cannot be read. The place's document can be gone
    /// (flumes-store-keeps-each-place-after-its-document-goes).
    fn correlation_kept(
        &self,
        drive: &str,
        places: &[PlaceFacts],
        origin: &str,
        kept: &OriginKept,
    ) -> Result<Option<String>, String> {
        let store = self.drives.store(drive);
        let of_the_name = |facts: &&PlaceFacts| {
            facts.launch.name == kept.name && facts.launch.repository == kept.address
        };
        let mut places: Vec<&PlaceFacts> = places.iter().filter(of_the_name).collect();
        places.sort_by(|one, other| other.launch.launched_at.cmp(&one.launch.launched_at));
        for facts in places {
            let events = store.events_of(&facts.id)?;
            let launched = events.iter().find_map(|event| match event {
                Event::V10PlaceLaunched(of) => Some(of),
                _ => None,
            });
            if let Some(of) = launched.filter(|of| of.claims_origin.0.as_deref() == Some(origin)) {
                return Ok(Some(of.elaboration.clone().unwrap_or(facts.id.clone())));
            }
        }
        Ok(None)
    }

    /// Makes each launch owed on `drive`, a refused one aside.
    fn launch_owed(&self, drive: &str) {
        let Some(notes) = self.drive_notes(drive) else {
            return;
        };
        for owed in notes.launches.iter().filter(|owed| owed.refused.is_none()) {
            self.launch_notes(drive, owed.entry, &owed.origin);
        }
    }

    /// Launches the place owed on `drive` for the notes sent in `entry` on
    /// what the place of `origin` proposed, as that earlier place's: its
    /// kind again by `<source>/<name>`, so it resolves at its base's
    /// revision now, or the declaration its launch carried; in its
    /// repository and drive, on its base, at its priority, with its
    /// recipients and the intent its launch named, and no settings, holds,
    /// mark, stall bound or parameters of its own; named
    /// `<stem>-notes-<entry>`; and keeping the notes it answers. Its launch
    /// names no stream, so the new place takes its stream by the host's
    /// order for its repository, its kind and its drive, never the earlier
    /// place's (each-place-runs-in-one-stream-that-the-host-declares). Its brief
    /// is the notes and what the earlier place proposed, as the claim
    /// store's last round on its origin gives it, read once; where that
    /// read could not run or gives no version, nothing is launched and the
    /// launch stays owed (a-prompt-is-filled-whole-and-never-sent-with-a-blank).
    ///
    /// flume launches it with no caller's command: the person's send is
    /// the ask, and the accepted decision rules that flume launches the
    /// kind for it, on the host that ran the earlier place, which alone
    /// keeps its origin
    /// (flume-launches-only-when-a-caller-asks-and-only-on-its-own-host).
    ///
    /// A launch made, or whose place stands or flume's store holds
    /// launched already, an earlier settle's, is taken out of the notes in
    /// one write, so each owed launch makes one place
    /// (every-act-of-flume-is-safe-to-repeat,
    /// a-launch-makes-one-place-whole-or-leaves-nothing). While a store
    /// cannot be read for whether it was made, the launch stays owed, and
    /// flume's log says so; so too while the merge queue, the
    /// base's head on a remote or the default branch cannot be read,
    /// which the log says once. One refused
    /// otherwise is held refused with its words and never launched again,
    /// and flume's log names the new place and the entry and none of the
    /// words, which may hold a path
    /// (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
    pub(crate) fn launch_notes(&self, drive: &str, entry: u64, origin: &str) {
        let Some(notes) = self.drive_notes(drive) else {
            return;
        };
        let Some(owed) = notes
            .launches
            .iter()
            .find(|owed| owed.entry == entry && owed.origin == origin && owed.refused.is_none())
            .cloned()
        else {
            return;
        };
        let Some(kept) = notes.origins.get(origin).cloned() else {
            return;
        };
        let launch = Launch {
            repository: kept.repository.clone(),
            kind: format!("{}/{}", kept.source, kept.kind),
            name: owed.name.clone(),
            base: kept.base.clone(),
            declaration: kept.declaration.clone(),
            priority: kept.priority,
            priority_from: PriorityFrom::Origin,
            recipients: kept.recipients.clone(),
            intent: kept.intent.clone(),
            drive: Some(drive.to_string()),
            ..Launch::default()
        };
        let id = self.notes_place(&kept, &owed.name);
        let on = self.drive_named(&launch);
        let made = || {
            let made = self.launch_made(&on, id.as_ref(), &kept, &owed.name).ok();
            if made.is_none() {
                self.log(&format!(
                    "the launch of {}--{} for the notes sent in entry {entry} stays owed: whether it was made cannot be read from flume's store of the drive {on}",
                    kept.kind, owed.name
                ));
            }
            made
        };
        match made() {
            None => return,
            Some(true) => return self.owed_taken(drive, entry, origin, None),
            Some(false) => {}
        }
        let Some(brief) = self.notes_brief(drive, origin, &kept, &owed) else {
            return;
        };
        let notes_of = NotesOf {
            place: kept.place.clone(),
            origin: origin.to_string(),
            entry,
            notes: owed.notes.len() as u64,
            stem: kept.stem.clone(),
        };
        let launch = Launch {
            brief: Some(brief),
            ..launch
        };
        let Err(unmade) = self.make_place(&launch, None, None, Some(&notes_of), None) else {
            return self.owed_taken(drive, entry, origin, None);
        };
        if unmade.passes {
            let what = format!(
                "the launch of {}--{} for the notes sent in entry {entry}",
                kept.kind, owed.name
            );
            if self.store.newly_waits(&what) {
                self.log(&format!(
                    "{what} waits, and stays owed, until the merge queue, its base and the default branch can be read"
                ));
            }
            return;
        }
        match made() {
            None => {}
            Some(true) => self.owed_taken(drive, entry, origin, None),
            Some(false) => {
                self.owed_taken(drive, entry, origin, Some(unmade.words));
                self.log(&format!(
                    "the launch of {}--{} for the notes sent in entry {entry} was refused",
                    kept.kind, owed.name
                ));
            }
        }
    }

    /// Where the place for notes named `name` of the earlier place `kept`
    /// is made, as its repository's place profile gives the location of
    /// `<kind>--<name>`; none where the binding cannot be read or bound.
    fn notes_place(&self, kept: &OriginKept, name: &str) -> Option<PlaceId> {
        let BindingRead::Read { binding } = self.resolver.kinds().read_binding(&kept.repository)
        else {
            return None;
        };
        let bound = self.bind(&kept.repository, &binding).ok()?;
        bound
            .place
            .location(&kept.repository, &format!("{}--{name}", kept.kind))
            .ok()
            .map(PlaceId::new)
    }

    /// Whether the launch of the place for notes named `name` of the
    /// earlier place `kept` was made: a place stands at `id`, or
    /// flume's store of `drive` holds a place launched by that name on
    /// `kept`'s base in its repository with no refused end. flume's store
    /// holds a place by its trace, so it is found by its launch
    /// (flumes-store-keeps-each-place-after-its-document-goes). Or why a
    /// store cannot be read, which says nothing of whether it was made.
    fn launch_made(
        &self,
        drive: &str,
        id: Option<&PlaceId>,
        kept: &OriginKept,
        name: &str,
    ) -> Result<bool, String> {
        if let Some(id) = id {
            if self.store.read_or_why(id)?.is_some() {
                return Ok(true);
            }
        }
        let places = self.drives.store(drive).places()?;
        Ok(places.iter().any(|facts| {
            facts.launch.name == name
                && facts.launch.base == kept.base
                && facts.launch.repository == kept.address
                && facts
                    .ended
                    .as_ref()
                    .is_none_or(|ended| ended.outcome != "refused")
        }))
    }

    /// Takes the launch owed on `drive` for `entry` and `origin` out of
    /// the notes, made, or holds it refused with `refused`'s words.
    fn owed_taken(&self, drive: &str, entry: u64, origin: &str, refused: Option<String>) {
        self.update_notes(drive, |notes| {
            let owed = |launch: &NotesLaunch| {
                launch.entry == entry && launch.origin == origin && launch.refused.is_none()
            };
            let Some(at) = notes.launches.iter().position(owed) else {
                return Step::Keep(());
            };
            match &refused {
                None => {
                    notes.launches.remove(at);
                }
                Some(reason) => notes.launches[at].refused = Some(reason.clone()),
            }
            Step::Write(())
        });
    }

    /// The notes of each drive the host serves, `held` those its places'
    /// documents name, whose notes keep an origin, as status gives them, in order of the drive's id: each
    /// profile's position, the words of its last read that could not run
    /// and when it last read, and each launch owed or refused, with its
    /// earlier place and origin, its entry, the new place as
    /// `<kind>--<name>`, how many notes and the refusal's words.
    pub(crate) fn notes_status(&self, held: &BTreeSet<String>) -> Vec<DriveNotesStatus> {
        self.served_drives(held)
            .into_iter()
            .filter_map(|drive| {
                let notes = self.drive_notes(&drive)?;
                if notes.origins.is_empty() {
                    return None;
                }
                let reads = notes
                    .reads
                    .iter()
                    .map(|(profile, read)| NotesReadStatus {
                        profile: profile.clone(),
                        position: read.position,
                        unread: read.unread.clone(),
                        read_at: read.read_at,
                    })
                    .collect();
                let launches = notes
                    .launches
                    .iter()
                    .filter_map(|launch| {
                        let kept = notes.origins.get(&launch.origin)?;
                        Some(NotesLaunchStatus {
                            place: kept.place.clone(),
                            origin: launch.origin.clone(),
                            entry: launch.entry,
                            name: format!("{}--{}", kept.kind, launch.name),
                            notes: launch.notes.len() as u64,
                            refused: launch.refused.clone(),
                        })
                    })
                    .collect();
                Some(DriveNotesStatus {
                    drive,
                    reads,
                    launches,
                })
            })
            .collect()
    }

    /// The brief of the place owed for `owed`, on what the earlier place
    /// `kept` proposed under `origin`, with the claim store's last round on
    /// `origin` read once through its profile on `drive`; none where that
    /// read could not run or gives no version.
    fn notes_brief(
        &self,
        drive: &str,
        origin: &str,
        kept: &OriginKept,
        owed: &NotesLaunch,
    ) -> Option<String> {
        let claims = self.resolver.claims(&kept.profile)?;
        let places = self.drives.store(drive).places().ok()?;
        let correlation = self.correlation_kept(drive, &places, origin, kept).ok()?;
        let proposed = proposed_words(&claims.round(origin, correlation.as_deref(), drive));
        if proposed.is_empty() {
            return None;
        }
        let earlier = format!("{}--{}", kept.kind, kept.name);
        let own = match claims.takes_correlation() {
            true => "as this place's own",
            false => "under this place's own origin",
        };
        Some(brief_of(&earlier, origin, owed, &proposed, own))
    }
}

#[cfg(test)]
#[path = "tests/notes.rs"]
mod tests;
