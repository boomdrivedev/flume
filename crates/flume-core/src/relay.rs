//! A caller that carries a person's screen and keys relays a place's live
//! agent's terminal through flume
//! (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing): what
//! the terminal shows of the agent goes out as it changes and the
//! person's input goes in as the person typed it, a person's at the
//! keyboard and never a send of flume's. The relay reaches the agent only
//! through the terminal its start recorded, runs inside its command and
//! ends with it, and ends at its caller's close or once the agent's
//! terminal goes. It takes no lock, writes no held state, document or
//! file, records no act and settles nothing, keeping of what it carried
//! only the last screen given, to compare the next with. Its caller can also
//! ask for what any start of the place was given, which it reads from the
//! place's own files.

use crate::line::{stage_at, state_words};
use crate::start::Starts;
use crate::{Answer, Engine, StartGiven};
use flume_seams::*;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// One line a relay gives its caller while it runs: what the terminal
/// shows of the agent, a read the terminal did not answer in its words,
/// an input not typed, in the words of why, or what a start was given, to a
/// caller that asked for it alone; written `{"screen": …}`, with `columns`,
/// `rows` and `cursor` beside it where the terminal gives them,
/// `{"unread": …}`, `{"untyped": …}` and `{"given": …}`; or that no agent
/// of the place lives or sleeps, in words, written as an unread line with
/// `"ended": true` beside them, so that a reader that does not know `ended`
/// takes it for one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Written", into = "Written")]
pub enum RelayLine {
    Screen(ScreenShown),
    Unread(String),
    Untyped(String),
    Given(GivenLine),
    Ended(String),
}

/// What a start was given, its secrets hidden, or why it is not.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GivenLine {
    Given(StartGiven),
    Refused(GivenRefused),
}

/// Why a start that was asked for is not given, with which one it was.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GivenRefused {
    pub stage: String,
    pub start: u32,
    pub refused: String,
}

/// One start of a stage of the relay's place, whose texts its caller asks
/// for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GivenAsked {
    pub stage: String,
    pub start: u32,
}

/// The size that a relay's caller asks the agent's terminal to take.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SizeAsked {
    pub columns: u32,
    pub rows: u32,
}

impl SizeAsked {
    /// The columns and the rows that a caller can ask for: a narrow phone
    /// and a wide screen are within them, and no agent's program draws
    /// past them for nothing.
    pub const COLUMNS: std::ops::RangeInclusive<u32> = 20..=500;
    pub const ROWS: std::ops::RangeInclusive<u32> = 5..=300;

    /// Whether it is within both bounds.
    pub fn is_sane(&self) -> bool {
        Self::COLUMNS.contains(&self.columns) && Self::ROWS.contains(&self.rows)
    }
}

/// A [`RelayLine`] as its JSON holds it.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Written {
    Screen(ScreenShown),
    // Before the unread line, which is a part of it.
    Ended { unread: String, ended: bool },
    Unread { unread: String },
    Untyped { untyped: String },
    Given { given: GivenLine },
}

impl From<Written> for RelayLine {
    fn from(written: Written) -> RelayLine {
        match written {
            Written::Screen(shown) => RelayLine::Screen(shown),
            Written::Ended {
                unread,
                ended: true,
            } => RelayLine::Ended(unread),
            Written::Ended { unread, .. } | Written::Unread { unread } => RelayLine::Unread(unread),
            Written::Untyped { untyped } => RelayLine::Untyped(untyped),
            Written::Given { given } => RelayLine::Given(given),
        }
    }
}

impl From<RelayLine> for Written {
    fn from(line: RelayLine) -> Written {
        match line {
            RelayLine::Screen(shown) => Written::Screen(shown),
            RelayLine::Unread(unread) => Written::Unread { unread },
            RelayLine::Ended(unread) => Written::Ended {
                unread,
                ended: true,
            },
            RelayLine::Untyped(untyped) => Written::Untyped { untyped },
            RelayLine::Given(given) => Written::Given { given },
        }
    }
}

