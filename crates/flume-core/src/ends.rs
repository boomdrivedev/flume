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
//! until each collects it. A notice an earlier flume claimed on the place
//! is read as before, an answered one recorded once, and none is claimed
//! there now. A place whose work is over and whose worktree is gone keeps
//! its document alone, apart from a live place's, while an end of it
//! stands pending, and it goes once every end is delivered or its caller
//! drops it.

use crate::acts::unanswered_start;
use crate::answer::and_list;
use crate::joined::SharedState;
use crate::prompt::group_name;
use crate::{Engine, Step};
use flume_seams::*;

/// How much of a brief's first line a notice gives.
pub const NOTICE_BRIEF: usize = 60;

/// The end's delivery's message, one line every recipient shares: the
/// place, its brief's first line cut at [`NOTICE_BRIEF`] characters, what
/// ended, until when a stop-short's agent is kept open for its answer,
/// the end's key, for a stage flume ended short for its quiet agent the
/// one command that clears it ([`clear_command`]), for an agent that
/// outlives its start the one that ends it by force, where flume would take
/// it ([`unanswered_start`]), and the command that
/// reads it whole: `flume inbox` where the place, as `held` gives it when
/// the end's delivery is recorded, waits on a move of its caller's, which
/// gives the question and how to answer it, and `flume status <place>`
/// otherwise. It is fixed when the delivery is recorded, and a notice is
/// it with the way its recipient confirms it after it ([`notice_to`]). It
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
        EndOf::Stage { stage, end, .. }
            if end.idle_since.is_some() || end.no_round_on.is_some() =>
        {
            format!("; clear: {}", clear_command(held, stage))
        }
        _ => String::new(),
    };
    let words = match of {
        EndOf::Outlives { stage, start, .. } => outlives_words(held, stage, *start),
        _ => end_words(of),
    };
    format!(
        "flume: {short}{brief} {words} [{}]{clear}; read: {read}",
        of.end_key()
    )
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

/// The one line of notice sent to `recipient`: the delivery's `message`
/// as recorded and then `; confirm: ` with the command that confirms it
/// as that recipient ([`confirm_command`]), since a caller's own name,
/// its session's in a pane, is often not the name the end is owed under.
/// A message an earlier flume recorded with the way to confirm already in
/// it, `; confirm: flume confirm <key>`, is sent with that taken off and
/// the recipient's put in its stead.
pub fn notice_to(message: &str, key: &str, recipient: &str) -> String {
    let message = message
        .strip_suffix(&format!("; confirm: flume confirm {key}"))
        .unwrap_or(message);
    format!(
        "{message}; confirm: {}",
        confirm_command(recipient, std::slice::from_ref(&key))
    )
}

/// The command by which `recipient` confirms each delivery of `keys`,
/// `flume confirm --recipient <recipient> <key>…`, the recipient's name
/// quoted for a shell where it holds anything but letters, digits and
/// `_@%+=:,./-`; the one way a notice, a wait, the inbox and status say
/// how a recipient confirms.
pub fn confirm_command(recipient: &str, keys: &[&str]) -> String {
    let plain = !recipient.is_empty()
        && recipient
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c));
    let recipient = if plain {
        recipient.to_string()
    } else {
        format!("'{}'", recipient.replace('\'', r"'\''"))
    };
    let mut command = format!("flume confirm --recipient {recipient}");
    for key in keys {
        command.push(' ');
        command.push_str(key);
    }
    command
}

