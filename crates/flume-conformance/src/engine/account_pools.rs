//! Pools of accounts. A stage's pool is its stream's, else the host's
//! own. At each start of an agent with a pool, an account is chosen under
//! the room lock (flume-chooses-an-account-at-each-start-under-the-room-lock).
//! The strategy chooses over the pool's usable accounts in order. An
//! account is usable when it is not spent, it is not past its threshold
//! by its reading, it is under its own bound and it runs the stage's
//! program. Its reading is the windows its agent program last reported in
//! a session flume started, kept in its own document. With none usable,
//! the stage waits for room while the pool holds an account of its
//! program, its want naming the pool and the soonest time an account is
//! back. Where the pool holds none, the stage is refused at its launch or
//! at a later start. A live start's report is taken as its account's
//! reading by compare-and-set, keeping its spent time, and an earlier
//! report changes nothing. An intent keeps an account for each program
//! its agents run while it is usable. Its affinity for that program alone
//! moves where the strategy goes when that account is spent or full, and
//! never back. An intent's document that an earlier release wrote is read
//! as its account's program's, and the document goes an hour after the
//! intent's last place. An agent stopped at its account's usage limit
//! pauses the account for every flume process until the reset its record
//! names, or for an hour. Once quiet, the agent is ended and its stage
//! started again with flume's words, carrying its conversation where the
//! account chosen reaches it and afresh otherwise, counted toward no
//! bound
//! (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).

use super::carried_conversations::{lost_with_host, retry_talk, talk, talking};
use super::settling::deliver_fix;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{
    AccountStatus, Act, Answer, Cache, HostStatus, Past, ReadingStatus, Retry, RoomWanted,
    SpentWindow, Waits,
};
use flume_fakes::FakeAgent;
use flume_seams::*;
use std::collections::BTreeMap;
use std::sync::Arc;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "account pools: a place in a stream with a pool takes its accounts, and a place in a stream with none the host's pool's",
            cites: &["144", "145"],
            run: the_streams_pool_before_the_hosts,
        },
        Scenario {
            name: "account pools: with no pool named anywhere every agent starts under no account, in the login environment alone, no variable named in its settings",
            cites: &["144", "29", "32"],
            run: no_pool_anywhere,
        },
        Scenario {
            name: "account pools: No pool, and a drive variable: with no pool named anywhere and every agent given TOOL_DRIVE, a fix of drv-a starts under no account, its environment the login environment with TOOL_DRIVE drv-a and no account's variable",
            cites: &["144", "29", "32"],
            run: no_pool_and_a_drive_variable,
        },
        Scenario {
            name: "account pools: fill-first takes the first usable account in order, least-busy the one running fewest, equals in order",
            cites: &["S54", "145"],
            run: s54_fill_first_and_least_busy,
        },
        Scenario {
            name: "account pools: two settles at once with two stages waiting on an account's last room start exactly one on it",
            cites: &["145", "70", "75"],
            run: two_starts_and_one_accounts_last_room,
        },
        Scenario {
            name: "account pools: a stage whose program its pool's first account does not run starts on the account of its program after it",
            cites: &["144", "145"],
            run: an_account_for_another_program,
        },
        Scenario {
            name: "account pools: a launch whose review runs a program no account of its stream's pool runs is refused naming review, the pool and the program, and nothing is made",
            cites: &["S81", "4", "145"],
            run: a_launch_on_a_pool_of_another_programs_accounts,
        },
        Scenario {
            name: "account pools: once the host's configuration drops a pool's only account of review's program while code works, review is refused once code delivers, no agent opened and the place waiting on its caller's retry, and a retry once the pool holds it again starts review on it",
            cites: &["S81", "32", "145", "27"],
            run: s81_a_pool_with_no_account_of_the_stages_program,
        },
        Scenario {
            name: "account pools: a stage waiting for room on its program's only account, spent, on a host at its bound, is refused at the next settle once the host's configuration drops that account, and no agent is opened",
            cites: &["32", "145", "70"],
            run: a_stage_waiting_when_its_account_is_dropped,
        },
        Scenario {
            name: "account pools: a stage whose pool's accounts are all spent waits for room, status giving the pool's soonest reset",
            cites: &["145", "56", "70"],
            run: nothing_usable,
        },
        Scenario {
            name: "account pools: a stage waiting for room on a pool whose one account is spent, no place on the host pending, is started on that account by the watch's settle once the account's time has passed",
            cites: &["70", "146", "225"],
            run: room_the_host_now_has,
        },
        Scenario {
            name: "account pools: three places of one intent on a least-busy pool start on the first one's account, and once it is spent the next start goes to another, the affinity moving",
            cites: &["S56", "147", "145"],
            run: s56_three_units_of_one_intent,
        },
        Scenario {
            name: "account pools: three places of one intent each running code on one program and review on another keep an account for each, the later starts from the affinity with no move, and once the first program's account is spent its next start moves the intent for that program alone",
            cites: &["S80", "147", "145"],
            run: s80_two_programs_of_one_intent,
        },
        Scenario {
            name: "account pools: a start on another program while the intent's account for its first program is at its bound records no move and leaves that account as it was",
            cites: &["147", "145"],
            run: a_start_on_another_program,
        },
        Scenario {
            name: "account pools: an intent's document written before, holding one account and a move with no program, reads as that account's program's affinity, and its next change writes an account for each program and the move naming its program",
            cites: &["147", "153"],
            run: a_document_written_before,
        },
        Scenario {
            name: "account pools: an intent's document written before whose account its pool no longer declares reads with its stream alone, and the intent's next start takes the strategy's choice",
            cites: &["147", "153"],
            run: a_document_written_before_whose_account_is_gone,
        },
        Scenario {
            name: "account pools: an affinity that moved stays on its new account once the old one's reset passes, and a start the strategy sends back to the old one leaves the affinity where it is",
            cites: &["147", "145"],
            run: never_back,
        },
        Scenario {
            name: "account pools: an intent's affinity is gone an hour after its last place is tidied, and a place of the intent launched after is placed by the strategy, its stream chosen without the intent",
            cites: &["147", "143"],
            run: dropped_an_hour_after_the_last_place,
        },
        Scenario {
            name: "account pools: two places on one repository and base naming no intent share that intent and its affinity",
            cites: &["147", "145"],
            run: no_intent_named,
        },
        Scenario {
            name: "account pools: an agent's usage limit resetting at 15:00 pauses its account for another flume process's start until then, and a start after may take it again",
            cites: &["146", "151", "153", "S55"],
            run: a_reset_at_fifteen,
        },
        Scenario {
            name: "account pools: a usage limit naming no reset its profile reads pauses its account for an hour from the reading, status giving the words while it stands and none for a reset read, and a later time already recorded is kept",
            cites: &["146", "151", "153", "56"],
            run: no_reset_named,
        },
        Scenario {
            name: "account pools: once quiet, an agent stopped at its usage limit is ended and its stage starts afresh on the pool's next usable account with flume's words where that account does not reach its conversation, the move in status with the conversation that stayed and why, and the kind's bound unchanged",
            cites: &["S55", "146", "179", "31", "43", "112"],
            run: the_stage_moves,
        },
        Scenario {
            name: "account pools: once quiet, an agent stopped at its usage limit is ended and its stage starts on the pool's next usable account resuming its conversation, the move in status with its conversation and the kind's bound unchanged",
            cites: &["S78", "146", "179", "31", "112"],
            run: the_stage_moves_with_its_conversation,
        },
        Scenario {
            name: "account pools: another agent working on an account read spent works on, and moves only once its own turn fails at the limit",
            cites: &["146", "31"],
            run: another_agent_on_the_spent_account,
        },
        Scenario {
            name: "account pools: an agent under no account stopped at a usage limit is read as before, stuck and so ended short with its last words, and no account is recorded spent",
            cites: &["43", "146", "151"],
            run: a_stage_under_no_account,
        },
        Scenario {
            name: "account pools: fill-first and least-busy pools whose accounts give readings under their threshold choose as with none",
            cites: &["145", "184", "S54"],
            run: readings_under_the_threshold,
        },
        Scenario {
            name: "account pools: a window past its reset reads as nothing used, an account it would hold past its threshold takes the start, and status gives the window reset at its time with no reading since, `used` 0 and `reset` true in its JSON form, beside a window not reset as the reading gives it",
            cites: &["184", "185"],
            run: a_window_past_its_reset,
        },
        Scenario {
            name: "account pools: an account whose document holds no reading, its program's profile reporting windows, has none, status giving that no session flume started has reported its windows, and a start on its pool is not refused",
            cites: &["184", "211"],
            run: an_account_no_session_reported_for,
        },
        Scenario {
            name: "account pools: an account of a program whose profile reports no windows has no reading, status saying its program's profile gives none, and a start of that program on its pool is taken",
            cites: &["184", "211"],
            run: a_program_whose_profile_gives_no_windows,
        },
        Scenario {
            name: "account pools: each account's reading is as its document holds it at each choice and when status is asked, and neither asks the agent seam for windows",
            cites: &["184", "153"],
            run: nothing_asked_of_the_program,
        },
        Scenario {
            name: "account pools: an account flume runs no agent on keeps its reading three hours old, stale and three hours old in status, and its 7-day window 95% used under a threshold of 90, resetting Monday, holds it until Monday, a stage waiting with Monday its pool's soonest time",
            cites: &["184", "185"],
            run: an_account_flume_runs_no_agent_on,
        },
        Scenario {
            name: "account pools: a code agent's report of its windows, taken with its start's secret, is work-1's reading in its document, taken at 14:02 from the code agent's identity and its session, and status gives it fresh",
            cites: &["211", "184", "153"],
            run: a_report_taken,
        },
        Scenario {
            name: "account pools: a report taken at 14:02 changes nothing of a document holding a reading taken at 14:05, whose version stands",
            cites: &["211", "184"],
            run: an_earlier_report,
        },
        Scenario {
            name: "account pools: a report of a start under no account writes no account's document, and a reading asked with a secret not its start's is refused naming the start",
            cites: &["211", "184", "153"],
            run: no_account_or_another_secret,
        },
        Scenario {
            name: "account pools: work-1 spent until 13:30, then its reading of 10% taken, then a later limit naming 13:50, holds both in its document, and takes no start before 13:50",
            cites: &["146", "185", "153"],
            run: a_spent_time_and_a_reading,
        },
        Scenario {
            name: "account pools: a fill-first pool's account whose reading gives its 5-hour window 92% used takes no start until 17:00, its two agents working on, the intent's affinity moving off it for the next stage, and after 17:00 a place of another intent starts on it while the intent stays where it moved",
            cites: &["S87", "31", "145", "147", "185"],
            run: s87_past_ninety_percent,
        },
        Scenario {
            name: "account pools: a reading whose 7-day window is 95% used under a threshold of 90, resetting Monday, holds its account until Monday however old the reading, the stage waiting with Monday as its pool's soonest time and starting on it once Monday passes",
            cites: &["185", "145"],
            run: an_old_reading_holds,
        },
        Scenario {
            name: "account pools: a window 95% used with no reset holds its account while the reading is fresh, and no longer once it is fifteen minutes old with none newer",
            cites: &["185", "184"],
            run: a_window_with_no_reset,
        },
        Scenario {
            name: "account pools: a least-busy pool passes over an account past its threshold that runs no agent for one running two",
            cites: &["145", "185"],
            run: under_least_busy,
        },
        Scenario {
            name: "account pools: a pool's threshold of 100 holds an account at 100% and not at 99%, and one of 50 at 50% and not below",
            cites: &["185"],
            run: a_threshold_the_pool_states,
        },
        Scenario {
            name: "account pools: a pool stating no threshold holds an account at 100% and not at 99%, and status gives its threshold as 100",
            cites: &["185"],
            run: a_pool_stating_no_threshold,
        },
        Scenario {
            name: "account pools: an account at 91% in seven_day under a threshold of 90, its reset days away, takes no start an hour on or a day on, its pool's soonest time the reset, and takes the waiting stage once the reset passes",
            cites: &["185", "145"],
            run: a_seat_past_its_threshold_takes_no_start_before_its_reset,
        },
        Scenario {
            name: "account pools: a spent account whose record names a reset days away takes no start an hour on or a day on, its pool's soonest time the reset, and takes its one start once the reset passes",
            cites: &["146", "145"],
            run: a_spent_seat_takes_no_start_before_its_reset,
        },
        Scenario {
            name: "account pools: an account spent with no reset read keeps its hourly one start: a stage waits the hour, starts on it then, and that agent's record of the limit with no reset spends it for the next hour",
            cites: &["146", "145"],
            run: a_spent_seat_with_no_reset_keeps_its_hourly_one_start,
        },
        Scenario {
            name: "account pools: A full week the host reads: the host's reading of work-1's 7-day window at 100%, its reset days away, holds work-1 from an intent's affinity and from the strategy, though a session's later report gives only five_hour, and a newer report of that window under the threshold frees it",
            cites: &["185", "184", "147", "145"],
            run: a_full_week_the_host_reads,
        },
        Scenario {
            name: "account pools: No reset in the words, and the host's reading: an agent's record of a usage limit naming no reset spends work-1 until the reset of the 7-day window its host's reading gives at 100%, naming 7-day and marking no hour, status giving that window with the words, and the stage takes work-1 only once that reset passes",
            cites: &["146", "184", "145"],
            run: no_reset_in_the_words_and_the_hosts_reading,
        },
        Scenario {
            name: "account pools: A weekly limit at the first turn, and no state read: a code agent whose record names its weekly limit and whose terminal reads no state is ended at the next settle and code starts on work-2 with flume's words, no caller's act asked",
            cites: &["146", "S55", "145"],
            run: a_weekly_limit_at_the_first_turn_and_no_state_read,
        },
        Scenario {
            name: "account pools: Every account full: a code agent stopped at its weekly limit, its terminal reading no state, with work-1 full until Monday and work-2 spent until 15:00, is ended and code waits for room on the host naming 15:00, then starts on work-2 once 15:00 passes",
            cites: &["146", "145", "185"],
            run: every_account_full,
        },
        Scenario {
            name: "account pools: Working, though its record names a limit: a code agent whose record names a usage limit and whose terminal reads it working spends its account and is neither ended nor moved",
            cites: &["146", "31"],
            run: working_though_its_record_names_a_limit,
        },
        Scenario {
            name: "account pools: status gives each reading's age, and for an account past its threshold or spent the window and until when, the reset, in the JSON form, an hour on as at first",
            cites: &["184", "185", "146"],
            run: status_gives_a_holds_age_and_its_end,
        },
        Scenario {
            name: "account pools: the host's reading in the file an account's usage names, read later than its session's, is its reading at each choice and in status, from the host, and an earlier one leaves the session's; nothing of it is written into the account's document",
            cites: &["184", "185"],
            run: the_hosts_reading_newer_than_a_sessions,
        },
        Scenario {
            name: "account pools: a spent account the host reads at 100% until its reset takes no start, and a host's reading after the mark giving that window 0% ends the pause and the waiting stage starts on it; that agent's record of the limit marks it again, and no reading ends that pause before its reset",
            cites: &["146", "184", "185"],
            run: a_hand_reset_the_host_reads_ends_a_spent_pause,
        },
        Scenario {
            name: "account pools: a host's reading that gives no window of a spent mark's reset leaves the pause, and one taken no later than the mark leaves it",
            cites: &["146", "184"],
            run: a_host_reading_of_another_window_leaves_the_pause,
        },
        Scenario {
            name: "account pools: an account's usage naming a missing file, or a variable the login environment lacks, gives no host's reading, status saying why and naming no path, and a start on its pool is taken",
            cites: &["184"],
            run: a_hosts_reading_not_read,
        },
        Scenario {
            name: "account pools: a most-left pool whose one account is past its threshold until Monday by a reading of 13:00 and whose other is spent until 13:45 though its reading gives 50% holds the stage waiting for room, not on its caller, 13:45 its pool's soonest time, a reading of 10% at 13:30 leaving the pause, and the first settle after 13:45 starts it on the spent one",
            cites: &["S88", "70", "130", "145", "146", "185"],
            run: s88_every_account_past_its_threshold_or_spent,
        },
        Scenario {
            name: "account pools: a spent account whose reading written before its reset gives a window of another reset 10% used takes no start until its reset",
            cites: &["146", "185"],
            run: a_reading_under_the_threshold_while_spent,
        },
        Scenario {
            name: "account pools: a reading at 100% with no agent's record of the limit writes no spent time, and its account takes no start by its threshold",
            cites: &["146", "153", "185"],
            run: a_reading_at_its_limit,
        },
        Scenario {
            name: "account pools: a stage started again once its account is past its threshold moves to another, its move and its intent's saying the window and when it resets",
            cites: &["185", "145", "147", "56"],
            run: a_stage_moved_off_a_threshold,
        },
        Scenario {
            name: "account pools: Past the stream's threshold, and under it: on a fill-first pool at 90, work-1's five_hour window 65% used takes a stage of willdan, stating none, and not one of vpp, stating 60, which starts on work-2; at 59% vpp's starts on work-1",
            cites: &["143", "145", "185"],
            run: past_the_streams_threshold,
        },
        Scenario {
            name: "account pools: Its agents run on and its intent moves: two agents of vpp on work-1 work on once its reading passes vpp's 60, an intent of vpp whose affinity is work-1 starts its next stage on work-2, its move saying work-1 is past its threshold in five_hour until 17:00, and after 17:00 a place of another intent of vpp starts on work-1",
            cites: &["143", "145", "147", "185"],
            run: its_agents_run_on_and_its_intent_moves,
        },
        Scenario {
            name: "streams: A threshold with no pool: a stream stating a threshold of 60, with no pool named anywhere, starts its agent under no account",
            cites: &["143", "144"],
            run: a_threshold_with_no_pool,
        },
        Scenario {
            name: "account pools: Every account past the stream's threshold: vpp at 20 stating 60 and willdan at 10 stating none on a fill-first pool at 90, work-1 65% used until 17:00 and work-2 70% until 16:00; vpp's stage waits for room on the host, 16:00 its pool's soonest time, willdan's starts on work-1 though vpp's stands before it, and the first settle after 16:00 starts vpp's on work-2",
            cites: &["143", "70", "145", "185"],
            run: every_account_past_the_streams_threshold,
        },
        Scenario {
            name: "streams: A stream's threshold in status: vpp stating 60 and willdan stating none on a pool at 90, work-1 65% used until 17:00 and work-2 40%; status's JSON form gives vpp its threshold 60 and work-1 past it in five_hour until 17:00, willdan neither, and the pool's work-1 nothing past its threshold",
            cites: &["143", "185"],
            run: a_streams_threshold_in_status,
        },
        Scenario {
            name: "account pools: The pool's threshold still holds: vpp stating 95 on a pool at 90, work-1 92% used, starts its stage on work-2, and status gives vpp its threshold 95 and no account past it",
            cites: &["143", "145", "185"],
            run: the_pools_threshold_still_holds,
        },
        Scenario {
            name: "account pools: a most-left pool's account reading 40% and 80% used two minutes ago has 20 left, taking a start before one with 19 left and after one with 21",
            cites: &["184", "145"],
            run: a_fresh_reading,
        },
        Scenario {
            name: "account pools: a most-left pool ranks an account whose reading is twenty minutes old with the accounts that have no reading, after every account with a fresh one",
            cites: &["184", "145"],
            run: a_stale_reading,
        },
        Scenario {
            name: "account pools: four places of four intents on a most-left pool start on the account with most left, twice while its reading stands, then on the one fresh reading once that one's is twenty minutes old, then on the account with no reading running fewest once the fresh one is spent",
            cites: &["S86", "145", "147", "184"],
            run: s86_four_places_of_four_intents,
        },
        Scenario {
            name: "account pools: a most-left pool whose accounts give no reading chooses as least-busy does",
            cites: &["145", "S54"],
            run: most_left_with_no_reading_anywhere,
        },
        Scenario {
            name: "account pools: an intent's next start on a most-left pool stays on its affinity's account while it is usable, though another's reading leaves more",
            cites: &["147", "145"],
            run: most_left_after_the_affinity,
        },
        Scenario {
            name: "account pools: a lost talk whose start ran under work-2 starts under work-2 from its conversation at its retry, though the intent's affinity keeps work-1, which stays, no move recorded",
            cites: &["S113", "145", "147"],
            run: the_lost_starts_account_while_the_intent_keeps_another,
        },
        Scenario {
            name: "account pools: a lost talk whose start's account work-1 is spent at its retry starts under work-2 by the strategy, its move from work-1 to work-2 saying spent and that its conversation went with it",
            cites: &["S114", "145", "146"],
            run: the_lost_starts_account_spent,
        },
        Scenario {
            name: "account pools: a lost talk whose start's account the pool no longer declares starts on the account the strategy chooses, of which the carry is asked",
            cites: &["145", "179"],
            run: the_lost_starts_account_gone_from_the_pool,
        },
        Scenario {
            name: "account pools: a lost talk retried while every account of its pool is spent waits for room, and the start that takes work-1 once its reset passes carries the conversation from work-1",
            cites: &["145", "179"],
            run: every_account_spent_at_a_lost_talks_retry,
        },
        Scenario {
            name: "account pools: a kind's review naming no program and giving edits starts on its fill-first pool's agent-1 passed agent's value and, agent-1 full, on other-1 passed other's, and once the host gives review a table naming agent alone a third review waits for agent-1 and starts on it passed its own value",
            cites: &["S71", "32", "144", "169", "173"],
            run: s71_a_mode_on_a_pool_of_two_programs,
        },
        Scenario {
            name: "account pools: a stage naming no program and giving a model starts on its pool's account of the program that takes it, the first account's program taking none",
            cites: &["172", "173"],
            run: a_model_only_one_program_takes,
        },
        Scenario {
            name: "account pools: a stage naming no program starts past its pool's first account, whose program no profile binds, on the account after it",
            cites: &["105", "173"],
            run: a_program_no_profile_binds,
        },
        Scenario {
            name: "account pools: a stage naming no program and giving an effort and own settings for agent alone starts on agent-1, passed both, past other-1, whose program takes no effort",
            cites: &["173", "196", "197"],
            run: effort_and_own_settings_only_one_program_takes,
        },
        Scenario {
            name: "account pools: a stage naming no program with no pool named anywhere runs flume's default program, from default, under no account",
            cites: &["32", "144", "173"],
            run: a_stage_naming_no_program_on_no_pool,
        },
        Scenario {
            name: "account pools: a review naming no program after a code naming other starts on other-1 from the intent's affinity for its last program, though fill-first's first account is agent-1, and no move is recorded",
            cites: &["147", "173"],
            run: a_stage_that_names_no_program_keeps_to_the_last_program,
        },
        Scenario {
            name: "account pools: a review naming no program whose mode names agent alone, after a code naming other, starts on agent-1 from the strategy, no move recorded, the affinity keeping other-1 for other and agent-1 for agent, its last program agent",
            cites: &["147", "173"],
            run: the_last_program_cannot_run_the_stage,
        },
        Scenario {
            name: "account pools: a review naming no program whose intent's last program's account other-1 is spent starts on agent-1 from the strategy, the affinity keeping other-1 for other with no move and writing agent-1 for agent, its last program agent",
            cites: &["147", "173"],
            run: the_last_programs_account_is_spent,
        },
        Scenario {
            name: "account pools: once quiet, a review naming no program whose agent on other-1 stopped at its usage limit is ended and starts afresh on agent-1, its program agent from account, status giving its move from other-1 to agent-1 as spent and its conversation as stayed, since agent-1 runs another program, no carry asked of a profile",
            cites: &["146", "179", "173"],
            run: a_spent_agents_stage_moves_to_another_program,
        },
        Scenario {
            name: "account pools: a lost talk naming no program whose start ran on other-1 starts on other-1 from its conversation at its retry, its program other from account, though fill-first's first account is now agent-1, no move recorded and the affinity as it was",
            cites: &["145", "179", "173"],
            run: a_lost_conversations_retry,
        },
        Scenario {
            name: "account pools: a stage naming no program whose mode names agent alone waits for room while agent-1, its pool's only account of agent, is spent, nothing starting on usable other-1, status giving the pool with agent-1's reset as the soonest an account is back",
            cites: &["145", "173"],
            run: the_only_account_that_can_run_it_is_spent,
        },
        Scenario {
            name: "account pools: once the host drops agent-1 while code works, a review naming no program whose mode names agent alone is refused naming the pool and other with why, no agent opened, and a retry once the pool holds agent-1 again starts review on it",
            cites: &["32", "145", "173"],
            run: the_account_that_could_run_it_dropped,
        },
        Scenario {
            name: "account pools: a launch whose code names no program and whose mode names agent alone, on a stream whose pool holds only other-1, is refused naming code, the pool and other with why, nothing made and its terminal asked nothing",
            cites: &["4", "145", "173"],
            run: a_launch_no_account_can_run,
        },
        Scenario {
            name: "account pools: flume prompt of a review naming no program, its intent's last program other with other-1 usable, holds other's way to stop short, writing no held state, affinity or account document",
            cites: &["29", "119", "173"],
            run: the_preview_of_a_stage_on_the_last_program,
        },
        Scenario {
            name: "launching: flume's default and a pool: a fix's code naming no program runs flume's default from default on a stream with no pool, and other from account under other-1 on a stream whose pool holds other-1 alone",
            cites: &["32", "144", "173"],
            run: flumes_default_and_a_pool,
        },
    ]
}

