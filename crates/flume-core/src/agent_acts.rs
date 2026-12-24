//! What an agent's program asks of flume: a stop-short, taken only under
//! the current start's identity and secret while its agent is live
//! (an-agent-stops-short-only-through-flume-with-its-starts-secret),
//! saying whether it needs an answer or found work, and naming, where it
//! names one, the role its words are for among those its start's prompt
//! listed; and the stop check, which keeps at work an agent that would go
//! quiet with its deliverable missing and nothing said. An agent that
//! stops short needing an answer, found work from a stage before the
//! kind's last among it, is kept open for that answer where its start's
//! terminal hands a running agent words
//! (an-agent-that-needs-an-answer-is-kept-open-for-a-time).

use crate::joined::SharedState;
use crate::machine::asks::requests::{Stopped, StoppedShort};
use crate::machine::words::unsayable;
use crate::open_sessions::open_question;
use crate::prompt::{addressed, group_text, listed_names};
use crate::reading::{find_group, Facts};
use crate::start::Starts;
use crate::{Act, Answer, Bound, Engine, KEEP_OPEN, POLL};
use flume_seams::*;

/// How long a stop-short its agent makes in its session after taking an
/// answer waits for the act that handed it the answer to record it: that
/// act reads the answer received every [`POLL`] seconds and records it at
/// once.
pub const ANSWER_RECORDED_WITHIN: Seconds = 2 * POLL;

impl Engine {
    /// The place and stage index whose live current start `identity`
    /// names.
    pub(crate) fn current_start(&self, identity: &str) -> Option<(SharedState, usize)> {
        self.store.read_every().into_iter().find_map(|read| {
            let held = read.state;
            // A statechart place's sessions run side by side, each its
            // own live start; a simple kind's place has its current one.
            let (index, _) = held
                .live_starts()
                .find(|(_, start)| start.identity.to_string() == identity)?;
            (held.chart.is_some() || held.current == Some(index)).then_some((held, index))
        })
    }

    /// An agent's stop-short, with its identity, its start's secret, its
    /// words and whether it needs an answer or found work: the stage ends
    /// short with the words whole, the kind and a repetition's task
    /// group, and no next stage starts, except that found work from the
    /// kind's last stage starts its fix round once the agent is quiet,
    /// where the fix round is a stage before it; found work from any
    /// other stage, and from a last stage that is its kind's own fix
    /// round, is taken as needing an answer
    /// (flume-runs-a-stage-again-on-its-own-only-for-a-failed-submission-or-a-found).
    /// One that needs an answer, found work so taken among it, keeps its
    /// agent open for the answer until now and the start's `keep_open`,
    /// where the terminal its start opened in hands a running agent
    /// words, and records that time on the end; none is kept open
    /// otherwise. A stop-short from an agent whose question is open is that
    /// question where it reads the same to a person, and nothing of it
    /// changes (each-wait-of-a-place-on-its-caller-is-one-question). Any
    /// other takes its place, under a key of its own
    /// (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
    /// Where an answer to the open one is being taken, it first waits for
    /// the act that handed the answer to record it, as
    /// [`Engine::once_answered`] reads it, and any question is refused,
    /// saying so, where the take still holds. The open question asked again is
    /// refused too where it took its answer since this ask began, and is no
    /// new one.
    pub fn needs(&self, identity: &str, secret: &str, words: &str, kind: StopKind) -> Answer {
        self.needs_to(identity, secret, words, kind, None)
    }

    /// An agent's stop-short as [`Engine::needs`] takes it, naming by
    /// `to` the role its words are for, where it names one: a role alone
    /// a role of the stream its agent opened in, its start's, else the
    /// place's for a start that records none, which a live control's move
    /// leaves it in; an address any stream's; and either taken only among
    /// those its start's prompt listed
    /// (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents). Its end records
    /// the address whole and goes to it alone, in place of the place's
    /// recipients. A name the prompt did not list is refused, naming
    /// those it did, and the stage goes on.
    pub fn needs_to(
        &self,
        identity: &str,
        secret: &str,
        words: &str,
        kind: StopKind,
        to: Option<&str>,
    ) -> Answer {
        self.stopped_short(identity, secret, words, None, kind, to)
    }

