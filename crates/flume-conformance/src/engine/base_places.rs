//! Base places: a place whose kind lands and has no stages, a branch the
//! merge queue opens and closes and the state flume holds, with no
//! worktree, whose branch other places are cut from and land on, at any
//! depth (a-base-place-is-a-branch-the-merge-queue-lands-on-and-nothing-more).
//! It is submitted by name on its caller's ask, a retry or a request to
//! merge ([`super::merge_requests`]), once none of them is live
//! (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live),
//! its outcome read from the merge queue's record of its branch, and
//! tidied by the merge queue's close. The kind is the repository's own,
//! `train`, and nothing of the core reads its name or a depth to tell it.

use super::settling::{archive, write_change};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "base places: a base place launched on main has its branch opened after its held state is written, nothing made at its location, no readiness and no agent, and waits on its caller with no worktree",
            cites: &["202", "205", "S110", "9", "10", "11", "70", "78"],
            run: a_base_place_launched_on_main,
        },
        Scenario {
            name: "base places: a base place's launch the merge queue refuses its branch is refused with its words, leaving nothing",
            cites: &["2", "8", "205"],
            run: the_merge_queue_refuses_the_branch,
        },
        Scenario {
            name: "base places: a base place whose launching command died has its branch closed by the next settle, and no held state stays",
            cites: &["17", "206", "2", "76"],
            run: a_launch_that_died_while_making,
        },
        Scenario {
            name: "base places: two changes launched on a base place's branch are cut where the merge queue says it lives, submitted to it and tidied once they land, and the base place still waits on its caller",
            cites: &["15", "202", "S110", "9", "126"],
            run: two_changes_on_a_base_places_branch,
        },
        Scenario {
            name: "base places: a base place two deep is opened from its base place's branch, and a fix on it lands there",
            cites: &["202", "205", "9", "15"],
            run: a_base_place_two_deep,
        },
        Scenario {
            name: "base places: a launch on a live change's branch is refused naming the change, and nothing is made",
            cites: &["10", "204", "S111"],
            run: on_a_changes_branch,
        },
        Scenario {
            name: "base places: a launch on a submitted base place's branch is refused naming the base place, and nothing is made",
            cites: &["204", "S111", "111"],
            run: on_a_submitted_base_places_branch,
        },
        Scenario {
            name: "base places: a launch on a branch no place holds is taken as before, cut where the merge queue says it lives",
            cites: &["9", "126", "204"],
            run: on_a_branch_no_place_holds,
        },
        Scenario {
            name: "base places: S110, a base place on main and two changes on its branch land under a caller's watch, the base place submitted by name on its caller's retry, its landing read from the merge queue's record and delivered, and its branch closed into main at its tidy",
            cites: &["S110", "63", "67", "202", "203", "204", "205", "206", "117", "124", "133", "208"],
            run: s110_a_base_place_and_two_changes_land,
        },
        Scenario {
            name: "base places: S111, a retry of a base place's submission is refused while a change on its branch works, submits once it lands, and then a launch on its branch is refused, as is a launch on a live change's branch",
            cites: &["S111", "10", "203", "204", "49"],
            run: s111_a_retry_and_a_launch_refused,
        },
        Scenario {
            name: "base places: twenty settles of a base place with no place on its branch submit nothing, and it waits on its caller",
            cites: &["111", "203"],
            run: no_settle_submits_it,
        },
        Scenario {
            name: "base places: a base place's landing is read from the merge queue's record with no inbox asked, delivered once to its recipient, and its work is over",
            cites: &["63", "133", "203", "43", "99"],
            run: landed_with_no_inbox,
        },
        Scenario {
            name: "base places: S112, a base place whose kind names no fix: its failed submission starts nothing, launches no fix and is never forecast, and it waits on its caller with the merge queue's words, delivered once; a fix its caller launches on its branch with them lands there, and the retry lands the base place",
            cites: &["S112", "112", "203", "204", "43", "36"],
            run: s112_a_failed_base_place_takes_a_fix,
        },
        Scenario {
            name: "base places: a base place whose kind names no fix: its conflicting submission starts no stage and launches no fix, and it waits on its caller with words naming the files and the base's revision it was tested against",
            cites: &["112", "203", "S112"],
            run: a_conflicting_submission,
        },
        Scenario {
            name: "base places: a drop of a base place while a change on its branch works is refused naming the change, and the base place stays live",
            cites: &["52", "204"],
            run: a_drop_while_a_change_works,
        },
        Scenario {
            name: "base places: a drop of a base place withdraws its own take and its own submission, each from its queue, and the place is removed",
            cites: &["52", "204", "212"],
            run: a_drop_with_a_take_queued,
        },
        Scenario {
            name: "base places: a base place whose submission landed is tidied by the merge queue's close into main, the place seam asked no removal, and no held state stays once its ends are delivered",
            cites: &["62", "66", "67", "204", "206", "S110"],
            run: the_landed_base_place_tidied,
        },
        Scenario {
            name: "base places: a dropped base place whose branch the merge queue keeps is removed, the branch named once with the merge queue's words in the drop's answer, and a launch of it again refused while the branch stands",
            cites: &["3", "67", "206", "52"],
            run: the_merge_queue_keeps_the_branch,
        },
        Scenario {
            name: "base places: an hour after its launch, a base place with two changes on its branch gives worktree false, waits on its places, names them, its head where the merge queue holds its branch, with no call to a remote, no stall, and a line ending 2 on its branch · open; a change gives neither worktree nor on_branch",
            cites: &["56", "61", "80", "126", "130", "203"],
            run: waiting_on_its_places,
        },
        Scenario {
            name: "base places: once the changes on its branch landed, a base place waits on its caller for its submission since the settle that read none live, is stalled after six minutes, and each recipient is delivered the stall once",
            cites: &["43", "130", "203"],
            run: waiting_on_its_caller,
        },
        Scenario {
            name: "base places: the list gives a base place with one change on its branch a line ending 1 on its branch · open",
            cites: &["139", "200", "203"],
            run: the_line_of_a_base_place_with_one_place_on_its_branch,
        },
        Scenario {
            name: "base places: a base place whose kind names mend the kind of its fixes is launched, holding repo/mend@1 as its launch resolved it from the repository's declaration",
            cites: &["21", "23", "154", "203"],
            run: a_base_place_whose_kind_names_mend,
        },
        Scenario {
            name: "base places: a base place's launch whose kind of its fixes resolves to no kind is refused naming it, the merge queue opening nothing and the store holding nothing",
            cites: &["4", "8", "154", "203"],
            run: a_fix_kind_that_resolves_to_nothing,
        },
        Scenario {
            name: "base places: a base place's launch whose kind names itself, a kind with no stages, the kind of its fixes is refused, nothing made",
            cites: &["4", "23", "203"],
            run: a_fix_kind_with_no_stages,
        },
        Scenario {
            name: "base places: a settle of every place forecasts no base place while a change works on its branch, and the base place waits on its places",
            cites: &["203", "210"],
            run: no_forecast_while_a_change_works,
        },
        Scenario {
            name: "base places: a settle forecasts no base place whose submission is open",
            cites: &["111", "203", "210"],
            run: no_forecast_while_submitted,
        },
        Scenario {
            name: "base places: a settle forecasts no base place whose kind names no fix",
            cites: &["203"],
            run: no_forecast_for_a_kind_naming_no_fix,
        },
        Scenario {
            name: "base places: three settles of a base place waiting on its caller forecast it once each, and it holds the forecast the first read, clear at main's revision, the two after writing none",
            cites: &["46", "203", "210"],
            run: forecast_while_it_waits_on_its_caller,
        },
        Scenario {
            name: "base places: a base place whose kind names a fix, waiting on its caller with no place on its branch, is forecast once at each of two settles of a caller's watch",
            cites: &["203", "225"],
            run: a_base_place_at_each_watch,
        },
        Scenario {
            name: "base places: a forecast that could not be read launches nothing and fails no settle, each settle asking again, and the base place holds it unread with the merge queue's words",
            cites: &["17", "203", "210"],
            run: a_forecast_that_could_not_be_read,
        },
        Scenario {
            name: "base places: a base place's failed submission, its kind naming mend, is delivered once to ops and launches mend--spring-1 inside the settle that reads it, its brief asking it to make the branch pass main's checks over the merge queue's words; no agent starts in the base place",
            cites: &["1", "43", "112", "203", "I6"],
            run: a_failed_submission_launches_mend,
        },
        Scenario {
            name: "base places: a base place's conflicting submission, its kind naming mend, launches mend--spring-1, its brief asking it to merge main's revision tested against in, resolving README.md, over the merge queue's words naming both",
            cites: &["112", "203"],
            run: a_conflicting_submission_launches_mend,
        },
        Scenario {
            name: "base places: a submission in conflict on README.md with the waiting entry of bolt/ahead launches no fix over two settles and asks no forecast, and the base place holds the wait on that entry, queued on main, since the settle that read the conflict",
            cites: &["203", "210"],
            run: a_submission_in_conflict_with_an_entry_ahead,
        },
        Scenario {
            name: "base places: a caller's retry of train--spring's submission while it waits on the entry of bolt/ahead its conflict named submits train/spring by name, and the wait ends",
            cites: &["111", "203"],
            run: a_retry_while_it_waits_on_an_entry,
        },
        Scenario {
            name: "base places: a forecast in conflict on README.md with the waiting entry of bolt/ahead is held with the wait on that entry by the first settle, which launches nothing, and the second asks no forecast",
            cites: &["203", "210"],
            run: a_forecast_in_conflict_with_an_entry_ahead,
        },
        Scenario {
            name: "base places: a conflicting submission whose named entry of bolt/ahead main already holds reads the entry by its id and launches mend--spring-1 in the settle that reads it, its brief naming the entry and main's revision it takes",
            cites: &["203", "112"],
            run: a_conflict_whose_named_entry_the_base_already_holds,
        },
        Scenario {
            name: "base places: the case of 2026-12-19, a submission in conflict with the waiting entry of bolt/ahead, which then lands on main: the next settle launches mend--spring-1, its cause the conflicting submission, at main's revision that holds the entry, its brief naming the entry, and the fetcher asked no head",
            cites: &["203", "212"],
            run: a_conflict_with_an_entry_that_then_lands,
        },
        Scenario {
            name: "base places: a submission in conflict with the waiting entry of bolt/ahead, which lands on main and is taken into train/spring before the next settle, launches no fix, and the base place waits on its caller's retry",
            cites: &["203", "212"],
            run: the_branch_holds_it_already,
        },
        Scenario {
            name: "base places: a submission or a forecast in conflict with the waiting entry of bolt/ahead, which lands on main and is taken into train/spring, main then moving on, launches no fix, and the base place waits on its caller's retry with words naming the entry and its landing and not main's newest revision",
            cites: &["203", "212"],
            run: the_branch_holds_the_landing_and_main_moved_on,
        },
        Scenario {
            name: "base places: a submission in conflict with two entries that both land, of which train/spring holds the first or neither, launches mend--spring-1 at main's newest revision, its brief naming both",
            cites: &["203", "212"],
            run: the_branch_lacks_a_named_landing,
        },
        Scenario {
            name: "base places: a submission in conflict with two entries that both land, whose landings only the branch's remote holds, keeps its wait while the remote refuses its head, and then launches no fix on one read of that head",
            cites: &["203", "212"],
            run: the_branchs_head_is_read_once_for_every_landing,
        },
        Scenario {
            name: "base places: a submission in conflict with the waiting entry of bolt/ahead, which the merge queue then withdraws, launches no fix and submits nothing over ten settles; the base place waits on its caller's retry with words naming the entry and that it left the queue unlanded, and the retry submits train/spring by name",
            cites: &["111", "203"],
            run: a_conflict_with_an_entry_that_leaves_the_queue_unlanded,
        },
        Scenario {
            name: "base places: a forecast in conflict with the waiting entry of bolt/ahead launches nothing and holds the wait on it, and once the entry lands on main the next settle launches mend--spring-1, taking main at the revision that holds it",
            cites: &["203", "210", "46"],
            run: a_conflict_with_an_entry_queued_ahead,
        },
        Scenario {
            name: "base places: a forecast conflict of a base place waiting on its caller in east at priority 4 launches mend--spring-1 on its branch inside a settle of every place, in build by the host's selector for mend and not in east, labelled operation by that selector, at priority 4, delivering to ops from its base place, holding its base place, its number and the forecast as its cause",
            cites: &["9", "15", "43", "70", "143", "147", "180", "202", "203", "S120"],
            run: a_forecast_conflict_launches_mend,
        },
        Scenario {
            name: "base places: a forecast conflict of a base place of the attached drive drv-a, named vpp, launched in east, no selector naming a stream for mend or its repository, launches mend--spring-1 as a place of drv-a in vpp, from drive",
            cites: &["143", "203"],
            run: a_fix_of_an_attached_drives_base_place,
        },
        Scenario {
            name: "base places: a forecast conflict's fix is briefed to merge main at the revision forecast into the branch, resolving the files contested, before anything else, over the merge queue's words",
            cites: &["112", "203"],
            run: the_brief_of_a_forecast_conflicts_fix,
        },
        Scenario {
            name: "base places: S120, a base place whose changes landed is forecast in conflict at the host's watch once main lands a change to README.md, its fix launched for it in default, which nothing else names, with the merge queue's words, landed on its branch, the next forecast clear, and the caller's retry lands the base place",
            cites: &["S120", "23", "43", "130", "143", "203", "208", "210"],
            run: s120_a_base_place_forecast_in_conflict_launches_its_fix,
        },
        Scenario {
            name: "base places: no forecast is asked while a base place's fix is live; the settle after it lands asks one, the base place waits on its caller once it is clear, and the caller's retry submits its branch by name, which lands",
            cites: &["111", "203", "S120"],
            run: the_fix_lands_and_the_forecast_is_clear,
        },
        Scenario {
            name: "base places: two settles of every place side by side reading one forecast conflict launch one fix, and the base place holds one",
            cites: &["17", "75", "203"],
            run: two_settles_at_once,
        },
        Scenario {
            name: "base places: a fix written onto its base place whose launching command died before it was made is launched by the next settle, the base place holding one fix",
            cites: &["17", "74", "203"],
            run: a_launch_that_died_between_its_writing_and_its_making,
        },
        Scenario {
            name: "base places: a dropped fix leaves its base place waiting on its caller with words naming it dropped, and three settles of the same forecast launch nothing more; once main moves and the forecast conflicts there, the next settle launches mend--spring-2",
            cites: &["63", "75", "130", "203"],
            run: a_fix_dropped,
        },
        Scenario {
            name: "base places: a forecast conflict read at main's revision once its kind's bound of 1 fix is spent against it, mend--spring-1 dropped and a change landed on train/spring, launches nothing, and the base place waits on its caller with the merge queue's words and the bound spent, stalled after six minutes and delivered to ops once",
            cites: &["23", "43", "130", "203"],
            run: the_bound_spent,
        },
        Scenario {
            name: "base places: once the bound of 1 is spent against main's revision, main moving and the forecast conflicting there, the next settle launches mend--spring-2, which holds main's new revision as the one it was launched against",
            cites: &["23", "203"],
            run: a_newer_revision_starts_a_new_count,
        },
        Scenario {
            name: "base places: a base place whose kind gives no bound runs flume's default for a stage's, two fixes against one revision of main, and a third conflict there launches nothing",
            cites: &["23", "58", "203"],
            run: the_bound_left_out,
        },
        Scenario {
            name: "base places: a fix whose launch is refused, its branch standing, counts as a fix held refused with the refusal's words, the base place waiting on its caller with them, and the same forecast launches nothing more",
            cites: &["3", "4", "203"],
            run: a_refused_launch,
        },
        Scenario {
            name: "base places: a fix whose launch finds that its base's queue cannot be read stays the base place's live fix, flume's log saying once that it waits, and is launched by a settle once the queue reads",
            cites: &["3", "4", "203"],
            run: a_fix_waits_for_the_merge_queue,
        },
        Scenario {
            name: "base places: a base place launched with mend at version 1, whose repository then declares mend at version 2, has its fix launched as repo/mend@1, refused naming it, and waits on its caller with the refusal's words",
            cites: &["21", "154", "203"],
            run: a_declaration_changed_after_the_launch,
        },
        Scenario {
            name: "base places: a take asked of a base place waiting on its caller, main moved since its launch, logs take main into train/spring, answers take 1 of main at main's revision open, starts no agent, and status gives the take open",
            cites: &["1", "117", "212"],
            run: a_take_asked_waiting_on_its_caller,
        },
        Scenario {
            name: "base places: a base place that landed after a stop cut off its second take is tidied, the take ended with no record, where the merge queue never got it",
            cites: &["212", "63"],
            run: a_landing_after_a_take_cut_off,
        },
        Scenario {
            name: "base places: a base place that landed is kept while the merge queue has not taken in the request of its take",
            cites: &["212", "63"],
            run: a_landing_with_a_take_requested,
        },
        Scenario {
            name: "base places: a base place that landed while a take is queued is tidied once the merge queue ended the take, which launches nothing",
            cites: &["212", "63"],
            run: a_landing_with_a_take_queued,
        },
        Scenario {
            name: "base places: a take asked while a change works on its branch logs take main into train/spring, and the change goes on working",
            cites: &["212"],
            run: a_take_asked_while_a_change_works,
        },
        Scenario {
            name: "base places: a take asked of a change is refused naming the change and that only a base place takes its base in, and no take is logged",
            cites: &["212"],
            run: a_take_asked_of_a_change,
        },
        Scenario {
            name: "base places: a take asked while the base place's submission is held under test is refused naming the open submission, and no take is logged",
            cites: &["111", "212"],
            run: a_take_asked_while_its_submission_is_open,
        },
        Scenario {
            name: "base places: a take asked while mend--spring-1 works for train--spring is refused naming mend--spring-1, and no take is logged",
            cites: &["203", "212"],
            run: a_take_asked_while_its_fix_is_live,
        },
        Scenario {
            name: "base places: a take asked twice while the merge queue holds the first under test answers take 1 open the second time, and one take is logged",
            cites: &["212"],
            run: a_take_asked_twice,
        },
        Scenario {
            name: "base places: a take the merge queue refuses is answered refused with its words, status gives take 1 refused with them, nothing is launched, and the base place waits as it did",
            cites: &["43", "212"],
            run: a_take_refused,
        },
        Scenario {
            name: "take: a take a stop cut off is followed from the merge queue's records, or refused where they hold none",
            cites: &["212", "120", "77"],
            run: a_take_cut_off,
        },
        Scenario {
            name: "submit: a base place's landing after a submit that a stop cut off, its branch in no copy of the host's: it waits while the branch cannot be read, and ends the place where the remote holds the branch no more, where no ref of it is left, and where the repository's own branch is gone",
            cites: &["124", "120", "77"],
            run: a_cut_off_landing_whose_branch_is_gone,
        },
        Scenario {
            name: "base places: a take held under test is read open by the settle after it, landed by the settle after the merge queue lands it, and the next settle acts on nothing, no inbox asked for the base place",
            cites: &["99", "133", "212"],
            run: a_take_read_under_test_then_landed,
        },
        Scenario {
            name: "base places: a clean take of a base place waiting on its caller is held landed with the commit its branch then stands at, delivers nothing, launches nothing, and the base place waits on its caller as it did",
            cites: &["203", "212"],
            run: a_clean_take,
        },
        Scenario {
            name: "base places: a take the merge queue's record gives withdrawn is held withdrawn by the settle that reads it, launches nothing, and the base place waits as it did",
            cites: &["43", "212"],
            run: a_take_withdrawn,
        },
        Scenario {
            name: "base places: a take the merge queue's record finds in conflict on README.md against main's revision, its kind naming mend, launches mend--spring-1 on train/spring inside the settle that reads it, its cause the take's conflict, briefed to merge that revision in, and no agent starts in train--spring",
            cites: &["112", "203", "212"],
            run: a_conflicting_take_launches_mend,
        },
        Scenario {
            name: "base places: a take the merge queue's record fails naming the check test, its kind naming mend, launches mend--spring-1, its cause the take's failure, and a second settle launches nothing more",
            cites: &["203", "212"],
            run: a_failed_take_launches_mend,
        },
        Scenario {
            name: "base places: a failed take of a base place whose kind names no fix launches nothing, and the base place waits on its caller with words naming the take and the check test",
            cites: &["203", "212"],
            run: a_failed_take_with_no_fix_kind,
        },
        Scenario {
            name: "base places: a take the merge queue's record fails naming the check test is delivered to ops once over three settles as the end of take 1 with the merge queue's words, and a landed take after it is delivered to no one",
            cites: &["43", "212"],
            run: a_failed_take_delivered,
        },
        Scenario {
            name: "base places: a retry of a base place's submission while its take is held under test is refused naming take 1, and nothing is submitted",
            cites: &["203", "212"],
            run: a_retry_while_a_take_is_open,
        },
        Scenario {
            name: "base places: a settle of a base place whose kind names mend asks no forecast while its take is held under test, and once the take lands the next settle forecasts train/spring onto main",
            cites: &["203", "210", "212"],
            run: no_forecast_while_a_take_is_open,
        },
        Scenario {
            name: "base places: a base place with no place on its branch whose take is held under test waits on the merge queue six minutes on, not stalled and delivering no stall, and waits on its caller again once the take lands",
            cites: &["130", "212"],
            run: waiting_on_its_take,
        },
        Scenario {
            name: "base places: a take of main into train/spring the merge queue made itself, found in conflict on README.md against main's revision, is held as take 1 at that revision by the first settle, which launches mend--spring-1, its cause the take's conflict; the second settle launches nothing more",
            cites: &["203", "212"],
            run: a_take_the_merge_queue_made_after_a_landing,
        },
        Scenario {
            name: "base places: a settle of a base place whose kind names mend asks no forecast while a take the merge queue made itself is held under test, and status gives the take open and the base place waiting on the merge queue",
            cites: &["203", "212"],
            run: no_forecast_while_the_merge_queues_own_take_is_open,
        },
        Scenario {
            name: "base places: a take of main into train/spring found in conflict on README.md while a change works on the branch launches no fix while the change works, and the settle after the change lands launches mend--spring-1, its cause the take's conflict",
            cites: &["203", "212"],
            run: a_conflicting_take_while_a_change_works,
        },
        Scenario {
            name: "take: a settle that runs between a take's claim and its answer writes nothing of the take, though the merge queue's own withdrawn take stands, and the answer is recorded with its own id",
            cites: &["212"],
            run: a_settle_while_a_take_is_asked,
        },
        Scenario {
            name: "take: a held take whose entry is withdrawn, a newer take landed, ends withdrawn at the first settle, and the newer is counted landed at the second",
            cites: &["99", "212"],
            run: a_held_take_withdrawn_with_a_newer_landed,
        },
        Scenario {
            name: "take: a held take whose entry the merge queue no longer has is refused, saying so, and its caller's second ask is taken; one it could not read stays open",
            cites: &["212"],
            run: a_held_take_whose_entry_is_gone,
        },
        Scenario {
            name: "base places: a take's fix that waited while mend--spring-1 worked is not launched once mend--spring-1 lands holding the revision its conflict was found at",
            cites: &["203", "212"],
            run: a_waiting_fix_for_a_conflict_that_is_over,
        },
        Scenario {
            name: "base places: a held take read in conflict after a newer take landed launches no fix, since the branch holds the revision it was found at",
            cites: &["203", "212"],
            run: an_old_conflict_read_after_a_newer_take_landed,
        },
        Scenario {
            name: "base places: the merge queue's own take, open, passed over by a newer landed one and then read in conflict, launches no fix",
            cites: &["203", "212"],
            run: the_merge_queues_old_take_read_in_conflict,
        },
        Scenario {
            name: "base places: a conflicting take's fix waits while train/spring's head cannot be read, and is launched at the settle that reads it",
            cites: &["203", "212"],
            run: a_conflicting_take_whose_branch_cannot_be_read,
        },
        Scenario {
            name: "base places: a failed take's fix that waited for a change is launched where the change was dropped, and where it landed the base place waits on its caller",
            cites: &["203", "212"],
            run: a_failed_take_while_a_change_works,
        },
        Scenario {
            name: "base places: a take in conflict with an entry of its branch's queue launches no fix once the entry landed and the branch holds the revision the conflict was found at",
            cites: &["203", "212"],
            run: a_contested_take_that_is_over,
        },
        Scenario {
            name: "base places: twenty settles of a base place behind main, asked no take, take nothing in",
            cites: &["1", "212"],
            run: twenty_settles_behind_main,
        },
    ]
}

