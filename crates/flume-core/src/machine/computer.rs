//! What is so on this computer alone, beside its places: each account's
//! spent time and reading, the watch, the notes and the live controls of
//! each drive, and each kept branch. Each is a document built from the
//! events of the computer's own store that belong to its key ([`document`]),
//! and a change of one is written as the events that make it ([`changes`]).
//! The facts that no event says are named in one list, [`unsaid`], and live
//! in the memory of the process ([`Documents`]). For each other fact the
//! document built from the events is the decided one, or the write is
//! refused (a-hosts-own-bookkeeping-stays-apart-from-every-drive).

use super::materials::{self, fingerprint};
use super::words::{clean, Known};
use flume_seams::host_store::{v1, Event};
use flume_seams::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Mutex, PoisonError};

/// Gives the text of a file that an event names by its fingerprint, or why
/// it cannot be read.
pub type Files<'a> = &'a dyn Fn(&str) -> Result<String, String>;

/// `NotesLaunchOwed.notes_file`: when the person sent the notes, and the
/// notes in the order written.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct NotesFile {
    at: Seconds,
    notes: Vec<SentNote>,
}

/// `OriginAdded.declaration_file`: where the declaration lies that the
/// place's launch carried. A program that it names lies beside it, so a
/// launch reads it there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct DeclarationFile {
    file: String,
}

/// The key of the document that `event` belongs to; none for an event of a
/// place, of a terminal or of a drive's repositories.
pub fn key_of(event: &Event) -> Option<HostKey> {
    let account = |pool: &v1::Name, account: &v1::Name| HostKey::Account {
        pool: pool.0.clone(),
        account: account.0.clone(),
    };
    let notes = |drive: &v1::Name| HostKey::Notes {
        drive: drive.0.clone(),
    };
    let controls = |drive: &v1::Name| HostKey::Controls {
        drive: drive.0.clone(),
    };
    let kept = |repository: &v1::HostPath, branch: &v1::Branch| HostKey::Kept {
        repository: repository.0.clone(),
        branch: branch.0.clone(),
    };
    Some(match event {
        Event::AccountRead(of) => account(&of.pool, &of.account),
        Event::AccountSpent(of) => account(&of.pool, &of.account),
        Event::WatchStarted(_) | Event::WatchFinished(_) => HostKey::Watch,
        Event::OriginAdded(of) => notes(&of.drive_id),
        Event::NotesRead(of) => notes(&of.drive_id),
        Event::NotesLaunchOwed(of) => notes(&of.drive_id),
        Event::NotesLaunchEnded(of) => notes(&of.drive_id),
        Event::StreamPaused(of) => controls(&of.drive_id),
        Event::StreamDrained(of) => controls(&of.drive_id),
        Event::StreamResumed(of) => controls(&of.drive_id),
        Event::BranchKept(of) => kept(&of.repository_path, &of.branch),
        Event::BranchReleased(of) => kept(&of.repository_path, &of.branch),
        _ => return None,
    })
}

/// The document under `key` that `events`, in the store's order, make, with
/// the count of those that belong to it; none where they leave none. Or why
/// a file that one of them names cannot be read.
pub fn document(
    key: &HostKey,
    events: &[Event],
    file: Files,
) -> Result<Option<(u64, HostDocument)>, String> {
    let (mut count, mut document) = (0, None);
    for event in events
        .iter()
        .filter(|event| key_of(event).as_ref() == Some(key))
    {
        take(&mut document, event, file)?;
        count += 1;
    }
    Ok(document.map(|document| (count, document)))
}

/// The part of `$document` that is of the kind `$kind`, made empty where
/// the document is not of that kind.
macro_rules! part {
    ($document:expr, $kind:ident) => {{
        if !matches!($document, Some(HostDocument::$kind(_))) {
            *$document = Some(HostDocument::$kind(Default::default()));
        }
        match $document {
            Some(HostDocument::$kind(part)) => part,
            _ => unreachable!("the document was just made of its kind"),
        }
    }};
}

