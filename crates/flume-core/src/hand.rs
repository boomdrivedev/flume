//! Words handed to a start's agent, as a message or as the answer to the
//! stop-short its agent is kept open for: a side effect begun in the
//! place's task, run beside it, and concluded in it, so no place's task
//! waits on an agent's hook
//! (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

use crate::acts::hold_lifted;
use crate::machine::Outcome;
use crate::start::Starts as _;
use crate::{Answer, Commit, Engine, MESSAGE_BOUND, POLL, RECEIVED_WITHIN};
use flume_seams::*;

/// The hand effect as its beginning names it.
#[derive(Clone, Debug)]
pub(crate) struct Hand {
    stage: String,
    start: u32,
    end: Option<String>,
    words: String,
    at: Seconds,
    until: Seconds,
    offered: bool,
}

impl Hand {
    /// The hand `act` names, none where it names another effect.
    pub(crate) fn of(act: &EffectAct) -> Option<Hand> {
        match act {
            EffectAct::Hand {
                stage,
                start,
                end,
                words,
                at,
                until,
                offered,
            } => Some(Hand {
                stage: stage.clone(),
                start: *start,
                end: end.clone(),
                words: words.clone(),
                at: *at,
                until: *until,
                offered: *offered,
            }),
            _ => None,
        }
    }

    /// The index of its stage in `held`, where its start is the stage's.
    fn index(&self, held: &HeldState) -> Option<usize> {
        let index = held
            .stages
            .iter()
            .position(|stage| stage.name == self.stage)?;
        held.stages[index]
            .start
            .as_ref()
            .filter(|start| start.n == self.start)
            .map(|_| index)
    }

    /// The message it offered, at its stage's index and its place among
    /// the start's messages, where it stands.
    fn message(&self, held: &HeldState) -> Option<(usize, MessageHeld)> {
        let index = self.index(held)?;
        let start = held.stages[index].start.as_ref()?;
        start
            .messages
            .iter()
            .find(|message| message.words == self.words && message.at == self.at)
            .map(|message| (index, message.clone()))
    }
}

impl Engine {
    /// Begins handing `words` to the agent of `start`, within `bound`, ten
    /// minutes where none is given, given by `by`; where `end` names one,
    /// as the answer to the stop-short whose end's key it is, which its
    /// conclusion records from the request that asked it. It is
    /// refused, with nothing typed, while the agent asks a person or is not
    /// live. Its beginning marks the start handing, so no settle hibernates
    /// the agent while it stands, and offers the words where the agent's
    /// profile takes them; the effect's key, which [`Engine::awaited`]
    /// answers once it ends, and when the effect's own bound passes.
    pub(crate) fn begin_hand(
        &self,
        place: &PlaceId,
        start: &StartHeld,
        words: &str,
        bound: Option<Seconds>,
        by: Option<&str>,
        end: Option<String>,
    ) -> Result<(String, Seconds), String> {
        let identity = &start.identity;
        let Some(agent) = self.agent(&start.program) else {
            return Err(format!(
                "no agent profile runs the program {}",
                start.program
            ));
        };
        let folder = self.folder(place);
        let state = self.state_of(Some(agent.as_ref()), &folder, start);
        if state == AgentState::Asking || agent.asking(&folder, identity) == Reading::Yes {
            return Err(format!(
                "the agent {identity} is asking a person; nothing was typed"
            ));
        }
        if state == AgentState::Stopped {
            return Err(format!(
                "the agent {identity} is not live; nothing was typed"
            ));
        }
        let read = self
            .held(place)
            .ok_or_else(|| format!("no place {place} stands on this host"))?;
        let Some(index) = read.index_of(identity).filter(|index| {
            read.stages[*index]
                .start
                .as_ref()
                .is_some_and(|start| start.live)
        }) else {
            return Err(format!(
                "the agent {identity} is not live; nothing was typed"
            ));
        };
        let at = self.host.now();
        let until = at + bound.unwrap_or(MESSAGE_BOUND);
        let offered = agent.deliver() == Offered::Offered;
        let mut facts = vec![Commit::of("v1.HandingMarked")
            .of_start(&read, index)
            .with("until", until + 2 * RECEIVED_WITHIN)];
        if offered {
            facts.push(Commit::of("v1.MessageOffered").of_start(&read, index).with(
                "message",
                MessageHeld {
                    words: words.to_string(),
                    at,
                    by: by.map(str::to_string),
                    taken_at: None,
                },
            ));
        }
        let act = EffectAct::Hand {
            stage: read.stages[index].name.clone(),
            start: start.n,
            end,
            words: words.to_string(),
            at,
            until,
            offered,
        };
        let key = self.begin(place, act, facts).ok_or_else(|| {
            self.take_refusal()
                .unwrap_or_else(|| format!("the words could not be handed to {identity}"))
        })?;
        Ok((key, until + 2 * RECEIVED_WITHIN))
    }

