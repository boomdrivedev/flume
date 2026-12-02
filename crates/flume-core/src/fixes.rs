//! A base place's fixes (23, 112, 203, S120; core.53): where a base
//! place's kind names the kind its fixes run as, a forecast in conflict
//! with its base itself, or a failed or conflicting submission of it,
//! launches a place of that kind on its branch inside the settle that
//! reads it, with no caller's word (1, I6). The fix is committed onto the
//! base place before it is launched, by its number, name, place, cause
//! and when, and its launch is a side effect beside the base place's task,
//! so a settle that finds one written with no place standing for it
//! launches it, and a launch run again that finds the fix's place standing
//! takes that place as the fix once its make has ended (17, 74, 75). Each
//! forecast, by its head and base's revision, and each submission is acted
//! on once; while a fix is live none is forecast or launched; every fix,
//! a refused launch among them, counts toward its kind's bound, flume's
//! default for a stage's where it gives none, past which the base place
//! waits on its caller with what was found (130). A fix is its base
//! place's: on its branch, of the identity its launch resolved, named
//! `<base place's name>-<n>`, in its stream, at its priority, serving the
//! intent its launch named, delivering to its recipients, its brief one
//! line saying what it is for over the merge queue's words whole (43, 70,
//! 143, 147, 202; core.36). How it ended is committed onto its base place,
//! in the base place's task, before the fix is tidied, so a fix's end is never lost
//! and every fix written live whose place does not stand is one not yet
//! launched (63, 75). flume decides nothing of what a fix does: its kind
//! decides, and the merge queue's words (I6).

use crate::launch::and_list;
use crate::machine::Outcome;
use crate::{Commit, Engine};
use flume_seams::*;

/// What launches a base place's fix: its cause, what was found as the
/// base place's wait gives it, and the fix's brief (112, 203).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Found {
    pub cause: FixCause,
    /// What was found, with the merge queue's words.
    pub said: String,
    /// One line saying what the fix is for, a blank line, and the merge
    /// queue's words whole.
    pub brief: String,
}

impl Found {
    /// A forecast of `place`'s branch in conflict with its base on
    /// `files` at `onto`, the head `head` (203, 210).
    pub(crate) fn forecast(
        place: &PlaceRecord,
        head: &Revision,
        onto: &Revision,
        files: &[String],
        words: &str,
    ) -> Found {
        Found {
            cause: FixCause::Forecast {
                head: head.clone(),
                onto: onto.clone(),
            },
            said: format!("the merge queue forecast a conflict with its base: {words}"),
            brief: brief(&forecast_line(place, onto, files), words),
        }
    }

    /// The failed or conflicting submission `submission` of `place`, as
    /// its verdict gives it, a conflict at the base's revision `onto`
    /// where it is known; none for any other verdict (112, 203).
    pub(crate) fn submission(
        place: &PlaceRecord,
        submission: &str,
        verdict: &Verdict,
        onto: Option<&Revision>,
    ) -> Option<Found> {
        match verdict {
            Verdict::Failed { words } => Some(Found {
                cause: FixCause::Failed {
                    submission: submission.into(),
                },
                said: format!("the submission failed: {words}"),
                brief: brief(&failed_line(place), words),
            }),
            Verdict::Conflict { files, words } => Some(Found {
                cause: FixCause::Conflicted {
                    submission: submission.into(),
                    onto: onto.cloned(),
                },
                said: format!("the submission conflicted with its base: {words}"),
                brief: brief(&conflicted_line(place, onto, files), words),
            }),
            _ => None,
        }
    }

    /// What found the fix `cause` names, read again from the base place's
    /// held state for a fix written and never launched: the forecast it
    /// holds where it is that cause's, else the submission's verdict; the
    /// merge queue's words none where neither holds them now (17, 74).
    fn again(held: &HeldState, cause: &FixCause) -> Found {
        let place = &held.place;
        match cause {
            FixCause::Forecast { head, onto } => {
                match held.forecast.as_ref().map(|at| &at.forecast) {
                    Some(Forecast::Conflict {
                        head: at,
                        onto: on,
                        files,
                        words,
                        ..
                    }) if at == head && on == onto => {
                        Found::forecast(place, head, onto, files, words)
                    }
                    _ => Found::forecast(place, head, onto, &[], ""),
                }
            }
            FixCause::Failed { submission } | FixCause::Conflicted { submission, .. } => {
                let verdict = match (&held.submission.verdict, cause) {
                    (Some(verdict @ Verdict::Failed { .. }), FixCause::Failed { .. })
                    | (Some(verdict @ Verdict::Conflict { .. }), FixCause::Conflicted { .. }) => {
                        verdict.clone()
                    }
                    (_, FixCause::Failed { .. }) => Verdict::Failed {
                        words: String::new(),
                    },
                    _ => Verdict::Conflict {
                        files: Vec::new().into(),
                        words: String::new(),
                    },
                };
                let onto = match cause {
                    FixCause::Conflicted { onto, .. } => onto.as_ref(),
                    _ => None,
                };
                Found::submission(place, submission, &verdict, onto).unwrap_or_else(|| Found {
                    cause: cause.clone(),
                    said: String::new(),
                    brief: String::new(),
                })
            }
        }
    }
}

