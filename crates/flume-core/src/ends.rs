//! A place's ends and their notices
//! (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it):
//! each end the held state records is a delivery to each recipient the
//! launch named, its notice one line naming the place, the end and how to
//! read it, handed into the recipient's own session at its next wait with
//! every other delivery pending for it, as `batch.rs` hands it. A
//! recipient the host's configuration gives a standing agent is reached
//! in that agent alone, found by its name in its stream's terminal and
//! session at each delivery, none or more than one of the name leaving
//! the end pending with nothing claimed. A recipient no pane holds is
//! sent no notice, its ends pending until it collects them by the inbox
//! or a wait; and no notice carries a drop's or a done's end, which
//! stands pending for the place's recipients that are no role's address
//! until each collects it. A place whose work is over and whose worktree is gone keeps
//! its document alone, apart from a live place's, while an end of it
//! stands pending, and it goes once every end is delivered or its caller
//! drops it.

use crate::acts::unanswered_start;
use crate::answer::and_list;
use crate::joined::SharedState;
use crate::machine::asks::requests::{KeptForEnds, StillPending};
use crate::machine::asks::runs::{
    finish_words, sent_past_word, taken_out_words, word_lapsed, RUN_FAILED,
};
use crate::message::{is_message_key, sent, shown};
use crate::prompt::group_name;
use crate::{Engine, Tidied};
use flume_seams::*;

/// How much of a brief's first line a notice gives.
pub const NOTICE_BRIEF: usize = 60;

/// The end's delivery's message, one line every recipient shares: the
/// place, its brief's first line cut at [`NOTICE_BRIEF`] characters, what
/// ended, until when a stop-short's agent is kept open for its answer,
/// the end's key, for a question of its agent's the two ways on
/// ([`ways_on`]), for a stage flume ended short for its quiet agent the
/// one command that clears it ([`clear_command`]), for an agent that
/// outlives its start the one that ends it by force, where flume would take
/// it ([`unanswered_start`]), and the command that
/// reads it whole: `flume inbox` where the place, as `held` gives it when
/// the end's delivery is recorded, waits on a move of its caller's, which
/// gives the question and how to answer it, and `flume status <place>`
/// otherwise. It is fixed when the delivery is recorded, and a notice is
/// one line that names it among all that waits ([`notice_of`]). It holds no
/// way to confirm, since every reader shares it. It
/// names no fact to act on blindly, and no question's words, which are
/// many lines.
pub fn notice(held: &HeldState, of: &EndOf) -> String {
    let place = &held.place;
    let short = place.short();
    let brief = place
        .brief_line()
        .map(|line| format!(" ({})", cut(line, NOTICE_BRIEF)))
        .unwrap_or_default();
    // A hold on the branch asks nothing of its reader, so its notice names
    // the status that gives the hold, whatever the place waits on.
    let asks = held.waiting.is_some() && !matches!(of, EndOf::BranchHeld { .. });
    let read = if asks {
        "flume inbox".to_string()
    } else {
        format!("flume status {short}")
    };
    // A stage flume ended short for its quiet agent, or for finding no
    // round of its own, names the one command that clears it
    // (a-stuck-stage-ends-short-in-flumes-words-with-one-notice,
    // a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    let clear = match of {
        EndOf::Outlives { stage, .. } if unanswered_in(held).is_none() => {
            format!("; end it by force: {}", force_command(held, stage))
        }
        EndOf::Stage { stage, end, .. } if end.is_flumes_own() => {
            format!("; clear: {}", clear_command(held, stage))
        }
        EndOf::Stage {
            stage,
            state: StageState::EndedShort,
            end,
            ..
        } if end.needs == Some(StopKind::NeedsAnswer) => {
            format!("; {}", ways_on(held, stage))
        }
        _ => String::new(),
    };
    let words = match of {
        EndOf::Outlives { stage, start, .. } => outlives_words(held, stage, *start),
        EndOf::Submission {
            submit,
            verdict: Verdict::Landed { .. },
            earlier,
        } => format!(
            "{}{}",
            end_words(of),
            landing_words(held, *submit, *earlier)
        ),
        EndOf::Submission { earlier: false, .. } if sent_past_word(held).is_some() => {
            taken_out_words(held)
                .unwrap_or_else(|| format!("{}; {}", end_words(of), past_word(held)))
        }
        _ => end_words(of),
    };
    format!(
        "flume: {short}{brief} {words} [{}]{clear}; read: {read}",
        of.end_key()
    )
}