/// What a relay's caller gives it next: the person's input as it comes, an
/// ask for what a start was given or for a size of the terminal, a tick once
/// the relay's bound has passed since the last, or the caller's close.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RelayNext {
    Typed(Typed),
    Given(GivenAsked),
    Sized(SizeAsked),
    Tick,
    Closed,
}

/// The caller's side of a relay: a command's standard input and output,
/// or a test's script.
pub trait RelayLink {
    /// `line` given to the caller; false once the caller takes no more,
    /// which ends the relay as the caller's.
    fn give(&mut self, line: &RelayLine) -> bool;

    /// The next of the person's input, a tick once `every` has passed
    /// since the last tick, or the caller's close.
    fn next(&mut self, every: Duration) -> RelayNext;
}

/// How the agent of a place stands for a relay, by the place's drive and
/// its id in flume's store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RelayStands {
    /// The computer holds no such place of that drive.
    NoPlace,
    /// Its agent lives.
    Live(PlaceId),
    /// Its agent sleeps, and [`Engine::resume`] brings its session back. A
    /// question that it waits on stays open through that
    /// (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
    Asleep(PlaceId),
    /// No agent of it lives or sleeps.
    Ended(PlaceId),
}

/// What a relay of a place none of whose agents lives or sleeps says of it.
pub const PLACE_ENDED: &str =
    "no agent of this place runs; what each of its starts was given can still be read";

/// The bound of such a relay's link, which has no screen to read.
const ENDED_EVERY: Duration = Duration::from_secs(1);

/// What ended a relay: its caller's close, or the agent's terminal gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelayEnded {
    Caller,
    Gone,
}

/// What a relay holds while it runs: the last screen given, to compare
/// with, the newest size asked for that the terminal was not asked yet,
/// whether an unread read was given since a read last answered,
/// and the second of the host's clock it last read the agent's state in.
struct Relaying {
    last: Option<ScreenShown>,
    size: Option<SizeAsked>,
    unread_given: bool,
    state_read_in: Option<Seconds>,
}

/// What a read or a tick leaves the relay doing.
enum Goes {
    On,
    Ends(RelayEnded),
}

/// The live start whose agent a relay of the place reaches: its current
/// stage's, none where that start's agent has ended.
fn relayed(held: &HeldState) -> Option<&StartHeld> {
    match held.current {
        Some(index) => held
            .stages
            .get(index)
            .and_then(|stage| stage.start.as_ref())
            .filter(|start| !start.exited()),
        None => held.live_start().map(|(_, start)| start),
    }
}

impl Engine {
    /// How the agent of the place whose id in flume's store is `store_id`,
    /// of the drive `drive`, stands for a relay, read from the held state
    /// alone.
    pub fn relay_stands(&self, drive: &str, store_id: &str) -> RelayStands {
        let every = self.every_held();
        let Some(held) = every.iter().find(|held| {
            crate::drive::drive_of(&held.place) == drive
                && crate::drive::store_id(held.trace.as_ref()).as_deref() == Some(store_id)
        }) else {
            return RelayStands::NoPlace;
        };
        let place = held.place.id.clone();
        if held.phase != Phase::Live {
            return RelayStands::Ended(place);
        }
        if relayed(held).is_some() {
            return RelayStands::Live(place);
        }
        let stage = held.current.and_then(|index| held.stages.get(index));
        let asleep = stage.is_some_and(|stage| {
            let closed = stage.end.as_ref().and_then(|end| end.closed);
            stage.state == StageState::Hibernating
                || (stage.state == StageState::EndedShort
                    && closed.is_some_and(|closed| closed.by == ClosedBy::Hibernated))
        });
        if asleep {
            RelayStands::Asleep(place)
        } else {
            RelayStands::Ended(place)
        }
    }