/// A fix's brief: the line saying what it is for, a blank line, and the
/// merge queue's words whole, unrewritten (112; core.36).
fn brief(line: &str, words: &str) -> String {
    if words.trim().is_empty() {
        return line.to_string();
    }
    format!("{line}\n\n{words}")
}

/// The files contested as a sentence names them.
fn files_named(files: &[String]) -> String {
    if files.is_empty() {
        return "the files the merge queue names".into();
    }
    and_list(files.to_vec())
}

/// The first line of a forecast conflict's fix: take the base's revision
/// in by a merge, before anything else (112, 203).
pub(crate) fn forecast_line(place: &PlaceRecord, onto: &Revision, files: &[String]) -> String {
    format!(
        "Take {} at {onto} into {}, which the merge queue forecast to conflict with it on {}: merge that revision in and commit it, resolving the files contested, before anything else.",
        place.base,
        place.branch,
        files_named(files)
    )
}

/// The first line of a conflicting submission's fix, at the base's
/// revision the merge queue tested against where it is known (112, 203).
pub(crate) fn conflicted_line(
    place: &PlaceRecord,
    onto: Option<&Revision>,
    files: &[String],
) -> String {
    let at = onto.map(|onto| format!(" at {onto}")).unwrap_or_default();
    format!(
        "Take {}{at} into {}, whose submission conflicted with it on {}: merge that revision in and commit it, resolving the files contested, before anything else.",
        place.base,
        place.branch,
        files_named(files)
    )
}

/// The first line of a failed submission's fix (112, 203).
pub(crate) fn failed_line(place: &PlaceRecord) -> String {
    format!(
        "Make {} pass the checks of {} that failed on its submission.",
        place.branch, place.base
    )
}

/// A fix's cause as a few words name it, in a base place's wait and the
/// person's form of status (56, 203).
pub fn cause_words(cause: &FixCause) -> &'static str {
    match cause {
        FixCause::Forecast { .. } => "a forecast conflict",
        FixCause::Failed { .. } => "a failed submission",
        FixCause::Conflicted { .. } => "a conflicting submission",
    }
}

/// What a base place's state `held` calls for of the fix `found` launches.
pub(crate) enum FixPlan {
    /// Nothing: a fix of the same cause was launched, or one is live,
    /// which leaves the base place waiting on it.
    Nothing,
    /// No fix past the kind's bound: the base place waits on its caller
    /// with these words, what was found and the bound spent.
    Spent(String),
    /// The fix to launch, written live.
    Launch(BaseFix),
}

/// The fix `found` launches, read from the base place's state `held`:
/// nothing where a fix of the same cause was launched, or one is live; past
/// the kind's bound, `limit` where it gives none, the words the base place
/// waits on its caller with; and otherwise the fix, its number the next
/// from 1, named `<name>-<n>`, at the place `place_of` gives that name,
/// with its cause and `now`.
pub(crate) fn plan(
    held: &HeldState,
    found: &Found,
    limit: u32,
    now: Seconds,
    place_of: &dyn Fn(&str) -> PlaceId,
) -> FixPlan {
    if held.fixes.iter().any(|fix| fix.cause == found.cause) {
        return FixPlan::Nothing;
    }
    if held.fixes.iter().any(|fix| fix.ended == FixEnded::Live) {
        return FixPlan::Nothing;
    }
    let allowed = held.place.materials.kind.fix_limit.unwrap_or(limit);
    let count = u32::try_from(held.fixes.len()).unwrap_or(u32::MAX);
    if count >= allowed {
        let spent = match count {
            1 => "Its kind's 1 fix was launched, as many as it allows".to_string(),
            n => format!("Its kind's {n} fixes were launched, as many as it allows"),
        };
        let words = format!("{}. {spent}", found.said);
        // The base place already waits on these words: nothing more.
        if held.submission.waiting.as_deref() == Some(words.as_str()) {
            return FixPlan::Nothing;
        }
        return FixPlan::Spent(words);
    }
    let number = count + 1;
    let name = format!("{}-{number}", held.place.name);
    FixPlan::Launch(BaseFix {
        number,
        place: place_of(&name).into(),
        name,
        cause: found.cause.clone(),
        launched: now,
        ended: FixEnded::Live,
    })
}