/// An account running the fake's program `agent`, bounded at `agents`.
pub fn account(name: &str, agents: Option<u32>) -> Account {
    Account {
        name: name.into(),
        program: "agent".into(),
        env: BTreeMap::new(),
        agents,
        usage: None,
    }
}

/// The host declares `name` with `accounts` under `strategy`.
pub fn pool(world: &World, name: &str, strategy: Strategy, accounts: Vec<Account>) {
    world.host.set_pool(
        name,
        Some(Pool {
            strategy,
            threshold: None,
            accounts,
        }),
    );
}

/// The host declares the stream `name` taking its accounts from `pool`.
pub fn stream_on(world: &World, name: &str, pool: Option<&str>, priority: i64) {
    world.host.set_stream(
        name,
        Some(Stream {
            agents: None,
            priority,
            pool: pool.map(str::to_string),
            ..Stream::default()
        }),
    );
}

/// The account `account` of `pool` recorded spent until `until`.
pub fn spent(world: &World, pool: &str, account: &str, until: Seconds) {
    let key = HostKey::Account {
        pool: pool.into(),
        account: account.into(),
    };
    let reading = match world.store.host_document(&key) {
        Some(HostDocument::Account(document)) => document.reading,
        _ => None,
    };
    world.store.put_host(
        &key,
        HostDocument::Account(AccountDocument {
            spent: Some(AccountSpent {
                until,
                words: Some("You've hit your session limit".into()),
                recorded_at: world.host.now(),
                unread: false,
                again: false,
                window: None,
            }),
            reading,
        }),
    );
}

/// A fix named `name` launched in `stream` serving an intent of its own
/// name, settled once.
pub fn fix_in(world: &World, stream: Option<&str>, name: &str) -> Result<PlaceId, String> {
    fix_of(world, stream, name, Some(name))
}

/// A fix named `name` launched in `stream` serving `intent`, or its
/// repository and base's where none is named, settled once.
pub fn fix_of(
    world: &World,
    stream: Option<&str>,
    name: &str,
    intent: Option<&str>,
) -> Result<PlaceId, String> {
    launched(&world.engine.launch(&Launch {
        stream: stream.map(str::to_string),
        intent: intent.map(str::to_string),
        ..launch("fix", name, Some("x"))
    }))?;
    let id = World::id("fix", name);
    world.settle(&id);
    Ok(id)
}

/// The account the stage `stage` of the place `id` last started under,
/// as its pool and name.
pub fn account_of(world: &World, id: &PlaceId, stage: &str) -> Option<(String, String)> {
    world
        .held(id)?
        .stages
        .into_iter()
        .find(|held| held.name == stage)?
        .start?
        .account
        .map(|account| (account.pool, account.name))
}

pub fn on(pool: &str, account: &str) -> Option<(String, String)> {
    Some((pool.to_string(), account.to_string()))
}

/// The host's part of status.
pub fn host(world: &World) -> Result<HostStatus, String> {
    match world.engine().status(None) {
        Answer::Status { host, .. } => Ok(host),
        other => Err(format!("status answered {other:?}")),
    }
}

fn the_streams_pool_before_the_hosts(_: &()) -> Outcome {
    let world = World::new();
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("work-1", None)],
    );
    pool(
        &world,
        "personal",
        Strategy::FillFirst,
        vec![account("personal-1", None)],
    );
    stream_on(&world, "work", Some("work"), 0);
    world.host.set_host_pool(Some("personal"));
    let work = fix_in(&world, Some("work"), "w")?;
    let default = fix_in(&world, None, "d")?;
    ensure_eq!(
        account_of(&world, &work, "code"),
        on("work", "work-1"),
        "the work place's account"
    );
    ensure_eq!(
        account_of(&world, &default, "code"),
        on("personal", "personal-1"),
        "the default place's account"
    );
    let start = world
        .held(&work)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?;
    ensure_eq!(
        start.account.map(|account| account.from),
        Some(AccountFrom::Strategy),
        "what chose the account"
    );
    Ok(())
}

/// Three fixes started on a pool of `strategy` over two accounts, the
/// first bounded at two, and the accounts their code stages took.
fn three_starts(strategy: Strategy) -> Result<Vec<Option<(String, String)>>, String> {
    let world = World::new();
    pool(
        &world,
        "work",
        strategy,
        vec![account("work-1", Some(2)), account("work-2", None)],
    );
    world.host.set_host_pool(Some("work"));
    ["one", "two", "three"]
        .iter()
        .map(|name| {
            let id = fix_in(&world, None, name)?;
            Ok(account_of(&world, &id, "code"))
        })
        .collect()
}

fn s54_fill_first_and_least_busy(_: &()) -> Outcome {
    ensure_eq!(
        three_starts(Strategy::FillFirst)?,
        vec![
            on("work", "work-1"),
            on("work", "work-1"),
            on("work", "work-2")
        ],
        "fill-first's accounts"
    );
    ensure_eq!(
        three_starts(Strategy::LeastBusy)?,
        vec![
            on("work", "work-1"),
            on("work", "work-2"),
            on("work", "work-1")
        ],
        "least-busy's accounts"
    );
    Ok(())
}

fn two_starts_and_one_accounts_last_room(_: &()) -> Outcome {
    let world = World::new();
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("work-1", Some(1))],
    );
    world.host.set_host_pool(Some("work"));
    let places: Vec<PlaceId> = ["one", "two", "three"]
        .iter()
        .map(|name| fix_in(&world, None, name))
        .collect::<Result<_, _>>()?;
    for id in &places[1..] {
        ensure_eq!(
            world.stage_state(id, "code"),
            Some(StageState::WaitingForRoom),
            "{id}'s code"
        );
    }
    world
        .terminal
        .kill(&World::identity("fix", "one", "code", 1));
    std::thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| world.engine().settle(None));
        }
    });
    let running: Vec<&PlaceId> = places[1..]
        .iter()
        .filter(|id| {
            world
                .stage_state(id, "code")
                .is_some_and(StageState::running)
        })
        .collect();
    ensure_eq!(
        running.len(),
        1,
        "stages started on the account's last room"
    );
    ensure_eq!(
        account_of(&world, running[0], "code"),
        on("work", "work-1"),
        "the started stage's account"
    );
    ensure_eq!(
        world.terminal.log.count("open"),
        2,
        "agents opened, the first's among them"
    );
    Ok(())
}

fn an_account_for_another_program(_: &()) -> Outcome {
    let world = World::new();
    world.resolver.bind_agent("other", world.agent.clone());
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("work-1", None), of_other("work-2")],
    );
    world.host.set_host_pool(Some("work"));
    let mut settings = BTreeMap::new();
    settings.insert(
        "code".to_string(),
        Settings {
            program: Some("other".into()),
            ..Settings::default()
        },
    );
    launched(&world.engine.launch(&Launch {
        settings,
        ..launch("fix", "other", Some("x"))
    }))?;
    let id = World::id("fix", "other");
    world.settle(&id);
    ensure!(
        world
            .stage_state(&id, "code")
            .is_some_and(StageState::running),
        "the stage of another program did not start: {:?}",
        world.stage_state(&id, "code")
    );
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-2"),
        "the account of its program"
    );
    Ok(())
}

/// The refusal names the stage `stage`, the pool `work` and the program
/// `program`.
fn names_the_pool(refusal: &str, stage: &str, program: &str) -> Outcome {
    ensure!(
        refusal.contains(&format!("stage {stage}'s"))
            && refusal.contains("pool work")
            && refusal.contains(&format!("account of {program}")),
        "the refusal does not name {stage}, the pool and {program}: {refusal}"
    );
    Ok(())
}

fn a_launch_on_a_pool_of_another_programs_accounts(_: &()) -> Outcome {
    let world = World::new();
    two_programs(&world, None);
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("agent-1", None), account("agent-2", None)],
    );
    let reason = refused(&world.engine.launch(&Launch {
        intent: Some("the-surfaces".into()),
        ..launch("two", "a", Some("x"))
    }))?;
    names_the_pool(&reason, "review", "other")?;
    ensure_eq!(world.place.log.count("make"), 0, "places made");
    ensure!(
        world.held(&World::id("two", "a")).is_none(),
        "held state written"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    Ok(())
}

fn s81_a_pool_with_no_account_of_the_stages_program(_: &()) -> Outcome {
    let world = World::new();
    two_programs(&world, None);
    let with_other = vec![account("agent-1", None), of_other("other-1")];
    pool(&world, "work", Strategy::FillFirst, with_other.clone());
    let id = of_the_surfaces(&world, "two", "a", None)?;
    ensure_eq!(
        chosen(&world, &id, "code"),
        by("agent-1", AccountFrom::Strategy),
        "the code"
    );
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("agent-1", None)],
    );
    world.terminal.log.clear();
    world.commit("two/a", &["fix.rs"]);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "review"),
        Some(StageState::Refused),
        "the review once code delivered"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    let status = world.status(&id)?;
    let refusal = status.stages[1]
        .refused_setting
        .clone()
        .ok_or("no refusal given")?;
    names_the_pool(&refusal, "review", "other")?;
    let waiting = status.waiting_on.ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage.as_deref(), waiting.why),
        (Act::Retry, Some("review"), Waits::Refused),
        "the move the place waits on"
    );
    ensure_eq!(
        waiting.words.as_deref(),
        Some(refusal.as_str()),
        "the words"
    );
    ensure!(
        host(&world)?.queue.is_empty(),
        "the refused review is in the queue"
    );
    let retried = refused(
        &world
            .engine()
            .retry(&id, Retry::Stage("review".into()), None, false),
    )?;
    names_the_pool(&retried, "review", "other")?;
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    pool(&world, "work", Strategy::FillFirst, with_other);
    let answer = world
        .engine()
        .retry(&id, Retry::Stage("review".into()), None, false);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    ensure_eq!(
        chosen(&world, &id, "review"),
        by("other-1", AccountFrom::Strategy),
        "the review once the pool holds other-1 again"
    );
    ensure_eq!(
        world.status(&id)?.stages[1].refused_setting,
        None,
        "the refusal after the start"
    );
    Ok(())
}

fn a_stage_waiting_when_its_account_is_dropped(_: &()) -> Outcome {
    let world = World::new();
    two_programs(&world, None);
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("agent-1", None), of_other("other-1")],
    );
    world.host.set_bound(Some(1));
    spent(&world, "work", "other-1", world.host.now() + 3600);
    let id = of_the_surfaces(&world, "two", "a", None)?;
    world.commit("two/a", &["fix.rs"]);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "review"),
        Some(StageState::WaitingForRoom),
        "the review on a spent other-1"
    );
    let busy = fix_in(&world, None, "busy")?;
    ensure!(
        world
            .stage_state(&busy, "code")
            .is_some_and(StageState::running),
        "the fix holding the host's room did not start"
    );
    let host_now = host(&world)?;
    ensure_eq!(
        (host_now.running, host_now.room),
        (1, Some(0)),
        "the host at its bound"
    );
    world.terminal.log.clear();
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("agent-1", None)],
    );
    world.engine().settle(None);
    ensure_eq!(
        world.stage_state(&id, "review"),
        Some(StageState::Refused),
        "the review once other-1 is dropped"
    );
    let refusal = world.status(&id)?.stages[1]
        .refused_setting
        .clone()
        .ok_or("no refusal given")?;
    names_the_pool(&refusal, "review", "other")?;
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    Ok(())
}

fn nothing_usable(_: &()) -> Outcome {
    let world = World::new();
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("work-1", None), account("work-2", None)],
    );
    world.host.set_host_pool(Some("work"));
    let now = world.host.now();
    let fifteen = now + 40 * 60;
    spent(&world, "work", "work-1", now + 50 * 60);
    spent(&world, "work", "work-2", fifteen);
    let id = fix_in(&world, None, "one")?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::WaitingForRoom),
        "the stage on a pool with nothing usable"
    );
    let host = host(&world)?;
    ensure_eq!(
        host.queue.first().map(|queued| queued.wants.clone()),
        Some(RoomWanted::Pool {
            pool: "work".into(),
            until: Some(fifteen)
        }),
        "what the stage waits on"
    );
    ensure!(
        world.status(&id)?.waiting_on.is_none(),
        "the stage waiting for an account waits on its caller"
    );
    world.host.advance(40 * 60 + 1);
    world.engine().settle(None);
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-2"),
        "the account once its reset passed"
    );
    Ok(())
}

/// Room the host now has: a fix's code stage waits for room since its
/// pool's one account is spent until a time, and no place on the host is
/// pending. A caller settles with a bound once that time has passed, and
/// that settle starts the code stage on that account.
fn room_the_host_now_has(_: &()) -> Outcome {
    let world = World::new();
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("work-1", None)],
    );
    world.host.set_host_pool(Some("work"));
    let until = world.host.now() + 3600;
    spent(&world, "work", "work-1", until);
    let id = fix_in(&world, None, "one")?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::WaitingForRoom),
        "the stage on a pool whose one account is spent"
    );
    world.host.advance(3600 + 1);
    world.terminal.log.clear();
    let settled = world.engine.settle_every(60);
    ensure!(
        matches!(&settled, Answer::Settled { places, .. } if places.is_empty()),
        "the watch's settle read a place pending: {settled:?}"
    );
    ensure!(
        world
            .stage_state(&id, "code")
            .is_some_and(StageState::running),
        "the stage once the account's time passed: {:?}",
        world.stage_state(&id, "code")
    );
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-1"),
        "the account the stage started on"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(())
}

fn no_pool_anywhere(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_stream("work", Some(Stream::default()));
    let id = fix_in(&world, Some("work"), "one")?;
    let other = fix_in(&world, None, "two")?;
    for (place, name) in [(&id, "one"), (&other, "two")] {
        ensure_eq!(account_of(&world, place, "code"), None, "{name}'s account");
        let (command, _) = world
            .terminal
            .opened(&World::identity("fix", name, "code", 1))
            .ok_or("code was not opened")?;
        let given: Vec<&String> = command
            .env
            .keys()
            .filter(|variable| !variable.starts_with("AGENT_"))
            .collect();
        ensure!(given.is_empty(), "{name}'s agent was given {given:?}");
        let agent = world.status(place)?.agent.ok_or("no agent")?;
        ensure!(
            agent.settings.env.is_empty()
                && agent
                    .settings
                    .from
                    .keys()
                    .all(|key| !key.starts_with("env.")),
            "{name}'s settings name a variable: {:?}",
            agent.settings
        );
    }
    Ok(())
}

/// account-pools' "No pool, and a drive variable": the drive variable
/// beside the login environment alone
/// (an-agents-settings-give-it-its-places-drive).
fn no_pool_and_a_drive_variable(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_attached_drives(&["drv-a"]);
    world.drives.open("drv-a");
    world.host.set_every_agent(Settings {
        drive_variables: Some(vec!["TOOL_DRIVE".into()]),
        ..Settings::default()
    });
    launched(&world.engine.launch(&Launch {
        drive: Some("drv-a".into()),
        ..launch("fix", "one", Some("x"))
    }))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    ensure_eq!(account_of(&world, &id, "code"), None, "code's account");
    let (command, _) = world
        .terminal
        .opened(&World::identity("fix", "one", "code", 1))
        .ok_or("code was not opened")?;
    let given: BTreeMap<&str, &str> = command
        .env
        .iter()
        .filter(|(variable, _)| !variable.starts_with("AGENT_"))
        .map(|(variable, value)| (variable.as_str(), value.as_str()))
        .collect();
    ensure_eq!(
        given,
        BTreeMap::from([("TOOL_DRIVE", "drv-a")]),
        "code's environment beside the login environment"
    );
    let agent = world.status(&id)?.agent.ok_or("no agent")?;
    ensure!(
        agent.settings.env.is_empty()
            && agent
                .settings
                .from
                .keys()
                .all(|key| !key.starts_with("env.")),
        "code's settings name an account's variable: {:?}",
        agent.settings
    );
    Ok(())
}

/// The intent `name`'s affinity as the host's document holds it.
pub fn affinity(world: &World, intent: &IntentKey) -> Option<Affinity> {
    match world.store.host_document(&HostKey::Intent {
        digest: intent.digest().to_string(),
    })? {
        HostDocument::Intent(affinity) => Some(affinity),
        HostDocument::Account(_)
        | HostDocument::Watch(_)
        | HostDocument::Notes(_)
        | HostDocument::Controls(_)
        | HostDocument::Kept(_) => None,
    }
}

/// The account the intent's affinity keeps for `program`, as its pool
/// and name.
pub fn kept(world: &World, intent: &IntentKey, program: &str) -> Option<(String, String)> {
    affinity(world, intent)?
        .accounts
        .remove(program)
        .map(|kept| (kept.pool, kept.account))
}