    /// Runs the hand `hand`, the effect `key`, beside the place's task,
    /// committing nothing: once the agent waits and asks nothing, within
    /// the bound, the words are sent through the terminal and read received
    /// within 60 seconds of each sending, or sent once more; where the
    /// profile takes them, the take is awaited, and read received within 60
    /// seconds of it, or put back untaken once for one more take. Run again
    /// after a restart, it reads the words received before it sends them.
    pub(crate) fn run_hand(&self, place: &PlaceId, key: &str, hand: &Hand) -> Outcome {
        let not_live = |identity: &dyn std::fmt::Display| {
            Outcome::failed(
                key,
                format!("the agent {identity} is not live; nothing was typed"),
            )
        };
        let Some(read) = self.held(place) else {
            return not_live(&hand.stage);
        };
        let Some(start) = hand
            .index(&read)
            .and_then(|index| read.stages[index].start.clone())
        else {
            return not_live(&hand.stage);
        };
        let identity = &start.identity;
        let Some(agent) = self.agent(&start.program) else {
            return Outcome::failed(
                key,
                format!("no agent profile runs the program {}", start.program),
            );
        };
        let folder = self.folder(place);
        if hand.offered {
            return self.run_take(place, key, hand, agent.as_ref(), &folder, identity);
        }
        if let Received::Received { .. } = agent.received(&folder, identity, &hand.words) {
            return Outcome::handed(key, hand.at, self.host.now());
        }
        loop {
            let state = self.state_of(Some(agent.as_ref()), &folder, &start);
            let asking = agent.asking(&folder, identity);
            if state == AgentState::Asking || asking == Reading::Yes {
                return Outcome::failed(
                    key,
                    format!("the agent {identity} is asking a person; nothing was typed"),
                );
            }
            if state == AgentState::Stopped {
                return not_live(identity);
            }
            if state == AgentState::Waiting
                && asking == Reading::No
                && agent.started(&folder, identity) == Reading::Yes
            {
                break;
            }
            if self.host.now() >= hand.until {
                return Outcome::failed(
                    key,
                    format!(
                        "the agent {identity} did not wait for input within the bound; nothing was typed"
                    ),
                );
            }
            self.host.sleep(POLL);
        }
        for _ in 0..2 {
            if let Sent::Refused { reason } = self.agent_on(&start).send(&hand.words) {
                return Outcome::failed(
                    key,
                    format!("the terminal did not send the words: {reason}"),
                );
            }
            let sent_at = self.host.now();
            loop {
                if let Received::Received { .. } = agent.received(&folder, identity, &hand.words) {
                    return Outcome::handed(key, sent_at, self.host.now());
                }
                let waited = self.host.now().saturating_sub(sent_at);
                if waited >= RECEIVED_WITHIN {
                    break;
                }
                self.host.sleep(POLL.min(RECEIVED_WITHIN - waited));
            }
        }
        Outcome::failed(
            key,
            format!("the agent {identity} did not receive the words"),
        )
    }

