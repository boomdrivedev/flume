//! flume host doing each live control that a member asks in flume's store:
//! each control of a store that this host has not answered, read in the
//! store's settled order, done once and answered once
//! (a-live-control-is-the-clouds-on-every-host,
//! flume-host-does-each-live-control-and-each-host-answers-it,
//! flume-host-does-each-live-control-once-and-its-record-decides-the-answer).
//!
//! A control of a stream, `pause`, `drain` or `resume`, holds for the
//! places of the store's drive in that stream on this host, and each host
//! that serves the drive does it and answers it under its own id. It is
//! one compare-and-set write of the host's document of the drive's
//! controls that sets the stream's marks and records the control
//! (a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place).
//! A control of a place is taken by the host that holds the place's
//! document. A `reprioritise` is done in the write of that document that
//! changes the place's priority and records the control. A `move` is done
//! in the write of that document that gives the place the stream asked,
//! from `move` and naming the control, and records the control: the
//! place's later agents start in the new stream, and its running agent
//! stays where it opened. A move to a stream the host does not run, or one
//! that drains for the place's drive, writes nothing and is answered not
//! done, by the one check that a launch's stream goes through
//! (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
//! The record decides the answer, after a restart too, and goes once the
//! store holds this host's answer of its control.

use crate::question_moves::Document;
use crate::{Engine, Step};
use flume_seams::*;
use std::collections::{BTreeMap, BTreeSet};

/// One run of the live controls of a store: each control answered, by its
/// id, with its answer; the words of each answer the store refused, of
/// each place it could not bring into line or read, and of each document of
/// controls it could not write; each control of a place the store does not
/// hold, the store's error, by its id with its words, which flume host
/// says once while it stands; and the id of each control left for the host
/// that holds its place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ControlsDone {
    pub answered: Vec<(String, ControlAnswerFacts)>,
    pub refused: Vec<String>,
    pub strays: Vec<(String, String)>,
    pub left: Vec<String>,
}

/// What flume host makes of one control: it leaves it for the host that
/// holds its place, says it as the store's error, cannot read what it
/// needs, or answers it, done or not, with what flume says of it.
enum Outcome {
    Left,
    Stray(String),
    Unread(String),
    Answered { done: bool, words: String },
}

fn done(words: String) -> Outcome {
    Outcome::Answered { done: true, words }
}

fn not_done(words: String) -> Outcome {
    Outcome::Answered { done: false, words }
}

/// How many times a write of a drive's controls reads them again where
/// their version moved.
const TRIES: usize = 8;

/// The key of the host's document of the live controls of `drive`.
fn controls_key(drive: &str) -> HostKey {
    HostKey::Controls {
        drive: drive.to_string(),
    }
}

/// The place of `held` as a live control's words name it: by its id in
/// flume's store, as the control names it, else by its name.
pub(crate) fn place_named(held: &HeldState) -> String {
    held.trace
        .as_ref()
        .map_or_else(|| held.place.name.clone(), |trace| trace.trace.clone())
}

/// The record of the live control `id` that the place of `held` holds.
pub(crate) fn recorded<'a>(held: &'a HeldState, id: &str) -> Option<&'a ControlDone> {
    held.done_controls.iter().find(|done| done.id == id)
}

impl Engine {
    /// The live controls of `drive` on this host, none read as empty.
    pub(crate) fn drive_controls(&self, drive: &str) -> DriveControls {
        match self
            .store
            .read_host(&controls_key(drive))
            .map(|read| read.document)
        {
            Some(HostDocument::Controls(controls)) => controls,
            _ => DriveControls::default(),
        }
    }

