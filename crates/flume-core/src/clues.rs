//! The display clues that show gives a terminal: a place's current stage
//! and that stage's state, the count of the places of its repository on
//! its base, and the short form of the place's line. The settle alone
//! shows them, at each settle that changes one, and status gives them with
//! where the terminal shows them. No plugin of a terminal's computes or
//! copies one (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
//! A clue is display only: nothing flume decides reads one back.

use crate::joined::SharedState;
use crate::start::Starts;
use crate::terminals::{add, ShownIn, TerminalAsks, Terminals};
use crate::{
    label, side_by_side, BaseClues, Engine, GroupStatus, PlaceClues, PlaceStatus, TerminalStatus,
};
use flume_seams::*;
use std::collections::BTreeMap;

/// What one status read of the terminals for its host's part: what the
/// host's own keeps, each terminal the host binds, and each base's clues.
pub(crate) struct TerminalsRead {
    pub kept: Vec<String>,
    pub terminals: Vec<TerminalStatus>,
    pub bases: Vec<BaseClues>,
}

/// A base a live place stands on, by one of its places, with its count and
/// the terminals its places run in.
type CountedBase = (PlaceRef, BaseCount, Terminals);

impl Engine {
    /// The clues of a live place with a current stage, its agent's state
    /// read where `state` gives none, a repeating stage named with
    /// `group`'s place among the change's groups, `code 3/7`; none for any
    /// other place. The base's count and the line are show's to give.
    pub(crate) fn clues(
        &self,
        held: &HeldState,
        state: Option<AgentState>,
        group: Option<&GroupStatus>,
    ) -> Option<Clues> {
        if held.phase != Phase::Live {
            return None;
        }
        let index = held.current?;
        let stage = &held.stages[index];
        let agent = current_agent(held);
        let state = match agent {
            Some(_) if stage.state == StageState::Starting => "starting".to_string(),
            Some(start) => {
                word(&state.unwrap_or_else(|| self.read_agent(&held.place.id, start).state))
            }
            None => word(&stage.state),
        };
        Some(Clues {
            stage: label(&stage.name, group),
            state,
            agent: agent.map(|start| start.identity.clone()),
            base: BaseCount::default(),
            line: String::new(),
        })
    }

    /// The place's clues as status gives them, its agent's state and its
    /// current stage's group as status read them; where the terminal shows
    /// them is for `read_terminals` or `read_shown` to give.
    pub(crate) fn place_clues(
        &self,
        held: &HeldState,
        state: Option<AgentState>,
        group: Option<&GroupStatus>,
    ) -> Option<PlaceClues> {
        let clues = self.clues(held, state, group)?;
        Some(PlaceClues {
            title: format!("{} · {}", clues.stage, clues.state),
            display_agent: held.place.short(),
            stage: clues.stage,
            state: clues.state,
            shown_at: ShownAt::default(),
        })
    }