/// The repository's kind that lands with no stages, so its places are
/// base places, naming no kind for its fixes.
pub(crate) fn train() -> Kind {
    kind("train", true, vec![])
}

/// The base place `train--<name>` launched on `base` for the recipient
/// `ops`.
pub(crate) fn train_on(world: &World, name: &str, base: &str) -> Result<PlaceId, String> {
    world.kinds.set_kinds(REPOSITORY, vec![train()]);
    let mut launch = Launch {
        base: base.into(),
        ..launch("train", name, None)
    };
    launch.recipients = vec!["ops".into()];
    launched(&world.engine.launch(&launch))?;
    Ok(World::id("train", name))
}

/// The repository's kind that lands with one code stage delivering
/// commits, the kind a base place's kind names for its fixes.
pub(crate) fn mend() -> Kind {
    kind(
        "mend",
        true,
        vec![stage("code", Some(Deliverable::Commits), "{{brief}}")],
    )
}

/// `train` naming `fix` the kind of its fixes, with `limit` its bound
/// where one is given.
pub(crate) fn train_naming(fix: &str, limit: Option<u32>) -> Kind {
    Kind {
        fix: Some(fix.into()),
        fix_limit: limit,
        ..train()
    }
}

/// The launch of `train--spring` on `main` for the recipient `ops`.
fn spring_launch() -> Launch {
    Launch {
        recipients: vec!["ops".into()],
        ..launch("train", "spring", None)
    }
}

/// The base place `train--spring` on `main`, its kind naming `mend` the
/// kind of its fixes with `limit` its bound, the repository declaring
/// both; its recipient `ops` a session that asks nothing.
pub(crate) fn spring_mended(world: &World, limit: Option<u32>) -> Result<PlaceId, String> {
    spring_mended_at(world, limit, 0)
}

/// [`spring_mended`], launched at `priority`.
pub(crate) fn spring_mended_at(
    world: &World,
    limit: Option<u32>,
    priority: i64,
) -> Result<PlaceId, String> {
    world.terminal.add_session("ops", AgentState::Waiting);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![train_naming("mend", limit), mend()]);
    launched(&world.engine.launch(&Launch {
        priority,
        ..spring_launch()
    }))?;
    Ok(World::id("train", "spring"))
}

/// The base place `train--spring` on `main`, its recipient `ops` a
/// session that asks nothing.
pub(crate) fn spring(world: &World) -> Result<PlaceId, String> {
    world.terminal.add_session("ops", AgentState::Waiting);
    train_on(world, "spring", "main")
}

/// A change named `name` launched on `base` and run to its verify stage,
/// begun: a place that works on the base.
pub(crate) fn change_working(world: &World, name: &str, base: &str) -> Result<PlaceId, String> {
    let id = World::id("change", name);
    launched(&world.engine.launch(&Launch {
        base: base.into(),
        ..launch("change", name, Some("plan it"))
    }))?;
    world.settle(&id);
    write_change(world, name);
    world.settle(&id);
    world.settle(&id);
    world.tick(&format!("change/{name}"), name, 1, 1);
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "verify"),
        Some(StageState::Begun),
        "{name}'s verify"
    );
    Ok(id)
}

/// A change working on `base` archived, so its next settle submits it,
/// the merge queue's round lands it and its tidy removes it.
pub(crate) fn change_lands(world: &World, name: &str) -> Result<(), String> {
    let id = World::id("change", name);
    archive(world, name);
    world.settle(&id);
    ensure!(
        world.held(&id).is_none(),
        "{name} did not land and go: {:?}",
        world.held(&id).map(|held| held.phase)
    );
    Ok(())
}

fn a_base_place_launched_on_main(_: &()) -> Outcome {
    let world = World::new();
    let opened_before = Arc::new(AtomicUsize::new(usize::MAX));
    {
        let queue = world.queue.clone();
        let opened_before = opened_before.clone();
        world.store.before_next_write(move || {
            opened_before.store(queue.log.count("open"), Ordering::SeqCst);
        });
    }
    let id = spring(&world)?;
    ensure_eq!(
        opened_before.load(Ordering::SeqCst),
        0,
        "the opens before the held state's first write"
    );
    ensure_eq!(
        world.queue.log.of("open"),
        vec!["open train/spring from main".to_string()],
        "the merge queue's opens"
    );
    ensure_eq!(world.place.log.count("make"), 0, "the place seam's makes");
    ensure_eq!(world.place.log.count("ready"), 0, "readiness run");
    ensure!(!world.place.exists(&id.0), "something stands at {id}");
    ensure_eq!(world.terminal.log.count("open"), 0, "the terminal's opens");
    let held = world.held(&id).ok_or("no held state")?;
    ensure_eq!(
        Some(held.place.base_revision.clone()),
        world.git.branch_head(REPOSITORY, "train/spring"),
        "the base revision held, the one open made the branch at"
    );
    ensure_eq!(held.phase, Phase::Live, "the phase");
    ensure!(held.stages.is_empty(), "a stage held: {:?}", held.stages);
    let status = world.status(&id)?;
    ensure_eq!(status.current, None, "the current stage");
    ensure_eq!(status.worktree, Some(false), "worktree");
    ensure_eq!(status.on_branch, Some(vec![]), "on_branch");
    ensure!(status.agent.is_none(), "an agent: {:?}", status.agent);
    let waiting = status.waiting_on.ok_or("waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage, waiting.why),
        (Act::Retry, None, Waits::Unsubmitted),
        "the move it waits on its caller for"
    );
    ensure_eq!(
        status.waits_on,
        Some(flume_core::WaitsOn::Caller),
        "whom it waits on"
    );
    ensure_eq!(status.line.short, "waiting on its caller", "its line");
    Ok(())
}

fn the_merge_queue_refuses_the_branch(_: &()) -> Outcome {
    let world = World::new();
    let words = "the policy names no table for train/spring";
    world.queue.answer_open(
        REPOSITORY,
        "train/spring",
        BranchOpened::Refused {
            reason: words.into(),
        },
    );
    world.kinds.set_kinds(REPOSITORY, vec![train()]);
    let reason = refused(&world.engine.launch(&launch("train", "spring", None)))?;
    ensure!(reason.contains(words), "the refusal: {reason}");
    ensure!(
        world.store.places().is_empty(),
        "the store holds {:?}",
        world.store.places()
    );
    ensure_eq!(world.place.log.count("make"), 0, "the place seam's makes");
    Ok(())
}

fn a_launch_that_died_while_making(_: &()) -> Outcome {
    let world = World::new();
    let id = spring(&world)?;
    let by = world.host.another_command();
    let held = world.making(&id, by.clone());
    world.engine().settle(None);
    ensure!(
        world.held(&id).is_some(),
        "a base place its live launch makes was undone"
    );
    ensure_eq!(world.ended(&held), None, "the store's end while it lives");
    ensure_eq!(world.queue.log.count("close"), 0, "closes while it lives");
    world.host.end_command(&by);
    world.engine().settle(None);
    ensure_eq!(
        world.queue.log.of("close"),
        vec!["close train/spring into main".to_string()],
        "the merge queue's closes"
    );
    ensure!(
        world.held(&id).is_none(),
        "the dead launch's held state stays"
    );
    ensure_eq!(
        world.ended(&held),
        Some("refused".to_string()),
        "the store's end of the undone launch"
    );
    ensure!(
        world.git.branch_head(REPOSITORY, "train/spring").is_none(),
        "the branch open made stays"
    );
    ensure_eq!(
        world.place.log.count("remove"),
        0,
        "the place seam's removes"
    );
    ensure_eq!(
        world.place.log.count("remove_branch"),
        0,
        "the place seam's branch removals"
    );
    Ok(())
}

fn two_changes_on_a_base_places_branch(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    let at = world
        .git
        .branch_head(REPOSITORY, "train/spring")
        .ok_or("no branch train/spring")?;
    for name in ["one", "two"] {
        let id = change_working(&world, name, "train/spring")?;
        let held = world.held(&id).ok_or("no change")?;
        ensure_eq!(held.place.base_revision, at, "{name}'s cut");
        ensure_eq!(
            held.place.base_from,
            Some(BaseFrom::MergeQueue),
            "where {name}'s base was read"
        );
    }
    for name in ["one", "two"] {
        change_lands(&world, name)?;
        let submitted = world
            .queue
            .submissions(REPOSITORY, &format!("change/{name}"));
        ensure_eq!(
            submitted
                .iter()
                .map(|submission| submission.target.as_str())
                .collect::<Vec<_>>(),
            vec!["train/spring"],
            "{name}'s targets"
        );
    }
    world.engine().settle(None);
    let status = world.status(&spring)?;
    ensure_eq!(status.phase, Phase::Live, "the base place's phase");
    ensure_eq!(
        status.waiting_on.map(|waiting| waiting.why),
        Some(Waits::Unsubmitted),
        "what the base place waits on its caller for"
    );
    ensure_eq!(
        world.queue.log.count("submit"),
        2,
        "the submissions, the two changes' alone"
    );
    Ok(())
}

fn a_base_place_two_deep(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    let week = train_on(&world, "week", "train/spring")?;
    ensure_eq!(
        world.queue.log.of("open"),
        vec![
            "open train/spring from main".to_string(),
            "open train/week from train/spring".to_string(),
        ],
        "the merge queue's opens"
    );
    let at = world
        .git
        .branch_head(REPOSITORY, "train/week")
        .ok_or("no branch train/week")?;
    let fix = World::id("fix", "deep");
    launched(&world.engine.launch(&Launch {
        base: "train/week".into(),
        ..launch("fix", "deep", Some("mend it"))
    }))?;
    ensure_eq!(
        world.held(&fix).map(|held| held.place.base_revision),
        Some(at),
        "the fix's cut"
    );
    world.settle(&fix);
    world.commit("fix/deep", &["deep.rs"]);
    world
        .agent
        .set_own_work(&World::identity("fix", "deep", "code", 1), Reading::No);
    world.settle(&fix);
    ensure!(world.held(&fix).is_none(), "the fix did not land and go");
    let submitted = world.queue.submissions(REPOSITORY, "fix/deep");
    ensure!(
        matches!(
            submitted.as_slice(),
            [Submission { target, state: SubmissionState::Landed { .. }, .. }] if target == "train/week"
        ),
        "the fix's submissions: {submitted:?}"
    );
    ensure_eq!(
        world.held(&week).map(|held| held.phase),
        Some(Phase::Live),
        "the base place two deep"
    );
    Ok(())
}

fn on_a_changes_branch(_: &()) -> Outcome {
    let world = World::new();
    change_working(&world, "one", "main")?;
    world.place.log.clear();
    world.queue.log.clear();
    let before = world.store.places();
    let reason = refused(&world.engine.launch(&Launch {
        base: "change/one".into(),
        ..launch("fix", "under", Some("mend it"))
    }))?;
    ensure!(
        reason.contains(&World::id("change", "one").to_string()),
        "the refusal names no change: {reason}"
    );
    ensure_eq!(world.store.places(), before, "the places held");
    ensure_eq!(world.place.log.count("make"), 0, "the place seam's makes");
    ensure_eq!(world.queue.log.count("open"), 0, "the merge queue's opens");
    Ok(())
}

fn on_a_submitted_base_places_branch(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    world
        .engine()
        .retry(&spring, flume_core::Retry::Submission, None, false);
    ensure_eq!(
        world.queue.log.count("submit"),
        1,
        "the base place's submits"
    );
    world.place.log.clear();
    let before = world.store.places();
    let reason = refused(&world.engine.launch(&Launch {
        base: "train/spring".into(),
        ..launch("fix", "late", Some("mend it"))
    }))?;
    ensure!(
        reason.contains(&spring.to_string()),
        "the refusal names no base place: {reason}"
    );
    ensure_eq!(world.store.places(), before, "the places held");
    ensure_eq!(world.place.log.count("make"), 0, "the place seam's makes");
    Ok(())
}