/// What the notice of a submission's end says where it was of a commit that
/// came after the caller's word: the place's wait for another, with the command.
fn past_word(held: &HeldState) -> String {
    word_lapsed(held).map_or(String::new(), |(index, _)| finish_words(held, index))
}

/// What a landing's notice says past the commit that landed: the commit that
/// was sent, where it is known, since a merge queue may write it anew; and,
/// where the landing did not end the place's work, what comes yet.
fn landing_words(held: &HeldState, submit: u32, earlier: bool) -> String {
    let sent = match earlier {
        true => held.asks.iter().find_map(|ask| match ask {
            CallerAsk::EarlierSent { submit: of, sent } if *of == submit => Some(sent),
            _ => None,
        }),
        false => held.submission.sent.as_ref(),
    };
    let sent = sent.map_or(String::new(), |sent| format!(", sent at {sent}"));
    if !earlier && sent_past_word(held).is_some() {
        return format!("{sent}; {}", past_word(held));
    }
    let next = match held.phase == Phase::Live && !earlier {
        false => "",
        true if crate::base::base_place(&held.place.kind) => {
            "; the work goes on: what its branch holds past that is sent once its caller submits it again"
        }
        true => {
            "; the work goes on: what its branch holds past that is sent once its stages are over"
        }
    };
    format!("{sent}{next}")
}

/// The start of the place for which flume refuses every act that ends its
/// agents, as flume last recorded each start's observation.
fn unanswered_in(held: &HeldState) -> Option<&StartHeld> {
    unanswered_start(held, |start| {
        start
            .observed
            .as_ref()
            .map(|observed| observed.observation.clone())
    })
    .map(|(start, _)| start)
}

/// The words of the end of the start `start` of `stage`, closed never
/// begun, whose agent outlived it past its limit: the agent, that it holds
/// room and that flume does not end it, or, where the last observation of
/// it is unknown, that the terminal has not answered whether it runs. Where
/// flume refuses the forced end, for this start or another of the place,
/// they say that there is nothing to run, and until when
/// (a-start-holds-room-only-while-its-agent-lives,
/// flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
fn outlives_words(held: &HeldState, stage: &str, start: u32) -> String {
    let start = held
        .stages
        .iter()
        .filter(|held| held.name == stage)
        .filter_map(|held| held.start.as_ref())
        .find(|held| held.n == start);
    let agent = start.map_or_else(
        || "its agent".to_string(),
        |start| format!("its agent {}", start.identity),
    );
    let unread = start
        .and_then(|start| start.observed.as_ref())
        .is_some_and(|observed| matches!(observed.observation, Observation::Unknown { .. }));
    if unread && start.is_some_and(|start| start.unanswered.is_some()) {
        return format!(
            "{stage} was closed never begun, and past its limit the terminal has not answered whether {agent} runs. It is unknown, and holds its room until the terminal answers. There is nothing to run: until then flume refuses a stop, a retry or a drop of this place, forced or not."
        );
    }
    let words = if unread {
        format!(
            "{stage} was closed never begun, and past its limit the terminal has not answered whether {agent} runs: it holds room until the terminal answers, and flume ends nothing before"
        )
    } else {
        format!(
            "{stage} was closed never begun, and {agent} outlives it past its limit: it is not quiet, so it holds room until it exits, and flume does not end it"
        )
    };
    match unanswered_in(held) {
        Some(other) => format!(
            "{words}. There is nothing to run: the terminal has not answered whether anything of {} runs, and until it does flume refuses a stop, a retry or a drop of this place, forced or not.",
            other.identity
        ),
        None => words,
    }
}