    /// The one reading of each terminal that a read of a status takes, once
    /// its `places`, each held state with its status, are read: where each
    /// place's clues show, given to its status, and, where `host` gives every
    /// place and each agent's state by its place, what the host's part gives
    /// of the terminals and of the bases of those places
    /// (status-reads-each-fact-where-it-lives-and-changes-nothing).
    pub(crate) fn read_terminals(
        &self,
        places: Vec<(&HeldState, &mut PlaceStatus)>,
        host: Option<(&[SharedState], &BTreeMap<PlaceId, AgentState>)>,
    ) -> Option<TerminalsRead> {
        let mut asks = TerminalAsks::default();
        let placed: Vec<Option<ShownIn>> = places
            .iter()
            .map(|(held, status)| self.ask_shown(held, status, &mut asks))
            .collect();
        let based: Vec<(CountedBase, Vec<ShownIn>)> = host
            .map(|(every, agents)| self.counted_bases(every, agents))
            .unwrap_or_default()
            .into_iter()
            .map(|base| {
                let shown = base
                    .2
                    .iter()
                    .map(|terminal| {
                        let place = base.0.clone();
                        asks.shown(terminal, ShownFor { place, agent: None })
                    })
                    .collect();
                (base, shown)
            })
            .collect();
        let kept = host.map(|_| {
            let own = asks.kept(&self.terminal);
            let bound = self.host_terminals();
            let keeping: Vec<usize> = bound
                .iter()
                .map(|bound| asks.kept(&bound.terminal))
                .collect();
            (own, bound, keeping)
        });
        let read = asks.read();
        for ((_, status), at) in places.into_iter().zip(placed) {
            give_shown(status, at, &read);
        }
        let (own, bound, keeping) = kept?;
        let kept = keeping.iter().map(|at| read[*at].kept.clone()).collect();
        Some(TerminalsRead {
            kept: read[own].kept.clone(),
            terminals: self.terminals_status(bound, kept),
            bases: based
                .into_iter()
                .flat_map(|(base, at)| base_clues(base, &at, &read))
                .collect(),
        })
    }

    /// Where the terminal shows the clues of `status`, that of the one
    /// place `held`, read for it alone.
    pub(crate) fn read_shown(&self, held: &HeldState, status: &mut PlaceStatus) {
        let mut asks = TerminalAsks::default();
        let at = self.ask_shown(held, status, &mut asks);
        give_shown(status, at, &asks.read());
    }

    /// Asks where the terminal of `held` shows the clues that `status`
    /// gives of it; nothing where it gives none or no terminal answers.
    fn ask_shown(
        &self,
        held: &HeldState,
        status: &PlaceStatus,
        asks: &mut TerminalAsks,
    ) -> Option<ShownIn> {
        status.clues.as_ref()?;
        let terminal = self.place_terminal(held).ok()?;
        let place = held.place.place_ref();
        let agent = current_agent(held).map(|start| start.identity.clone());
        Some(asks.shown(&terminal, ShownFor { place, agent }))
    }

    /// The count of the live places of `every` of `place`'s repository on
    /// its base, by what they do: `place`'s own agent as this settle reads
    /// it, and each other place's by the last state that a terminal gave
    /// flume host of it, its terminal asked nothing. One with no known
    /// state counts as running, as one whose terminal does not answer does.
    pub(crate) fn base_count(&self, every: &[SharedState], place: &PlaceRecord) -> BaseCount {
        let mut base = BaseCount::default();
        for other in every {
            if other.phase == Phase::Live
                && other.place.repository == place.repository
                && other.place.base == place.base
            {
                let state = if other.place.id == place.id {
                    self.counted_state(other, &BTreeMap::new())
                } else {
                    let start = other.live_start().filter(|_| other.waiting.is_none());
                    start.map(|(_, start)| self.watches.last_known(start))
                };
                count(&mut base, other, state);
            }
        }
        base
    }

    /// The state a live place's agent is counted by: none where the place
    /// waits or has no live agent, else the state in `agents` read for
    /// the place, or read now where none was, its life through the memo of
    /// the status that reads it, so that status reads its watch once
    /// (one-observation-says-whether-a-starts-agent-lives).
    fn counted_state(
        &self,
        held: &HeldState,
        agents: &BTreeMap<PlaceId, AgentState>,
    ) -> Option<AgentState> {
        if held.waiting.is_some() {
            return None;
        }
        let (_, start) = held.live_start()?;
        Some(match agents.get(&held.place.id) {
            Some(state) => *state,
            None => self.read_agent(&held.place.id, start).state,
        })
    }

