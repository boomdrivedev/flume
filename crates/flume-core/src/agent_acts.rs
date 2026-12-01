//! What an agent's program asks of flume (41, 42, 110, 115, 131): a
//! stop-short, taken only under the current start's identity and secret
//! while its agent is live, saying whether it needs an answer or found
//! work, and naming, where it names one, the role its words are for among
//! those its start's prompt listed; and the stop check, which keeps at
//! work an agent that would go quiet with its deliverable missing and
//! nothing said. An agent that stops short needing an answer, found work
//! from a stage before the kind's last among it, is kept open for that
//! answer where its start's terminal hands a running agent words (131,
//! 198).

use crate::prompt::{addressed, group_text, listed_names};
use crate::reading::find_group;
use crate::start::Starts;
use crate::{Act, Answer, Commit, Decision, Engine, KEEP_OPEN, POLL};
use flume_seams::*;

/// How long a stop-short its agent makes in its session after taking an
/// answer waits for the act that handed it the answer to record it: that
/// act reads the answer received every [`POLL`] seconds and records it at
/// once (42, 53; design 4).
pub const ANSWER_RECORDED_WITHIN: Seconds = 2 * POLL;

impl Engine {
    /// The place and stage index whose live current start `identity`
    /// names.
    pub(crate) fn current_start(&self, identity: &str) -> Option<(HeldState, usize)> {
        self.read_every().into_iter().find_map(|read| {
            let held = read;
            // A statechart place's sessions run side by side, each its own
            // live start; a simple kind's place has its current one (30,
            // 175).
            let (index, _) = held
                .live_starts()
                .find(|(_, start)| start.identity.to_string() == identity)?;
            (held.chart.is_some() || held.current == Some(index)).then_some((held, index))
        })
    }

    /// An agent's stop-short, with its identity, its start's secret, its
    /// words and whether it needs an answer or found work: the stage ends
    /// short with the words whole, the kind and a repetition's task group
    /// (142), and no next stage starts, except that found work from the
    /// kind's last stage starts its fix round once the agent is quiet,
    /// where the fix round is a stage before it; found work from any other
    /// stage, and from a last stage that is its kind's own fix round, is
    /// taken as needing an answer (41, 42, 131). One that needs an answer,
    /// found work so taken among it, keeps its agent open for the answer
    /// until now and the start's `keep_open`, where the terminal its start
    /// opened in hands a running agent words, and records that time on the
    /// end; none is kept open otherwise (53, 95, 198, C.5). A stop-short
    /// from an agent kept open, its stage still ended short, first waits
    /// for the act that handed it an answer to record it, as
    /// [`Engine::once_answered`] reads it, and is refused where none does
    /// (42, 53).
    pub fn needs(&self, identity: &str, secret: &str, words: &str, kind: StopKind) -> Answer {
        self.needs_to(identity, secret, words, kind, None)
    }