    /// [`Engine::run_hand`]'s run where the profile takes the words: the
    /// place's state read until its message is taken, then the words read
    /// received within 60 seconds of the take; a take not received the
    /// first time put back untaken, which leaves the effect open for one
    /// more take, and refused the second; refused with nothing typed where
    /// the bound passes untaken.
    fn run_take(
        &self,
        place: &PlaceId,
        key: &str,
        hand: &Hand,
        agent: &dyn Agent,
        folder: &str,
        identity: &Identity,
    ) -> Outcome {
        loop {
            let Some(read) = self.held(place) else {
                return Outcome::failed(
                    key,
                    format!("the agent {identity} is not live; nothing was typed"),
                );
            };
            let Some((index, message)) = hand.message(&read) else {
                return Outcome::failed(
                    key,
                    format!("the agent {identity} is not live; nothing was typed"),
                );
            };
            if let Some(taken_at) = message.taken_at {
                loop {
                    if let Received::Received { .. } = agent.received(folder, identity, &hand.words)
                    {
                        return Outcome::handed(key, taken_at, self.host.now());
                    }
                    let waited = self.host.now().saturating_sub(taken_at);
                    if waited >= RECEIVED_WITHIN {
                        break;
                    }
                    self.host.sleep(POLL.min(RECEIVED_WITHIN - waited));
                }
                if self.untaken(&read, hand) >= 1 {
                    return Outcome::failed(
                        key,
                        format!("the agent {identity} did not receive the words, taken twice"),
                    );
                }
                return Outcome::step(
                    key,
                    Commit::of("v1.MessageUntaken")
                        .of_start(&read, index)
                        .with("words", &hand.words)
                        .with("offered_at", hand.at),
                );
            }
            if self.host.now() >= hand.until {
                return Outcome::failed(
                    key,
                    format!(
                        "the agent {identity} did not take the words within the bound; nothing was typed"
                    ),
                )
                .only_untaken();
            }
            self.host.sleep(POLL);
        }
    }

    /// How often the message `hand` offered was put back untaken.
    fn untaken(&self, read: &HeldState, hand: &Hand) -> usize {
        let Some(id) = read.store_id() else {
            return 0;
        };
        self.drive
            .events(id)
            .unwrap_or_default()
            .iter()
            .filter(|event| {
                matches!(event, Event::MessageUntaken(untaken)
                    if *untaken.words == hand.words
                        && u64::try_from(*untaken.offered_at).ok() == Some(hand.at))
            })
            .count()
    }

    /// Concludes the hand `hand`, the effect `key`, with `outcome`, decided
    /// against the place's state in one commit: a take put back untaken
    /// while its message stands taken, the effect left open; words received
    /// with the start's handing mark cleared, the offered message off the
    /// start, and an answer recorded on the stop-short it answers, its
    /// start's answers counted, the stage carried on and each hold on it
    /// ended; a failure with the mark cleared, the message taken back and
    /// the answer's claim let go. A bound passed untaken while the message
    /// stands taken concludes nothing, so its effect runs again and reads
    /// it taken. True where it committed.
    pub(crate) fn conclude_hand(
        &self,
        place: &PlaceId,
        key: &str,
        hand: &Hand,
        outcome: Outcome,
    ) -> bool {
        self.act_on(place, |held| {
            if !held.effects.contains_key(key) {
                return (false, vec![]);
            }
            let message = hand.offered.then(|| hand.message(held)).flatten();
            if outcome.name() == "v1.MessageUntaken" {
                return match message {
                    Some((_, message)) if message.taken_at.is_some() => {
                        (true, vec![outcome.into_commit()])
                    }
                    _ => (false, vec![]),
                };
            }
            if outcome.only_untaken
                && message
                    .as_ref()
                    .is_some_and(|(_, message)| message.taken_at.is_some())
            {
                return (false, vec![]);
            }
            let mut ending = vec![];
            if let Some(index) = hand.index(held) {
                let marked = held.stages[index]
                    .start
                    .as_ref()
                    .is_some_and(|start| start.handing.is_some());
                if marked {
                    ending.push(Commit::of("v1.HandingMarked").of_start(held, index));
                }
            }
            if let Some((index, _)) = &message {
                ending.push(
                    Commit::of("v1.MessageTakenBack")
                        .of_start(held, *index)
                        .with("words", &hand.words)
                        .with("offered_at", hand.at),
                );
            }
            let handed = outcome.received();
            let mut commit = outcome.into_commit();
            if let Some(handed) = handed {
                if hand.end.is_some() {
                    match answer_facts(held, hand, handed) {
                        Some(facts) => ending.extend(facts),
                        None => {
                            commit = Commit::of("v1.EffectFailed").with(
                                "words",
                                format!(
                                    "the stage {} of {place} moved on before its answer was recorded",
                                    hand.stage
                                ),
                            );
                        }
                    }
                }
            }
            if commit.name() == "v1.EffectFailed" {
                if let Some(end) = &hand.end {
                    let claimed = held
                        .ends
                        .iter()
                        .any(|held| held.of.end_key().to_string() == *end && held.claim.is_some());
                    if claimed {
                        ending.push(Commit::of("v1.AnswerClaimLet").with("key", end));
                    }
                }
            }
            let mut facts = vec![commit.with("effect", key)];
            facts.extend(ending);
            (true, facts)
        })
        .unwrap_or(false)
    }