/// Puts `event`, which belongs to `document`'s key, into `document`. Or why
/// a file that it names cannot be read, and the document stands as it was.
fn take(document: &mut Option<HostDocument>, event: &Event, file: Files) -> Result<(), String> {
    match event {
        Event::AccountSpent(of) => {
            part!(document, Account).spent = Some(AccountSpent {
                until: at(&of.until_at),
                words: of.words.0.clone(),
                recorded_at: at(&of.at),
                unread: matches!(of.reset_source, v1::ResetSource::Guess),
                again: of.again.0,
                window: of.window.0.clone(),
            });
        }
        Event::AccountRead(of) => {
            part!(document, Account).reading = Some(AccountReading {
                taken_at: at(&of.taken_at),
                agent: of.program.0.clone(),
                session: of.session.0.clone(),
                windows: of
                    .windows
                    .iter()
                    .map(|window| UsageWindow {
                        name: window.name.0.clone(),
                        used: small(window.used_percent.0).saturating_mul(HUNDREDTHS),
                        resets_at: window.resets_at.0.as_deref().and_then(rfc3339_read),
                    })
                    .collect(),
            });
        }
        Event::WatchStarted(of) => {
            *document = Some(HostDocument::Watch(Watched {
                began: at(&of.at),
                bound: big(of.limit_seconds.0),
                by: None,
                ended: None,
                own: of.by.0.is_none(),
            }));
        }
        Event::WatchFinished(of) => {
            if let Some(HostDocument::Watch(watched)) = document {
                watched.ended = Some(at(&of.at));
            }
        }
        Event::OriginAdded(of) => {
            let declaration = match &of.declaration_file.0 {
                Some(named) => Some(json::<DeclarationFile>(named, file)?.file),
                None => None,
            };
            let kept = OriginKept {
                profile: of.profile.0.clone(),
                repository: of.repository_path.0.clone(),
                address: of.address.0.clone(),
                place: PlaceId::new(of.place_path.0.clone()),
                source: of.source.0.clone(),
                kind: of.kind.0.clone(),
                declaration,
                name: of.launched_name.0.clone(),
                stem: of.stem.0.clone(),
                base: of.base.0.clone(),
                priority: of.priority.0,
                recipients: of.recipients.iter().map(|to| to.0.clone()).collect(),
                intent: of.intent.0.clone(),
                launched_at: at(&of.at),
            };
            let notes = part!(document, Notes);
            notes.origins.insert(of.origin.0.clone(), kept);
        }
        Event::NotesRead(of) => {
            let read = NotesRead {
                position: of.position.0.map(big),
                unread: of.unread_words.0.clone(),
                read_at: at(&of.at),
            };
            let notes = part!(document, Notes);
            notes.reads.insert(of.profile.0.clone(), read);
        }
        Event::NotesLaunchOwed(of) => {
            let sent = json::<NotesFile>(&of.notes_file.0, file)?;
            part!(document, Notes).launches.push(NotesLaunch {
                entry: big(of.entry.0),
                person: of.person.0.clone(),
                at: sent.at,
                origin: of.origin.0.clone(),
                name: of.name.0.clone(),
                notes: sent.notes,
                refused: None,
            });
        }
        Event::NotesLaunchEnded(of) => {
            let launches = &mut part!(document, Notes).launches;
            let ended = |launch: &NotesLaunch| {
                launch.entry == big(of.entry.0) && launch.origin == of.origin.0
            };
            match &of.refused_words.0 {
                None => launches.retain(|launch| !ended(launch)),
                Some(words) => {
                    for launch in launches.iter_mut().filter(|launch| ended(launch)) {
                        launch.refused = Some(words.clone());
                    }
                }
            }
        }
        Event::StreamPaused(of) => {
            let controls = part!(document, Controls);
            did(
                controls,
                StreamAct::Pause,
                &of.drive_id,
                &of.stream,
                &of.control,
                &of.at,
            );
        }
        Event::StreamDrained(of) => {
            let controls = part!(document, Controls);
            did(
                controls,
                StreamAct::Drain,
                &of.drive_id,
                &of.stream,
                &of.control,
                &of.at,
            );
        }
        Event::StreamResumed(of) => {
            let controls = part!(document, Controls);
            did(
                controls,
                StreamAct::Resume,
                &of.drive_id,
                &of.stream,
                &of.control,
                &of.at,
            );
        }
        Event::BranchKept(of) => {
            *document = Some(HostDocument::Kept(KeptBranch {
                kind: of.kind.0.clone(),
                name: of.name.0.clone(),
                head: Revision::new(of.head.0.clone()),
                kept_at: at(&of.at),
            }));
        }
        Event::BranchReleased(_) => *document = None,
        _ => {}
    }
    Ok(())
}

/// What a live control asks of a stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamAct {
    Pause,
    Drain,
    Resume,
}

/// Does the control `control` on `controls` at `time`: it sets the marks of
/// the stream, where a mark that stands keeps its first control and time,
/// and records the control with its words.
fn did(
    controls: &mut DriveControls,
    act: StreamAct,
    drive: &v1::Name,
    stream: &v1::Name,
    control: &v1::ControlId,
    time: &v1::Time,
) {
    let marks = controls.streams.entry(stream.0.clone()).or_default();
    let words = control_words(act, &drive.0, &stream.0, marks);
    let mark = ControlMark {
        control: control.0.clone(),
        at: at(time),
    };
    match act {
        StreamAct::Pause => {
            marks.paused.get_or_insert(mark);
        }
        StreamAct::Drain => {
            marks.draining.get_or_insert(mark);
        }
        StreamAct::Resume => *marks = StreamMarks::default(),
    }
    controls.streams.retain(|_, marks| !marks.is_empty());
    controls.done.push(ControlDone {
        id: control.0.clone(),
        words,
    });
}