/// The intent the place `id` serves.
fn intent_of(world: &World, id: &PlaceId) -> Result<IntentKey, String> {
    Ok(world.held(id).ok_or("no held state")?.place.intent)
}

/// A least-busy pool `work` of `work-1` and `work-2`, the host's own.
fn least_busy(world: &World) {
    pool(
        world,
        "work",
        Strategy::LeastBusy,
        vec![account("work-1", None), account("work-2", None)],
    );
    world.host.set_host_pool(Some("work"));
}

fn s56_three_units_of_one_intent(_: &()) -> Outcome {
    let world = World::new();
    least_busy(&world);
    let units: Vec<PlaceId> = ["a", "b", "c"]
        .iter()
        .map(|name| fix_of(&world, None, name, Some("the-surfaces")))
        .collect::<Result<_, _>>()?;
    for id in &units {
        ensure_eq!(
            account_of(&world, id, "code"),
            on("work", "work-1"),
            "{id}'s account, though work-2 runs fewer"
        );
    }
    let start = world
        .held(&units[1])
        .and_then(|held| held.stages[0].start.clone());
    ensure_eq!(
        start
            .and_then(|start| start.account)
            .map(|account| account.from),
        Some(AccountFrom::Affinity),
        "what chose the second unit's account"
    );
    let intent = intent_of(&world, &units[0])?;
    spent(&world, "work", "work-1", world.host.now() + 3600);
    let next = fix_of(&world, None, "d", Some("the-surfaces"))?;
    ensure_eq!(
        account_of(&world, &next, "code"),
        on("work", "work-2"),
        "the next start's account once work-1 is spent"
    );
    let moved = AccountMove {
        on: MoveOn::Intent {
            program: Some("agent".into()),
        },
        from: "work-1".into(),
        to: "work-2".into(),
        why: MoveWhy::Spent,
        at: world.host.now(),
        carried: None,
        window: None,
        until: None,
    };
    let held = affinity(&world, &intent).ok_or("no affinity")?;
    ensure_eq!(
        (kept(&world, &intent, "agent"), held.moves.clone()),
        (on("work", "work-2"), vec![moved.clone()]),
        "the affinity's account for agent and its moves"
    );
    ensure_eq!(
        world.held(&next).map(|held| held.moves),
        Some(vec![moved]),
        "the moves the place records"
    );
    Ok(())
}

fn never_back(_: &()) -> Outcome {
    let world = World::new();
    least_busy(&world);
    let first = fix_of(&world, None, "a", Some("the-surfaces"))?;
    let intent = intent_of(&world, &first)?;
    let reset = world.host.now() + 600;
    spent(&world, "work", "work-1", reset);
    fix_of(&world, None, "b", Some("the-surfaces"))?;
    world.host.advance(601);
    let after = fix_of(&world, None, "c", Some("the-surfaces"))?;
    ensure_eq!(
        account_of(&world, &after, "code"),
        on("work", "work-2"),
        "the start after work-1's reset"
    );
    spent(&world, "work", "work-2", world.host.now() + 600);
    let back = fix_of(&world, None, "d", Some("the-surfaces"))?;
    ensure_eq!(
        account_of(&world, &back, "code"),
        on("work", "work-1"),
        "the start the strategy places once work-2 is spent"
    );
    let held = affinity(&world, &intent).ok_or("no affinity")?;
    ensure_eq!(
        (kept(&world, &intent, "agent"), held.moves.len()),
        (on("work", "work-2"), 1),
        "the affinity for agent, which never moves back"
    );
    ensure_eq!(
        world.held(&back).map(|held| held.moves.len()),
        Some(0),
        "moves recorded for a start that moved no affinity"
    );
    Ok(())
}

fn dropped_an_hour_after_the_last_place(_: &()) -> Outcome {
    let world = World::new();
    least_busy(&world);
    world.host.set_stream("personal", Some(Stream::default()));
    let first = fix_of(&world, Some("personal"), "a", Some("the-surfaces"))?;
    let intent = intent_of(&world, &first)?;
    ensure_eq!(
        affinity(&world, &intent).map(|held| held.stream),
        Some("personal".to_string()),
        "the affinity's stream"
    );
    deliver_fix(&world, &first);
    world.settle(&first);
    ensure!(world.held(&first).is_none(), "the landed place is kept");
    let tidied_at = world.host.now();
    ensure_eq!(
        affinity(&world, &intent).and_then(|held| held.gone),
        Some(tidied_at),
        "when the affinity's last place went"
    );
    world.host.advance(61 * 60);
    let later = fix_of(&world, None, "b", Some("the-surfaces"))?;
    let place = world.held(&later).ok_or("no held state")?;
    ensure_eq!(
        place.place.stream,
        StreamHeld {
            name: DEFAULT_STREAM.into(),
            from: StreamFrom::Default,
            selector: None,
        },
        "the later place's stream"
    );
    let start = place.stages[0].start.clone().ok_or("no start")?;
    ensure_eq!(
        start.account.map(|account| account.from),
        Some(AccountFrom::Strategy),
        "what chose the later place's account"
    );
    let held = affinity(&world, &intent).ok_or("no affinity written again")?;
    ensure_eq!(
        (held.stream.as_str(), held.gone, held.moves.len()),
        (DEFAULT_STREAM, None, 0),
        "the affinity the later place wrote"
    );
    ensure_eq!(
        kept(&world, &intent, "agent"),
        account_of(&world, &later, "code"),
        "the affinity's account for agent the later place wrote"
    );
    Ok(())
}

fn no_intent_named(_: &()) -> Outcome {
    let world = World::new();
    least_busy(&world);
    let one = fix_of(&world, None, "one", None)?;
    let two = fix_of(&world, None, "two", None)?;
    let (first, second) = (intent_of(&world, &one)?, intent_of(&world, &two)?);
    ensure!(
        matches!(&first, IntentKey::Base { repository, base, .. } if repository == REPOSITORY && base == "main"),
        "the intent: {first:?}"
    );
    ensure_eq!(first, second, "the two places' intents");
    for id in [&one, &two] {
        ensure_eq!(
            account_of(&world, id, "code"),
            on("work", "work-1"),
            "{id}'s account"
        );
    }
    ensure_eq!(
        kept(&world, &first, "agent"),
        on("work", "work-1"),
        "the shared affinity's account for agent"
    );
    Ok(())
}

/// An account like [`account`], unbounded, running the fake's program
/// `other`.
fn of_other(name: &str) -> Account {
    Account {
        program: "other".into(),
        ..account(name, None)
    }
}

/// `other` bound to the fake agent; a fill-first pool `work` of agent-1,
/// bounded at `bound`, agent-2, other-1 and other-2, the host's own; and
/// the repository's kinds `two`, whose code names `agent` and whose review
/// names `other`, and `check`, whose one stage, review, names `other`.
/// Each stage names its program, since on a pool of two programs a stage
/// naming none runs the program its account names.
pub fn two_programs(world: &World, bound: Option<u32>) {
    world.resolver.bind_agent("other", world.agent.clone());
    pool(
        world,
        "work",
        Strategy::FillFirst,
        vec![
            account("agent-1", bound),
            account("agent-2", None),
            of_other("other-1"),
            of_other("other-2"),
        ],
    );
    world.host.set_host_pool(Some("work"));
    let named = |name: &str, program: &str| {
        let mut named = stage(name, Some(Deliverable::Commits), "{{brief}}");
        named.agents = vec![Settings {
            program: Some(program.into()),
            ..Settings::default()
        }];
        named
    };
    let (code, review) = (named("code", "agent"), named("review", "other"));
    world.kinds.set_kinds(
        REPOSITORY,
        vec![
            kind("two", false, vec![code, review.clone()]),
            kind("check", false, vec![review]),
        ],
    );
}

/// The place `name` of the kind `kind` serving the intent the-surfaces,
/// launched with its first stage held where `held` names it, and settled
/// once.
pub fn of_the_surfaces(
    world: &World,
    kind: &str,
    name: &str,
    held: Option<&str>,
) -> Result<PlaceId, String> {
    launched(&world.engine.launch(&Launch {
        intent: Some("the-surfaces".into()),
        hold: held.into_iter().map(str::to_string).collect(),
        ..launch(kind, name, Some("x"))
    }))?;
    let id = World::id(kind, name);
    world.settle(&id);
    Ok(id)
}

/// The code of the place `name` of the kind `two` delivered, and its
/// review started.
pub fn code_delivered(world: &World, id: &PlaceId, name: &str) -> Outcome {
    world.commit(&format!("two/{name}"), &["fix.rs"]);
    world.settle(id);
    ensure!(
        world
            .stage_state(id, "review")
            .is_some_and(StageState::running),
        "{name}'s review did not start: {:?}",
        world.stage_state(id, "review")
    );
    Ok(())
}

/// The account the stage `stage` of the place `id` last started under,
/// as its name and what chose it.
fn chosen(world: &World, id: &PlaceId, stage: &str) -> Option<(String, AccountFrom)> {
    world
        .held(id)?
        .stages
        .into_iter()
        .find(|held| held.name == stage)?
        .start?
        .account
        .map(|account| (account.name, account.from))
}

fn by(account: &str, from: AccountFrom) -> Option<(String, AccountFrom)> {
    Some((account.to_string(), from))
}

fn s80_two_programs_of_one_intent(_: &()) -> Outcome {
    let world = World::new();
    two_programs(&world, None);
    let mut intent = None;
    for (n, name) in ["a", "b", "c"].into_iter().enumerate() {
        let id = of_the_surfaces(&world, "two", name, None)?;
        code_delivered(&world, &id, name)?;
        let from = match n {
            0 => AccountFrom::Strategy,
            _ => AccountFrom::Affinity,
        };
        ensure_eq!(
            (chosen(&world, &id, "code"), chosen(&world, &id, "review")),
            (by("agent-1", from), by("other-1", from)),
            "{name}'s code and review"
        );
        ensure_eq!(
            world.held(&id).map(|held| held.moves),
            Some(vec![]),
            "{name}'s moves"
        );
        intent = Some(intent_of(&world, &id)?);
    }
    let intent = intent.ok_or("no place")?;
    ensure_eq!(
        affinity(&world, &intent).map(|held| held.moves),
        Some(vec![]),
        "the affinity's moves before agent-1 is spent"
    );
    spent(&world, "work", "agent-1", world.host.now() + 3600);
    let next = of_the_surfaces(&world, "two", "d", None)?;
    ensure_eq!(
        chosen(&world, &next, "code"),
        by("agent-2", AccountFrom::Strategy),
        "the next code once agent-1 is spent"
    );
    code_delivered(&world, &next, "d")?;
    ensure_eq!(
        chosen(&world, &next, "review"),
        by("other-1", AccountFrom::Affinity),
        "the next review"
    );
    let moved = AccountMove {
        on: MoveOn::Intent {
            program: Some("agent".into()),
        },
        from: "agent-1".into(),
        to: "agent-2".into(),
        why: MoveWhy::Spent,
        at: world.host.now(),
        carried: None,
        window: None,
        until: None,
    };
    ensure_eq!(
        world.held(&next).map(|held| held.moves),
        Some(vec![moved.clone()]),
        "the moves the next place records"
    );
    let held = affinity(&world, &intent).ok_or("no affinity")?;
    ensure_eq!(
        (
            kept(&world, &intent, "agent"),
            kept(&world, &intent, "other"),
            held.moves
        ),
        (on("work", "agent-2"), on("work", "other-1"), vec![moved]),
        "the affinity's accounts and its moves"
    );
    Ok(())
}

fn a_start_on_another_program(_: &()) -> Outcome {
    let world = World::new();
    two_programs(&world, Some(1));
    let code = of_the_surfaces(&world, "two", "a", None)?;
    ensure_eq!(
        (
            chosen(&world, &code, "code"),
            world.stage_state(&code, "code")
        ),
        (
            by("agent-1", AccountFrom::Strategy),
            Some(StageState::Begun)
        ),
        "the code holding agent-1 at its bound"
    );
    let intent = intent_of(&world, &code)?;
    let review = of_the_surfaces(&world, "check", "b", None)?;
    ensure_eq!(
        chosen(&world, &review, "review"),
        by("other-1", AccountFrom::Strategy),
        "the review on other"
    );
    ensure_eq!(
        world.held(&review).map(|held| held.moves),
        Some(vec![]),
        "the moves the review's place records"
    );
    let held = affinity(&world, &intent).ok_or("no affinity")?;
    ensure_eq!(
        (
            kept(&world, &intent, "agent"),
            kept(&world, &intent, "other"),
            held.moves
        ),
        (on("work", "agent-1"), on("work", "other-1"), vec![]),
        "the affinity's accounts and its moves"
    );
    Ok(())
}

/// The intent's document as a release before an intent kept an account
/// per program wrote it: in `stream`, holding `account` of the pool
/// `work`, with `moves`.
fn written_before(
    world: &World,
    intent: &IntentKey,
    stream: &str,
    account: &str,
    moves: Vec<AccountMove>,
) {
    world.store.put_host(
        &HostKey::Intent {
            digest: intent.digest().to_string(),
        },
        HostDocument::Intent(Affinity {
            stream: stream.into(),
            accounts: BTreeMap::new(),
            moves,
            gone: None,
            pool: Some("work".into()),
            account: Some(account.into()),
            last: None,
        }),
    );
}

fn a_document_written_before(_: &()) -> Outcome {
    let world = World::new();
    two_programs(&world, None);
    let id = of_the_surfaces(&world, "two", "a", Some("code"))?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::OnHold),
        "the held code"
    );
    let intent = intent_of(&world, &id)?;
    let before = AccountMove {
        on: MoveOn::Intent { program: None },
        from: "agent-1".into(),
        to: "agent-2".into(),
        why: MoveWhy::Spent,
        at: world.host.now(),
        carried: None,
        window: None,
        until: None,
    };
    written_before(
        &world,
        &intent,
        DEFAULT_STREAM,
        "agent-2",
        vec![before.clone()],
    );
    let answer = world
        .engine()
        .retry(&id, Retry::Stage("code".into()), None, false);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    ensure_eq!(
        chosen(&world, &id, "code"),
        by("agent-2", AccountFrom::Affinity),
        "the code"
    );
    code_delivered(&world, &id, "a")?;
    ensure_eq!(
        chosen(&world, &id, "review"),
        by("other-1", AccountFrom::Strategy),
        "the review"
    );
    ensure_eq!(
        world.held(&id).map(|held| held.moves),
        Some(vec![]),
        "the moves the place records"
    );
    let held = affinity(&world, &intent).ok_or("no affinity")?;
    ensure_eq!(
        (
            kept(&world, &intent, "agent"),
            kept(&world, &intent, "other"),
            held.moves,
            held.pool,
            held.account
        ),
        (
            on("work", "agent-2"),
            on("work", "other-1"),
            vec![AccountMove {
                on: MoveOn::Intent {
                    program: Some("agent".into())
                },
                ..before
            }],
            None,
            None
        ),
        "the document once written again"
    );
    Ok(())
}

/// The later place's stream comes from the host's selectors, never from
/// the intent's document
/// (flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone).
fn a_document_written_before_whose_account_is_gone(_: &()) -> Outcome {
    let world = World::new();
    two_programs(&world, None);
    stream_on(&world, "work", Some("work"), 0);
    world.host.name_stream(Some(REPOSITORY), None, Some("work"));
    let id = of_the_surfaces(&world, "two", "a", Some("code"))?;
    let intent = intent_of(&world, &id)?;
    written_before(&world, &intent, "personal", "agent-9", vec![]);
    let later = of_the_surfaces(&world, "two", "b", None)?;
    let place = world.held(&later).ok_or("no held state")?;
    ensure_eq!(
        place.place.stream,
        StreamHeld {
            name: "work".into(),
            from: StreamFrom::HostRepository,
            selector: Some(SelectorMatch {
                repository: Some(REPOSITORY.into()),
                kind: None,
            }),
        },
        "the later place's stream, from the host's selector and not the document's"
    );
    ensure_eq!(
        (chosen(&world, &later, "code"), place.moves),
        (by("agent-1", AccountFrom::Strategy), vec![]),
        "the later place's code and its moves"
    );
    let held = affinity(&world, &intent).ok_or("no affinity")?;
    ensure_eq!(
        (
            held.accounts.keys().cloned().collect::<Vec<_>>(),
            kept(&world, &intent, "agent"),
            held.pool,
            held.account
        ),
        (vec!["agent".to_string()], on("work", "agent-1"), None, None),
        "the document once written again"
    );
    Ok(())
}

/// The code agent of the fix `name`'s start `start` stops at its
/// account's usage limit, its record naming `until`, in words this test
/// writes.
pub fn stops_at_limit(world: &World, name: &str, start: u32, until: Option<Seconds>) -> Identity {
    let who = World::identity("fix", name, "code", start);
    world.agent.set_spent(
        &who,
        Spent::Yes {
            until,
            words: "a usage limit this test writes".into(),
        },
    );
    world
        .agent
        .set_last_words(&who, "a usage limit this test writes");
    who
}

/// The words status gives for the account `account` of the pool `work`,
/// where flume read no reset in them.
fn spent_unread(world: &World, account: &str) -> Result<Option<String>, String> {
    host(world)?
        .pools
        .into_iter()
        .filter(|pool| pool.name == "work")
        .flat_map(|pool| pool.accounts)
        .find(|status| status.name == account)
        .map(|status| status.spent_unread)
        .ok_or_else(|| format!("status gives no account {account} of work"))
}

/// The account `account` of `pool`'s spent time as the host's document
/// records it.
fn spent_until(world: &World, pool: &str, account: &str) -> Option<AccountSpent> {
    match world.store.host_document(&HostKey::Account {
        pool: pool.into(),
        account: account.into(),
    })? {
        HostDocument::Account(document) => document.spent,
        HostDocument::Intent(_)
        | HostDocument::Watch(_)
        | HostDocument::Notes(_)
        | HostDocument::Controls(_)
        | HostDocument::Kept(_) => None,
    }
}

/// The configuration home by which the fake agent knows the account
/// `name`.
pub fn home(name: &str) -> String {
    format!("/homes/{name}")
}

/// An account like [`account`], unbounded, whose environment names its
/// [`home`].
pub fn account_at_home(name: &str) -> Account {
    Account {
        env: BTreeMap::from([(FakeAgent::HOME.to_string(), home(name))]),
        ..account(name, None)
    }
}

/// A fill-first pool `work` of `work-1` and `work-2`, each at its
/// [`home`], the host's own.
pub fn fill_first_at_homes(world: &World) {
    pool(
        world,
        "work",
        Strategy::FillFirst,
        vec![account_at_home("work-1"), account_at_home("work-2")],
    );
    world.host.set_host_pool(Some("work"));
}

/// The fake agent's words where an account's configuration home does not
/// reach a stopped start's conversation, as a profile gives them.
pub const UNREACHED: &str = "the chosen account's configuration home (`CLAUDE_CONFIG_DIR`) does not reach its conversation: its `projects` folder is not the stopped account's";

/// A fill-first pool `work` of `work-1` and `work-2`, the host's own.
fn fill_first(world: &World) {
    pool(
        world,
        "work",
        Strategy::FillFirst,
        vec![account("work-1", None), account("work-2", None)],
    );
    world.host.set_host_pool(Some("work"));
}

/// The fix `name` launched with an intent of its own, its code begun.
pub fn begun_fix(world: &World, name: &str) -> Result<PlaceId, String> {
    let id = fix_in(world, None, name)?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "{name}'s code"
    );
    Ok(id)
}

fn a_reset_at_fifteen(_: &()) -> Outcome {
    let world = World::new();
    fill_first(&world);
    let fifteen = world.host.now() + 2 * 3600;
    let first = begun_fix(&world, "one")?;
    stops_at_limit(&world, "one", 1, Some(fifteen));
    world.engine().settle(Some(&first));
    ensure!(
        !world.agent.log.of("spent").is_empty(),
        "the fake's log shows no spent reading"
    );
    ensure_eq!(
        spent_until(&world, "work", "work-1").map(|spent| (spent.until, spent.unread)),
        Some((fifteen, false)),
        "work-1's spent time, its reset read"
    );
    ensure_eq!(
        spent_unread(&world, "work-1")?,
        None,
        "status's words for a reset read"
    );
    // Another flume process, an engine of its own over the same store,
    // starts a stage of another place on the same pool before 15:00.
    let other = world.engine();
    launched(&other.launch(&Launch {
        intent: Some("two".into()),
        ..launch("fix", "two", Some("x"))
    }))?;
    let second = World::id("fix", "two");
    other.settle(Some(&second));
    ensure_eq!(
        account_of(&world, &second, "code"),
        on("work", "work-2"),
        "the other process's start before 15:00"
    );
    world.host.advance(2 * 3600);
    let third = fix_in(&world, None, "three")?;
    ensure_eq!(
        account_of(&world, &third, "code"),
        on("work", "work-1"),
        "a start once 15:00 passed"
    );
    Ok(())
}