fn on_a_branch_no_place_holds(_: &()) -> Outcome {
    let world = World::new();
    let old = world.commit("bolt/old", &["old.rs"]);
    let id = World::id("fix", "on-old");
    launched(&world.engine.launch(&Launch {
        base: "bolt/old".into(),
        ..launch("fix", "on-old", Some("mend it"))
    }))?;
    let held = world.held(&id).ok_or("no place")?;
    ensure_eq!(held.place.base_revision, old, "the cut");
    ensure_eq!(
        held.place.base_from,
        Some(BaseFrom::MergeQueue),
        "where the base was read"
    );
    ensure_eq!(world.place.log.count("make"), 1, "the place seam's makes");
    Ok(())
}

/// The notice a base place's end is sent to its recipient as, with its
/// key, pointing at status where the place waits on no move of its
/// caller's as it is sent.
fn notice(name: &str, what: &str, key: &str) -> String {
    format!("flume: train--{name} {what} [{key}]; read: flume status train--{name}")
}

/// The notice of an end sent while the place waits on its caller, which
/// points at the inbox.
fn notice_waiting(name: &str, what: &str, key: &str) -> String {
    format!("flume: train--{name} {what} [{key}]; read: flume inbox")
}

/// A retry of the base place's submission, or its refusal's reason.
pub(crate) fn retry_submission(world: &World, place: &PlaceId) -> Result<(), String> {
    match world
        .engine()
        .retry(place, flume_core::Retry::Submission, None, false)
    {
        flume_core::Answer::Acted { .. } => Ok(()),
        other => Err(format!("the retry answered {other:?}")),
    }
}

fn s110_a_base_place_and_two_changes_land(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let watch = || world.engine().settle_every(30);
    watch();
    let spring = train_on(&world, "spring", "main")?;
    ensure_eq!(
        world.queue.log.of("open"),
        vec!["open train/spring from main".to_string()],
        "the merge queue's opens"
    );
    ensure_eq!(world.place.log.count("make"), 0, "the place seam's makes");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    for name in ["one", "two"] {
        launched(&world.engine.launch(&Launch {
            base: "train/spring".into(),
            ..launch("change", name, Some("plan it"))
        }))?;
    }
    watch();
    for name in ["one", "two"] {
        write_change(&world, name);
    }
    watch();
    watch();
    for name in ["one", "two"] {
        world.tick(&format!("change/{name}"), name, 1, 1);
    }
    watch();
    watch();
    for name in ["one", "two"] {
        ensure_eq!(
            world.stage_state(&World::id("change", name), "verify"),
            Some(StageState::Begun),
            "{name}'s verify"
        );
        archive(&world, name);
    }
    // Each watch's settle steps the branch's queue once, so the second
    // change, submitted after the first's round, lands at the next.
    watch();
    watch();
    for name in ["one", "two"] {
        ensure!(
            world.held(&World::id("change", name)).is_none(),
            "{name} did not land and go"
        );
        let submitted = world
            .queue
            .submissions(REPOSITORY, &format!("change/{name}"));
        ensure!(
            matches!(
                submitted.as_slice(),
                [Submission { target, state: SubmissionState::Landed { .. }, .. }] if target == "train/spring"
            ),
            "{name}'s submissions: {submitted:?}"
        );
    }
    ensure!(
        world
            .queue
            .submissions(REPOSITORY, "train/spring")
            .is_empty(),
        "the base place was submitted by a settle"
    );
    ensure_eq!(
        world.status(&spring)?.waiting_on.map(|waiting| waiting.why),
        Some(Waits::Unsubmitted),
        "what the base place waits on its caller for"
    );
    retry_submission(&world, &spring)?;
    ensure_eq!(
        world.queue.log.of("submit").last().cloned(),
        Some("submit train/spring named at 0".to_string()),
        "the base place's submit"
    );
    let (landed, sent) = match world
        .queue
        .submissions(REPOSITORY, "train/spring")
        .as_slice()
    {
        [Submission {
            target,
            state: SubmissionState::Landed { commit },
            head: Some(sent),
            ..
        }] if target == "main" => (commit.clone(), sent.clone()),
        other => return Err(format!("the base place's submissions: {other:?}")),
    };
    ensure_eq!(
        world.terminal.notices("ops"),
        vec![world.told_of(
            &notice(
                "spring",
                &format!("submission landed {landed}, sent at {sent}"),
                "submission/1/landed"
            ),
            "ops"
        )],
        "the notices to ops"
    );
    ensure!(world.held(&spring).is_none(), "the base place stays");
    ensure_eq!(
        world.queue.log.of("close"),
        vec!["close train/spring into main".to_string()],
        "the merge queue's closes"
    );
    ensure!(
        world.git.branch_head(REPOSITORY, "train/spring").is_none(),
        "the base place's branch stays"
    );
    let location = spring.to_string();
    ensure!(
        !world
            .place
            .log
            .calls()
            .iter()
            .chain(world.queue.log.of("inbox").iter())
            .any(|call| call.split(' ').any(|word| word == location)
                || call.starts_with(&format!("remove_branch {REPOSITORY} train/spring "))),
        "the place seam or an inbox was asked of the base place: {:?}",
        world.place.log.calls()
    );
    for name in ["one", "two"] {
        ensure!(
            world
                .git
                .branch_head(REPOSITORY, &format!("change/{name}"))
                .is_none(),
            "{name}'s branch stays"
        );
    }
    Ok(())
}

fn s111_a_retry_and_a_launch_refused(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    change_working(&world, "one", "train/spring")?;
    let reason = match world
        .engine()
        .retry(&spring, flume_core::Retry::Submission, None, false)
    {
        answer @ flume_core::Answer::Refused { .. } => refused(&answer)?,
        other => return Err(format!("the retry answered {other:?}")),
    };
    ensure!(
        reason.contains(&World::id("change", "one").to_string()),
        "the refusal names no change: {reason}"
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "submits");
    change_lands(&world, "one")?;
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    retry_submission(&world, &spring)?;
    ensure_eq!(
        world.queue.log.of("submit").last().cloned(),
        Some("submit train/spring named at 0".to_string()),
        "the base place's submit"
    );
    let reason = refused(&world.engine.launch(&Launch {
        base: "train/spring".into(),
        ..launch("fix", "late", Some("mend it"))
    }))?;
    ensure!(
        reason.contains(&spring.to_string()),
        "the refusal names no base place: {reason}"
    );
    change_working(&world, "two", "main")?;
    let reason = refused(&world.engine.launch(&Launch {
        base: "change/two".into(),
        ..launch("fix", "under", Some("mend it"))
    }))?;
    ensure!(
        reason.contains(&World::id("change", "two").to_string()),
        "the refusal names no change: {reason}"
    );
    Ok(())
}

fn no_settle_submits_it(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    for _ in 0..20 {
        world.engine().settle(None);
    }
    ensure_eq!(world.queue.log.count("submit"), 0, "submits");
    let status = world.status(&spring)?;
    ensure_eq!(
        status.waits_on,
        Some(flume_core::WaitsOn::Caller),
        "whom it waits on"
    );
    ensure_eq!(
        status.waiting_on.map(|waiting| (waiting.act, waiting.why)),
        Some((Act::Retry, Waits::Unsubmitted)),
        "what it waits on its caller for"
    );
    Ok(())
}

fn landed_with_no_inbox(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    retry_submission(&world, &spring)?;
    ensure_eq!(
        world.status(&spring)?.line.short,
        "submitted",
        "the line while under test"
    );
    world
        .queue
        .decide(REPOSITORY, "train/spring", flume_fakes::Plan::Land);
    let stored = world
        .held(&spring)
        .and_then(|held| held.trace.map(|trace| trace.trace))
        .ok_or("the base place names no trace")?;
    world.engine().settle(None);
    world.engine().settle(None);
    ensure_eq!(
        super::settling::ends_logged(&world, &stored),
        vec![
            ("SubmissionEnded".to_string(), "landed".into()),
            ("PlaceEnded".to_string(), "landed".into()),
        ],
        "the ends in the log"
    );
    let (landed, sent) = world
        .queue
        .submissions(REPOSITORY, "train/spring")
        .into_iter()
        .find_map(|submission| match submission.state {
            SubmissionState::Landed { commit } => Some((commit, submission.head?)),
            _ => None,
        })
        .ok_or("the submission did not land")?;
    ensure_eq!(
        world.terminal.notices("ops"),
        vec![world.told_of(
            &notice(
                "spring",
                &format!("submission landed {landed}, sent at {sent}"),
                "submission/1/landed"
            ),
            "ops"
        )],
        "the notices to ops, once"
    );
    ensure!(world.held(&spring).is_none(), "the landed base place stays");
    ensure!(
        !world
            .queue
            .log
            .of("inbox")
            .iter()
            .any(|call| call.contains(&spring.to_string())),
        "an inbox was asked of the base place"
    );
    Ok(())
}

fn s112_a_failed_base_place_takes_a_fix(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    let words = "the check test failed on main: 2 of 46";
    world
        .queue
        .plan_submits(vec![flume_fakes::Plan::Fail(words.into())]);
    retry_submission(&world, &spring)?;
    world.engine().settle(None);
    let status = world.status(&spring)?;
    ensure_eq!(status.phase, Phase::Live, "the failed base place");
    let waiting = status.waiting_on.ok_or("waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.why),
        (Act::Retry, Waits::Submission),
        "the move it waits on"
    );
    ensure!(
        waiting
            .words
            .as_deref()
            .is_some_and(|said| said.contains(words)),
        "its words: {:?}",
        waiting.words
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    ensure!(
        world.store.places() == vec![spring.clone()],
        "a place was launched for the failure: {:?}",
        world.store.places()
    );
    ensure_eq!(
        world.terminal.notices("ops"),
        vec![world.told_of(
            &notice_waiting("spring", "submission failed", "submission/1/failed"),
            "ops"
        )],
        "the notices of the failure"
    );
    world.reads("ops");
    let fix = World::id("fix", "spring-test");
    launched(&world.engine.launch(&Launch {
        base: "train/spring".into(),
        ..launch("fix", "spring-test", Some(words))
    }))?;
    world.settle(&fix);
    world.commit("fix/spring-test", &["test.rs"]);
    world.agent.set_own_work(
        &World::identity("fix", "spring-test", "code", 1),
        Reading::No,
    );
    world.settle(&fix);
    ensure!(world.held(&fix).is_none(), "the fix did not land and go");
    retry_submission(&world, &spring)?;
    world.engine().settle(None);
    ensure!(
        world.held(&spring).is_none(),
        "the base place did not land and go"
    );
    ensure_eq!(
        (
            world.noticed("ops", "flume: train--spring submission failed"),
            world.noticed("ops", "flume: train--spring submission landed")
        ),
        (1, 1),
        "how often a notice told ops of the failure and of the landing"
    );
    ensure!(
        world
            .terminal
            .log
            .of("open")
            .iter()
            .all(|call| !call.contains("train--spring")),
        "an agent opened in the base place"
    );
    ensure_eq!(forecasts(&world), Vec::<String>::new(), "the forecasts");
    Ok(())
}

fn a_conflicting_submission(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.commit("main", &["README.md"]);
    let tested = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.queue.plan_submits(vec![flume_fakes::Plan::Conflict(
        vec!["README.md".into()],
        "README.md conflicts with main".into(),
    )]);
    retry_submission(&world, &spring)?;
    world.engine().settle(None);
    let status = world.status(&spring)?;
    let waiting = status.waiting_on.ok_or("waits on nobody")?;
    ensure_eq!(waiting.why, Waits::Submission, "why it waits");
    let said = waiting.words.unwrap_or_default();
    ensure!(
        said.contains("README.md") && said.contains(&tested.to_string()),
        "its words name neither the file nor {tested}: {said}"
    );
    ensure!(status.stages.is_empty(), "a stage: {:?}", status.stages);
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    ensure_eq!(forecasts(&world), Vec::<String>::new(), "the forecasts");
    ensure!(
        world.store.places() == vec![spring.clone()],
        "a place was launched for the conflict: {:?}",
        world.store.places()
    );
    Ok(())
}

fn a_drop_while_a_change_works(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    change_working(&world, "one", "train/spring")?;
    let reason = refused(&world.engine().drop_place(&spring, false))?;
    ensure!(
        reason.contains(&World::id("change", "one").to_string()),
        "the refusal names no change: {reason}"
    );
    ensure_eq!(
        world.held(&spring).map(|held| held.phase),
        Some(Phase::Live),
        "the base place"
    );
    Ok(())
}

/// base-places' "A drop while a take is queued", and one while the base
/// place's own submission is.
fn a_drop_with_a_take_queued(_: &()) -> Outcome {
    for taken in [true, false] {
        let world = World::new();
        let spring = spring(&world)?;
        if taken {
            world.queue.plan_takes(vec![flume_fakes::Plan::Hold]);
            take(&world, &spring);
        } else {
            world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
            retry_submission(&world, &spring)?;
        }
        let held = world.held(&spring).ok_or("no base place")?;
        let (entry, onto) = match taken {
            true => (held.take.id.clone(), "train/spring"),
            false => (held.submission.id.clone(), "main"),
        };
        let entry = entry.ok_or("no entry")?;
        world.queue.log.clear();
        if let Some(reason) = world.engine().drop_place(&spring, false).refusal() {
            return Err(format!("the drop was refused: {reason}"));
        }
        ensure_eq!(
            world.queue.log.of("withdraw").first().cloned(),
            Some(format!("withdraw #{entry} of {onto}")),
            "the withdrawal"
        );
        ensure!(world.held(&spring).is_none(), "the base place stands");
    }
    Ok(())
}

fn the_landed_base_place_tidied(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    retry_submission(&world, &spring)?;
    world.place.log.clear();
    world.queue.log.clear();
    world
        .queue
        .decide(REPOSITORY, "train/spring", flume_fakes::Plan::Land);
    let answer = world.engine().settle(None);
    ensure_eq!(
        world.queue.log.of("close"),
        vec!["close train/spring into main".to_string()],
        "the merge queue's closes"
    );
    // Whether the branch holds what its base lacks is read for the end.
    let mut asked = world.place.log.calls();
    asked.retain(|call| !call.starts_with("unmerged_head "));
    ensure!(asked.is_empty(), "the place seam was asked: {asked:?}");
    ensure!(
        world.held(&spring).is_none(),
        "the base place's held state stays"
    );
    world.confirm_all();
    world.engine().settle(None);
    ensure!(
        world.store.places().is_empty(),
        "documents stay once every end is confirmed: {:?}",
        world.store.places()
    );
    match answer {
        flume_core::Answer::Settled { tidy, .. } => {
            ensure_eq!(tidy.removed, vec![spring.clone()], "the places removed");
            ensure!(
                tidy.branches_kept.is_empty(),
                "a branch kept: {:?}",
                tidy.branches_kept
            );
        }
        other => return Err(format!("settle answered {other:?}")),
    }
    Ok(())
}

fn the_merge_queue_keeps_the_branch(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.answer_close(
        REPOSITORY,
        "train/spring",
        BranchClosed::Kept {
            reason: "work main lacks".into(),
        },
    );
    let tidy = match world.engine().drop_place(&spring, false) {
        flume_core::Answer::Acted {
            tidy: Some(tidy), ..
        } => tidy,
        other => return Err(format!("the drop answered {other:?}")),
    };
    ensure_eq!(tidy.removed, vec![spring.clone()], "the places removed");
    ensure_eq!(
        tidy.branches_kept
            .iter()
            .map(|kept| (kept.branch.as_str(), kept.reason.as_deref()))
            .collect::<Vec<_>>(),
        vec![("train/spring", Some("work main lacks"))],
        "the branches kept, named once"
    );
    ensure_eq!(
        world.place.log.count("remove_branch"),
        0,
        "the place seam's branch removals"
    );
    ensure!(
        world.held(&spring).is_none(),
        "the dropped base place stays"
    );
    world.engine().settle(None);
    ensure_eq!(
        world.queue.log.count("close"),
        1,
        "the merge queue's closes"
    );
    ensure!(
        world.git.branch_head(REPOSITORY, "train/spring").is_some(),
        "the kept branch is gone"
    );
    let reason = refused(&world.engine.launch(&launch("train", "spring", None)))?;
    ensure!(
        reason.contains("train/spring"),
        "the refusal names no branch: {reason}"
    );
    Ok(())
}

fn waiting_on_its_places(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    let one = change_working(&world, "one", "train/spring")?;
    let two = change_working(&world, "two", "train/spring")?;
    world.host.advance(3600);
    world.engine().settle(None);
    // The launches of the two changes read train/spring as acts; what
    // status reads is counted from here.
    world.queue.log.clear();
    world.fetcher.log.clear();
    let status = world.status(&spring)?;
    ensure_eq!(status.worktree, Some(false), "worktree");
    ensure_eq!(
        status.waits_on,
        Some(flume_core::WaitsOn::Places),
        "whom it waits on"
    );
    let mut on_branch = status.on_branch.clone().ok_or("no on_branch")?;
    on_branch.sort();
    ensure_eq!(on_branch, vec![one.clone(), two.clone()], "on_branch");
    ensure_eq!(
        status.head,
        world.git.branch_head(REPOSITORY, "train/spring"),
        "the head"
    );
    ensure!(
        world
            .queue
            .log
            .of("base_held")
            .contains(&format!("base_held {REPOSITORY} train/spring")),
        "the head was not read where the merge queue holds the branch"
    );
    ensure_eq!(
        world.fetcher.log.count("head"),
        0,
        "status's asks of the fetcher for a branch where the remote holds it"
    );
    ensure!(
        !status.stalled && status.waiting_on.is_none(),
        "it waits on its caller: {:?}, stalled {}",
        status.waiting_on,
        status.stalled
    );
    ensure!(
        !status
            .ends
            .iter()
            .any(|end| matches!(end.end.of, EndOf::Stall { .. })),
        "a stall was read"
    );
    ensure!(
        status.line.full.ends_with("2 on its branch · open"),
        "its line: {}",
        status.line.full
    );
    ensure!(
        !world
            .place
            .log
            .calls()
            .iter()
            .any(|call| call.split(' ').any(|word| word == spring.to_string())),
        "its location was read"
    );
    let change = world.status(&one)?;
    ensure_eq!(
        (change.worktree, change.on_branch),
        (None, None),
        "a change's worktree and on_branch"
    );
    let json: serde_json::Value =
        serde_json::from_str(&world.engine().status(Some(&one)).to_json())
            .map_err(|error| error.to_string())?;
    ensure!(
        json["status"]["places"][0].get("worktree").is_none()
            && json["status"]["places"][0].get("on_branch").is_none(),
        "a change's status gives worktree or on_branch"
    );
    Ok(())
}

fn waiting_on_its_caller(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    change_working(&world, "one", "train/spring")?;
    change_working(&world, "two", "train/spring")?;
    change_lands(&world, "one")?;
    change_lands(&world, "two")?;
    let read_none = world.host.now();
    world.engine().settle(None);
    world.host.advance(6 * 60);
    world.engine().settle(None);
    world.engine().settle(None);
    let status = world.status(&spring)?;
    let waiting = status.waiting_on.clone().ok_or("waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage, waiting.why, waiting.since),
        (Act::Retry, None, Waits::Unsubmitted, Some(read_none)),
        "the move it waits on its caller for"
    );
    ensure!(status.stalled, "not stalled");
    ensure_eq!(status.line.short, "stalled", "its line");
    ensure_eq!(
        world.terminal.notices("ops"),
        vec![world.told_of(
            &notice_waiting(
                "spring",
                "stalled: a retry of the submission",
                &format!("stall/{read_none}")
            ),
            "ops"
        )],
        "the notices to ops"
    );
    Ok(())
}

fn the_line_of_a_base_place_with_one_place_on_its_branch(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    change_working(&world, "one", "train/spring")?;
    let places = match world.engine().list(false) {
        flume_core::Answer::List { places, .. } => places,
        other => return Err(format!("the list answered {other:?}")),
    };
    let listed = places
        .iter()
        .find(|listed| listed.name == "train--spring")
        .ok_or("no line of train--spring")?;
    ensure!(
        listed.line.ends_with("1 on its branch · open"),
        "its line: {}",
        listed.line
    );
    ensure_eq!(
        listed.waits_on,
        Some(flume_core::WaitsOn::Places),
        "whom it waits on"
    );
    Ok(())
}

fn a_base_place_whose_kind_names_mend(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let held = world.held(&spring).ok_or("no base place")?;
    let fixes_as = held.place.fixes_as.ok_or("no kind of its fixes held")?;
    ensure_eq!(
        fixes_as.identity.spelled,
        "repo/mend@1",
        "the kind its fixes run as"
    );
    ensure_eq!(fixes_as.from.source, "repo", "where it came from");
    ensure!(
        fixes_as.from.declaration_file.is_some() && fixes_as.from.revision.is_some(),
        "its declaration's file and revision: {:?}",
        fixes_as.from
    );
    ensure_eq!(held.phase, Phase::Live, "the base place");
    Ok(())
}

fn a_fix_kind_that_resolves_to_nothing(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![train_naming("mend", None)]);
    let reason = refused(&world.engine.launch(&spring_launch()))?;
    ensure!(
        reason.contains("names mend the kind of its fixes") && reason.contains("resolves to no"),
        "the refusal names neither the kind of its fixes nor that it resolves to none: {reason}"
    );
    ensure_eq!(world.queue.log.count("open"), 0, "the merge queue's opens");
    ensure!(
        world.store.places().is_empty(),
        "documents stand: {:?}",
        world.store.places()
    );
    Ok(())
}