/// The words of a control that does `act` on the stream `stream` for the
/// places of `drive`, where the stream holds `marks` before it. No event
/// holds them, since the act and the marks give them.
pub fn control_words(act: StreamAct, drive: &str, stream: &str, marks: &StreamMarks) -> String {
    match (act, &marks.paused, &marks.draining) {
        (StreamAct::Pause, Some(paused), _) => format!(
            "the stream {stream} was paused already for the drive {drive}'s places on this host, by the live control {} at {}, so nothing changed",
            paused.control,
            rfc3339_of(paused.at)
        ),
        (StreamAct::Pause, None, _) => format!(
            "the stream {stream} is paused for the drive {drive}'s places on this host: none of their agents starts in it until it is resumed, and those running run on"
        ),
        (StreamAct::Drain, _, Some(draining)) => format!(
            "the stream {stream} drains already for the drive {drive}'s places on this host, by the live control {} at {}, so nothing changed",
            draining.control,
            rfc3339_of(draining.at)
        ),
        (StreamAct::Drain, _, None) => format!(
            "the stream {stream} drains for the drive {drive}'s places on this host: it takes no new place of the drive, and those in it run on to their end"
        ),
        (StreamAct::Resume, None, None) => format!(
            "the stream {stream} was neither paused nor draining for the drive {drive}'s places on this host, so nothing changed"
        ),
        (StreamAct::Resume, ..) => format!(
            "the stream {stream} is resumed for the drive {drive}'s places on this host: it is neither paused nor draining"
        ),
    }
}

/// The act and the stream that `words` of [`control_words`] say.
fn act_in(words: &str) -> Option<(StreamAct, &str)> {
    let rest = words.strip_prefix("the stream ")?;
    [
        (" is paused for the drive ", StreamAct::Pause),
        (" was paused already for the drive ", StreamAct::Pause),
        (" drains for the drive ", StreamAct::Drain),
        (" drains already for the drive ", StreamAct::Drain),
        (" is resumed for the drive ", StreamAct::Resume),
        (
            " was neither paused nor draining for the drive ",
            StreamAct::Resume,
        ),
    ]
    .into_iter()
    .find_map(|(says, act)| Some((act, rest.split_once(says)?.0)))
}

/// What a change of a document is given beside the documents.
#[derive(Clone, Debug, Default)]
pub struct Given {
    pub now: Seconds,
    /// The id of what caused the change.
    pub cause: String,
    /// The program of the start that reported an account's reading, where
    /// the change can hold a new one.
    pub program: Option<String>,
    /// What no event may name of this computer: the home folder of its
    /// user, and each live start's secret.
    pub known: Known,
}

/// What makes a change: the texts to keep as files, each before the events
/// that name it, and the events in order.
#[derive(Clone, Debug, Default)]
pub struct Changes {
    pub files: Vec<String>,
    pub events: Vec<Event>,
}

/// The events that make `next` of the document under `key`, none where
/// nothing changed that an event says. `said` is the document as the events
/// make it, and `was` as it stands, with what no event says. Or which facts
/// of `next` no event gives, and nothing is to be written.
pub fn changes(
    key: &HostKey,
    said: Option<&HostDocument>,
    was: Option<&HostDocument>,
    next: Option<&HostDocument>,
    given: &Given,
    file: Files,
) -> Result<Changes, String> {
    let mut change = Change {
        told: said.cloned(),
        next,
        given,
        file,
        whole: whole_words(said, was),
        changes: Changes::default(),
    };
    match (key, next) {
        (HostKey::Account { pool, account }, Some(HostDocument::Account(next))) => {
            change.account(pool, account, next)?;
        }
        (HostKey::Watch, Some(HostDocument::Watch(next))) => change.watch(was, next)?,
        (HostKey::Notes { drive }, Some(HostDocument::Notes(next))) => change.notes(drive, next)?,
        (HostKey::Controls { drive }, Some(HostDocument::Controls(next))) => {
            change.controls(drive, next)?;
        }
        (HostKey::Kept { repository, branch }, Some(HostDocument::Kept(next))) => {
            change.kept(repository, branch, next)?;
        }
        (HostKey::Kept { repository, branch }, None) if said.is_some() => {
            let event = v1::BranchReleased {
                at: rfc3339_of(given.now).into(),
                branch: branch.clone().into(),
                cause: given.cause.clone().into(),
                repository_path: repository.clone().into(),
            };
            change.write(event.into())?;
        }
        _ => {}
    }
    match differences(change.known().as_ref(), next) {
        differ if differ.is_empty() => Ok(change.changes),
        differ => Err(format!(
            "no event says what the change of {key} makes of {}",
            differ.join(", ")
        )),
    }
}

/// The process of a command of flume's named `<pid>@<start>`; none where its
/// start is no time, as on a host that counts it in ticks since its boot.
fn process_named(command: &str) -> Option<v1::ProcessOrNoneInner> {
    let (pid, started) = command.split_once('@')?;
    let (seconds, _) = started.split_once('.')?;
    Some(v1::ProcessOrNoneInner {
        pid: pid.parse::<i64>().ok()?.into(),
        started_at: rfc3339_of(seconds.parse().ok()?).into(),
    })
}