    /// The relay of `place`'s live agent through `link`, until the link
    /// closes or takes no more, or the agent's terminal goes; refused,
    /// naming the place, that it has no live agent and its state in its
    /// line's words, where no live start of its current stage holds an
    /// agent, asking no terminal, and in the terminal's own words where
    /// its terminal is not carried or offers no relay. Its answer names
    /// the place, the agent and what ended it.
    pub fn relay(&self, place: &PlaceId, link: &mut dyn RelayLink) -> Answer {
        let Some(read) = self.store.read(place) else {
            return Answer::refused(self.no_place(place));
        };
        let held = read.state;
        let Some(start) = relayed(&held) else {
            let state = state_words(&held, stage_at(&held), false, self.on_branch_count(&held));
            return Answer::refused(format!(
                "the place {place} has no live agent to relay: its line reads {state}"
            ));
        };
        let terminal = match self.terminal_of(start) {
            Ok(terminal) => terminal,
            Err(refused) => return Answer::refused(refused),
        };
        let identity = &start.identity;
        let mut relay = match terminal.relay(identity) {
            Ok(relay) => relay,
            Err(refused) => return Answer::refused(refused),
        };
        let every = relay.every();
        let mut relaying = Relaying {
            last: None,
            size: None,
            unread_given: false,
            state_read_in: None,
        };
        let ended = 'relay: {
            if let Goes::Ends(ended) =
                relaying.read(relay.as_mut(), terminal.as_ref(), identity, link)
            {
                break 'relay ended;
            }
            loop {
                match link.next(every) {
                    RelayNext::Typed(input) => {
                        if let Err(refused) = relay.typed(&input) {
                            if !link.give(&RelayLine::Untyped(refused)) {
                                break 'relay RelayEnded::Caller;
                            }
                        }
                    }
                    RelayNext::Given(asked) => {
                        let given = self.given_line(place, asked);
                        if !link.give(&RelayLine::Given(given)) {
                            break 'relay RelayEnded::Caller;
                        }
                    }
                    RelayNext::Sized(size) => relaying.size = Some(size),
                    RelayNext::Tick => {
                        // The newest ask alone. Given or not, the screen
                        // that follows says the size that holds.
                        if let Some(size) = relaying.size.take() {
                            let _ = relay.size(size.columns, size.rows);
                            relaying.last = None;
                        }
                        if let Goes::Ends(ended) =
                            relaying.read(relay.as_mut(), terminal.as_ref(), identity, link)
                        {
                            break 'relay ended;
                        }
                        let now = self.host.now();
                        if relaying.state_read_in != Some(now) {
                            relaying.state_read_in = Some(now);
                            if terminal.state(identity) == AgentState::Stopped {
                                break 'relay RelayEnded::Gone;
                            }
                        }
                    }
                    RelayNext::Closed => break 'relay RelayEnded::Caller,
                }
            }
        };
        Answer::Relayed {
            place: place.clone(),
            agent: identity.to_string(),
            ended,
        }
    }

    /// The relay of `place`, none of whose agents lives or sleeps, through
    /// `link` until it closes or takes no more: it says so once, gives what
    /// each start asked for was given, from the place's own files, and types
    /// nothing. It asks no terminal and wakes no agent.
    pub fn relay_ended(&self, place: &PlaceId, link: &mut dyn RelayLink) {
        if !link.give(&RelayLine::Ended(PLACE_ENDED.into())) {
            return;
        }
        loop {
            let line = match link.next(ENDED_EVERY) {
                RelayNext::Given(asked) => RelayLine::Given(self.given_line(place, asked)),
                RelayNext::Typed(_) => RelayLine::Untyped(PLACE_ENDED.into()),
                // There is no screen to give a size, and none to read.
                RelayNext::Sized(_) | RelayNext::Tick => continue,
                RelayNext::Closed => return,
            };
            if !link.give(&line) {
                return;
            }
        }
    }

    /// What the start `asked` of `place` was given, read from the place's own
    /// files as [`Engine::start_given`] reads it, whatever became of its
    /// agent.
    fn given_line(&self, place: &PlaceId, asked: GivenAsked) -> GivenLine {
        let GivenAsked { stage, start } = asked;
        let refused = match self.start_given(place, &stage, start) {
            Answer::Given(given) => return GivenLine::Given(given),
            other => other.refusal().unwrap_or_default().to_string(),
        };
        GivenLine::Refused(GivenRefused {
            stage,
            start,
            refused,
        })
    }
}

