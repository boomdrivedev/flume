//! flume's list: a line for each place on the host under its repository,
//! and a line for each stream that the host declares. A place that landed
//! or was dropped gets a line only when every place is asked, and then so
//! does a tidied one whose document stays. A place's line is read from
//! its held state and its live agent's asking mark alone, in the words
//! that its own line gives it. A stream's line is read from the host's
//! configuration and its terminal's runs, asked once for every session
//! the stream gives. No worktree, head, deliverable, change or submission
//! is read, no terminal is asked of a place's agent, and no repository's
//! binding is resolved. The list takes no lock, writes nothing, settles
//! nothing and refuses nothing
//! (flumes-list-answers-at-once-from-the-held-state).

use crate::base::{base_place, queue_has};
use crate::held::waiting_now;
use crate::joined::SharedState;
use crate::line::{stage_at, state_words, SEPARATOR};
use crate::room::StreamRoom;
use crate::status::session_wait;
use crate::terminals::{uncarried, Setting};
use crate::{label, Answer, Engine, Listed, SessionListed, StreamListed, WaitsOn};
use flume_seams::*;
use std::collections::BTreeSet;

impl Engine {
    /// Each place's line, by repository, then by `<kind>--<name>`, then
    /// in the order the store gives their documents, a place that landed
    /// or was dropped left out unless `every` place is asked; and every
    /// declared stream's line, `default` among them, by priority and then
    /// by name, as status gives the streams.
    pub fn list(&self, every: bool) -> Answer {
        let read = self.every_held();
        let mut places: Vec<Listed> = read
            .iter()
            .filter(|held| every || !landed_or_dropped(&held.phase))
            .map(|held| self.listed(&read, held))
            .collect();
        order(&mut places);
        let mut streams: Vec<(i64, StreamListed)> = self
            .host_streams()
            .into_iter()
            .map(|(name, declared)| (declared.priority, self.stream_listed(&name, &declared)))
            .collect();
        streams.sort_by(|(a, one), (b, other)| b.cmp(a).then(one.stream.cmp(&other.stream)));
        Answer::List {
            places,
            streams: streams.into_iter().map(|(_, stream)| stream).collect(),
        }
    }

    /// The place's line from its held state, its live agent's asking mark
    /// and `every`, the reading of the places it is of: the stage a live
    /// place's line names with no group, its state in its line's words,
    /// whom it waits on and what keeps it.
    fn listed(&self, every: &[SharedState], held: &HeldState) -> Listed {
        let place = &held.place;
        let at = (held.phase == Phase::Live)
            .then(|| stage_at(held))
            .flatten();
        let stage = if held.chart.is_some() {
            (held.phase == Phase::Live)
                .then(|| crate::line::live_stages(held))
                .flatten()
        } else {
            at.map(|index| label(&held.stages[index].name, None))
        };
        let (state, waits_on) = self.state_of_place(every, held);
        let kept = kept_words(&held.phase);
        let name = place.short();
        // A base place waiting on the places on its branch says so in its
        // state's words, `<n> on its branch · open`, which its line ends
        // with.
        let line = joined(&[
            Some(name.as_str()),
            stage.as_deref(),
            Some(state.as_str()),
            waits_on
                .filter(|waits_on| *waits_on != WaitsOn::Places)
                .map(WaitsOn::words),
            kept.as_deref(),
        ]);
        Listed {
            place: place.id.clone(),
            repository: place.repository.clone(),
            name,
            title: place.title.clone(),
            kind: format!("{}@{}", place.kind.name, place.kind.version),
            stage,
            state,
            waits_on,
            kept,
            line,
        }
    }