    /// The host's clock now, as the engine reads it, by which an awaited
    /// effect's bound passes.
    pub fn now(&self) -> Seconds {
        self.host.now()
    }

    /// The answer of the act `act` on the place that began the side effect
    /// `key`: the answer at once where it and each effect its conclusions
    /// began have ended, else `Awaiting` them, which flume host reads in the
    /// place's task until they have.
    pub(crate) fn awaiting(&self, place: &PlaceId, key: &str, act: Act) -> Answer {
        let trace = self
            .held(place)
            .and_then(|held| held.store_id().map(String::from));
        self.awaiting_traced(place, key, act, trace)
    }

    /// The answer of the act `act` as [`Engine::awaiting`] gives it, the
    /// place's id in flume's store `trace` read before the act, since a
    /// tidy the act began may have removed it from the tables.
    pub(crate) fn awaiting_traced(
        &self,
        place: &PlaceId,
        key: &str,
        act: Act,
        trace: Option<String>,
    ) -> Answer {
        self.awaited_in(place, key, act, trace.as_deref())
            .unwrap_or_else(|| Answer::Awaiting {
                place: place.clone(),
                effect: key.to_string(),
                act,
                until: self.host.now() + crate::READY_BOUND,
                trace,
                tidy: None,
            })
    }

    /// The answer of a tidy whose report so far is `tidy`, once each tidy it
    /// names running has ended: the report with each one's added; none
    /// while one runs.
    pub fn awaited_tidy(&self, tidy: &crate::Tidied) -> Option<Answer> {
        let mut report = tidy.clone();
        report.tidying.clear();
        for running in &tidy.tidying {
            match self.awaited_in(
                &running.place,
                &running.effect,
                Act::Tidy,
                running.trace.as_deref(),
            )? {
                Answer::Tidied { tidy } => report.add(tidy),
                refused => {
                    if let Some(reason) = refused.refusal() {
                        self.log(&format!(
                            "the tidy of the place {} ended: {reason}",
                            running.place
                        ));
                    }
                }
            }
        }
        Some(Answer::Tidied { tidy: report })
    }

    /// The answer of the act `act` that began the effect `effect`, as
    /// [`Engine::awaited_in`] reads it with the place standing in the
    /// tables.
    pub fn awaited(&self, place: &PlaceId, effect: &str, act: Act) -> Option<Answer> {
        self.awaited_in(place, effect, act, None)
    }

    /// The answer of the act `act` that began the effect `effect` on the
    /// place, whose id in flume's store is `trace` where it is known, once
    /// that effect and each effect its conclusions began, a make, a
    /// branch's open, a readiness, a start, a close, a prompt's send, a tidy
    /// or a removal, has ended:
    /// read from the outcomes committed since its beginning. Refused in the
    /// words of a close or another such effect that failed, and for a
    /// retry or a resume of a start not opened or refused; a launch's
    /// place, a drop's, a done's or a tidy's report, or the place's
    /// status. None while one runs.
    pub fn awaited_in(
        &self,
        place: &PlaceId,
        effect: &str,
        act: Act,
        trace: Option<&str>,
    ) -> Option<Answer> {
        let read = self.held(place);
        if let Some(read) = &read {
            let runs = read
                .effects
                .iter()
                .any(|(key, open)| key == effect || chained(&open.act));
            if runs {
                return None;
            }
        }
        let trace = trace.map(String::from).or_else(|| {
            read.as_ref()
                .and_then(|read| read.store_id().map(String::from))
        });
        let Some(trace) = trace else {
            return Some(Answer::refused(format!(
                "no place {place} stands on this host"
            )));
        };
        let events = self.drive.events(&trace).unwrap_or_default();
        let since = events
            .iter()
            .position(|event| {
                event.name() == "v1.EffectBegun" && event.json()["effect"]["key"] == effect
            })
            .unwrap_or(0);
        let after = &events[since..];
        if let Some(refused) = refusal_in(place, after, effect, act, read.as_ref()) {
            return Some(Answer::refused(refused));
        }
        Some(match act {
            Act::Launch => match &read {
                Some(read) => Answer::Launched {
                    place: self.place_status(read),
                },
                None => Answer::refused(format!("no place {place} stands on this host")),
            },
            Act::Drop | Act::Done => Answer::Acted {
                act,
                place: place.clone(),
                status: read.as_ref().map(|read| self.place_status(read)),
                tidy: Some(tidy_report(place, after, read.as_ref())),
            },
            Act::Tidy => Answer::Tidied {
                tidy: tidy_report(place, after, read.as_ref()),
            },
            _ if read.is_none() => Answer::refused(format!("no place {place} stands on this host")),
            _ => self.acted(act, place),
        })
    }