    /// An agent's stop-short that asks its question as a set, `set` its JSON
    /// in the form that each store has, to the role `to` where it names one,
    /// as [`Engine::needs_to`] takes one. Its words are the set as one text,
    /// for whoever knows only the text. A set that the form refuses, that
    /// nobody could answer, or that holds a path of the computer or a secret,
    /// is refused, naming each thing to mend, and the stage goes on
    /// (a-question-has-one-form-in-each-store-and-on-each-page).
    pub fn needs_set(&self, identity: &str, secret: &str, set: &str, to: Option<&str>) -> Answer {
        let set = match QuestionSet::read(set) {
            Ok(set) => set,
            Err(why) => return Answer::refused(why),
        };
        if let Some(why) = set.follows().and_then(|id| self.follows_none(identity, id)) {
            return Answer::refused(why);
        }
        let words = set.text();
        let kind = StopKind::NeedsAnswer;
        self.stopped_short(identity, secret, &words, Some(set), kind, to)
    }

    /// Why a set of the agent `identity` that asks the question `id` again
    /// is not asked: its place holds no such question that a person asked
    /// back on (a-question-has-one-form-in-each-store-and-on-each-page).
    /// None where it does, or no place stands for the agent, which
    /// [`Engine::stopped_short`] refuses.
    fn follows_none(&self, identity: &str, id: &str) -> Option<String> {
        let (held, _) = self.current_start(identity)?;
        let asked = crate::drive::held_questions(&held);
        let asked = asked.into_iter().find(|asked| asked.facts.id == id);
        let why = match asked.map(|asked| asked.facts) {
            Some(facts) if facts.asked_back.is_some() => return None,
            Some(facts) if facts.answer.is_some() => "was answered, so nobody asked back on it",
            Some(_) => "is open, so nobody asked back on it",
            None => "is no question of this place",
        };
        Some(format!(
            "`follows` names the question {id}, which {why}: name the id that came with what the person asked back, or leave out `follows` and `replies`"
        ))
    }

    fn stopped_short(
        &self,
        identity: &str,
        secret: &str,
        words: &str,
        set: Option<QuestionSet>,
        kind: StopKind,
        to: Option<&str>,
    ) -> Answer {
        // The question that is open as its agent asks: an answer to it can be
        // recorded from here on, before this ask is.
        let asked_on = self.current_start(identity).and_then(|(held, index)| {
            let open = open_question(&held, index)?;
            Some(open.of.end_key())
        });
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
        if let Some(why) = set
            .as_ref()
            .and_then(|set| unsayable(set, &self.known_words(&held)))
        {
            return Answer::refused(why);
        }
        let Some((held, index)) = self.once_answered(identity, held, index) else {
            return Answer::refused(format!(
                "no live agent of a place's current stage is {identity}"
            ));
        };
        let start = held.stages[index].start.clone().expect("a live start");
        let agent = self.agent(&start.program);
        let folder = self.store.folder(&held.place.id);
        if self.state_of(agent.as_deref(), &held.place.id, &start) == AgentState::Stopped {
            return Answer::refused(format!("the agent {identity} is not live"));
        }
        let stream = start.stream.as_deref().unwrap_or(&held.place.stream.name);
        let addressee = to.map(|to| addressed(to, stream));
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
        // Found work from a statechart kind's session ends its stage,
        // sent back or stopped, and asks no answer.
        let answers = kind == StopKind::NeedsAnswer
            || (held.chart.is_none() && !crate::submit::found_goes_back(&held, index));
        let keep_open = (answers && self.sends(&start)).then(|| keep_open(&start));
        // Its hooks only leave their messages, so its prompt's receipt can
        // still stand in the place's folder.
        if start.prompt.received_at.is_none() {
            self.take_left(&id);
        }
        // The agent stops short with words its prompt gave it, which no
        // settle may yet have read received: its receipt is read from the
        // agent now and recorded with the end, so it is
        // handed the answer it is kept open for.
        let receipt = agent
            .as_deref()
            .filter(|_| start.prompt.received_at.is_none())
            .and_then(
                |agent| match agent.received(&folder, &start.identity, &start.prompt.text) {
                    Received::Received { record } => Some(record),
                    _ => None,
                },
            );
        let taken = self.ask_or_why(
            &id,
            StoppedShort {
                identity: start.identity.clone(),
                receipt,
                inbox: agent
                    .as_deref()
                    .is_some_and(|agent| agent.posts(&folder, &start.identity)),
                words: words.to_string(),
                set,
                kind,
                addressee,
                asked_on,
                made,
                group: start.group.clone(),
                keep_open,
            },
        );
        match taken {
            Ok(Some(Stopped::Short)) => {
                self.note_question(&id, &start.identity);
                self.acted(Act::Needs, &id)
            }
            // What was noted of the question stays: the prompts typed to its
            // agent since, and each answer that waits in its session.
            Ok(Some(Stopped::Stands)) => self.acted(Act::Needs, &id),
            Ok(Some(Stopped::Refused(why))) => Answer::refused(why),
            Ok(None) => Answer::refused(format!("the stage of {identity} is not running")),
            Err(why) => {
                let words = format!("nothing of {identity} was recorded: {why}");
                self.log(&words);
                Answer::refused(words)
            }
        }
    }