/// A change as its events are written.
struct Change<'a> {
    /// The document as the events make it, those of the change among them.
    told: Option<HostDocument>,
    next: Option<&'a HostDocument>,
    given: &'a Given,
    file: Files<'a>,
    /// Words as an event holds them, each with the whole that they are of.
    whole: Vec<(String, String)>,
    changes: Changes,
}

impl Change<'_> {
    /// The document as the events make it, with what no event says of the
    /// next one.
    fn known(&self) -> Option<HostDocument> {
        let mut known = self.told.clone();
        let of = |held: &str, whole: &str| {
            let mut pairs = self.whole.iter();
            pairs.any(|(cleaned, said)| (&**cleaned, &**said) == (held, whole))
                || clean(whole, &self.given.known).words == held
        };
        unsaid(self.next, &mut known, &of);
        known
    }

    /// `words` as an event of the computer's own store holds them.
    fn fit(&mut self, words: &str) -> String {
        let held = clean(words, &self.given.known).words;
        self.whole.push((held.clone(), words.to_string()));
        held
    }

    /// Adds `event`, held to its schema.
    fn write(&mut self, event: Event) -> Result<(), String> {
        event.check().map_err(|refused| refused.to_string())?;
        let (new, stands) = (&self.changes.files, self.file);
        let file = |named: &str| match new.iter().find(|text| fingerprint(text) == named) {
            Some(text) => Ok(text.clone()),
            None => stands(named),
        };
        take(&mut self.told, &event, &file)?;
        self.changes.events.push(event);
        Ok(())
    }

    /// Adds the file that holds `of`, and gives its fingerprint.
    fn json(&mut self, of: &impl Serialize) -> Result<String, String> {
        let text = serde_json::to_string(of).map_err(|error| error.to_string())?;
        let named = fingerprint(&text);
        self.changes.files.push(text);
        Ok(named)
    }

    fn cause(&self) -> v1::CauseId {
        self.given.cause.clone().into()
    }

    fn account(&mut self, pool: &str, account: &str, next: &AccountDocument) -> Result<(), String> {
        let told = match self.known() {
            Some(HostDocument::Account(told)) => told,
            _ => AccountDocument::default(),
        };
        if let Some(spent) = next.spent.as_ref().filter(|_| told.spent != next.spent) {
            let event = v1::AccountSpent {
                account: account.to_string().into(),
                again: spent.again.into(),
                at: rfc3339_of(spent.recorded_at).into(),
                cause: self.cause(),
                pool: pool.to_string().into(),
                reset_source: match (spent.unread, &spent.window) {
                    (true, _) => v1::ResetSource::Guess,
                    (false, Some(_)) => v1::ResetSource::UsageReading,
                    (false, None) => v1::ResetSource::Program,
                },
                until_at: rfc3339_of(spent.until).into(),
                window: spent.window.clone().into(),
                words: spent.words.as_deref().map(|of| self.fit(of)).into(),
            };
            self.write(event.into())?;
        }
        if let Some(reading) = next
            .reading
            .as_ref()
            .filter(|_| told.reading != next.reading)
        {
            let program = self.given.program.clone().ok_or_else(|| {
                format!(
                    "no start of this computer is {}, so nothing says which program reported the reading of the account {pool}/{account}",
                    reading.agent
                )
            })?;
            let window = |of: &UsageWindow| v1::UsageWindow {
                name: of.name.clone().into(),
                resets_at: of.resets_at.map(rfc3339_of).into(),
                used_percent: i64::from(of.used / HUNDREDTHS).into(),
            };
            let event = v1::AccountRead {
                account: account.to_string().into(),
                at: rfc3339_of(self.given.now).into(),
                cause: self.cause(),
                pool: pool.to_string().into(),
                program: program.into(),
                session: reading.session.clone().into(),
                taken_at: rfc3339_of(reading.taken_at).into(),
                windows: reading.windows.iter().map(window).collect(),
            };
            self.write(event.into())?;
        }
        Ok(())
    }

    /// A watch that names its process is one watch while that process keeps
    /// it with one bound, however many settles it runs. A caller's names its
    /// process and has no end here. flume's own names none, and has its end
    /// where the process says that it keeps it no more: a watch of its own
    /// that ended and names no process says that. One that never named any is
    /// written as it begins and ends.
    fn watch(&mut self, was: Option<&HostDocument>, next: &Watched) -> Result<(), String> {
        fn watch(of: Option<&HostDocument>) -> Option<&Watched> {
            match of {
                Some(HostDocument::Watch(of)) => Some(of),
                _ => None,
            }
        }
        let was = watch(was);
        let goes_on = match &next.by {
            Some(_) => was.is_some_and(|was| {
                (&was.by, was.own, was.bound) == (&next.by, next.own, next.bound)
            }),
            None => {
                let kept = was.is_some_and(|was| was.own && was.by.is_some());
                let begins_anew = |told: &Watched| told.ended.is_some() && next.ended.is_none();
                (kept && next.own && next.ended.is_some())
                    || watch(self.told.as_ref()).is_some_and(|told| {
                        (told.began, told.bound, told.own) == (next.began, next.bound, next.own)
                            && !begins_anew(told)
                    })
            }
        };
        if !goes_on {
            let by = next.by.as_deref().filter(|_| !next.own);
            let event = v1::WatchStarted {
                at: rfc3339_of(next.began).into(),
                by: v1::ProcessOrNone(by.and_then(process_named)),
                cause: self.cause(),
                limit_seconds: whole(next.bound).into(),
            };
            self.write(event.into())?;
        }
        let told = watch(self.told.as_ref()).and_then(|told| told.ended);
        let ends = next.own && next.by.is_none() && told != next.ended;
        if let Some(ended) = next.ended.filter(|_| ends) {
            let event = v1::WatchFinished {
                at: rfc3339_of(ended).into(),
                cause: self.cause(),
            };
            self.write(event.into())?;
        }
        Ok(())
    }

    /// The launches owed go before the read that found them, and all of
    /// them are one write.
    fn notes(&mut self, drive: &str, next: &DriveNotes) -> Result<(), String> {
        let told = match self.known() {
            Some(HostDocument::Notes(told)) => told,
            _ => DriveNotes::default(),
        };
        for (origin, kept) in &next.origins {
            if told.origins.get(origin) != Some(kept) {
                self.origin(drive, origin, kept)?;
            }
        }
        let same = |one: &NotesLaunch, other: &NotesLaunch| {
            (one.entry, &one.origin) == (other.entry, &other.origin)
        };
        for owed in &told.launches {
            if !next.launches.iter().any(|launch| same(launch, owed)) {
                self.launch_ended(drive, owed, None)?;
            }
        }
        for launch in &next.launches {
            let stands = told.launches.iter().find(|owed| same(owed, launch));
            if stands.is_none() {
                let notes_file = self.json(&NotesFile {
                    at: launch.at,
                    notes: launch.notes.clone(),
                })?;
                let event = v1::NotesLaunchOwed {
                    at: rfc3339_of(self.given.now).into(),
                    cause: self.cause(),
                    drive_id: drive.to_string().into(),
                    entry: whole(launch.entry).into(),
                    name: launch.name.clone().into(),
                    notes_file: notes_file.into(),
                    origin: launch.origin.clone().into(),
                    person: launch.person.clone().into(),
                };
                self.write(event.into())?;
            }
            let refused = stands.and_then(|owed| owed.refused.as_ref());
            if let Some(words) = launch
                .refused
                .as_ref()
                .filter(|words| refused != Some(*words))
            {
                self.launch_ended(drive, launch, Some(words))?;
            }
        }
        for (profile, read) in &next.reads {
            if told.reads.get(profile) == Some(read) {
                continue;
            }
            let event = v1::NotesRead {
                at: rfc3339_of(read.read_at).into(),
                cause: self.cause(),
                drive_id: drive.to_string().into(),
                position: read.position.map(whole).into(),
                profile: profile.clone().into(),
                unread_words: read.unread.as_deref().map(|of| self.fit(of)).into(),
            };
            self.write(event.into())?;
        }
        Ok(())
    }

    fn origin(&mut self, drive: &str, origin: &str, kept: &OriginKept) -> Result<(), String> {
        let declaration_file = match &kept.declaration {
            Some(file) => Some(self.json(&DeclarationFile { file: file.clone() })?),
            None => None,
        };
        let event = v1::OriginAdded {
            address: kept.address.clone().into(),
            at: rfc3339_of(kept.launched_at).into(),
            base: kept.base.clone().into(),
            cause: self.cause(),
            declaration_file: declaration_file.into(),
            drive_id: drive.to_string().into(),
            intent: kept.intent.clone().into(),
            kind: kept.kind.clone().into(),
            launched_name: kept.name.clone().into(),
            origin: origin.to_string().into(),
            place_path: kept.place.0.clone().into(),
            priority: kept.priority.into(),
            profile: kept.profile.clone().into(),
            recipients: kept.recipients.iter().map(|to| to.clone().into()).collect(),
            repository_path: kept.repository.clone().into(),
            source: kept.source.clone().into(),
            stem: kept.stem.clone().into(),
        };
        self.write(event.into())
    }

    fn launch_ended(
        &mut self,
        drive: &str,
        launch: &NotesLaunch,
        refused: Option<&String>,
    ) -> Result<(), String> {
        let event = v1::NotesLaunchEnded {
            at: rfc3339_of(self.given.now).into(),
            cause: self.cause(),
            drive_id: drive.to_string().into(),
            entry: whole(launch.entry).into(),
            name: launch.name.clone().into(),
            origin: launch.origin.clone().into(),
            refused_words: refused.map(|words| self.fit(words)).into(),
        };
        self.write(event.into())
    }

    /// Each control done, in order, by the act and the stream that its words
    /// say, then each mark that stands with no record of its control.
    fn controls(&mut self, drive: &str, next: &DriveControls) -> Result<(), String> {
        let told = match &self.told {
            Some(HostDocument::Controls(told)) => told.clone(),
            _ => DriveControls::default(),
        };
        let mark_of = |id: &str| {
            let marks = next.streams.values();
            let mut marks = marks.flat_map(|marks| [&marks.paused, &marks.draining]);
            marks.find_map(|mark| mark.as_ref().filter(|mark| mark.control == id))
        };
        for done in next
            .done
            .iter()
            .filter(|done| told.done_of(&done.id).is_none())
        {
            // A control that set no mark is done in this turn.
            if let Some((act, stream)) = act_in(&done.words) {
                let at = mark_of(&done.id).map_or(self.given.now, |mark| mark.at);
                self.control(act, drive, stream, &done.id, at)?;
            }
        }
        for (stream, marks) in &next.streams {
            for (act, mark) in [
                (StreamAct::Pause, &marks.paused),
                (StreamAct::Drain, &marks.draining),
            ] {
                let told = match &self.told {
                    Some(HostDocument::Controls(told)) => told.marks(stream),
                    _ => None,
                };
                let stands = told.and_then(|told| match act {
                    StreamAct::Pause => told.paused.as_ref(),
                    _ => told.draining.as_ref(),
                });
                if let Some(mark) = mark.as_ref().filter(|_| stands.is_none()) {
                    self.control(act, drive, stream, &mark.control, mark.at)?;
                }
            }
        }
        Ok(())
    }

    fn control(
        &mut self,
        act: StreamAct,
        drive: &str,
        stream: &str,
        control: &str,
        at: Seconds,
    ) -> Result<(), String> {
        let (at, cause) = (rfc3339_of(at).into(), self.cause());
        let control = control.to_string().into();
        let (drive, stream) = (drive.to_string().into(), stream.to_string().into());
        let event: Event = match act {
            StreamAct::Pause => v1::StreamPaused {
                at,
                cause,
                control,
                drive_id: drive,
                stream,
            }
            .into(),
            StreamAct::Drain => v1::StreamDrained {
                at,
                cause,
                control,
                drive_id: drive,
                stream,
            }
            .into(),
            StreamAct::Resume => v1::StreamResumed {
                at,
                cause,
                control,
                drive_id: drive,
                stream,
            }
            .into(),
        };
        self.write(event)
    }

    fn kept(&mut self, repository: &str, branch: &str, next: &KeptBranch) -> Result<(), String> {
        if self.known().as_ref() == self.next {
            return Ok(());
        }
        let event = v1::BranchKept {
            at: rfc3339_of(next.kept_at).into(),
            branch: branch.to_string().into(),
            cause: self.cause(),
            head: next.head.0.clone().into(),
            kind: next.kind.clone().into(),
            name: next.name.clone().into(),
            repository_path: repository.to_string().into(),
        };
        self.write(event.into())
    }
}