fn a_fix_kind_with_no_stages(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![train_naming("train", None)]);
    let reason = refused(&world.engine.launch(&spring_launch()))?;
    ensure!(
        reason.contains("names train the kind of its fixes")
            && reason.contains("a kind with no stages runs no fix"),
        "the refusal names neither the kind of its fixes nor why: {reason}"
    );
    ensure_eq!(world.queue.log.count("open"), 0, "the merge queue's opens");
    ensure!(world.store.places().is_empty(), "documents stand");
    ensure!(
        world.git.branch_head(REPOSITORY, "train/spring").is_none(),
        "the branch was made"
    );
    Ok(())
}

/// The forecasts the merge queue was asked, as its log names them.
fn forecasts(world: &World) -> Vec<String> {
    world.queue.log.of("forecast")
}

fn no_forecast_while_a_change_works(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    change_working(&world, "one", "train/spring")?;
    world.queue.log.clear();
    world.engine().settle(None);
    ensure_eq!(forecasts(&world), Vec::<String>::new(), "the forecasts");
    ensure_eq!(
        world.status(&spring)?.waits_on,
        Some(flume_core::WaitsOn::Places),
        "whom it waits on"
    );
    Ok(())
}

fn no_forecast_while_submitted(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    retry_submission(&world, &spring)?;
    world.queue.log.clear();
    world.engine().settle(None);
    ensure_eq!(forecasts(&world), Vec::<String>::new(), "the forecasts");
    Ok(())
}

fn no_forecast_for_a_kind_naming_no_fix(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    for _ in 0..3 {
        world.engine().settle(None);
    }
    ensure_eq!(forecasts(&world), Vec::<String>::new(), "the forecasts");
    ensure_eq!(
        world.status(&spring)?.waits_on,
        Some(flume_core::WaitsOn::Caller),
        "whom it waits on"
    );
    Ok(())
}

fn forecast_while_it_waits_on_its_caller(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.queue.log.clear();
    let first = world.host.now();
    for _ in 0..3 {
        world.engine().settle(None);
        world.host.advance(60);
    }
    ensure_eq!(
        forecasts(&world),
        vec!["forecast train/spring onto main".to_string(); 3],
        "the forecasts"
    );
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    let head = world
        .git
        .branch_head(REPOSITORY, "train/spring")
        .ok_or("no train/spring")?;
    ensure_eq!(
        world.held(&spring).and_then(|held| held.forecast),
        Some(ForecastHeld {
            at: first,
            forecast: Forecast::Clear { head, onto: main },
        }),
        "the forecast held"
    );
    Ok(())
}

/// A base place at each watch: a base place whose kind names a fix waits
/// on its caller with no place on its branch, and a caller keeping watch
/// settles twice. Each settle forecasts the base place's branch against
/// its base through the fake merge queue
/// (a-base-places-conflict-or-failure-launches-the-fix-its-kind-names-one-at-a-time).
fn a_base_place_at_each_watch(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    ensure!(
        world.status(&spring)?.waiting_on.is_some(),
        "the base place waits on no move of its caller's"
    );
    world.queue.log.clear();
    for _ in 0..2 {
        world.engine().settle_every(60);
        world.host.advance(60);
    }
    ensure_eq!(
        forecasts(&world),
        vec!["forecast train/spring onto main".to_string(); 2],
        "the forecasts of the watch's settles"
    );
    Ok(())
}

fn a_forecast_that_could_not_be_read(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let torn = Forecast::CouldNotRead {
        reason: "the reader's document is torn".into(),
    };
    world
        .queue
        .answer_forecast(REPOSITORY, "train/spring", torn.clone());
    world.queue.log.clear();
    for _ in 0..2 {
        match world.engine().settle(None) {
            flume_core::Answer::Settled { .. } => {}
            other => return Err(format!("the settle answered {other:?}")),
        }
    }
    ensure_eq!(forecasts(&world).len(), 2, "the forecasts asked");
    ensure_eq!(
        world.store.places(),
        vec![spring.clone()],
        "the places standing"
    );
    ensure_eq!(
        world
            .held(&spring)
            .and_then(|held| held.forecast)
            .map(|held| held.forecast),
        Some(torn),
        "the forecast held"
    );
    Ok(())
}

/// The base place `train--spring`'s fix `number`, a place of `mend`.
pub(crate) fn mend_fix(number: u32) -> PlaceId {
    World::id("mend", &format!("spring-{number}"))
}

/// The merge queue's words for a conflict of `train/spring` on
/// `README.md` with `with`, at main's revision `onto`, in the lines a
/// conflicting submission's words carry.
fn conflict_words(with: &str, onto: &Revision) -> String {
    format!(
        "would conflict: README.md with {with}\n\nThe files contested: README.md.\nThe base's revision the merge queue tested against: {onto}."
    )
}

/// The fake merge queue forecasting `train/spring` at its head in conflict
/// on `README.md` with main's revision, meeting `with` queued ahead, none
/// where it meets main itself: the head and the revision.
pub(crate) fn forecast_conflict(
    world: &World,
    with: &[Contester],
) -> Result<(Revision, Revision), String> {
    let head = world
        .git
        .branch_head(REPOSITORY, "train/spring")
        .ok_or("no train/spring")?;
    let onto = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    let named: Vec<String> = with.iter().map(Contester::named).collect();
    let met = named.first().cloned().unwrap_or_else(|| "main".into());
    world.queue.answer_forecast(
        REPOSITORY,
        "train/spring",
        Forecast::Conflict {
            head: head.clone(),
            onto: onto.clone(),
            files: vec!["README.md".into()],
            with: named,
            words: conflict_words(&met, &onto),
            entries: with.to_vec(),
        },
    );
    Ok((head, onto))
}

/// A submission of `bolt/ahead`, changing `README.md`, to main, held
/// waiting in the fake merge queue through every round until decided: the
/// entry a conflict of `train/spring` is contested with, and the entry as
/// a conflict names it.
fn bolt_ahead(world: &World) -> Result<(Submission, Contester), String> {
    entry_ahead(world, "bolt/ahead")
}

/// A submission of `branch` to main as [`bolt_ahead`] makes its own.
fn entry_ahead(world: &World, branch: &str) -> Result<(Submission, Contester), String> {
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.git.set_branch(REPOSITORY, branch, &main);
    world.commit(branch, &["README.md"]);
    let ahead = world
        .queue
        .hand_submission(REPOSITORY, branch, "main", SubmissionState::Waiting);
    world.queue.plan_entry(&ahead.id, flume_fakes::Plan::Hold);
    let entry = Contester {
        id: ahead.id.clone(),
        from: branch.into(),
    };
    Ok((ahead, entry))
}

/// `train--spring`'s next submission planned in conflict on `README.md`
/// with `entry`, queued ahead of it.
fn conflicts_with(world: &World, entry: &Contester) {
    world
        .queue
        .plan_submits(vec![flume_fakes::Plan::ConflictWith(
            vec!["README.md".into()],
            format!("conflict on main: README.md with {}", entry.named()),
            vec![entry.clone()],
        )]);
}

/// How many calls of the fake merge queue were `line` whole.
fn logged(world: &World, line: &str) -> usize {
    world
        .queue
        .log
        .calls()
        .iter()
        .filter(|call| call.as_str() == line)
        .count()
}

/// The wait `train--spring` holds on the entries its conflict named.
fn contested(world: &World, spring: &PlaceId) -> Result<Option<ContestedHeld>, String> {
    Ok(world.held(spring).ok_or("train--spring is gone")?.contested)
}

/// The fake merge queue forecasting `train/spring` clear onto main.
fn forecast_clear(world: &World) -> Result<(), String> {
    let head = world
        .git
        .branch_head(REPOSITORY, "train/spring")
        .ok_or("no train/spring")?;
    let onto = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world
        .queue
        .answer_forecast(REPOSITORY, "train/spring", Forecast::Clear { head, onto });
    Ok(())
}

/// The fix `number` of `train--spring` run through: its agent commits on
/// its branch and delivers, and it lands on `train/spring` and is tidied.
pub(crate) fn mend_lands(world: &World, number: u32) -> Result<(), String> {
    let fix = mend_fix(number);
    let name = format!("spring-{number}");
    world.settle(&fix);
    world.commit(&format!("mend/{name}"), &["README.md"]);
    world
        .agent
        .set_own_work(&World::identity("mend", &name, "code", 1), Reading::No);
    world.settle(&fix);
    ensure!(
        world.held(&fix).is_none(),
        "mend--{name} did not land and go: {:?}",
        world.held(&fix).map(|held| held.phase)
    );
    Ok(())
}

/// The brief a fix was launched with.
fn brief_of(world: &World, fix: &PlaceId) -> Result<String, String> {
    world
        .held(fix)
        .ok_or_else(|| format!("{fix} was not launched"))?
        .place
        .brief
        .ok_or_else(|| format!("{fix} has no brief"))
}

fn a_failed_submission_launches_mend(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let words = "the check test failed on main: 2 of 46";
    world
        .queue
        .plan_submits(vec![flume_fakes::Plan::Fail(words.into())]);
    retry_submission(&world, &spring)?;
    world.engine().settle(None);
    let brief = brief_of(&world, &mend_fix(1))?;
    ensure_eq!(
        brief,
        format!(
            "Make train/spring pass the checks of main that failed on its submission.\n\n{words}"
        ),
        "the fix's brief"
    );
    let failures = world
        .terminal
        .notices("ops")
        .into_iter()
        .filter(|text| text.contains("submission failed"))
        .count();
    ensure_eq!(failures, 1, "the notices of the failure to ops");
    ensure!(
        world
            .terminal
            .log
            .of("open")
            .iter()
            .all(|call| !call.contains("train--spring")),
        "an agent opened in the base place"
    );
    ensure_eq!(
        world.status(&spring)?.waits_on,
        Some(flume_core::WaitsOn::Places),
        "whom the base place waits on"
    );
    Ok(())
}

fn a_conflicting_submission_launches_mend(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.commit("main", &["README.md"]);
    let tested = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.queue.plan_submits(vec![flume_fakes::Plan::Conflict(
        vec!["README.md".into()],
        "README.md conflicts with main".into(),
    )]);
    retry_submission(&world, &spring)?;
    world.engine().settle(None);
    let brief = brief_of(&world, &mend_fix(1))?;
    let (line, words) = brief.split_once("\n\n").ok_or("a brief of one line")?;
    ensure_eq!(
        line,
        format!("Take main at {tested} into train/spring, whose submission conflicted with it on README.md: merge that revision in and commit it, resolving the files contested, before anything else."),
        "the brief's first line"
    );
    ensure!(
        words.contains("README.md") && words.contains(&tested.to_string()),
        "the merge queue's words name neither README.md nor {tested}: {words}"
    );
    ensure_eq!(
        world.queue.log.count("read_entry"),
        0,
        "entries read for a conflict naming none"
    );
    Ok(())
}

fn a_conflict_with_an_entry_queued_ahead(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let (_, entry) = bolt_ahead(&world)?;
    forecast_conflict(&world, std::slice::from_ref(&entry))?;
    world.engine().settle(None);
    ensure!(
        world.held(&mend_fix(1)).is_none(),
        "a fix was launched for a conflict with an entry ahead"
    );
    let held = world.held(&spring).ok_or("no base place")?;
    ensure!(
        matches!(
            held.forecast.map(|held| held.forecast),
            Some(Forecast::Conflict { entries, .. }) if entries == vec![entry.clone()]
        ),
        "the forecast held is no conflict with {}",
        entry.named()
    );
    ensure!(held.fixes.is_empty(), "fixes: {:?}", held.fixes);
    ensure_eq!(
        held.contested.map(|wait| wait.with),
        Some(vec![entry.clone()]),
        "the wait on the entry"
    );
    ensure_eq!(
        world.status(&spring)?.contested.map(|wait| wait.with),
        Some(vec![entry]),
        "status's wait on the entry"
    );
    world
        .queue
        .decide(REPOSITORY, "bolt/ahead", flume_fakes::Plan::Land);
    let holds = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.engine().settle(None);
    ensure!(
        world.held(&mend_fix(1)).is_some(),
        "mend--spring-1 was not launched once the entry landed"
    );
    ensure_eq!(
        fix_held(&world, &spring, 1)?.onto,
        Some(holds),
        "the revision of main mend--spring-1 takes"
    );
    Ok(())
}

fn a_submission_in_conflict_with_an_entry_ahead(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let (ahead, entry) = bolt_ahead(&world)?;
    conflicts_with(&world, &entry);
    retry_submission(&world, &spring)?;
    let forecasts_before = forecasts(&world).len();
    let read_at = world.host.now();
    let named = format!("read_entry #{} of main", ahead.id);
    for settle in 1..=2 {
        let before = logged(&world, &named);
        world.engine().settle(None);
        ensure!(
            logged(&world, &named) > before,
            "settle {settle} read no entry #{} of main",
            ahead.id
        );
        world.host.advance(60);
    }
    ensure!(
        world.held(&mend_fix(1)).is_none(),
        "a fix was launched for a conflict with an entry ahead"
    );
    ensure_eq!(
        forecasts(&world).len(),
        forecasts_before,
        "forecasts while it waits on the entry"
    );
    let submission = world
        .held(&spring)
        .ok_or("train--spring is gone")?
        .submission
        .id
        .ok_or("no submission held")?;
    ensure_eq!(
        contested(&world, &spring)?,
        Some(ContestedHeld {
            cause: FixCause::Conflicted { submission },
            queue: "main".into(),
            with: vec![entry.clone()],
            onto: world.git.branch_head(REPOSITORY, "main"),
            files: vec!["README.md".into()],
            words: format!(
                "conflict on main: README.md with {}\n\nThe files contested: README.md.\nThe base's revision the merge queue tested against: {}.\nThe entries it was contested with: {}.",
                entry.named(),
                world.git.branch_head(REPOSITORY, "main").ok_or("no main")?,
                entry.named()
            ),
            since: read_at,
        }),
        "the wait on the entry"
    );
    ensure!(ahead.state.open(), "the entry ahead read {:?}", ahead.state);
    let status = world.status(&spring)?;
    ensure_eq!(
        status.waits_on,
        Some(flume_core::WaitsOn::MergeQueue),
        "whom it waits on"
    );
    ensure_eq!(
        status
            .contested
            .map(|wait| (wait.with, wait.queue, wait.since)),
        Some((vec![entry], "main".to_string(), read_at)),
        "status's wait on the entry"
    );
    Ok(())
}

/// `train--spring`'s submission retried and found in conflict on
/// `README.md` with the waiting entry of `bolt/ahead`, read by a settle of
/// every place: the base place, the entry, and the submission's id.
pub(crate) fn conflicted_with_bolt_ahead(
    world: &World,
) -> Result<(PlaceId, Submission, String), String> {
    let spring = spring_mended(world, None)?;
    let (ahead, entry) = bolt_ahead(world)?;
    conflicts_with(world, &entry);
    retry_submission(world, &spring)?;
    world.engine().settle(None);
    let submission = world
        .held(&spring)
        .ok_or("train--spring is gone")?
        .submission
        .id
        .ok_or("no submission held")?;
    ensure!(
        contested(world, &spring)?.is_some(),
        "train--spring holds no wait on the entry"
    );
    Ok((spring, ahead, submission))
}