fn no_reset_named(_: &()) -> Outcome {
    let world = World::new();
    fill_first(&world);
    let first = begun_fix(&world, "one")?;
    stops_at_limit(&world, "one", 1, None);
    let read_at = world.host.now();
    world.settle(&first);
    ensure_eq!(
        spent_until(&world, "work", "work-1").map(|spent| (
            spent.until,
            spent.recorded_at,
            spent.unread
        )),
        Some((read_at + 3600, read_at, true)),
        "work-1's spent time, when it was recorded, and that no reset was read"
    );
    ensure_eq!(
        spent_unread(&world, "work-1")?,
        Some("a usage limit this test writes".to_string()),
        "the words status gives for work-1's hour"
    );
    let later = world.host.now() + 5 * 3600;
    let second = World::id("fix", "one");
    let moved_to = account_of(&world, &second, "code");
    ensure_eq!(moved_to, on("work", "work-2"), "the fresh start's account");
    spent(&world, "work", "work-2", later);
    stops_at_limit(&world, "one", 2, Some(read_at + 1800));
    world.settle(&second);
    ensure_eq!(
        spent_until(&world, "work", "work-2").map(|spent| spent.until),
        Some(later),
        "work-2's later spent time, already recorded"
    );
    Ok(())
}

fn the_stage_moves(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    world.agent.carry_to(
        &home("work-2"),
        Carry::No {
            why: UNREACHED.into(),
        },
    );
    let id = begun_fix(&world, "one")?;
    let spent_agent = stops_at_limit(&world, "one", 1, Some(world.host.now() + 3600));
    world.agent.set_own_work(&spent_agent, Reading::Yes);
    world.settle(&id);
    ensure_eq!(
        world.terminal.log.count("close"),
        0,
        "agents ended while the spent one was not quiet"
    );
    ensure!(
        spent_until(&world, "work", "work-1").is_some(),
        "work-1 is not recorded spent while its agent works on"
    );
    world.agent.set_own_work(&spent_agent, Reading::No);
    let at = world.host.now();
    world.settle(&id);
    ensure_eq!(
        world.terminal.log.of("close"),
        vec![format!("close {spent_agent}")],
        "the agents ended"
    );
    let held = world.held(&id).ok_or("no held state")?;
    let start = held.stages[0].start.clone().ok_or("no start")?;
    ensure_eq!(start.n, 2, "the code stage's start");
    ensure_eq!(
        start.account.map(|account| (account.pool, account.name)),
        on("work", "work-2"),
        "the fresh start's account"
    );
    let words = start
        .words
        .clone()
        .ok_or("the fresh start carries no words")?;
    ensure!(
        words.contains("usage limit") && words.contains("place"),
        "flume's words do not say why the stage started afresh: {words}"
    );
    ensure_eq!(
        start.conversation,
        Some(Conversation {
            from: 1,
            cause: CarryCause::Spent,
            carried: false,
            why: Some(UNREACHED.into()),
        }),
        "the fresh start's conversation"
    );
    ensure_eq!(
        (
            start.start_record.session,
            world.agent.log.of("command").last().cloned()
        ),
        (None, Some(format!("command {}", start.identity))),
        "the session the fresh start resumes"
    );
    ensure_eq!(
        held.submission.send_backs,
        0,
        "the kind's bound, counted by the place's send-backs"
    );
    let status = world.status(&id)?;
    ensure!(
        status.waiting_on.is_none(),
        "the place waits on its caller: {:?}",
        status.waiting_on
    );
    let stage_move = status
        .moves
        .iter()
        .find(|moved| {
            moved.moved.on
                == MoveOn::Stage {
                    stage: "code".into(),
                }
        })
        .ok_or("status gives no move of code")?;
    ensure_eq!(
        (
            stage_move.moved.from.as_str(),
            stage_move.moved.to.as_str(),
            stage_move.moved.why,
            stage_move.moved.at,
            stage_move.cache
        ),
        ("work-1", "work-2", MoveWhy::Spent, at, Cache::Lost),
        "code's move"
    );
    ensure_eq!(
        (
            stage_move.moved.carried,
            status
                .agent
                .as_ref()
                .and_then(|agent| agent.conversation.clone())
        ),
        (
            Some(false),
            Some(Conversation {
                from: 1,
                cause: CarryCause::Spent,
                carried: false,
                why: Some(UNREACHED.into()),
            })
        ),
        "whether code's conversation went with it, and why not"
    );
    ensure!(
        world.held(&id).is_some_and(|held| held.ends.is_empty()),
        "an end recorded for the spent start, to be delivered"
    );
    Ok(())
}

fn the_stage_moves_with_its_conversation(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    world.agent.carry_to(
        &home("work-2"),
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    let id = begun_fix(&world, "one")?;
    let spent_agent = stops_at_limit(&world, "one", 1, Some(world.host.now() + 3600));
    let at = world.host.now();
    world.settle(&id);
    ensure_eq!(
        world.terminal.log.of("close"),
        vec![format!("close {spent_agent}")],
        "the agents ended"
    );
    let held = world.held(&id).ok_or("no held state")?;
    let start = held.stages[0].start.clone().ok_or("no start")?;
    ensure_eq!(
        (
            start.n,
            start.account.map(|account| (account.pool, account.name))
        ),
        (2, on("work", "work-2")),
        "the code stage's start and its account"
    );
    ensure_eq!(
        (
            start.start_record.session.as_deref(),
            start.conversation.map(|conversation| conversation.carried)
        ),
        (Some("s-1"), Some(true)),
        "the session the start resumes and whether it carries the conversation"
    );
    ensure_eq!(
        world.agent.log.of("command").last().cloned(),
        Some(format!("command {} --resume s-1", start.identity)),
        "the start's command"
    );
    ensure_eq!(
        held.submission.send_backs,
        0,
        "the kind's bound, counted by the place's send-backs"
    );
    let status = world.status(&id)?;
    ensure!(
        status.waiting_on.is_none(),
        "the place waits on its caller: {:?}",
        status.waiting_on
    );
    let stage_move = status
        .moves
        .iter()
        .find(|moved| {
            moved.moved.on
                == MoveOn::Stage {
                    stage: "code".into(),
                }
        })
        .ok_or("status gives no move of code")?;
    ensure_eq!(
        (
            stage_move.moved.from.as_str(),
            stage_move.moved.to.as_str(),
            stage_move.moved.why,
            stage_move.moved.at,
            stage_move.moved.carried,
            stage_move.cache
        ),
        (
            "work-1",
            "work-2",
            MoveWhy::Spent,
            at,
            Some(true),
            Cache::Lost
        ),
        "code's move"
    );
    Ok(())
}

fn another_agent_on_the_spent_account(_: &()) -> Outcome {
    let world = World::new();
    fill_first(&world);
    let first = begun_fix(&world, "one")?;
    let second = begun_fix(&world, "two")?;
    ensure_eq!(
        account_of(&world, &second, "code"),
        on("work", "work-1"),
        "the second agent's account"
    );
    stops_at_limit(&world, "one", 1, Some(world.host.now() + 3600));
    world.settle(&first);
    world.settle(&second);
    let working = World::identity("fix", "two", "code", 1);
    ensure!(
        !world
            .terminal
            .log
            .of("close")
            .contains(&format!("close {working}")),
        "the second agent was ended for its account"
    );
    ensure_eq!(
        world.stage_state(&second, "code"),
        Some(StageState::Begun),
        "the second agent's stage"
    );
    stops_at_limit(&world, "two", 1, Some(world.host.now() + 3600));
    world.settle(&second);
    ensure_eq!(
        account_of(&world, &second, "code"),
        on("work", "work-2"),
        "the second agent's stage once its own turn failed at the limit"
    );
    Ok(())
}

fn a_stage_under_no_account(_: &()) -> Outcome {
    let world = World::new();
    let id = begun_fix(&world, "one")?;
    let who = stops_at_limit(&world, "one", 1, Some(world.host.now() + 3600));
    world.settle(&id);
    world.host.advance(flume_core::QUIET_LIMIT);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::EndedShort),
        "the stage under no account, ended short for its quiet agent"
    );
    let end = world
        .held(&id)
        .and_then(|held| held.stages[0].end.clone())
        .ok_or("no end")?;
    ensure!(end.idle_since.is_some(), "the end is no idle end: {end:?}");
    ensure_eq!(
        end.last_words.as_deref(),
        Some("a usage limit this test writes"),
        "the end's last words"
    );
    ensure!(
        !world
            .terminal
            .log
            .of("close")
            .contains(&format!("close {who}")),
        "the agent under no account was ended"
    );
    ensure!(
        !world
            .store
            .log
            .of("write_host")
            .iter()
            .any(|write| write.contains("account")),
        "an account recorded spent: {:?}",
        world.store.log.of("write_host")
    );
    Ok(())
}

/// A window `name`, `used` hundredths used, resetting at `resets_at`.
pub fn window(name: &str, used: u32, resets_at: Option<Seconds>) -> UsageWindow {
    UsageWindow {
        name: name.into(),
        used,
        resets_at,
    }
}

/// The agent a reading the suite writes was taken from, a fix's code
/// agent, by its identity.
pub const READER: &str = "flume:r:fix--reader:code:1";

/// The session of [`READER`] a reading the suite writes came from.
pub const READER_SESSION: &str = "s-1";

/// The reading of `account` of `pool` taken at `taken_at` of `windows`,
/// from [`READER`]'s session, written into the account's own document
/// through the store by compare-and-set, its spent time kept, as flume
/// takes one a session it started reported
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
pub fn reads_in(
    world: &World,
    pool: &str,
    account: &str,
    taken_at: Seconds,
    windows: Vec<UsageWindow>,
) {
    let key = HostKey::Account {
        pool: pool.into(),
        account: account.into(),
    };
    let store: &dyn Store = world.store.as_ref();
    let read = store.read_host(&key);
    let mut document = match read.as_ref().map(|read| &read.document) {
        Some(HostDocument::Account(document)) => document.clone(),
        _ => AccountDocument::default(),
    };
    document.reading = Some(AccountReading {
        taken_at,
        agent: READER.into(),
        session: Some(READER_SESSION.into()),
        windows,
    });
    let written = store.write_host(
        &key,
        read.map(|read| read.version),
        Some(&HostDocument::Account(document)),
    );
    assert!(
        matches!(written, Written::Written { .. }),
        "{account}'s reading was not written: {written:?}"
    );
}

/// The reading of `account` of the pool `work` taken at `taken_at` of
/// `windows`, as [`reads_in`] writes it.
pub fn reads(world: &World, account: &str, taken_at: Seconds, windows: Vec<UsageWindow>) {
    reads_in(world, "work", account, taken_at, windows);
}

/// The account `account` of the pool `work` as status gives it.
pub fn account_status(world: &World, account: &str) -> Result<AccountStatus, String> {
    host(world)?
        .pools
        .into_iter()
        .filter(|pool| pool.name == "work")
        .flat_map(|pool| pool.accounts)
        .find(|status| status.name == account)
        .ok_or_else(|| format!("status gives no account {account} of work"))
}

/// The host declares `name` with `accounts` under `strategy` and
/// `threshold`, the host's own pool.
pub fn pool_at(
    world: &World,
    name: &str,
    strategy: Strategy,
    threshold: Option<u32>,
    accounts: Vec<Account>,
) {
    world.host.set_pool(
        name,
        Some(Pool {
            strategy,
            threshold,
            accounts,
        }),
    );
    world.host.set_host_pool(Some(name));
}

/// A pool `work` of `strategy` and a threshold of 90 of the accounts
/// `names`, unbounded, the host's own.
fn read_pool(world: &World, strategy: Strategy, names: &[&str]) {
    pool_at(
        world,
        "work",
        strategy,
        Some(90),
        names.iter().map(|name| account(name, None)).collect(),
    );
}

/// The fix `name`'s code stage waits for room on the pool `work`, its
/// want naming `until` as the pool's soonest time, and not on its caller.
fn waits_on_the_pool(world: &World, id: &PlaceId, until: Option<Seconds>) -> Outcome {
    waits_on_pool(world, id, "work", until)
}

/// The fix `name`'s code stage waits for room on `pool`, its want naming
/// `until` as the pool's soonest time, and not on its caller.
fn waits_on_pool(world: &World, id: &PlaceId, pool: &str, until: Option<Seconds>) -> Outcome {
    ensure_eq!(
        world.stage_state(id, "code"),
        Some(StageState::WaitingForRoom),
        format!("{id}'s code")
    );
    let queued = host(world)?
        .queue
        .into_iter()
        .find(|queued| &queued.place == id)
        .ok_or("the stage is not in the queue")?;
    ensure_eq!(
        queued.wants,
        RoomWanted::Pool {
            pool: pool.into(),
            until
        },
        format!("what {id}'s code waits on")
    );
    ensure!(
        world.status(id)?.waiting_on.is_none(),
        "{id} waits on its caller"
    );
    Ok(())
}

fn readings_under_the_threshold(_: &()) -> Outcome {
    for (strategy, expected) in [
        (Strategy::FillFirst, ["work-1", "work-1", "work-2"]),
        (Strategy::LeastBusy, ["work-1", "work-2", "work-1"]),
    ] {
        let world = World::new();
        let now = world.host.now();
        pool_at(
            &world,
            "work",
            strategy,
            None,
            vec![account("work-1", Some(2)), account("work-2", None)],
        );
        reads(&world, "work-1", now, vec![window("5-hour", 8_900, None)]);
        reads(
            &world,
            "work-2",
            now,
            vec![window("5-hour", 1_000, Some(now + 3600))],
        );
        for (name, expected) in ["one", "two", "three"].into_iter().zip(expected) {
            let id = fix_in(&world, None, name)?;
            ensure_eq!(
                account_of(&world, &id, "code"),
                on("work", expected),
                format!("{} {name}'s account", strategy.name())
            );
        }
    }
    Ok(())
}

/// A pool `work` whose work-1 holds a reading taken three hours before
/// the host's clock, its `five_hour` window 42% used, resetting an hour
/// after it, and its `seven_day` window 91% used, resetting an hour
/// before it; the fix one launched on it. It gives the world, the fix
/// and the host's clock. Its scenario reads status's JSON form, and
/// flume's command reads the person's form.
pub fn a_window_reset_since_its_reading() -> Result<(World, PlaceId, Seconds), String> {
    let world = World::new();
    let now = world.host.now();
    read_pool(&world, Strategy::FillFirst, &["work-1", "work-2"]);
    reads(
        &world,
        "work-1",
        now - 3 * 3600,
        vec![
            window("five_hour", 4_200, Some(now + 3600)),
            window("seven_day", 9_100, Some(now - 3600)),
        ],
    );
    let id = fix_in(&world, None, "one")?;
    Ok((world, id, now))
}

fn a_window_past_its_reset(_: &()) -> Outcome {
    let (world, id, now) = a_window_reset_since_its_reading()?;
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-1"),
        "the start on work-1, its seven_day window reset an hour ago"
    );
    ensure_eq!(
        account_status(&world, "work-1")?.past,
        None,
        "what holds work-1 past its threshold"
    );
    let json: serde_json::Value = serde_json::from_str(&world.engine().status(None).to_json())
        .map_err(|error| error.to_string())?;
    let work_1 = json["status"]["host"]["pools"][0]["accounts"]
        .as_array()
        .and_then(|accounts| accounts.iter().find(|account| account["name"] == "work-1"))
        .ok_or("status's JSON form gives no work-1")?;
    ensure_eq!(
        work_1["reading"]["windows"],
        serde_json::json!([
            {"name": "five_hour", "used": 42, "resets_at": now + 3600, "past": false},
            {"name": "seven_day", "used": 0, "resets_at": now - 3600, "reset": true, "past": false},
        ]),
        "work-1's windows in status's JSON form"
    );
    Ok(())
}

/// An account whose document holds no reading, its program's profile
/// reporting windows, has none. Status gives that no session flume
/// started has reported its windows, and a start on its pool is not
/// refused.
fn an_account_no_session_reported_for(_: &()) -> Outcome {
    let world = World::new();
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        None,
        vec![account("work-3", None)],
    );
    let id = fix_in(&world, None, "one")?;
    ensure!(
        world
            .stage_state(&id, "code")
            .is_some_and(StageState::running),
        "the start on work-3: {:?}",
        world.stage_state(&id, "code")
    );
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-3"),
        "the account"
    );
    ensure_eq!(
        world.status(&id)?.stages[0].refused_setting,
        None,
        "the refusal"
    );
    ensure_eq!(
        account_status(&world, "work-3")?.reading,
        Some(ReadingStatus::Unread {
            unread: "no session flume started has reported its windows".into(),
        }),
        "work-3's reading"
    );
    Ok(())
}

/// A program whose profile gives no windows: `other` run by a fake agent
/// scripted to report none, its account other-1 with no reading and its
/// stage taken. It cites only the clauses of an account's reading, since
/// the list leaves those of a program's own profile to the change that
/// builds the common profile.
fn a_program_whose_profile_gives_no_windows(_: &()) -> Outcome {
    let world = World::new();
    let other = Arc::new(FakeAgent::new(world.terminal.clone()));
    other.reports_no_windows();
    world.resolver.bind_agent("other", other.clone());
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        None,
        vec![account("work-1", None), of_other("other-1")],
    );
    let mut review = stage("review", Some(Deliverable::Commits), "{{brief}}");
    review.agents = vec![Settings {
        program: Some("other".into()),
        ..Settings::default()
    }];
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("check", false, vec![review])]);
    let id = of_the_surfaces(&world, "check", "one", None)?;
    ensure!(
        world
            .stage_state(&id, "review")
            .is_some_and(StageState::running),
        "the start of other on other-1: {:?}",
        world.stage_state(&id, "review")
    );
    ensure_eq!(
        account_of(&world, &id, "review"),
        on("work", "other-1"),
        "the review's account"
    );
    ensure_eq!(
        account_status(&world, "other-1")?.reading,
        Some(ReadingStatus::Unread {
            unread: "its program's profile gives no windows".into(),
        }),
        "other-1's reading"
    );
    ensure_eq!(
        account_status(&world, "work-1")?.reading,
        Some(ReadingStatus::Unread {
            unread: "no session flume started has reported its windows".into(),
        }),
        "work-1's reading, its program reporting windows"
    );
    Ok(())
}

/// Each account's reading is as its document holds it at each choice and
/// when status is asked, and neither asks the agent seam for windows.
fn nothing_asked_of_the_program(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    read_pool(&world, Strategy::MostLeft, &["work-1", "work-2"]);
    reads(
        &world,
        "work-1",
        now - 120,
        vec![window("5-hour", 4_200, Some(now + 3600))],
    );
    reads(
        &world,
        "work-2",
        now - 120,
        vec![window("7-day", 9_700, Some(now + 3 * 24 * 3600))],
    );
    let held = |account: &str| match world.store.host_document(&HostKey::Account {
        pool: "work".into(),
        account: account.into(),
    }) {
        Some(HostDocument::Account(document)) => document.reading,
        _ => None,
    };
    let before = (held("work-1"), held("work-2"));
    let id = fix_in(&world, None, "one")?;
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-1"),
        "the start on the account with most left"
    );
    let status = host(&world)?;
    let given = |account: &str| {
        status
            .pools
            .iter()
            .flat_map(|pool| pool.accounts.iter())
            .find(|status| status.name == account)
            .and_then(|status| status.reading.clone())
    };
    for (account, reading) in [("work-1", &before.0), ("work-2", &before.1)] {
        let reading = reading.as_ref().ok_or("no reading written")?;
        ensure!(
            matches!(
                given(account),
                Some(ReadingStatus::Read { read_at, ref agent, .. })
                    if read_at == reading.taken_at && *agent == reading.agent
            ),
            "{account}'s reading in status: {:?}",
            given(account)
        );
    }
    ensure_eq!(
        (held("work-1"), held("work-2")),
        before,
        "the readings as the documents held them"
    );
    let asked = world.agent.log.of("windows");
    ensure!(
        asked.is_empty(),
        "the agent seam was asked for windows: {asked:?}"
    );
    Ok(())
}

/// The secret of the place `id`'s current start.
fn secret_of(world: &World, id: &PlaceId) -> Result<String, String> {
    let held = world.held(id).ok_or("no held state")?;
    held.stages
        .iter()
        .filter_map(|stage| stage.start.as_ref())
        .find(|start| start.live)
        .map(|start| start.secret.0.clone())
        .ok_or_else(|| format!("{id} has no live start"))
}

/// The account `account` of the pool `work`'s document as the store
/// holds it, with its version.
fn account_document_of(world: &World, account: &str) -> Option<(u64, AccountDocument)> {
    let store: &dyn Store = world.store.as_ref();
    match store.read_host(&HostKey::Account {
        pool: "work".into(),
        account: account.into(),
    })? {
        HostVersioned {
            version,
            document: HostDocument::Account(document),
        } => Some((version, document)),
        _ => None,
    }
}