/// Copies to `told`, a document built from events, each fact of `next` that
/// no event says, where what it belongs to stands in both. A process keeps
/// these facts while it runs:
///
/// - the part of a window's use under one percent, which every threshold,
///   a whole percentage, reads the same without, and the identity of the
///   agent that reported a reading, where the event names its program;
/// - the whole of words that an event holds cleaned or cut;
/// - when the notes of a drive were last read, where the read gave nothing
///   new;
/// - the process of a watch that names one, and its settles' times, the last
///   one's where the watch ended, since a flume host that starts begins a
///   watch of its own;
/// - that the record of a live control was let go of, which the drive's
///   store says again by the control's answer.
///
/// `of` tells whether its first words, an event's, are what an event holds
/// of its second.
fn unsaid(
    next: Option<&HostDocument>,
    told: &mut Option<HostDocument>,
    of: &dyn Fn(&str, &str) -> bool,
) {
    let words = |next: Option<&String>, told: &mut Option<String>| {
        if let (Some(next), Some(told)) = (next, told) {
            if of(told, next) {
                told.clone_from(next);
            }
        }
    };
    let Some(next) = next else {
        if matches!(told, Some(HostDocument::Controls(controls)) if controls.streams.is_empty()) {
            *told = None;
        }
        return;
    };
    match (next, told) {
        (HostDocument::Account(next), Some(HostDocument::Account(told))) => {
            if let (Some(next), Some(told)) = (&next.spent, &mut told.spent) {
                words(next.words.as_ref(), &mut told.words);
            }
            if let (Some(next), Some(told)) = (&next.reading, &mut told.reading) {
                let same = |(next, told): (&UsageWindow, &UsageWindow)| {
                    (&next.name, next.resets_at, next.used / HUNDREDTHS)
                        == (&told.name, told.resets_at, told.used / HUNDREDTHS)
                };
                if (next.taken_at, &next.session) == (told.taken_at, &told.session)
                    && next.windows.len() == told.windows.len()
                    && next.windows.iter().zip(&told.windows).all(same)
                {
                    told.clone_from(next);
                }
            }
        }
        (HostDocument::Watch(next), Some(HostDocument::Watch(told))) => {
            let over = next.ended.is_some() && next.ended == told.ended;
            if next.by.is_some() && next.bound == told.bound {
                told.clone_from(next);
            } else if over && told.began < next.began {
                told.began = next.began;
            }
        }
        (HostDocument::Notes(next), Some(HostDocument::Notes(told))) => {
            for (profile, told) in &mut told.reads {
                let Some(next) = next.reads.get(profile) else {
                    continue;
                };
                words(next.unread.as_ref(), &mut told.unread);
                if (next.position, &next.unread) == (told.position, &told.unread) {
                    told.read_at = next.read_at;
                }
            }
            for told in &mut told.launches {
                let mut launches = next.launches.iter();
                let next =
                    launches.find(|next| (next.entry, &next.origin) == (told.entry, &told.origin));
                words(
                    next.and_then(|next| next.refused.as_ref()),
                    &mut told.refused,
                );
            }
        }
        (HostDocument::Controls(next), Some(HostDocument::Controls(told))) => {
            told.done.retain(|done| next.done_of(&done.id).is_some());
        }
        _ => {}
    }
}