fn a_conflict_whose_named_entry_the_base_already_holds(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.git.set_branch(REPOSITORY, "bolt/ahead", &main);
    world.commit("bolt/ahead", &["README.md"]);
    world.queue.hand_landing(REPOSITORY, "bolt/ahead", "main");
    let landed = world.queue.submissions(REPOSITORY, "bolt/ahead")[0].clone();
    let entry = Contester {
        id: landed.id.clone(),
        from: "bolt/ahead".into(),
    };
    conflicts_with(&world, &entry);
    retry_submission(&world, &spring)?;
    let holds = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.engine().settle(None);
    ensure!(
        logged(&world, &format!("read_entry #{} of main", landed.id)) > 0,
        "the entry was not read by its id"
    );
    let brief = brief_of(&world, &mend_fix(1))?;
    let line = brief.lines().next().unwrap_or_default();
    ensure!(
        line.starts_with(&format!("Take main at {holds} into train/spring: "))
            && line.contains(&entry.named()),
        "the brief's first line names neither the entry nor main at {holds}: {line}"
    );
    ensure_eq!(
        contested(&world, &spring)?,
        None,
        "the wait after the fix was launched"
    );
    Ok(())
}

fn a_conflict_with_an_entry_that_then_lands(_: &()) -> Outcome {
    // The case of 2026-12-19: #1206 of a bolt's base conflicted with
    // #1205, queued ahead of it, which then landed.
    let world = World::new();
    let (spring, _, submission) = conflicted_with_bolt_ahead(&world)?;
    ensure!(
        world.held(&mend_fix(1)).is_none(),
        "a fix was launched while the entry waits"
    );
    world
        .queue
        .decide(REPOSITORY, "bolt/ahead", flume_fakes::Plan::Land);
    let holds = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    let heads = world.fetcher.log.count("head");
    world.engine().settle(None);
    let fix = fix_held(&world, &spring, 1)?;
    ensure_eq!(
        (fix.cause, fix.onto),
        (FixCause::Conflicted { submission }, Some(holds.clone())),
        "mend--spring-1's cause and the revision it was launched against"
    );
    let brief = brief_of(&world, &mend_fix(1))?;
    let line = brief.lines().next().unwrap_or_default();
    ensure!(
        line.starts_with(&format!("Take main at {holds} into train/spring: "))
            && line.contains("bolt/ahead"),
        "the brief's first line: {line}"
    );
    ensure_eq!(
        world.fetcher.log.count("head"),
        heads,
        "heads the fetcher was asked"
    );
    Ok(())
}

fn the_branch_holds_it_already(_: &()) -> Outcome {
    let world = World::new();
    let (spring, _, _) = conflicted_with_bolt_ahead(&world)?;
    world
        .queue
        .decide(REPOSITORY, "bolt/ahead", flume_fakes::Plan::Land);
    let holds = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    let taken = world.git.merge(REPOSITORY, "train/spring", &holds);
    world.queue.hand_submission(
        REPOSITORY,
        "main",
        "train/spring",
        SubmissionState::Landed { commit: taken },
    );
    world.engine().settle(None);
    world.engine().settle(None);
    ensure!(
        world.held(&mend_fix(1)).is_none(),
        "a fix was launched for a revision the branch holds"
    );
    ensure_eq!(contested(&world, &spring)?, None, "the wait");
    let words = waiting_words(&world, &spring)?;
    ensure!(
        words.contains("bolt/ahead") && words.contains(&holds.to_string()),
        "the words of its wait on its caller's retry: {words}"
    );
    Ok(())
}

/// The entry of `branch` landed on main: main's revision that holds it.
fn lands_on_main(world: &World, branch: &str) -> Result<Revision, String> {
    world
        .queue
        .decide(REPOSITORY, branch, flume_fakes::Plan::Land);
    Ok(world.git.branch_head(REPOSITORY, "main").ok_or("no main")?)
}

/// base-places' "The branch holds the landing and the base moved on".
fn the_branch_holds_the_landing_and_main_moved_on(_: &()) -> Outcome {
    for forecast in [false, true] {
        let world = World::new();
        let spring = if forecast {
            let spring = spring_mended(&world, None)?;
            let (_, entry) = bolt_ahead(&world)?;
            forecast_conflict(&world, &[entry])?;
            world.engine().settle(None);
            ensure!(contested(&world, &spring)?.is_some(), "no wait held");
            spring
        } else {
            conflicted_with_bolt_ahead(&world)?.0
        };
        let landing = lands_on_main(&world, "bolt/ahead")?;
        world.git.merge(REPOSITORY, "train/spring", &landing);
        let newest = world.commit("main", &["CHANGELOG.md"]);
        forecast_clear(&world)?;
        world.engine().settle(None);
        let held = world.held(&spring).ok_or("train--spring is gone")?;
        ensure!(held.fixes.is_empty(), "fixes: {:?}", held.fixes);
        ensure_eq!(held.contested, None, "the wait");
        let words = waiting_words(&world, &spring)?;
        ensure!(
            words.contains("bolt/ahead")
                && words.contains(&landing.to_string())
                && words.contains("waits on its caller's retry")
                && !words.contains(&newest.to_string()),
            "the words of its wait on its caller's retry: {words}"
        );
    }
    Ok(())
}

/// `train--spring`'s submission in conflict with the waiting entries of
/// `bolt/ahead` and `bolt/later`, read by a settle of every place, both
/// then landed on main in that order: the base place, the entries, and
/// each landing.
fn conflicted_with_two_that_landed(
    world: &World,
) -> Result<(PlaceId, [Contester; 2], [Revision; 2]), String> {
    let spring = spring_mended(world, None)?;
    let (_, ahead) = bolt_ahead(world)?;
    let (_, later) = entry_ahead(world, "bolt/later")?;
    world
        .queue
        .plan_submits(vec![flume_fakes::Plan::ConflictWith(
            vec!["README.md".into()],
            "conflict on main: README.md".into(),
            vec![ahead.clone(), later.clone()],
        )]);
    retry_submission(world, &spring)?;
    world.engine().settle(None);
    ensure_eq!(
        contested(world, &spring)?.map(|wait| wait.with),
        Some(vec![ahead.clone(), later.clone()]),
        "the wait on the entries"
    );
    let first = lands_on_main(world, "bolt/ahead")?;
    let second = lands_on_main(world, "bolt/later")?;
    Ok((spring, [ahead, later], [first, second]))
}

/// base-places' "The branch lacks one of two landings".
fn the_branch_lacks_a_named_landing(_: &()) -> Outcome {
    for holds_first in [true, false] {
        let world = World::new();
        let (spring, entries, [first, _]) = conflicted_with_two_that_landed(&world)?;
        if holds_first {
            world.git.merge(REPOSITORY, "train/spring", &first);
        }
        let newest = world.commit("main", &["CHANGELOG.md"]);
        world.engine().settle(None);
        ensure_eq!(contested(&world, &spring)?, None, "the wait");
        ensure_eq!(
            fix_held(&world, &spring, 1)?.onto,
            Some(newest.clone()),
            "the revision of main mend--spring-1 takes"
        );
        let brief = brief_of(&world, &mend_fix(1))?;
        let line = brief.lines().next().unwrap_or_default();
        ensure!(
            line.starts_with(&format!("Take main at {newest} into train/spring: "))
                && entries.iter().all(|entry| line.contains(&entry.named())),
            "the brief's first line: {line}"
        );
    }
    Ok(())
}

/// base-places' "The branch's head is read once for every landing".
fn the_branchs_head_is_read_once_for_every_landing(_: &()) -> Outcome {
    let world = World::new();
    let (spring, entries, landings) = conflicted_with_two_that_landed(&world)?;
    let stale = world
        .git
        .branch_head(REPOSITORY, "train/spring")
        .ok_or("no train/spring")?;
    let taken = world.git.merge(REPOSITORY, "train/spring", &landings[1]);
    world.commit("main", &["CHANGELOG.md"]);
    // The host's copy lags the take, which the branch's remote holds.
    world.queue.set_base(
        REPOSITORY,
        "train/spring",
        BaseRevision::At { revision: stale },
    );
    world.git.set_remote(
        REPOSITORY,
        flume_fakes::QUEUE_REMOTE,
        "train/spring",
        &taken,
    );
    world.fetcher.refuse(
        REPOSITORY,
        flume_fakes::QUEUE_REMOTE,
        "the remote is out of reach",
    );
    let before = world.held(&spring).ok_or("train--spring is gone")?;
    world.engine().settle(None);
    let after = world.held(&spring).ok_or("train--spring is gone")?;
    ensure_eq!(
        (after.contested, after.submission, after.fixes),
        (before.contested, before.submission, before.fixes),
        "what it holds after a settle that could not read the head"
    );
    world.fetcher.answer(REPOSITORY, flume_fakes::QUEUE_REMOTE);
    let heads = world.fetcher.log.count("head");
    world.engine().settle(None);
    ensure_eq!(
        world.fetcher.log.count("head"),
        heads + 1,
        "heads the fetcher was asked for two landings"
    );
    let held = world.held(&spring).ok_or("train--spring is gone")?;
    ensure!(held.fixes.is_empty(), "fixes: {:?}", held.fixes);
    ensure_eq!(held.contested, None, "the wait");
    let words = waiting_words(&world, &spring)?;
    ensure!(
        entries.iter().all(|entry| words.contains(&entry.named()))
            && landings
                .iter()
                .all(|landing| words.contains(&landing.to_string())),
        "the words of its wait on its caller's retry: {words}"
    );
    Ok(())
}

fn a_conflict_with_an_entry_that_leaves_the_queue_unlanded(_: &()) -> Outcome {
    // The case of 2026-12-19, had #1205 left the queue unlanded.
    let world = World::new();
    let (spring, ahead, _) = conflicted_with_bolt_ahead(&world)?;
    world
        .queue
        .decide(REPOSITORY, "bolt/ahead", flume_fakes::Plan::Withdraw);
    let submits = logged(&world, "submit train/spring named at 0");
    for _ in 0..10 {
        world.engine().settle(None);
    }
    ensure!(
        world.held(&mend_fix(1)).is_none(),
        "a fix was launched for an entry that left the queue"
    );
    ensure_eq!(
        logged(&world, "submit train/spring named at 0"),
        submits,
        "submits of train/spring over ten settles"
    );
    let words = waiting_words(&world, &spring)?;
    ensure!(
        words.contains(&format!("#{}", ahead.id))
            && words.contains("left the merge queue unlanded"),
        "the words of its wait on its caller's retry: {words}"
    );
    retry_submission(&world, &spring)?;
    ensure_eq!(
        logged(&world, "submit train/spring named at 0"),
        submits + 1,
        "submits of train/spring by name once the caller retried"
    );
    Ok(())
}

fn a_retry_while_it_waits_on_an_entry(_: &()) -> Outcome {
    let world = World::new();
    let (spring, _, _) = conflicted_with_bolt_ahead(&world)?;
    let submits = logged(&world, "submit train/spring named at 0");
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    retry_submission(&world, &spring)?;
    ensure_eq!(
        logged(&world, "submit train/spring named at 0"),
        submits + 1,
        "submits of train/spring by name once the caller retried"
    );
    ensure_eq!(
        contested(&world, &spring)?,
        None,
        "the wait after the retry"
    );
    ensure_eq!(
        world.status(&spring)?.contested,
        None,
        "status's contested after the retry"
    );
    Ok(())
}

fn a_forecast_in_conflict_with_an_entry_ahead(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let (ahead, entry) = bolt_ahead(&world)?;
    let (head, onto) = forecast_conflict(&world, std::slice::from_ref(&entry))?;
    world.engine().settle(None);
    let held = world.held(&spring).ok_or("train--spring is gone")?;
    ensure!(
        matches!(
            held.forecast,
            Some(ForecastHeld {
                forecast: Forecast::Conflict { .. },
                ..
            })
        ),
        "the forecast held: {:?}",
        held.forecast
    );
    ensure_eq!(
        held.contested
            .map(|wait| (wait.cause, wait.queue, wait.with)),
        Some((
            FixCause::Forecast { head, onto },
            "main".to_string(),
            vec![entry]
        )),
        "the wait on the entry"
    );
    ensure!(held.fixes.is_empty(), "fixes: {:?}", held.fixes);
    let before = forecasts(&world).len();
    let named = format!("read_entry #{} of main", ahead.id);
    let reads = logged(&world, &named);
    world.engine().settle(None);
    ensure_eq!(
        forecasts(&world).len(),
        before,
        "forecasts while it waits on the entry"
    );
    ensure!(
        logged(&world, &named) > reads,
        "the second settle read no entry #{} of main",
        ahead.id
    );
    Ok(())
}

/// base-places' "A forecast conflict launches mend": the base place runs
/// in `east` by its launch, and the host's selector for `mend` gives the
/// fix `build` and the label `operation`.
fn a_forecast_conflict_launches_mend(_: &()) -> Outcome {
    let world = World::new();
    for name in ["east", "build"] {
        world.host.set_stream(name, Some(Stream::default()));
    }
    world.host.name_stream(None, Some("mend"), Some("build"));
    world.host.name_label(None, Some("mend"), Some("operation"));
    world.terminal.add_session("ops", AgentState::Waiting);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![train_naming("mend", None), mend()]);
    launched(&world.engine.launch(&Launch {
        priority: 4,
        stream: Some("east".into()),
        ..spring_launch()
    }))?;
    let spring = World::id("train", "spring");
    world.commit("main", &["README.md"]);
    let (head, onto) = forecast_conflict(&world, &[])?;
    world.engine().settle(None);
    let fix = world
        .held(&mend_fix(1))
        .ok_or("mend--spring-1 was not launched")?;
    let place = &fix.place;
    ensure_eq!(
        (place.base.as_str(), place.branch.as_str()),
        ("train/spring", "mend/spring-1"),
        "the fix's base and branch"
    );
    let by_mend = Some(super::streams::matching(None, Some("mend")));
    ensure_eq!(
        place.stream,
        StreamHeld {
            name: "build".into(),
            from: StreamFrom::HostKind,
            selector: by_mend.clone(),
            control: None,
        },
        "the fix's stream"
    );
    ensure_eq!(
        world.status(&mend_fix(1))?.label,
        Some(LabelHeld {
            name: "operation".into(),
            from: LabelFrom::HostKind,
            selector: by_mend,
        }),
        "the fix's label in status"
    );
    ensure_eq!(fix.priority, 4, "the fix's priority");
    ensure_eq!(
        (place.recipients.clone(), place.recipients_from.clone()),
        (vec!["ops".to_string()], Some(RecipientsFrom::BasePlace)),
        "the fix's recipients"
    );
    ensure_eq!(
        place.fix_of,
        Some(FixOf {
            place: spring.clone(),
            number: 1,
            cause: FixCause::Forecast { head, onto },
        }),
        "the base place the fix holds"
    );
    let base = world.held(&spring).ok_or("no base place")?;
    ensure!(
        matches!(
            base.fixes.as_slice(),
            [BaseFix {
                number: 1,
                ended: FixEnded::Live,
                ..
            }]
        ),
        "the base place's fixes: {:?}",
        base.fixes
    );
    ensure!(
        world.engine().list(false).refusal().is_none(),
        "the list refused"
    );
    Ok(())
}

/// base-places' "A fix of an attached drive's base place": the host
/// attached to `drv-a`, named `vpp`, and `train--spring` of `drv-a`
/// launched in `east`; no selector gives `mend` or its repository a
/// stream, so its fix takes the drive's.
fn a_fix_of_an_attached_drives_base_place(_: &()) -> Outcome {
    let world = super::launching::attached_to(&["drv-a"]);
    world.host.name_drive("drv-a", "vpp");
    world.host.set_stream("east", Some(Stream::default()));
    world.terminal.add_session("ops", AgentState::Waiting);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![train_naming("mend", None), mend()]);
    launched(&world.engine.launch(&Launch {
        stream: Some("east".into()),
        drive: Some("drv-a".into()),
        ..spring_launch()
    }))?;
    let spring = world
        .held(&World::id("train", "spring"))
        .ok_or("no base place")?;
    ensure_eq!(
        (
            spring.place.drive.as_str(),
            spring.place.stream.name.as_str()
        ),
        ("drv-a", "east"),
        "the base place's drive and stream"
    );
    world.commit("main", &["README.md"]);
    forecast_conflict(&world, &[])?;
    world.engine().settle(None);
    let fix = world
        .held(&mend_fix(1))
        .ok_or("mend--spring-1 was not launched")?;
    ensure_eq!(
        (fix.place.drive.as_str(), fix.place.stream.clone()),
        (
            "drv-a",
            StreamHeld {
                name: "vpp".into(),
                from: StreamFrom::Drive,
                selector: None,
                control: None,
            }
        ),
        "the fix's drive and stream"
    );
    Ok(())
}

fn the_brief_of_a_forecast_conflicts_fix(_: &()) -> Outcome {
    let world = World::new();
    spring_mended(&world, None)?;
    world.commit("main", &["README.md"]);
    let (_, onto) = forecast_conflict(&world, &[])?;
    world.engine().settle(None);
    let brief = brief_of(&world, &mend_fix(1))?;
    ensure_eq!(
        brief,
        format!(
            "Take main at {onto} into train/spring, which the merge queue forecast to conflict with it on README.md: merge that revision in and commit it, resolving the files contested, before anything else.\n\n{}",
            conflict_words("main", &onto)
        ),
        "the fix's brief"
    );
    Ok(())
}

