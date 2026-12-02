//! Delivering a stage's prompt (35, 37, 38): a start is starting until
//! its agent says it started, read begun without its settings where its
//! agent's word shows so, at its start or, for a mode its program names
//! only with a prompt, at its start's first prompt (161), and never begun
//! at once when its agent stops first, or at the stage's limit while it
//! stays starting or so begun; the
//! prompt is sent only once the agent said it started and waits and is
//! not asking, read within 60 seconds of each sending whether it was
//! received, sent once more where the terminal can send, and reported
//! never begun when no sending is received. A start that carried its
//! prompt counts its one sending from the agent's word that it started.
//! A sending is written to held state before it is made, so two settles
//! at once send it once (75). While the command opening a start's agent
//! lives, the terminal may still be bringing its program up, so nothing
//! else is sent to it or answered in it; a start whose opener is gone
//! is read as opened (34, 35). A dialog the agent's program shows a
//! person before it takes its prompt holds the start, its words kept
//! with it: the place waits on a person, and the start is never read
//! never begun while the dialog shows (34, 35). A stage read never begun
//! whose agent is still live and then says it started, or received its
//! prompt, goes on as begun: its start is the stage's after all (35,
//! 38). A start that carries its stage's conversation and would be read
//! never begun, at its agent's stop, at the stage's limit or on a prompt
//! not received, is read as a carried start that did not begin, its agent
//! sent nothing more, and its stage starts afresh (146, 179).

use crate::start::Starts;
use crate::uncarried::{carries, uncarried, ENDED_FIRST, NOT_BY_THE_LIMIT, NOT_RECEIVED};
use crate::{Commit, Engine, Outcome, QUIET_LIMIT, RECEIVED_WITHIN};
use flume_seams::*;