/// `line` cut at `at` characters, an ellipsis saying where it was cut.
fn cut(line: &str, at: usize) -> String {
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
            match state {
                StageState::Delivered => format!("{stage} delivered"),
                StageState::EndedShort if end.needs == Some(StopKind::FoundWork) => {
                    format!("{stage} found work")
                }
                StageState::EndedShort if end.idle_since.is_some() => {
                    format!("{stage} idle, ended short by flume")
                }
                StageState::EndedShort if end.no_round_on.is_some() => format!(
                    "{stage} found no round of its own on {}, ended short by flume",
                    end.no_round_on.as_deref().unwrap_or_default()
                ),
                StageState::EndedShort => format!("{stage} needs an answer"),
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
        EndOf::Over {
            over,
            words: Some(words),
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
    /// The document of a place whose worktree and branch are gone, kept
    /// apart from a live place's under its id and the tidy's time while
    /// an end of it stands pending, naming the recipients it waits on, or
    /// while it records a member's move or a live control whose answer
    /// flume's store does not yet hold, and holding no line of what its
    /// stages made; none
    /// kept where nothing is pending and nothing recorded; or why it
    /// could not be written, so the tidy keeps the place's own document
    /// and no pending end and no record is left with none
    /// (flume-host-does-a-members-move-once-while-its-question-takes-it,
    /// flume-host-does-each-live-control-once-and-its-record-decides-the-answer).
    pub(crate) fn keep_for_ends(
        &self,
        held: &HeldState,
        over: &Over,
    ) -> Result<Option<PlaceId>, String> {
        let pending = held.pending_for(&self.owing());
        if pending.is_empty() && held.done_moves.is_empty() && held.done_controls.is_empty() {
            return Ok(None);
        }
        let at = match &held.phase {
            Phase::Gone { at: Some(at), .. } => *at,
            _ => self.host.now(),
        };
        let id = PlaceId::new(format!("{}@{at}", held.place.location));
        let mut kept = held.clone();
        kept.place.id = id.clone();
        // The tidy ended every hold of the place before it kept this.
        kept.start_holds.clear();
        kept.phase = Phase::Tidied {
            over: over.clone(),
            at,
            pending_for: pending.clone(),
        };
        // The made lines go with the place's folder, so the document kept
        // for its ends holds none of them
        // (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
        // Its tidy ended every agent of it, so no start of the document
        // kept is live (one-observation-says-whether-a-starts-agent-lives).
        let now = self.host.now();
        for stage in &mut kept.stages {
            if let Some(start) = stage.start.as_mut().filter(|start| !start.exited()) {
                start.observed = Some(Observed {
                    observation: Observation::Exited { exit: Exit::Ended },
                    at: now,
                });
            }
            if let Some(end) = stage.end.as_mut() {
                end.made.clear();
            }
        }
        match self.store.write(&id, None, Some(&kept)) {
            Written::Written { .. } => Ok(Some(id)),
            Written::Moved => match self.store.read(&id) {
                Some(_) => Ok(Some(id)),
                None if pending.is_empty() => Err(format!(
                    "the document {id} kept for the members' moves and live controls it records could not be written"
                )),
                None => Err(format!(
                    "the document {id} kept for its ends pending for {} could not be written",
                    and_list(&pending)
                )),
            },
        }
    }

    /// A tidied place's document: removed once no end of it stands
    /// pending, as each store reads it, and it records no member's move
    /// and no live control, and otherwise kept naming the recipients it
    /// waits on, so a document
    /// whose store cannot be read stays; true when it changed something.
    /// The store's log keeps every delivery of its ends
    /// (flume-host-does-a-members-move-once-while-its-question-takes-it,
    /// a-prune-keeps-each-readers-position-and-the-logs-last-number).
    pub(crate) fn settle_tidied(&self, id: &PlaceId) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let pending = read.state.pending_for(&self.owing());
        if pending.is_empty()
            && read.state.done_moves.is_empty()
            && read.state.done_controls.is_empty()
        {
            return self.remove_held(id);
        }
        self.update(id, |held| match &mut held.phase {
            Phase::Tidied { pending_for, .. } if *pending_for != pending => {
                *pending_for = pending.clone();
                Step::Write(true)
            }
            _ => Step::Keep(false),
        })
        .unwrap_or(false)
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
        .filter(|held| matches!(held.phase, Phase::Tidied { .. }))
        .filter(move |held| held.place.id == *id || held.place.location == id.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "fix--one/0a1b2c3d/stage/code/1/delivered";

    #[test]
    fn a_notice_confirms_as_its_recipient() {
        let message = "flume: fix--one (x) code delivered [stage/code/1/delivered]; read: flume status fix--one";
        assert_eq!(
            notice_to(message, KEY, "agentplot/ops"),
            format!("{message}; confirm: flume confirm --recipient agentplot/ops {KEY}")
        );
    }

    #[test]
    fn an_earlier_messages_confirm_gives_way_to_the_recipients() {
        let read = "flume: fix--one (x) code delivered [stage/code/1/delivered]; read: flume status fix--one";
        assert_eq!(
            notice_to(
                &format!("{read}; confirm: flume confirm {KEY}"),
                KEY,
                "pane:w3:p3@/run/term.sock"
            ),
            format!("{read}; confirm: flume confirm --recipient pane:w3:p3@/run/term.sock {KEY}")
        );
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
            },
            stalled: false,
        }
    }

    /// end-delivery's "The notice of an earlier submission's failure".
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