/// Each words of `said` that an event holds, with those of `was` that stand
/// in their place whole. What the computer knows can differ since the event
/// was written, so the whole is not cleaned again to find it.
fn whole_words(said: Option<&HostDocument>, was: Option<&HostDocument>) -> Vec<(String, String)> {
    let mut whole = vec![];
    let mut add = |said: &Option<String>, was: &Option<String>| {
        if let (Some(said), Some(was)) = (said, was) {
            whole.push((said.clone(), was.clone()));
        }
    };
    match (said, was) {
        (Some(HostDocument::Account(said)), Some(HostDocument::Account(was))) => {
            if let (Some(said), Some(was)) = (&said.spent, &was.spent) {
                add(&said.words, &was.words);
            }
        }
        (Some(HostDocument::Notes(said)), Some(HostDocument::Notes(was))) => {
            for (profile, said) in &said.reads {
                if let Some(was) = was.reads.get(profile) {
                    add(&said.unread, &was.unread);
                }
            }
            for said in &said.launches {
                let mut launches = was.launches.iter();
                if let Some(was) =
                    launches.find(|was| (was.entry, &was.origin) == (said.entry, &said.origin))
                {
                    add(&said.refused, &was.refused);
                }
            }
        }
        _ => {}
    }
    whole
}

/// The path of each fact in which `told` is not `next`.
fn differences(told: Option<&HostDocument>, next: Option<&HostDocument>) -> Vec<String> {
    if told == next {
        return vec![];
    }
    let json = |of: Option<&HostDocument>| serde_json::to_value(of).unwrap_or_default();
    let mut found = vec![];
    differ("", &json(told), &json(next), &mut found);
    if found.is_empty() {
        found.push("a fact that its document leaves out".to_string());
    }
    found
}

