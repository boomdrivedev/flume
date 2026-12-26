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
//! A control of a place is taken by the host whose own store registered the
//! place. While the place stands, one turn of its queue does the control and
//! answers it: a `reprioritise` changes the place's priority, and a `move`
//! gives the place the stream asked, from `move` and naming the control. The
//! place's later agents start in the new stream, and its running agent
//! stays where it opened. A move to a stream the host does not run, or one
//! that drains for the place's drive, writes nothing and is answered not
//! done, by the one check that a launch's stream goes through
//! (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
//! A record of a stream's control decides its answer, after a restart too,
//! and goes once the store holds this host's answer of it.

use crate::machine::asks::requests::{ControlAsked, ControlRefused, MoveToStream, Reprioritised};
use crate::machine::computer::{control_words, StreamAct};
use crate::{Engine, Step};
use flume_seams::doors;
use flume_seams::*;
use std::collections::{BTreeMap, BTreeSet};

/// One run of the live controls of a store: each control answered, by its
/// id, with its answer; the words of each answer the store refused, of
/// each place it could not read, and of each document of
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
/// registered its place, says it as the store's error, cannot read or write
/// what it needs, answers it, done or not, with what flume says of it, or
/// answered it in a turn of its place.
enum Outcome {
    Left,
    Stray(String),
    Unread(String),
    Answered { done: bool, words: String },
    InTurn(ControlAnswerFacts),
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

/// That the store of `drive` refused the answer of `control`, for `why`.
fn unanswered(drive: &dyn DriveStore, control: &ControlFacts, why: &str) -> String {
    format!(
        "flume's store {} refused the answer of the live control {}: {why}",
        drive.id(),
        control.id
    )
}

impl Engine {
    /// The live controls of `drive` on this host, none read as empty. Or why
    /// they cannot be read, which never reads as a stream neither paused nor
    /// draining
    /// (a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over).
    pub(crate) fn drive_controls(&self, drive: &str) -> Result<DriveControls, String> {
        let read = self.store.read_host_or_why(&controls_key(drive))?;
        Ok(match read.map(|read| read.document) {
            Some(HostDocument::Controls(controls)) => controls,
            _ => DriveControls::default(),
        })
    }

    /// The live controls on this host of the host's own drive, each drive
    /// it is attached to and each drive of a place of `held`, by the
    /// drive's id: those whose document holds a mark or a record; and why
    /// those of a drive cannot be read, by its id.
    pub(crate) fn controls_on_host<'a>(
        &self,
        held: impl IntoIterator<Item = &'a HeldState>,
    ) -> (BTreeMap<String, DriveControls>, BTreeMap<String, String>) {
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
        let (mut read, mut unread) = (BTreeMap::new(), BTreeMap::new());
        for drive in drives {
            match self.drive_controls(&drive) {
                Ok(controls) if controls == DriveControls::default() => {}
                Ok(controls) => {
                    read.insert(drive, controls);
                }
                Err(why) => {
                    unread.insert(drive, why);
                }
            }
        }
        (read, unread)
    }

    /// Reads `drive`'s controls, none read as empty, lets `decide` change
    /// them, and writes them whole by compare-and-set at the version read,
    /// reading them again where it moved; a document left with neither mark
    /// nor record is removed. Or why they are not written, which flume's log
    /// says too.
    fn update_controls<T>(
        &self,
        drive: &str,
        mut decide: impl FnMut(&mut DriveControls) -> Step<T>,
    ) -> Result<T, String> {
        let key = controls_key(drive);
        let unwritten = |why: String| {
            let words = format!("the live controls of the drive {drive} were not written: {why}");
            self.log(&words);
            Err(words)
        };
        for _ in 0..TRIES {
            let read = match self.store.read_host_or_why(&key) {
                Ok(read) => read,
                Err(why) => return unwritten(why),
            };
            let at = read.as_ref().map(|read| read.version);
            let mut controls = match read.map(|read| read.document) {
                Some(HostDocument::Controls(controls)) => controls,
                _ => DriveControls::default(),
            };
            match decide(&mut controls) {
                Step::Keep(answer) => return Ok(answer),
                Step::Write(answer) => {
                    controls.streams.retain(|_, marks| !marks.is_empty());
                    let next = (controls != DriveControls::default())
                        .then_some(HostDocument::Controls(controls));
                    if at.is_none() && next.is_none() {
                        return Ok(answer);
                    }
                    match self.store.write_host_or_why(&key, at, next.as_ref()) {
                        Ok(Written::Written { .. }) => return Ok(answer),
                        Ok(Written::Moved) => {}
                        Err(why) => return unwritten(why),
                    }
                }
            }
        }
        unwritten(format!("their version moved {TRIES} times"))
    }