/// The one command that ends by force the agent of a start of `stage`
/// closed never begun: `flume stop <place> --force`, which starts nothing,
/// and in a statechart place, whose sessions stand side by side, the retry
/// that names the session while its stage works.
fn force_command(held: &HeldState, stage: &str) -> String {
    let works = held
        .stages
        .iter()
        .position(|held| held.name == stage)
        .is_some_and(|index| crate::chart::works(held, index));
    if held.chart.is_some() && works {
        format!("{} --force", clear_command(held, stage))
    } else {
        format!("flume stop {} --force", held.place.short())
    }
}

/// The one command that clears a stage flume ended short for its quiet
/// agent: `flume retry <place>`, which ends that agent once quiet and
/// starts the stage again with a fresh one, naming the stage with
/// `--stage` in a statechart place, whose sessions stand side by side.
pub fn clear_command(held: &HeldState, stage: &str) -> String {
    let short = held.place.short();
    if held.chart.is_some() {
        format!("flume retry {short} --stage {stage}")
    } else {
        format!("flume retry {short}")
    }
}

/// The ways on from the question that the agent of `stage` stopped short
/// with: a retry with words, which answers it, and, where a finish may end
/// the stage, the finish that takes what stands as it is
/// (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open).
fn ways_on(held: &HeldState, stage: &str) -> String {
    let answer = format!(
        "to answer: {} --words \"<answer>\"",
        clear_command(held, stage)
    );
    match finishes(held, stage) {
        true => format!(
            "{answer}; where what stands is right as it is: flume finish {}",
            held.place.short()
        ),
        false => answer,
    }
}

/// Whether a finish may end `stage` once it waits on its question: a stage
/// that delivers claims ends by the person's round, and an open
/// elaboration's place by its close.
pub(crate) fn finishes(held: &HeldState, stage: &str) -> bool {
    let index = held.stages.iter().position(|held| held.name == stage);
    index.is_some_and(|index| !held.declared(index).proposes())
        && crate::elaborations::finish_closes_nothing(held).is_none()
}

/// The words a stage flume ended short for its quiet agent ends with, the
/// question its place then waits on: that flume ended it, the agent
/// `identity` quiet `limit` with nothing delivered and nothing said, and
/// the one command that clears it ([`clear_command`]).
pub fn idle_words(held: &HeldState, index: usize, identity: &Identity, limit: Seconds) -> String {
    let stage = &held.stages[index].name;
    format!(
        "flume ended {stage} short: its agent {identity} was quiet {} with nothing delivered and nothing said. To clear it, run `{}`, which starts {stage} again with a fresh agent.",
        span_words(limit),
        clear_command(held, stage)
    )
}

/// A span of seconds in words: whole minutes as minutes, else seconds.
fn span_words(span: Seconds) -> String {
    let (n, unit) = if span >= 60 && span.is_multiple_of(60) {
        (span / 60, "minute")
    } else {
        (span, "second")
    };
    if n == 1 {
        format!("1 {unit}")
    } else {
        format!("{n} {unit}s")
    }
}

/// A delivery whole, as a start's prompt carries it for `recipient` at
/// `now`: its message as recorded, when that was and how long ago, and the
/// command that confirms it as that recipient ([`confirm_command`]), since a
/// caller's own name, its session's in a pane, is often not the name the
/// delivery is owed under. A message that a store's log holds with the way
/// to confirm at its end, `; confirm: flume confirm <key>`, is given with
/// that taken off and the recipient's put in its stead
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
pub fn carried_item(delivery: &EndDelivery, recipient: &str, now: Seconds) -> String {
    let EndDelivery {
        key,
        message,
        recorded_at,
        ..
    } = delivery;
    let confirm = confirm_command(recipient, &[key]);
    // An amendment stands once in a prompt, whole at its end.
    if let Some(of) = crate::amendments::of_message(key) {
        let id = of.amendment;
        return format!(
            "The message {key} gives the amendment {id}, which stands at the end of these words; confirm: {confirm}"
        );
    }
    let message = message
        .strip_suffix(&format!("; confirm: flume confirm {key}"))
        .unwrap_or(message);
    let message = shown(key, message);
    format!(
        "{message}\nRecorded {}, {}; confirm: {}",
        crate::deliveries::time(*recorded_at),
        ago_words(now.saturating_sub(*recorded_at)),
        confirm
    )
}