fn s120_a_base_place_forecast_in_conflict_launches_its_fix(_: &()) -> Outcome {
    let world = World::new();
    let watch = || world.engine().settle_every(30);
    let spring = spring_mended(&world, Some(2))?;
    for name in ["one", "two"] {
        change_working(&world, name, "train/spring")?;
        world.commit(&format!("change/{name}"), &["README.md"]);
        change_lands(&world, name)?;
    }
    forecast_clear(&world)?;
    watch();
    ensure_eq!(
        world.status(&spring)?.waits_on,
        Some(flume_core::WaitsOn::Caller),
        "whom it waits on once its changes landed"
    );
    world.commit("main", &["README.md"]);
    let (_, onto) = forecast_conflict(&world, &[])?;
    watch();
    let fix = mend_fix(1);
    let held = world
        .held(&fix)
        .ok_or("its fix was not launched at the watch")?;
    ensure!(
        held.place
            .brief
            .as_deref()
            .is_some_and(|brief| brief.ends_with(&conflict_words("main", &onto))),
        "the fix's brief carries no words of the merge queue's: {:?}",
        held.place.brief
    );
    ensure_eq!(
        held.place
            .fix_of
            .as_ref()
            .map(|of| (of.place.clone(), of.number)),
        Some((spring.clone(), 1)),
        "the base place the fix names"
    );
    ensure_eq!(
        held.place.stream,
        StreamHeld {
            name: DEFAULT_STREAM.into(),
            from: StreamFrom::Default,
            selector: None,
            control: None,
        },
        "the fix's stream, which no selector and no drive names"
    );
    world.reads("ops");
    mend_lands(&world, 1)?;
    ensure!(
        world.noticed("ops", "flume: mend--spring-1 ") > 0,
        "ops was delivered nothing of the fix"
    );
    forecast_clear(&world)?;
    watch();
    let status = world.status(&spring)?;
    ensure_eq!(
        status.waits_on,
        Some(flume_core::WaitsOn::Caller),
        "whom it waits on once its fix landed"
    );
    ensure!(
        matches!(
            world.held(&spring).ok_or("no base place")?.fixes.as_slice(),
            [BaseFix {
                number: 1,
                ended: FixEnded::Landed { .. },
                ..
            }]
        ),
        "the base place's fixes"
    );
    ensure!(
        world
            .queue
            .submissions(REPOSITORY, "train/spring")
            .is_empty(),
        "the base place was submitted by a settle"
    );
    retry_submission(&world, &spring)?;
    watch();
    ensure!(
        world.held(&spring).is_none(),
        "the base place did not land and go"
    );
    Ok(())
}

fn the_fix_lands_and_the_forecast_is_clear(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.commit("main", &["README.md"]);
    forecast_conflict(&world, &[])?;
    world.engine().settle(None);
    ensure!(
        world.held(&mend_fix(1)).is_some(),
        "mend--spring-1 was not launched"
    );
    world.queue.log.clear();
    world.engine().settle(None);
    mend_lands(&world, 1)?;
    ensure_eq!(
        forecasts(&world),
        Vec::<String>::new(),
        "the forecasts while the fix was live"
    );
    forecast_clear(&world)?;
    world.engine().settle(None);
    ensure_eq!(
        forecasts(&world),
        vec!["forecast train/spring onto main".to_string()],
        "the forecasts once it landed"
    );
    let status = world.status(&spring)?;
    ensure_eq!(
        status.waiting_on.map(|waiting| (waiting.act, waiting.why)),
        Some((Act::Retry, Waits::Unsubmitted)),
        "what the base place waits on its caller for"
    );
    retry_submission(&world, &spring)?;
    ensure_eq!(
        world.queue.log.of("submit").last().cloned(),
        Some("submit train/spring named at 0".to_string()),
        "the base place's submit"
    );
    world.engine().settle(None);
    ensure!(
        world.held(&spring).is_none(),
        "the base place did not land and go"
    );
    Ok(())
}

fn two_settles_at_once(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.commit("main", &["README.md"]);
    forecast_conflict(&world, &[])?;
    let other = world.engine();
    world.store.before_next_write(move || {
        other.settle(None);
    });
    world.engine().settle(None);
    let fixes: Vec<HeldState> = world
        .store
        .every_versioned()
        .into_iter()
        .map(|read| read.state)
        .filter(|held| held.place.fix_of.is_some())
        .collect();
    ensure_eq!(fixes.len(), 1, "the fixes launched");
    ensure_eq!(fixes[0].place.id, mend_fix(1), "the fix launched");
    ensure_eq!(
        world.held(&spring).ok_or("no base place")?.fixes.len(),
        1,
        "the fixes the base place holds"
    );
    Ok(())
}

fn a_launch_that_died_between_its_writing_and_its_making(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.commit("main", &["README.md"]);
    let (head, onto) = forecast_conflict(&world, &[])?;
    let forecast = world.queue.forecast(REPOSITORY, "train/spring", "main");
    let now = world.host.now();
    world.store.change(&spring, |held| {
        held.forecast = Some(ForecastHeld {
            at: now,
            forecast: forecast.clone(),
        });
        held.fixes.push(BaseFix {
            number: 1,
            name: "spring-1".into(),
            place: mend_fix(1),
            cause: FixCause::Forecast {
                head: head.clone(),
                onto: onto.clone(),
            },
            launched: now,
            ended: FixEnded::Live,
            onto: None,
        });
    });
    ensure!(world.held(&mend_fix(1)).is_none(), "the fix stands");
    world.engine().settle(None);
    let brief = brief_of(&world, &mend_fix(1))?;
    ensure!(
        brief.ends_with(&conflict_words("main", &onto)),
        "the fix's brief carries no words of the merge queue's: {brief}"
    );
    let held = world.held(&spring).ok_or("no base place")?;
    ensure_eq!(held.fixes.len(), 1, "the fixes the base place holds");
    ensure_eq!(held.fixes[0].ended, FixEnded::Live, "the fix's end");
    Ok(())
}

fn a_fix_dropped(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.commit("main", &["README.md"]);
    forecast_conflict(&world, &[])?;
    world.engine().settle(None);
    let one = mend_fix(1);
    ensure!(
        world.held(&one).is_some(),
        "mend--spring-1 was not launched"
    );
    if let Some(reason) = world.engine().drop_place(&one, true).refusal() {
        return Err(format!("the drop of mend--spring-1 was refused: {reason}"));
    }
    ensure!(world.held(&one).is_none(), "the dropped fix stands");
    for _ in 0..3 {
        world.engine().settle(None);
    }
    ensure!(
        world.held(&mend_fix(2)).is_none(),
        "a second fix was launched for the same forecast"
    );
    let held = world.held(&spring).ok_or("no base place")?;
    ensure!(
        matches!(
            held.fixes.as_slice(),
            [BaseFix {
                number: 1,
                ended: FixEnded::Dropped,
                ..
            }]
        ),
        "the base place's fixes: {:?}",
        held.fixes
    );
    let status = world.status(&spring)?;
    ensure_eq!(
        status.waits_on,
        Some(flume_core::WaitsOn::Caller),
        "whom the base place waits on"
    );
    let words = status
        .waiting_on
        .and_then(|waiting| waiting.words)
        .unwrap_or_default();
    ensure!(
        words.contains("mend--spring-1") && words.contains("dropped"),
        "its words name no dropped mend--spring-1: {words}"
    );
    world.commit("main", &["README.md"]);
    forecast_conflict(&world, &[])?;
    world.engine().settle(None);
    ensure!(
        world.held(&mend_fix(2)).is_some(),
        "mend--spring-2 was not launched once main moved"
    );
    Ok(())
}

/// The words a base place waits on its caller with, none where it waits
/// on its caller with none or on nobody.
pub(crate) fn waiting_words(world: &World, place: &PlaceId) -> Result<String, String> {
    let status = world.status(place)?;
    ensure_eq!(
        status.waits_on,
        Some(flume_core::WaitsOn::Caller),
        "whom the base place waits on"
    );
    Ok(status
        .waiting_on
        .and_then(|waiting| waiting.words)
        .unwrap_or_default())
}

/// A conflict of `train/spring` with main forecast once main moves with
/// a change to `README.md`, read by a settle of every place.
pub(crate) fn main_moves_against(world: &World) -> Result<Revision, String> {
    world.commit("main", &["README.md"]);
    let (_, onto) = forecast_conflict(world, &[])?;
    world.engine().settle(None);
    Ok(onto)
}

/// A conflict of `train/spring` forecast at its head with main where it
/// stands, read by a settle of every place: main's revision.
fn head_moves_against(world: &World) -> Result<Revision, String> {
    let (_, onto) = forecast_conflict(world, &[])?;
    world.engine().settle(None);
    Ok(onto)
}

/// `train--spring` with a bound of 1, its one fix launched against main
/// at its revision and dropped, a change then landed on `train/spring`,
/// and its new head forecast in conflict with main still there: the base
/// place and main's revision.
fn bound_spent_at_one_revision(world: &World) -> Result<(PlaceId, Revision), String> {
    let spring = spring_mended(world, Some(1))?;
    let onto = main_moves_against(world)?;
    let one = mend_fix(1);
    ensure!(
        world.held(&one).is_some(),
        "mend--spring-1 was not launched"
    );
    ensure_eq!(
        fix_held(world, &spring, 1)?.onto,
        Some(onto.clone()),
        "the revision mend--spring-1 was launched against"
    );
    if let Some(reason) = world.engine().drop_place(&one, true).refusal() {
        return Err(format!("the drop of mend--spring-1 was refused: {reason}"));
    }
    world.commit("train/spring", &["work.rs"]);
    ensure_eq!(
        head_moves_against(world)?,
        onto,
        "main's revision forecast again"
    );
    Ok((spring, onto))
}

fn the_bound_spent(_: &()) -> Outcome {
    let world = World::new();
    let (spring, onto) = bound_spent_at_one_revision(&world)?;
    ensure!(
        world.held(&mend_fix(2)).is_none(),
        "a fix was launched past the bound"
    );
    let words = waiting_words(&world, &spring)?;
    ensure!(
        words.contains(&conflict_words("main", &onto))
            && words.contains("Its kind's 1 fix was launched, as many as it allows"),
        "its words give neither the merge queue's words nor the bound spent: {words}"
    );
    world.reads("ops");
    world.host.advance(6 * 60);
    world.engine().settle(None);
    world.engine().settle(None);
    ensure!(world.status(&spring)?.stalled, "not stalled");
    let stalls = world.noticed("ops", "flume: train--spring stalled");
    ensure_eq!(stalls, 1, "the stalls delivered to ops");
    Ok(())
}

fn a_newer_revision_starts_a_new_count(_: &()) -> Outcome {
    let world = World::new();
    let (spring, spent) = bound_spent_at_one_revision(&world)?;
    ensure!(
        world.held(&mend_fix(2)).is_none(),
        "a fix was launched past the bound"
    );
    let moved = main_moves_against(&world)?;
    ensure!(moved != spent, "main did not move");
    ensure!(
        world.held(&mend_fix(2)).is_some(),
        "mend--spring-2 was not launched once main moved"
    );
    ensure_eq!(
        fix_held(&world, &spring, 2)?.onto,
        Some(moved),
        "the revision mend--spring-2 was launched against"
    );
    Ok(())
}

fn the_bound_left_out(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let onto = main_moves_against(&world)?;
    for number in 1..=2 {
        if number > 1 {
            head_moves_against(&world)?;
        }
        ensure!(
            world.held(&mend_fix(number)).is_some(),
            "mend--spring-{number} was not launched"
        );
        ensure_eq!(
            fix_held(&world, &spring, number)?.onto,
            Some(onto.clone()),
            format!("the revision mend--spring-{number} was launched against")
        );
        mend_lands(&world, number)?;
    }
    head_moves_against(&world)?;
    ensure!(
        world.held(&mend_fix(3)).is_none(),
        "a third fix was launched"
    );
    let words = waiting_words(&world, &spring)?;
    ensure!(
        words.contains("Its kind's 2 fixes were launched, as many as it allows"),
        "its words give no bound spent: {words}"
    );
    Ok(())
}

fn a_refused_launch(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.git.set_branch(REPOSITORY, "mend/spring-1", &main);
    main_moves_against(&world)?;
    let held = world.held(&spring).ok_or("no base place")?;
    let reason = match held.fixes.as_slice() {
        [BaseFix {
            number: 1,
            ended: FixEnded::Refused { reason },
            ..
        }] => reason.clone(),
        other => return Err(format!("the base place's fixes: {other:?}")),
    };
    ensure!(
        reason.contains("mend/spring-1"),
        "the refusal names no branch: {reason}"
    );
    let words = waiting_words(&world, &spring)?;
    ensure!(
        words.contains("The fix 1, repo/mend@1, was not launched") && words.contains(&reason),
        "its words give no refusal: {words}"
    );
    world.queue.log.clear();
    world.engine().settle(None);
    ensure_eq!(forecasts(&world).len(), 1, "the forecasts asked again");
    ensure_eq!(
        world.held(&spring).ok_or("no base place")?.fixes.len(),
        1,
        "the fixes the base place holds"
    );
    ensure!(
        world.held(&mend_fix(1)).is_none() && world.held(&mend_fix(2)).is_none(),
        "a fix was launched"
    );
    Ok(())
}

/// base-places' "The merge queue away as a fix is launched".
fn a_fix_waits_for_the_merge_queue(_: &()) -> Outcome {
    let away = "its records cannot be read now";
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.queue.refuse_branch(REPOSITORY, "train/spring", away);
    main_moves_against(&world)?;
    for _ in 0..3 {
        world.engine().settle(None);
        world.host.advance(60);
    }
    let ended = |world: &World| {
        let held = world.held(&spring).ok_or("no base place")?;
        let fixes = held.fixes.iter();
        Ok::<_, String>(fixes.map(|fix| fix.ended.clone()).collect::<Vec<_>>())
    };
    ensure_eq!(ended(&world)?, vec![FixEnded::Live], "the fixes while away");
    ensure!(world.held(&mend_fix(1)).is_none(), "a fix was launched");
    let said = world.host.logged.calls();
    let said = said
        .iter()
        .filter(|line| line.contains("the fix 1 of the base place") && line.contains(away));
    ensure_eq!(said.count(), 1, "the lines of the log that say it waits");

    // The base's head is asked of the remote first, and the fetcher is away.
    world.queue.read_branch(REPOSITORY, "train/spring");
    world.base_on_the_queues_remote("train/spring")?;
    let words = "the fetcher is away";
    world
        .fetcher
        .refuse(REPOSITORY, flume_fakes::QUEUE_REMOTE, words);
    for _ in 0..3 {
        world.engine().settle(None);
        world.host.advance(60);
    }
    ensure_eq!(ended(&world)?, vec![FixEnded::Live], "the fetcher away");
    ensure!(world.held(&mend_fix(1)).is_none(), "a fix was launched");

    world.fetcher.answer(REPOSITORY, flume_fakes::QUEUE_REMOTE);
    world.engine().settle(None);
    ensure!(
        world.held(&mend_fix(1)).is_some(),
        "the fix was not launched"
    );
    ensure_eq!(ended(&world)?, vec![FixEnded::Live], "the fixes after");
    Ok(())
}

fn a_declaration_changed_after_the_launch(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.kinds.set_kinds(
        REPOSITORY,
        vec![
            train_naming("mend", None),
            Kind {
                version: 2,
                ..mend()
            },
        ],
    );
    main_moves_against(&world)?;
    let held = world.held(&spring).ok_or("no base place")?;
    let reason = match held.fixes.as_slice() {
        [BaseFix {
            ended: FixEnded::Refused { reason },
            ..
        }] => reason.clone(),
        other => return Err(format!("the base place's fixes: {other:?}")),
    };
    ensure!(
        reason.contains("repo/mend@1"),
        "the refusal names no repo/mend@1: {reason}"
    );
    let words = waiting_words(&world, &spring)?;
    ensure!(
        words.contains(&reason),
        "its words give no refusal: {words}"
    );
    Ok(())
}

/// The caller's ask that `place` take its base in
/// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
pub(crate) fn take(world: &World, place: &PlaceId) -> flume_core::Answer {
    world.engine().take_base(place)
}

/// The take an answer to a take names, or what it answered instead.
fn take_answered(answer: &flume_core::Answer) -> Result<flume_core::TakeStatus, String> {
    match answer {
        flume_core::Answer::Acted {
            act: Act::Take,
            status: Some(status),
            ..
        } => status
            .take
            .clone()
            .ok_or_else(|| format!("the take's answer names no take: {status:?}")),
        other => Err(format!("the take answered {other:?}")),
    }
}

/// The takes the fake merge queue logged.
pub(crate) fn takes(world: &World) -> Vec<String> {
    world.queue.log.of("take")
}

fn a_take_asked_waiting_on_its_caller(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    let moved = world.commit("main", &["CHANGELOG.md"]);
    let answer = take(&world, &spring);
    ensure_eq!(
        takes(&world),
        vec!["take main into train/spring at 0".to_string()],
        "the takes logged"
    );
    let taken = take_answered(&answer)?;
    ensure_eq!(
        (taken.number, taken.revision.clone(), taken.state.clone()),
        (1, Some(moved), flume_core::TakeState::Open),
        "the take answered"
    );
    ensure!(taken.submission.is_some(), "the take names no submission");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    ensure_eq!(
        world.status(&spring)?.take.map(|take| take.state),
        Some(flume_core::TakeState::Open),
        "status's take"
    );
    Ok(())
}

fn a_take_asked_while_a_change_works(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    let one = change_working(&world, "one", "train/spring")?;
    take_answered(&take(&world, &spring))?;
    ensure_eq!(
        takes(&world),
        vec!["take main into train/spring at 0".to_string()],
        "the takes logged"
    );
    world.settle(&one);
    ensure_eq!(
        world.stage_state(&one, "verify"),
        Some(StageState::Begun),
        "the change's verify"
    );
    Ok(())
}

fn a_take_asked_of_a_change(_: &()) -> Outcome {
    let world = World::new();
    let one = change_working(&world, "one", "main")?;
    let reason = refused(&take(&world, &one))?;
    ensure!(
        reason.contains(&one.to_string()) && reason.contains("only a base place takes its base in"),
        "the refusal: {reason}"
    );
    ensure_eq!(takes(&world), Vec::<String>::new(), "the takes logged");
    Ok(())
}

fn a_take_asked_while_its_submission_is_open(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    retry_submission(&world, &spring)?;
    let reason = refused(&take(&world, &spring))?;
    ensure!(
        reason.contains("submission") && reason.contains("open"),
        "the refusal names no open submission: {reason}"
    );
    ensure_eq!(takes(&world), Vec::<String>::new(), "the takes logged");
    Ok(())
}