/// A code agent's report of its windows, taken with its start's secret,
/// is work-1's reading in its document, taken from the code agent's
/// identity and its session, and status gives it fresh.
fn a_report_taken(_: &()) -> Outcome {
    let world = World::new();
    fill_first(&world);
    let at_1402 = world.host.now();
    let seventeen = at_1402 + 2 * 3600 + 58 * 60;
    let id = begun_fix(&world, "one")?;
    let who = World::identity("fix", "one", "code", 1);
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-1"),
        "the code agent's account"
    );
    let windows = vec![
        window("five_hour", 4_200, Some(seventeen)),
        window("seven_day", 1_800, None),
    ];
    world.agent.set_session(&who, "s-1");
    world.agent.report_windows(&who, at_1402, &windows);
    world
        .engine()
        .take_reading(&who.to_string(), &secret_of(&world, &id)?)?;
    let (_, document) = account_document_of(&world, "work-1").ok_or("no document of work-1")?;
    ensure_eq!(
        document.reading,
        Some(AccountReading {
            taken_at: at_1402,
            agent: who.to_string(),
            session: Some("s-1".into()),
            windows,
        }),
        "work-1's reading"
    );
    ensure_eq!(document.spent, None, "work-1's spent time");
    ensure!(
        matches!(
            account_status(&world, "work-1")?.reading,
            Some(ReadingStatus::Read { fresh: true, read_at, ref agent, ref session, .. })
                if read_at == at_1402 && *agent == who.to_string() && session.as_deref() == Some("s-1")
        ),
        "work-1's reading in status: {:?}",
        account_status(&world, "work-1")?.reading
    );
    Ok(())
}

/// A report taken earlier than the reading a document holds changes
/// nothing of the document, whose version stands.
fn an_earlier_report(_: &()) -> Outcome {
    let world = World::new();
    fill_first(&world);
    let at_1402 = world.host.now();
    let id = begun_fix(&world, "one")?;
    let who = World::identity("fix", "one", "code", 1);
    reads(
        &world,
        "work-1",
        at_1402 + 180,
        vec![window("five_hour", 5_000, None)],
    );
    let before = account_document_of(&world, "work-1").ok_or("no document of work-1")?;
    world
        .agent
        .report_windows(&who, at_1402, &[window("five_hour", 4_200, None)]);
    let secret = secret_of(&world, &id)?;
    world.engine().take_reading(&who.to_string(), &secret)?;
    ensure_eq!(
        account_document_of(&world, "work-1"),
        Some(before.clone()),
        "work-1's document after a report taken at 14:02"
    );
    world
        .agent
        .report_windows(&who, at_1402 + 180, &[window("five_hour", 4_600, None)]);
    world.engine().take_reading(&who.to_string(), &secret)?;
    ensure_eq!(
        account_document_of(&world, "work-1"),
        Some(before),
        "work-1's document after a report taken at the same second"
    );
    Ok(())
}

/// A report of a start under no account writes no account's document,
/// and a reading asked with a secret not its start's is refused naming
/// the start.
fn no_account_or_another_secret(_: &()) -> Outcome {
    let world = World::new();
    let id = begun_fix(&world, "one")?;
    let who = World::identity("fix", "one", "code", 1);
    world
        .agent
        .report_windows(&who, world.host.now(), &[window("five_hour", 4_200, None)]);
    world
        .engine()
        .take_reading(&who.to_string(), &secret_of(&world, &id)?)?;
    let written: Vec<String> = world
        .store
        .log
        .of("write_host")
        .into_iter()
        .filter(|line| line.contains("account"))
        .collect();
    ensure!(
        written.is_empty(),
        "an account's document written: {written:?}"
    );
    let world = World::new();
    fill_first(&world);
    begun_fix(&world, "one")?;
    world
        .agent
        .report_windows(&who, world.host.now(), &[window("five_hour", 4_200, None)]);
    let refused = world
        .engine()
        .take_reading(&who.to_string(), "a secret not its own")
        .expect_err("a reading taken with another secret");
    ensure!(
        refused.contains(&who.to_string()),
        "the refusal does not name the start: {refused}"
    );
    ensure_eq!(
        account_document_of(&world, "work-1"),
        None,
        "work-1's document"
    );
    Ok(())
}

/// work-1 spent until a time within the hour, then its reading taken,
/// then a later limit naming a later time within the hour: its document
/// holds both, and it takes no start before the later time.
fn a_spent_time_and_a_reading(_: &()) -> Outcome {
    let world = World::new();
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("work-1", None)],
    );
    world.host.set_host_pool(Some("work"));
    let fifteen = world.host.now() + 1800;
    let sixteen = fifteen + 1200;
    let first = begun_fix(&world, "one")?;
    let who = stops_at_limit(&world, "one", 1, Some(fifteen));
    world.agent.set_own_work(&who, Reading::Yes);
    world.engine().settle(Some(&first));
    ensure_eq!(
        spent_until(&world, "work", "work-1").map(|spent| spent.until),
        Some(fifteen),
        "work-1's spent time"
    );
    let windows = vec![window("five_hour", 1_000, Some(sixteen))];
    world.agent.report_windows(&who, world.host.now(), &windows);
    world
        .engine()
        .take_reading(&who.to_string(), &secret_of(&world, &first)?)?;
    stops_at_limit(&world, "one", 1, Some(sixteen));
    world.engine().settle(Some(&first));
    let (_, document) = account_document_of(&world, "work-1").ok_or("no document of work-1")?;
    ensure_eq!(
        (
            document.spent.as_ref().map(|spent| spent.until),
            document.reading.map(|reading| reading.windows)
        ),
        (Some(sixteen), Some(windows)),
        "work-1's document"
    );
    let second = fix_in(&world, None, "two")?;
    waits_on_the_pool(&world, &second, Some(sixteen))?;
    world.host.advance(sixteen - 1 - world.host.now());
    world.engine().settle(None);
    waits_on_the_pool(&world, &second, Some(sixteen))?;
    world.host.advance(1);
    world.engine().settle(None);
    ensure_eq!(
        account_of(&world, &second, "code"),
        on("work", "work-1"),
        "the start once 16:00 passed"
    );
    Ok(())
}

/// An account flume runs no agent on keeps its reading three hours old,
/// stale and three hours old in status, and its 7-day window 95% used
/// holds it until the window's reset, Monday.
fn an_account_flume_runs_no_agent_on(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let monday = now + 3 * 24 * 3600;
    read_pool(&world, Strategy::FillFirst, &["work-2"]);
    reads(
        &world,
        "work-2",
        now - 3 * 3600,
        vec![window("seven_day", 9_500, Some(monday))],
    );
    ensure!(
        matches!(
            account_status(&world, "work-2")?.reading,
            Some(ReadingStatus::Read {
                fresh: false,
                age: 10_800,
                ..
            })
        ),
        "work-2's reading not stale and three hours old: {:?}",
        account_status(&world, "work-2")?.reading
    );
    let id = fix_in(&world, None, "one")?;
    waits_on_the_pool(&world, &id, Some(monday))
}

fn s87_past_ninety_percent(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let seventeen = now + 2 * 3600;
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        Some(90),
        vec![account_at_home("work-1"), account_at_home("work-2")],
    );
    let first = fix_of(&world, None, "a", Some("the-surfaces"))?;
    let other = fix_of(&world, None, "b", Some("another"))?;
    for id in [&first, &other] {
        ensure_eq!(
            account_of(&world, id, "code"),
            on("work", "work-1"),
            format!("{id}'s account")
        );
    }
    let intent = intent_of(&world, &first)?;
    reads(
        &world,
        "work-1",
        now,
        vec![
            window("5-hour", 9_200, Some(seventeen)),
            window("7-day", 3_000, Some(now + 3 * 24 * 3600)),
        ],
    );
    let next = fix_of(&world, None, "c", Some("the-surfaces"))?;
    ensure_eq!(
        chosen(&world, &next, "code"),
        by("work-2", AccountFrom::Strategy),
        "the intent's next stage, work-1 past its threshold"
    );
    for id in [&first, &other] {
        world.settle(id);
        ensure_eq!(
            (
                world.stage_state(id, "code"),
                account_of(&world, id, "code")
            ),
            (Some(StageState::Begun), on("work", "work-1")),
            format!("{id}'s agent on work-1")
        );
    }
    ensure_eq!(
        world.terminal.log.count("close"),
        0,
        "agents ended for work-1's threshold"
    );
    let moved = world
        .status(&next)?
        .moves
        .into_iter()
        .map(|status| status.moved)
        .find(|moved| {
            moved.on
                == MoveOn::Intent {
                    program: Some("agent".into()),
                }
        })
        .ok_or("status gives no move of the intent")?;
    ensure_eq!(
        (
            moved.from.as_str(),
            moved.to.as_str(),
            moved.why,
            moved.window.as_deref(),
            moved.until
        ),
        (
            "work-1",
            "work-2",
            MoveWhy::Threshold,
            Some("5-hour"),
            Some(seventeen)
        ),
        "the intent's move, work-1 past its threshold in 5-hour until 17:00"
    );
    ensure_eq!(
        kept(&world, &intent, "agent"),
        on("work", "work-2"),
        "the intent's affinity for agent"
    );
    world.host.advance(seventeen + 1 - world.host.now());
    let another = fix_of(&world, None, "d", Some("a-third"))?;
    ensure_eq!(
        account_of(&world, &another, "code"),
        on("work", "work-1"),
        "a place of another intent after 17:00, no newer reading written"
    );
    let stays = fix_of(&world, None, "e", Some("the-surfaces"))?;
    ensure_eq!(
        chosen(&world, &stays, "code"),
        by("work-2", AccountFrom::Affinity),
        "the intent that moved, after 17:00"
    );
    ensure_eq!(
        kept(&world, &intent, "agent"),
        on("work", "work-2"),
        "the intent's affinity for agent after 17:00"
    );
    let carried = world.agent.log.of("carry");
    ensure!(
        carried.is_empty(),
        "something was sent to an account's folders: {carried:?}"
    );
    Ok(())
}

fn an_old_reading_holds(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let monday = now + 3 * 24 * 3600;
    read_pool(&world, Strategy::FillFirst, &["work-1"]);
    reads(
        &world,
        "work-1",
        now,
        vec![window("7-day", 9_500, Some(monday))],
    );
    let id = fix_in(&world, None, "one")?;
    waits_on_the_pool(&world, &id, Some(monday))?;
    world.host.advance(3600);
    world.engine().settle(None);
    waits_on_the_pool(&world, &id, Some(monday))?;
    world.host.advance(monday - world.host.now());
    world.engine().settle(None);
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-1"),
        "the start once Monday passed"
    );
    Ok(())
}

fn a_window_with_no_reset(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    read_pool(&world, Strategy::FillFirst, &["work-1"]);
    reads(&world, "work-1", now, vec![window("weekly", 9_500, None)]);
    let id = fix_in(&world, None, "one")?;
    let stale = now + flume_core::FRESH;
    waits_on_the_pool(&world, &id, Some(stale))?;
    world.host.advance(stale - 1 - world.host.now());
    world.engine().settle(None);
    waits_on_the_pool(&world, &id, Some(stale))?;
    world.host.advance(1);
    world.engine().settle(None);
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-1"),
        "the start once the reading is fifteen minutes old"
    );
    Ok(())
}

fn under_least_busy(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    read_pool(&world, Strategy::LeastBusy, &["work-1", "work-2"]);
    reads(
        &world,
        "work-1",
        now,
        vec![window("5-hour", 9_100, Some(now + 3600))],
    );
    for name in ["one", "two", "three"] {
        let id = fix_in(&world, None, name)?;
        ensure_eq!(
            account_of(&world, &id, "code"),
            on("work", "work-2"),
            format!("{name}'s account")
        );
    }
    let pool = host(&world)?
        .pools
        .into_iter()
        .find(|pool| pool.name == "work")
        .ok_or("status gives no pool work")?;
    let running: Vec<(String, u32)> = pool
        .accounts
        .into_iter()
        .map(|account| (account.name, account.running))
        .collect();
    ensure_eq!(
        running,
        vec![("work-1".to_string(), 0), ("work-2".to_string(), 3)],
        "the agents running on each account"
    );
    Ok(())
}

fn a_threshold_the_pool_states(_: &()) -> Outcome {
    for (threshold, under, at) in [(100, 9_900, 10_000), (50, 4_999, 5_000)] {
        let world = World::new();
        let now = world.host.now();
        pool_at(
            &world,
            "work",
            Strategy::FillFirst,
            Some(threshold),
            vec![account("work-1", None), account("work-2", None)],
        );
        let resets = Some(now + 3600);
        reads(&world, "work-1", now, vec![window("5-hour", under, resets)]);
        let first = fix_in(&world, None, "one")?;
        ensure_eq!(
            account_of(&world, &first, "code"),
            on("work", "work-1"),
            format!(
                "the first start, work-1 {under} hundredths used under a threshold of {threshold}"
            )
        );
        reads(&world, "work-1", now, vec![window("5-hour", at, resets)]);
        let second = fix_in(&world, None, "two")?;
        ensure_eq!(
            account_of(&world, &second, "code"),
            on("work", "work-2"),
            format!(
                "the second start, work-1 {at} hundredths used under a threshold of {threshold}"
            )
        );
    }
    Ok(())
}

fn a_pool_stating_no_threshold(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        None,
        vec![account("work-1", None), account("work-2", None)],
    );
    let resets = Some(now + 3600);
    reads(&world, "work-1", now, vec![window("5-hour", 9_900, resets)]);
    let first = fix_in(&world, None, "one")?;
    ensure_eq!(
        account_of(&world, &first, "code"),
        on("work", "work-1"),
        "the first start, work-1 at 99% on a pool stating no threshold"
    );
    reads(
        &world,
        "work-1",
        now,
        vec![window("5-hour", 10_000, resets)],
    );
    let second = fix_in(&world, None, "two")?;
    ensure_eq!(
        account_of(&world, &second, "code"),
        on("work", "work-2"),
        "the second start, work-1 at 100% on a pool stating no threshold"
    );
    let json = serde_json::to_value(host(&world)?).map_err(|error| error.to_string())?;
    ensure_eq!(
        json["pools"][0]["threshold"],
        serde_json::json!(100),
        "the threshold status gives a pool stating none"
    );
    Ok(())
}

/// The stage of `id` waits on the pool `work` with `until` its soonest
/// time an hour on and a day on, and starts on work-1 once `until`
/// passes.
fn held_until(world: &World, id: &PlaceId, until: Seconds) -> Outcome {
    waits_on_the_pool(world, id, Some(until))?;
    for later in [3600, 24 * 3600] {
        world.host.advance(later);
        world.engine().settle(None);
        waits_on_the_pool(world, id, Some(until))?;
    }
    world.host.advance(until - 1 - world.host.now());
    world.engine().settle(None);
    waits_on_the_pool(world, id, Some(until))?;
    world.host.advance(1);
    world.engine().settle(None);
    ensure_eq!(
        account_of(world, id, "code"),
        on("work", "work-1"),
        "the start once the reset passed"
    );
    Ok(())
}

fn a_seat_past_its_threshold_takes_no_start_before_its_reset(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let monday = now + 3 * 24 * 3600;
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        Some(90),
        vec![account("work-1", None)],
    );
    reads(
        &world,
        "work-1",
        now,
        vec![window("seven_day", 9_100, Some(monday))],
    );
    let one = fix_in(&world, None, "one")?;
    held_until(&world, &one, monday)
}

fn a_spent_seat_takes_no_start_before_its_reset(_: &()) -> Outcome {
    let world = World::new();
    let monday = world.host.now() + 3 * 24 * 3600;
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        None,
        vec![account("work-1", None)],
    );
    spent(&world, "work", "work-1", monday);
    let one = fix_in(&world, None, "one")?;
    held_until(&world, &one, monday)
}

fn a_spent_seat_with_no_reset_keeps_its_hourly_one_start(_: &()) -> Outcome {
    let world = World::new();
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        None,
        vec![account("work-1", None)],
    );
    let one = begun_fix(&world, "one")?;
    let marked = world.host.now();
    stops_at_limit(&world, "one", 1, None);
    world.settle(&one);
    ensure_eq!(
        spent_until(&world, "work", "work-1").map(|spent| (spent.until, spent.unread)),
        Some((marked + 3600, true)),
        "work-1 spent for the hour, no reset read"
    );
    waits_on_the_pool(&world, &one, Some(marked + 3600))?;
    world.host.advance(3600 - 1);
    world.engine().settle(None);
    waits_on_the_pool(&world, &one, Some(marked + 3600))?;
    world.host.advance(1);
    world.engine().settle(None);
    ensure_eq!(
        account_of(&world, &one, "code"),
        on("work", "work-1"),
        "the one start once the hour passed"
    );
    let again = world.host.now();
    stops_at_limit(&world, "one", 2, None);
    world.settle(&one);
    ensure_eq!(
        spent_until(&world, "work", "work-1").map(|spent| (
            spent.until,
            spent.recorded_at,
            spent.unread
        )),
        Some((again + 3600, again, true)),
        "work-1 spent for the next hour by that start's record"
    );
    waits_on_the_pool(&world, &one, Some(again + 3600))
}

/// A pool `work` of threshold 90, its work-1's reading taken twenty
/// minutes ago giving its `seven_day` window 91% used, resetting Monday,
/// and its work-2 marked spent until Monday now: the world, now, and
/// Monday.
pub fn a_held_seat_and_a_spent_one() -> Result<(World, Seconds, Seconds), String> {
    let world = World::new();
    let now = world.host.now();
    let monday = now + 3 * 24 * 3600;
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        Some(90),
        vec![account("work-1", None), account("work-2", None)],
    );
    reads(
        &world,
        "work-1",
        now - 20 * 60,
        vec![window("seven_day", 9_100, Some(monday))],
    );
    spent(&world, "work", "work-2", monday);
    Ok((world, now, monday))
}

fn status_gives_a_holds_age_and_its_end(_: &()) -> Outcome {
    let (world, _, monday) = a_held_seat_and_a_spent_one()?;
    let accounts = |world: &World| -> Result<serde_json::Value, String> {
        let json = serde_json::to_value(host(world)?).map_err(|error| error.to_string())?;
        Ok(json["pools"][0]["accounts"].clone())
    };
    for (age, when) in [(20 * 60, "at first"), (80 * 60, "an hour on")] {
        let held = accounts(&world)?;
        ensure_eq!(
            (&held[0]["reading"]["age"], &held[0]["past"]),
            (
                &serde_json::json!(age),
                &serde_json::json!({"window": "seven_day", "until": monday})
            ),
            format!("work-1's reading's age and what holds it past its threshold, {when}")
        );
        ensure_eq!(
            (
                &held[1]["spent_until"],
                held[1].get("spent_due"),
                held[0].get("tried_at")
            ),
            (&serde_json::json!(monday), None, None),
            format!("work-2's spent time, and no one start, {when}")
        );
        world.host.advance(3600);
    }
    Ok(())
}

/// The path an account's `usage` names, as the fake host's login
/// environment reads it: under its home, `/home/user`.
pub const USAGE: &str = "~/usage/work-1.json";

/// [`USAGE`] read against the fake host's login environment.
pub const USAGE_PATH: &str = "/home/user/usage/work-1.json";

/// work-1 of `work`, whose `usage` names [`USAGE`].
pub fn read_by_the_host() -> Account {
    Account {
        usage: Some(USAGE.into()),
        ..account("work-1", None)
    }
}

/// The host's reading at [`USAGE_PATH`] read at `read_at` of `windows`.
pub fn host_reads(world: &World, read_at: Seconds, windows: Vec<UsageWindow>) {
    world
        .host
        .set_usage(USAGE_PATH, Ok(HostUsage { read_at, windows }));
}

fn the_hosts_reading_newer_than_a_sessions(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let monday = now + 3 * 24 * 3600;
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        Some(90),
        vec![read_by_the_host(), account("work-2", None)],
    );
    reads(
        &world,
        "work-1",
        now - 20 * 60,
        vec![window("seven_day", 9_100, Some(monday))],
    );
    host_reads(
        &world,
        now - 30 * 60,
        vec![window("7-day", 3_000, Some(monday))],
    );
    let one = fix_in(&world, None, "one")?;
    ensure_eq!(
        account_of(&world, &one, "code"),
        on("work", "work-2"),
        "the start while the host's reading is older than the session's"
    );
    host_reads(&world, now, vec![window("7-day", 3_000, Some(monday))]);
    let two = fix_in(&world, None, "two")?;
    ensure_eq!(
        account_of(&world, &two, "code"),
        on("work", "work-1"),
        "the start once the host's reading is newer"
    );
    let status = account_status(&world, "work-1")?;
    ensure_eq!(
        (status.reading, status.usage_unread, status.past),
        (
            Some(ReadingStatus::Read {
                read_at: now,
                age: 0,
                agent: String::new(),
                session: None,
                host: true,
                fresh: true,
                windows: vec![flume_core::WindowStatus {
                    name: "7-day".into(),
                    used: 3_000,
                    resets_at: Some(monday),
                    reset: false,
                    past: false,
                }],
            }),
            None,
            None
        ),
        "work-1's reading in status"
    );
    let (_, document) = account_document_of(&world, "work-1").ok_or("no document of work-1")?;
    ensure_eq!(
        document.reading.map(|reading| reading.agent),
        Some(READER.to_string()),
        "work-1's document keeps the session's reading"
    );
    let asked = world.host.log.of("usage");
    ensure!(
        !asked.is_empty()
            && asked
                .iter()
                .all(|line| line == &format!("usage {USAGE_PATH}")),
        "the host's reading asked: {asked:?}"
    );
    Ok(())
}