/// How long ago `span` seconds are, in whole minutes, hours or days.
fn ago_words(span: Seconds) -> String {
    let (n, unit) = match span {
        0..60 => return "less than a minute ago".into(),
        60..3600 => (span / 60, "minute"),
        3600..86_400 => (span / 3600, "hour"),
        _ => (span / 86_400, "day"),
    };
    let s = if n == 1 { "" } else { "s" };
    format!("{n} {unit}{s} ago")
}

/// The one line that tells `recipient` what waits for it, `unread`, the
/// deliveries it has not read, the oldest first: how many wait, the oldest
/// named, and the inbox that gives each whole with the command that
/// confirms it. A message is named by its sender and its first line,
/// quoted and cut at [`NOTICE_BRIEF`] characters; an end by its place, its
/// brief's first line and its words, which are those of its delivery's
/// message before its key. Each line break and control character becomes a
/// space, so a sender's words stay in one quoted line
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
pub fn notice_of(recipient: &str, unread: &[&EndDelivery]) -> String {
    let (wait, read) = match unread.len() {
        1 => ("1 waits".to_string(), "Read it"),
        n => (format!("{n} wait"), "Read them"),
    };
    let named = unread
        .first()
        .map(|oldest| format!(" {}.", named_in_a_notice(oldest)))
        .unwrap_or_default();
    one_line(&format!(
        "flume: {wait} for {recipient}.{named} {read}: flume inbox --recipient {}",
        shell_word(recipient)
    ))
}

/// The delivery a notice names, in its words: a message's sender and first
/// line, or an end's place, brief and words.
fn named_in_a_notice(delivery: &EndDelivery) -> String {
    if is_message_key(&delivery.key) {
        let (from, words) = sent(&delivery.message);
        let line = words.lines().next().unwrap_or_default();
        return format!(
            "{}: \"{}\"",
            from.as_deref().unwrap_or("A message"),
            cut(line, NOTICE_BRIEF)
        );
    }
    let end = delivery.key.splitn(3, '/').nth(2).unwrap_or_default();
    let words = delivery
        .message
        .split_once(&format!(" [{end}]"))
        .map_or(delivery.message.as_str(), |(before, _)| before);
    words
        .strip_prefix("flume: ")
        .unwrap_or(words)
        .trim_end_matches('.')
        .to_string()
}

/// `text` with each line break and control character a space.
fn one_line(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\u{2028}' | '\u{2029}' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect()
}