    /// Where the agent `identity` stops short while a hand of its start
    /// answering its last stop-short stands open, the agent took that
    /// answer: the hand is concluded as received now, its answer recorded,
    /// before the stop-short is taken, so no stop-short waits on the act
    /// that handed the answer.
    pub(crate) fn conclude_answering(&self, place: &PlaceId, identity: &Identity) {
        let Some(read) = self.held(place) else {
            return;
        };
        let Some(index) = read.index_of(identity) else {
            return;
        };
        let Some(n) = read.stages[index].start.as_ref().map(|start| start.n) else {
            return;
        };
        let open = read.effects.iter().find_map(|(key, effect)| {
            Hand::of(&effect.act)
                .filter(|hand| {
                    hand.end.is_some() && hand.start == n && hand.stage == read.stages[index].name
                })
                .map(|hand| (key.clone(), hand))
        });
        if let Some((key, hand)) = open {
            let now = self.host.now();
            self.conclude_hand(place, &key, &hand, Outcome::handed(&key, hand.at, now));
        }
    }
}

/// The facts of the answer `hand` handed as `handed`, recorded on the
/// stop-short it answers: the answer as the request that asked it holds
/// it, the retry of its stage or the message asked last; none where the
/// place moved on, its stage no longer ended short under the hand's start,
/// or the stop-short holds an answer.
fn answer_facts(held: &HeldState, hand: &Hand, handed: Handed) -> Option<Vec<Commit>> {
    let index = held
        .stages
        .iter()
        .position(|stage| stage.name == hand.stage)?;
    // A simple kind's place has moved on once another stage is its current
    // one; a statechart kind's sessions stand side by side.
    let moved_on = !held.place.materials.kind.is_statechart() && held.current != Some(index);
    if held.phase != Phase::Live || moved_on {
        return None;
    }
    let stage = &held.stages[index];
    if stage.state != StageState::EndedShort {
        return None;
    }
    // A settle that read the agent let go since, its session ended, as the
    // settle its own quiet starts reads it once it delivers on the answer
    // and ends, ended it after it took the answer: the stage carries on
    // under its start.
    let ended = stage.end.as_ref().is_some_and(|end| {
        end.closed
            .is_some_and(|closed| matches!(closed.by, ClosedBy::AgentEnded) && !closed.left_in_pane)
    });
    stage
        .start
        .as_ref()
        .filter(|start| start.n == hand.start && (start.live || ended))?;
    let end = hand.end.as_deref()?;
    let recorded = held
        .ends
        .iter()
        .rev()
        .find(|held| held.answer.is_none() && held.of.end_key().to_string() == end)?;
    let asked = held.asked.iter().rev().find(|asked| match asked.act {
        Act::Retry => asked.stage.as_deref() == Some(hand.stage.as_str()),
        Act::Message => true,
        _ => false,
    })?;
    let mut facts = vec![
        Commit::of("v1.AnswerTaken")
            .with("key", recorded.of.end_key().to_string())
            .with(
                "answer",
                AnswerHeld {
                    words: asked.words.clone().unwrap_or_default(),
                    act: asked.act,
                    at: asked.at,
                    session: Some(handed),
                    by: asked.by.clone(),
                    key: asked.key.clone(),
                },
            ),
        Commit::of("v1.AgentAnswered")
            .of_start(held, index)
            .with("kept_open", true),
    ];
    let on = HoldOn::Stage {
        stage: stage.name.clone(),
    };
    if held.holds.iter().any(|hold| hold.on == on) {
        facts.push(hold_lifted(&on));
    }
    Some(facts)
}

/// Whether an act's answer waits on the effect `act` its conclusions began:
/// a make, a branch's open, a readiness, a start, a close, a start's
/// prompt's send, a tidy or a place's removal.
pub(crate) fn chained(act: &EffectAct) -> bool {
    matches!(
        act,
        EffectAct::Make
            | EffectAct::OpenBranch { .. }
            | EffectAct::Ready { .. }
            | EffectAct::Start { .. }
            | EffectAct::Close { .. }
            | EffectAct::Prompt { .. }
            | EffectAct::Tidy
            | EffectAct::Remove { .. }
    )
}