    /// The place and stage index of the live current start `identity`
    /// names, `held` and `index` as first read, once an answer its agent
    /// took in its session is recorded: while an answer's take on its open
    /// question holds, the agent stops short again on the words handed to
    /// it, which the act that handed them records within
    /// [`POLL`] seconds of reading them received, so the place is read
    /// again each second, for up to [`ANSWER_RECORDED_WITHIN`], until its
    /// stage runs again or the take is let go. An answer whose posted line
    /// turned up only after it was refused is then recorded too; none where
    /// the start is no longer the place's live current one.
    fn once_answered(
        &self,
        identity: &str,
        held: SharedState,
        index: usize,
    ) -> Option<(SharedState, usize)> {
        let began = self.host.now();
        let (mut held, mut index) = (held, index);
        while held.stages[index].state == StageState::EndedShort
            && open_question(&held, index).is_some_and(|end| end.claim.is_some())
            && self.host.now().saturating_sub(began) < ANSWER_RECORDED_WITHIN
        {
            self.host.sleep(1);
            (held, index) = self.current_start(identity)?;
        }
        if self.take_late(&held.place.id) {
            return self.current_start(identity);
        }
        Some((held, index))
    }

    /// Whether the terminal the start opened its agent in hands a running
    /// agent words, as a message's send does; not where no profile
    /// answers for that terminal now.
    pub(crate) fn sends(&self, start: &StartHeld) -> bool {
        self.terminal_of(start)
            .is_ok_and(|terminal| terminal.sends())
    }

    /// Each place that this computer's own store registers, or why the store
    /// cannot be read.
    pub fn place_ids(&self) -> Result<Vec<PlaceId>, String> {
        self.store.places()
    }

    /// The own folder of `place`, for flume host's own look at what the
    /// place's hooks left there
    /// (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
    pub fn place_folder(&self, place: &PlaceId) -> String {
        self.store.folder(place)
    }