fn differ(path: &str, told: &serde_json::Value, next: &serde_json::Value, found: &mut Vec<String>) {
    use serde_json::Value::{Array, Null, Object};
    let under = |key: &str| match path {
        "" => key.to_string(),
        path => format!("{path}.{key}"),
    };
    match (told, next) {
        (told, next) if told == next => {}
        (Object(told), Object(next)) => {
            let keys: std::collections::BTreeSet<&String> =
                told.keys().chain(next.keys()).collect();
            for key in keys {
                let (told, next) = (told.get(key), next.get(key));
                differ(
                    &under(key),
                    told.unwrap_or(&Null),
                    next.unwrap_or(&Null),
                    found,
                );
            }
        }
        (Array(told), Array(next)) if told.len() == next.len() => {
            for (at, (told, next)) in told.iter().zip(next).enumerate() {
                differ(&under(&at.to_string()), told, next, found);
            }
        }
        _ if path.is_empty() => found.push("the whole document".to_string()),
        _ => found.push(path.to_string()),
    }
}

/// The computer's documents as one process holds them: each built from the
/// events of the computer's own store that belong to it, with what no event
/// says of it, and the times of each recipient's notices, which no store
/// holds. After a restart one notice may come twice. flume host's one
/// memory, which it gives every engine that it builds, or an engine's own.
/// One lock holds every key from a write's read to its commit.
#[derive(Default)]
pub struct Documents {
    every: Mutex<Every>,
}

#[derive(Default)]
struct Every {
    /// The number of the last event taken from the store.
    read: u64,
    keys: BTreeMap<HostKey, Folded>,
}

/// One document: as its events make it, and as it stands.
#[derive(Default)]
struct Folded {
    /// How many events belong to it.
    events: u64,
    /// How many writes of it changed what no event says alone.
    moves: u64,
    said: Option<HostDocument>,
    /// The document as this process last wrote it, while no event of
    /// another writer follows.
    stands: Option<Option<HostDocument>>,
    /// Its events that wait for a file that could not be read, the first
    /// with why.
    waiting: VecDeque<Event>,
}