    /// The place's state in its line's words and whom it waits on, as the
    /// list gives them, read from its held state, its live agent's asking
    /// mark and, for a base place, the places on its branch among `every`,
    /// the reading of the places it is of.
    pub(crate) fn state_of_place(
        &self,
        every: &[SharedState],
        held: &HeldState,
    ) -> (String, Option<WaitsOn>) {
        let at = (held.phase == Phase::Live)
            .then(|| stage_at(held))
            .flatten();
        let on_branch = Engine::on_branch_count_in(every, held);
        let state = state_words(held, at, self.asking(held), on_branch);
        let waits_on = waits_on(held, &state, on_branch);
        let state = match held.phase {
            Phase::Live => {
                let of = self.elaboration_status(held, false);
                crate::elaborations::state_with(state, of.as_ref())
            }
            _ => state,
        };
        (state, waits_on)
    }

    /// The stream's line: its session as an open resolves it, and each
    /// other session it names for a kind or a stage, by name, its
    /// terminal's runs of them all asked once, or no terminal asked where
    /// its multiplexer names no profile the resolver carries.
    fn stream_listed(&self, name: &str, declared: &Stream) -> StreamListed {
        let room = StreamRoom::of(name, declared.clone());
        let session = room.own_session(name);
        let named: BTreeSet<String> = room
            .words(name)
            .into_iter()
            .map(|(named, _)| named)
            .filter(|named| session.name.as_ref() != Some(named))
            .collect();
        let multiplexer = self.host.display_for(name).multiplexer;
        let (runs, sessions, uncarried) = match self.resolver.terminal(&multiplexer.profile) {
            Some(terminal) => {
                let parts: Vec<Option<&str>> = std::iter::once(session.name.as_deref())
                    .chain(named.iter().map(|named| Some(named.as_str())))
                    .collect();
                let mut answers = terminal.runs(&parts).into_iter();
                let runs = answers.next();
                let sessions: Vec<SessionListed> = named
                    .into_iter()
                    .map(|name| SessionListed {
                        name,
                        runs: answers.next(),
                    })
                    .collect();
                (runs, sessions, None)
            }
            None => (
                None,
                named
                    .into_iter()
                    .map(|name| SessionListed { name, runs: None })
                    .collect(),
                Some(uncarried(
                    name,
                    Setting::Multiplexer,
                    &multiplexer,
                    &self.resolver.terminal_profiles(),
                )),
            ),
        };
        let line = stream_line(
            name,
            &session,
            runs.as_ref(),
            &sessions,
            &multiplexer.profile,
        );
        StreamListed {
            stream: name.to_string(),
            session,
            multiplexer,
            runs,
            uncarried,
            sessions,
            line,
        }
    }
}

/// The places by repository, then by `<kind>--<name>`, a place's
/// documents in the order the store gave them, since the sort is stable.
fn order(places: &mut [Listed]) {
    places.sort_by(|a, b| {
        a.repository
            .cmp(&b.repository)
            .then_with(|| a.name.cmp(&b.name))
    });
}

/// Whether the place landed or was dropped, kept, being tidied or tidied
/// alike: it has nothing left to open, and the list gives it only where
/// every place is asked. A place its caller declared done is not one.
fn landed_or_dropped(phase: &Phase) -> bool {
    match phase {
        Phase::Over { over, .. } | Phase::Gone { over, .. } | Phase::Tidied { over, .. } => {
            matches!(over, Over::Landed { .. } | Over::Dropped)
        }
        Phase::Making { .. } | Phase::Live => false,
    }
}

/// Whom a live place waits on, from its held state alone and, for a
/// base place, `on_branch`, the count of the live places on its branch:
/// the places on its branch while any is live and its submission is not
/// open; its caller where it waits on its caller's move, stalled or not;
/// the host where a stage waits for room and nothing waits on its
/// caller, or its session where that stage waits while a process runs the
/// conversation its start would carry, as the last settle read it, asking
/// no agent program; the merge queue where it is `submitted`, or it is a
/// base place whose take is open or that waits on the entries its
/// conflict named; and nobody for an agent's own question
/// in its pane. Status gives the same
/// (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
pub(crate) fn waits_on(held: &HeldState, state: &str, on_branch: Option<usize>) -> Option<WaitsOn> {
    if held.phase != Phase::Live {
        None
    } else if on_branch.is_some_and(|count| count > 0) && !queue_has(held) {
        Some(WaitsOn::Places)
    } else if waiting_now(held, on_branch).is_some() {
        Some(WaitsOn::Caller)
    } else if session_wait(held).is_some() {
        Some(WaitsOn::Session)
    } else if held
        .stages
        .iter()
        .any(|stage| stage.state == StageState::WaitingForRoom)
    {
        Some(WaitsOn::Host)
    } else if state.split(crate::line::SEPARATOR).next() == Some("submitted")
        || (base_place(&held.place.kind) && (held.take.open() || held.contested.is_some()))
    {
        Some(WaitsOn::MergeQueue)
    } else {
        None
    }
}