impl Engine {
    /// Moves the prompt of the start of the stage at `at`, else of the
    /// current start, on as far as its agent allows now: a session of a
    /// statechart kind's stage among them. A sending's receipt is read by
    /// the reaction after it, which the agent's ack wakes, and never waited
    /// on, so no place's task waits on a hook
    /// (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).
    /// True when the stage's state changed.
    pub(crate) fn deliver(&self, id: &PlaceId, at: Option<usize>) -> bool {
        let mut sent = false;
        let mut read_again = false;
        loop {
            let Some(read) = self.held(id) else {
                return sent;
            };
            let held = read;
            let Some(index) = at.or(held.current) else {
                return sent;
            };
            let stage = &held.stages[index];
            let Some(start) = stage.start.clone().filter(|start| start.live) else {
                return sent;
            };
            if !matches!(stage.state, StageState::Starting | StageState::Started) {
                return sent;
            }
            if start.opening.as_ref().is_some_and(|by| self.host.alive(by)) {
                return sent;
            }
            let Some(agent) = self.agent(&start.program) else {
                return sent;
            };
            let identity = &start.identity;
            let prompt = &start.prompt;
            let folder = self.folder(id);
            // A carried start read as not begun is sent nothing more: it
            // is ended once quiet and its stage started afresh (146).
            if let Some(words) = uncarried(&held, &start) {
                return self.read_uncarried(id, index, &start, words) || sent;
            }
            // An agent begun without its settings is sent no prompt, or
            // none again where its word came at its start's first prompt,
            // which it then did not take: it is ended once quiet and its
            // stage started afresh (161).
            let unsettled = agent.started_without(&folder, identity);
            if let Some(unsettled) = &unsettled {
                if self.read_unsettled(id, index, &start, unsettled.clone()) {
                    return true;
                }
            }
            if stage.state == StageState::Starting || unsettled.is_some() {
                if unsettled.is_none() && agent.started(&folder, identity) == Reading::Yes {
                    // Another settle may have ended the start since it was
                    // read: the word is taken only while it still starts.
                    self.on_start(id, identity, |held, index| {
                        let starting = held.stages[index].state == StageState::Starting
                            && held.stages[index]
                                .start
                                .as_ref()
                                .is_some_and(|start| start.live);
                        if starting {
                            vec![Commit::of("v1.AgentReady").of_start(held, index)]
                        } else {
                            vec![]
                        }
                    });
                    sent = true;
                    continue;
                }
                // The program may ask whether it may work in the place
                // after the open returned: where the terminal shows it now,
                // its answer runs beside the place's task, once a start
                // (34, 35).
                let answered = stage.state == StageState::Starting
                    && self.trust(id, &held, &stage.name, &start);
                let stopped =
                    self.state_of(Some(agent.as_ref()), &folder, &start) == AgentState::Stopped;
                // Any other question it shows a person holds the start,
                // which waits on them however long (34, 35).
                let dialog = match (answered, stopped) {
                    (_, true) => false,
                    (true, false) => start.dialog.is_some(),
                    (false, false) => self.read_dialog(id, &start),
                };
                let limit = held.declared(index).quiet_limit.unwrap_or(QUIET_LIMIT);
                let waited = self.host.now().saturating_sub(start.started_at);
                if stopped || (!dialog && waited >= limit) {
                    // A start read begun without its settings is read so
                    // once more before it is read never begun, from the
                    // held state as it stands now: its agent, read not
                    // quiet there, may have stopped since, so it is ended
                    // as that reading says, and the held state read
                    // before it may not hold how it began, which its end
                    // names (161).
                    if unsettled.is_some() && !read_again {
                        read_again = true;
                        continue;
                    }
                    if carries(&start) {
                        let words = if stopped {
                            ENDED_FIRST
                        } else {
                            NOT_BY_THE_LIMIT
                        };
                        return self.read_uncarried(id, index, &start, words) || sent;
                    }
                    self.never_begun(id, &held, &start, stopped);
                    return true;
                }
                return sent;
            }
            if let Received::Received { record } = agent.received(&folder, identity, &prompt.text) {
                // Another settle may have ended the start since it was
                // read, its agent read stopped or lost: the receipt is
                // recorded only while the start still runs, so it never
                // writes the stage begun over that end (35, 38, 75).
                self.on_start(id, identity, |held, index| {
                    let runs = matches!(
                        held.stages[index].state,
                        StageState::Starting | StageState::Started
                    ) && held.stages[index]
                        .start
                        .as_ref()
                        .is_some_and(|start| start.live);
                    if runs {
                        vec![Commit::of("v1.PromptReceived")
                            .of_start(held, index)
                            .with("record", &record)]
                    } else {
                        vec![]
                    }
                });
                return true;
            }
            let state = self.state_of(Some(agent.as_ref()), &folder, &start);
            if state == AgentState::Stopped {
                let end = self.read_out(&held, &start, false);
                self.on_start(id, identity, |held, index| {
                    vec![Commit::of("v1.AgentLost")
                        .of_start(held, index)
                        .with("live", false)
                        .with("end", &end)]
                });
                return true;
            }
            // A dialog shown before the agent takes its prompt holds the
            // prompt: nothing is sent into it, and the prompt is never
            // read never begun while it shows (34, 35, 37).
            let dialog = self.read_dialog(id, &start);
            let now = self.host.now();
            if let Some(last) = prompt.sendings.last() {
                if now.saturating_sub(*last) < RECEIVED_WITHIN {
                    return sent;
                }
                if prompt.carried || prompt.sendings.len() >= 2 {
                    if dialog {
                        return sent;
                    }
                    if carries(&start) {
                        return self.read_uncarried(id, index, &start, NOT_RECEIVED) || sent;
                    }
                    self.never_begun(id, &held, &start, false);
                    return true;
                }
            }
            if prompt.carried {
                self.claim_sending(id, identity, prompt.sendings.len(), now);
                continue;
            }
            if dialog
                || state != AgentState::Waiting
                || agent.asking(&folder, identity) != Reading::No
            {
                return sent;
            }
            // The send runs beside the place's task, begun with its event
            // and ended with `PromptSent`, its receipt read by the settles
            // after.
            let act = EffectAct::Prompt {
                stage: stage.name.clone(),
                start: start.n,
                sending: u32::try_from(prompt.sendings.len()).unwrap_or(u32::MAX),
            };
            if held.effects.values().any(|open| open.act == act) {
                return sent;
            }
            return self.effect(id, act).is_ok() || sent;
        }
    }