impl Folded {
    /// The document as it stands, with its version, which every write that
    /// changes anything moves on.
    fn versioned(&self) -> Option<HostVersioned> {
        let document = self.stands.as_ref().unwrap_or(&self.said).clone()?;
        Some(HostVersioned {
            version: self.version(),
            document,
        })
    }

    fn version(&self) -> u64 {
        self.events + self.moves
    }

    /// Takes each event that waits, in order. Or why a file that one names
    /// cannot be read, and it waits on with those after it.
    fn whole(&mut self, file: Files) -> Result<(), String> {
        while let Some(event) = self.waiting.front() {
            take(&mut self.said, event, file)?;
            self.waiting.pop_front();
        }
        Ok(())
    }
}

impl Every {
    /// Takes each event that the store holds past the last one taken.
    fn catch_up(&mut self, records: &dyn HostRecords) -> Result<(), String> {
        for (number, event) in records.own_records(self.read)? {
            self.read = number;
            let Some(key) = key_of(&event) else {
                continue;
            };
            let folded = self.keys.entry(key).or_default();
            folded.events += 1;
            folded.stands = None;
            folded.waiting.push_back(event);
        }
        Ok(())
    }

    /// The document under `key` as it stands now, whole.
    fn at(
        &mut self,
        records: &dyn HostRecords,
        file: Files,
        key: &HostKey,
    ) -> Result<&mut Folded, String> {
        if !matches!(key, HostKey::Notices { .. }) {
            self.catch_up(records)?;
        }
        let folded = self.keys.entry(key.clone()).or_default();
        folded.whole(file)?;
        Ok(folded)
    }
}

impl Documents {
    /// The document under `key` with its version, none where none stands. Or
    /// why the store or a file cannot be read, which is never an empty
    /// document
    /// (a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over).
    pub fn read(
        &self,
        records: &dyn HostRecords,
        store: &dyn Store,
        key: &HostKey,
    ) -> Result<Option<HostVersioned>, String> {
        let mut every = self.every.lock().unwrap_or_else(PoisonError::into_inner);
        let folded = every.at(records, &|named: &str| kept_file(store, named), key)?;
        Ok(folded.versioned())
    }

    /// Writes the events that make `next` of the document under `key`, where
    /// it still stands at the version `at`, or where none stands and `at` is
    /// none. Or why a store cannot be read or written, or which fact no
    /// event says, and nothing of the change stands. A store whose answer
    /// was lost after it took the events gives them to the next read.
    pub fn write(
        &self,
        records: &dyn HostRecords,
        store: &dyn Store,
        key: &HostKey,
        at: Option<u64>,
        next: Option<&HostDocument>,
        given: &Given,
    ) -> Result<Written, String> {
        let file = |named: &str| kept_file(store, named);
        let mut every = self.every.lock().unwrap_or_else(PoisonError::into_inner);
        let folded = every.at(records, &file, key)?;
        let was = folded.versioned();
        if was.as_ref().map(|was| was.version) != at {
            return Ok(Written::Moved);
        }
        let was = was.map(|was| was.document);
        if was.as_ref() == next {
            let version = folded.version();
            return Ok(Written::Written { version });
        }
        let changes = match key {
            HostKey::Notices { .. } => Changes::default(),
            key => changes(key, folded.said.as_ref(), was.as_ref(), next, given, &file)?,
        };
        let before = folded.events;
        let wrote = changes.events.len() as u64;
        if wrote > 0 {
            for text in &changes.files {
                materials::write(store, &folder(), text)?;
            }
            records.record(&changes.events)?;
        }
        let folded = every.at(records, &file, key)?;
        // Another writer's event that came between makes the document anew.
        if folded.events == before + wrote {
            folded.stands = Some(next.cloned());
        }
        if wrote == 0 {
            folded.moves += 1;
        }
        let version = folded.version();
        Ok(Written::Written { version })
    }
}

/// The folder of the files that the events of these documents name.
fn folder() -> PlaceId {
    PlaceId::new(HOST_STORE)
}

fn kept_file(store: &dyn Store, named: &str) -> Result<String, String> {
    materials::read(store, &folder(), named)?
        .ok_or_else(|| format!("the file {named} of this computer's own records is missing"))
}

fn json<T: serde::de::DeserializeOwned>(named: &str, file: Files) -> Result<T, String> {
    serde_json::from_str(&file(named)?)
        .map_err(|error| format!("the file {named} of this computer's own records: {error}"))
}

/// How many hundredths of a percent one percent of a window's use is.
const HUNDREDTHS: u32 = 100;

/// The time of an event, zero where it reads as none.
fn at(time: &v1::Time) -> Seconds {
    rfc3339_read(&time.0).unwrap_or_default()
}

fn whole(n: u64) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

fn big(n: i64) -> u64 {
    u64::try_from(n).unwrap_or_default()
}

fn small(n: i64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

#[cfg(test)]
#[path = "../tests/computer.rs"]
mod tests;