/// The move of the intent of the place `id` for `agent`, as its status
/// gives it.
fn intent_move(world: &World, id: &PlaceId) -> Result<AccountMove, String> {
    world
        .status(id)?
        .moves
        .into_iter()
        .map(|status| status.moved)
        .find(|moved| {
            moved.on
                == MoveOn::Intent {
                    program: Some("agent".into()),
                }
        })
        .ok_or_else(|| format!("status of {id} gives no move of the intent"))
}

fn a_full_week_the_host_reads(_: &()) -> Outcome {
    let world = World::new();
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        None,
        vec![read_by_the_host(), account("work-2", None)],
    );
    let first = fix_of(&world, None, "a", Some("the-surfaces"))?;
    ensure_eq!(
        chosen(&world, &first, "code"),
        by("work-1", AccountFrom::Strategy),
        "the intent's first start, work-1 with no reading"
    );
    world.host.advance(600);
    let now = world.host.now();
    let reset = now + 4 * 24 * 3600;
    host_reads(
        &world,
        now - 300,
        vec![window("7-day", 10_000, Some(reset))],
    );
    reads(
        &world,
        "work-1",
        now - 60,
        vec![window("five_hour", 1_000, Some(now + 3600))],
    );
    let next = fix_of(&world, None, "b", Some("the-surfaces"))?;
    ensure_eq!(
        chosen(&world, &next, "code"),
        by("work-2", AccountFrom::Strategy),
        "the intent's next start, its affinity work-1 full by the host's reading"
    );
    let moved = intent_move(&world, &next)?;
    ensure_eq!(
        (
            moved.from.as_str(),
            moved.to.as_str(),
            moved.why,
            moved.window.as_deref(),
            moved.until
        ),
        (
            "work-1",
            "work-2",
            MoveWhy::Threshold,
            Some("7-day"),
            Some(reset)
        ),
        "the intent's move off work-1"
    );
    let fresh = fix_of(&world, None, "c", Some("another"))?;
    ensure_eq!(
        chosen(&world, &fresh, "code"),
        by("work-2", AccountFrom::Strategy),
        "a new intent's start, fill-first's first account full by the host's reading"
    );
    let status = account_status(&world, "work-1")?;
    ensure_eq!(
        (
            status.past,
            matches!(
                status.reading,
                Some(ReadingStatus::Read { host: false, ref agent, .. }) if agent == READER
            )
        ),
        (
            Some(Past {
                window: "7-day".into(),
                until: reset,
            }),
            true
        ),
        "work-1 in status: its reading the session's, past its threshold by the host's"
    );
    reads(
        &world,
        "work-1",
        now,
        vec![window("seven_day", 3_000, Some(reset + 600))],
    );
    let later = fix_of(&world, None, "d", Some("a-third"))?;
    ensure_eq!(
        account_of(&world, &later, "code"),
        on("work", "work-1"),
        "a start once a newer report gives that window under the threshold"
    );
    Ok(())
}

fn no_reset_in_the_words_and_the_hosts_reading(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let monday = now + 3 * 24 * 3600;
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        None,
        vec![read_by_the_host()],
    );
    let one = begun_fix(&world, "one")?;
    host_reads(
        &world,
        now,
        vec![
            window("7-day", 10_000, Some(monday)),
            window("5-hour", 4_000, Some(now + 3600)),
        ],
    );
    stops_at_limit(&world, "one", 1, None);
    world.settle(&one);
    ensure_eq!(
        spent_until(&world, "work", "work-1").map(|spent| (
            spent.until,
            spent.unread,
            spent.window
        )),
        Some((monday, false, Some("7-day".to_string()))),
        "work-1 spent until its reading's reset, naming the window, no hour"
    );
    let status = account_status(&world, "work-1")?;
    ensure_eq!(
        (status.spent_until, status.spent_unread, status.spent_window),
        (
            Some(monday),
            None,
            Some(SpentWindow {
                window: "7-day".into(),
                words: "a usage limit this test writes".into(),
            })
        ),
        "work-1's spent time in status, with the source that held it"
    );
    held_until(&world, &one, monday)
}

fn a_weekly_limit_at_the_first_turn_and_no_state_read(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    world.agent.carry_to(
        &home("work-2"),
        Carry::No {
            why: UNREACHED.into(),
        },
    );
    let id = begun_fix(&world, "one")?;
    let spent_agent = stops_at_limit(&world, "one", 1, Some(world.host.now() + 4 * 24 * 3600));
    world.terminal.set_state(&spent_agent, AgentState::Unknown);
    let at = world.host.now();
    world.settle(&id);
    ensure_eq!(
        world.terminal.log.of("close"),
        vec![format!("close {spent_agent}")],
        "the agents ended at the next settle"
    );
    let held = world.held(&id).ok_or("no held state")?;
    let start = held.stages[0].start.clone().ok_or("no start")?;
    ensure_eq!(
        (
            start.n,
            start.account.map(|account| (account.pool, account.name))
        ),
        (2, on("work", "work-2")),
        "code's start after the limit"
    );
    let words = start.words.unwrap_or_default();
    ensure!(
        words.contains("usage limit"),
        "flume's words do not say why the stage started again: {words}"
    );
    ensure!(
        world.agent.log.of("command").last() == Some(&format!("command {}", start.identity)),
        "the fresh start's agent was not opened: {:?}",
        world.agent.log.of("command")
    );
    let status = world.status(&id)?;
    ensure!(
        status.waiting_on.is_none(),
        "the place waits on its caller: {:?}",
        status.waiting_on
    );
    let stage_move = status
        .moves
        .iter()
        .find(|moved| {
            moved.moved.on
                == MoveOn::Stage {
                    stage: "code".into(),
                }
        })
        .ok_or("status gives no move of code")?;
    ensure_eq!(
        (
            stage_move.moved.from.as_str(),
            stage_move.moved.to.as_str(),
            stage_move.moved.why,
            stage_move.moved.at
        ),
        ("work-1", "work-2", MoveWhy::Spent, at),
        "code's move"
    );
    Ok(())
}

fn every_account_full(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    let now = world.host.now();
    let fifteen = now + 2 * 3600;
    let monday = now + 3 * 24 * 3600;
    let id = begun_fix(&world, "one")?;
    spent(&world, "work", "work-2", fifteen);
    reads(
        &world,
        "work-1",
        now,
        vec![window("seven_day", 10_000, Some(monday))],
    );
    let spent_agent = stops_at_limit(&world, "one", 1, None);
    world.terminal.set_state(&spent_agent, AgentState::Unknown);
    world.settle(&id);
    ensure_eq!(
        world.terminal.log.of("close"),
        vec![format!("close {spent_agent}")],
        "the agents ended at the next settle"
    );
    ensure_eq!(
        spent_until(&world, "work", "work-1").map(|spent| (spent.until, spent.window)),
        Some((monday, Some("seven_day".to_string()))),
        "work-1 spent until its reading's reset"
    );
    waits_on_the_pool(&world, &id, Some(fifteen))?;
    world.host.advance(fifteen - world.host.now());
    world.engine().settle(None);
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-2"),
        "code's start once 15:00 passed"
    );
    Ok(())
}

fn working_though_its_record_names_a_limit(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    let id = begun_fix(&world, "one")?;
    let working = stops_at_limit(&world, "one", 1, Some(world.host.now() + 3600));
    world.terminal.set_state(&working, AgentState::Working);
    world.settle(&id);
    ensure!(
        spent_until(&world, "work", "work-1").is_some(),
        "work-1 is not recorded spent"
    );
    ensure_eq!(
        (
            world.terminal.log.count("close"),
            account_of(&world, &id, "code"),
            world.stage_state(&id, "code")
        ),
        (0, on("work", "work-1"), Some(StageState::Begun)),
        "the working agent and its stage"
    );
    Ok(())
}

/// A pool `work` of work-1 alone, whose `usage` names [`USAGE`], spent
/// until Monday, and five minutes on the host's reading read then gives
/// its `7-day` window `used`, resetting Monday: the world, now, and
/// Monday.
pub fn a_spent_seat_the_host_reads(used: u32) -> Result<(World, Seconds, Seconds), String> {
    let world = World::new();
    let monday = world.host.now() + 3 * 24 * 3600;
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        None,
        vec![read_by_the_host()],
    );
    spent(&world, "work", "work-1", monday);
    world.host.advance(300);
    let now = world.host.now();
    host_reads(&world, now, vec![window("7-day", used, Some(monday))]);
    Ok((world, now, monday))
}

fn a_hand_reset_the_host_reads_ends_a_spent_pause(_: &()) -> Outcome {
    let (world, _, monday) = a_spent_seat_the_host_reads(10_000)?;
    let one = fix_in(&world, None, "one")?;
    waits_on_the_pool(&world, &one, Some(monday))?;
    world.host.advance(300);
    host_reads(
        &world,
        world.host.now(),
        vec![window("7-day", 0, Some(monday))],
    );
    world.engine().settle(None);
    ensure_eq!(
        account_of(&world, &one, "code"),
        on("work", "work-1"),
        "the start once the host read the window reset by hand"
    );
    ensure_eq!(
        account_status(&world, "work-1")?.spent_until,
        None,
        "work-1's spent time in status"
    );
    world.host.advance(60);
    let again = world.host.now();
    stops_at_limit(&world, "one", 1, Some(monday));
    world.settle(&one);
    ensure_eq!(
        spent_until(&world, "work", "work-1").map(|spent| (
            spent.until,
            spent.recorded_at,
            spent.again
        )),
        Some((monday, again, true)),
        "work-1 marked again by that start's record"
    );
    world.host.advance(300);
    host_reads(
        &world,
        world.host.now(),
        vec![window("7-day", 0, Some(monday))],
    );
    let two = fix_in(&world, None, "two")?;
    waits_on_the_pool(&world, &two, Some(monday))
}

fn a_host_reading_of_another_window_leaves_the_pause(_: &()) -> Outcome {
    let world = World::new();
    let marked = world.host.now();
    let monday = marked + 3 * 24 * 3600;
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        None,
        vec![read_by_the_host()],
    );
    spent(&world, "work", "work-1", monday);
    host_reads(&world, marked, vec![window("7-day", 0, Some(monday))]);
    let one = fix_in(&world, None, "one")?;
    waits_on_the_pool(&world, &one, Some(monday))?;
    world.host.advance(300);
    host_reads(
        &world,
        world.host.now(),
        vec![window("5-hour", 0, Some(marked + 4 * 3600))],
    );
    world.engine().settle(None);
    waits_on_the_pool(&world, &one, Some(monday))
}

fn a_hosts_reading_not_read(_: &()) -> Outcome {
    let world = World::new();
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        None,
        vec![
            read_by_the_host(),
            Account {
                usage: Some("$USAGE_HOME/work-2.json".into()),
                ..account("work-2", None)
            },
        ],
    );
    let id = fix_in(&world, None, "one")?;
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-1"),
        "the start on work-1, which has no reading"
    );
    let unread = |name: &str| -> Result<(Option<ReadingStatus>, Option<String>), String> {
        let status = account_status(&world, name)?;
        Ok((status.reading, status.usage_unread))
    };
    let none = Some(ReadingStatus::Unread {
        unread: flume_core::NONE_REPORTED.into(),
    });
    ensure_eq!(
        unread("work-1")?,
        (none.clone(), Some("the file is missing".to_string())),
        "work-1's reading and why the host's was not read"
    );
    ensure_eq!(
        unread("work-2")?,
        (
            none,
            Some(
                "its usage names $USAGE_HOME, which the host user's login environment lacks"
                    .to_string()
            )
        ),
        "work-2's reading and why the host's was not read"
    );
    let json = serde_json::to_string(&host(&world)?).map_err(|error| error.to_string())?;
    ensure!(
        !json.contains("usage/work-1"),
        "status names the path: {json}"
    );
    Ok(())
}

fn s88_every_account_past_its_threshold_or_spent(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let quarter_to = now + 45 * 60;
    let monday = now + 3 * 24 * 3600;
    read_pool(&world, Strategy::MostLeft, &["work-1", "work-2"]);
    reads(
        &world,
        "work-1",
        now,
        vec![window("7-day", 9_500, Some(monday))],
    );
    reads(
        &world,
        "work-2",
        now,
        vec![window("5-hour", 5_000, Some(now + 4 * 3600))],
    );
    spent(&world, "work", "work-2", quarter_to);
    let id = fix_in(&world, None, "one")?;
    waits_on_the_pool(&world, &id, Some(quarter_to))?;
    world.host.advance(30 * 60);
    reads(
        &world,
        "work-2",
        world.host.now(),
        vec![window("5-hour", 1_000, Some(now + 4 * 3600))],
    );
    world.engine().settle(None);
    waits_on_the_pool(&world, &id, Some(quarter_to))?;
    world.host.advance(quarter_to + 1 - world.host.now());
    world.engine().settle(None);
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-2"),
        "the start at the first settle after 13:45"
    );
    Ok(())
}

fn a_reading_under_the_threshold_while_spent(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let fifteen = now + 2 * 3600;
    read_pool(&world, Strategy::FillFirst, &["work-2"]);
    spent(&world, "work", "work-2", fifteen);
    world.host.advance(30 * 60);
    reads(
        &world,
        "work-2",
        world.host.now(),
        vec![window("5-hour", 1_000, Some(now + 4 * 3600))],
    );
    let id = fix_in(&world, None, "one")?;
    waits_on_the_pool(&world, &id, Some(fifteen))?;
    world.host.advance(fifteen - 1 - world.host.now());
    world.engine().settle(None);
    waits_on_the_pool(&world, &id, Some(fifteen))?;
    world.host.advance(1);
    world.engine().settle(None);
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-2"),
        "the start once work-2's reset passed"
    );
    Ok(())
}

fn a_reading_at_its_limit(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    read_pool(&world, Strategy::FillFirst, &["work-1", "work-2"]);
    reads(
        &world,
        "work-1",
        now,
        vec![window("5-hour", 10_000, Some(now + 3600))],
    );
    let id = fix_in(&world, None, "one")?;
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-2"),
        "the start, work-1 at its limit by its reading"
    );
    ensure_eq!(
        spent_until(&world, "work", "work-1"),
        None,
        "work-1's spent time"
    );
    Ok(())
}

/// The window of a reading leaving `left` hundredths, resetting an hour
/// after `now`.
fn leaving(now: Seconds, left: u32) -> Vec<UsageWindow> {
    vec![window("5-hour", 10_000 - left, Some(now + 3600))]
}

fn a_fresh_reading(_: &()) -> Outcome {
    for (other, expected) in [(1_900, "work-1"), (2_100, "work-2")] {
        let world = World::new();
        let now = world.host.now();
        read_pool(&world, Strategy::MostLeft, &["work-2", "work-1"]);
        reads(
            &world,
            "work-1",
            now - 120,
            vec![
                window("5-hour", 4_000, Some(now + 3600)),
                window("7-day", 8_000, Some(now + 3 * 24 * 3600)),
            ],
        );
        reads(&world, "work-2", now - 120, leaving(now, other));
        let id = fix_in(&world, None, "one")?;
        ensure_eq!(
            account_of(&world, &id, "code"),
            on("work", expected),
            format!("the start, work-2 leaving {other} hundredths")
        );
    }
    Ok(())
}

fn a_stale_reading(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    pool_at(
        &world,
        "work",
        Strategy::MostLeft,
        None,
        vec![
            account("work-1", None),
            account("work-2", None),
            account("work-3", Some(1)),
        ],
    );
    reads(&world, "work-1", now - 20 * 60, leaving(now, 9_000));
    reads(&world, "work-3", now - 120, leaving(now, 1_500));
    for (name, expected) in [("one", "work-3"), ("two", "work-1"), ("three", "work-2")] {
        let id = fix_in(&world, None, name)?;
        ensure_eq!(
            account_of(&world, &id, "code"),
            on("work", expected),
            format!("{name}'s account")
        );
    }
    Ok(())
}

fn s86_four_places_of_four_intents(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    pool_at(
        &world,
        "work",
        Strategy::MostLeft,
        None,
        vec![
            account("work-1", None),
            account("work-2", None),
            account("work-3", None),
        ],
    );
    let work_1 = |read_at| {
        reads(
            &world,
            "work-1",
            read_at,
            vec![
                window("5-hour", 4_000, Some(now + 5 * 3600)),
                window("7-day", 8_000, Some(now + 3 * 24 * 3600)),
            ],
        );
    };
    work_1(now - 120);
    reads(
        &world,
        "work-2",
        now - 120,
        vec![
            window("5-hour", 6_000, Some(now + 5 * 3600)),
            window("7-day", 3_000, Some(now + 3 * 24 * 3600)),
        ],
    );
    let first = fix_in(&world, None, "one")?;
    let second = fix_in(&world, None, "two")?;
    for (id, name) in [(&first, "the first"), (&second, "the second")] {
        ensure_eq!(
            chosen(&world, id, "code"),
            by("work-2", AccountFrom::Strategy),
            format!("{name} place's account")
        );
    }
    world.host.advance(18 * 60);
    work_1(world.host.now());
    let third = fix_in(&world, None, "three")?;
    ensure_eq!(
        account_of(&world, &third, "code"),
        on("work", "work-1"),
        "the third, work-2's reading twenty minutes old"
    );
    spent(&world, "work", "work-1", world.host.now() + 3600);
    let fourth = fix_in(&world, None, "four")?;
    ensure_eq!(
        account_of(&world, &fourth, "code"),
        on("work", "work-3"),
        "the fourth, work-1 spent"
    );
    for id in [&first, &second, &third, &fourth] {
        ensure_eq!(
            world.held(id).map(|held| held.moves),
            Some(vec![]),
            format!("{id}'s moves")
        );
    }
    Ok(())
}

fn most_left_with_no_reading_anywhere(_: &()) -> Outcome {
    let world = World::new();
    read_pool(&world, Strategy::MostLeft, &["work-1", "work-2"]);
    for (name, expected) in [("one", "work-1"), ("two", "work-2"), ("three", "work-1")] {
        let id = fix_in(&world, None, name)?;
        ensure_eq!(
            account_of(&world, &id, "code"),
            on("work", expected),
            format!("{name}'s account")
        );
    }
    Ok(())
}

fn most_left_after_the_affinity(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    read_pool(&world, Strategy::MostLeft, &["work-1", "work-2"]);
    reads(&world, "work-1", now, leaving(now, 9_000));
    reads(&world, "work-2", now, leaving(now, 5_000));
    let first = fix_of(&world, None, "a", Some("the-surfaces"))?;
    ensure_eq!(
        chosen(&world, &first, "code"),
        by("work-1", AccountFrom::Strategy),
        "the intent's first start"
    );
    reads(&world, "work-2", now, leaving(now, 9_500));
    let next = fix_of(&world, None, "b", Some("the-surfaces"))?;
    ensure_eq!(
        chosen(&world, &next, "code"),
        by("work-1", AccountFrom::Affinity),
        "the intent's next start, work-2 leaving more"
    );
    ensure_eq!(
        world.held(&next).map(|held| held.moves),
        Some(vec![]),
        "the next start's moves"
    );
    let other = fix_in(&world, None, "c")?;
    ensure_eq!(
        account_of(&world, &other, "code"),
        on("work", "work-2"),
        "a place of another intent"
    );
    Ok(())
}

fn a_stage_moved_off_a_threshold(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let monday = now + 3 * 24 * 3600;
    read_pool(&world, Strategy::FillFirst, &["work-1", "work-2"]);
    let id = begun_fix(&world, "one")?;
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-1"),
        "the first start"
    );
    let first = World::identity("fix", "one", "code", 1);
    let secret = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?
        .secret;
    let asked = world.engine.needs(
        &first.to_string(),
        &secret.0,
        "which file?",
        StopKind::NeedsAnswer,
    );
    ensure!(asked.refusal().is_none(), "the stop-short: {asked:?}");
    reads(
        &world,
        "work-1",
        now,
        vec![
            window("5-hour", 9_300, Some(now + 3600)),
            window("7-day", 9_100, Some(monday)),
        ],
    );
    let at = world.host.now();
    // The asking agent stopped, so the retry starts a fresh agent rather
    // than answering its session.
    ensure!(
        world.engine().stop(&id, false).refusal().is_none(),
        "the stop of the asking agent was refused"
    );
    let retried = world.engine().retry(
        &id,
        Retry::Stage("code".into()),
        Some("fix.rs".into()),
        false,
    );
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-2"),
        "the start after work-1 passed its threshold"
    );
    let moves: Vec<AccountMove> = world
        .status(&id)?
        .moves
        .into_iter()
        .map(|status| status.moved)
        .collect();
    let off = |on: MoveOn| AccountMove {
        on,
        from: "work-1".into(),
        to: "work-2".into(),
        why: MoveWhy::Threshold,
        at,
        carried: None,
        window: Some("7-day".into()),
        until: Some(monday),
    };
    ensure_eq!(
        moves,
        vec![
            off(MoveOn::Stage {
                stage: "code".into()
            }),
            off(MoveOn::Intent {
                program: Some("agent".into())
            })
        ],
        "the moves, the window that holds work-1 latest named"
    );
    Ok(())
}