    /// Runs the prompt's send `key` to the agent of the start `n` of the
    /// stage `stage` beside the place's task, committing nothing: where its
    /// agent already holds the prompt, as a send before a restart left it,
    /// nothing is typed; `PromptSent`, or the terminal's words refusing it.
    pub(crate) fn run_prompt(&self, held: &HeldState, key: &str, stage: &str, n: u32) -> Outcome {
        let id = &held.place.id;
        let Some((index, start)) = held.stages.iter().enumerate().find_map(|(index, held)| {
            (held.name == stage)
                .then(|| held.start.clone())
                .flatten()
                .filter(|start| start.n == n)
                .map(|start| (index, start))
        }) else {
            return Outcome::failed(key, format!("the stage {stage} of {id} holds no start {n}"));
        };
        let sent = Commit::of("v1.PromptSent").of_start(held, index);
        let received = self.agent(&start.program).is_some_and(|agent| {
            matches!(
                agent.received(&self.folder(id), &start.identity, &start.prompt.text),
                Received::Received { .. }
            )
        });
        if received {
            return Outcome::of(key, sent);
        }
        match self.agent_on(&start).send(&start.prompt.text) {
            Sent::Sent => Outcome::of(key, sent),
            Sent::Refused { reason } => Outcome::failed(
                key,
                format!(
                    "the terminal did not send {} its prompt: {reason}",
                    start.identity
                ),
            ),
        }
    }

    /// Whether the folder-trust question the agent of `start`, of the
    /// stage `stage`, shows is being answered: its answer begun, where the
    /// terminal shows it now and the start has not answered it, or open.
    /// A start answers it once; a question shown again is a dialog (34,
    /// 35).
    fn trust(&self, id: &PlaceId, held: &HeldState, stage: &str, start: &StartHeld) -> bool {
        let act = EffectAct::Trust {
            stage: stage.to_string(),
            start: start.n,
        };
        if held.effects.values().any(|open| open.act == act) {
            return true;
        }
        if start.trusted.is_some() || !self.agent_on(start).shows_trust() {
            return false;
        }
        self.effect(id, act).is_ok()
    }

    /// Runs the trust answer `key` to the agent of the start `n` of the
    /// stage `stage` beside the place's task, committing nothing: the
    /// terminal answers the question where its screen shows it, and types
    /// nothing where it shows it no more, as after a restart; its
    /// `TrustAnswered` (34, 35).
    pub(crate) fn run_trust(&self, held: &HeldState, key: &str, stage: &str, n: u32) -> Outcome {
        let id = &held.place.id;
        let Some((index, start)) = held.stages.iter().enumerate().find_map(|(index, held)| {
            (held.name == stage)
                .then(|| held.start.clone())
                .flatten()
                .filter(|start| start.n == n)
                .map(|start| (index, start))
        }) else {
            return Outcome::failed(key, format!("the stage {stage} of {id} holds no start {n}"));
        };
        let answered = self.agent_on(&start).answer_trust();
        Outcome::of(
            key,
            Commit::of("v1.TrustAnswered")
                .of_start(held, index)
                .with("answered", answered),
        )
    }

    /// The prompt of the start `n` of the stage `stage` the terminal would
    /// not send, in `words`: the start read never begun, and the words a
    /// failure of the place's.
    pub(crate) fn prompt_refused(&self, id: &PlaceId, stage: &str, n: u32, words: &str) {
        let Some(held) = self.held(id) else {
            return;
        };
        let Some(start) = held
            .stages
            .iter()
            .find(|held| held.name == stage)
            .and_then(|held| held.start.clone())
            .filter(|start| start.n == n && start.live)
        else {
            return;
        };
        self.never_begun(id, &held, &start, false);
        self.act_on(id, |_| {
            ((), vec![Commit::of("v1.FailureRead").with("words", words)])
        });
    }

    /// The start's prompt reported never begun, with what the terminal
    /// shows of the agent, its last words and the commits since the start,
    /// and how its agent began without its settings where the place
    /// recorded so; its agent read ended where it `stopped` (35, 38, 43,
    /// 161).
    pub(crate) fn never_begun(
        &self,
        id: &PlaceId,
        held: &HeldState,
        start: &StartHeld,
        stopped: bool,
    ) {
        let mut end = self.read_out(held, start, true);
        end.unsettled = held
            .unsettled
            .iter()
            .find(|read| read.stage == start.identity.stage && read.start == start.n)
            .map(|read| Box::new(read.unsettled.clone()));
        self.on_start(id, &start.identity, |held, index| {
            vec![Commit::of("v1.AgentNeverBegun")
                .of_start(held, index)
                .with("stopped", stopped)
                .with("end", &end)]
        });
    }