    /// The live controls on this host of the host's own drive, each drive
    /// it is attached to and each drive of a place of `held`, by the
    /// drive's id: those whose document holds a mark or a record.
    pub(crate) fn controls_on_host<'a>(
        &self,
        held: impl IntoIterator<Item = &'a HeldState>,
    ) -> BTreeMap<String, DriveControls> {
        let mut drives: BTreeSet<String> = BTreeSet::from([crate::drive::LOCAL_DRIVE.to_string()]);
        drives.extend(
            self.host
                .attached_drives()
                .into_iter()
                .map(|drive| drive.id),
        );
        drives.extend(
            held.into_iter()
                .map(|held| crate::drive::drive_of(&held.place).to_string()),
        );
        drives
            .into_iter()
            .map(|drive| {
                let controls = self.drive_controls(&drive);
                (drive, controls)
            })
            .filter(|(_, controls)| *controls != DriveControls::default())
            .collect()
    }

    /// Reads `drive`'s controls, none read as empty, lets `decide` change
    /// them, and writes them whole by compare-and-set at the version read,
    /// reading them again where it moved; a document left with neither mark
    /// nor record is removed. None where it moved each time.
    fn update_controls<T>(
        &self,
        drive: &str,
        mut decide: impl FnMut(&mut DriveControls) -> Step<T>,
    ) -> Option<T> {
        let key = controls_key(drive);
        for _ in 0..TRIES {
            let read = self.store.read_host(&key);
            let at = read.as_ref().map(|read| read.version);
            let mut controls = match read.map(|read| read.document) {
                Some(HostDocument::Controls(controls)) => controls,
                _ => DriveControls::default(),
            };
            match decide(&mut controls) {
                Step::Keep(answer) => return Some(answer),
                Step::Write(answer) => {
                    controls.streams.retain(|_, marks| !marks.is_empty());
                    let next = (controls != DriveControls::default())
                        .then_some(HostDocument::Controls(controls));
                    if at.is_none() && next.is_none() {
                        return Some(answer);
                    }
                    if let Written::Written { .. } = self.store.write_host(&key, at, next.as_ref())
                    {
                        return Some(answer);
                    }
                }
            }
        }
        self.log(&format!(
            "the live controls of the drive {drive} were not written: their version moved {TRIES} times"
        ));
        None
    }

    /// Lets go of the record of the live control `id` on `held`'s place. A
    /// place whose work is over, its records gone, is settled, so its tidy,
    /// or the document a tidy kept, goes on.
    fn let_go_control(&self, held: &HeldState, id: &str) {
        let place = &held.place.id;
        let changed = self.update(place, |held| {
            if recorded(held, id).is_none() {
                return Step::Keep(None);
            }
            held.done_controls.retain(|done| done.id != id);
            Step::Write(Some((
                held.done_controls.is_empty() && held.done_moves.is_empty(),
                held.phase.clone(),
            )))
        });
        if let Some(Some((true, phase))) = changed {
            if phase != Phase::Live {
                self.settle_place(place);
            }
        }
    }

    /// Does each live control that flume's store of the drive `of` holds
    /// and this host, by its id `host` for the drive, has not answered, one
    /// at a time in the store's settled order, this host's documents of
    /// that drive's places read once for the run. It first lets go of each
    /// record whose control the store holds this host's answer of. A
    /// control that a record holds is answered done with the record's
    /// words, and done no more. A control of a stream is done by one write
    /// of the drive's controls, and answered not done, naming the stream,
    /// where the host runs no such stream. A reprioritise is done by the act
    /// that changes the place's priority, and a move by the act that gives
    /// the place its stream, answered not done where the host does not run
    /// the stream or it drains for the place's drive
    /// (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
    /// A control of a place
    /// is left for the host that holds the place where the store holds it
    /// live and this host holds no document of it, answered not done where
    /// the place's
    /// work is over, and said as the store's error where the store holds no
    /// such place. Before a place's control is answered, its place alone is
    /// brought into line. Each answer is `LiveControlAnswered` under
    /// `host`. It answers each control answered, the words of each answer
    /// the store refused and of each place it could not read or bring into
    /// line, each stray and each control left; or why the store's controls
    /// cannot be read
    /// (flume-host-does-each-live-control-and-each-host-answers-it,
    /// flume-host-does-each-live-control-once-and-its-record-decides-the-answer).
    pub fn answer_controls(&self, of: &str, host: Option<&str>) -> Result<ControlsDone, String> {
        let drive = &*self.drives.store(of);
        let unread = |why: String| format!("flume's store {} cannot be read: {why}", drive.id());
        let controls = drive.controls().map_err(unread)?;
        let documents = self.documents_by_store_id(of);
        let answered_here: BTreeSet<&str> = controls
            .iter()
            .filter(|control| control.answer_of(host).is_some())
            .map(|control| control.id.as_str())
            .collect();
        self.let_go_answered(of, &documents, &answered_here);
        let mut done = ControlsDone::default();
        for control in controls
            .iter()
            .filter(|control| !control.answered_for(host))
        {
            let outcome = match control.act.place() {
                None => self.stream_control(of, control),
                Some(place) => self.place_control(drive, place, control, &documents),
            };
            let (done_it, words) = match outcome {
                Outcome::Left => {
                    done.left.push(control.id.clone());
                    continue;
                }
                Outcome::Stray(words) => {
                    done.strays.push((control.id.clone(), words));
                    continue;
                }
                Outcome::Unread(words) => {
                    done.refused.push(words);
                    continue;
                }
                Outcome::Answered { done, words } => (done, words),
            };
            let answer = ControlAnswerFacts {
                done: done_it,
                words: Some(words),
                host: host.map(str::to_string),
                at: rfc3339_of(self.host.now()),
            };
            match crate::machine::writer::write(drive, &[control.answered_event(&answer)]) {
                Ok(_) => {
                    if done_it {
                        let answered = BTreeSet::from([control.id.as_str()]);
                        self.let_go_answered(of, &documents, &answered);
                    }
                    done.answered.push((control.id.clone(), answer));
                }
                Err(why) => done.refused.push(format!(
                    "flume's store {} refused the answer of the live control {}: {why}",
                    drive.id(),
                    control.id
                )),
            }
        }
        Ok(done)
    }

    /// Lets go of each record of a live control in `answered`, whose answer
    /// by this host the store holds: of a stream's control in the drive
    /// `of`'s controls, and of a place's control in the documents of the
    /// drive's places.
    fn let_go_answered(
        &self,
        of: &str,
        documents: &BTreeMap<String, Document>,
        answered: &BTreeSet<&str>,
    ) {
        let held_any = self
            .drive_controls(of)
            .done
            .iter()
            .any(|done| answered.contains(done.id.as_str()));
        if held_any {
            self.update_controls(of, |controls| {
                controls
                    .done
                    .retain(|done| !answered.contains(done.id.as_str()));
                Step::Write(())
            });
        }
        for document in documents.values() {
            let Some(held) = self.store.read(&document.place).map(|read| read.state) else {
                continue;
            };
            for record in &held.done_controls {
                if answered.contains(record.id.as_str()) {
                    self.let_go_control(&held, &record.id);
                }
            }
        }
    }

    /// What flume host makes of `control`, a control of a stream of the
    /// drive `of`: answered done with its record's words where the drive's
    /// controls record it; not done, naming the stream, where the host runs
    /// no such stream; and otherwise done by one write of the drive's
    /// controls that sets the stream's marks and records the control.
    /// `pause` marks the stream paused and `drain` draining, each leaving
    /// the other mark as it stands, and `resume` ends both. A control that
    /// finds its stream as it asks is done, its words saying that nothing
    /// changed, and the mark keeps its first control and time
    /// (a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place).
    fn stream_control(&self, of: &str, control: &ControlFacts) -> Outcome {
        let Some(stream) = control.act.stream() else {
            return not_done(format!("the live control {} names no stream", control.id));
        };
        let act = control.act.word();
        let runs = self.host_streams().contains_key(stream);
        let now = self.host.now();
        let written = self.update_controls(of, |controls| {
            if let Some(record) = controls.done_of(&control.id) {
                return Step::Keep(done(record.words.clone()));
            }
            if !runs {
                return Step::Keep(not_done(format!(
                    "flume host runs no stream {stream}, so it cannot {act} it for the drive {of}'s places"
                )));
            }
            let marks = controls.streams.entry(stream.to_string()).or_default();
            let mark = || ControlMark {
                control: control.id.clone(),
                at: now,
            };
            let words = match &control.act {
                ControlActFacts::Pause { .. } => match &marks.paused {
                    Some(paused) => format!(
                        "the stream {stream} was paused already for the drive {of}'s places on this host, by the live control {} at {}, so nothing changed",
                        paused.control,
                        rfc3339_of(paused.at)
                    ),
                    None => {
                        marks.paused = Some(mark());
                        format!(
                            "the stream {stream} is paused for the drive {of}'s places on this host: none of their agents starts in it until it is resumed, and those running run on"
                        )
                    }
                },
                ControlActFacts::Drain { .. } => match &marks.draining {
                    Some(draining) => format!(
                        "the stream {stream} drains already for the drive {of}'s places on this host, by the live control {} at {}, so nothing changed",
                        draining.control,
                        rfc3339_of(draining.at)
                    ),
                    None => {
                        marks.draining = Some(mark());
                        format!(
                            "the stream {stream} drains for the drive {of}'s places on this host: it takes no new place of the drive, and those in it run on to their end"
                        )
                    }
                },
                _ if marks.is_empty() => format!(
                    "the stream {stream} was neither paused nor draining for the drive {of}'s places on this host, so nothing changed"
                ),
                _ => {
                    *marks = StreamMarks::default();
                    format!(
                        "the stream {stream} is resumed for the drive {of}'s places on this host: it is neither paused nor draining"
                    )
                }
            };
            controls.done.push(ControlDone {
                id: control.id.clone(),
                words: words.clone(),
            });
            Step::Write(done(words))
        });
        written.unwrap_or_else(|| {
            Outcome::Unread(format!(
                "the live controls of the drive {of} were not written: their version moved, so the live control {} waits for the next run",
                control.id
            ))
        })
    }

    /// What flume host makes of `control`, a control of the place `place`
    /// in `drive`'s store, of which this host holds `documents`: answered
    /// done with its record's words where the place's document records it;
    /// said as the store's error where the store holds no such place; not
    /// done where the place's work is over; left for the host that holds
    /// the place where this host holds no document of it; and otherwise
    /// done by the act its document's write records it in: a reprioritise
    /// by [`Engine::set_priority`], a move by [`Engine::set_stream`]. Where
    /// that act refuses, it is not done with the act's words, and nothing
    /// is written. A done control's place alone is brought into line before
    /// its answer
    /// (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
    fn place_control(
        &self,
        drive: &dyn DriveStore,
        place: &str,
        control: &ControlFacts,
        documents: &BTreeMap<String, Document>,
    ) -> Outcome {
        let stored = match drive.place(place) {
            Ok(Some(stored)) => stored,
            Ok(None) => {
                return Outcome::Stray(format!(
                    "flume's store {} gives the live control {} of the place {place}, and holds no such place",
                    drive.id(),
                    control.id
                ))
            }
            Err(why) => {
                return Outcome::Unread(format!(
                    "flume's store {} cannot be read: {why}",
                    drive.id()
                ))
            }
        };
        let held = documents
            .get(place)
            .and_then(|document| self.document_of(place, &document.place));
        if let Some(record) = held.as_ref().and_then(|held| recorded(held, &control.id)) {
            return self.kept_then(held.as_deref(), done(record.words.clone()));
        }
        if stored.ended.is_some() {
            return not_done(format!("the work of the place {place} is over"));
        }
        let Some(held) = held else {
            return Outcome::Left;
        };
        let id = held.place.id.clone();
        let acted = match &control.act {
            ControlActFacts::Reprioritise { priority, .. } => {
                self.set_priority(&id, *priority, Some(&control.id))
            }
            ControlActFacts::Move { stream, .. } => self.set_stream(&id, stream, &control.id),
            _ => Err(format!("the live control {} names no place", control.id)),
        };
        match acted {
            Ok(words) => {
                let after = self.document_of(place, &id);
                self.kept_then(after.as_deref(), done(words))
            }
            Err(why) => not_done(why),
        }
    }

    /// The act of a live control's move, the control `control`, of the
    /// place `place` to the stream `stream`, in one write of the place's
    /// document. A control the place records already is answered done with
    /// the record's words, and nothing is set again. A place that runs in
    /// `stream` already is answered done, its words saying that nothing
    /// changed, and records the control. A stream that
    /// [`Engine::stream_taken`] refuses for the place's drive, one the host
    /// does not run or one that drains, writes nothing, and the refusal's
    /// words answer it not done. Otherwise the place takes `stream`, from
    /// `move` and naming the control, and records the control, its words
    /// naming the new stream and saying that its running agent stays where
    /// it opened: every later read of the place's stream, its next start's
    /// and its queue's, takes the new one. It commits no event: the
    /// control and its done answer hold the move in flume's store. A place
    /// whose work is over refuses it
    /// (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents,
    /// flume-host-does-each-live-control-once-and-its-record-decides-the-answer).
    pub(crate) fn set_stream(
        &self,
        place: &PlaceId,
        stream: &str,
        control: &str,
    ) -> Result<String, String> {
        let over = || format!("the work of the place {place} is over");
        let set = self.update(place, |held| {
            if held.phase != Phase::Live {
                return Step::Keep(Err(over()));
            }
            if let Some(record) = recorded(held, control) {
                return Step::Keep(Ok(record.words.clone()));
            }
            let name = place_named(held);
            let from = held.place.stream.name.clone();
            let words = if from == stream {
                format!(
                    "the place {name} ran in the stream {stream} already, so nothing changed"
                )
            } else {
                let asked = StreamHeld {
                    name: stream.to_string(),
                    from: StreamFrom::Move,
                    selector: None,
                    control: Some(control.to_string()),
                };
                match self.stream_taken(asked, crate::drive::drive_of(&held.place)) {
                    Ok(taken) => held.place.stream = taken,
                    Err(why) => return Step::Keep(Err(why)),
                }
                format!(
                    "the place {name} runs in the stream {stream} now, moved from {from}: its later agents start in {stream}, and an agent of it that runs stays where it opened"
                )
            };
            held.done_controls.push(ControlDone {
                id: control.to_string(),
                words: words.clone(),
            });
            Step::Write(Ok(words))
        });
        set.unwrap_or_else(|| Err(over()))
    }

    /// `outcome`, once the place of `held` alone is brought into line in
    /// its store, so a reader that sees the answer sees what the act did;
    /// a refusal of the place's events holds back no answer.
    fn kept_then(&self, held: Option<&HeldState>, outcome: Outcome) -> Outcome {
        if let Some(held) = held {
            if let Err(why) = self.keep_place(held) {
                self.log(&why);
            }
        }
        outcome
    }
}