/// `word` as a shell takes it, quoted where it holds anything but letters,
/// digits and `_@%+=:,./-`.
fn shell_word(word: &str) -> String {
    let plain = !word.is_empty()
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c));
    if plain {
        word.to_string()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

/// The command by which `recipient` confirms each delivery of `keys`,
/// `flume confirm --recipient <recipient> <key>…`, the recipient's name
/// quoted for a shell where it holds anything but letters, digits and
/// `_@%+=:,./-`; the one way a notice, a wait, the inbox and status say
/// how a recipient confirms.
pub fn confirm_command(recipient: &str, keys: &[&str]) -> String {
    let mut command = format!("flume confirm --recipient {}", shell_word(recipient));
    for key in keys {
        command.push(' ');
        command.push_str(key);
    }
    command
}

/// `line` cut at `at` characters, an ellipsis saying where it was cut.
pub(crate) fn cut(line: &str, at: usize) -> String {
    let mut chars = line.chars();
    let head: String = chars.by_ref().take(at).collect();
    if chars.next().is_none() {
        head
    } else {
        format!("{}…", head.trim_end())
    }
}

/// What ended, in the words a notice and the inbox give it: what ended,
/// and for a stop-short whose agent was kept open for its answer when it
/// was read, until when.
pub fn end_words(of: &EndOf) -> String {
    let what = what_ended(of);
    match of {
        EndOf::Stage {
            state: StageState::EndedShort,
            end,
            ..
        } => match end.open_until {
            Some(until) => format!("{what}, its agent kept open for the answer until {until}"),
            None => what,
        },
        _ => what,
    }
}

/// What ended, in the words a notice gives it, a repetition's end naming
/// its task group.
pub fn what_ended(of: &EndOf) -> String {
    match of {
        EndOf::Stage {
            stage, state, end, ..
        } => {
            let stage = match &end.group {
                Some(group) => format!(
                    "{stage} on {}",
                    group_name(group.number.as_deref(), group.title.as_deref())
                ),
                None => stage.clone(),
            };
            let taken = end.ran.as_ref().and_then(Ran::taken);
            match state {
                StageState::Delivered => match taken {
                    Some(taken) => format!("{stage} {taken}"),
                    None => format!("{stage} delivered"),
                },
                StageState::EndedShort if end.needs == Some(StopKind::FoundWork) => {
                    format!("{stage} found work")
                }
                StageState::EndedShort if end.idle_since.is_some() => {
                    format!("{stage} idle, ended short by flume")
                }
                StageState::EndedShort if crate::round::cut_off(end) => {
                    format!("{stage} cut off, ended short by flume")
                }
                StageState::EndedShort if crate::round::gave_no_answer(end) => {
                    format!("{stage} stopped without an answer to the notes, ended short by flume")
                }
                StageState::EndedShort if crate::uncarried::session_gone(end) => {
                    format!("{stage}'s session does not go on, ended short by flume")
                }
                StageState::EndedShort if end.no_round_on.is_some() => format!(
                    "{stage} found no round of its own on {}, ended short by flume",
                    end.no_round_on.as_deref().unwrap_or_default()
                ),
                StageState::EndedShort => format!("{stage} needs an answer"),
                StageState::Finished if end.words.is_some() => {
                    format!("{stage} finished with no deliverable made")
                }
                StageState::Finished => format!("{stage} finished"),
                StageState::Lost if end.left_in_pane => format!(
                    "{stage} lost, and flume left the agent the terminal brought back in its pane"
                ),
                StageState::Lost => format!("{stage} lost"),
                StageState::NeverBegun => match &end.unsettled {
                    Some(unsettled) => {
                        format!("{stage} never begun, its agent began {}", unsettled.words())
                    }
                    None => format!("{stage} never begun"),
                },
                StageState::Stuck => format!("{stage} stuck"),
                StageState::Failed => format!("{stage} failed"),
                StageState::Exited => match taken {
                    Some(taken) => format!("{stage} {taken}"),
                    None => format!("{stage} exited"),
                },
                other => format!("{stage} {other:?}"),
            }
        }
        EndOf::Submission {
            submit,
            verdict,
            earlier,
        } => {
            let ended = match verdict {
                Verdict::Landed { commit, .. } => format!("landed {commit}"),
                Verdict::Failed { .. } | Verdict::Conflict { .. } => "failed".into(),
                Verdict::Withdrawn => "withdrawn".into(),
                Verdict::Refused { .. } => "refused".into(),
            };
            match earlier {
                true => format!(
                    "earlier submission {submit} {ended}, submission {} made since",
                    submit + 1
                ),
                false => format!("submission {ended}"),
            }
        }
        EndOf::Take { take, verdict } => take_words(*take, verdict),
        EndOf::Unread { stage, unread, .. } => format!(
            "{stage} agent unread past its limit: flume cannot read {}, so it neither reads it stuck nor ends it",
            and_list(unread)
        ),
        EndOf::OwnWork { stage, tasks, .. } if tasks.is_empty() => format!(
            "{stage} agent waiting on its own work past its limit, so flume neither reads it quiet nor ends it"
        ),
        EndOf::OwnWork { stage, tasks, .. } => format!(
            "{stage} agent waiting on its own work past its limit: {}, so flume neither reads it quiet nor ends it",
            and_list(&tasks.iter().map(OwnTask::words).collect::<Vec<_>>())
        ),
        EndOf::Outlives { stage, start, .. } => format!(
            "{stage} agent outlives its start {start}, closed never begun, past its limit: it holds room, and flume does not end it"
        ),
        EndOf::BranchHeld {
            branch,
            check,
            file,
            ..
        } => format!(
            "still waits in the merge queue: {branch} is held, because the check {check} read {file}, and the tested files do not hold it as the check read it. Nobody's work is blamed. This work goes on by itself once a change of {branch} ends the hold"
        ),
        EndOf::Stall { waiting, .. } => format!("stalled: {waiting}"),
        // A run that failed is never called done, so its last line names
        // the failure.
        EndOf::Over {
            over: Over::Done,
            words: Some(words),
            ..
        } if words.starts_with(RUN_FAILED) => words.clone(),
        EndOf::Over {
            over,
            words: Some(words),
            ..
        } => format!("{}: {words}", over.word()),
        EndOf::Over { over, .. } => over.word().into(),
        EndOf::Nothing { words, .. } => words.clone(),
    }
}

/// A take's outcome in the words a notice gives it, one line: the take's
/// number and how it ended, with the first line of the merge queue's
/// words, which `flume status` gives whole.
fn take_words(take: u32, verdict: &Verdict) -> String {
    let first = |words: &str| {
        words
            .lines()
            .find(|line| !line.trim().is_empty())
            .map(|line| format!(": {}", line.trim()))
            .unwrap_or_default()
    };
    match verdict {
        Verdict::Landed { commit, .. } => format!("take {take} landed {commit}"),
        Verdict::Failed { words } => format!("take {take} failed{}", first(words)),
        Verdict::Conflict { files, words } => format!(
            "take {take} in conflict on {}{}",
            and_list(files),
            first(words)
        ),
        Verdict::Withdrawn => format!("take {take} withdrawn"),
        Verdict::Refused { reason } => format!("take {take} refused{}", first(reason)),
    }
}

impl Engine {
    /// The held state of a place whose worktree and branch are gone, kept
    /// apart from a live place's under its id and the tidy's time while
    /// an end of it stands pending, naming the recipients it waits on, or
    /// while it records a member's move whose answer
    /// flume's store does not yet hold, and holding no line of what its
    /// stages made; none
    /// kept where nothing is pending and nothing recorded; or why it
    /// could not be written, so the tidy keeps the place's own document
    /// and no pending end and no record is left with none
    /// (flume-host-does-a-members-move-once-while-its-question-takes-it).
    pub(crate) fn keep_for_ends(
        &self,
        held: &HeldState,
        over: &Over,
    ) -> Result<Option<PlaceId>, String> {
        let pending = held.pending_for(&self.owing());
        if pending.is_empty() && held.done_moves.is_empty() {
            return Ok(None);
        }
        let at = match &held.phase {
            Phase::Gone { at: Some(at), .. } => *at,
            _ => self.host.now(),
        };
        let id = PlaceId::new(format!("{}@{at}", held.place.location));
        let kept = self.ask_or_why(
            &held.place.id,
            KeptForEnds {
                id: id.clone(),
                over: over.clone(),
                at,
                pending,
            },
        );
        match kept {
            Ok(Some(())) => Ok(Some(id)),
            Ok(None) => Err(format!(
                "the place {} could not be kept for its ends",
                held.place.id
            )),
            Err(why) => Err(why),
        }
    }

    /// A tidied place's held state: let go of once no end of it stands
    /// pending, as each store reads it, and it records no member's move,
    /// and otherwise kept naming the recipients it waits on, so one whose store cannot be read stays; true when it changed something.
    /// The store's log keeps every delivery of its ends
    /// (flume-host-does-a-members-move-once-while-its-question-takes-it,
    /// a-prune-keeps-each-readers-position-and-the-logs-last-number).
    pub(crate) fn settle_tidied(&self, id: &PlaceId, tidied: &mut Tidied) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let pending = read.state.pending_for(&self.owing());
        if pending.is_empty() && read.state.done_moves.is_empty() {
            return self.let_go_or_say(id, tidied);
        }
        self.ask(id, StillPending { pending }).unwrap_or(false)
    }

    /// The documents a place's name reads, as status and the inbox read
    /// them: its live document, else those kept for it once it was
    /// tidied, `<location>@<at>` naming one; none where no document
    /// stands under the name.
    pub(crate) fn documents_of(&self, id: &PlaceId) -> Vec<SharedState> {
        if let Some(read) = self.store.read(id) {
            return vec![read.state];
        }
        self.tidied_of(id)
            .iter()
            .filter_map(|id| self.store.read(id))
            .map(|read| read.state)
            .collect()
    }

    /// The tidied documents of the place `id` names: the one under that
    /// id, and those kept for the place at that location.
    pub(crate) fn tidied_of(&self, id: &PlaceId) -> Vec<PlaceId> {
        tidied_in(&self.every_held(), id)
            .map(|held| held.place.id.clone())
            .collect()
    }
}