impl FixPlan {
    /// The facts of the plan: the fix's launch begun with the fix, or the
    /// words the base place waits on; and the fix's number to launch.
    pub(crate) fn facts(self) -> (Option<u32>, Vec<Commit>) {
        match self {
            FixPlan::Nothing => (None, vec![]),
            FixPlan::Spent(words) => (
                None,
                vec![Commit::of("v1.SubmissionWaits").with("waiting", words)],
            ),
            FixPlan::Launch(fix) => (Some(fix.number), vec![fix_begun(&fix)]),
        }
    }
}

impl Engine {
    /// Where a fix of the base place `held` named `name` is made, as its
    /// place profile gives the location of `<kind>--<name>`, the kind its
    /// fixes run as; the place's short name where none can be found, whose
    /// launch is then refused naming why (3, 9, C.1).
    pub(crate) fn fix_place_of(&self, held: &HeldState) -> impl Fn(&str) -> PlaceId {
        let repository = held.place.materials.repository.clone();
        let kind = held
            .place
            .materials
            .fixes_as
            .as_ref()
            .map(|fixes| fixes.identity.name.clone())
            .unwrap_or_default();
        let place = self.bound(&held.place).ok().map(|bound| bound.place);
        move |name: &str| {
            let short = format!("{kind}--{name}");
            place
                .as_ref()
                .and_then(|place| place.location(&repository, &short).ok())
                .map_or_else(|| PlaceId::new(short), PlaceId::new)
        }
    }

    /// The place standing as the base place `base`'s fix `number`, by the
    /// base place and number it holds, a tidied place's state aside.
    pub(crate) fn fix_standing(&self, base: &PlaceId, number: u32) -> Option<PlaceId> {
        self.read_every()
            .into_iter()
            .find(|held| {
                // A place whose make failed is gone since no time: it never
                // stood.
                !matches!(
                    held.phase,
                    Phase::Tidied { .. } | Phase::Gone { at: None, .. }
                ) && held
                    .place
                    .fix_of
                    .as_ref()
                    .is_some_and(|of| *of.place == *base && of.number == number)
            })
            .map(|held| held.place.id)
    }

    /// Launches the base place's fix `number`, as the effect begun for it
    /// beside the base place's task, its conclusion recording it launched
    /// or refused; where none is begun, as for a fix written live by a
    /// command that died before its launch, one is begun now.
    pub(crate) fn launch_fix(&self, base: &PlaceId, number: u32) {
        let Some(held) = self.held(base) else {
            return;
        };
        let Some(fix) = held.fixes.iter().find(|fix| fix.number == number) else {
            return;
        };
        if fix.ended != FixEnded::Live {
            return;
        }
        // One open, as a restart leaves it, runs again in the reaction.
        let open = held.effects.values().any(|effect| {
            matches!(effect.act, EffectAct::LaunchFix { number: begun, .. } if begun == number)
        });
        if !open {
            self.begin(
                base,
                EffectAct::LaunchFix {
                    number,
                    name: fix.name.clone(),
                },
                vec![],
            );
        }
    }