/// What keeps a place whose work is over, in a word, from its phase:
/// the step its teardown failed at by the teardown's own name for it,
/// what it holds, its live agent or its unread state; `being tidied` once
/// removed with its branch and document still to go, and `tidied` for a
/// document kept for its ends; nothing for a place whose tidy has not run
/// or whose work is not over. The teardown's words and what the holds
/// name are status's.
fn kept_words(phase: &Phase) -> Option<String> {
    let words = match phase {
        Phase::Over {
            kept: Some(kept), ..
        } => match kept {
            Kept::Teardown { step, .. } => return Some(format!("kept by {step}")),
            Kept::Holds { holds } => {
                let work = !holds.uncommitted.is_empty() || !holds.untracked.is_empty();
                match (work, holds.lock.is_some()) {
                    (true, true) => "kept holding work and a lock",
                    (false, true) => "kept holding a lock",
                    // A tidy keeps a place by its holds only where it holds
                    // something, so holding no lock it holds work.
                    (_, false) => "kept holding work",
                }
            }
            Kept::AgentLive { .. } => "kept while its agent runs",
            Kept::SessionRuns { .. } => "kept while its session runs",
            Kept::Unreadable { .. } => "kept unread",
        },
        Phase::Gone { .. } => "being tidied",
        Phase::Tidied { .. } => "tidied",
        Phase::Making { .. } | Phase::Live | Phase::Over { kept: None, .. } => return None,
    };
    Some(words.to_string())
}

/// The parts given, joined by ` · `, a part the place has none of left
/// out.
fn joined(parts: &[Option<&str>]) -> String {
    parts
        .iter()
        .flatten()
        .copied()
        .collect::<Vec<_>>()
        .join(SEPARATOR)
}