impl Relaying {
    /// One read of the relay: a screen given where it differs from the
    /// last given; gone ending the relay; an unread given once until a
    /// read answers, and the agent's state read at once after it, a
    /// stopped agent ending the relay gone.
    fn read(
        &mut self,
        relay: &mut dyn Relay,
        terminal: &dyn Terminal,
        identity: &Identity,
        link: &mut dyn RelayLink,
    ) -> Goes {
        match relay.screen() {
            RelayScreen::Shows(shown) => {
                self.unread_given = false;
                if self.last.as_ref() == Some(&shown) {
                    return Goes::On;
                }
                let given = link.give(&RelayLine::Screen(shown.clone()));
                self.last = Some(shown);
                if given {
                    Goes::On
                } else {
                    Goes::Ends(RelayEnded::Caller)
                }
            }
            RelayScreen::Gone => Goes::Ends(RelayEnded::Gone),
            RelayScreen::Unread { reason } => {
                if !self.unread_given {
                    self.unread_given = true;
                    if !link.give(&RelayLine::Unread(reason)) {
                        return Goes::Ends(RelayEnded::Caller);
                    }
                }
                if terminal.state(identity) == AgentState::Stopped {
                    Goes::Ends(RelayEnded::Gone)
                } else {
                    Goes::On
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A relay's lines and its answer, each one JSON object as the
    /// command writes it.
    #[test]
    fn a_relays_lines_and_its_answer_are_one_json_object_each() {
        for (line, written) in [
            (
                RelayLine::Screen("\u{1b}[1mready\u{1b}[0m".into()),
                r#"{"screen":"\u001b[1mready\u001b[0m"}"#,
            ),
            (
                RelayLine::Screen(ScreenShown {
                    screen: "> ".into(),
                    columns: Some(120),
                    rows: Some(40),
                    cursor: Some(CursorAt { column: 2, row: 0 }),
                }),
                r#"{"screen":"> ","columns":120,"rows":40,"cursor":{"column":2,"row":0}}"#,
            ),
            (RelayLine::Unread("slow".into()), r#"{"unread":"slow"}"#),
            (
                RelayLine::Ended("over".into()),
                r#"{"unread":"over","ended":true}"#,
            ),
            (
                RelayLine::Untyped("hyper+x is no key".into()),
                r#"{"untyped":"hyper+x is no key"}"#,
            ),
            (
                RelayLine::Given(GivenLine::Refused(GivenRefused {
                    stage: "code".into(),
                    start: 3,
                    refused: "its last is 2".into(),
                })),
                r#"{"given":{"stage":"code","start":3,"refused":"its last is 2"}}"#,
            ),
            (
                RelayLine::Given(GivenLine::Given(StartGiven {
                    place: PlaceId::new("/host/places/fix--one"),
                    stage: "code".into(),
                    start: 2,
                    secrets_hidden: false,
                    sessions: vec![],
                    messages: vec![],
                })),
                r#"{"given":{"place":"/host/places/fix--one","stage":"code","start":2,"secrets_hidden":false,"sessions":[],"messages":[]}}"#,
            ),
        ] {
            assert_eq!(serde_json::to_string(&line).unwrap(), written);
            assert_eq!(serde_json::from_str::<RelayLine>(written).unwrap(), line);
        }
        for (ended, word) in [(RelayEnded::Caller, "caller"), (RelayEnded::Gone, "gone")] {
            let answer = Answer::Relayed {
                place: PlaceId::new("/host/places/fix--one"),
                agent: "flume:0123456789ab:fix--one:code:1".into(),
                ended,
            };
            let written = answer.to_json();
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&written).unwrap(),
                serde_json::json!({"relayed": {
                    "place": "/host/places/fix--one",
                    "agent": "flume:0123456789ab:fix--one:code:1",
                    "ended": word,
                }}),
                "{written}"
            );
            assert!(!written.contains('\n'), "one line: {written}");
            assert_eq!(serde_json::from_str::<Answer>(&written).unwrap(), answer);
            assert_eq!(answer.exit(), 0);
        }
    }
}