/// The words refusing the act `act` from the events `after` of its place,
/// committed since it began the effect `effect`: the failure of that
/// effect, or of a make, a branch's open, a start or a close its
/// conclusions began, a close's naming its agent; for a retry or a resume,
/// a start the terminal did not open, or a stage's start refused naming
/// the part of its prompt or the setting at fault.
fn refusal_in(
    place: &PlaceId,
    after: &[flume_seams::Event],
    effect: &str,
    act: Act,
    read: Option<&HeldState>,
) -> Option<String> {
    let begun = |key: &serde_json::Value| {
        after
            .iter()
            .find(|event| event.name() == "v1.EffectBegun" && event.json()["effect"]["key"] == *key)
            .map(|event| event.json()["effect"].clone())
    };
    let starts = matches!(act, Act::Retry | Act::Resume | Act::Message);
    for event in after {
        let json = event.json();
        match event.name() {
            "v1.EffectFailed" => {
                let words = json["words"].as_str().unwrap_or_default().to_string();
                let Some(begun) = begun(&json["effect"]) else {
                    continue;
                };
                let own = json["effect"] == effect;
                match begun["act"].as_str().unwrap_or_default() {
                    "close" => {
                        let stage = begun["stage"].as_str().unwrap_or_default();
                        let agent = read
                            .and_then(|read| read.stages.iter().find(|held| held.name == stage))
                            .and_then(|held| held.start.as_ref())
                            .filter(|start| begun["start"] == start.n)
                            .map_or_else(
                                || format!("of the stage {stage}"),
                                |start| start.identity.to_string(),
                            );
                        return Some(format!("the agent {agent} did not end: {words}"));
                    }
                    // A make's words name no path; its refusal names the
                    // place it did not make.
                    "make" => return Some(not_made(place, &words)),
                    "open-branch" | "start" => return Some(words),
                    _ if own => return Some(words),
                    _ => {}
                }
            }
            "v1.AgentNotOpened" if starts => {
                return Some(json["failure"].as_str().unwrap_or_default().to_string());
            }
            "v1.StartRefused" if starts => {
                let stage = json["stage"].as_str().unwrap_or_default();
                if let Some(part) = json["part"].as_str() {
                    return Some(format!(
                        "the stage {stage}'s prompt asks for {part}, which has nothing to fill it"
                    ));
                }
                if let Some(setting) = json["setting"].as_str() {
                    return Some(setting.to_string());
                }
            }
            _ => {}
        }
    }
    None
}

/// The refusal of a launch whose make failed in `words`, naming the place
/// `place` it did not make, by its location.
pub(crate) fn not_made(place: &PlaceId, words: &str) -> String {
    format!("the place {place} was not made: {words}")
}

/// The report of the tidy of the place `place` from the events `after` of
/// it: what its last `TidyEnded` says it removed and kept, each branch kept
/// and each terminal tidied; why its tidy keeps it as its state reads, its
/// materials read, where the place stands kept.
fn tidy_report(
    place: &PlaceId,
    after: &[flume_seams::Event],
    read: Option<&HeldState>,
) -> crate::Tidied {
    let mut tidied = crate::Tidied::default();
    if let Some(ended) = after
        .iter()
        .rev()
        .find(|event| event.name() == "v1.TidyEnded")
    {
        tidied.add(crate::tidy::report_of(place, &ended.json()));
    }
    if let Some(Phase::Over {
        kept: Some(why), ..
    }) = read.map(|read| &read.phase)
    {
        tidied.removed.retain(|removed| removed != place);
        tidied.kept = vec![crate::KeptPlace {
            place: place.clone(),
            why: why.clone(),
        }];
    }
    tidied
}

impl Engine {
    /// The report of the place's last tidy, read from its events in flume's
    /// store by its id `trace`, as [`tidy_report`] gives it.
    pub(crate) fn tidy_report_in(
        &self,
        place: &PlaceId,
        trace: Option<&str>,
        read: Option<&HeldState>,
    ) -> crate::Tidied {
        let events = trace
            .map(|trace| self.drive.events(trace).unwrap_or_default())
            .unwrap_or_default();
        tidy_report(place, &events, read)
    }
}