    /// Does each live control that flume's store of the drive `of` holds
    /// and this host, by its id `host` for the drive, has not answered, one
    /// at a time in the store's settled order. It first lets go of each
    /// record of a stream's control whose answer by this host the store
    /// holds. A
    /// control that a record holds is answered done with the record's
    /// words, and done no more. A control of a stream is done by one write
    /// of the drive's controls, and answered not done, naming the stream,
    /// where the host runs no such stream. A control of a place that stands
    /// here is done and answered by one turn of the place's queue, a move not
    /// done where the host does not run the stream or it drains for the
    /// place's drive
    /// (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
    /// A control that changes nothing or is refused is answered in the run
    /// that finds it so. A control of a place is left for the host that
    /// registered the place where this computer never did, answered not done
    /// where the place's work is over, and said as the store's error where the store holds no such place. A
    /// place that cannot be read answers no control of it, and the next run
    /// reads the control again. Each answer is `LiveControlAnswered` under
    /// `host`. It answers each control answered, the words of each answer
    /// the store refused and of each place it could not read, each stray
    /// and each control left; or why the store's controls cannot be read
    /// (flume-host-does-each-live-control-and-each-host-answers-it,
    /// flume-host-does-each-live-control-once-and-its-record-decides-the-answer).
    pub fn answer_controls(&self, of: &str, host: Option<&str>) -> Result<ControlsDone, String> {
        let drive = &*self.drives.store(of);
        let unread = |why: String| format!("flume's store {} cannot be read: {why}", drive.id());
        let controls = drive.controls().map_err(unread)?;
        let answered_here: BTreeSet<&str> = controls
            .iter()
            .filter(|control| control.answer_of(host).is_some())
            .map(|control| control.id.as_str())
            .collect();
        self.let_go_answered(of, &answered_here);
        let mut done = ControlsDone::default();
        for control in controls
            .iter()
            .filter(|control| !control.answered_for(host))
        {
            let asked = ControlAsked {
                id: control.id.clone(),
                host: host.map(str::to_string),
                home: self.host.login("HOME"),
                at: rfc3339_of(self.host.now()),
            };
            let outcome = match control.act.place() {
                None => self.stream_control(of, control),
                Some(place) => self.place_control(of, drive, place, control, &asked),
            };
            let answer = match outcome {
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
                Outcome::Answered { done: did, words } => {
                    let answer = asked.answer(did, &words);
                    if let Err(why) = drive.commit(&[control.answered_event(&answer)]) {
                        done.refused.push(unanswered(drive, control, &why));
                        continue;
                    }
                    answer
                }
                Outcome::InTurn(answer) => answer,
            };
            if answer.done {
                match control.act.place() {
                    None => self.let_go_answered(of, &BTreeSet::from([control.id.as_str()])),
                    Some(place) => self.settle_answered(of, place),
                }
            }
            done.answered.push((control.id.clone(), answer));
        }
        Ok(done)
    }