/// A stream's line: `<stream> · session <name> · <runs>`, the name the
/// session's, or for the terminal's own the name its runs gives, else
/// `its terminal's own session`, then `session <name> · <runs>` for each
/// other session the stream names; `<stream> · no session` where the
/// terminal holds no part; and, where no terminal was asked, the
/// sessions and then `no profile for <multiplexer>`.
fn stream_line(
    stream: &str,
    session: &SessionHeld,
    runs: Option<&SessionRuns>,
    sessions: &[SessionListed],
    multiplexer: &str,
) -> String {
    let named = |name: &str| format!("session {name}");
    let own = match (runs, &session.name) {
        (Some(SessionRuns::NoPart { .. }), _) => {
            return joined(&[Some(stream), Some("no session")]);
        }
        (_, Some(name)) => named(name),
        (Some(SessionRuns::Runs { name } | SessionRuns::NotRunning { name }), None) => named(name),
        (_, None) => "its terminal's own session".to_string(),
    };
    let word = |runs: Option<&SessionRuns>| match runs {
        Some(SessionRuns::Runs { .. }) => Some("runs"),
        Some(SessionRuns::NotRunning { .. }) => Some("not running"),
        Some(SessionRuns::NoPart { .. }) => Some("no session"),
        Some(SessionRuns::Unread { .. }) => Some("not read"),
        None => None,
    };
    let mut parts = vec![stream.to_string(), own];
    parts.extend(word(runs).map(str::to_string));
    for listed in sessions {
        parts.push(named(&listed.name));
        parts.extend(word(listed.runs.as_ref()).map(str::to_string));
    }
    if runs.is_none() {
        parts.push(format!("no profile for {multiplexer}"));
    }
    parts.join(SEPARATOR)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(repository: &str, name: &str, state: &str) -> Listed {
        Listed {
            place: PlaceId::new(format!("{repository}/places/{name}")),
            repository: repository.into(),
            name: name.into(),
            title: None,
            kind: "fix@1".into(),
            stage: None,
            state: state.into(),
            waits_on: None,
            kept: None,
            line: format!("{name} · {state}"),
        }
    }

    fn over(kept: Option<Kept>) -> Phase {
        Phase::Over {
            over: Over::Landed {
                commit: flume_fakes::commit(1),
            },
            kept,
        }
    }

    fn holds(work: bool, lock: bool) -> Phase {
        over(Some(Kept::Holds {
            holds: Holds {
                uncommitted: if work { vec!["a.rs".into()] } else { vec![] },
                untracked: vec![],
                lock: lock.then(|| "index.lock".into()),
            },
        }))
    }

    #[test]
    fn the_kept_words_follow_the_phase_in_the_designs_order() {
        let teardown = over(Some(Kept::Teardown {
            step: "release".into(),
            words: "line\n".repeat(40),
        }));
        let untracked = over(Some(Kept::Holds {
            holds: Holds {
                untracked: vec!["scratch.txt".into()],
                ..Holds::default()
            },
        }));
        let rows = [
            (teardown, Some("kept by release")),
            (holds(true, false), Some("kept holding work")),
            (untracked, Some("kept holding work")),
            (holds(false, true), Some("kept holding a lock")),
            (holds(true, true), Some("kept holding work and a lock")),
            (
                over(Some(Kept::AgentLive {
                    identity: "r:fix--one:code:1".into(),
                })),
                Some("kept while its agent runs"),
            ),
            (
                over(Some(Kept::Unreadable {
                    reason: "the worktree could not be read".into(),
                })),
                Some("kept unread"),
            ),
            (
                Phase::Gone {
                    over: Over::Done,
                    at: None,
                    stopped: None,
                },
                Some("being tidied"),
            ),
            (
                Phase::Tidied {
                    over: Over::Dropped,
                    at: 1,
                    pending_for: vec!["operator".into()],
                },
                Some("tidied"),
            ),
            (over(None), None),
            (Phase::Live, None),
            (
                Phase::Making {
                    by: "launch".into(),
                },
                None,
            ),
        ];
        for (phase, words) in rows {
            assert_eq!(kept_words(&phase).as_deref(), words, "{phase:?}");
        }
    }

    #[test]
    fn a_place_that_landed_or_was_dropped_is_left_out_whatever_keeps_it() {
        let landed = || Over::Landed {
            commit: flume_fakes::commit(1),
        };
        let rows = [
            (over(None), true),
            (holds(true, false), true),
            (
                Phase::Over {
                    over: Over::Dropped,
                    kept: None,
                },
                true,
            ),
            (
                Phase::Gone {
                    over: Over::Dropped,
                    at: None,
                    stopped: None,
                },
                true,
            ),
            (
                Phase::Tidied {
                    over: landed(),
                    at: 1,
                    pending_for: vec!["operator".into()],
                },
                true,
            ),
            (
                Phase::Over {
                    over: Over::Done,
                    kept: None,
                },
                false,
            ),
            (
                Phase::Tidied {
                    over: Over::Done,
                    at: 1,
                    pending_for: vec!["operator".into()],
                },
                false,
            ),
            (Phase::Live, false),
            (
                Phase::Making {
                    by: "launch".into(),
                },
                false,
            ),
        ];
        for (phase, left_out) in rows {
            assert_eq!(landed_or_dropped(&phase), left_out, "{phase:?}");
        }
    }

    #[test]
    fn the_places_come_by_repository_then_name_then_the_stores_order() {
        let mut places = vec![
            listed("/b", "fix--one", "working"),
            listed("/a", "fix--two", "working"),
            listed("/a", "chore--one", "landed"),
            listed("/a", "fix--two", "tidied"),
            listed("/a", "change--one", "held"),
        ];
        order(&mut places);
        let got: Vec<(&str, &str, &str)> = places
            .iter()
            .map(|place| {
                (
                    place.repository.as_str(),
                    place.name.as_str(),
                    place.state.as_str(),
                )
            })
            .collect();
        assert_eq!(
            got,
            vec![
                ("/a", "change--one", "held"),
                ("/a", "chore--one", "landed"),
                ("/a", "fix--two", "working"),
                ("/a", "fix--two", "tidied"),
                ("/b", "fix--one", "working"),
            ]
        );
    }

    #[test]
    fn a_line_joins_its_parts_in_order_leaving_out_what_it_has_none_of() {
        assert_eq!(
            joined(&[
                Some("fix--one"),
                Some("code"),
                Some("waiting for room"),
                Some(WaitsOn::Host.words()),
                None,
            ]),
            "fix--one · code · waiting for room · waits on the host"
        );
        assert_eq!(
            joined(&[
                Some("chore--one"),
                None,
                Some("landed"),
                None,
                Some("kept by release"),
            ]),
            "chore--one · landed · kept by release"
        );
    }

    #[test]
    fn a_streams_line_names_its_session_and_whether_it_runs() {
        let session = |name: Option<&str>, from| SessionHeld {
            name: name.map(str::to_string),
            from,
        };
        let work = session(Some("work"), SessionFrom::StreamName);
        let own = session(None, SessionFrom::Own);
        let rows = [
            (
                stream_line(
                    "work",
                    &work,
                    Some(&SessionRuns::Runs {
                        name: "work".into(),
                    }),
                    &[],
                    "fake",
                ),
                "work · session work · runs",
            ),
            (
                stream_line(
                    "office",
                    &session(Some("desk"), SessionFrom::Stream),
                    Some(&SessionRuns::NotRunning {
                        name: "desk".into(),
                    }),
                    &[],
                    "fake",
                ),
                "office · session desk · not running",
            ),
            (
                stream_line(
                    "default",
                    &own,
                    Some(&SessionRuns::Runs {
                        name: "flume".into(),
                    }),
                    &[],
                    "fake",
                ),
                "default · session flume · runs",
            ),
            (
                stream_line(
                    "default",
                    &own,
                    Some(&SessionRuns::Unread {
                        reason: "no answer".into(),
                    }),
                    &[],
                    "fake",
                ),
                "default · its terminal's own session · not read",
            ),
            (
                stream_line(
                    "work",
                    &work,
                    Some(&SessionRuns::NoPart {
                        reason: "it holds no session".into(),
                    }),
                    &[],
                    "printed",
                ),
                "work · no session",
            ),
            (
                stream_line("trial", &work, None, &[], "cmux"),
                "trial · session work · no profile for cmux",
            ),
        ];
        for (got, want) in rows {
            assert_eq!(got, want);
        }
    }

    #[test]
    fn a_streams_line_gives_each_session_it_names_after_its_own() {
        let work = SessionHeld {
            name: Some("work".into()),
            from: SessionFrom::StreamName,
        };
        let design = |runs| {
            vec![SessionListed {
                name: "work-design".into(),
                runs,
            }]
        };
        let runs = SessionRuns::Runs {
            name: "work".into(),
        };
        let rows = [
            (
                stream_line(
                    "work",
                    &work,
                    Some(&runs),
                    &design(Some(SessionRuns::NotRunning {
                        name: "work-design".into(),
                    })),
                    "fake",
                ),
                "work · session work · runs · session work-design · not running",
            ),
            (
                stream_line("work", &work, None, &design(None), "cmux"),
                "work · session work · session work-design · no profile for cmux",
            ),
            (
                stream_line(
                    "work",
                    &work,
                    Some(&SessionRuns::NoPart {
                        reason: "it holds no session".into(),
                    }),
                    &design(Some(SessionRuns::NoPart {
                        reason: "it holds no session".into(),
                    })),
                    "printed",
                ),
                "work · no session",
            ),
        ];
        for (got, want) in rows {
            assert_eq!(got, want);
        }
    }
}