/// The account the talk stage of the place `id` last started under, and
/// what chose it.
fn talk_account(world: &World, id: &PlaceId) -> Option<(String, AccountFrom)> {
    chosen(world, id, "talk")
}

/// The fake agent carries a lost start's conversation to the account at
/// `name`'s home with the session `s-1`.
fn carries_to(world: &World, name: &str) {
    world.agent.carry_to(
        &home(name),
        Carry::Yes {
            session: "s-1".into(),
        },
    );
}

/// The session talk's start 2 resumes, from its record.
fn talk_resumes(world: &World, id: &PlaceId) -> Option<String> {
    world
        .held(id)?
        .stages
        .into_iter()
        .find(|stage| stage.name == "talk")?
        .start
        .filter(|start| start.n == 2)?
        .start_record
        .session
}

fn the_lost_starts_account_while_the_intent_keeps_another(_: &()) -> Outcome {
    let world = World::new();
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account_at_home("work-2"), account_at_home("work-1")],
    );
    world.host.set_host_pool(Some("work"));
    carries_to(&world, "work-2");
    let id = talking(&world)?;
    ensure_eq!(
        talk_account(&world, &id),
        by("work-2", AccountFrom::Strategy),
        "talk's first account"
    );
    let intent = intent_of(&world, &id)?;
    let mut kept_now = affinity(&world, &intent).ok_or("the intent keeps no affinity")?;
    kept_now.accounts.insert(
        "agent".into(),
        AffinityAccount {
            pool: "work".into(),
            account: "work-1".into(),
        },
    );
    world.store.put_host(
        &HostKey::Intent {
            digest: intent.digest().to_string(),
        },
        HostDocument::Intent(kept_now),
    );
    lost_with_host(&world, &id)?;
    retry_talk(&world, &id, None, false)?;
    ensure_eq!(
        (
            talk_account(&world, &id),
            talk_resumes(&world, &id),
            kept(&world, &intent, "agent")
        ),
        (
            by("work-2", AccountFrom::Conversation),
            Some("s-1".into()),
            on("work", "work-1")
        ),
        "talk's account after the retry, the session it resumes and the intent's affinity"
    );
    ensure_eq!(
        (
            world.held(&id).ok_or("no held state")?.moves,
            affinity(&world, &intent).map(|kept| kept.moves.len())
        ),
        (vec![], Some(0)),
        "the place's moves and the intent's"
    );
    Ok(())
}

fn the_lost_starts_account_spent(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    carries_to(&world, "work-2");
    let id = talking(&world)?;
    lost_with_host(&world, &id)?;
    spent(&world, "work", "work-1", world.host.now() + 2 * 3600);
    retry_talk(&world, &id, None, false)?;
    ensure_eq!(
        (talk_account(&world, &id), talk_resumes(&world, &id)),
        (by("work-2", AccountFrom::Strategy), Some("s-1".into())),
        "talk's account after the retry and the session it resumes"
    );
    let moved: Vec<(String, String, MoveWhy, Option<bool>)> = world
        .held(&id)
        .ok_or("no held state")?
        .moves
        .into_iter()
        .filter(|moved| {
            moved.on
                == MoveOn::Stage {
                    stage: "talk".into(),
                }
        })
        .map(|moved| (moved.from, moved.to, moved.why, moved.carried))
        .collect();
    ensure_eq!(
        moved,
        vec![(
            "work-1".to_string(),
            "work-2".to_string(),
            MoveWhy::Spent,
            Some(true)
        )],
        "talk's moves"
    );
    Ok(())
}

fn the_lost_starts_account_gone_from_the_pool(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    carries_to(&world, "work-2");
    let id = talking(&world)?;
    lost_with_host(&world, &id)?;
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account_at_home("work-2")],
    );
    retry_talk(&world, &id, None, false)?;
    ensure_eq!(
        (talk_account(&world, &id), talk_resumes(&world, &id)),
        (by("work-2", AccountFrom::Strategy), Some("s-1".into())),
        "talk's account after the retry and the session it resumes"
    );
    ensure_eq!(
        world.agent.log.of("carry"),
        vec![format!(
            "carry {} in {} to {}: yes s-1",
            talk(1),
            world.store.folder(&id),
            home("work-2")
        )],
        "the carries asked of the profile"
    );
    Ok(())
}

fn every_account_spent_at_a_lost_talks_retry(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    carries_to(&world, "work-1");
    let id = talking(&world)?;
    lost_with_host(&world, &id)?;
    let fifteen = world.host.now() + 2 * 3600;
    spent(&world, "work", "work-1", fifteen);
    spent(&world, "work", "work-2", fifteen + 3600);
    retry_talk(&world, &id, None, false)?;
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::WaitingForRoom),
        "talk while every account of its pool is spent"
    );
    ensure_eq!(
        world.agent.log.count("carry"),
        0,
        "carries asked with no account chosen"
    );
    world.host.advance(2 * 3600);
    world.engine().settle(None);
    ensure_eq!(
        (talk_account(&world, &id), talk_resumes(&world, &id)),
        (by("work-1", AccountFrom::Conversation), Some("s-1".into())),
        "talk's account once work-1's reset passed and the session it resumes"
    );
    Ok(())
}

/// A fake agent of its own bound to `other`, so `agent` and `other`
/// answer apart; the host's own fill-first pool `work` of `accounts`; and
/// the repository's kind `review`, landing nothing, whose one stage,
/// review, names no program, its kind's agents given `agents`.
fn a_pool_of_two_programs(
    world: &World,
    accounts: Vec<Account>,
    agents: Settings,
) -> Arc<FakeAgent> {
    let other = Arc::new(FakeAgent::new(world.terminal.clone()));
    world.resolver.bind_agent("other", other.clone());
    pool(world, "work", Strategy::FillFirst, accounts);
    world.host.set_host_pool(Some("work"));
    let mut review = kind(
        "review",
        false,
        vec![stage("review", Some(Deliverable::Commits), "{{brief}}")],
    );
    review.agents.every_stage = agents;
    world.kinds.set_kinds(REPOSITORY, vec![review]);
    other
}

/// The program the current start of the stage `stage` of the place `id`
/// runs, as held and as status gives where it came from.
fn program_of(world: &World, id: &PlaceId, stage: &str) -> Result<(String, Option<Given>), String> {
    let start = world
        .held(id)
        .ok_or("no held state")?
        .stages
        .into_iter()
        .find(|held| held.name == stage)
        .and_then(|held| held.start)
        .ok_or(format!("{stage} has no start"))?;
    Ok((start.program, start.from.get("program").cloned()))
}

/// The program `program` as an account names it.
fn from_account(program: &str) -> (String, Option<Given>) {
    (
        program.to_string(),
        Some(Given {
            layer: Layer::Account,
            value: program.into(),
            file: None,
        }),
    )
}

/// The account-pools spec's scenario "A mode on a pool of two programs"
///.
fn s71_a_mode_on_a_pool_of_two_programs(_: &()) -> Outcome {
    let world = World::new();
    let other = a_pool_of_two_programs(
        &world,
        vec![account("agent-1", Some(1)), of_other("other-1")],
        Settings {
            mode: Some(ModeSetting::Flume(Mode::Edits)),
            ..Settings::default()
        },
    );
    world.agent.map_mode(Mode::Edits, "edit-files");
    world.agent.own_mode("own-auto");
    other.map_mode(Mode::Edits, "other-edits");
    let edits = Some(Given {
        layer: Layer::Kind,
        value: "edits".into(),
        file: None,
    });
    let first = of_the_surfaces(&world, "review", "a", None)?;
    let second = of_the_surfaces(&world, "review", "b", None)?;
    for (id, name, account, program, value) in [
        (&first, "a", "agent-1", "agent", "edit-files"),
        (&second, "b", "other-1", "other", "other-edits"),
    ] {
        ensure_eq!(
            account_of(&world, id, "review"),
            on("work", account),
            "{name}'s review's account"
        );
        ensure_eq!(
            program_of(&world, id, "review")?,
            from_account(program),
            "{name}'s review's program"
        );
        ensure_eq!(
            super::agent_modes::passed(&world, &World::identity("review", name, "review", 1))?,
            Some(value.to_string()),
            "{name}'s review's mode passed"
        );
        ensure_eq!(
            super::agent_modes::mode_from(&world, id)?,
            edits.clone(),
            "{name}'s review's mode in status"
        );
    }
    world.host.set_settings(
        None,
        "review",
        KindSettings {
            every_stage: Settings {
                mode: Some(ModeSetting::Programs(BTreeMap::from([(
                    "agent".to_string(),
                    "own-auto".to_string(),
                )]))),
                ..Settings::default()
            },
            ..KindSettings::default()
        },
    );
    let third = of_the_surfaces(&world, "review", "c", None)?;
    ensure_eq!(
        world.stage_state(&third, "review"),
        Some(StageState::WaitingForRoom),
        "the third review while agent-1 is full, other-1 unable to run it"
    );
    world.commit("review/a", &["fix.rs"]);
    world.settle(&first);
    world.engine().settle(None);
    ensure!(
        world
            .stage_state(&third, "review")
            .is_some_and(StageState::running),
        "the third review once agent-1 has room: {:?}",
        world.stage_state(&third, "review")
    );
    ensure_eq!(
        account_of(&world, &third, "review"),
        on("work", "agent-1"),
        "the third review's account"
    );
    ensure_eq!(
        super::agent_modes::passed(&world, &World::identity("review", "c", "review", 1))?,
        Some("own-auto".to_string()),
        "the third review's mode passed"
    );
    ensure_eq!(
        super::agent_modes::mode_from(&world, &third)?,
        Some(Given {
            layer: Layer::HostKind,
            value: "{ agent = \"own-auto\" }".into(),
            file: None,
        }),
        "the third review's mode in status"
    );
    Ok(())
}

/// The account-pools spec's scenario "A model only one program takes"
///.
fn a_model_only_one_program_takes(_: &()) -> Outcome {
    let world = World::new();
    let other = a_pool_of_two_programs(
        &world,
        vec![of_other("other-1"), account("agent-1", None)],
        Settings {
            model: Some("large".into()),
            ..Settings::default()
        },
    );
    other.take_no_model();
    let id = of_the_surfaces(&world, "review", "a", None)?;
    ensure_eq!(
        account_of(&world, &id, "review"),
        on("work", "agent-1"),
        "the review's account"
    );
    ensure_eq!(
        program_of(&world, &id, "review")?,
        from_account("agent"),
        "the review's program"
    );
    let command =
        super::agent_settings::opened(&world, &World::identity("review", "a", "review", 1))?;
    ensure!(
        command
            .args
            .windows(2)
            .any(|pair| pair == ["--model", "large"]),
        "the review's model: {:?}",
        command.args
    );
    Ok(())
}

/// The account-pools spec's scenario "A program no profile binds".
fn a_program_no_profile_binds(_: &()) -> Outcome {
    let world = World::new();
    a_pool_of_two_programs(
        &world,
        vec![
            Account {
                program: "nothing-here".into(),
                ..account("nobody-1", None)
            },
            account("agent-1", None),
        ],
        Settings::default(),
    );
    let id = of_the_surfaces(&world, "review", "a", None)?;
    ensure_eq!(
        account_of(&world, &id, "review"),
        on("work", "agent-1"),
        "the review's account"
    );
    ensure_eq!(
        program_of(&world, &id, "review")?,
        from_account("agent"),
        "the review's program"
    );
    Ok(())
}

/// The account-pools spec's scenario "Effort and own settings only one
/// program takes".
fn effort_and_own_settings_only_one_program_takes(_: &()) -> Outcome {
    let world = World::new();
    a_pool_of_two_programs(
        &world,
        vec![of_other("other-1"), account("agent-1", None)],
        Settings {
            effort: Some("high".into()),
            programs: BTreeMap::from([(
                "agent".to_string(),
                ProgramSettings {
                    file: None,
                    settings: BTreeMap::from([("tips".to_string(), serde_json::json!(false))]),
                },
            )]),
            ..Settings::default()
        },
    );
    world.agent.take_efforts(&["high"]);
    world.agent.take_own();
    let id = of_the_surfaces(&world, "review", "a", None)?;
    ensure_eq!(
        account_of(&world, &id, "review"),
        on("work", "agent-1"),
        "the review's account"
    );
    ensure_eq!(
        program_of(&world, &id, "review")?,
        from_account("agent"),
        "the review's program"
    );
    let command =
        super::agent_settings::opened(&world, &World::identity("review", "a", "review", 1))?;
    ensure!(
        command
            .args
            .windows(2)
            .any(|pair| pair == ["--effort", "high"]),
        "the review's effort: {:?}",
        command.args
    );
    let agent = world.status(&id)?.agent.ok_or("no agent")?;
    ensure_eq!(
        agent
            .settings
            .from
            .get("programs.agent.settings.tips")
            .map(|given| given.layer),
        Some(Layer::Kind),
        "the own setting given for agent, passed"
    );
    Ok(())
}

/// The account-pools spec's scenario "No pool".
fn a_stage_naming_no_program_on_no_pool(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_in(&world, None, "one")?;
    ensure!(
        world
            .stage_state(&id, "code")
            .is_some_and(StageState::running),
        "the code did not start: {:?}",
        world.stage_state(&id, "code")
    );
    ensure_eq!(account_of(&world, &id, "code"), None, "the code's account");
    ensure_eq!(
        program_of(&world, &id, "code")?,
        (
            "agent".to_string(),
            Some(Given {
                layer: Layer::Default,
                value: "agent".into(),
                file: None,
            })
        ),
        "the code's program"
    );
    Ok(())
}

/// A fake agent of its own bound to `other`; the host's own fill-first
/// pool `work` of `accounts`; and the repository's kind `pair`, landing
/// nothing, whose code names `other` and whose review names no program,
/// its agent given `review`.
fn a_code_on_other(world: &World, accounts: Vec<Account>, review: Settings) -> Arc<FakeAgent> {
    let other = Arc::new(FakeAgent::new(world.terminal.clone()));
    world.resolver.bind_agent("other", other.clone());
    pool(world, "work", Strategy::FillFirst, accounts);
    world.host.set_host_pool(Some("work"));
    let mut code = stage("code", Some(Deliverable::Commits), "{{brief}}");
    code.agents = vec![Settings {
        program: Some("other".into()),
        ..Settings::default()
    }];
    let mut second = stage("review", Some(Deliverable::Commits), "{{brief}}");
    second.agents = vec![review];
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("pair", false, vec![code, second])]);
    other
}

/// The place `id`'s code delivered on its branch `pair/<name>` and its
/// review started.
fn pairs_code_delivered(world: &World, id: &PlaceId, name: &str) -> Outcome {
    world.commit(&format!("pair/{name}"), &["fix.rs"]);
    world.settle(id);
    ensure!(
        world
            .stage_state(id, "review")
            .is_some_and(StageState::running),
        "{name}'s review did not start: {:?}",
        world.stage_state(id, "review")
    );
    Ok(())
}

/// The intent's affinity as `kept` reads it for `agent` and `other`, its
/// last program and its moves.
type Kept = (
    Option<(String, String)>,
    Option<(String, String)>,
    Option<String>,
    Vec<AccountMove>,
);

fn kept_with_last(world: &World, intent: &IntentKey) -> Result<Kept, String> {
    let held = affinity(world, intent).ok_or("no affinity")?;
    Ok((
        kept(world, intent, "agent"),
        kept(world, intent, "other"),
        held.last,
        held.moves,
    ))
}

/// The account-pools spec's scenario "A stage that names no program keeps
/// to the last program".
fn a_stage_that_names_no_program_keeps_to_the_last_program(_: &()) -> Outcome {
    let world = World::new();
    a_code_on_other(
        &world,
        vec![account("agent-1", None), of_other("other-1")],
        Settings::default(),
    );
    let id = of_the_surfaces(&world, "pair", "a", None)?;
    ensure_eq!(
        chosen(&world, &id, "code"),
        by("other-1", AccountFrom::Strategy),
        "the code"
    );
    pairs_code_delivered(&world, &id, "a")?;
    ensure_eq!(
        chosen(&world, &id, "review"),
        by("other-1", AccountFrom::Affinity),
        "the review"
    );
    ensure_eq!(
        program_of(&world, &id, "review")?,
        from_account("other"),
        "the review's program"
    );
    ensure_eq!(
        world.held(&id).map(|held| held.moves),
        Some(vec![]),
        "the place's moves"
    );
    ensure_eq!(
        kept_with_last(&world, &intent_of(&world, &id)?)?,
        (None, on("work", "other-1"), Some("other".into()), vec![]),
        "the affinity"
    );
    Ok(())
}

/// The account-pools spec's scenario "The last program cannot run the
/// stage".
fn the_last_program_cannot_run_the_stage(_: &()) -> Outcome {
    let world = World::new();
    a_code_on_other(
        &world,
        vec![account("agent-1", None), of_other("other-1")],
        Settings {
            mode: Some(ModeSetting::Programs(BTreeMap::from([(
                "agent".to_string(),
                "edits".to_string(),
            )]))),
            ..Settings::default()
        },
    );
    world.agent.map_mode(Mode::Edits, "edit-files");
    let id = of_the_surfaces(&world, "pair", "a", None)?;
    pairs_code_delivered(&world, &id, "a")?;
    ensure_eq!(
        chosen(&world, &id, "review"),
        by("agent-1", AccountFrom::Strategy),
        "the review"
    );
    ensure_eq!(
        program_of(&world, &id, "review")?,
        from_account("agent"),
        "the review's program"
    );
    ensure_eq!(
        world.held(&id).map(|held| held.moves),
        Some(vec![]),
        "the place's moves"
    );
    ensure_eq!(
        kept_with_last(&world, &intent_of(&world, &id)?)?,
        (
            on("work", "agent-1"),
            on("work", "other-1"),
            Some("agent".into()),
            vec![]
        ),
        "the affinity"
    );
    Ok(())
}

/// The account-pools spec's scenario "The last program's account is
/// spent".
fn the_last_programs_account_is_spent(_: &()) -> Outcome {
    let world = World::new();
    a_code_on_other(
        &world,
        vec![
            account("agent-1", None),
            of_other("other-1"),
            of_other("other-2"),
        ],
        Settings::default(),
    );
    let id = of_the_surfaces(&world, "pair", "a", None)?;
    ensure_eq!(
        chosen(&world, &id, "code"),
        by("other-1", AccountFrom::Strategy),
        "the code"
    );
    let intent = intent_of(&world, &id)?;
    ensure_eq!(
        kept_with_last(&world, &intent)?.2,
        Some("other".to_string()),
        "the last program before other-1 is spent"
    );
    spent(&world, "work", "other-1", world.host.now() + 3600);
    pairs_code_delivered(&world, &id, "a")?;
    ensure_eq!(
        chosen(&world, &id, "review"),
        by("agent-1", AccountFrom::Strategy),
        "the review"
    );
    ensure_eq!(
        world.held(&id).map(|held| held.moves),
        Some(vec![]),
        "the place's moves"
    );
    ensure_eq!(
        kept_with_last(&world, &intent)?,
        (
            on("work", "agent-1"),
            on("work", "other-1"),
            Some("agent".into()),
            vec![]
        ),
        "the affinity"
    );
    Ok(())
}

/// An account like [`of_other`], at its [`home`].
fn of_other_at_home(name: &str) -> Account {
    Account {
        program: "other".into(),
        ..account_at_home(name)
    }
}