/// The tidied documents of `every` of the place `id` names, as
/// [`Engine::tidied_of`] gives them.
pub(crate) fn tidied_in<'a>(
    every: &'a [SharedState],
    id: &'a PlaceId,
) -> impl Iterator<Item = &'a HeldState> {
    every
        .iter()
        .map(|held| &**held)
        .filter(move |held| is_tidied_at(held, id))
}

/// Whether `held` is a tidied document of the place that `id` names: the one
/// under that id, or one kept for the place at that location.
pub(crate) fn is_tidied_at(held: &HeldState, id: &PlaceId) -> bool {
    matches!(held.phase, Phase::Tidied { .. })
        && (held.place.id == *id || held.place.location == id.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "fix--one/0a1b2c3d/stage/code/1/delivered";

    /// A delivery under `key` holding `message`.
    fn delivery(key: &str, message: &str) -> EndDelivery {
        EndDelivery {
            key: key.into(),
            drive: "local".into(),
            number: 1,
            readers: vec!["east/ops".into()],
            message: message.into(),
            recorded_at: 1,
            expires_at: 2,
            owed: vec![],
            confirmed: vec![],
            own: vec![],
            handovers: vec![],
        }
    }

    #[test]
    fn a_notice_is_one_line_naming_what_waits() {
        // message-delivery's "The notice is one line that names what
        // waits"
        // (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
        let words = format!("the nightly\u{1b}job {}", "x".repeat(64));
        assert_eq!(words.chars().count(), 80);
        let message = delivery(
            "message/east/ops/0a1b2c3d",
            &crate::message::stored_words(Some("ops"), &format!("{words}\nmore")),
        );
        let end = delivery(
            KEY,
            "flume: fix--one (the brief's first line) code delivered [stage/code/1/delivered]; read: flume status fix--one",
        );
        assert_eq!(
            notice_of("east/ops", &[&message, &end]),
            format!(
                "flume: 2 wait for east/ops. ops: \"the nightly job {}…\". Read them: flume inbox --recipient east/ops",
                "x".repeat(44)
            )
        );
        assert_eq!(
            notice_of("east/ops", &[&end]),
            "flume: 1 waits for east/ops. fix--one (the brief's first line) code delivered. Read it: flume inbox --recipient east/ops"
        );
        // A message that names no one, one from an agent, and a name a
        // shell would split.
        let unnamed = delivery("message/ops/0a1b2c3d", "A message:\nlook\u{2028}here");
        assert_eq!(
            notice_of("the desk", &[&unnamed]),
            "flume: 1 waits for the desk. A message: \"look here\". Read it: flume inbox --recipient 'the desk'"
        );
        // An end's words whose agent was left keep their last sentence, and
        // neither a key nor a command.
        let kept = delivery(
            "fix--one/0a1b2c3d/stage/code/1/ended-short",
            "flume: fix--one code needs an answer, its agent kept open for the answer until 90 [stage/code/1/ended-short]; to answer: flume retry fix--one --words \"<answer>\"; where what stands is right as it is: flume finish fix--one; read: flume inbox",
        );
        assert_eq!(
            notice_of("ops", &[&kept]),
            "flume: 1 waits for ops. fix--one code needs an answer, its agent kept open for the answer until 90. Read it: flume inbox --recipient ops"
        );
    }

    /// end-delivery's "A stage that no finish ends".
    #[test]
    fn a_question_names_both_ways_on() {
        let mut held = crate::telemetry::tests::held();
        let of = EndOf::Stage {
            stage: "code".into(),
            start: 1,
            state: StageState::EndedShort,
            quiet_from: None,
            answered: 0,
            end: Box::new(StageEnd {
                needs: Some(StopKind::NeedsAnswer),
                ..StageEnd::default()
            }),
        };
        let answer = "to answer: flume retry fix--one --words \"<answer>\"";
        let finish = "where what stands is right as it is: flume finish fix--one";
        let told = notice(&held, &of);
        assert!(
            told.contains(&format!("; {answer}; {finish}; read: ")),
            "{told}"
        );
        held.place.kind.stages[0].deliverables = vec![Deliverable::Claims];
        let told = notice(&held, &of);
        assert!(told.contains(&format!("; {answer}; read: ")), "{told}");
        assert!(!told.contains("flume finish"), "{told}");
    }

    #[test]
    fn a_starts_prompt_confirms_as_its_recipient() {
        let words = "flume: fix--one (x) code delivered [stage/code/1/delivered]; read: flume status fix--one";
        let carried = |message: &str, recipient: &str, ago: Seconds| {
            carried_item(&delivery(KEY, message), recipient, 1 + ago)
        };
        assert_eq!(
            carried(words, "agentplot/ops", 9 * 86_400),
            format!("{words}\nRecorded 1970-01-01T00:00:01Z, 9 days ago; confirm: flume confirm --recipient agentplot/ops {KEY}")
        );
        // An earlier message's confirm gives way to the recipient's.
        assert_eq!(
            carried(
                &format!("{words}; confirm: flume confirm {KEY}"),
                "pane:w3:p3@/run/term.sock",
                59
            ),
            format!("{words}\nRecorded 1970-01-01T00:00:01Z, less than a minute ago; confirm: flume confirm --recipient pane:w3:p3@/run/term.sock {KEY}")
        );
        assert_eq!(ago_words(60), "1 minute ago");
        assert_eq!(ago_words(7_200), "2 hours ago");
        assert_eq!(ago_words(86_400), "1 day ago");
    }

    #[test]
    fn a_recipient_a_shell_would_split_is_quoted() {
        assert_eq!(
            confirm_command("the ops' desk", &[KEY, "b"]),
            format!(r"flume confirm --recipient 'the ops'\'' desk' {KEY} b")
        );
        assert_eq!(
            confirm_command("", &[KEY]),
            format!("flume confirm --recipient '' {KEY}")
        );
    }

    /// end-delivery's "The words".
    #[test]
    fn a_held_branch_is_told_in_plain_words() {
        let of = EndOf::BranchHeld {
            branch: "main".into(),
            check: "root:format".into(),
            file: "src/lib.rs".into(),
            since: 1793288141,
        };
        let words = "still waits in the merge queue: main is held, because the check root:format read src/lib.rs, and the tested files do not hold it as the check read it. Nobody's work is blamed. This work goes on by itself once a change of main ends the hold";
        assert_eq!(end_words(&of), words);
        let mut held = crate::telemetry::tests::held();
        let short = held.place.short();
        for waiting in [None, Some(a_wait())] {
            held.waiting = waiting;
            let notice = notice(&held, &of);
            assert!(
                notice.contains(&format!(" {words} [branch-held/main/1793288141]; read: "))
                    && notice.ends_with(&format!("read: flume status {short}")),
                "{notice}"
            );
        }
    }

    /// A move the place waits on its caller for.
    fn a_wait() -> Waiting {
        Waiting {
            on: WaitingOn {
                act: Act::Retry,
                stage: None,
                why: Waits::Submission,
                since: Some(100),
                words: None,
                open_until: None,
                closed: None,
                cut_off_by: None,
            },
            stalled: false,
        }
    }

    /// end-delivery's "The message of an earlier submission's failure".
    #[test]
    fn an_earlier_submissions_end_says_a_later_one_was_made() {
        let failed = |earlier| EndOf::Submission {
            submit: 2,
            verdict: Verdict::Failed {
                words: "test x failed".into(),
            },
            earlier,
        };
        assert_eq!(
            end_words(&failed(true)),
            "earlier submission 2 failed, submission 3 made since"
        );
        assert_eq!(end_words(&failed(false)), "submission failed");
        assert_eq!(failed(true).end_key().to_string(), "submission/2/failed");
    }
}