    /// Lets go of each record of a stream's live control in `answered`,
    /// whose answer by this host the store holds, in the controls of the
    /// drive `of`. A record that stays is let go of by the next run, and
    /// flume's log says why it was not.
    fn let_go_answered(&self, of: &str, answered: &BTreeSet<&str>) {
        let is_answered = |done: &ControlDone| answered.contains(done.id.as_str());
        let _ = self.update_controls(of, |controls| {
            if !controls.done.iter().any(is_answered) {
                return Step::Keep(());
            }
            controls.done.retain(|done| !is_answered(done));
            Step::Write(())
        });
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
        let does = match &control.act {
            ControlActFacts::Pause { .. } => StreamAct::Pause,
            ControlActFacts::Drain { .. } => StreamAct::Drain,
            _ => StreamAct::Resume,
        };
        if let Err(unfit) = doors::configured("the name of the stream", stream) {
            return not_done(unfit);
        }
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
            let words = control_words(does, of, stream, marks);
            match does {
                StreamAct::Pause => {
                    marks.paused.get_or_insert_with(mark);
                }
                StreamAct::Drain => {
                    marks.draining.get_or_insert_with(mark);
                }
                StreamAct::Resume => *marks = StreamMarks::default(),
            }
            controls.done.push(ControlDone {
                id: control.id.clone(),
                words: words.clone(),
            });
            Step::Write(done(words))
        });
        written.unwrap_or_else(|why| {
            Outcome::Unread(format!(
                "{why}, so the live control {} waits for the next run",
                control.id
            ))
        })
    }

    /// What flume host makes of `control`, a control of the place `place`
    /// in `drive`, the store of the drive `of`, which it answers as `asked`
    /// says: said as the store's error where the store holds no such place;
    /// left for the host that registered the place where this computer never
    /// did; and otherwise done and answered by one turn of the place's queue,
    /// not done where the place's work is over. Where the store refuses that
    /// turn, a turn of its own answers the control not done with the store's
    /// words, or gives the first turn's answer where that stands after all, as
    /// where the store took the events and did not hear in time that they are
    /// held. A place that this host let go has no
    /// queue, and its control is answered not done beside it. While the place
    /// or the drive's controls cannot be read, the control is not answered.
    fn place_control(
        &self,
        of: &str,
        drive: &dyn DriveStore,
        place: &str,
        control: &ControlFacts,
        asked: &ControlAsked,
    ) -> Outcome {
        let unread = |why: String| {
            Outcome::Unread(format!(
                "the live control {} waits for the next run: {why}",
                control.id
            ))
        };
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
        let held = match self.held_here(of, place) {
            Ok(held) => held,
            Err(why) => return unread(why),
        };
        let Some(held) = held else {
            return match self.registered_here(of, place) {
                Ok(true) if stored.ended.is_some() => {
                    not_done(format!("the work of the place {place} is over"))
                }
                Ok(_) => Outcome::Left,
                Err(why) => unread(why),
            };
        };
        let id = &held.place.id;
        let answered = match &control.act {
            ControlActFacts::Reprioritise { priority, .. } => {
                if let Err(unfit) = doors::priority("the priority", *priority) {
                    return not_done(unfit);
                }
                let ask = Reprioritised {
                    control: asked.clone(),
                    priority: *priority,
                };
                let of_place =
                    |why| format!("the priority of the place {id} was not changed: {why}");
                self.ask_or_why(id, ask).map_err(of_place)
            }
            ControlActFacts::Move { stream, .. } => {
                if let Err(why) = self.drive_controls(of) {
                    return unread(why);
                }
                if let Err(unfit) = doors::configured("the name of the stream", stream) {
                    return not_done(unfit);
                }
                let to = StreamHeld {
                    name: stream.clone(),
                    from: StreamFrom::Move,
                    selector: None,
                    control: Some(control.id.clone()),
                };
                let ask = MoveToStream {
                    control: asked.clone(),
                    stream: stream.clone(),
                    taken: self.stream_taken(to, of),
                };
                let of_place = |why| format!("the stream of the place {id} was not changed: {why}");
                self.ask_or_why(id, ask).map_err(of_place)
            }
            _ => return not_done(format!("the live control {} names no place", control.id)),
        };
        let answered = answered.or_else(|why| {
            let control = asked.clone();
            self.ask_or_why(id, ControlRefused { control, why })
        });
        match answered {
            Ok(Some(answer)) => Outcome::InTurn(answer),
            Ok(None) => unread(format!("the place {place} moved on meanwhile")),
            Err(why) => Outcome::Unread(unanswered(drive, control, &why)),
        }
    }
}

#[cfg(test)]
#[path = "tests/live_controls.rs"]
mod tests;