    /// Reads whether the agent's program shows a person a dialog before
    /// it takes its prompt: where the terminal reads it asking, its words
    /// as the terminal shows them now are kept with the start, since when
    /// it was first read so; where the terminal reads it otherwise, the
    /// dialog is gone; where it cannot read it, the start keeps what it
    /// held. Whether a dialog holds the start (34, 35).
    fn read_dialog(&self, id: &PlaceId, start: &StartHeld) -> bool {
        let on = self.agent_on(start);
        let dialog = match on.state() {
            AgentState::Asking => Some(Dialog {
                words: on
                    .screen()
                    .map(|screen| shown(&screen))
                    .filter(|words| !words.is_empty())
                    .or_else(|| start.dialog.as_ref().map(|dialog| dialog.words.clone()))
                    .unwrap_or_default(),
                since: start
                    .dialog
                    .as_ref()
                    .map_or_else(|| self.host.now(), |dialog| dialog.since),
            }),
            AgentState::Unknown => start.dialog.clone(),
            _ => None,
        };
        if dialog != start.dialog {
            self.on_start(id, &start.identity, |held, index| {
                vec![Commit::of("v1.AgentDialog")
                    .of_start(held, index)
                    .with_some("dialog", dialog.as_ref())]
            });
        }
        dialog.is_some()
    }

    /// A stage read never begun whose agent is still live and has since
    /// said it started, before any sending, or received its prompt, goes
    /// on as its start's: started, its prompt sent as 37 allows, or begun;
    /// its never-begun end is read no more, and what was delivered of it
    /// stays delivered. True when the stage changed (35, 38, 43).
    /// It reads the stage at `at`, else the current stage: a session of a
    /// statechart kind's stage among them (175).
    pub(crate) fn begun_after(&self, id: &PlaceId, at: Option<usize>) -> bool {
        let Some(held) = self.held(id) else {
            return false;
        };
        let Some(Begun { identity, received }) = self.begun_reading(&held, at) else {
            return false;
        };
        self.act_on(id, |held| {
            let Some(index) = held.index_of(&identity) else {
                return (false, vec![]);
            };
            let stage = &held.stages[index];
            if stage.state != StageState::NeverBegun
                || !stage.start.as_ref().is_some_and(|start| start.live)
            {
                return (false, vec![]);
            }
            let fact = match &received {
                Some(record) => Commit::of("v1.PromptReceived")
                    .of_start(held, index)
                    .with("record", record),
                None => Commit::of("v1.AgentReady").of_start(held, index),
            };
            (true, vec![fact])
        })
        .unwrap_or(false)
    }

    /// What [`Engine::begun_after`] reads of the stage at `at`, else the
    /// current stage, of the place `held`, committing nothing: the live
    /// start of a stage read never begun whose agent has since said it
    /// started, before any sending, or received its prompt; none where it
    /// has done neither.
    pub(crate) fn begun_reading(&self, held: &HeldState, at: Option<usize>) -> Option<Begun> {
        let index = at.or(held.current)?;
        let stage = held.stages.get(index)?;
        if stage.state != StageState::NeverBegun {
            return None;
        }
        let start = stage.start.clone().filter(|start| start.live)?;
        if start.opening.as_ref().is_some_and(|by| self.host.alive(by)) {
            return None;
        }
        let agent = self.agent(&start.program)?;
        let folder = self.folder(&held.place.id);
        let identity = start.identity.clone();
        if agent.started_without(&folder, &identity).is_some() {
            return None;
        }
        let received = match agent.received(&folder, &identity, &start.prompt.text) {
            Received::Received { record } => Some(record),
            _ => None,
        };
        if received.is_none()
            && !(start.prompt.sendings.is_empty()
                && agent.started(&folder, &identity) == Reading::Yes)
        {
            return None;
        }
        Some(Begun { identity, received })
    }

    /// Records a sending at `now`, if the start has made `made` so far;
    /// false when another act made it first.
    fn claim_sending(&self, id: &PlaceId, identity: &Identity, made: usize, _now: Seconds) -> bool {
        self.act_on(id, |held| {
            let Some(index) = held.index_of(identity) else {
                return (false, vec![]);
            };
            let Some(start) = held.stages[index].start.as_ref() else {
                return (false, vec![]);
            };
            if start.prompt.sendings.len() != made {
                return (false, vec![]);
            }
            (
                true,
                vec![Commit::of("v1.PromptSent").of_start(held, index)],
            )
        })
        .unwrap_or(false)
    }
}

/// What a terminal shows, each line's trailing blanks and the blank lines
/// around it taken off, so a dialog's words read as it draws them.
fn shown(screen: &str) -> String {
    screen
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim_matches('\n')
        .to_string()
}

/// A stage read never begun whose agent has since said it started, or
/// received its prompt: its start's identity, and the record of its
/// prompt's receipt where it received it.
pub(crate) struct Begun {
    pub identity: Identity,
    pub received: Option<String>,
}