fn a_take_asked_while_its_fix_is_live(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    main_moves_against(&world)?;
    ensure!(
        world.held(&mend_fix(1)).is_some(),
        "mend--spring-1 was not launched"
    );
    let reason = refused(&take(&world, &spring))?;
    ensure!(
        reason.contains(&mend_fix(1).to_string()),
        "the refusal names no mend--spring-1: {reason}"
    );
    ensure_eq!(takes(&world), Vec::<String>::new(), "the takes logged");
    Ok(())
}

fn a_take_asked_twice(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.plan_takes(vec![flume_fakes::Plan::Hold]);
    let first = take_answered(&take(&world, &spring))?;
    let second = take_answered(&take(&world, &spring))?;
    ensure_eq!(
        (second.number, second.state.clone()),
        (1, flume_core::TakeState::Open),
        "the second answer"
    );
    ensure_eq!(second.submission, first.submission, "the take answered");
    ensure_eq!(takes(&world).len(), 1, "the takes logged");
    Ok(())
}

fn a_take_refused(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    let before = world.status(&spring)?;
    let words = "main is not a branch train/spring takes";
    world
        .queue
        .plan_takes(vec![flume_fakes::Plan::Refuse(words.into())]);
    let taken = take_answered(&take(&world, &spring))?;
    let refused_with = flume_core::TakeState::Refused {
        words: words.into(),
    };
    ensure_eq!(taken.state, refused_with.clone(), "the take answered");
    let status = world.status(&spring)?;
    ensure_eq!(
        status.take.map(|take| (take.number, take.state)),
        Some((1, refused_with)),
        "status's take"
    );
    ensure_eq!(world.store.places().len(), 1, "the places standing");
    ensure_eq!(status.waits_on, before.waits_on, "whom it waits on");
    ensure_eq!(
        status.waiting_on.map(|waiting| waiting.why),
        before.waiting_on.map(|waiting| waiting.why),
        "what it waits on its caller for"
    );
    Ok(())
}

/// base-places' "The merge queue made the take" and "The merge queue never
/// got the take".
fn a_take_cut_off(_: &()) -> Outcome {
    const STOPPED: &str = "take: flume host stops";
    for makes in [true, false] {
        let world = World::new();
        let spring = spring_mended(&world, None)?;
        world.queue.plan_takes(vec![flume_fakes::Plan::Hold]);
        world.queue.halted_makes_its_entry(makes);
        world.queue.hold_takes().halt(STOPPED);
        let words = halted(|| take(&world, &spring))?;
        ensure_eq!(words, STOPPED, "the words the take ended with");
        world.restart_after_a_halt();
        let places = world.store.places().len();
        world.settle(&spring);
        let held = world.held(&spring).ok_or("no base place")?.take;
        ensure_eq!(
            (held.takes, held.asking, held.cut_off),
            (1, false, false),
            "the take, counted once"
        );
        ensure_eq!(world.store.places().len(), places, "places launched");
        if makes {
            let entry = world
                .queue
                .submissions(REPOSITORY, "main")
                .pop()
                .ok_or("no entry of the take")?;
            ensure_eq!(held.id, Some(entry.id), "the take's entry");
            ensure_eq!(
                take_state(&world, &spring)?,
                Some(flume_core::TakeState::Open),
                "the take"
            );
            ensure_eq!(takes(&world).len(), 1, "takes given");
            continue;
        }
        match take_state(&world, &spring)? {
            Some(flume_core::TakeState::Refused { words }) => ensure!(
                words.contains("flume host ended before the merge queue answered the take"),
                "the refusal's words: {words}"
            ),
            other => return Err(format!("the take never got: {other:?}")),
        }
        ensure_eq!(takes(&world).len(), 0, "takes given before the second ask");
        let taken = take_answered(&take(&world, &spring))?;
        ensure_eq!(
            (taken.number, taken.state),
            (2, flume_core::TakeState::Open),
            "the caller's second ask"
        );
        ensure_eq!(takes(&world).len(), 1, "takes given");
    }
    Ok(())
}

/// How the branch of a landed base place is gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gone {
    /// From its remote, whose copy the host fetched no more since.
    FromItsRemote,
    /// From its remote, and a fetch pruned the last ref of it.
    Pruned,
    /// From the repository, whose own branch the merge queue landed.
    FromTheRepository,
}

/// merge-queue-profile's "A base place's branch gone after its landing".
fn a_cut_off_landing_whose_branch_is_gone(_: &()) -> Outcome {
    let ways = [Gone::FromItsRemote, Gone::Pruned, Gone::FromTheRepository];
    let failed: Vec<String> = ways
        .into_iter()
        .filter_map(|gone| {
            let words = a_landing_whose_branch_is_gone(gone).err()?;
            Some(format!("{gone:?}: {words}"))
        })
        .collect();
    ensure!(failed.is_empty(), "{failed:?}");
    Ok(())
}

fn a_landing_whose_branch_is_gone(gone: Gone) -> Outcome {
    const STOPPED: &str = "submit: flume host stops";
    let train = "train/spring";
    let remote = flume_fakes::QUEUE_REMOTE;
    let world = World::new();
    let id = spring(&world)?;
    world.commit(train, &["src/spring.rs"]);
    if gone != Gone::FromTheRepository {
        world.base_on_the_queues_remote(train)?;
    }
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    world.queue.halted_makes_its_entry(true);
    world.queue.hold_submits().halt(STOPPED);
    let words = halted(|| {
        world
            .engine()
            .retry(&id, flume_core::Retry::Submission, None, false)
    })?;
    ensure_eq!(words, STOPPED, "the words the submit ended with");
    world.restart_after_a_halt();
    world
        .queue
        .decide(REPOSITORY, train, flume_fakes::Plan::Land);
    world.queue.copy_lacks(REPOSITORY, train);
    world.git.head_unread(REPOSITORY, train, true);
    world
        .fetcher
        .refuse(REPOSITORY, remote, "the fetcher is away");
    for _ in 0..3 {
        world.settle(&id);
        ensure!(world.held(&id).is_some(), "it ended, its branch unread");
        world.host.advance(60);
    }

    world.git.head_unread(REPOSITORY, train, false);
    world.git.drop_remote_branch(REPOSITORY, remote, train);
    match gone {
        Gone::FromItsRemote => world.fetcher.answer(REPOSITORY, remote),
        Gone::Pruned | Gone::FromTheRepository => world.git.delete_branch(REPOSITORY, train),
    }
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the landed base place is kept");
    ensure_eq!(world.queue.log.count("submit"), 1, "the submits");
    Ok(())
}

/// The state of the take status gives `place`, none where it gives none.
fn take_state(world: &World, place: &PlaceId) -> Result<Option<flume_core::TakeState>, String> {
    Ok(world.status(place)?.take.map(|take| take.state))
}

/// How many read-takes of `train/spring` from main the fake logged.
fn reads_taken(world: &World) -> usize {
    world
        .queue
        .log
        .of("read_taken")
        .iter()
        .filter(|call| call.as_str() == "read_taken train/spring from main")
        .count()
}

/// settling's "A base place that lands after a take was cut off".
fn a_landing_after_a_take_cut_off(_: &()) -> Outcome {
    const STOPPED: &str = "take: flume host stops";
    let world = World::new();
    let spring = spring(&world)?;
    world
        .queue
        .plan_takes(vec![flume_fakes::Plan::Hold, flume_fakes::Plan::Hold]);
    take_answered(&take(&world, &spring))?;
    world
        .queue
        .decide_take(REPOSITORY, "train/spring", flume_fakes::Plan::Land);
    world.settle(&spring);
    let held = world.held(&spring).ok_or("no base place")?;
    ensure!(!held.take.open(), "the first take is open");
    let stored = held.trace.ok_or("the base place names no trace")?.trace;
    world.host.advance(60);
    world.queue.halted_makes_its_entry(false);
    world.queue.hold_takes().halt(STOPPED);
    let words = halted(|| take(&world, &spring))?;
    ensure_eq!(words, STOPPED, "the words the take ended with");
    world.restart_after_a_halt();
    world.queue.hand_landing(REPOSITORY, "train/spring", "main");
    world.host.advance(60);
    world.engine().settle(None);
    world.engine().settle(None);
    ensure!(world.held(&spring).is_none(), "the landed place is kept");
    ensure_eq!(
        take_ends(&world, &stored),
        vec!["landed", "no_record"],
        "the takes' ends in the log"
    );
    Ok(())
}

/// settling's "A base place that lands while its take is a request".
fn a_landing_with_a_take_requested(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.plan_takes(vec![flume_fakes::Plan::Request {
        then: Box::new(flume_fakes::Plan::Land),
        to_place: false,
    }]);
    take_answered(&take(&world, &spring))?;
    let taken = world.held(&spring).ok_or("no base place")?.take;
    ensure!(
        taken.id.is_none() && taken.request.is_some(),
        "the take is no request: {taken:?}"
    );
    world.queue.hand_landing(REPOSITORY, "train/spring", "main");
    world.engine().settle(None);
    world.engine().settle(None);
    let held = world
        .held(&spring)
        .ok_or("tidied with its take a request")?;
    ensure!(
        matches!(held.phase, Phase::Over { .. }) && held.take.open(),
        "the place while its take is a request: {:?}, {:?}",
        held.phase,
        held.take
    );
    Ok(())
}

/// How each take of the place `stored` ended, as its log gives it.
fn take_ends(world: &World, stored: &str) -> Vec<serde_json::Value> {
    let events = world.drive.events();
    events
        .iter()
        .filter(|event| event.place() == Some(stored) && event.name().ends_with(".BaseMergeEnded"))
        .map(|event| event.args()["outcome"].clone())
        .collect()
}

/// settling's "A base place that lands while a take is queued".
fn a_landing_with_a_take_queued(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world
        .queue
        .plan_takes(vec![flume_fakes::Plan::Hold, flume_fakes::Plan::Hold]);
    take_answered(&take(&world, &spring))?;
    let taken = world.held(&spring).ok_or("train--spring is gone")?.take;
    ensure!(taken.open(), "the take is not open: {taken:?}");
    world.queue.hand_landing(REPOSITORY, "train/spring", "main");
    world.engine().settle(None);
    let held = world.held(&spring).ok_or("tidied with its take queued")?;
    ensure!(
        matches!(held.phase, Phase::Over { .. }) && held.take.open(),
        "the place while its take is queued: {:?}, {:?}",
        held.phase,
        held.take
    );
    world.queue.decide_take(
        REPOSITORY,
        "train/spring",
        flume_fakes::Plan::Fail("the checks failed".into()),
    );
    let stored = held.trace.ok_or("the base place names no trace")?.trace;
    world.engine().settle(None);
    ensure!(world.held(&spring).is_none(), "the landed place is kept");
    ensure_eq!(
        take_ends(&world, &stored),
        vec!["failed"],
        "the take's ends in the log"
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "submits");
    Ok(())
}

fn a_take_read_under_test_then_landed(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.plan_takes(vec![flume_fakes::Plan::Hold]);
    take_answered(&take(&world, &spring))?;
    let asked = reads_taken(&world);
    world.settle(&spring);
    ensure!(reads_taken(&world) > asked, "the first settle read no take");
    ensure_eq!(
        take_state(&world, &spring)?,
        Some(flume_core::TakeState::Open),
        "the take after the first settle"
    );
    world
        .queue
        .decide_take(REPOSITORY, "train/spring", flume_fakes::Plan::Land);
    world.settle(&spring);
    let head = world
        .git
        .branch_head(REPOSITORY, "train/spring")
        .ok_or("no train/spring")?;
    ensure_eq!(
        take_state(&world, &spring)?,
        Some(flume_core::TakeState::Landed { commit: head }),
        "the take after the second settle"
    );
    let held = world.held(&spring).ok_or("train--spring is gone")?;
    world.settle(&spring);
    ensure_eq!(
        world.held(&spring).map(|after| after.take),
        Some(held.take),
        "the take after the third settle"
    );
    ensure!(
        !world
            .queue
            .log
            .of("inbox")
            .iter()
            .any(|call| call.contains(&spring.to_string())),
        "an inbox was asked of the base place"
    );
    Ok(())
}

fn a_clean_take(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.commit("main", &["CHANGELOG.md"]);
    let before = world.status(&spring)?;
    take_answered(&take(&world, &spring))?;
    world.settle(&spring);
    let head = world
        .git
        .branch_head(REPOSITORY, "train/spring")
        .ok_or("no train/spring")?;
    let status = world.status(&spring)?;
    ensure_eq!(
        status.take.map(|take| (take.number, take.state)),
        Some((1, flume_core::TakeState::Landed { commit: head })),
        "status's take"
    );
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "delivered to ops: {:?}",
        world.terminal.notices("ops")
    );
    ensure!(
        !world
            .held(&spring)
            .ok_or("train--spring is gone")?
            .ends
            .iter()
            .any(|end| matches!(end.of, EndOf::Take { .. })),
        "a landed take recorded an end"
    );
    ensure_eq!(world.store.places().len(), 1, "the places standing");
    ensure_eq!(
        status.waits_on,
        Some(flume_core::WaitsOn::Caller),
        "whom it waits on"
    );
    ensure_eq!(
        status.waiting_on.map(|waiting| waiting.why),
        before.waiting_on.map(|waiting| waiting.why),
        "what it waits on its caller for"
    );
    Ok(())
}

fn a_take_withdrawn(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    let before = world.status(&spring)?;
    world.queue.plan_takes(vec![flume_fakes::Plan::Withdraw]);
    take_answered(&take(&world, &spring))?;
    world.settle(&spring);
    let status = world.status(&spring)?;
    ensure_eq!(
        status.take.map(|take| (take.number, take.state)),
        Some((1, flume_core::TakeState::Withdrawn)),
        "status's take"
    );
    ensure_eq!(world.store.places().len(), 1, "the places standing");
    ensure_eq!(status.waits_on, before.waits_on, "whom it waits on");
    ensure_eq!(
        status.waiting_on.map(|waiting| waiting.why),
        before.waiting_on.map(|waiting| waiting.why),
        "what it waits on its caller for"
    );
    Ok(())
}

/// The fix of `train--spring` numbered `number`, as its base place holds
/// it.
fn fix_held(world: &World, place: &PlaceId, number: u32) -> Result<BaseFix, String> {
    world
        .held(place)
        .ok_or_else(|| format!("{place} is gone"))?
        .fixes
        .into_iter()
        .find(|fix| fix.number == number)
        .ok_or_else(|| format!("{place} holds no fix {number}"))
}

/// The merge queue's id of the take `place` holds.
fn take_id(world: &World, place: &PlaceId) -> Result<String, String> {
    world
        .held(place)
        .ok_or_else(|| format!("{place} is gone"))?
        .take
        .id
        .ok_or_else(|| format!("{place}'s take holds no id"))
}

fn a_conflicting_take_launches_mend(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let moved = world.commit("main", &["README.md"]);
    world.queue.plan_takes(vec![flume_fakes::Plan::Conflict(
        vec!["README.md".into()],
        "README.md conflicts with main".into(),
    )]);
    take_answered(&take(&world, &spring))?;
    let id = take_id(&world, &spring)?;
    world.settle(&spring);
    let fix = fix_held(&world, &spring, 1)?;
    ensure_eq!(
        (fix.cause, fix.ended),
        (FixCause::TakeConflicted { submission: id }, FixEnded::Live),
        "the fix held"
    );
    let mend = world
        .held(&mend_fix(1))
        .ok_or("mend--spring-1 was not launched")?;
    ensure_eq!(mend.place.base, "train/spring", "the fix's base");
    let brief = brief_of(&world, &mend_fix(1))?;
    ensure!(
        brief.starts_with(&format!(
            "Merge main at {moved} into train/spring and commit it, resolving README.md, before anything else"
        )) && brief.contains("README.md conflicts with main"),
        "the fix's brief: {brief}"
    );
    let held = world.held(&spring).ok_or("train--spring is gone")?;
    ensure!(
        held.stages.is_empty() && held.current.is_none(),
        "a stage in train--spring"
    );
    Ok(())
}

fn a_failed_take_launches_mend(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.queue.plan_takes(vec![flume_fakes::Plan::Fail(
        "the check test failed".into(),
    )]);
    take_answered(&take(&world, &spring))?;
    let id = take_id(&world, &spring)?;
    world.settle(&spring);
    ensure_eq!(
        fix_held(&world, &spring, 1)?.cause,
        FixCause::TakeFailed { submission: id },
        "the fix's cause"
    );
    ensure!(
        world.held(&mend_fix(1)).is_some(),
        "mend--spring-1 was not launched"
    );
    world.settle(&spring);
    let held = world.held(&spring).ok_or("train--spring is gone")?;
    ensure_eq!(held.fixes.len(), 1, "the fixes held");
    ensure!(
        world.held(&mend_fix(2)).is_none(),
        "mend--spring-2 was launched"
    );
    Ok(())
}

fn a_failed_take_with_no_fix_kind(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.plan_takes(vec![flume_fakes::Plan::Fail(
        "the check test failed".into(),
    )]);
    take_answered(&take(&world, &spring))?;
    world.settle(&spring);
    ensure_eq!(world.store.places().len(), 1, "the places standing");
    let words = waiting_words(&world, &spring)?;
    ensure!(
        words.contains("take 1") && words.contains("test"),
        "the words it waits with: {words}"
    );
    Ok(())
}

fn a_failed_take_delivered(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.plan_takes(vec![flume_fakes::Plan::Fail(
        "the check test failed".into(),
    )]);
    take_answered(&take(&world, &spring))?;
    for _ in 0..3 {
        world.settle(&spring);
    }
    let delivered = vec![world.told_of(
        &notice_waiting("spring", "take 1 failed: the check test failed", "take/1"),
        "ops",
    )];
    ensure_eq!(
        world.terminal.notices("ops"),
        delivered,
        "the notices to ops, once"
    );
    let held = world.held(&spring).ok_or("train--spring is gone")?;
    let ends: Vec<&EndHeld> = held
        .ends
        .iter()
        .filter(|end| matches!(end.of, EndOf::Take { .. }))
        .collect();
    ensure_eq!(ends.len(), 1, "the take's ends recorded");
    ensure_eq!(ends[0].of.end_key().to_string(), "take/1", "the end's key");
    take_answered(&take(&world, &spring))?;
    world.settle(&spring);
    world.settle(&spring);
    ensure!(
        matches!(
            take_state(&world, &spring)?,
            Some(flume_core::TakeState::Landed { .. })
        ),
        "the second take did not land"
    );
    ensure_eq!(
        world.terminal.notices("ops"),
        delivered,
        "the notices to ops once the second take landed"
    );
    Ok(())
}