    /// The place's own folder, where the agent of the live current start
    /// `identity` names keeps its record, given only with that start's
    /// secret: the folder an agent program's acks and marks are written
    /// in
    /// (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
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
        Ok(self.store.folder(&held.place.id))
    }

    /// The place's own folder and the start's record of what the agent of
    /// the live current start `identity` names is to run under, given
    /// only with that start's secret, so the agent program compares its
    /// own start with it before it says it started
    /// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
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
        Ok((
            self.store.folder(&held.place.id),
            start.start_record.clone(),
        ))
    }

    /// The stop check: words naming the deliverable and each thing the
    /// stage declares it makes with no line, each owed since the stage's
    /// last ask, its entry or the answer its start took with the head then,
    /// and the way to stop short, for an agent of a stage that is not a
    /// conversation, about to go quiet with its deliverable missing or a
    /// thing unmade, nothing said, no own work and no question open; for one
    /// that made something while its question is open, once, to record the
    /// answer or to ask again ([`Engine::open_words`]); none otherwise
    /// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said,
    /// after-an-answer-a-stage-owes-new-work-traced-to-its-start).
    pub fn stop_check(&self, identity: &str) -> Answer {
        let words = self.stop_words(identity);
        Answer::StopCheck { words }
    }

    fn stop_words(&self, identity: &str) -> Option<String> {
        let (mut held, mut index) = self.current_start(identity)?;
        if self.take_late(&held.place.id) {
            (held, index) = self.current_start(identity)?;
        }
        // One that waits on its answer owes nothing, and is sent back only
        // for what it made while its question is open.
        if open_question(&held, index).is_some() {
            return self.open_words(&held, index);
        }
        let place = &held.place;
        let declared = held.declared(index);
        let talk = declared.talk() || crate::talk_round::open_claims(&held, index);
        if talk || !held.stages[index].state.running() {
            return None;
        }
        let start = held.stages[index].start.as_ref()?;
        let agent = self.agent(&start.program)?;
        let folder = self.store.folder(&place.id);
        if self
            .began_otherwise(agent.as_ref(), &place.id, start)
            .is_some()
        {
            return None;
        }
        let state = self.state_of(Some(agent.as_ref()), &place.id, start);
        if self.read_own_work(agent.as_ref(), &folder, start, state) != Reading::No
            || self.read_asking(agent.as_ref(), &folder, start) != Reading::No
        {
            return None;
        }
        let bound = self.bound(place).ok()?;
        let facts = self.facts(&held, &bound, Some(index));
        if facts.delivered {
            return None;
        }
        let stop_short = agent.stop_short(&start.identity);
        let since = since_last_ask(start);
        let unmade = (!facts.unmade.is_empty()).then(|| {
            format!(
                "It makes {} besides, and {} holds no line naming {} {since}: write one JSON line for each thing, its name and what it is, with its address, or the branch and revision that bring it up.",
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
        let what = self.owed_words(&held, &bound, index, start, &facts)?;
        let unmade = unmade
            .map(|unmade| format!(" {unmade}"))
            .unwrap_or_default();
        // A commits deliverable never counts while a file git tracks differs
        // from the head (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
        let tree = match (&facts.tree, facts.changed.as_slice()) {
            (Some(why), _) => format!(" Its commit does not count while {why}."),
            (None, []) => String::new(),
            (None, changed) => format!(
                " Its commit does not count while a file git tracks differs from the head: commit or restore {}.",
                changed.join(", ")
            ),
        };
        Some(format!(
            "The {} stage's deliverable does not exist yet. It is {what}.{tree}{unmade} Deliver it before you stop, or stop short: {stop_short}",
            declared.name,
        ))
    }

    /// What the stage at `index` owes, in the stop check's words: its
    /// deliverable, made since the last ask of `start`, its start, as `facts`
    /// read it; none for a stage that delivers nothing or whose deliverable
    /// does not read.
    pub(crate) fn owed_words(
        &self,
        held: &HeldState,
        bound: &Bound,
        index: usize,
        start: &StartHeld,
        facts: &Facts,
    ) -> Option<String> {
        let place = &held.place;
        let declared = held.declared(index);
        let since = since_last_ask(start);
        let change = bound.change.as_ref().map(|change| change.path(&place.name));
        let change = change.as_deref().unwrap_or("the place's change");
        Some(match declared.deliverables.first()? {
            Deliverable::Claims => format!(
                "claims: a version proposed {since} {}",
                self.proposed_by(held)
                    .map_or_else(|_| "under the origin the place keeps".into(), |by| by.under())
            ),
            Deliverable::Commits => format!(
                "commits: a commit on {} made {since}",
                place.branch
            ),
            Deliverable::ChangeWritten => format!(
                "change written: the change {change}, its planning complete, in a commit made {since}"
            ),
            Deliverable::TasksTicked => match start.group.as_ref().filter(|_| declared.repeats) {
                Some(group) => group_words(group, facts.change.as_ref(), change, &since),
                None => format!(
                    "tasks ticked: every task of the change {change} ticked, in a commit made {since}"
                ),
            },
            Deliverable::ChangeArchived => format!(
                "change archived: the change {change} archived on {}, in a commit made {since}",
                place.branch
            ),
            Deliverable::Report { path } => format!(
                "report: the file {} written {since}",
                self.report_path(place, path)
            ),
            Deliverable::CommittedReport { path } => format!(
                "committed report: the file {path} in a commit made {since}"
            ),
            Deliverable::Unreadable { .. } => return None,
        })
    }
}

/// How long the start's agent is kept open once it stops short needing an
/// answer: its settings' `keep_open` as resolved at its start, and
/// flume's own hour where they hold none that reads, in a settings file's
/// form or a launch's ([`read_kept_time`])
/// (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
pub(crate) fn keep_open(start: &StartHeld) -> Seconds {
    start
        .settings
        .keep_open
        .as_deref()
        .and_then(|given| read_kept_time(given).ok())
        .unwrap_or(KEEP_OPEN)
}

/// Since when the start's stage owes its work, in the stop check's words:
/// since the stage started, where its last ask is its entry, or since the
/// answer it took, with the branch's head then
/// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
fn since_last_ask(start: &StartHeld) -> String {
    match &start.asked {
        Some(ask) if ask.head.0.is_empty() => {
            "since the answer it took, when the branch's head could not be read".to_string()
        }
        Some(ask) => format!(
            "since the answer it took, when the branch's head was {}",
            ask.head
        ),
        None => "since the stage started".to_string(),
    }
}

/// What a repetition delivers, in the stop check's words: its group, by
/// its number and title, every task of it ticked in a commit made
/// `since` its last ask, and the tasks of it left unticked at the head;
/// or, where the change no longer holds the group, that its heading is to
/// stay as it was.
fn group_words(group: &GroupHeld, change: Option<&ChangeRead>, path: &str, since: &str) -> String {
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
        "tasks ticked: every task of your task group, {named}, of the change {path} ticked, in a commit made {since}{left}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::end::hibernate_after;
    use crate::telemetry::tests::start;

    /// A start whose settings kept `given` as each of its two times.
    fn kept(given: &str) -> StartHeld {
        let mut start = start(1, 40);
        start.settings.keep_open = Some(given.into());
        start.settings.hibernate_after = Some(given.into());
        start
    }

    #[test]
    fn a_kept_time_reads_in_either_form() {
        for (given, seconds) in [("2d", 172_800), ("1w", 604_800), ("90", 90), ("10m", 600)] {
            assert_eq!(keep_open(&kept(given)), seconds, "{given}");
            assert_eq!(hibernate_after(&kept(given)), Some(seconds), "{given}");
        }
        assert_eq!(keep_open(&kept("0s")), 0);
        assert_eq!(hibernate_after(&kept("0s")), None, "never on its idling");
        assert_eq!(keep_open(&kept("soon")), KEEP_OPEN, "no time at all");
    }

    /// A start as a Flume before this one wrote it, its `keep_open` a bare
    /// number, read back from its document.
    #[test]
    fn an_older_places_kept_times_still_read() {
        for (given, seconds) in [("0", 0), ("90", 90)] {
            let mut written = serde_json::to_value(start(1, 40)).unwrap();
            written["settings"]["keep_open"] = given.into();
            let read: StartHeld = serde_json::from_value(written).expect("the start reads");
            assert_eq!(read.settings.keep_open.as_deref(), Some(given));
            assert_eq!(keep_open(&read), seconds, "{given}");
        }
    }
}