    /// The launch `key` of the base place `held`'s fix `number`, run beside
    /// its task, committing nothing of it: a place of the kind its kind
    /// names for fixes, on its branch, in the fix's own task, its brief what
    /// the base place holds of its cause; `FixLaunched`, also where a launch
    /// refused because the fix's place now stands takes that place as the
    /// fix; otherwise `FixRefused` with the launch's or its make's words,
    /// counting toward the bound, the base place waiting on its caller with
    /// them. The fix's make runs in its own task, and its end is read, never
    /// waited on: while it runs, none, the edge reacting the base place
    /// again at the fix's next commit, which runs this again and reads it.
    pub(crate) fn run_launch_fix(
        &self,
        held: &HeldState,
        key: &str,
        number: u32,
    ) -> Option<Outcome> {
        let place = &held.place;
        let base = &place.id;
        let (Some(fixes_as), Some(fix)) = (
            &place.materials.fixes_as,
            held.fixes.iter().find(|fix| fix.number == number),
        ) else {
            return Some(Outcome::failed(
                key,
                format!("the base place {base} holds no fix {number}"),
            ));
        };
        let found = Found::again(held, &fix.cause);
        let launch = Launch {
            repository: place.materials.repository.clone(),
            kind: fixes_as.identity.spelled.clone(),
            name: fix.name.clone(),
            base: place.branch.clone(),
            brief: Some(found.brief.clone()),
            declaration: (fixes_as.from.source == LAUNCH_SOURCE)
                .then(|| fixes_as.from.declaration_file.clone())
                .flatten(),
            priority: held.priority,
            recipients: place.recipients.clone(),
            stall_after: Some(held.stall_after),
            stream: Some(place.stream.name.clone()),
            intent: match &place.intent {
                IntentKey::Launch { name, .. } => Some(name.clone()),
                IntentKey::Base { .. } => None,
            },
            ..Launch::default()
        };
        let fix_of = FixOf {
            place: base.clone().into(),
            number,
            cause: fix.cause.clone(),
        };
        // The fix's place, where a run of this launch made it before: its
        // make is not made again.
        let location = self.launch_location(&launch).ok();
        let at = location.as_deref().map(PlaceId::new);
        let seen = at.as_ref().map_or(0, |at| self.commits_of(at));
        let made = at.as_ref().and_then(|at| self.held(at)).filter(|made| {
            made.place
                .fix_of
                .as_ref()
                .is_some_and(|of| *of.place == *base && of.number == number)
        });
        let made = match made {
            Some(made) => Ok(made),
            None => self.make_place(&launch, None, Some(&fix_of), None),
        };
        let ended = match made {
            Ok(made) => {
                let store = made.store_id().unwrap_or_default().to_string();
                self.make_ended(&made.place.id, &store)
            }
            Err(reason) => Some(Err(reason)),
        };
        let reason = match ended {
            None => {
                if let Some(at) = &at {
                    self.after_commit(at, seen, crate::After::React(base.0.clone()));
                }
                return None;
            }
            Some(Ok(_)) => None,
            // A launch refused because the fix's place now stands takes
            // that place as the fix.
            Some(Err(_)) if self.fix_standing(base, number).is_some() => None,
            Some(Err(reason)) => Some(reason),
        };
        let Some(reason) = reason else {
            return Some(Outcome::of(key, Commit::of("v1.FixLaunched")));
        };
        let identity = fixes_as.identity.spelled.clone();
        let waiting = format!(
            "The fix {number}, {identity}, was not launched: {reason}. {}",
            found.said
        );
        Some(Outcome::of(
            key,
            Commit::of("v1.FixRefused")
                .with("number", number)
                .with("reason", &reason)
                .with("waiting", waiting),
        ))
    }

    /// A fix written live onto the base place `id` whose place does not
    /// stand, launched now, so a command that died between the two loses
    /// nothing; true where a fix of the base place's is written live,
    /// standing or not, so nothing is forecast or launched beside it (17,
    /// 74, 203).
    pub(crate) fn live_fix(&self, id: &PlaceId, held: &HeldState) -> bool {
        let Some(fix) = held.fixes.iter().find(|fix| fix.ended == FixEnded::Live) else {
            return false;
        };
        if self.fix_standing(id, fix.number).is_none() {
            self.launch_fix(id, fix.number);
        }
        true
    }

    /// Writes how the fix `held` ended onto its base place's fixes, in the
    /// base place's own task, once its work is over: landed with its
    /// commit, or dropped, the base place then waiting on its caller with
    /// words naming the fix; a base place that is gone takes nothing. True
    /// where nothing is to be written, so the fix is tidied now; otherwise
    /// the base place's task, once it wrote it, tidies the fix in the fix's
    /// own task (`flume-host-decides-each-places-events-in-turn`).
    pub(crate) fn fix_ended(&self, held: &HeldState, over: &Over) -> bool {
        let Some(of) = held.place.fix_of.clone() else {
            return true;
        };
        let fix = held.place.id.clone();
        let live = |engine: &Engine| {
            engine.held(&of.place).is_some_and(|base| {
                base.fixes.iter().any(|ended| {
                    ended.number == of.number
                        && *ended.place == fix
                        && ended.ended == FixEnded::Live
                })
            })
        };
        if !live(self) {
            return true;
        }
        let ended = match over {
            Over::Landed { commit } => FixEnded::Landed {
                commit: commit.clone(),
            },
            Over::Dropped | Over::Done => FixEnded::Dropped,
        };
        let short = held.place.short();
        let base = of.place.clone();
        let (at, tidied) = (fix.clone(), fix.clone());
        let written = of.clone();
        self.in_its_task(&base, move |engine: &Engine| {
            engine.write_fix_ended(&written, &at, &short, &ended);
            let fix = tidied.clone();
            engine.in_its_task(&tidied, move |engine: &Engine| {
                engine.tidy_place(&fix, &mut crate::Tidied::default());
            });
        });
        false
    }