    /// An agent's stop-short as [`Engine::needs`] takes it, naming by `to`
    /// the role its words are for, where it names one: a role alone the
    /// place's own stream's, an address any stream's, and either taken only
    /// among those its start's prompt listed. Its end records the address
    /// whole and goes to it alone, in place of the place's recipients. A
    /// name the prompt did not list is refused, naming those it did, and
    /// the stage goes on (41, 43, 132).
    pub fn needs_to(
        &self,
        identity: &str,
        secret: &str,
        words: &str,
        kind: StopKind,
        to: Option<&str>,
    ) -> Answer {
        self.settle_attended();
        let Some((held, index)) = self.current_start(identity) else {
            return Answer::refused(format!(
                "no live agent of a place's current stage is {identity}"
            ));
        };
        if held.stages[index]
            .start
            .as_ref()
            .is_none_or(|start| start.secret.0 != secret)
        {
            return Answer::refused(format!("the secret is not {identity}'s start's"));
        }
        let Some((held, index)) = self.once_answered(identity, held, index) else {
            return Answer::refused(format!(
                "no live agent of a place's current stage is {identity}"
            ));
        };
        let start = held.stages[index].start.clone().expect("a live start");
        let agent = self.agent(&start.program);
        let folder = self.folder(&held.place.id);
        if self.state_of(agent.as_deref(), &folder, &start) == AgentState::Stopped {
            return Answer::refused(format!("the agent {identity} is not live"));
        }
        let stream = &held.place.stream.name;
        let addressee = to.map(|to| addressed(to, stream));
        // The agent's request, committed before anything acts on it
        // (design 4).
        let said = Commit::of("v1.NeedsSaid")
            .with("stage", &held.stages[index].name)
            .with("start", start.n)
            .with("words", words)
            .with("needs", kind)
            .with("addressee", &addressee);
        if let Err(why) = self.commit_request(&held.place.id, said) {
            return Answer::refused(why);
        }
        if let Some(addressee) = &addressee {
            if !start.may_name.contains(addressee) {
                let to = to.unwrap_or_default();
                return Answer::refused(if start.may_name.is_empty() {
                    format!(
                        "the stop-short names `{to}`, and its prompt listed no role it may name: stop short naming none"
                    )
                } else {
                    format!(
                        "the stop-short names `{to}`, which its prompt did not list: it may name {}, or none",
                        listed_names(&start.may_name, stream)
                    )
                });
            }
        }
        let id = held.place.id.clone();
        let made = self.stage_made(&held, &start);
        // Found work from a statechart kind's session ends its stage, sent
        // back or stopped, and asks no answer (131, 175).
        let answers = kind == StopKind::NeedsAnswer
            || (held.chart.is_none() && !crate::submit::found_goes_back(&held, index));
        let open_until = (answers && self.sends(&start))
            .then(|| self.host.now().saturating_add(keep_open(&start)));
        // The agent stops short with words its prompt gave it, which no
        // settle may yet have read received: its receipt is read from the
        // agent now and recorded with the end, so its deliver part takes
        // the answer it is kept open for (38, 42, 215).
        let receipt = agent
            .as_deref()
            .filter(|_| start.prompt.received_at.is_none())
            .and_then(
                |agent| match agent.received(&folder, &start.identity, &start.prompt.text) {
                    Received::Received { record } => Some(record),
                    _ => None,
                },
            );
        let now = self.host.now();
        let taken = self
            .decide(&id, Commit::of("v1.AgentRead"), |held| {
                let Some(index) = held.index_of(&start.identity) else {
                    return Decision::Keep(false);
                };
                let stage = &mut held.stages[index];
                if !stage.state.running() {
                    return Decision::Keep(false);
                }
                if let (Some(record), Some(start)) = (&receipt, stage.start.as_mut()) {
                    if start.prompt.received_at.is_none() {
                        crate::deliver::received_now(start, record, now);
                    }
                }
                stage.state = StageState::EndedShort;
                stage.end = Some(StageEnd {
                    words: Some(words.to_string()),
                    needs: Some(kind),
                    addressee: addressee.clone(),
                    made: made.clone().into(),
                    group: start.group.clone(),
                    open_until,
                    ..StageEnd::default()
                });
                Decision::Commit(true)
            })
            .unwrap_or(false);
        if !taken {
            return Answer::refused(format!("the stage of {identity} is not running"));
        }
        self.acted(Act::Needs, &id)
    }

    /// The place and stage index of the live current start `identity`
    /// names, `held` and `index` as first read, once an answer its agent
    /// took in its session is recorded: while its stage still reads ended
    /// short and its agent kept open, the agent stops short again only on
    /// words handed to it, which the act that handed them records within
    /// [`POLL`] seconds of reading them received, so the place is read
    /// again each second, for up to [`ANSWER_RECORDED_WITHIN`], until its
    /// stage runs again or its agent is no longer kept open; none where the
    /// start is no longer the place's live current one (42, 53; design 4).
    fn once_answered(
        &self,
        identity: &str,
        held: HeldState,
        index: usize,
    ) -> Option<(HeldState, usize)> {
        let began = self.host.now();
        let (mut held, mut index) = (held, index);
        while held.stages[index].state == StageState::EndedShort
            && self.kept_open(&held).is_some()
            && self.host.now().saturating_sub(began) < ANSWER_RECORDED_WITHIN
        {
            self.host.sleep(1);
            (held, index) = self.current_start(identity)?;
        }
        Some((held, index))
    }

    /// Whether the terminal the start opened its agent in hands a running
    /// agent words, as a message's send does; not where no profile answers
    /// for that terminal now (95, 190, 198).
    fn sends(&self, start: &StartHeld) -> bool {
        self.terminal_of(start)
            .is_ok_and(|terminal| terminal.sends())
    }

    /// The place's own folder, where the agent of the live current start
    /// `identity` names keeps its record, given only with that start's
    /// secret: the folder an agent program's acks and marks are written in
    /// (128, 135).
    pub fn agent_folder(&self, identity: &str, secret: &str) -> Result<String, String> {
        let Some((held, index)) = self.current_start(identity) else {
            return Err(format!(
                "no live agent of a place's current stage is {identity}"
            ));
        };
        let start = held.stages[index].start.as_ref().expect("a live start");
        if start.secret.0 != secret {
            return Err(format!("the secret is not {identity}'s start's"));
        }
        Ok(self.folder(&held.place.id))
    }

    /// The place's own folder and the start's record of what the agent of
    /// the live current start `identity` names is to run under, given only
    /// with that start's secret, so the agent program compares its own
    /// start with it before it says it started (128, 135, 161).
    pub fn start_record(
        &self,
        identity: &str,
        secret: &str,
    ) -> Result<(String, StartRecord), String> {
        let Some((held, index)) = self.current_start(identity) else {
            return Err(format!(
                "no live agent of a place's current stage is {identity}"
            ));
        };
        let start = held.stages[index].start.as_ref().expect("a live start");
        if start.secret.0 != secret {
            return Err(format!("the secret is not {identity}'s start's"));
        }
        Ok((self.folder(&held.place.id), start.start_record.clone()))
    }