    /// Every repository's base a live place of `every` stands on, with its
    /// count and each terminal its places run in, the host's own where none
    /// answers. Each agent is counted by its state in `agents`, and
    /// an agent that status did not read is read once, the places side by
    /// side, its life through the status's one memo of each start's life
    /// (status-reads-each-fact-where-it-lives-and-changes-nothing,
    /// one-observation-says-whether-a-starts-agent-lives).
    fn counted_bases(
        &self,
        every: &[SharedState],
        agents: &BTreeMap<PlaceId, AgentState>,
    ) -> Vec<CountedBase> {
        let live: Vec<&HeldState> = every
            .iter()
            .map(|held| &**held)
            .filter(|held| held.phase == Phase::Live)
            .collect();
        let states = side_by_side(&live, |held| self.counted_state(held, agents));
        let mut bases: Vec<CountedBase> = vec![];
        for (held, state) in live.iter().zip(states) {
            let at = held.place.place_ref();
            let index = match bases.iter().position(|(place, _, _)| {
                place.repository == at.repository && place.base == at.base
            }) {
                Some(index) => index,
                None => {
                    bases.push((at, BaseCount::default(), vec![]));
                    bases.len() - 1
                }
            };
            count(&mut bases[index].1, held, state);
            if let Ok(terminal) = self.place_terminal(held) {
                add(&mut bases[index].2, terminal);
            }
        }
        bases.sort_by(|a, b| (&a.0.repository, &a.0.base).cmp(&(&b.0.repository, &b.0.base)));
        for (_, _, terminals) in &mut bases {
            if terminals.is_empty() {
                terminals.push(self.terminal.clone());
            }
        }
        bases
    }
}

/// The start of the place's current stage whose agent has not exited.
fn current_agent(held: &HeldState) -> Option<&StartHeld> {
    let stage = &held.stages[held.current?];
    stage.start.as_ref().filter(|start| !start.exited())
}

/// Where the terminal shows `status`'s clues, given it from the readings
/// `read` at `at`; the base's workspaces are the host's part's to give.
fn give_shown(status: &mut PlaceStatus, at: Option<ShownIn>, read: &[StatusReading]) {
    let (Some(clues), Some((terminal, shown))) = (&mut status.clues, at) else {
        return;
    };
    clues.shown_at = ShownAt {
        base: None,
        bases: vec![],
        ..read[terminal].shown[shown].clone()
    };
}

/// The base's clues, the count's one line as show gives it, from the
/// readings `read` of its terminals at `at`: once for each of its
/// workspaces that each terminal names, each with the one count, and once
/// with what a terminal names of it when that terminal names no workspace
/// of each session.
fn base_clues(base: CountedBase, at: &[ShownIn], read: &[StatusReading]) -> Vec<BaseClues> {
    let (place, count, _) = base;
    at.iter()
        .map(|(terminal, shown)| &read[*terminal].shown[*shown])
        .flat_map(|shown| {
            if shown.bases.is_empty() {
                vec![shown.base.clone()]
            } else {
                shown.bases.iter().cloned().map(Some).collect()
            }
        })
        .map(|shown_at| BaseClues {
            shown_at,
            repository: place.repository.clone(),
            base: place.base.clone(),
            line: count.to_string(),
            count,
        })
        .collect()
}

/// Counts one live place in its base's count, its agent by `state`, the
/// state it is counted by: one whose stop-short's answer is being taken
/// by its agent, as it waits on no move of its caller's.
fn count(base: &mut BaseCount, held: &HeldState, state: Option<AgentState>) {
    let waiting = held
        .waiting
        .as_ref()
        .filter(|_| crate::answer_takes::answer_take(held).is_none());
    if let Some(waiting) = waiting {
        if waiting.stalled {
            base.stalled += 1;
        } else {
            base.waiting_on_caller += 1;
        }
    } else if let Some(state) = state {
        if state == AgentState::Asking {
            base.asking += 1;
        } else {
            base.running += 1;
        }
    }
}

/// A state as its JSON spells it, in words.
pub(crate) fn word(state: &impl serde::Serialize) -> String {
    serde_json::to_value(state)
        .ok()
        .and_then(|value| value.as_str().map(|word| word.replace('_', " ")))
        .unwrap_or_else(|| "unknown".into())
}