/// A take of main into `train/spring` that the merge queue made itself,
/// as it takes each landing on main into the branches that follow it, in
/// `state`.
fn the_merge_queues_take(world: &World, state: SubmissionState) -> Submission {
    world
        .queue
        .hand_submission(REPOSITORY, "main", "train/spring", state)
}

/// A take in conflict on README.md against main at `at`.
fn take_in_conflict(at: &Revision) -> SubmissionState {
    SubmissionState::Conflict {
        files: vec!["README.md".into()],
        base: Some(at.clone()),
        words: "README.md conflicts with train/spring".into(),
        with: vec![],
    }
}

fn a_take_the_merge_queue_made_after_a_landing(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let landed = world.commit("main", &["README.md"]);
    let taken = the_merge_queues_take(&world, take_in_conflict(&landed));
    world.engine().settle(None);
    let held = world.held(&spring).ok_or("train--spring is gone")?;
    ensure_eq!(
        (
            held.take.takes,
            held.take.id.clone(),
            held.take.revision.clone()
        ),
        (1, Some(taken.id.clone()), Some(landed.clone())),
        "the take held"
    );
    let fix = fix_held(&world, &spring, 1)?;
    ensure_eq!(
        fix.cause,
        FixCause::TakeConflicted {
            submission: taken.id.clone()
        },
        "mend--spring-1's cause"
    );
    ensure!(
        world.held(&mend_fix(1)).is_some(),
        "mend--spring-1 was not launched"
    );
    world.engine().settle(None);
    let held = world.held(&spring).ok_or("train--spring is gone")?;
    ensure_eq!(held.fixes.len(), 1, "the fixes after the second settle");
    ensure_eq!(held.take.takes, 1, "the takes after the second settle");
    Ok(())
}

fn no_forecast_while_the_merge_queues_own_take_is_open(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.commit("main", &["CHANGELOG.md"]);
    the_merge_queues_take(&world, SubmissionState::UnderTest);
    let before = forecasts(&world).len();
    world.settle(&spring);
    ensure_eq!(
        forecasts(&world).len(),
        before,
        "forecasts while the merge queue's own take is open"
    );
    let status = world.status(&spring)?;
    ensure_eq!(
        status.take.map(|take| (take.number, take.state)),
        Some((1, flume_core::TakeState::Open)),
        "status's take"
    );
    ensure_eq!(
        status.waits_on,
        Some(flume_core::WaitsOn::MergeQueue),
        "whom it waits on"
    );
    Ok(())
}

fn a_conflicting_take_while_a_change_works(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    change_working(&world, "work", "train/spring")?;
    let landed = world.commit("main", &["README.md"]);
    let taken = the_merge_queues_take(&world, take_in_conflict(&landed));
    world.engine().settle(None);
    world.engine().settle(None);
    ensure!(
        world.held(&mend_fix(1)).is_none(),
        "a fix was launched while the change works"
    );
    let held = world.held(&spring).ok_or("train--spring is gone")?;
    ensure!(held.fixes.is_empty(), "fixes: {:?}", held.fixes);
    ensure!(held.take.fix_waits, "the take's fix does not wait");
    change_lands(&world, "work")?;
    world.engine().settle(None);
    let fix = fix_held(&world, &spring, 1)?;
    ensure_eq!(
        fix.cause,
        FixCause::TakeConflicted {
            submission: taken.id
        },
        "mend--spring-1's cause"
    );
    ensure!(
        world.held(&mend_fix(1)).is_some(),
        "mend--spring-1 was not launched once the change landed"
    );
    ensure!(
        !world
            .held(&spring)
            .ok_or("train--spring is gone")?
            .take
            .fix_waits,
        "the take's fix still waits"
    );
    Ok(())
}

fn a_retry_while_a_take_is_open(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.plan_takes(vec![flume_fakes::Plan::Hold]);
    take_answered(&take(&world, &spring))?;
    let reason = refused(&world.engine().retry(
        &spring,
        flume_core::Retry::Submission,
        None,
        false,
    ))?;
    ensure!(
        reason.contains("take 1"),
        "the refusal names no take 1: {reason}"
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "submits");
    Ok(())
}

fn no_forecast_while_a_take_is_open(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.queue.plan_takes(vec![flume_fakes::Plan::Hold]);
    take_answered(&take(&world, &spring))?;
    let before = forecasts(&world).len();
    world.settle(&spring);
    ensure_eq!(
        forecasts(&world).len(),
        before,
        "forecasts while the take is open"
    );
    world
        .queue
        .decide_take(REPOSITORY, "train/spring", flume_fakes::Plan::Land);
    world.settle(&spring);
    ensure_eq!(
        forecasts(&world)[before..].to_vec(),
        vec!["forecast train/spring onto main".to_string()],
        "the forecasts once the take landed"
    );
    Ok(())
}

fn waiting_on_its_take(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.plan_takes(vec![flume_fakes::Plan::Hold]);
    take_answered(&take(&world, &spring))?;
    world.settle(&spring);
    world.host.advance(6 * 60);
    world.engine().settle(None);
    world.engine().settle(None);
    let status = world.status(&spring)?;
    ensure_eq!(
        status.waits_on,
        Some(flume_core::WaitsOn::MergeQueue),
        "whom it waits on while its take is open"
    );
    ensure!(!status.stalled, "stalled while its take is open");
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "delivered to ops: {:?}",
        world.terminal.notices("ops")
    );
    world
        .queue
        .decide_take(REPOSITORY, "train/spring", flume_fakes::Plan::Land);
    world.settle(&spring);
    ensure_eq!(
        world.status(&spring)?.waits_on,
        Some(flume_core::WaitsOn::Caller),
        "whom it waits on once its take landed"
    );
    Ok(())
}

/// What `train--spring` holds of its take.
fn take_of(world: &World, spring: &PlaceId) -> Result<TakeHeld, String> {
    Ok(world.held(spring).ok_or("train--spring is gone")?.take)
}

/// A take of main at `at` landed on `train/spring`, as the merge queue
/// lands one: its entry, and the merge it left on the branch.
fn a_take_landed(world: &World, at: &Revision) -> (Submission, Revision) {
    let commit = world.git.merge(REPOSITORY, "train/spring", at);
    let landed = SubmissionState::Landed {
        commit: commit.clone(),
    };
    (the_merge_queues_take(world, landed), commit)
}

/// base-places' "A settle while a take is asked".
fn a_settle_while_a_take_is_asked(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.plan_takes(vec![flume_fakes::Plan::Hold]);
    let gate = world.queue.hold_takes();
    let (asked, during, theirs) = std::thread::scope(|scope| {
        let asking = scope.spawn(|| take(&world, &spring));
        while gate.waiting() == 0 && !asking.is_finished() {
            std::thread::yield_now();
        }
        let before = world.held(&spring).map(|held| held.take);
        let theirs = the_merge_queues_take(&world, SubmissionState::Withdrawn);
        world.settle(&spring);
        let after = world.held(&spring).map(|held| held.take);
        gate.open();
        (asking.join(), (before, after), theirs)
    });
    take_answered(&asked.map_err(|_| "the ask panicked")?)?;
    ensure!(
        during.0.as_ref().is_some_and(|take| take.asking),
        "the take was not being asked: {:?}",
        during.0
    );
    ensure_eq!(during.1, during.0, "the take after the settle");
    let own = world
        .queue
        .submissions(REPOSITORY, "main")
        .pop()
        .ok_or("no entry of the take")?;
    ensure!(own.id != theirs.id, "the ask made no entry of its own");
    let held = take_of(&world, &spring)?;
    ensure_eq!(
        (held.takes, held.asking, held.id),
        (1, false, Some(own.id)),
        "the take recorded"
    );
    Ok(())
}

/// The settle that acts on the withdrawn take `held`, then the one that
/// counts the landed take `newer`.
fn comes_free_in_two(
    world: &World,
    spring: &PlaceId,
    held: &str,
    newer: (Submission, Revision),
) -> Outcome {
    world.engine().settle(None);
    let first = take_of(world, spring)?;
    ensure_eq!(
        (first.takes, first.id.as_deref(), first.verdict),
        (1, Some(held), Some(Verdict::Withdrawn)),
        "the take after the first settle"
    );
    world.engine().settle(None);
    let second = take_of(world, spring)?;
    ensure_eq!(
        (second.takes, second.id),
        (2, Some(newer.0.id)),
        "the take after the second settle"
    );
    ensure_eq!(
        take_state(world, spring)?,
        Some(flume_core::TakeState::Landed { commit: newer.1 }),
        "the newer take"
    );
    world.engine().settle(None);
    ensure_eq!(take_of(world, spring)?.takes, 2, "the takes counted");
    Ok(())
}

/// base-places' "A newer take landed over a withdrawn one".
fn a_held_take_withdrawn_with_a_newer_landed(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.queue.plan_takes(vec![flume_fakes::Plan::Hold]);
    take_answered(&take(&world, &spring))?;
    let held = take_id(&world, &spring)?;
    world
        .queue
        .decide_take(REPOSITORY, "train/spring", flume_fakes::Plan::Withdraw);
    let moved = world.commit("main", &["CHANGELOG.md"]);
    let newer = a_take_landed(&world, &moved);
    comes_free_in_two(&world, &spring, &held, newer)
}

/// base-places' "A take whose entry is gone".
fn a_held_take_whose_entry_is_gone(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world
        .queue
        .plan_takes(vec![flume_fakes::Plan::Hold, flume_fakes::Plan::Hold]);
    take_answered(&take(&world, &spring))?;
    let held = take_id(&world, &spring)?;
    world.queue.forget_entry(REPOSITORY, &held);
    world.queue.unreadable("the merge queue is down");
    world.settle(&spring);
    ensure_eq!(
        take_state(&world, &spring)?,
        Some(flume_core::TakeState::Open),
        "the take while the merge queue cannot be read"
    );
    world.queue.readable();
    world.settle(&spring);
    match take_state(&world, &spring)? {
        Some(flume_core::TakeState::Refused { words }) => ensure!(
            words.contains("no longer holds the take's entry"),
            "the refusal's words: {words}"
        ),
        other => return Err(format!("the take whose entry is gone: {other:?}")),
    }
    ensure!(
        world.held(&mend_fix(1)).is_none(),
        "a fix was launched for an entry gone"
    );
    let again = take_answered(&take(&world, &spring))?;
    ensure_eq!(
        (again.number, again.state),
        (2, flume_core::TakeState::Open),
        "the caller's second ask"
    );
    Ok(())
}

/// base-places' "A fix lands while a second one waits".
fn a_waiting_fix_for_a_conflict_that_is_over(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let first = world.commit("main", &["README.md"]);
    the_merge_queues_take(&world, take_in_conflict(&first));
    world.engine().settle(None);
    ensure!(
        world.held(&mend_fix(1)).is_some(),
        "mend--spring-1 was not launched"
    );
    let second = world.commit("main", &["README.md"]);
    the_merge_queues_take(&world, take_in_conflict(&second));
    world.settle(&spring);
    ensure!(
        take_of(&world, &spring)?.fix_waits,
        "the second take's fix does not wait"
    );
    world.git.merge(REPOSITORY, "mend/spring-1", &second);
    mend_lands(&world, 1)?;
    world.engine().settle(None);
    world.engine().settle(None);
    let held = world.held(&spring).ok_or("train--spring is gone")?;
    ensure!(!held.take.fix_waits, "the second take's fix still waits");
    ensure_eq!(held.fixes.len(), 1, "the fixes held");
    ensure!(
        world.held(&mend_fix(2)).is_none(),
        "mend--spring-2 was launched for a conflict that is over"
    );
    Ok(())
}

/// base-places' "An old conflict read after a newer take landed".
fn an_old_conflict_read_after_a_newer_take_landed(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let moved = world.commit("main", &["README.md"]);
    world.queue.plan_takes(vec![flume_fakes::Plan::Hold]);
    take_answered(&take(&world, &spring))?;
    world.queue.decide_take(
        REPOSITORY,
        "train/spring",
        flume_fakes::Plan::Conflict(
            vec!["README.md".into()],
            "README.md conflicts with main".into(),
        ),
    );
    a_take_landed(&world, &moved);
    world.engine().settle(None);
    ensure!(
        matches!(
            take_of(&world, &spring)?.verdict,
            Some(Verdict::Conflict { .. })
        ),
        "the older take's conflict was not held"
    );
    world.engine().settle(None);
    let held = world.held(&spring).ok_or("train--spring is gone")?;
    ensure!(held.fixes.is_empty(), "fixes: {:?}", held.fixes);
    ensure!(
        matches!(held.take.verdict, Some(Verdict::Landed { .. })),
        "the newer take: {:?}",
        held.take
    );
    Ok(())
}

/// base-places' "The merge queue's old take read in conflict".
fn the_merge_queues_old_take_read_in_conflict(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let moved = world.commit("main", &["README.md"]);
    let older = the_merge_queues_take(&world, SubmissionState::Waiting);
    world.engine().settle(None);
    let open = take_of(&world, &spring)?;
    ensure_eq!(
        (open.id.as_ref(), open.verdict, open.revision),
        (Some(&older.id), None, None),
        "the merge queue's own take while open"
    );
    let (newer, _) = a_take_landed(&world, &moved);
    world
        .queue
        .comes_to(REPOSITORY, &older, take_in_conflict(&moved));
    world.engine().settle(None);
    let held = take_of(&world, &spring)?;
    ensure!(
        matches!(held.verdict, Some(Verdict::Conflict { .. })),
        "the older take's conflict was not held: {held:?}"
    );
    ensure_eq!(held.revision, Some(moved), "the revision it was found at");
    world.engine().settle(None);
    let held = world.held(&spring).ok_or("train--spring is gone")?;
    ensure!(held.fixes.is_empty(), "fixes: {:?}", held.fixes);
    ensure_eq!(held.take.id, Some(newer.id), "the take held last");
    Ok(())
}

/// base-places' "A conflicting take whose branch cannot be read".
fn a_conflicting_take_whose_branch_cannot_be_read(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    let unread = BaseRevision::Refused {
        reason: "the remote is out of reach".into(),
    };
    world.queue.set_base(REPOSITORY, "train/spring", unread);
    let moved = world.commit("main", &["README.md"]);
    the_merge_queues_take(&world, take_in_conflict(&moved));
    for _ in 0..2 {
        world.engine().settle(None);
        let held = world.held(&spring).ok_or("train--spring is gone")?;
        ensure!(held.fixes.is_empty(), "fixes: {:?}", held.fixes);
        ensure!(held.take.fix_waits, "the take's fix does not wait");
    }
    world
        .queue
        .set_base(REPOSITORY, "train/spring", BaseRevision::Unlanded);
    world.engine().settle(None);
    ensure_eq!(
        fix_held(&world, &spring, 1)?.onto,
        Some(moved),
        "the revision mend--spring-1 was launched against"
    );
    Ok(())
}

/// base-places' "A failed take while a change works".
fn a_failed_take_while_a_change_works(_: &()) -> Outcome {
    for lands in [false, true] {
        let world = World::new();
        let spring = spring_mended(&world, None)?;
        let change = change_working(&world, "work", "train/spring")?;
        let words = "the check test failed".to_string();
        the_merge_queues_take(&world, SubmissionState::Failed { words });
        world.engine().settle(None);
        ensure!(
            take_of(&world, &spring)?.fix_waits,
            "the take's fix does not wait"
        );
        if lands {
            change_lands(&world, "work")?;
        } else {
            let dropped = world.engine().drop_place(&change, true);
            ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
        }
        world.engine().settle(None);
        let held = world.held(&spring).ok_or("train--spring is gone")?;
        ensure!(!held.take.fix_waits, "the take's fix still waits");
        ensure_eq!(held.fixes.len(), usize::from(!lands), "the fixes held");
        if lands {
            let words = waiting_words(&world, &spring)?;
            ensure!(
                words.contains("test") && words.contains("moved since"),
                "the words it waits with: {words}"
            );
        }
    }
    Ok(())
}

/// base-places' "A contested take that is over".
fn a_contested_take_that_is_over(_: &()) -> Outcome {
    for over in [false, true] {
        let world = World::new();
        let spring = spring_mended(&world, None)?;
        let head = world
            .git
            .branch_head(REPOSITORY, "train/spring")
            .ok_or("no train/spring")?;
        world.git.set_branch(REPOSITORY, "work", &head);
        world.commit("work", &["README.md"]);
        let ahead = world.queue.hand_submission(
            REPOSITORY,
            "work",
            "train/spring",
            SubmissionState::Waiting,
        );
        let moved = world.commit("main", &["README.md"]);
        the_merge_queues_take(
            &world,
            SubmissionState::Conflict {
                files: vec!["README.md".into()],
                base: Some(moved.clone()),
                words: "README.md conflicts with work".into(),
                with: vec![Contester {
                    id: ahead.id,
                    from: "work".into(),
                }],
            },
        );
        world.engine().settle(None);
        ensure!(
            contested(&world, &spring)?.is_some(),
            "no wait on the entry"
        );
        if over {
            world.git.merge(REPOSITORY, "train/spring", &moved);
        }
        // main moves on, so the branch lacks its newest revision either way.
        world.commit("main", &["CHANGELOG.md"]);
        world
            .queue
            .decide(REPOSITORY, "work", flume_fakes::Plan::Land);
        world.engine().settle(None);
        ensure_eq!(contested(&world, &spring)?, None, "the wait");
        let held = world.held(&spring).ok_or("train--spring is gone")?;
        ensure_eq!(held.fixes.len(), usize::from(!over), "the fixes held");
    }
    Ok(())
}

fn twenty_settles_behind_main(_: &()) -> Outcome {
    let world = World::new();
    spring(&world)?;
    world.commit("main", &["CHANGELOG.md"]);
    for _ in 0..20 {
        world.engine().settle(None);
    }
    ensure_eq!(takes(&world), Vec::<String>::new(), "the takes logged");
    Ok(())
}