    /// Commits onto the base place `of` names how its fix `fix`, named
    /// `short`, ended, where its base place still holds it live.
    fn write_fix_ended(&self, of: &FixOf, fix: &PlaceId, short: &str, ended: &FixEnded) {
        self.act_on(&of.place, |base| {
            let live = base.fixes.iter().any(|held| {
                held.number == of.number && *held.place == *fix && held.ended == FixEnded::Live
            });
            if !live {
                return ((), vec![]);
            }
            let mut fact = Commit::of("v1.FixEnded").with("number", of.number);
            fact = match ended {
                FixEnded::Landed { commit } => fact.with("ended", "landed").with("commit", commit),
                _ => fact.with("ended", "dropped"),
            };
            if *ended == FixEnded::Dropped && base.phase == Phase::Live {
                fact = fact.with(
                    "waiting",
                    format!(
                        "its fix {short}, launched for {}, was dropped",
                        cause_words(&of.cause)
                    ),
                );
            }
            ((), vec![fact])
        });
    }
}

/// The `EffectBegun` of the base place's fix `fix`: its act `launch-fix`,
/// its number and its name, and the fix written live.
pub(crate) fn fix_begun(fix: &BaseFix) -> Commit {
    Commit::of("v1.EffectBegun")
        .with(
            "effect",
            serde_json::json!({"act": "launch-fix", "number": fix.number, "name": fix.name}),
        )
        .with("fix", fix)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spring() -> PlaceRecord {
        let mut place = crate::tests::record(Binding::default());
        place.name = "spring".into();
        place.branch = "train/spring".into();
        place.base = "main".into();
        place
    }

    #[test]
    fn a_forecast_conflicts_fix_takes_the_base_in() {
        let onto = Revision::new("c0ffee");
        let found = Found::forecast(
            &spring(),
            &Revision::new("aaa111"),
            &onto,
            &["README.md".into()],
            "would conflict: README.md with main",
        );
        let mut lines = found.brief.lines();
        assert_eq!(
            lines.next(),
            Some(
                "Take main at c0ffee into train/spring, which the merge queue forecast to conflict with it on README.md: merge that revision in and commit it, resolving the files contested, before anything else."
            )
        );
        assert_eq!(lines.next(), Some(""));
        assert_eq!(
            lines.collect::<Vec<_>>(),
            vec!["would conflict: README.md with main"]
        );
    }

    #[test]
    fn a_conflicting_submissions_fix_takes_the_base_in() {
        let verdict = Verdict::Conflict {
            files: vec!["README.md".into(), "src/lib.rs".into()].into(),
            words: "README.md conflicts with main".into(),
        };
        let found = Found::submission(&spring(), "7", &verdict, Some(&Revision::new("c0ffee")))
            .expect("a conflict's fix");
        assert_eq!(
            found.brief.lines().next(),
            Some(
                "Take main at c0ffee into train/spring, whose submission conflicted with it on README.md and src/lib.rs: merge that revision in and commit it, resolving the files contested, before anything else."
            )
        );
        assert!(found.brief.ends_with("\n\nREADME.md conflicts with main"));
        assert_eq!(
            found.cause,
            FixCause::Conflicted {
                submission: "7".into(),
                onto: Some(Revision::new("c0ffee")),
            }
        );
    }

    #[test]
    fn a_failed_submissions_fix_makes_the_checks_pass() {
        let verdict = Verdict::Failed {
            words: "the check test failed".into(),
        };
        let found = Found::submission(&spring(), "8", &verdict, None).expect("a failure's fix");
        assert_eq!(
            found.brief,
            "Make train/spring pass the checks of main that failed on its submission.\n\nthe check test failed"
        );
        assert!(Found::submission(&spring(), "9", &Verdict::Withdrawn, None).is_none());
    }
}