    /// The stop check: words naming the deliverable, each thing the stage
    /// declares it makes with no line, and the way to stop short, for an
    /// agent of a stage that is not a conversation, about to go quiet
    /// with its deliverable missing or a thing unmade, nothing said, no
    /// own work and no question open; none otherwise (110, 115, 129).
    pub fn stop_check(&self, identity: &str) -> Answer {
        let words = self.stop_words(identity);
        Answer::StopCheck { words }
    }

    fn stop_words(&self, identity: &str) -> Option<String> {
        let (held, index) = self.current_start(identity)?;
        let place = &held.place;
        let declared = held.declared(index);
        if declared.conversation || !held.stages[index].state.running() {
            return None;
        }
        let start = held.stages[index].start.as_ref()?;
        let agent = self.agent(&start.program)?;
        let folder = self.folder(&place.id);
        if agent.started_without(&folder, &start.identity).is_some() {
            return None;
        }
        if agent.own_work(&folder, &start.identity) != Reading::No
            || agent.asking(&folder, &start.identity) != Reading::No
        {
            return None;
        }
        let bound = self.bound(place).ok()?;
        let facts = self.facts(&held, &bound, Some(index));
        if facts.delivered {
            return None;
        }
        let stop_short = agent.stop_short(&start.identity);
        let unmade = (!facts.unmade.is_empty()).then(|| {
            format!(
                "It makes {} besides, and {} holds no line naming {} since the stage started: write one JSON line for each thing, its name and what it is, with its address, or the branch and revision that bring it up.",
                facts.unmade.join(", "),
                self.made_path(&place.id),
                if facts.unmade.len() == 1 { "it" } else { "each" },
            )
        });
        if facts.deliverable {
            return Some(format!(
                "The {} stage's deliverable is not yet made. {} Do so before you stop, or stop short: {stop_short}",
                declared.name,
                unmade?,
            ));
        }
        let change = bound.change.as_ref().map(|change| change.path(&place.name));
        let change = change.as_deref().unwrap_or("the place's change");
        let what = match declared.deliverables.first()? {
            Deliverable::Commits => format!(
                "commits: a commit on {} made since the stage started",
                place.branch
            ),
            Deliverable::ChangeWritten => format!(
                "change written: the change {change}, its planning complete, in a commit made since the stage started"
            ),
            Deliverable::TasksTicked => match start.group.as_ref().filter(|_| declared.repeats) {
                Some(group) => group_words(group, facts.change.as_ref(), change),
                None => format!(
                    "tasks ticked: every task of the change {change} ticked, in a commit made since the stage started"
                ),
            },
            Deliverable::ChangeArchived => format!(
                "change archived: the change {change} archived on {}, in a commit made since the stage started",
                place.branch
            ),
            Deliverable::Report { path } => format!(
                "report: the file {} written since the stage started",
                self.report_path(place, path)
            ),
            Deliverable::CommittedReport { path } => format!(
                "committed report: the file {path} in a commit made since the stage started"
            ),
            Deliverable::Unreadable { .. } => return None,
        };
        let unmade = unmade
            .map(|unmade| format!(" {unmade}"))
            .unwrap_or_default();
        Some(format!(
            "The {} stage's deliverable does not exist yet. It is {what}.{unmade} Deliver it before you stop, or stop short: {stop_short}",
            declared.name,
        ))
    }
}

/// How long the start's agent is kept open once it stops short needing an
/// answer: its settings' `keep_open` as resolved at its start, and
/// flume's own hour for a start written before it resolved one, or one
/// whose value no longer reads (32, 198).
fn keep_open(start: &StartHeld) -> Seconds {
    start
        .settings
        .keep_open
        .as_deref()
        .and_then(|given| read_span(given).ok())
        .unwrap_or(KEEP_OPEN)
}

/// What a repetition delivers, in the stop check's words: its group, by
/// its number and title, every task of it ticked in a commit made since
/// it started, and the tasks of it left unticked at the head; or, where
/// the change no longer holds the group, that its heading is to stay as
/// it was (110, 140).
fn group_words(group: &GroupHeld, change: Option<&ChangeRead>, path: &str) -> String {
    let named = group_text(Some(group));
    let named = named.lines().next().unwrap_or_default();
    let facts = match change {
        Some(ChangeRead::Read { facts }) => Some(facts),
        _ => None,
    };
    let left = facts.and_then(|facts| {
        find_group(facts, group).map(|at| {
            facts
                .tasks_of(at)
                .filter(|task| !task.ticked)
                .map(|task| task.text.clone())
                .collect::<Vec<_>>()
        })
    });
    let left = match left {
        Some(left) if left.is_empty() => String::new(),
        Some(left) => format!(". Left unticked: {}", left.join("; ")),
        None if facts.is_some() => format!(
            ". The change no longer holds {named}: leave its heading as it was, and tick its tasks: {}",
            group.tasks.join("; ")
        ),
        None => String::new(),
    };
    format!(
        "tasks ticked: every task of your task group, {named}, of the change {path} ticked, in a commit made since the stage started{left}"
    )
}