/// The account-pools spec's scenario "A spent agent's stage moves to
/// another program".
fn a_spent_agents_stage_moves_to_another_program(_: &()) -> Outcome {
    let world = World::new();
    let other = a_pool_of_two_programs(
        &world,
        vec![of_other_at_home("other-1"), account_at_home("agent-1")],
        Settings::default(),
    );
    let id = of_the_surfaces(&world, "review", "a", None)?;
    ensure_eq!(
        (
            chosen(&world, &id, "review"),
            program_of(&world, &id, "review")?
        ),
        (by("other-1", AccountFrom::Strategy), from_account("other")),
        "the review's first start"
    );
    let spent_agent = World::identity("review", "a", "review", 1);
    other.set_spent(
        &spent_agent,
        Spent::Yes {
            until: Some(world.host.now() + 3600),
            words: "a usage limit this test writes".into(),
        },
    );
    other.set_last_words(&spent_agent, "a usage limit this test writes");
    let at = world.host.now();
    world.settle(&id);
    ensure_eq!(
        world.terminal.log.of("close"),
        vec![format!("close {spent_agent}")],
        "the agents ended"
    );
    let start = world
        .held(&id)
        .ok_or("no held state")?
        .stages
        .into_iter()
        .find(|held| held.name == "review")
        .and_then(|held| held.start)
        .ok_or("review has no start")?;
    ensure_eq!(start.n, 2, "the review's start");
    ensure_eq!(
        (
            chosen(&world, &id, "review"),
            program_of(&world, &id, "review")?
        ),
        (by("agent-1", AccountFrom::Strategy), from_account("agent")),
        "the fresh start"
    );
    let stayed = Some(Conversation {
        from: 1,
        cause: CarryCause::Spent,
        carried: false,
        why: Some(
            "the account chosen, agent-1, runs agent, another program than its conversation's other"
                .into(),
        ),
    });
    ensure_eq!(
        (start.conversation.clone(), start.start_record.session),
        (stayed.clone(), None),
        "the fresh start's conversation and the session it resumes"
    );
    ensure_eq!(
        (other.log.count("carry"), world.agent.log.count("carry")),
        (0, 0),
        "the carries asked of a profile"
    );
    let status = world.status(&id)?;
    let stage_move = status
        .moves
        .iter()
        .find(|moved| {
            moved.moved.on
                == MoveOn::Stage {
                    stage: "review".into(),
                }
        })
        .ok_or("status gives no move of review")?;
    ensure_eq!(
        (
            stage_move.moved.from.as_str(),
            stage_move.moved.to.as_str(),
            stage_move.moved.why,
            stage_move.moved.at,
            stage_move.moved.carried
        ),
        ("other-1", "agent-1", MoveWhy::Spent, at, Some(false)),
        "review's move"
    );
    ensure_eq!(
        status
            .agent
            .as_ref()
            .and_then(|agent| agent.conversation.clone()),
        stayed,
        "the conversation status gives, and why it stayed"
    );
    Ok(())
}

/// The account-pools spec's scenario "A lost conversation's retry".
fn a_lost_conversations_retry(_: &()) -> Outcome {
    let world = World::new();
    let other = a_pool_of_two_programs(
        &world,
        vec![of_other_at_home("other-1"), account_at_home("agent-1")],
        Settings::default(),
    );
    other.set_session(&talk(1), "s-1");
    other.carry_to(
        &home("other-1"),
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    // research's talk names no program.
    let id = talking(&world)?;
    ensure_eq!(
        (talk_account(&world, &id), program_of(&world, &id, "talk")?),
        (by("other-1", AccountFrom::Strategy), from_account("other")),
        "talk's first start"
    );
    // The strategy now takes agent-1 first, so the retry's account is the
    // conversation's.
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account_at_home("agent-1"), of_other_at_home("other-1")],
    );
    let intent = intent_of(&world, &id)?;
    let kept_before = kept_with_last(&world, &intent)?;
    lost_with_host(&world, &id)?;
    retry_talk(&world, &id, None, false)?;
    ensure_eq!(
        (
            talk_account(&world, &id),
            program_of(&world, &id, "talk")?,
            talk_resumes(&world, &id)
        ),
        (
            by("other-1", AccountFrom::Conversation),
            from_account("other"),
            Some("s-1".into())
        ),
        "talk's account after the retry, its program and the session it resumes"
    );
    ensure_eq!(
        (
            world.held(&id).ok_or("no held state")?.moves,
            kept_with_last(&world, &intent)?
        ),
        (vec![], kept_before),
        "the place's moves and the intent's affinity"
    );
    Ok(())
}

/// Settings giving `mode = { agent = "edits" }`, which names no entry for
/// `other`, so `agent` alone can run the stage.
fn edits_for_agent_alone() -> Settings {
    Settings {
        mode: Some(ModeSetting::Programs(BTreeMap::from([(
            "agent".to_string(),
            "edits".to_string(),
        )]))),
        ..Settings::default()
    }
}

/// The refusal names the stage `stage`, which names no program, the pool
/// `work` and `other`, its mode's table naming no entry for `other`.
fn no_program_can_run(refusal: &str, stage: &str) -> Outcome {
    ensure!(
        refusal.contains(&format!("the stage `{stage}` names no program"))
            && refusal.contains("pool `work`")
            && refusal.contains("`other` cannot")
            && refusal.contains("names no entry for `other`"),
        "the refusal does not name {stage}, the pool and other with why: {refusal}"
    );
    Ok(())
}

/// The account-pools spec's scenario "The only account that can run it is
/// spent".
fn the_only_account_that_can_run_it_is_spent(_: &()) -> Outcome {
    let world = World::new();
    a_pool_of_two_programs(
        &world,
        vec![account("agent-1", None), of_other("other-1")],
        edits_for_agent_alone(),
    );
    world.agent.map_mode(Mode::Edits, "edit-files");
    let fifteen = world.host.now() + 40 * 60;
    spent(&world, "work", "agent-1", fifteen);
    let id = of_the_surfaces(&world, "review", "a", None)?;
    ensure_eq!(
        world.stage_state(&id, "review"),
        Some(StageState::WaitingForRoom),
        "the review while agent-1 is spent"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    let host = host(&world)?;
    ensure_eq!(
        host.queue.first().map(|queued| queued.wants.clone()),
        Some(RoomWanted::Pool {
            pool: "work".into(),
            until: Some(fifteen)
        }),
        "what the review waits on"
    );
    world.engine().settle(None);
    ensure_eq!(
        world.stage_state(&id, "review"),
        Some(StageState::WaitingForRoom),
        "the review at the next settle"
    );
    world.host.advance(40 * 60 + 1);
    world.engine().settle(None);
    ensure_eq!(
        account_of(&world, &id, "review"),
        on("work", "agent-1"),
        "the review once agent-1's reset passed"
    );
    Ok(())
}

/// The account-pools spec's scenario "The account that could run it
/// dropped before a later start".
fn the_account_that_could_run_it_dropped(_: &()) -> Outcome {
    let world = World::new();
    a_code_on_other(
        &world,
        vec![account("agent-1", None), of_other("other-1")],
        edits_for_agent_alone(),
    );
    world.agent.map_mode(Mode::Edits, "edit-files");
    let id = of_the_surfaces(&world, "pair", "a", None)?;
    ensure_eq!(
        chosen(&world, &id, "code"),
        by("other-1", AccountFrom::Strategy),
        "the code"
    );
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![of_other("other-1")],
    );
    world.terminal.log.clear();
    world.commit("pair/a", &["fix.rs"]);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "review"),
        Some(StageState::Refused),
        "the review once code delivered"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    let status = world.status(&id)?;
    let refusal = status.stages[1]
        .refused_setting
        .clone()
        .ok_or("no refusal given")?;
    no_program_can_run(&refusal, "review")?;
    let waiting = status.waiting_on.ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage.as_deref(), waiting.why),
        (Act::Retry, Some("review"), Waits::Refused),
        "the move the place waits on"
    );
    ensure!(
        host(&world)?.queue.is_empty(),
        "the refused review is in the queue"
    );
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("agent-1", None), of_other("other-1")],
    );
    let answer = world
        .engine()
        .retry(&id, Retry::Stage("review".into()), None, false);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    ensure_eq!(
        chosen(&world, &id, "review"),
        by("agent-1", AccountFrom::Strategy),
        "the review once the pool holds agent-1 again"
    );
    Ok(())
}

/// The account-pools spec's scenario "A launch no account can run".
fn a_launch_no_account_can_run(_: &()) -> Outcome {
    let world = World::new();
    world.resolver.bind_agent("other", world.agent.clone());
    world.agent.map_mode(Mode::Edits, "edit-files");
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![of_other("other-1")],
    );
    stream_on(&world, "trial", Some("work"), 0);
    let mut code = stage("code", Some(Deliverable::Commits), "{{brief}}");
    code.agents = vec![edits_for_agent_alone()];
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("solo", false, vec![code])]);
    let reason = refused(&world.engine.launch(&Launch {
        stream: Some("trial".into()),
        ..launch("solo", "a", Some("x"))
    }))?;
    no_program_can_run(&reason, "code")?;
    ensure_eq!(world.place.log.count("make"), 0, "places made");
    ensure!(
        world.held(&World::id("solo", "a")).is_none(),
        "held state written"
    );
    ensure_eq!(
        world.terminal.log.count("starts"),
        0,
        "the terminal asked at the launch"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    Ok(())
}

/// The account-pools spec's scenario "The preview of a stage on the last
/// program".
fn the_preview_of_a_stage_on_the_last_program(_: &()) -> Outcome {
    let world = World::new();
    let other = a_code_on_other(
        &world,
        vec![account("agent-1", None), of_other("other-1")],
        Settings::default(),
    );
    other.stop_short_as("to stop short, tell `other` so");
    let id = of_the_surfaces(&world, "pair", "a", None)?;
    ensure_eq!(
        kept_with_last(&world, &intent_of(&world, &id)?)?.2,
        Some("other".to_string()),
        "the intent's last program"
    );
    world.store.log.clear();
    let text = match world.engine().prompt(&id, "review") {
        Answer::Prompt { text, .. } => text,
        other => return Err(format!("the prompt answered {other:?}")),
    };
    ensure!(
        text.contains("to stop short, tell `other` so") && !text.contains("flume needs --found"),
        "the preview does not hold other's way to stop short: {text}"
    );
    let written: Vec<String> = world
        .store
        .log
        .calls()
        .into_iter()
        .filter(|call| {
            [
                "write",
                "remove",
                "write_host",
                "remove_host",
                "made",
                "write_file",
            ]
            .contains(&call.split(' ').next().unwrap_or_default())
        })
        .collect();
    ensure_eq!(written, Vec::<String>::new(), "what the preview wrote");
    Ok(())
}

/// The launching spec's scenario "flume's default and a pool": a fix's
/// code naming no program in any layer runs once on the stream `solo`,
/// which names no pool, and once on `pooled`, whose pool holds other-1 of
/// `other` alone; the second place's code is held at its launch, while
/// `pooled` names no pool, and started by its caller's retry once the
/// host's configuration gives `pooled` its pool, read as it stands at
/// that start.
fn flumes_default_and_a_pool(_: &()) -> Outcome {
    let world = World::new();
    world.resolver.bind_agent("other", world.agent.clone());
    stream_on(&world, "solo", None, 0);
    stream_on(&world, "pooled", None, 0);
    let first = fix_of(&world, Some("solo"), "one", None)?;
    launched(&world.engine.launch(&Launch {
        stream: Some("pooled".into()),
        hold: vec!["code".into()],
        ..launch("fix", "two", Some("x"))
    }))?;
    let second = World::id("fix", "two");
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![Account {
            program: "other".into(),
            ..account("other-1", None)
        }],
    );
    stream_on(&world, "pooled", Some("work"), 0);
    let answer = world
        .engine()
        .retry(&second, Retry::Stage("code".into()), None, false);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    for (id, program, layer, account) in [
        (&first, "agent", Layer::Default, None),
        (
            &second,
            "other",
            Layer::Account,
            Some(("work".to_string(), "other-1".to_string())),
        ),
    ] {
        ensure_eq!(
            program_of(&world, id, "code")?,
            (
                program.to_string(),
                Some(Given {
                    layer,
                    value: program.into(),
                    file: None,
                })
            ),
            format!("{id}'s program")
        );
        let start = world
            .held(id)
            .ok_or("no held state")?
            .stages
            .into_iter()
            .find(|held| held.name == "code")
            .and_then(|held| held.start)
            .ok_or("code has no start")?;
        ensure_eq!(
            start.account.map(|held| (held.pool, held.name)),
            account,
            format!("{id}'s account")
        );
    }
    Ok(())
}

/// A fill-first pool `willdan` at 90 of `work-1` and `work-2`, each at its
/// [`home`], taken by `vpp` at `priority` stating `threshold` and by
/// `willdan` at `own` stating none
/// (a-stream-may-hold-its-own-threshold-below-its-pools).
pub fn vpp_beside_willdan(world: &World, threshold: Option<u32>, priority: i64, own: i64) {
    world.host.set_pool(
        "willdan",
        Some(Pool {
            strategy: Strategy::FillFirst,
            threshold: Some(90),
            accounts: vec![account_at_home("work-1"), account_at_home("work-2")],
        }),
    );
    for (name, threshold, priority) in [("vpp", threshold, priority), ("willdan", None, own)] {
        world.host.set_stream(
            name,
            Some(Stream {
                priority,
                pool: Some("willdan".into()),
                threshold,
                ..Stream::default()
            }),
        );
    }
}

fn past_the_streams_threshold(_: &()) -> Outcome {
    for (used, vpp_on) in [(6_500, "work-2"), (5_900, "work-1")] {
        let world = World::new();
        let now = world.host.now();
        let seventeen = now + 2 * 3600;
        vpp_beside_willdan(&world, Some(60), 0, 0);
        reads_in(
            &world,
            "willdan",
            "work-1",
            now,
            vec![window("five_hour", used, Some(seventeen))],
        );
        let vpp = fix_in(&world, Some("vpp"), "vpp")?;
        let willdan = fix_in(&world, Some("willdan"), "willdan")?;
        ensure_eq!(
            account_of(&world, &vpp, "code"),
            on("willdan", vpp_on),
            format!("vpp's stage, work-1 {used} hundredths used")
        );
        ensure_eq!(
            account_of(&world, &willdan, "code"),
            on("willdan", "work-1"),
            format!("willdan's stage, work-1 {used} hundredths used")
        );
    }
    Ok(())
}

fn its_agents_run_on_and_its_intent_moves(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let seventeen = now + 2 * 3600;
    vpp_beside_willdan(&world, Some(60), 0, 0);
    let first = fix_of(&world, Some("vpp"), "a", Some("the-surfaces"))?;
    let other = fix_of(&world, Some("vpp"), "b", Some("another"))?;
    for id in [&first, &other] {
        ensure_eq!(
            account_of(&world, id, "code"),
            on("willdan", "work-1"),
            format!("{id}'s account")
        );
    }
    let intent = intent_of(&world, &first)?;
    reads_in(
        &world,
        "willdan",
        "work-1",
        now,
        vec![window("five_hour", 6_200, Some(seventeen))],
    );
    let next = fix_of(&world, Some("vpp"), "c", Some("the-surfaces"))?;
    ensure_eq!(
        chosen(&world, &next, "code"),
        by("work-2", AccountFrom::Strategy),
        "the intent's next stage, work-1 past vpp's threshold"
    );
    for id in [&first, &other] {
        world.settle(id);
        ensure_eq!(
            (
                world.stage_state(id, "code"),
                account_of(&world, id, "code")
            ),
            (Some(StageState::Begun), on("willdan", "work-1")),
            format!("{id}'s agent on work-1")
        );
    }
    ensure_eq!(
        world.terminal.log.count("close"),
        0,
        "agents ended for vpp's threshold"
    );
    let moved = world
        .status(&next)?
        .moves
        .into_iter()
        .map(|status| status.moved)
        .find(|moved| {
            moved.on
                == MoveOn::Intent {
                    program: Some("agent".into()),
                }
        })
        .ok_or("status gives no move of the intent")?;
    ensure_eq!(
        (
            moved.from.as_str(),
            moved.to.as_str(),
            moved.why,
            moved.window.as_deref(),
            moved.until
        ),
        (
            "work-1",
            "work-2",
            MoveWhy::Threshold,
            Some("five_hour"),
            Some(seventeen)
        ),
        "the intent's move, work-1 past its threshold in five_hour until 17:00"
    );
    ensure_eq!(
        kept(&world, &intent, "agent"),
        on("willdan", "work-2"),
        "the intent's affinity for agent"
    );
    world.host.advance(seventeen + 1 - world.host.now());
    let another = fix_of(&world, Some("vpp"), "d", Some("a-third"))?;
    ensure_eq!(
        account_of(&world, &another, "code"),
        on("willdan", "work-1"),
        "a place of another intent of vpp after 17:00, no newer reading written"
    );
    Ok(())
}

fn a_threshold_with_no_pool(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_stream(
        "vpp",
        Some(Stream {
            threshold: Some(60),
            ..Stream::default()
        }),
    );
    let id = fix_in(&world, Some("vpp"), "one")?;
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            account_of(&world, &id, "code")
        ),
        (Some(StageState::Begun), None),
        "vpp's stage, under no account"
    );
    Ok(())
}

fn every_account_past_the_streams_threshold(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let sixteen = now + 3600;
    let seventeen = now + 2 * 3600;
    vpp_beside_willdan(&world, Some(60), 20, 10);
    reads_in(
        &world,
        "willdan",
        "work-1",
        now,
        vec![window("five_hour", 6_500, Some(seventeen))],
    );
    reads_in(
        &world,
        "willdan",
        "work-2",
        now,
        vec![window("five_hour", 7_000, Some(sixteen))],
    );
    let vpp = fix_in(&world, Some("vpp"), "vpp")?;
    waits_on_pool(&world, &vpp, "willdan", Some(sixteen))?;
    let willdan = fix_in(&world, Some("willdan"), "willdan")?;
    ensure_eq!(
        account_of(&world, &willdan, "code"),
        on("willdan", "work-1"),
        "willdan's stage, though vpp's stands before it"
    );
    let streams: Vec<(String, i64, usize)> = host(&world)?
        .streams
        .into_iter()
        .map(|stream| (stream.name, stream.priority, stream.queue.len()))
        .filter(|(name, _, _)| name == "vpp" || name == "willdan")
        .collect();
    ensure_eq!(
        streams,
        vec![("vpp".to_string(), 20, 1), ("willdan".to_string(), 10, 0)],
        "vpp before willdan in the order stages start, its stage waiting"
    );
    waits_on_pool(&world, &vpp, "willdan", Some(sixteen))?;
    // work-1's reading is renewed at 15:59, so it stays fresh at 16:00
    // and holds work-1 until 17:00: an hour-old one would let one start
    // take it (an-account-past-its-threshold-takes-no-new-start).
    world.host.advance(sixteen - 60 - world.host.now());
    reads_in(
        &world,
        "willdan",
        "work-1",
        world.host.now(),
        vec![window("five_hour", 6_500, Some(seventeen))],
    );
    world.host.advance(sixteen + 1 - world.host.now());
    world.engine().settle(None);
    ensure_eq!(
        account_of(&world, &vpp, "code"),
        on("willdan", "work-2"),
        "vpp's stage at the first settle after 16:00"
    );
    Ok(())
}

/// The stream `name` in status's JSON form.
fn stream_json(world: &World, name: &str) -> Result<serde_json::Value, String> {
    let json: serde_json::Value = serde_json::from_str(&world.engine().status(None).to_json())
        .map_err(|error| error.to_string())?;
    json["status"]["host"]["streams"]
        .as_array()
        .and_then(|streams| streams.iter().find(|stream| stream["name"] == name))
        .cloned()
        .ok_or_else(|| format!("status's JSON form gives no stream {name}"))
}

fn a_streams_threshold_in_status(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let seventeen = now + 2 * 3600;
    vpp_beside_willdan(&world, Some(60), 0, 0);
    reads_in(
        &world,
        "willdan",
        "work-1",
        now,
        vec![window("five_hour", 6_500, Some(seventeen))],
    );
    reads_in(
        &world,
        "willdan",
        "work-2",
        now,
        vec![window("five_hour", 4_000, Some(seventeen))],
    );
    let vpp = stream_json(&world, "vpp")?;
    ensure_eq!(
        (&vpp["threshold"], &vpp["past"]),
        (
            &serde_json::json!(60),
            &serde_json::json!([
                {"account": "work-1", "window": "five_hour", "until": seventeen}
            ])
        ),
        "vpp's threshold and the accounts past it"
    );
    let willdan = stream_json(&world, "willdan")?;
    ensure!(
        willdan.get("threshold").is_none() && willdan.get("past").is_none(),
        "willdan gives a threshold or accounts past it: {willdan}"
    );
    let pool = host(&world)?
        .pools
        .into_iter()
        .find(|pool| pool.name == "willdan")
        .ok_or("status gives no pool willdan")?;
    let past: Vec<(String, bool)> = pool
        .accounts
        .into_iter()
        .map(|account| (account.name, account.past.is_some()))
        .collect();
    ensure_eq!(
        past,
        vec![("work-1".to_string(), false), ("work-2".to_string(), false)],
        "the pool's accounts past its threshold of 90"
    );
    Ok(())
}

fn the_pools_threshold_still_holds(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    vpp_beside_willdan(&world, Some(95), 0, 0);
    reads_in(
        &world,
        "willdan",
        "work-1",
        now,
        vec![window("five_hour", 9_200, Some(now + 2 * 3600))],
    );
    let id = fix_in(&world, Some("vpp"), "vpp")?;
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("willdan", "work-2"),
        "vpp's stage, work-1 past the pool's 90"
    );
    let vpp = stream_json(&world, "vpp")?;
    ensure_eq!(
        (&vpp["threshold"], vpp.get("past")),
        (&serde_json::json!(95), None),
        "vpp's threshold, and no account past it"
    );
    Ok(())
}
