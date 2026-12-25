//! Status: every fact read where it lives when asked, at one head per
//! place, from one core, and nothing written, sent or started
//! (status-reads-each-fact-where-it-lives-and-changes-nothing). The host's
//! part gives every role's address a standing agent holds, pending or
//! not, with what its terminal found at the ask. It reads each terminal
//! and each part once.

use super::account_pools::{
    account, account_at_home, account_of, begun_fix, code_delivered, fill_first_at_homes, fix_in,
    home, host, of_the_surfaces, on, pool, pool_at, reads, spent, stops_at_limit, two_programs,
    window, READER, READER_SESSION, UNREACHED,
};
use super::agent_effort::{effort, efforts};
use super::agent_model::{model, models};
use super::agent_modes::{in_mode, in_programs, the_fakes_map};
use super::agent_settings::{drive_variables, for_every_stage, kept_open, names_gave};
use super::base_places::{
    conflicted_with_bolt_ahead, forecast_conflict, mend_fix, spring, spring_mended,
    spring_mended_at, train_on,
};
use super::carried_conversations::{by_hand, lost_with_host, retry_talk, talk, talking};
use super::open_sessions::{asking, code, stops_short, taken, QUESTION};
use super::settling::{deliver_fix, fix_begun};
use super::statecharts::persona;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{
    AccountStatus, Act, AddressStatus, AgentStatus, Answer, Cache, CopiesStatus, CopyStatus,
    DegradedPart, EffortStatus, HoldingStart, LastReadStatus, ModeStatus, ModelStatus, MoveStatus,
    OwnTaskStatus, PlaceStatus, PoolStatus, ReadingStatus, RepositoryStatus, Retry, RoomWanted,
    SessionAnswer, StageWait, StandingFound, WaitingOn, Waits, KEEP_OPEN,
};
use flume_seams::*;
use flume_seams::{PoolFrom, PriorityFrom, PriorityHeld};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "status: An agent waiting on a background task: status of a fix whose code agent delivered and waits on its own work, the task b1 described run the suite since 16 hours and 8 minutes before, gives the agent's own_tasks b1 with its description, its since and running 58 080; once its own work ends, own_tasks is empty",
            cites: &["56", "31"],
            run: an_agent_waiting_on_a_background_task,
        },
        Scenario {
            name: "status: A hibernating conversation: status of a place whose talk hibernated idle under the host's hibernate_after 30m gives talk hibernating since then, why idle, its hibernate_after from host and no live agent",
            cites: &["56", "212", "S124"],
            run: a_hibernating_conversations_status,
        },
        Scenario {
            name: "status: A resumed stage: status of a place whose talk was resumed by a message, carrying its conversation, gives talk's one resume, by message, its agent's identity ending talk:1.1, carried",
            cites: &["56", "213"],
            run: a_resumed_stages_status,
        },
        Scenario {
            name: "status: A resume not carried: status of a place whose talk's resume found its transcript gone gives the resume not carried with the profile's words why, naming no path, and talk's second start fresh",
            cites: &["56", "213", "S127"],
            run: a_resume_not_carried_in_status,
        },
        Scenario {
            name: "status: asked three times of one place, it answers the same and starts or messages nothing",
            cites: &["S14", "57", "60", "69", "72"],
            run: s14_asked_three_times,
        },
        Scenario {
            name: "status: a change ticked between two asks is read anew, and neither ask writes",
            cites: &["58", "57", "59"],
            run: a_change_ticked_between_asks,
        },
        Scenario {
            name: "status: every fact of clause 56 for every place, side by side",
            cites: &["56", "43", "7", "19", "48"],
            run: every_fact_of_every_place,
        },
        Scenario {
            name: "status: three places of one repository each give their own submission from one read of the merge queue naming all three branches, and each live agent's state is read once for its place and its base's count",
            cites: &["58", "99", "139"],
            run: one_read_for_every_place,
        },
        Scenario {
            name: "status: three base places, one with a fix on its branch, asked together, then one alone, then a tidied place kept for its pending end, each read every place's document once and the drive's places once, and an ask after a place launched reads it",
            cites: &["58", "56", "203"],
            run: one_reading_of_the_places,
        },
        Scenario {
            name: "status: a fake terminal scripted to lack one entry for flume's plugin gives it as the host's terminal setup, and status opens, sends to and closes nothing",
            cites: &["122", "57", "72"],
            run: the_terminals_setup,
        },
        Scenario {
            name: "status: a fix whose code agent works gives its line with every part in the JSON form, `fix--<name> · fix@1 · code · run 1 · working` in full",
            cites: &["56", "61"],
            run: a_line_in_status,
        },
        Scenario {
            name: "status: the place's answer dropping its line or one of the line's fields fails naming the answer and the field",
            cites: &["61"],
            run: a_line_field_dropped,
        },
        Scenario {
            name: "status: a terminal whose configuration binds no key to flume's places gives those words as the host's terminal setup when one place is asked of, and nothing is sent to any pane",
            cites: &["122", "72", "57"],
            run: a_popup_with_no_key,
        },
        Scenario {
            name: "status: a place no longer held is not answered for",
            cites: &["62", "58"],
            run: a_place_gone,
        },
        Scenario {
            name: "status: a place whose construct ended short waits on a retry of construct, since then, with the question whole and its agent kept open until an hour after, in the JSON form",
            cites: &["56", "130", "42", "41", "198"],
            run: waiting_on_an_answer,
        },
        Scenario {
            name: "status: a fix whose submission a settle at t read held, the fake merge queue's record holding the forge's words, gives the submission held with the record's words and the move waited on as a retry of code for forge_refused since t with the words the wait was written with, in the JSON form and the person's",
            cites: &["56", "99", "112", "130"],
            run: a_submission_whose_landing_the_forge_refused,
        },
        Scenario {
            name: "status: a place whose construct's agent kept open was let go by its time and ended waits on the same move since the stop-short, giving when it was let go, time, and when it was ended, in the JSON form",
            cites: &["130", "56", "31", "198", "S104"],
            run: its_agent_let_go,
        },
        Scenario {
            name: "status: a fix whose code took one answer by a retry and one by a message in its first start's session gives both under code in order, each with its question, its answer, retry or message, and when it was sent and received, in the JSON form",
            cites: &["42", "56", "198"],
            run: two_answers_in_one_session,
        },
        Scenario {
            name: "status: a lost stage, a stopped one and a done round each name the move they wait on",
            cites: &["56", "130", "45", "51", "114"],
            run: the_moves_waited_on,
        },
        Scenario {
            name: "status: a place stalled on a retry of construct gives the move, since when, stalled, and its end's number, its hand-over to one recipient by notice with when and its delivery to it by its position with when, and owed to another, a name never confirmed under, and to the answerer behind its stream",
            cites: &["56", "130", "43", "193"],
            run: a_stalled_place_with_a_pending_end,
        },
        Scenario {
            name: "status: two tidied fixes' landings pending for bomdrive past the host's span are each given in the host's expired, naming bomdrive, never confirmed under, its place and its delivery's key (weir 104, 106)",
            cites: &["56", "43", "62"],
            run: two_expired_ends,
        },
        Scenario {
            name: "status: the field list holds each end's delivery, expiry, owed and confirmed recipients and the host's expired ends, and an answer lacking one fails naming it",
            cites: &["61", "56"],
            run: the_fields_kept,
        },
        Scenario {
            name: "status: a live place's clues and its base's count are the ones show was given, with where the terminal shows them",
            cites: &["139", "56", "60"],
            run: clues_in_status,
        },
        Scenario {
            name: "status: a repeating code stage's repetition on the second of three groups gives the group's place 2 of 3 with its number and title, `code 2/3` in the person's form and the clue's title",
            cites: &["56", "58", "139", "142"],
            run: status_mid_stage,
        },
        Scenario {
            name: "status: a place whose code start 2 carries start 1's conversation under work-2 gives the agent's conversation from start 1, carried, and code's move from work-1 to work-2 carried, in the JSON and the person's form",
            cites: &["56", "146", "S78"],
            run: a_carried_agent,
        },
        Scenario {
            name: "status: a place whose code start 2 started afresh because work-2's CLAUDE_CONFIG_DIR does not reach start 1's conversation gives the agent's conversation from start 1, not carried, and why by the variable's name and no path, and the move not carried",
            cites: &["56", "S55", "179"],
            run: a_conversation_that_stayed,
        },
        Scenario {
            name: "status: a place whose carried start 2 ended before it said it started and whose start 3 started afresh lists start 2 carried and not begun with why, and start 3's agent from start 1, not carried, and why",
            cites: &["56", "S79", "146"],
            run: a_carried_start_that_did_not_begin,
        },
        Scenario {
            name: "status: a repetition adding a fourth group to a change of three gives the count as 4, read at the head",
            cites: &["58", "142"],
            run: a_group_added_mid_stage,
        },
        Scenario {
            name: "status: a stage that moved from a spent account gives its agent's account from the strategy, and the move with why, when and the cache lost",
            cites: &["56", "145", "147"],
            run: a_stage_that_moved,
        },
        Scenario {
            name: "status: a place whose code started on agent-2 from the strategy while agent-1 was spent, and whose review started on other-1 from the strategy, gives no move and the review's account from the strategy",
            cites: &["56", "147", "S80"],
            run: two_programs_of_one_place,
        },
        Scenario {
            name: "status: a place whose held state an earlier version wrote, its stream from intent, the intent's move for agent and its review's start from affinity, gives each as written, in the JSON form and the person's",
            cites: &["56", "147", "S80"],
            run: an_intent_that_moved_for_one_program,
        },
        Scenario {
            name: "status: the host's pools give each pool's strategy and each account's agents running, bound and spent time, and no value of an account's environment",
            cites: &["56", "144", "145"],
            run: a_pool_with_a_spent_account,
        },
        Scenario {
            name: "status: a most-left pool stating no threshold gives most-left and 100, an account's fresh reading with its window's use as a percentage and its reset, when flume took it, its age and from which agent's session, another's stale reading, and a third's none with why, in the JSON form, and no path",
            cites: &["56", "184", "185"],
            run: a_pool_with_readings,
        },
        Scenario {
            name: "status: each account of a pool gives its configuration home, the value of the variable its program's profile names read against the login environment, and none where the profile names none or its variables give none or an empty one, in the JSON form, and no other value of its variables",
            cites: &["56", "144"],
            run: each_accounts_home,
        },
        Scenario {
            name: "status: an account whose home's value names a variable the login environment lacks gives no home and why, naming its variable and the one lacking and no value, and no account with a home or none gives why",
            cites: &["56", "144"],
            run: a_home_the_login_environment_cannot_read,
        },
        Scenario {
            name: "status: an agent on an account whose variables name its home gives that variable from the account as <set>, and the home is given only with its account among the host's pools",
            cites: &["56", "144"],
            run: the_home_given_and_its_variable_masked,
        },
        Scenario {
            name: "status: an account whose 7-day window reads 95% used under a threshold of 90 gives what holds it past its threshold, 7-day until its reset, and that window past, in the JSON form",
            cites: &["56", "185"],
            run: an_account_past_its_threshold,
        },
        Scenario {
            name: "status: a code started again on work-2 once work-1 is past its threshold in 5-hour until 17:00 gives code's move with why threshold, the window and its end, in the JSON form and the person's",
            cites: &["56", "147", "185"],
            run: a_stages_move_past_a_threshold,
        },
        Scenario {
            name: "status: an intent's move for agent off work-1, past its threshold in 5-hour until 17:00, to work-2, as an earlier version wrote it in a held state, is given as written with why threshold, the window and its end, in the JSON form and the person's",
            cites: &["56", "147", "185"],
            run: an_intents_move_past_a_threshold,
        },
        Scenario {
            name: "status: a move a held state holds as an earlier release wrote it, spent with no window or end, is given as written, in the JSON form and the person's",
            cites: &["56", "61"],
            run: a_move_recorded_before,
        },
        Scenario {
            name: "status: an agent that took edits from the host's table gives its mode as written from host-kind, the value its profile passed and that it was read back, in the JSON form",
            cites: &["S66", "56", "162", "169"],
            run: a_mode_from_the_hosts_table,
        },
        Scenario {
            name: "status: an agent whose keep_open only the host's table for every agent gives, 20m, gives it as written from host, in the JSON form",
            cites: &["32", "56", "198"],
            run: keep_open_from_the_hosts_table_for_every_agent,
        },
        Scenario {
            name: "status: an agent that took its program's entry of the launch's table gives the table as written from launch, the entry and the value passed",
            cites: &["56", "169"],
            run: a_tables_entry,
        },
        Scenario {
            name: "status: an agent whose profile reads no mode back gives its mode as not read back",
            cites: &["169", "161"],
            run: a_mode_not_read_back,
        },
        Scenario {
            name: "status: a code start begun in ask-each where its record named all is named with the mode asked and the mode begun, and no variable, in the JSON form",
            cites: &["56", "161", "162", "S67"],
            run: a_start_in_another_mode,
        },
        Scenario {
            name: "status: an agent whose profile offers no send-back, guard or on-quiet and builds every other part gives those three degraded in that order, each with how flume reads it, in the JSON form",
            cites: &["56", "174"],
            run: a_profile_that_offers_no_hooks,
        },
        Scenario {
            name: "status: a place whose fake agent reads received, asking, own work and last words from its terminal and builds every other part gives those four degraded, in that order, each with how flume reads it from the terminal",
            cites: &["56", "171", "174"],
            run: a_profile_that_reads_the_four_from_its_terminal,
        },
        Scenario {
            name: "status: an agent whose profile builds every part names none degraded, its JSON holding no degraded",
            cites: &["56", "174"],
            run: a_profile_that_builds_every_part,
        },
        Scenario {
            name: "status: an agent's own settings give each key with its layer and its file, how its profile passed them and that they were not read back, in the JSON form",
            cites: &["S100", "56", "32", "143"],
            run: own_settings_from_three_layers,
        },
        Scenario {
            name: "status: an agent's own settings name each file with the keys left out of it and their owners, and no value of either",
            cites: &["S100", "195", "56", "29"],
            run: own_settings_left_out_of_a_file,
        },
        Scenario {
            name: "status: an agent's own settings name nothing of another program's entry",
            cites: &["195", "56", "32"],
            run: own_settings_of_another_program,
        },
        Scenario {
            name: "status: a place of a host's source's kind gives its identity, declared host, and where it came from: the source, its file, the kind's directory, its hash and the host's lock",
            cites: &["19", "56", "191"],
            run: a_kind_of_a_hosts_source,
        },
        Scenario {
            name: "status: places of the repository's, a launch's and flume's own kinds give each identity and where it came from, the repository's file and revision, the launch's file, and flume's own hash with no lock",
            cites: &["19", "56"],
            run: the_repositorys_a_launchs_and_flumes_own,
        },
        Scenario {
            name: "status: a place whose held state keeps no kind_from gives no identity or hash, its declared the source, and settles as before",
            cites: &["21", "56"],
            run: a_place_launched_before,
        },
        Scenario {
            name: "status: the host's part gives each source with its file, its kinds_dir and every identity it holds, and a faulty one with its fault, read when asked",
            cites: &["S96", "56", "159", "191"],
            run: a_source_and_a_fault,
        },
        Scenario {
            name: "status: a standing address whose agent waits in its session gives the agent, the session from the entry, the agent found waiting and its two pending ends",
            cites: &["56", "132"],
            run: a_standing_agent_found,
        },
        Scenario {
            name: "status: a standing address whose session holds no agent of its name says none found, its pending ends beneath",
            cites: &["132", "56"],
            run: none_of_the_name,
        },
        Scenario {
            name: "status: a standing address whose session holds two agents of its name says two found",
            cites: &["132"],
            run: more_than_one_of_the_name,
        },
        Scenario {
            name: "status: a standing address whose part the terminal cannot read says so in the terminal's words",
            cites: &["132"],
            run: a_part_not_read,
        },
        Scenario {
            name: "status: a standing address with nothing pending is still given with its standing",
            cites: &["56", "132"],
            run: a_standing_address_with_nothing_pending,
        },
        Scenario {
            name: "status: two standing addresses whose agents live in one session ask the terminal for that session's agents once",
            cites: &["58", "132"],
            run: two_addresses_in_one_session,
        },
        Scenario {
            name: "status: a place whose talk start 2 carries the conversation of start 1, lost, under work-1 gives its agent's conversation from start 1, lost and carried",
            cites: &["S113", "49", "56"],
            run: a_lost_talk_carried,
        },
        Scenario {
            name: "status: a place whose talk start 2 took work-2, the account its lost start 1 ran under, while the strategy would choose work-1 gives its agent's account work-2 from the conversation",
            cites: &["S113", "56", "145"],
            run: the_conversations_account,
        },
        Scenario {
            name: "status: a place whose lost talk waits while the fake agent reads its session live as process 4242 gives the process with when it started and since when talk waits",
            cites: &["S117", "49", "56", "207"],
            run: a_talk_waiting_on_its_session,
        },
        Scenario {
            name: "status: a place whose talk reads lost while the fake terminal holds its agent brought back bare gives that agent left in its pane",
            cites: &["S113", "56", "77"],
            run: a_bare_agent_left,
        },
        Scenario {
            name: "status: one place names ops at its launch and another took its stream's answerer east/operator; status gives each with where it came from, the answerer's source acme, in the JSON form",
            cites: &["7", "56", "193"],
            run: recipients_and_their_sources,
        },
        Scenario {
            name: "status: a construct's stop-short in east, naming ops, answered by a retry naming its key from the run of east/ops, gives the end's key, east/ops as its addressee, and the answer's words with east/ops and when, in the JSON form",
            cites: &["56", "42", "41", "193"],
            run: an_answered_question,
        },
        Scenario {
            name: "status: an end pending for east/planner, which no source declares, gives the address with no run and that no source declares it, and the stream's answerer east/operator",
            cites: &["56", "132", "193"],
            run: an_address_that_wakes_nothing,
        },
        Scenario {
            name: "status: a place whose agent took xhigh from --agent effort=xhigh gives the effort xhigh from launch, passed and not read back, in the JSON form",
            cites: &["S103", "56", "197"],
            run: an_effort_from_the_launch,
        },
        Scenario {
            name: "status: a place whose agent took high from host-kind on an account whose env names the variable the fake reads over its effort gives that variable as outranking it, and no value of it",
            cites: &["56", "197"],
            run: an_effort_outranked_by_the_account,
        },
        Scenario {
            name: "status: a place whose agent's settings give no effort, on an account whose env names the variable the fake reads over one, gives no effort, its JSON form holding no effort for the agent",
            cites: &["56", "197"],
            run: no_effort_in_status,
        },
        Scenario {
            name: "status: a place whose agent took large from --agent model=large gives the model large from launch, no entry and large passed, in the JSON form",
            cites: &["56", "172"],
            run: a_model_given_whole,
        },
        Scenario {
            name: "status: a place whose agent took the agent entry of a model's table from host-kind gives the table as written from host-kind, the entry agent and large passed",
            cites: &["56", "172"],
            run: a_models_table_entry,
        },
        Scenario {
            name: "status: a place whose agent's settings give no model gives none, its JSON form holding no model for the agent beyond its settings'",
            cites: &["56", "172"],
            run: no_model_in_status,
        },
        Scenario {
            name: "status: a place whose agent took the agent entry of an effort's table from kind gives the table as written from kind, the entry agent and high passed",
            cites: &["56", "197"],
            run: an_efforts_table_entry,
        },
        Scenario {
            name: "status: a base place whose first fix is live gives the kind of its fixes with where it came from, its bound, the forecast held in conflict with when it was read, and the fix live, waiting on its places with the fix on its branch, and no forecast is asked for the status",
            cites: &["56", "58", "203"],
            run: a_base_place_whose_first_fix_is_live,
        },
        Scenario {
            name: "status: a fix flume launched gives the base place it was launched for, its number and its cause, and its recipients from its base place",
            cites: &["43", "56", "203"],
            run: the_fix_names_its_base_place,
        },
        Scenario {
            name: "status: a change no base place launched, and a base place whose kind names no fix, give no field of a base place's fixes in the JSON form",
            cites: &["61"],
            run: fix_fields_left_out_of_other_places,
        },
        Scenario {
            name: "status: a base place whose forecast could not be read gives it unread with the merge queue's words",
            cites: &["56", "203", "210"],
            run: a_forecast_unread_in_status,
        },
        Scenario {
            name: "status: persona at its test stage, one session delivered and one working, gives region stages at test since its entry, stages.test.run working, the stage at entry 1 joined by all with its two sessions, each session as a stage with its state, and the run not over",
            cites: &["56", "175"],
            run: persona_at_its_test_stage,
        },
        Scenario {
            name: "status: persona's region stages at stopped gives the decision there, its kind stalled and its two answers, and the place waiting on its caller for it since then",
            cites: &["56", "130", "176"],
            run: a_decision_standing,
        },
        Scenario {
            name: "status: two sessions of a statechart place running give both agents, each with its identity naming its session and its settings with where each came from, and a simple kind's place gives no statechart and no agents in its JSON",
            cites: &["30", "56"],
            run: two_agents,
        },
        Scenario {
            name: "status: A hibernating standing role with nothing pending: status gives east/ops among the host's addresses with standing_role naming its place and since when it hibernates",
            cites: &["56", "193", "212"],
            run: a_hibernating_standing_role_with_nothing_pending,
        },
        Scenario {
            name: "status: Its checkouts: status of east/ops' place, its blueprints checkout holding an untracked file and its last move not made, gives two checkouts, blueprints' holding the file and its move not made with when, the tip and the words, and an empty branch",
            cites: &["56", "80", "193"],
            run: a_standing_roles_checkouts,
        },
        Scenario {
            name: "status: A place of a run: status of a fix's place gives no checkouts, its JSON holding no checkouts and no other field changed",
            cites: &["56", "61"],
            run: a_place_of_a_run_gives_no_checkouts,
        },
        Scenario {
            name: "status: A launched place's id: its store_id is its document's trace, its drive local, and local's store holds it under that id once brought into line",
            cites: &["56", "102"],
            run: a_launched_places_id,
        },
        Scenario {
            name: "status: A place of an attached drive: its drive is the attached drive its launch named, whose store holds it under its store_id",
            cites: &["56", "102"],
            run: a_place_of_an_attached_drive,
        },
        Scenario {
            name: "status: From the host's kind: a fix of drv-a whose host gives its kind TOOL_DRIVE and OTHER_DRIVE gives its code agent's drive_variables from host-kind, the place's drive drv-a, and no value of either among its account's variables; a fix given none gives no drive_variables",
            cites: &["56", "32"],
            run: drive_variables_from_the_hosts_kind,
        },
        Scenario {
            name: "status: A take open, then landed: a base place's take held under test gives take 1, its submission, the base's revision it took, when it was asked and open, in its JSON too; once it lands, landed with the commit its branch stands at",
            cites: &["56", "212"],
            run: a_take_open_then_landed,
        },
        Scenario {
            name: "status: Left out of other places: neither a change nor a base place asked no take gives take",
            cites: &["61", "212"],
            run: take_left_out_of_other_places,
        },
        Scenario {
            name: "status: A review on the account's program: status of a place whose review names no program and started on other-1 from the strategy gives its program other from account, its account other-1 from the strategy, in the JSON form",
            cites: &["56", "173"],
            run: a_review_on_the_accounts_program,
        },
        Scenario {
            name: "status: A bolt's copy and its age: with origin's copy begun at 1,000 seconds and ended at 1,002, status of every place at 1,060 gives each of two bolts that copy with an age of 60, asking the merge queue for its copies once and its submissions once",
            cites: &["56", "203"],
            run: a_bolts_copy_and_its_age,
        },
        Scenario {
            name: "status: Copies that could not be read: each place of a repository whose merge queue cannot give its copies gives them as could not read, with its words, and its head as before",
            cites: &["56", "203"],
            run: copies_that_could_not_be_read,
        },
        Scenario {
            name: "status: a merge queue that does not answer leaves its part as last read, with its age",
            cites: &["56", "57", "58", "203"],
            run: a_silent_merge_queue,
        },
        Scenario {
            name: "status: A repository's copy: a repository status names gives the copy its merge queue keeps beside its binding, with its age",
            cites: &["56", "20"],
            run: a_repositorys_copy,
        },
        Scenario {
            name: "status: A repository that binds no merge queue: a place launched there and the repository give the copy of origin the host's fetcher keeps from the launch, with its age, read with no call",
            cites: &["56", "20", "9"],
            run: a_repository_that_binds_no_merge_queue,
        },
        Scenario {
            name: "status: A stage held at the launch: a fix launched with --hold code and the words read the plan first gives code's waits on hold, with those words and since when code was held, and no other stage a waits",
            cites: &["56", "130"],
            run: a_held_stage_waits_on_its_hold,
        },
        Scenario {
            name: "status: A failed readiness: a change whose readiness step toolchain fails with no devenv gives its first stage's waits on readiness, with toolchain: no devenv and since when the stage waited",
            cites: &["56", "130"],
            run: a_failed_readiness_waits_on_its_step,
        },
        Scenario {
            name: "status: A stage waiting for room: on a host of one running one, a second fix's code gives its waits on the host, the host's room at its bound of one, equal to its entry's in the host's queue, since its entry's time",
            cites: &["56", "70"],
            run: a_waiting_stage_gives_its_queues_want,
        },
        Scenario {
            name: "status: A brief and parameters: a fix launched with a brief of two lines and parameters gives its brief whole and its params as the file in the place's own folder, and a fix launched with neither gives neither",
            cites: &["56"],
            run: status_gives_the_input,
        },
        Scenario {
            name: "status: Each source of a priority: a fix launched at 5 gives 5 from launch, a fix a caller changes to 7 gives 7 from caller, a fix a live control reprioritises to 9 gives 9 from control with the control's id, and a base place at 3's fix gives 3 from origin",
            cites: &["56", "70", "180"],
            run: a_priority_from_each_source,
        },
        Scenario {
            name: "status: Waiting on an entry ahead: six minutes after train--spring's submission conflicted with the waiting entry of bolt/ahead on main, status gives contested naming the conflicting submission, the entry with bolt/ahead, main as the queue, the base's revision tested against and since when, waits_on merge_queue, no stall and none delivered",
            cites: &["56", "130", "203"],
            run: waiting_on_an_entry_ahead,
        },
        Scenario {
            name: "status: contested is left out of a change and of a base place whose conflict named no entry",
            cites: &["61", "203"],
            run: contested_left_out_of_other_places,
        },
        Scenario {
            name: "status: A fix's revision: a forecast conflict at main's revision launches mend--spring-1, which status gives that revision as its onto",
            cites: &["56", "203"],
            run: a_fixs_revision,
        },
    ]
}

/// The copy of `origin` the fake merge queue keeps, begun at `began` and
/// ended two seconds on, by the clock's seconds since the epoch.
fn origin_copy(began: Seconds) -> RemoteCopy {
    RemoteCopy {
        remote: "origin".into(),
        began: Some(rfc3339_of(began)),
        ended: Some(rfc3339_of(began + 2)),
        refused: None,
    }
}

/// place-status' "A bolt's copy and its age".
fn a_bolts_copy_and_its_age(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let one = train_on(&world, "one", "main")?;
    let two = train_on(&world, "two", "main")?;
    let began = world.host.now();
    world.queue.set_copies(
        REPOSITORY,
        CopiesRead::Read {
            copies: vec![origin_copy(began)],
        },
    );
    world.host.advance(60);
    world.queue.log.clear();
    let places = match world.engine().status(None) {
        Answer::Status { places, .. } => places,
        other => return Err(format!("status answered {other:?}")),
    };
    let copy = CopiesStatus::Read(vec![CopyStatus {
        remote: "origin".into(),
        began: Some(rfc3339_of(began)),
        ended: Some(rfc3339_of(began + 2)),
        refused: None,
        age: Some(60),
    }]);
    for bolt in [&one, &two] {
        let status = places
            .iter()
            .find(|place| &place.place == bolt)
            .ok_or(format!("no status of {bolt}"))?;
        ensure_eq!(status.copies, Some(copy.clone()), "{bolt}'s copies");
    }
    ensure_eq!(
        world.queue.log.count("copies"),
        1,
        "the asks of the merge queue's copies"
    );
    ensure_eq!(
        world.queue.log.count("read_submission"),
        1,
        "the asks of the merge queue's submissions"
    );
    Ok(())
}

/// place-status' "Copies that could not be read".
fn copies_that_could_not_be_read(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let one = train_on(&world, "one", "main")?;
    world.queue.set_copies(
        REPOSITORY,
        CopiesRead::CouldNotRead {
            reason: "the merge queue's host is down".into(),
        },
    );
    let status = world.status(&one)?;
    ensure_eq!(
        status.copies,
        Some(CopiesStatus::CouldNotRead(
            "the merge queue's host is down".into()
        )),
        "the copies"
    );
    ensure_eq!(
        status.head,
        world.git.branch_head(REPOSITORY, "train/one"),
        "the head"
    );
    Ok(())
}

/// place-status' "A silent merge queue after a read" and "A silent merge
/// queue never read".
fn a_silent_merge_queue(_: &()) -> Outcome {
    const WORDS: &str = "the merge queue's host did not answer in 10s";
    let world = World::new();
    world.host.set_now(500);
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    let id = fix_begun(&world, "one")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    let began = world.host.now();
    world.queue.set_copies(
        REPOSITORY,
        CopiesRead::Read {
            copies: vec![origin_copy(began)],
        },
    );
    let read = || -> Result<(PlaceStatus, RepositoryStatus), String> {
        match world
            .engine()
            .status_of(Some(&id), &[REPOSITORY.to_string()])
        {
            Answer::Status {
                places,
                repositories,
                ..
            } => Ok((
                places.into_iter().next().ok_or("no place")?,
                repositories.into_iter().next().ok_or("no repository")?,
            )),
            other => Err(format!("status answered {other:?}")),
        }
    };
    let remotes = |copies: &Option<CopiesStatus>| match copies {
        Some(CopiesStatus::Read(copies)) => copies
            .iter()
            .map(|copy| (copy.remote.clone(), copy.began.clone(), copy.ended.clone()))
            .collect(),
        _ => vec![],
    };
    let at = 1_000;
    world.host.advance(at - world.host.now());
    let (fix, repository) = read()?;
    ensure!(
        matches!(
            fix.submission.as_ref().map(|submission| &submission.read),
            Some(SubmissionRead::Found { .. })
        ),
        "the fix's submission: {:?}",
        fix.submission
    );
    ensure_eq!(remotes(&fix.copies).len(), 1, "the fix's copies");
    ensure_eq!(fix.last_read, None, "the fix's last read, read in time");
    ensure_eq!(
        repository.last_read,
        None,
        "the repository's last read, read in time"
    );

    world.queue.go_silent(WORDS);
    world.host.advance(60);
    let (silent, silent_repository) = read()?;
    let last_read = Some(LastReadStatus {
        at,
        age: 60,
        words: WORDS.into(),
    });
    ensure_eq!(silent.submission, fix.submission, "the fix's submission");
    ensure_eq!(
        remotes(&silent.copies),
        remotes(&fix.copies),
        "the fix's copies, as last read"
    );
    ensure_eq!(silent.last_read, last_read.clone(), "the fix's last read");
    ensure_eq!(
        silent.cannot_read,
        Vec::<String>::new(),
        "what the fix could not read"
    );
    ensure_eq!(
        remotes(&silent_repository.copies),
        remotes(&repository.copies),
        "the repository's copies, as last read"
    );
    ensure_eq!(
        silent_repository.last_read,
        last_read,
        "the repository's last read"
    );

    // One whose merge queue never answered.
    let world = World::new();
    world.queue.go_silent(WORDS);
    let id = fix_begun(&world, "one")?;
    let status = world.status(&id)?;
    ensure_eq!(
        status.submission.map(|submission| submission.read),
        Some(SubmissionRead::CouldNotRead {
            reason: WORDS.into()
        }),
        "a submission never read"
    );
    ensure_eq!(
        status.copies,
        Some(CopiesStatus::CouldNotRead(WORDS.into())),
        "copies never read"
    );
    ensure_eq!(status.last_read, None, "no last read");
    ensure_eq!(
        status.cannot_read,
        vec![format!("the merge queue: {WORDS}")],
        "what it could not read"
    );
    ensure_eq!(
        status.head,
        world.git.branch_head(REPOSITORY, "fix/one"),
        "its head"
    );
    ensure!(status.agent.is_some(), "its agent is not given");
    ensure_eq!(
        status.current,
        Some("code".to_string()),
        "its current stage"
    );
    Ok(())
}

/// place-status' "A repository's copy".
fn a_repositorys_copy(_: &()) -> Outcome {
    let world = World::new();
    let began = world.host.now();
    world.queue.set_copies(
        REPOSITORY,
        CopiesRead::Read {
            copies: vec![origin_copy(began)],
        },
    );
    world.host.advance(90);
    let repositories = match world.engine().status_of(None, &[REPOSITORY.to_string()]) {
        Answer::Status { repositories, .. } => repositories,
        other => return Err(format!("status answered {other:?}")),
    };
    let repository = repositories.first().ok_or("no repository")?;
    ensure_eq!(
        repository.copies,
        Some(CopiesStatus::Read(vec![CopyStatus {
            remote: "origin".into(),
            began: Some(rfc3339_of(began)),
            ended: Some(rfc3339_of(began + 2)),
            refused: None,
            age: Some(90),
        }])),
        "the repository's copies"
    );
    Ok(())
}

/// place-status' "A repository that binds no merge queue": the place and
/// the repository give the copy the host's fetcher keeps, from the
/// launch's head, with no call to a remote
/// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
fn a_repository_that_binds_no_merge_queue(_: &()) -> Outcome {
    let world = World::new();
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("main")?;
    world.git.set_origin(REPOSITORY, "main", &main);
    world.kinds.set_binding(
        REPOSITORY,
        Binding {
            place: Some("trees".into()),
            change: None,
            merge_queue: None,
            claims: None,
        },
    );
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "tweak",
            false,
            vec![stage("code", Some(Deliverable::Commits), "{{brief}}")],
        )],
    );
    let began = world.host.now();
    launched(&world.engine.launch(&launch("tweak", "one", Some("x"))))?;
    world.host.advance(30);
    world.fetcher.log.clear();
    let copy = Some(CopiesStatus::Read(vec![CopyStatus {
        remote: "origin".into(),
        began: Some(rfc3339_of(began)),
        ended: Some(rfc3339_of(began)),
        refused: None,
        age: Some(30),
    }]));
    let status = world.status(&World::id("tweak", "one"))?;
    ensure_eq!(status.copies, copy.clone(), "the place's copies");
    let repositories = match world.engine().status_of(None, &[REPOSITORY.to_string()]) {
        Answer::Status { repositories, .. } => repositories,
        other => return Err(format!("status answered {other:?}")),
    };
    let repository = repositories.first().ok_or("no repository")?;
    ensure_eq!(repository.copies, copy, "the repository's copies");
    let asks = world.fetcher.log.calls();
    ensure!(
        !asks.is_empty()
            && asks
                .iter()
                .all(|ask| *ask == format!("copies {REPOSITORY}")),
        "the fetcher's asks, each of its copies and none a call to a remote: {asks:?}"
    );
    ensure_eq!(
        world.queue.log.count("copies"),
        0,
        "the merge queue's copies"
    );
    Ok(())
}

/// place-status' "A launched place's id".
fn a_launched_places_id(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let status = world.status(&id)?;
    let trace = world
        .held(&id)
        .and_then(|held| held.trace)
        .ok_or("the document names no trace")?;
    ensure_eq!(status.store_id, Some(trace.trace.clone()), "the store_id");
    ensure_eq!(status.drive, "local", "the drive");
    let kept = world.engine().keep_drives(&[LOCAL_DRIVE.to_string()]);
    ensure!(
        kept.refused.is_empty(),
        "local's store refused: {:?}",
        kept.refused
    );
    ensure!(
        world.drive.place(&trace.trace)?.is_some(),
        "local's store holds no place {}",
        trace.trace
    );
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    ensure_eq!(json["drive"], "local", "the drive status's JSON gives");
    Ok(())
}

/// place-status' "A place of an attached drive".
fn a_place_of_an_attached_drive(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_attached_drives(&["drv-a"]);
    let attached = world.drives.open("drv-a");
    let id = World::id("fix", "one");
    let named = Launch {
        drive: Some("drv-a".into()),
        ..launch("fix", "one", Some("x"))
    };
    let answered = launched(&world.engine.launch(&named))?;
    ensure_eq!(
        answered.drive,
        "drv-a",
        "the drive the launch's answer gives"
    );
    let status = world.status(&id)?;
    ensure_eq!(status.drive, "drv-a", "the drive");
    ensure_eq!(
        status.stream,
        StreamHeld {
            name: "drv-a".into(),
            from: StreamFrom::Drive,
            selector: None,
            control: None,
        },
        "the stream of the drive, which has no name"
    );
    let store_id = status.store_id.ok_or("status gives no store_id")?;
    ensure!(
        attached.place(&store_id)?.is_some(),
        "drv-a's store holds no place {store_id}"
    );
    ensure!(
        world.drive.place(&store_id)?.is_none(),
        "local's store holds the place {store_id}"
    );
    Ok(())
}

/// place-status' "From the host's kind" of an agent's drive variables,
/// in the JSON form, and a place whose layers give none
/// (an-agents-settings-give-it-its-places-drive).
fn drive_variables_from_the_hosts_kind(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_attached_drives(&["drv-a"]);
    world.drives.open("drv-a");
    let mut work_1 = account("work-1", None);
    work_1.env = std::collections::BTreeMap::from([("ACCOUNT_HOME".into(), "/s/work-1".into())]);
    pool(&world, "work", Strategy::FillFirst, vec![work_1]);
    world.host.set_host_pool(Some("work"));
    world.host.set_settings(
        None,
        "fix",
        for_every_stage(drive_variables(&["TOOL_DRIVE", "OTHER_DRIVE"])),
    );
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&Launch {
        drive: Some("drv-a".into()),
        ..launch("fix", "one", Some("x"))
    }))?;
    world.settle(&id);
    let status = world.status(&id)?;
    ensure_eq!(status.drive, "drv-a", "the place's drive");
    let agent = status.agent.clone().ok_or("status gives no agent")?;
    ensure_eq!(
        agent.settings.from.get("drive_variables").cloned(),
        names_gave(Layer::HostKind, &["TOOL_DRIVE", "OTHER_DRIVE"]),
        "the agent's drive variables with their layer"
    );
    ensure_eq!(
        agent
            .settings
            .env
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["ACCOUNT_HOME"],
        "the agent's variables, its account's alone"
    );
    ensure!(
        !agent.settings.from.contains_key("env.TOOL_DRIVE")
            && !agent.settings.from.contains_key("env.OTHER_DRIVE"),
        "a drive variable among the agent's variables: {:?}",
        agent.settings.from
    );
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    let settings = &json["agent"]["settings"];
    ensure_eq!(
        (
            settings["drive_variables"].clone(),
            settings["from"]["drive_variables"]["layer"].clone(),
            json["drive"].clone(),
        ),
        (
            serde_json::json!(["TOOL_DRIVE", "OTHER_DRIVE"]),
            serde_json::json!("host-kind"),
            serde_json::json!("drv-a"),
        ),
        "the drive variables, their layer and the drive the JSON form gives"
    );
    ensure!(
        settings["env"].get("TOOL_DRIVE").is_none() && settings["env"].get("OTHER_DRIVE").is_none(),
        "the JSON form gives a drive variable's value: {settings}"
    );
    world
        .host
        .set_settings(None, "fix", KindSettings::default());
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let two = World::id("fix", "two");
    world.settle(&two);
    let json = serde_json::to_value(world.status(&two)?).map_err(|error| error.to_string())?;
    let settings = &json["agent"]["settings"];
    ensure!(
        settings.get("drive_variables").is_none()
            && settings["from"].get("drive_variables").is_none(),
        "status gives drive variables no layer gives: {settings}"
    );
    Ok(())
}

/// A fix in the stream `work`, its agent given own settings from the
/// host's table for `work`, the host's file for every agent and the
/// repository, the fake taking them by a file and reserving `env` and
/// `perms.mode`; its agent's status and the same in the JSON form.
fn own_settings_in_work(world: &World) -> Result<(AgentStatus, serde_json::Value), String> {
    use super::own_settings::{by_file, inline, HOST_FILE};
    use serde_json::json;
    world.agent.take_own();
    world.agent.reserve("env", "the account");
    world.agent.reserve("perms.mode", "flume's mode");
    world.host.set_stream("work", Some(Stream::default()));
    let mut every = by_file(
        "agent",
        HOST_FILE,
        json!({
            "tips": true,
            "env": { "PEOPLE": "people-only" },
            "perms": { "mode": "full-for-people", "allow": ["a"] },
        }),
        json!({}),
    );
    every
        .programs
        .extend(inline("other", json!({ "line": "b" })).programs);
    world.host.set_every_agent(every);
    world
        .host
        .set_stream_settings("work", inline("agent", json!({ "line": "work" })));
    world.kinds.set_settings(
        REPOSITORY,
        "fix",
        for_every_stage(inline("agent", json!({ "style": "plain" }))),
    );
    launched(&world.engine.launch(&Launch {
        stream: Some("work".into()),
        ..launch("fix", "one", Some("mend it"))
    }))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    let status = world.status(&id)?;
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    Ok((status.agent.ok_or("no agent")?, json["agent"].clone()))
}

fn own_settings_from_three_layers(_: &()) -> Outcome {
    use super::own_settings::HOST_FILE;
    use serde_json::json;
    let world = World::new();
    let (agent, json) = own_settings_in_work(&world)?;
    let from =
        |key: &str| json["settings"]["from"][format!("programs.agent.settings.{key}")].clone();
    ensure_eq!(
        from("line"),
        json!({ "layer": "host-stream", "value": r#""work""# }),
        "line"
    );
    ensure_eq!(
        from("tips"),
        json!({ "layer": "host", "value": "true", "file": HOST_FILE }),
        "tips"
    );
    ensure_eq!(
        from("style"),
        json!({ "layer": "repository", "value": r#""plain""# }),
        "style"
    );
    let own = agent.own.ok_or("no own settings")?;
    let file = flume_fakes::FakeAgent::own_file(
        &world.store.folder(&World::id("fix", "one")),
        &World::identity("fix", "one", "code", 1),
    );
    ensure_eq!(
        own.passed,
        Some(format!("--own {file}")),
        "how they were passed"
    );
    ensure!(!own.read_back, "own settings read back");
    ensure_eq!(json["own"]["read_back"], json!(false), "read_back as JSON");
    ensure_eq!(
        json["settings"]["programs"]["agent"]["settings"],
        json!({ "line": "work", "tips": true, "style": "plain", "perms": { "allow": ["a"] } }),
        "the keys the agent's settings give"
    );
    Ok(())
}

fn own_settings_left_out_of_a_file(_: &()) -> Outcome {
    use super::own_settings::HOST_FILE;
    use serde_json::json;
    let world = World::new();
    let (agent, json) = own_settings_in_work(&world)?;
    let own = agent.own.ok_or("no own settings")?;
    ensure_eq!(
        own.files
            .iter()
            .map(|file| (file.layer, file.read.as_str(), file.left_out.clone()))
            .collect::<Vec<_>>(),
        vec![(
            Layer::Host,
            HOST_FILE,
            vec![
                Reserved {
                    key: "env".into(),
                    owner: "the account".into(),
                },
                Reserved {
                    key: "perms.mode".into(),
                    owner: "flume's mode".into(),
                },
            ],
        )],
        "the file and the keys left out of it"
    );
    ensure_eq!(
        json["own"]["files"][0]["left_out"][1],
        json!({ "key": "perms.mode", "owner": "flume's mode" }),
        "a key left out as JSON"
    );
    let text = json.to_string();
    ensure!(
        !text.contains("people-only") && !text.contains("full-for-people"),
        "a value left out in status: {text}"
    );
    Ok(())
}

fn own_settings_of_another_program(_: &()) -> Outcome {
    let world = World::new();
    let (_, json) = own_settings_in_work(&world)?;
    let text = json.to_string();
    ensure!(
        !text.contains("programs.other") && json["settings"]["programs"].get("other").is_none(),
        "another program's entry in status: {text}"
    );
    Ok(())
}

fn a_kind_of_a_hosts_source(_: &()) -> Outcome {
    use super::kind_sources::{holds, host_locks};
    use crate::seams::kinds::{entry, hash_of};
    let world = World::new();
    holds(&world, "acme", "/kinds/acme", &[("review", 1, '1')]);
    host_locks(&world, vec![entry("acme", "review", 1, &hash_of('1'))]);
    launched(
        &world
            .engine
            .launch(&launch("acme/review@1", "one", Some("x"))),
    )?;
    let status = world.status(&World::id("review", "one"))?;
    ensure_eq!(
        (status.identity.as_deref(), status.declared),
        (Some("acme/review@1"), Declared::Host),
        "the identity and declared"
    );
    let from = status.kind_from.ok_or("no kind_from")?;
    ensure_eq!(
        (
            from.source.as_str(),
            from.source_file,
            from.kind_dir,
            from.hash,
            from.lock_file.as_deref()
        ),
        (
            "acme",
            Some(flume_fakes::source_file("acme")),
            Some(flume_fakes::package_dir("/kinds/acme", "review", 1)),
            Some(hash_of('1')),
            Some(flume_fakes::HOST_LOCK)
        ),
        "where the kind came from"
    );
    ensure!(
        from.declaration_file.is_none() && from.revision.is_none(),
        "a host's source's kind names a declaration: {:?}",
        (from.declaration_file, from.revision)
    );
    Ok(())
}

fn the_repositorys_a_launchs_and_flumes_own(_: &()) -> Outcome {
    let world = World::new();
    let mut bump = kind(
        "bump",
        false,
        vec![stage("code", Some(Deliverable::Commits), "{{brief}}")],
    );
    bump.version = 2;
    world.kinds.set_kinds(REPOSITORY, vec![bump]);
    let declaration = "/caller/kinds.toml";
    world.kinds.set_declaration(
        declaration,
        vec![kind(
            "spike",
            false,
            vec![stage("try", Some(Deliverable::Commits), "{{brief}}")],
        )],
    );
    let base = world.git.branch_head(REPOSITORY, "main").ok_or("main")?;
    launched(&world.engine.launch(&launch("bump", "one", Some("x"))))?;
    let mut carried = launch("spike", "one", Some("x"));
    carried.declaration = Some(declaration.into());
    launched(&world.engine.launch(&carried))?;
    launched(&world.engine.launch(&launch("change@2", "plan", Some("x"))))?;
    let of = |kind: &str, name: &str| -> Result<(Option<String>, KindFrom), String> {
        let status = world.status(&World::id(kind, name))?;
        Ok((status.identity, status.kind_from.ok_or("no kind_from")?))
    };
    let (identity, from) = of("bump", "one")?;
    ensure_eq!(identity.as_deref(), Some("repo/bump@2"), "the repository's");
    ensure_eq!(
        (
            from.source.as_str(),
            from.declaration_file.as_deref(),
            from.revision
        ),
        ("repo", Some(".config/flume.toml"), Some(base)),
        "where the repository's came from"
    );
    let (identity, from) = of("spike", "one")?;
    ensure_eq!(identity.as_deref(), Some("launch/spike@1"), "the launch's");
    ensure_eq!(
        (from.source.as_str(), from.declaration_file.as_deref()),
        ("launch", Some(declaration)),
        "where the launch's came from"
    );
    ensure!(
        from.hash.is_none() && from.lock_file.is_none(),
        "a declaration's kind names a hash or a lock: {from:?}"
    );
    let (identity, from) = of("change", "plan")?;
    ensure_eq!(identity.as_deref(), Some("flume/change@2"), "flume's own");
    let own = world
        .kinds
        .flumes_own()
        .into_iter()
        .find(|own| own.identity.spelled == "flume/change@2")
        .ok_or("flume holds no change@2")?;
    ensure_eq!(
        (from.source.as_str(), from.hash, from.lock_file),
        ("flume", Some(own.hash), None),
        "where flume's own came from"
    );
    Ok(())
}

fn a_place_launched_before(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let id = World::id("fix", "one");
    let mut held = world.held(&id).ok_or("no place")?;
    held.place.kind_from = None;
    world.seed(&id, held);
    let status = world.status(&id)?;
    ensure_eq!(
        (status.identity, status.kind_from, status.declared),
        (None, None, Declared::Flume),
        "the kind's identity, where it came from, and declared"
    );
    world.settle(&id);
    super::settling::deliver_fix(&world, &id);
    world.settle(&id);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    Ok(())
}

fn a_source_and_a_fault(_: &()) -> Outcome {
    use super::kind_sources::holds;
    let world = World::new();
    holds(
        &world,
        "acme",
        "/kinds/acme",
        &[("review", 1, '1'), ("review", 2, '2')],
    );
    world.host.faulty_source(
        "bad",
        "it gives no kinds_dir, the directory of its packages",
    );
    let sources = match world.engine.status(None) {
        Answer::Status { host, .. } => host.sources,
        other => return Err(format!("status answered {other:?}")),
    };
    ensure_eq!(
        sources,
        vec![
            flume_core::SourceStatus {
                name: "acme".into(),
                source_file: flume_fakes::source_file("acme"),
                kinds_dir: Some("/kinds/acme".into()),
                kinds: vec!["acme/review@1".into(), "acme/review@2".into()],
                cannot_read: None,
                roles_file: None,
                roles: vec![],
                roles_refused: vec![],
                roles_cannot_read: None,
            },
            flume_core::SourceStatus {
                name: "bad".into(),
                source_file: flume_fakes::source_file("bad"),
                kinds_dir: None,
                kinds: vec![],
                cannot_read: Some("it gives no kinds_dir, the directory of its packages".into()),
                roles_file: None,
                roles: vec![],
                roles_refused: vec![],
                roles_cannot_read: None,
            },
        ],
        "the host's sources"
    );
    world.kinds.set_package(
        "/kinds/acme",
        super::kind_sources::packaged("lint", 1),
        "sha256:0",
    );
    let again = match world.engine.status(None) {
        Answer::Status { host, .. } => host.sources,
        other => return Err(format!("status answered {other:?}")),
    };
    ensure_eq!(
        again[0].kinds.len(),
        3,
        "the source's identities, read again when asked"
    );
    Ok(())
}

/// The fix `given` launches, settled once: its agent's status, and the
/// same in the JSON form.
fn fix_with_a_mode(
    world: &World,
    given: &Launch,
) -> Result<(flume_core::AgentStatus, serde_json::Value), String> {
    launched(&world.engine.launch(given))?;
    let id = World::id("fix", &given.name);
    world.settle(&id);
    let status = world.status(&id)?;
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    Ok((status.agent.ok_or("no agent")?, json["agent"].clone()))
}

fn a_mode_from_the_hosts_table(_: &()) -> Outcome {
    let world = World::new();
    the_fakes_map(&world);
    world.agent.read_mode_back();
    world
        .host
        .set_settings(None, "fix", for_every_stage(in_mode(Mode::Edits)));
    let (agent, json) = fix_with_a_mode(&world, &launch("fix", "one", Some("mend it")))?;
    ensure_eq!(
        agent.mode,
        Some(ModeStatus {
            passed: "edit-files".into(),
            entry: None,
            read_back: true,
        }),
        "the agent's mode"
    );
    ensure_eq!(
        (
            json["settings"]["mode"].clone(),
            json["settings"]["from"]["mode"].clone(),
            json["mode"].clone()
        ),
        (
            serde_json::json!("edits"),
            serde_json::json!({"layer": "host-kind", "value": "edits"}),
            serde_json::json!({"passed": "edit-files", "entry": null, "read_back": true})
        ),
        "the mode in the JSON form"
    );
    Ok(())
}

fn keep_open_from_the_hosts_table_for_every_agent(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_every_agent(kept_open("20m"));
    let (agent, json) = fix_with_a_mode(&world, &launch("fix", "one", Some("mend it")))?;
    ensure_eq!(
        agent.settings.from.get("keep_open"),
        Some(&Given {
            layer: Layer::Host,
            value: "20m".into(),
            file: None,
        }),
        "keep_open as written and its layer"
    );
    ensure_eq!(
        agent.settings.settings.keep_open.as_deref(),
        Some("20m"),
        "keep_open among the agent's settings"
    );
    ensure_eq!(
        (
            json["settings"]["keep_open"].clone(),
            json["settings"]["from"]["keep_open"].clone()
        ),
        (
            serde_json::json!("20m"),
            serde_json::json!({"layer": "host", "value": "20m"})
        ),
        "keep_open in the JSON form"
    );
    Ok(())
}

fn a_tables_entry(_: &()) -> Outcome {
    let world = World::new();
    the_fakes_map(&world);
    world.agent.read_mode_back();
    let mut fix = launch("fix", "one", Some("mend it"));
    fix.every_stage = in_programs(&[("agent", "careful"), ("other", "edits")]);
    let (agent, json) = fix_with_a_mode(&world, &fix)?;
    ensure_eq!(
        agent.settings.from.get("mode"),
        Some(&Given {
            layer: Layer::Launch,
            value: r#"{ agent = "careful", other = "edits" }"#.into(),
            file: None,
        }),
        "the mode as written and its layer"
    );
    ensure_eq!(
        agent.mode,
        Some(ModeStatus {
            passed: "careful".into(),
            entry: Some("agent".into()),
            read_back: true,
        }),
        "the agent's mode"
    );
    ensure_eq!(
        (
            json["settings"]["mode"].clone(),
            json["mode"]["entry"].clone()
        ),
        (
            serde_json::json!({"agent": "careful", "other": "edits"}),
            serde_json::json!("agent")
        ),
        "the table and the entry in the JSON form"
    );
    Ok(())
}

fn a_mode_not_read_back(_: &()) -> Outcome {
    let world = World::new();
    the_fakes_map(&world);
    let mut fix = launch("fix", "one", Some("mend it"));
    fix.every_stage = in_mode(Mode::Edits);
    let (agent, json) = fix_with_a_mode(&world, &fix)?;
    ensure_eq!(
        agent.mode.as_ref().map(|mode| mode.read_back),
        Some(false),
        "the mode read back"
    );
    ensure_eq!(
        json["mode"]["read_back"].clone(),
        serde_json::json!(false),
        "read_back in the JSON form"
    );
    Ok(())
}

/// The fake scripted to build every part: giving a channel, reading its mode
/// back, carrying a conversation and taking own settings beside the parts a new
/// fake builds.
pub(crate) fn building_every_part(world: &World) {
    world.agent.give_channel();
    world.agent.read_mode_back();
    world.agent.carry_to(
        flume_fakes::FakeAgent::LOGIN,
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    world.agent.take_own();
}

/// The place-status spec's scenario "A profile that offers no hooks".
fn a_profile_that_offers_no_hooks(_: &()) -> Outcome {
    let world = World::new();
    building_every_part(&world);
    world.agent.no_send_back();
    world.agent.no_guard();
    world.agent.no_on_quiet();
    let (agent, json) = fix_with_a_mode(&world, &launch("fix", "one", Some("mend it")))?;
    ensure_eq!(
        agent.degraded,
        [Part::SendBack, Part::Guard, Part::OnQuiet]
            .map(|part| DegradedPart {
                part,
                read: part.read().into(),
            })
            .to_vec(),
        "the agent's degraded parts"
    );
    ensure_eq!(
        json["degraded"].clone(),
        serde_json::json!([
            {
                "part": "send_back",
                "read": "not offered, so it may go quiet with its deliverable missing"
            },
            {
                "part": "guard",
                "read": "not offered, so nothing refuses its submitting, merging or pushing its place's branch"
            },
            {
                "part": "on_quiet",
                "read": "not offered, so the host's watch, or a command where none keeps watch, settles its place"
            }
        ]),
        "degraded in the JSON form"
    );
    Ok(())
}

/// The place-status spec's scenario "A profile that reads the five from
/// its terminal".
fn a_profile_that_reads_the_four_from_its_terminal(_: &()) -> Outcome {
    let world = World::new();
    building_every_part(&world);
    world
        .agent
        .reads_from_its_terminal(&flume_fakes::FakeAgent::FROM_TERMINAL);
    let (agent, json) = fix_with_a_mode(&world, &launch("fix", "one", Some("mend it")))?;
    let four = [Part::Received, Part::Asking, Part::OwnWork, Part::LastWords];
    ensure_eq!(
        agent.degraded,
        four.map(|part| DegradedPart {
            part,
            read: part.read().into(),
        })
        .to_vec(),
        "the agent's degraded parts"
    );
    ensure_eq!(
        json["degraded"].clone(),
        serde_json::json!([
            {
                "part": "received",
                "read": "read from the terminal, received once it sees the turn the sending began, the agent working or asking, within 60 seconds"
            },
            {
                "part": "asking",
                "read": "read from the terminal, asking while it reads the agent waiting on a question"
            },
            {
                "part": "own_work",
                "read": "read from the terminal, none once two settles a minute or more apart read the agent waiting, and running until then"
            },
            {
                "part": "last_words",
                "read": "read from the terminal, what it shows of the agent"
            }
        ]),
        "degraded in the JSON form"
    );
    Ok(())
}

/// The place-status spec's scenario "A profile that builds every part".
fn a_profile_that_builds_every_part(_: &()) -> Outcome {
    let world = World::new();
    building_every_part(&world);
    let (agent, json) = fix_with_a_mode(&world, &launch("fix", "one", Some("mend it")))?;
    ensure_eq!(agent.degraded, vec![], "the agent's degraded parts");
    ensure!(
        json.get("degraded").is_none(),
        "the JSON form holds degraded: {}",
        json["degraded"]
    );
    Ok(())
}

fn a_start_in_another_mode(_: &()) -> Outcome {
    let world = World::new();
    the_fakes_map(&world);
    world.agent.read_mode_back();
    let who = World::identity("fix", "one", "code", 1);
    world.agent.set_began_in(&who, "ask-each");
    world.agent.set_own_work(&who, Reading::Yes);
    let mut fix = launch("fix", "one", Some("mend it"));
    fix.every_stage = in_mode(Mode::Full);
    launched(&world.engine.launch(&fix))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    let status = world.status(&id)?;
    ensure_eq!(
        status
            .unsettled
            .iter()
            .map(|read| (read.stage.as_str(), read.start, read.unsettled.clone()))
            .collect::<Vec<_>>(),
        vec![(
            "code",
            1,
            Unsettled {
                mode: Some(ModeBegan {
                    asked: "all".into(),
                    began: Some("ask-each".into()),
                }),
                ..Unsettled::default()
            }
        )],
        "the start named with both modes and no variable"
    );
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    let read = &json["unsettled"][0];
    ensure_eq!(
        (
            read["mode"].clone(),
            read["missing"].clone(),
            read["different"].clone()
        ),
        (
            serde_json::json!({"asked": "all", "began": "ask-each"}),
            serde_json::json!([]),
            serde_json::json!([])
        ),
        "the start in the JSON form"
    );
    Ok(())
}

fn clues_in_status(_: &()) -> Outcome {
    let world = World::new();
    let one = world.begun("build", Some(Deliverable::TasksTicked), "one")?;
    let two = World::id("build", "two");
    launched(&world.engine.launch(&launch("build", "two", Some("x"))))?;
    world.settle(&two);
    let asking = World::identity("build", "two", "work", 1);
    world.terminal.set_state(&asking, AgentState::Working);
    world.settle(&one);
    world.settle(&two);
    let shown = world.terminal.shown();
    let (_, last) = shown.last().ok_or("nothing shown")?;
    let Answer::Status { places, host, .. } = world.engine().status(None) else {
        return Err("status refused".into());
    };
    let base = host.bases.first().ok_or("no base")?;
    ensure_eq!(host.bases.len(), 1, "the bases");
    ensure_eq!(base.base.as_str(), "main", "the base");
    ensure_eq!(base.count, last.base, "the count show was given");
    ensure_eq!(base.line, last.base.to_string(), "the count's line");
    ensure!(base.shown_at.is_some(), "the base's workspace unnamed");
    let two = places
        .iter()
        .find(|place| place.place == two)
        .ok_or("no place two")?;
    let clues = two.clues.as_ref().ok_or("no clues")?;
    ensure_eq!(
        (clues.title.as_str(), clues.display_agent.as_str()),
        ("work · working", "build--two"),
        "the title and the agent's name"
    );
    ensure_eq!(
        format!("{} · {}", last.stage, last.state),
        clues.title,
        "the title show was given"
    );
    ensure!(
        clues.shown_at.agent.is_some() && clues.shown_at.place.is_some(),
        "the place's tab or its agent's pane unnamed: {:?}",
        clues.shown_at
    );
    Ok(())
}

fn waiting_on_an_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("change", "plan");
    launched(&world.engine.launch(&launch("change", "plan", Some("x"))))?;
    world.settle(&id);
    let construct = World::identity("change", "plan", "construct", 1);
    let secret = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?
        .secret;
    world.host.advance(300);
    let asked = world.host.now();
    let question = "Which design does the brief mean: the queue,\nor the log?";
    let answer = world.engine.needs(
        &construct.to_string(),
        &secret.0,
        question,
        StopKind::NeedsAnswer,
    );
    ensure!(answer.refusal().is_none(), "the stop-short was refused");
    world.host.advance(60);
    world.settle(&id);
    ensure_eq!(
        world.status(&id)?.waiting_on,
        Some(WaitingOn {
            act: Act::Retry,
            stage: Some("construct".into()),
            why: Waits::Answer,
            since: Some(asked),
            words: Some(question.into()),
            open_until: Some(asked + KEEP_OPEN),
            closed: None,
        }),
        "the move the place waits on"
    );
    let json = status_json(&world, &id)?;
    ensure_eq!(
        (
            json["waiting_on"]["open_until"].clone(),
            json["waiting_on"].get("closed").cloned()
        ),
        (serde_json::json!(asked + KEEP_OPEN), None),
        "until when its agent is kept open, in the JSON form"
    );
    Ok(())
}

/// The change `plan` launched, its construct agent stopped short at the
/// time it gives with [`QUESTION`] and settled.
fn construct_asking(world: &World) -> Result<(PlaceId, Seconds), String> {
    let id = World::id("change", "plan");
    launched(&world.engine.launch(&launch("change", "plan", Some("x"))))?;
    world.settle(&id);
    let construct = World::identity("change", "plan", "construct", 1);
    let at = stops_short(world, &id, 0, &construct, QUESTION, StopKind::NeedsAnswer)?;
    world.settle(&id);
    Ok((id, at))
}

fn its_agent_let_go(_: &()) -> Outcome {
    let world = World::new();
    let (id, asked) = construct_asking(&world)?;
    world.host.advance(KEEP_OPEN);
    let past = world.host.now();
    world.settle(&id);
    let waiting = world
        .status(&id)?
        .waiting_on
        .ok_or("the place waits on nobody")?;
    ensure_eq!(
        (
            waiting.act,
            waiting.stage.as_deref(),
            waiting.why,
            waiting.since,
            waiting.words.as_deref()
        ),
        (
            Act::Retry,
            Some("construct"),
            Waits::Answer,
            Some(asked),
            Some(QUESTION)
        ),
        "the move the place waits on"
    );
    ensure_eq!(
        (waiting.open_until, waiting.closed),
        (
            None,
            Some(SessionClosed {
                at: past,
                by: ClosedBy::Time,
                ended_at: Some(past),
                left_in_pane: false,
            })
        ),
        "its agent kept open, or let go, and when it was ended"
    );
    let json = status_json(&world, &id)?;
    ensure_eq!(
        (
            json["waiting_on"].get("open_until").cloned(),
            json["waiting_on"]["closed"].clone()
        ),
        (
            None,
            serde_json::json!({ "at": past, "by": "time", "ended_at": past })
        ),
        "its agent let go, in the JSON form"
    );
    Ok(())
}

fn two_answers_in_one_session(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asking(&world, "one")?;
    let first = world.host.now();
    taken(
        &world
            .engine
            .retry(&id, Retry::Current, Some("notes.md".into()), false),
    )?;
    world.host.advance(5 * 60);
    let again = "And its text?";
    stops_short(
        &world,
        &id,
        0,
        &code("one", 1),
        again,
        StopKind::NeedsAnswer,
    )?;
    world.settle(&id);
    world.host.advance(60);
    let second = world.host.now();
    taken(&world.engine.message(&id, "the first line"))?;
    let handed = |at| {
        Some(Handed {
            sent_at: at,
            received_at: at,
        })
    };
    let status = world.status(&id)?;
    ensure_eq!(
        status.stages[0].answers,
        vec![
            SessionAnswer {
                question: Some(QUESTION.into()),
                answer: AnswerHeld {
                    words: "notes.md".into(),
                    act: Act::Retry,
                    at: first,
                    session: handed(first),
                    by: None,
                    key: None,
                },
            },
            SessionAnswer {
                question: Some(again.into()),
                answer: AnswerHeld {
                    words: "the first line".into(),
                    act: Act::Message,
                    at: second,
                    session: handed(second),
                    by: None,
                    key: None,
                },
            },
        ],
        "the answers code's start took in its session"
    );
    let json = status_json(&world, &id)?;
    ensure_eq!(
        json["stages"][0]["answers"].clone(),
        serde_json::json!([
            {
                "question": QUESTION,
                "words": "notes.md",
                "act": "retry",
                "at": first,
                "session": { "sent_at": first, "received_at": first },
            },
            {
                "question": again,
                "words": "the first line",
                "act": "message",
                "at": second,
                "session": { "sent_at": second, "received_at": second },
            },
        ]),
        "the answers in the JSON form"
    );
    Ok(())
}

fn the_moves_waited_on(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let work = World::identity("build", "one", "work", 1);
    ensure_eq!(world.status(&id)?.waiting_on, None, "a working place");
    world.terminal.kill(&work);
    world.settle(&id);
    let lost = world
        .status(&id)?
        .waiting_on
        .ok_or("a lost stage waits on nobody")?;
    ensure_eq!(
        (lost.act, lost.stage.as_deref(), lost.why),
        (Act::Retry, Some("work"), Waits::Lost),
        "a lost stage"
    );
    let id = world.begun("tend", Some(Deliverable::Commits), "two")?;
    ensure!(
        world.engine.stop(&id, true).refusal().is_none(),
        "the stop was refused"
    );
    let stopped = world
        .status(&id)?
        .waiting_on
        .ok_or("a stopped stage waits on nobody")?;
    ensure_eq!(
        (stopped.act, stopped.why),
        (Act::Retry, Waits::Stopped),
        "a stopped stage"
    );
    let id = world.begun("sweep", Some(Deliverable::Commits), "three")?;
    world.commit("sweep/three", &["swept.rs"]);
    world.settle(&id);
    let done = world
        .status(&id)?
        .waiting_on
        .ok_or("a delivered round waits on nobody")?;
    ensure_eq!(
        (done.act, done.stage, done.why),
        (Act::Done, None, Waits::Delivered),
        "a round delivered whose kind does not land"
    );
    Ok(())
}

fn places(answer: Answer) -> Result<Vec<PlaceStatus>, String> {
    match answer {
        Answer::Status { places, .. } => Ok(places),
        other => Err(format!("status answered {other:?}")),
    }
}

/// The calls that would start, message or write.
fn acting_calls(world: &World) -> (usize, usize, usize, usize) {
    (
        world.terminal.log.count("open"),
        world.terminal.log.count("send"),
        world.store.log.count("write") + world.store.log.count("remove"),
        world.queue.log.count("submit"),
    )
}

fn s14_asked_three_times(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::TasksTicked), "one")?;
    world.tick("build/one", "one", 1, 2);
    let before = acting_calls(&world);
    let line = places(world.engine().status(Some(&id)))?;
    let session = places(world.engine().status(Some(&id)))?;
    let sidebar = places(world.engine().status(Some(&id)))?;
    ensure_eq!(line, session, "two surfaces' answers");
    ensure_eq!(session, sidebar, "two surfaces' answers");
    ensure_eq!(
        acting_calls(&world),
        before,
        "calls that start, message or write"
    );
    Ok(())
}

fn a_change_ticked_between_asks(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::TasksTicked), "one")?;
    let work = World::identity("build", "one", "work", 1);
    world.terminal.set_state(&work, AgentState::Working);
    world.tick("build/one", "one", 1, 3);
    let before = acting_calls(&world);
    let first = world.status(&id)?;
    let head = world.tick("build/one", "one", 2, 3);
    let second = world.status(&id)?;
    let ticked = |status: &PlaceStatus| {
        status
            .tasks
            .as_ref()
            .map(|tasks| tasks.iter().filter(|task| task.ticked).count())
    };
    ensure_eq!(
        (ticked(&first), ticked(&second)),
        (Some(1), Some(2)),
        "the tasks ticked"
    );
    ensure_eq!(second.head, Some(head), "the head read");
    ensure_eq!(
        acting_calls(&world),
        before,
        "calls that start, message or write"
    );
    Ok(())
}

/// Status names each task of an agent's own work that its profile names,
/// with how long it had run when status read the place, and none once
/// its own work ends
/// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said).
fn an_agent_waiting_on_a_background_task(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    world.settle(&id);
    let code = World::identity("fix", "one", "code", 1);
    let since = world.host.now();
    world.agent.set_own_work(&code, Reading::Yes);
    world.agent.set_own_tasks(
        &code,
        vec![OwnTask {
            id: "b1".into(),
            description: Some("run the suite".into()),
            since: Some(since),
        }],
    );
    deliver_fix(&world, &id);
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    world.host.advance(16 * 3600 + 8 * 60);
    let status = world.status(&id)?;
    let agent = status.agent.clone().ok_or("status gives no agent")?;
    ensure_eq!(
        (agent.state, agent.own_work),
        (AgentState::Waiting, Reading::Yes),
        "the agent's state and own work"
    );
    ensure_eq!(
        agent.own_tasks,
        vec![OwnTaskStatus {
            id: "b1".into(),
            description: Some("run the suite".into()),
            since: Some(since),
            running: Some(58_080),
        }],
        "the agent's own tasks"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code, its agent not quiet"
    );
    world.agent.set_own_work(&code, Reading::No);
    world.agent.set_own_tasks(&code, vec![]);
    let status = world.status(&id)?;
    let agent = status.agent.clone().ok_or("status gives no agent")?;
    ensure_eq!(
        agent.own_tasks,
        Vec::<OwnTaskStatus>::new(),
        "the agent's own tasks once its own work ends"
    );
    Ok(())
}

fn every_fact_of_every_place(_: &()) -> Outcome {
    let world = World::new();
    let mut fix = launch("fix", "one", Some("x"));
    fix.mark = Some("team-a slot-2".into());
    launched(&world.engine.launch(&fix))?;
    launched(&world.engine.launch(&launch("change", "plan", Some("y"))))?;
    world.engine().settle(None);
    let fix_id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.refuse_act(&code, "a push of fix/one");
    let all = places(world.engine.status(None))?;
    ensure_eq!(all.len(), 2, "places");
    let one = all
        .iter()
        .find(|place| place.place == fix_id)
        .ok_or("no fix")?;
    ensure_eq!(
        (
            one.repository.as_str(),
            one.kind.as_str(),
            one.version,
            one.declared
        ),
        (REPOSITORY, "fix", 1, Declared::Flume),
        "the repository and kind"
    );
    ensure_eq!(
        (
            one.name.as_str(),
            one.branch.as_str(),
            one.base.as_str(),
            one.lands
        ),
        ("one", "fix/one", "main", true),
        "the name, branch, base and landing"
    );
    ensure_eq!(one.mark.as_deref(), Some("team-a slot-2"), "the mark");
    ensure_eq!(one.stages[0].starts, 1, "the code stage's starts");
    let agent = one.agent.clone().ok_or("no agent")?;
    ensure_eq!(agent.identity, code.to_string(), "the agent's identity");
    ensure_eq!(
        agent.settings.settings.program.as_deref(),
        Some("agent"),
        "the agent's settings"
    );
    ensure_eq!(agent.state, AgentState::Waiting, "the agent's state");
    ensure_eq!(one.delivered, Some(false), "whether the deliverable exists");
    let submission = one.submission.clone().ok_or("no submission")?;
    ensure_eq!(submission.read, SubmissionRead::None, "the submission");
    ensure_eq!(submission.submits, 0, "submissions");
    ensure!(!one.refused_acts.is_empty(), "no refused act");
    let plan = all
        .iter()
        .find(|place| place.kind == "change")
        .ok_or("no change")?;
    ensure!(plan.tasks.is_some(), "no tasks for a change's place");
    Ok(())
}

fn one_read_for_every_place(_: &()) -> Outcome {
    let world = World::new();
    for name in ["one", "two", "three"] {
        launched(&world.engine.launch(&launch("fix", name, Some("x"))))?;
    }
    world.engine().settle(None);
    let handed =
        world
            .queue
            .hand_submission(REPOSITORY, "fix/two", "main", SubmissionState::Waiting);
    world.queue.log.clear();
    world.terminal.log.clear();
    let all = places(world.engine.status(None))?;
    ensure_eq!(
        world.queue.log.of("read_submission"),
        vec![format!(
            "read_submission {REPOSITORY} fix/one fix/three fix/two"
        )],
        "the merge queue's reads"
    );
    for place in &all {
        let submission = place.submission.as_ref().ok_or("no submission")?;
        let expected = match place.name.as_str() {
            "two" => SubmissionRead::Found {
                submission: handed.clone(),
            },
            _ => SubmissionRead::None,
        };
        ensure_eq!(
            submission.read,
            expected,
            format!("{}'s submission", place.name)
        );
        ensure!(place.agent.is_some(), "{} has no agent", place.name);
    }
    ensure_eq!(
        world.terminal.log.count("state"),
        3,
        "the agents' states read"
    );
    Ok(())
}

fn one_reading_of_the_places(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    train_on(&world, "summer", "main")?;
    train_on(&world, "autumn", "main")?;
    launched(&world.engine.launch(&Launch {
        base: "train/spring".into(),
        ..launch("fix", "one", Some("x"))
    }))?;
    let one = World::id("fix", "one");
    let read_once = |asked: Option<&PlaceId>| -> Result<Vec<PlaceStatus>, String> {
        world.store.log.clear();
        world.drive.log.clear();
        let given = places(world.engine.status(asked))?;
        ensure_eq!(
            (
                world.store.log.count("read_every"),
                world.drive.log.count("places_of")
            ),
            (1, 1),
            format!("the readings of every place, and of the drive's, asked {asked:?}")
        );
        Ok(given)
    };
    let all = read_once(None)?;
    ensure_eq!(all.len(), 4, "the places given");
    for place in &all {
        let expected = match place.name.as_str() {
            "spring" => Some(vec![one.clone()]),
            "one" => None,
            _ => Some(vec![]),
        };
        ensure_eq!(
            place.on_branch,
            expected,
            format!("{}'s on_branch", place.name)
        );
    }
    let alone = read_once(Some(&spring))?;
    ensure_eq!(
        alone[0].on_branch,
        Some(vec![one.clone()]),
        "spring's on_branch, asked alone"
    );
    launched(&world.engine.launch(&Launch {
        base: "train/spring".into(),
        ..launch("fix", "two", Some("x"))
    }))?;
    let again = read_once(Some(&spring))?;
    ensure_eq!(
        again[0].on_branch,
        Some(vec![one.clone(), World::id("fix", "two")]),
        "spring's on_branch once another place was launched on it"
    );
    let landed = World::id("fix", "three");
    launched(&world.engine.launch(&Launch {
        recipients: vec!["bomdrive".into()],
        ..launch("fix", "three", Some("x"))
    }))?;
    world.settle(&landed);
    world.commit("fix/three", &["three.rs"]);
    world.settle(&landed);
    let tidied = read_once(Some(&landed))?;
    ensure!(
        matches!(
            tidied.as_slice(),
            [place] if place.name == "three" && matches!(place.phase, Phase::Tidied { .. })
        ),
        "the tidied place, asked alone: {tidied:?}"
    );
    Ok(())
}

fn a_line_in_status(_: &()) -> Outcome {
    let world = World::new();
    let id = super::account_pools::begun_fix(&world, "parser")?;
    let status = world.status(&id)?;
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    let line = json["line"].as_object().ok_or("no line in the JSON form")?;
    // The fields as a set: the JSON form keeps them in the order written.
    let mut fields: Vec<&str> = line.keys().map(String::as_str).collect();
    fields.sort_unstable();
    ensure_eq!(
        fields,
        vec!["full", "kind", "name", "run", "short", "stage", "state", "tasks"],
        "the line's fields"
    );
    ensure_eq!(
        status.line.full.as_str(),
        "fix--parser · fix@1 · code · run 1 · working",
        "the line in full"
    );
    Ok(())
}

fn a_line_field_dropped(_: &()) -> Outcome {
    use super::answers::{full, missing};
    let (name, answer) = full().remove(0);
    for (field, path) in [
        ("line", "status.places[].line"),
        ("short", "status.places[].line.short"),
    ] {
        let mut json: serde_json::Value =
            serde_json::from_str(&answer.to_json()).map_err(|error| error.to_string())?;
        let place = &mut json["status"]["places"][0];
        let holder = if field == "line" {
            place
        } else {
            &mut place["line"]
        };
        holder
            .as_object_mut()
            .ok_or("no object")?
            .remove(field)
            .ok_or("no such field")?;
        let missed = missing(name, &json);
        ensure!(
            missed.contains(&format!("the answer status lacks its field {path}")),
            "the fields missed: {missed:?}"
        );
    }
    Ok(())
}

fn a_popup_with_no_key(_: &()) -> Outcome {
    use crate::fake_harness::SETUP;
    let world = World::new();
    let id = super::account_pools::begun_fix(&world, "parser")?;
    world.terminal.set_setup(&[SETUP]);
    let sends = |world: &World| {
        (
            world.terminal.log.count("send"),
            world.terminal.log.count("send_to"),
            world.terminal.every_notice().len(),
        )
    };
    let before = sends(&world);
    let Answer::Status { host, .. } = world.engine().status(Some(&id)) else {
        return Err("status refused".into());
    };
    ensure_eq!(
        host.terminal_setup,
        vec![SETUP.to_string()],
        "the host's terminal setup"
    );
    ensure_eq!(sends(&world), before, "what was sent to a pane");
    Ok(())
}

fn the_terminals_setup(_: &()) -> Outcome {
    use crate::fake_harness::SETUP;
    let world = World::new();
    world.begun("build", Some(Deliverable::Commits), "one")?;
    world.terminal.set_setup(&[SETUP]);
    let calls = |world: &World| {
        ["open", "send", "close"].map(|operation| world.terminal.log.count(operation))
    };
    let before = calls(&world);
    let Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("status refused".into());
    };
    ensure_eq!(
        host.terminal_setup,
        vec![SETUP.to_string()],
        "the host's terminal setup"
    );
    ensure_eq!(calls(&world), before, "the opens, sends and closes");
    Ok(())
}

fn a_place_gone(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    world.engine.drop_place(&id, true);
    // Its drop's end is pending for its recipient until it collects it,
    // and the settle after that removes the document
    // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    world.engine.inbox(CALLER, None, true);
    world.engine.settle(None);
    let reason = refused(&world.engine.status(Some(&id)))?;
    ensure!(
        reason.contains(&id.0),
        "the refusal names not the place: {reason}"
    );
    ensure!(
        places(world.engine.status(None))?.is_empty(),
        "a gone place is answered for"
    );
    Ok(())
}

fn a_stalled_place_with_a_pending_end(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    super::role_waking::answerer_behind(&world, DEFAULT_STREAM);
    let (id, asked) =
        super::caller_waits::construct_asks(&world, "plan", &["ops", "madswan/planner"], None)?;
    world.reads("ops");
    world.host.advance(STALL_AFTER);
    let stalled_at = world.host.now();
    world.settle(&id);
    world.host.advance(30);
    let confirmed_at = world.host.now();
    world.confirm("ops", "change--plan", &[&format!("stall/{asked}")])?;
    let status = world.status(&id)?;
    let waiting = status.waiting_on.ok_or("the place waits on nobody")?;
    ensure_eq!(
        (
            waiting.act,
            waiting.stage.as_deref(),
            waiting.why,
            waiting.since
        ),
        (Act::Retry, Some("construct"), Waits::Answer, Some(asked)),
        "the move and since when"
    );
    ensure!(status.stalled, "status does not say stalled");
    let stall = status
        .ends
        .iter()
        .find(|end| matches!(end.end.of, EndOf::Stall { .. }))
        .ok_or("no stall among the ends")?;
    ensure_eq!(
        stall
            .deliveries
            .iter()
            .map(|delivery| (delivery.recipient.as_str(), delivery.at))
            .collect::<Vec<_>>(),
        vec![("ops", stalled_at)],
        "the stall's deliveries"
    );
    ensure_eq!(
        stall.pending_for,
        vec![
            "madswan/planner".to_string(),
            "default/operator".to_string()
        ],
        "pending for"
    );
    let key = stall.delivery.clone().ok_or("no delivery of the stall")?;
    ensure_eq!(
        stall.number,
        world
            .owing()
            .deliveries
            .get(&key)
            .map(|delivery| delivery.number),
        "the stall's number"
    );
    ensure!(stall.number.is_some(), "no number of the stall");
    ensure_eq!(
        stall.confirmed,
        vec![ConfirmedBy {
            recipient: "ops".into(),
            at: confirmed_at,
        }],
        "the stall delivered to ops by its position, with when"
    );
    ensure!(
        stall
            .owed
            .iter()
            .any(|owed| owed.recipient == "madswan/planner" && !owed.known),
        "the stall owed to madswan/planner, a name never confirmed under: {:?}",
        stall.owed
    );
    Ok(())
}

fn status_mid_stage(_: &()) -> Outcome {
    use super::repeating_stages::{branch, code_begun, GROUPS};
    let world = World::new();
    let id = code_begun(&world, "plan", &[])?;
    world.tick_groups(&branch("plan"), "plan", GROUPS, 2);
    world.settle(&id);
    let status = world.status(&id)?;
    let code = status
        .stages
        .iter()
        .find(|stage| stage.name == "code")
        .ok_or("no code stage")?;
    let json = serde_json::to_value(code).map_err(|error| error.to_string())?;
    ensure_eq!(
        json["group"],
        serde_json::json!({"place": 2, "of": 3, "number": "2", "title": "Two"}),
        "the group in the JSON form"
    );
    ensure_eq!(code.label(), "code 2/3", "the stage in the person's form");
    ensure!(
        status
            .stages
            .iter()
            .filter(|stage| stage.name != "code")
            .all(|stage| stage.group.is_none()),
        "a stage that does not repeat names a group"
    );
    let clues = status.clues.ok_or("no clues")?;
    ensure!(
        clues.title.starts_with("code 2/3 · "),
        "the clue's title: {}",
        clues.title
    );
    let shown = world.terminal.shown();
    let (_, last) = shown.last().ok_or("nothing shown")?;
    ensure_eq!(last.stage.as_str(), "code 2/3", "the stage show was given");
    Ok(())
}

fn a_group_added_mid_stage(_: &()) -> Outcome {
    use super::repeating_stages::{branch, code_begun, GROUPS};
    let world = World::new();
    let id = code_begun(&world, "plan", &[])?;
    world.tick_groups(&branch("plan"), "plan", GROUPS, 2);
    world.settle(&id);
    let mut four = GROUPS.to_vec();
    four.push(("4", "Four", 1));
    world.tick_groups(&branch("plan"), "plan", &four, 3);
    let group = world.status(&id)?.stages[1]
        .group
        .clone()
        .ok_or("code names no group")?;
    ensure_eq!(
        (group.place, group.of),
        (2, 4),
        "the group's place and the count, read at the head"
    );
    Ok(())
}

fn a_stage_that_moved(_: &()) -> Outcome {
    let world = World::new();
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("work-1", None), account("work-2", None)],
    );
    world.host.set_host_pool(Some("work"));
    let id = fix_in(&world, None, "one")?;
    spent(&world, "work", "work-1", world.host.now() + 3600);
    world
        .terminal
        .kill(&World::identity("fix", "one", "code", 1));
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "code once its agent ended"
    );
    world.host.advance(30);
    let answer = world
        .engine()
        .retry(&id, Retry::Stage("code".into()), None, false);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    let status = world.status(&id)?;
    ensure_eq!(
        status.agent.and_then(|agent| agent.account),
        Some(AccountHeld {
            pool: "work".into(),
            name: "work-2".into(),
            from: AccountFrom::Strategy,
            pool_from: Some(PoolFrom::Host),
        }),
        "the agent's account"
    );
    let at = world.host.now();
    let moved = |on| MoveStatus {
        moved: AccountMove {
            on,
            from: "work-1".into(),
            to: "work-2".into(),
            why: MoveWhy::Spent,
            at,
            carried: None,
            window: None,
            until: None,
        },
        cache: Cache::Lost,
    };
    ensure_eq!(
        status.moves,
        vec![moved(MoveOn::Stage {
            stage: "code".into()
        })],
        "the place's moves"
    );
    Ok(())
}

fn two_programs_of_one_place(_: &()) -> Outcome {
    let world = World::new();
    two_programs(&world, None);
    spent(&world, "work", "agent-1", world.host.now() + 3600);
    let id = of_the_surfaces(&world, "two", "a", None)?;
    code_delivered(&world, &id, "a")?;
    let code = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .and_then(|start| start.account);
    ensure_eq!(
        code,
        Some(AccountHeld {
            pool: "work".into(),
            name: "agent-2".into(),
            from: AccountFrom::Strategy,
            pool_from: Some(PoolFrom::Host),
        }),
        "code's account"
    );
    let json = status_json(&world, &id)?;
    ensure_eq!(
        json["moves"],
        serde_json::json!([]),
        "the place's moves in the JSON form"
    );
    ensure_eq!(
        (
            json["agent"]["stage"].as_str(),
            json["agent"]["program"].as_str(),
            json["agent"]["account"]["name"].as_str(),
            json["agent"]["account"]["from"].as_str(),
        ),
        (
            Some("review"),
            Some("other"),
            Some("other-1"),
            Some("strategy")
        ),
        "the review's agent and its account in the JSON form"
    );
    Ok(())
}

/// The held state of the place `id` as an earlier version wrote it: its
/// JSON as `change` makes it of the JSON the store holds now.
fn as_written_before(
    world: &World,
    id: &PlaceId,
    change: impl FnOnce(&mut serde_json::Value),
) -> Outcome {
    let held = world.held(id).ok_or("no held state")?;
    let mut json = serde_json::to_value(&held).map_err(|error| error.to_string())?;
    change(&mut json);
    let held: HeldState = serde_json::from_value(json).map_err(|error| error.to_string())?;
    world.store.put(id, held);
    Ok(())
}

fn an_intent_that_moved_for_one_program(_: &()) -> Outcome {
    let world = World::new();
    two_programs(&world, None);
    spent(&world, "work", "agent-1", world.host.now() + 3600);
    let id = of_the_surfaces(&world, "two", "b", None)?;
    code_delivered(&world, &id, "b")?;
    let at = world.host.now();
    let moved = serde_json::json!({
        "on": "intent",
        "program": "agent",
        "from": "agent-1",
        "to": "agent-2",
        "why": "spent",
        "at": at,
    });
    as_written_before(&world, &id, |json| {
        json["place"]["stream"]["from"] = "intent".into();
        json["moves"] = serde_json::json!([moved.clone()]);
        if let Some(review) = json["stages"]
            .as_array_mut()
            .and_then(|stages| stages.iter_mut().find(|stage| stage["name"] == "review"))
        {
            review["start"]["account"]["from"] = "affinity".into();
        }
    })?;
    let status = world.status(&id)?;
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    ensure_eq!(
        json["stream"]["from"].as_str(),
        Some("intent"),
        "the place's stream's source in the JSON form"
    );
    let mut given = moved;
    given["cache"] = "lost".into();
    ensure_eq!(
        json["moves"],
        serde_json::json!([given]),
        "the place's moves in the JSON form"
    );
    ensure_eq!(
        (
            json["agent"]["stage"].as_str(),
            json["agent"]["program"].as_str(),
            json["agent"]["account"]["name"].as_str(),
            json["agent"]["account"]["from"].as_str(),
        ),
        (
            Some("review"),
            Some("other"),
            Some("other-1"),
            Some("affinity")
        ),
        "the review's agent and its account in the JSON form"
    );
    let words = status.moves.first().map(MoveStatus::words);
    ensure!(
        words.as_deref().is_some_and(
            |words| words.starts_with("the intent moved for agent from agent-1 to agent-2")
        ),
        "the move's words: {words:?}"
    );
    Ok(())
}

fn a_pool_with_a_spent_account(_: &()) -> Outcome {
    let world = World::new();
    let mut work_1 = account("work-1", Some(4));
    work_1
        .env
        .insert("AGENT_TOKEN".into(), "a-token-of-the-account".into());
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![work_1, account("work-2", None)],
    );
    world.host.set_host_pool(Some("work"));
    let until = world.host.now() + 2 * 3600;
    spent(&world, "work", "work-2", until);
    fix_in(&world, None, "one")?;
    fix_in(&world, None, "two")?;
    let host = host(&world)?;
    // The account's starts are the host's starts on it.
    let on_work_1: Vec<HoldingStart> = host
        .holding
        .iter()
        .filter(|start| {
            start
                .account
                .as_ref()
                .is_some_and(|account| account.pool == "work" && account.name == "work-1")
        })
        .cloned()
        .collect();
    ensure_eq!(on_work_1.len(), 2, "the host's starts on work-1");
    ensure_eq!(
        host.pools,
        vec![PoolStatus {
            name: "work".into(),
            strategy: Strategy::FillFirst,
            threshold: 100,
            accounts: vec![
                AccountStatus {
                    name: "work-1".into(),
                    program: "agent".into(),
                    running: 2,
                    holding: on_work_1,
                    bound: Some(4),
                    spent_until: None,
                    spent_unread: None,
                    spent_window: None,
                    reading: Some(ReadingStatus::Unread {
                        unread: flume_core::NONE_REPORTED.into(),
                    }),
                    usage_unread: None,
                    past: None,
                    home: None,
                    home_unread: None,
                },
                AccountStatus {
                    name: "work-2".into(),
                    program: "agent".into(),
                    running: 0,
                    holding: vec![],
                    bound: None,
                    spent_until: Some(until),
                    spent_unread: None,
                    spent_window: None,
                    reading: Some(ReadingStatus::Unread {
                        unread: flume_core::NONE_REPORTED.into(),
                    }),
                    usage_unread: None,
                    past: None,
                    home: None,
                    home_unread: None,
                },
            ],
        }],
        "the host's pools"
    );
    let answer = world.engine().status(None).to_json();
    ensure!(
        !answer.contains("a-token-of-the-account"),
        "status gives a value of an account's environment"
    );
    Ok(())
}

fn a_pool_with_readings(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let seventeen = now + 2 * 3600;
    pool_at(
        &world,
        "work",
        Strategy::MostLeft,
        None,
        ["work-1", "work-2", "work-3"]
            .into_iter()
            .map(|name| account(name, None))
            .collect(),
    );
    reads(
        &world,
        "work-1",
        now - 120,
        vec![window("five_hour", 4_200, Some(seventeen))],
    );
    reads(
        &world,
        "work-2",
        now - 20 * 60,
        vec![window("five_hour", 1_250, Some(seventeen))],
    );
    let json = serde_json::to_value(host(&world)?).map_err(|error| error.to_string())?;
    let unbound = |name: &str, reading| {
        serde_json::json!({
            "name": name,
            "program": "agent",
            "running": 0,
            "holding": [],
            "bound": null,
            "spent_until": null,
            "reading": reading,
            "home": null,
        })
    };
    ensure_eq!(
        json["pools"],
        serde_json::json!([{
            "name": "work",
            "strategy": "most-left",
            "threshold": 100,
            "accounts": [
                unbound("work-1", serde_json::json!({
                    "read_at": now - 120,
                    "age": 120,
                    "agent": READER,
                    "session": READER_SESSION,
                    "fresh": true,
                    "windows": [{"name": "five_hour", "used": 42, "resets_at": seventeen, "past": false}],
                })),
                unbound("work-2", serde_json::json!({
                    "read_at": now - 20 * 60,
                    "age": 20 * 60,
                    "agent": READER,
                    "session": READER_SESSION,
                    "fresh": false,
                    "windows": [{"name": "five_hour", "used": 12.5, "resets_at": seventeen, "past": false}],
                })),
                unbound("work-3", serde_json::json!({
                    "unread": "no session flume started has reported its windows",
                })),
            ],
        }]),
        "the host's pools in the JSON form"
    );
    let answer = world.engine().status(None).to_json();
    ensure!(
        !answer.contains(&world.store.folder(&World::id("fix", "reader")))
            && !answer.contains("accounts/work"),
        "status gives a path: {answer}"
    );
    Ok(())
}

/// The account `name` of `agent` whose `FAKE_HOME` is `home`.
fn at_home(name: &str, home: &str) -> Account {
    let mut account = account(name, None);
    account.env.insert("FAKE_HOME".into(), home.into());
    account
}

/// A world whose fake agent names `FAKE_HOME` as its home's variable and
/// whose login environment's `HOME` is `/home/op`, with the host's pool
/// `work` of `accounts`.
fn homes(accounts: Vec<Account>) -> World {
    let world = World::new();
    world.agent.read_home_from("FAKE_HOME");
    world.host.set_login("HOME", Some("/home/op"));
    pool_at(&world, "work", Strategy::FillFirst, None, accounts);
    world
}

/// The JSON form of the host's pool `work`'s accounts.
fn accounts_json(world: &World) -> Result<Vec<serde_json::Value>, String> {
    let json = serde_json::to_value(host(world)?).map_err(|error| error.to_string())?;
    json["pools"][0]["accounts"]
        .as_array()
        .cloned()
        .ok_or_else(|| format!("no accounts in {json}"))
}

/// Each account's home: work-1's `FAKE_HOME` is read against the login
/// environment's `HOME`. work-2's none, work-3's empty and other-1's, of a
/// program whose profile names no variable, give no home. No form gives
/// the token (status-names-each-accounts-configuration-home).
fn each_accounts_home(_: &()) -> Outcome {
    let mut work_1 = at_home("work-1", "~/.agent-work-1");
    work_1
        .env
        .insert("AGENT_TOKEN".into(), "a-token-of-the-account".into());
    let other_1 = Account {
        program: "other".into(),
        ..at_home("other-1", "~/.other")
    };
    let world = homes(vec![
        work_1,
        account("work-2", None),
        at_home("work-3", ""),
        other_1,
    ]);
    world.resolver.bind_agent(
        "other",
        std::sync::Arc::new(flume_fakes::FakeAgent::new(world.terminal.clone())),
    );
    let accounts = accounts_json(&world)?;
    ensure_eq!(accounts.len(), 4, "the pool's accounts");
    for (account, name, home) in [
        (
            &accounts[0],
            "work-1",
            serde_json::json!("/home/op/.agent-work-1"),
        ),
        (&accounts[1], "work-2", serde_json::Value::Null),
        (&accounts[2], "work-3", serde_json::Value::Null),
        (&accounts[3], "other-1", serde_json::Value::Null),
    ] {
        ensure_eq!(account["name"], serde_json::json!(name), "the account");
        ensure_eq!(account.get("home"), Some(&home), format!("{name}'s home"));
        ensure!(
            account.get("home_unread").is_none(),
            "{name} gives why it has no home: {account}"
        );
    }
    let answer = world.engine().status(None).to_json();
    ensure!(
        !answer.contains("a-token-of-the-account"),
        "status gives a value of an account's environment"
    );
    ensure!(
        !answer.contains(".other") && !answer.contains("~/.agent-work-1"),
        "status gives a variable's value as written, or a home its profile names no variable for: {answer}"
    );
    Ok(())
}

/// A home the login environment cannot read: work-4's `FAKE_HOME` names
/// `$WORK_HOMES`, which the login environment lacks, so it gives no home
/// and why. work-1, with a home, and work-2, with none, give no why.
fn a_home_the_login_environment_cannot_read(_: &()) -> Outcome {
    let world = homes(vec![
        at_home("work-1", "~/.agent-work-1"),
        account("work-2", None),
        at_home("work-4", "$WORK_HOMES/four"),
    ]);
    world.host.set_login("WORK_HOMES", None);
    let accounts = accounts_json(&world)?;
    ensure_eq!(
        accounts[2],
        serde_json::json!({
            "name": "work-4",
            "program": "agent",
            "running": 0,
            "holding": [],
            "bound": null,
            "spent_until": null,
            "reading": {"unread": flume_core::NONE_REPORTED},
            "home": null,
            "home_unread": "env.FAKE_HOME names $WORK_HOMES, which the host user's login environment lacks",
        }),
        "work-4 in the JSON form"
    );
    for account in &accounts[..2] {
        ensure!(
            account.get("home_unread").is_none(),
            "an account with a home or none gives why: {account}"
        );
    }
    ensure_eq!(
        accounts[0]["home"],
        serde_json::json!("/home/op/.agent-work-1"),
        "work-1's home"
    );
    let answer = world.engine().status(None).to_json();
    ensure!(
        !answer.contains("/four"),
        "status gives work-4's value: {answer}"
    );
    Ok(())
}

/// The home given and its variable masked: a fix's code agent on work-1,
/// whose `FAKE_HOME` names its home, gives the variable from `account` as
/// `<set>`. The home is given once, as work-1's among the host's pools
/// (status-names-each-accounts-configuration-home).
fn the_home_given_and_its_variable_masked(_: &()) -> Outcome {
    let world = homes(vec![at_home("work-1", "~/.agent-work-1")]);
    let id = fix_in(&world, None, "one")?;
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-1"),
        "the code agent's account"
    );
    let agent = world.status(&id)?.agent.ok_or("no agent")?;
    ensure_eq!(
        agent.settings.env.get("FAKE_HOME").map(String::as_str),
        Some(SET),
        "the agent's variable, by name and <set>"
    );
    ensure_eq!(
        agent.settings.from.get("env.FAKE_HOME"),
        Some(&Given {
            layer: Layer::Account,
            value: SET.into(),
            file: None,
        }),
        "the variable's source, its value unsaid"
    );
    ensure_eq!(
        accounts_json(&world)?[0]["home"],
        serde_json::json!("/home/op/.agent-work-1"),
        "work-1's home"
    );
    for answer in [
        world.engine().status(None).to_json(),
        world.engine().status(Some(&id)).to_json(),
    ] {
        ensure_eq!(
            answer.matches("/home/op/.agent-work-1").count(),
            1,
            format!("the home given but once as work-1's: {answer}")
        );
        ensure!(
            !answer.contains("~/.agent-work-1"),
            "status gives the variable as written: {answer}"
        );
    }
    Ok(())
}

fn an_account_past_its_threshold(_: &()) -> Outcome {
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
        now,
        vec![
            window("5-hour", 3_000, Some(now + 3600)),
            window("7-day", 9_500, Some(monday)),
        ],
    );
    let json = serde_json::to_value(host(&world)?).map_err(|error| error.to_string())?;
    let accounts = &json["pools"][0]["accounts"];
    ensure_eq!(
        accounts[0]["past"],
        serde_json::json!({"window": "7-day", "until": monday}),
        "what holds work-1 past its threshold"
    );
    ensure_eq!(
        accounts[0]["reading"]["windows"],
        serde_json::json!([
            {"name": "5-hour", "used": 30, "resets_at": now + 3600, "past": false},
            {"name": "7-day", "used": 95, "resets_at": monday, "past": true},
        ]),
        "work-1's windows"
    );
    ensure_eq!(
        (accounts[1].get("past"), &accounts[1]["reading"]),
        (
            None,
            &serde_json::json!({"unread": "no session flume started has reported its windows"})
        ),
        "work-2, for which no session has reported"
    );
    Ok(())
}

fn a_stages_move_past_a_threshold(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let seventeen = now + 2 * 3600;
    pool_at(
        &world,
        "work",
        Strategy::FillFirst,
        Some(90),
        vec![account("work-1", None), account("work-2", None)],
    );
    let id = fix_in(&world, None, "one")?;
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-1"),
        "code's first account"
    );
    reads(
        &world,
        "work-1",
        now,
        vec![window("5-hour", 9_200, Some(seventeen))],
    );
    world
        .terminal
        .kill(&World::identity("fix", "one", "code", 1));
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "code once its agent ended"
    );
    let answer = world
        .engine()
        .retry(&id, Retry::Stage("code".into()), None, false);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    let status = world.status(&id)?;
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    ensure_eq!(
        json["moves"],
        serde_json::json!([{
            "on": "stage",
            "stage": "code",
            "from": "work-1",
            "to": "work-2",
            "why": "threshold",
            "at": now,
            "window": "5-hour",
            "until": seventeen,
            "cache": "lost",
        }]),
        "the place's moves in the JSON form"
    );
    let words = status.moves.first().map(MoveStatus::words);
    ensure!(
        words.as_deref().is_some_and(|words| words.starts_with(&format!(
            "code moved from work-1 to work-2 at {now}, work-1 past its threshold in 5-hour until {seventeen},"
        ))),
        "the move in the person's form: {words:?}"
    );
    Ok(())
}

fn an_intents_move_past_a_threshold(_: &()) -> Outcome {
    let world = World::new();
    let now = world.host.now();
    let seventeen = now + 2 * 3600;
    let id = fix_in(&world, None, "one")?;
    let moved = serde_json::json!({
        "on": "intent",
        "program": "agent",
        "from": "work-1",
        "to": "work-2",
        "why": "threshold",
        "at": now,
        "window": "5-hour",
        "until": seventeen,
    });
    as_written_before(&world, &id, |json| {
        json["moves"] = serde_json::json!([moved.clone()]);
    })?;
    let status = world.status(&id)?;
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    let mut given = moved;
    given["cache"] = "lost".into();
    ensure_eq!(
        json["moves"],
        serde_json::json!([given]),
        "the place's moves in the JSON form"
    );
    let words = status.moves.first().map(MoveStatus::words);
    ensure!(
        words.as_deref().is_some_and(|words| words.starts_with(&format!(
            "the intent moved for agent from work-1 to work-2 at {now}, work-1 past its threshold in 5-hour until {seventeen},"
        ))),
        "the move in the person's form: {words:?}"
    );
    Ok(())
}

fn a_move_recorded_before(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_in(&world, None, "one")?;
    let before = serde_json::json!({
        "on": "stage",
        "stage": "code",
        "from": "work-1",
        "to": "work-2",
        "why": "spent",
        "at": world.host.now(),
    });
    let mut held = world.held(&id).ok_or("no held state")?;
    held.moves
        .push(serde_json::from_value(before.clone()).map_err(|error| error.to_string())?);
    world.seed(&id, held);
    let status = world.status(&id)?;
    ensure_eq!(
        status
            .moves
            .iter()
            .map(|moved| (moved.moved.window.clone(), moved.moved.until))
            .collect::<Vec<_>>(),
        vec![(None, None)],
        "the move's window and end"
    );
    let words = status.moves[0].words();
    ensure!(
        words.contains("work-1 spent,") && !words.contains("threshold"),
        "the move in the person's form: {words}"
    );
    let mut given = before;
    given["cache"] = serde_json::json!("lost");
    ensure_eq!(
        serde_json::to_value(&status).map_err(|error| error.to_string())?["moves"],
        serde_json::json!([given]),
        "the move in the JSON form"
    );
    Ok(())
}

/// The fix `one`'s code under work-1 stopped at its usage limit and
/// started again on work-2, where the fake agent answers `carry`; its
/// status and that status in the JSON form.
fn moved_to_work_2(
    world: &World,
    carry: Carry,
) -> Result<(PlaceStatus, serde_json::Value), String> {
    fill_first_at_homes(world);
    world.agent.carry_to(&home("work-2"), carry);
    let id = begun_fix(world, "one")?;
    stops_at_limit(world, "one", 1, Some(world.host.now() + 3600));
    world.settle(&id);
    let status = world.status(&id)?;
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    Ok((status, json))
}

/// The move of code in a place's status.
fn code_moved(status: &PlaceStatus) -> Result<&MoveStatus, String> {
    status
        .moves
        .iter()
        .find(|moved| {
            moved.moved.on
                == MoveOn::Stage {
                    stage: "code".into(),
                }
        })
        .ok_or_else(|| "status gives no move of code".to_string())
}

fn a_carried_agent(_: &()) -> Outcome {
    let world = World::new();
    let (status, json) = moved_to_work_2(
        &world,
        Carry::Yes {
            session: "s-1".into(),
        },
    )?;
    ensure_eq!(
        json["agent"]["conversation"],
        serde_json::json!({"from": 1, "carried": true}),
        "the agent's conversation in the JSON form"
    );
    ensure_eq!(
        json["moves"][0]["carried"],
        serde_json::json!(true),
        "code's move in the JSON form"
    );
    let words = code_moved(&status)?.words();
    ensure!(
        words.starts_with("code moved from work-1 to work-2")
            && words.contains("its conversation with it"),
        "code's move in the person's form: {words}"
    );
    ensure!(
        !json.to_string().contains("/homes"),
        "status gives a configuration home's path"
    );
    Ok(())
}

fn a_conversation_that_stayed(_: &()) -> Outcome {
    let world = World::new();
    let (status, json) = moved_to_work_2(
        &world,
        Carry::No {
            why: UNREACHED.into(),
        },
    )?;
    ensure_eq!(
        json["agent"]["conversation"],
        serde_json::json!({"from": 1, "carried": false, "why": UNREACHED}),
        "the agent's conversation in the JSON form"
    );
    ensure!(
        UNREACHED.contains("CLAUDE_CONFIG_DIR") && !UNREACHED.contains('/'),
        "the why names no variable or names a path"
    );
    ensure_eq!(
        json["moves"][0]["carried"],
        serde_json::json!(false),
        "code's move in the JSON form"
    );
    let words = code_moved(&status)?.words();
    ensure!(
        words.contains("its conversation stayed behind"),
        "code's move in the person's form: {words}"
    );
    ensure!(
        !json.to_string().contains("/homes"),
        "status gives a configuration home's path"
    );
    Ok(())
}

fn a_carried_start_that_did_not_begin(_: &()) -> Outcome {
    let world = World::new();
    world.agent.carried_starts_end();
    let (status, json) = moved_to_work_2(
        &world,
        Carry::Yes {
            session: "s-1".into(),
        },
    )?;
    let ended = "the start that carried its conversation ended before it said it started";
    ensure_eq!(
        status
            .uncarried
            .iter()
            .map(|read| (read.stage.as_str(), read.start, read.words.as_str()))
            .collect::<Vec<_>>(),
        vec![("code", 2, ended)],
        "the place's carried starts that did not begin"
    );
    ensure_eq!(
        (
            json["agent"]["identity"].clone(),
            json["agent"]["conversation"].clone()
        ),
        (
            serde_json::json!(World::identity("fix", "one", "code", 3).to_string()),
            serde_json::json!({"from": 1, "carried": false, "why": ended})
        ),
        "the agent of start 3 and its conversation in the JSON form"
    );
    ensure_eq!(
        json["uncarried"][0]["words"],
        serde_json::json!(ended),
        "the place's carried start that did not begin in the JSON form"
    );
    Ok(())
}

const PLANNER: &str = "madswan/planner";

/// A source gives `address` the standing agent `agent` in the session
/// `madswan`, the stream its address names declared.
fn stands_in_madswan(world: &World, address: &str, agent: &str) {
    world
        .host
        .set_stream(stream_of(address), Some(Stream::default()));
    world.host.set_standing(
        address,
        Some(StandingAgent {
            source: "acme".into(),
            agent: agent.into(),
            session: Some("madswan".into()),
            answers: None,
            answerer: false,
        }),
    );
}

/// Two fixes for the planner delivered, their submissions held, while no
/// agent of its name stands, so both ends stand pending for it.
fn two_pending_for_the_planner(world: &World) -> Result<Vec<PlaceId>, String> {
    stands_in_madswan(world, PLANNER, "madswan-planner");
    world
        .queue
        .plan_submits(vec![flume_fakes::Plan::Hold, flume_fakes::Plan::Hold]);
    let mut places = vec![];
    for name in ["one", "two"] {
        let mut launch = launch("fix", name, Some("mend it"));
        launch.recipients = vec![PLANNER.into()];
        launched(&world.engine.launch(&launch))?;
        let id = World::id("fix", name);
        world.settle(&id);
        super::settling::deliver_fix(world, &id);
        world.settle(&id);
        places.push(id);
    }
    Ok(places)
}

/// The host's addresses as status gives them, by the address.
fn host_addresses(world: &World) -> Result<Vec<AddressStatus>, String> {
    match world.engine().status(None) {
        Answer::Status { host, .. } => Ok(host.addresses),
        other => Err(format!("status answered {other:?}")),
    }
}

/// The address `address` as status gives it.
fn address_status(world: &World, address: &str) -> Result<AddressStatus, String> {
    host_addresses(world)?
        .into_iter()
        .find(|status| status.address == address)
        .ok_or_else(|| format!("status gives no {address}"))
}

/// What the terminal found of the address's standing agent.
fn found(status: &AddressStatus) -> Result<StandingFound, String> {
    status
        .standing
        .as_ref()
        .map(|standing| standing.found.clone())
        .ok_or_else(|| format!("{} has no standing", status.address))
}

fn a_standing_agent_found(_: &()) -> Outcome {
    let world = World::new();
    let places = two_pending_for_the_planner(&world)?;
    let at = world
        .terminal
        .add_agent(Some("madswan"), "madswan-planner", AgentState::Waiting);
    let status = address_status(&world, PLANNER)?;
    let standing = status.standing.clone().ok_or("no standing")?;
    ensure_eq!(standing.agent, "madswan-planner", "the agent");
    ensure_eq!(standing.stream, "madswan", "the stream, its address's");
    ensure_eq!(
        standing.session,
        SessionHeld {
            name: Some("madswan".into()),
            from: SessionFrom::Role,
        },
        "the session"
    );
    ensure_eq!(standing.terminal.as_deref(), Some("fake"), "the terminal");
    ensure_eq!(
        standing.found,
        StandingFound::One {
            at,
            state: AgentState::Waiting,
        },
        "found"
    );
    ensure_eq!(
        status
            .pending
            .iter()
            .map(|end| (end.place.clone(), end.what.clone()))
            .collect::<Vec<_>>(),
        places
            .into_iter()
            .map(|id| (id, "code delivered".to_string()))
            .collect::<Vec<_>>(),
        "the ends pending"
    );
    ensure_eq!(status.role, None, "its run's entry");
    ensure_eq!(status.unwoken, None, "why it was not woken");
    ensure!(
        world.terminal.every_notice().is_empty(),
        "status sent a notice"
    );
    Ok(())
}

fn none_of_the_name(_: &()) -> Outcome {
    let world = World::new();
    two_pending_for_the_planner(&world)?;
    world
        .terminal
        .add_agent(Some("madswan"), "madswan-ops", AgentState::Waiting);
    let status = address_status(&world, PLANNER)?;
    ensure_eq!(found(&status)?, StandingFound::None, "found");
    ensure_eq!(status.pending.len(), 2, "the ends pending");
    Ok(())
}

fn more_than_one_of_the_name(_: &()) -> Outcome {
    let world = World::new();
    two_pending_for_the_planner(&world)?;
    for _ in 0..2 {
        world
            .terminal
            .add_agent(Some("madswan"), "madswan-planner", AgentState::Waiting);
    }
    let status = address_status(&world, PLANNER)?;
    ensure_eq!(
        found(&status)?,
        StandingFound::Several { count: 2 },
        "found"
    );
    Ok(())
}

fn a_part_not_read(_: &()) -> Outcome {
    let world = World::new();
    stands_in_madswan(&world, PLANNER, "madswan-planner");
    world
        .terminal
        .refuse_agents_in(Some("madswan"), "the part madswan answered nothing");
    let status = address_status(&world, PLANNER)?;
    ensure_eq!(
        found(&status)?,
        StandingFound::Unread {
            reason: "the part madswan answered nothing".into(),
        },
        "found"
    );
    Ok(())
}

fn a_standing_address_with_nothing_pending(_: &()) -> Outcome {
    let world = World::new();
    stands_in_madswan(&world, "madswan/ops", "madswan-ops");
    world
        .terminal
        .add_agent(Some("madswan"), "madswan-ops", AgentState::Working);
    let status = address_status(&world, "madswan/ops")?;
    ensure_eq!(status.pending.len(), 0, "the ends pending");
    let standing = status.standing.ok_or("no standing")?;
    ensure_eq!(standing.agent, "madswan-ops", "the agent");
    ensure!(
        matches!(
            standing.found,
            StandingFound::One {
                state: AgentState::Working,
                ..
            }
        ),
        "found: {:?}",
        standing.found
    );
    Ok(())
}

fn two_addresses_in_one_session(_: &()) -> Outcome {
    let world = World::new();
    stands_in_madswan(&world, PLANNER, "madswan-planner");
    stands_in_madswan(&world, "madswan/ops", "madswan-ops");
    world
        .terminal
        .add_agent(Some("madswan"), "madswan-planner", AgentState::Waiting);
    world
        .terminal
        .add_agent(Some("madswan"), "madswan-ops", AgentState::Asking);
    world.terminal.log.clear();
    let addresses = host_addresses(&world)?;
    ensure_eq!(
        addresses
            .iter()
            .map(|status| status.address.as_str())
            .collect::<Vec<_>>(),
        vec!["madswan/ops", PLANNER],
        "the addresses"
    );
    for status in &addresses {
        ensure!(
            matches!(found(status)?, StandingFound::One { .. }),
            "{} found: {:?}",
            status.address,
            status.standing
        );
    }
    ensure_eq!(
        world.terminal.log.of("agents_in"),
        vec!["agents_in madswan".to_string()],
        "the parts the terminal was asked for"
    );
    Ok(())
}

/// The fake agent carries a lost start's conversation to the account at
/// `name`'s home with the session `s-1`.
fn carries_lost_to(world: &World, name: &str) {
    world.agent.carry_to(
        &home(name),
        Carry::Yes {
            session: "s-1".into(),
        },
    );
}

/// The place's status as its JSON form gives it.
fn status_json(world: &World, id: &PlaceId) -> Result<serde_json::Value, String> {
    serde_json::to_value(world.status(id)?).map_err(|error| error.to_string())
}

fn a_lost_talk_carried(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    carries_lost_to(&world, "work-1");
    let id = talking(&world)?;
    lost_with_host(&world, &id)?;
    retry_talk(&world, &id, None, false)?;
    let json = status_json(&world, &id)?;
    ensure_eq!(
        json["agent"]["conversation"],
        serde_json::json!({"from": 1, "cause": "lost", "carried": true}),
        "the agent's conversation in the JSON form"
    );
    Ok(())
}

fn the_conversations_account(_: &()) -> Outcome {
    let world = World::new();
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account_at_home("work-2"), account_at_home("work-1")],
    );
    world.host.set_host_pool(Some("work"));
    carries_lost_to(&world, "work-2");
    let id = talking(&world)?;
    // The strategy now takes work-1 first, so the retry's account is the
    // conversation's.
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account_at_home("work-1"), account_at_home("work-2")],
    );
    lost_with_host(&world, &id)?;
    retry_talk(&world, &id, None, false)?;
    let json = status_json(&world, &id)?;
    ensure_eq!(
        json["agent"]["account"],
        serde_json::json!({"pool": "work", "name": "work-2", "from": "conversation", "pool_from": "host"}),
        "the agent's account in the JSON form"
    );
    Ok(())
}

fn a_talk_waiting_on_its_session(_: &()) -> Outcome {
    let world = World::new();
    let id = talking(&world)?;
    world.terminal.kill(&talk(1));
    world.settle(&id);
    world.agent.live_runs("s-1", &[by_hand()]);
    let since = world.host.now();
    retry_talk(&world, &id, None, false)?;
    world.host.advance(600);
    world.settle(&id);
    let json = status_json(&world, &id)?;
    ensure_eq!(
        json["waits_on_session"],
        serde_json::json!({
            "stage": "talk",
            "processes": [{"pid": 4242, "started": 9000}],
            "since": since,
        }),
        "what the JSON form says talk waits on"
    );
    Ok(())
}

fn a_bare_agent_left(_: &()) -> Outcome {
    let world = World::new();
    let id = talking(&world)?;
    world.restart();
    world.terminal.forget_all();
    world.agent.bring_back_bare(&talk(1));
    world.engine().settle(None);
    let agent = world.status(&id)?.agent.ok_or("status gives no agent")?;
    ensure_eq!(
        (agent.identity, agent.left_in_pane),
        (talk(1).to_string(), true),
        "the agent status gives and whether flume left it in its pane"
    );
    let json = status_json(&world, &id)?;
    ensure_eq!(
        json["agent"]["left_in_pane"],
        serde_json::json!(true),
        "left_in_pane in the JSON form"
    );
    Ok(())
}

/// An answered question: status gives the stop-short's end with its key
/// as callers name it, the address it named, and the answer's words with
/// who gave them, the key they named and when, in the JSON form.
fn an_answered_question(_: &()) -> Outcome {
    use super::caller_acts::{answered_by_ops, construct_key, READ};
    let world = World::new();
    let (id, at) = answered_by_ops(&world)?;
    let key = construct_key(0).to_string();
    let json = status_json(&world, &id)?;
    let end = json["ends"]
        .as_array()
        .ok_or("status gives no ends")?
        .iter()
        .find(|end| end["key"] == key.as_str())
        .ok_or_else(|| format!("status gives no end keyed {key}: {}", json["ends"]))?;
    ensure_eq!(
        (
            end["end"]["addressee"].clone(),
            end["answer"]["words"].clone(),
            end["answer"]["by"].clone(),
            end["answer"]["key"].clone(),
            end["answer"]["at"].clone()
        ),
        (
            serde_json::json!("east/ops"),
            serde_json::json!(READ),
            serde_json::json!("east/ops"),
            serde_json::json!(key),
            serde_json::json!(at)
        ),
        "the end's addressee, and its answer's words, who gave them, the key they named and when"
    );
    Ok(())
}

/// Recipients and their sources: the place `one` names `ops` at its
/// launch, and `two`, launched from no session in `east`, takes the
/// answerer acme declares behind it. Status gives each with where it came
/// from, in the JSON form
/// (status-gives-each-fact-of-each-place-with-where-it-came-from).
fn recipients_and_their_sources(_: &()) -> Outcome {
    use super::launching::{declares, from_no_session};
    let world = World::new();
    from_no_session(&world);
    declares(&world, "acme", "east/operator", true);
    launched(&world.engine.launch(&Launch {
        recipients: vec!["ops".into()],
        ..launch("fix", "one", Some("x"))
    }))?;
    launched(&world.engine().launch(&Launch {
        stream: Some("east".into()),
        ..launch("fix", "two", Some("x"))
    }))?;
    for (name, recipient, from, source) in [
        ("one", "ops", "launch", None),
        ("two", "east/operator", "answerer", Some("acme")),
    ] {
        let status = world.status(&World::id("fix", name))?;
        let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
        ensure_eq!(
            json["recipients"],
            serde_json::json!([recipient]),
            format!("{name}'s recipients")
        );
        ensure_eq!(
            json["recipients_from"]["from"],
            from,
            format!("where {name}'s recipients came from")
        );
        ensure_eq!(
            json["recipients_from"]["source"].as_str(),
            source,
            format!("the source of {name}'s answerer")
        );
    }
    Ok(())
}

/// An address that wakes nothing: an end stands pending for
/// `east/planner`, which no source declares, on a place in `east`, whose
/// answerer is acme's `east/operator`. Status gives the address with no
/// run and why it wakes nothing, the stream's answerer with its source,
/// and each source's roles or why they cannot be read.
fn an_address_that_wakes_nothing(_: &()) -> Outcome {
    use super::launching::declares;
    let world = World::new();
    world.host.set_source("acme", "/kinds/acme");
    world.host.set_source("beta", "/kinds/beta");
    world
        .host
        .set_roles_unread("beta", Some(("/state/beta/roles.toml", "no such file")));
    declares(&world, "acme", "east/operator", true);
    launched(&world.engine.launch(&Launch {
        stream: Some("east".into()),
        recipients: vec!["east/planner".into()],
        ..launch("fix", "one", Some("x"))
    }))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    super::settling::deliver_fix(&world, &id);
    world.settle(&id);
    let Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("status answered no status".into());
    };
    let planner = host
        .addresses
        .iter()
        .find(|address| address.address == "east/planner")
        .ok_or("status names no east/planner")?;
    ensure_eq!(planner.pending.len(), 1, "the ends pending for it");
    ensure_eq!(
        (&planner.role, &planner.run, &planner.carried),
        (&None, &None, &None),
        "its run, standing or carried"
    );
    ensure_eq!(
        planner.wakes_nothing.as_deref(),
        Some("no source of the host declares east/planner"),
        "why it wakes nothing"
    );
    let east = host
        .streams
        .iter()
        .find(|stream| stream.name == "east")
        .ok_or("status names no stream east")?;
    ensure_eq!(
        east.answerer,
        Some(StreamAnswerer::Stands(DeclaredBy {
            address: "east/operator".into(),
            source: "acme".into(),
        })),
        "east's answerer"
    );
    let roles_of = |name: &str| {
        host.sources
            .iter()
            .find(|source| source.name == name)
            .map(|source| (source.roles.clone(), source.roles_cannot_read.clone()))
    };
    ensure_eq!(
        roles_of("acme"),
        Some((vec!["east/operator".to_string()], None)),
        "acme's roles"
    );
    ensure_eq!(
        roles_of("beta"),
        Some((vec![], Some("no such file".to_string()))),
        "beta's roles"
    );
    Ok(())
}

/// The variable the fake reads over the effort its command passes, and
/// the value the account `work-1` gives it, which status never holds.
const EFFORT_VARIABLE: &str = "AGENT_EFFORT";
const EFFORT_VALUE: &str = "effort-from-the-account";

/// The host's pool `work` of one account, `work-1`, whose `env` names the
/// variable the fake reads over its effort, and the fake taking `words`.
fn on_an_account_naming_the_variable(world: &World, words: &[&str]) {
    world.agent.take_efforts(words);
    world.agent.read_effort_over(EFFORT_VARIABLE);
    let mut work_1 = account("work-1", None);
    work_1
        .env
        .insert(EFFORT_VARIABLE.into(), EFFORT_VALUE.into());
    pool(world, "work", Strategy::FillFirst, vec![work_1]);
    world.host.set_host_pool(Some("work"));
}

/// The fix `one` launched as `fix` gives it and settled once: its agent's
/// status, and the same in the JSON form.
fn effort_in_status(
    world: &World,
    fix: &Launch,
) -> Result<(AgentStatus, serde_json::Value), String> {
    launched(&world.engine.launch(fix))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    let json = status_json(world, &id)?;
    let agent = world.status(&id)?.agent.ok_or("status gives no agent")?;
    Ok((agent, json["agent"].clone()))
}

fn an_effort_from_the_launch(_: &()) -> Outcome {
    let world = World::new();
    world.agent.take_efforts(&["xhigh"]);
    let mut fix = launch("fix", "one", Some("mend it"));
    fix.every_stage = effort("xhigh");
    let (agent, json) = effort_in_status(&world, &fix)?;
    ensure_eq!(
        agent.effort,
        Some(EffortStatus {
            word: "xhigh".into(),
            layer: Layer::Launch,
            entry: None,
            passed: "xhigh".into(),
            read_back: false,
            outranked_by: None,
        }),
        "the agent's effort"
    );
    ensure_eq!(
        (
            json["settings"]["effort"].clone(),
            json["settings"]["from"]["effort"].clone(),
            json["effort"].clone()
        ),
        (
            serde_json::json!("xhigh"),
            serde_json::json!({"layer": "launch", "value": "xhigh"}),
            serde_json::json!({"word": "xhigh", "layer": "launch", "passed": "xhigh", "read_back": false})
        ),
        "the effort in the JSON form"
    );
    Ok(())
}

fn an_effort_outranked_by_the_account(_: &()) -> Outcome {
    let world = World::new();
    on_an_account_naming_the_variable(&world, &["high"]);
    world
        .host
        .set_settings(None, "fix", for_every_stage(effort("high")));
    let (agent, json) = effort_in_status(&world, &launch("fix", "one", Some("mend it")))?;
    ensure_eq!(
        agent.effort,
        Some(EffortStatus {
            word: "high".into(),
            layer: Layer::HostKind,
            entry: None,
            passed: "high".into(),
            read_back: false,
            outranked_by: Some(EFFORT_VARIABLE.into()),
        }),
        "the agent's effort"
    );
    ensure_eq!(
        json["effort"]["outranked_by"].clone(),
        serde_json::json!(EFFORT_VARIABLE),
        "the variable that outranks it in the JSON form"
    );
    let text = json.to_string();
    ensure!(
        !text.contains(EFFORT_VALUE),
        "the variable's value in status: {text}"
    );
    Ok(())
}

fn no_effort_in_status(_: &()) -> Outcome {
    let world = World::new();
    on_an_account_naming_the_variable(&world, &["high"]);
    let (agent, json) = effort_in_status(&world, &launch("fix", "one", Some("mend it")))?;
    ensure_eq!(agent.effort, None, "the agent's effort");
    ensure_eq!(
        agent.settings.settings.effort,
        None,
        "the effort its settings give"
    );
    ensure!(
        json.get("effort").is_none()
            && json["settings"].get("effort").is_none()
            && json["settings"]["from"].get("effort").is_none(),
        "an effort in the JSON form: {json}"
    );
    ensure!(
        !json.to_string().contains(EFFORT_VALUE),
        "the variable's value in status: {json}"
    );
    Ok(())
}

fn a_model_given_whole(_: &()) -> Outcome {
    let world = World::new();
    let mut fix = launch("fix", "one", Some("mend it"));
    fix.every_stage = model("large");
    let (agent, json) = effort_in_status(&world, &fix)?;
    ensure_eq!(
        agent.model,
        Some(ModelStatus {
            name: "large".into(),
            layer: Layer::Launch,
            entry: None,
            passed: "large".into(),
        }),
        "the agent's model"
    );
    ensure_eq!(
        json["model"].clone(),
        serde_json::json!({"name": "large", "layer": "launch", "passed": "large"}),
        "the model in the JSON form"
    );
    Ok(())
}

fn a_models_table_entry(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_settings(
        None,
        "fix",
        for_every_stage(models(&[("agent", "large"), ("other", "small")])?),
    );
    let (agent, json) = effort_in_status(&world, &launch("fix", "one", Some("mend it")))?;
    let written = r#"{ agent = "large", other = "small" }"#;
    ensure_eq!(
        agent.model,
        Some(ModelStatus {
            name: written.into(),
            layer: Layer::HostKind,
            entry: Some("agent".into()),
            passed: "large".into(),
        }),
        "the agent's model"
    );
    ensure_eq!(
        (json["model"].clone(), json["settings"]["model"].clone()),
        (
            serde_json::json!({"name": written, "layer": "host-kind", "entry": "agent", "passed": "large"}),
            serde_json::json!({"agent": "large", "other": "small"})
        ),
        "the model in the JSON form, the table as written in its settings"
    );
    Ok(())
}

fn no_model_in_status(_: &()) -> Outcome {
    let world = World::new();
    let (agent, json) = effort_in_status(&world, &launch("fix", "one", Some("mend it")))?;
    ensure_eq!(agent.model, None, "the agent's model");
    ensure_eq!(
        agent.settings.settings.model,
        None,
        "the model its settings give"
    );
    ensure!(
        json.get("model").is_none()
            && json["settings"]["model"].is_null()
            && json["settings"]["from"].get("model").is_none(),
        "a model in the JSON form beyond its settings': {json}"
    );
    Ok(())
}

fn an_efforts_table_entry(_: &()) -> Outcome {
    let world = World::new();
    world.agent.take_efforts(&["low", "high"]);
    world.kinds.set_kinds(
        REPOSITORY,
        vec![super::agent_modes::fix_kind(for_every_stage(efforts(&[
            ("agent", "high"),
            ("other", "max"),
        ])?))?],
    );
    let (agent, json) = effort_in_status(&world, &launch("fix", "one", Some("mend it")))?;
    let written = r#"{ agent = "high", other = "max" }"#;
    ensure_eq!(
        agent.effort,
        Some(EffortStatus {
            word: written.into(),
            layer: Layer::Kind,
            entry: Some("agent".into()),
            passed: "high".into(),
            read_back: false,
            outranked_by: None,
        }),
        "the agent's effort"
    );
    ensure_eq!(
        json["effort"]["entry"].clone(),
        serde_json::json!("agent"),
        "the entry in the JSON form"
    );
    Ok(())
}

fn waiting_on_an_entry_ahead(_: &()) -> Outcome {
    let world = World::new();
    let read = world.host.now();
    let (spring, ahead, submission) = conflicted_with_bolt_ahead(&world)?;
    let tested = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.host.advance(6 * 60);
    world.engine().settle(None);
    world.engine().settle(None);
    let status = world.status(&spring)?;
    let contested = status.contested.clone().ok_or("no contested")?;
    ensure_eq!(
        contested.cause,
        FixCause::Conflicted { submission },
        "what found the conflict"
    );
    ensure_eq!(
        contested.with,
        vec![Contester {
            id: ahead.id.clone(),
            from: "bolt/ahead".into()
        }],
        "the entries"
    );
    ensure_eq!(contested.queue, "main", "the queue");
    ensure_eq!(contested.onto, Some(tested), "the revision tested against");
    ensure_eq!(contested.since, read, "since when");
    ensure_eq!(
        status.waits_on,
        Some(flume_core::WaitsOn::MergeQueue),
        "whom it waits on"
    );
    ensure!(!status.stalled, "stalled while it waits on the entry");
    ensure!(
        world
            .terminal
            .notices("ops")
            .iter()
            .all(|notice| !notice.contains("stalled")),
        "delivered to ops: {:?}",
        world.terminal.notices("ops")
    );
    let json = status_json(&world, &spring)?;
    ensure_eq!(json["contested"]["queue"], "main", "the queue in JSON");
    ensure_eq!(
        json["contested"]["with"][0]["from"],
        "bolt/ahead",
        "the entry in JSON"
    );
    Ok(())
}

fn contested_left_out_of_other_places(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.commit("main", &["README.md"]);
    world.queue.plan_submits(vec![flume_fakes::Plan::Conflict(
        vec!["README.md".into()],
        "README.md conflicts with main".into(),
    )]);
    match world
        .engine()
        .retry(&spring, Retry::Submission, None, false)
    {
        Answer::Acted { .. } => {}
        other => return Err(format!("the retry answered {other:?}")),
    }
    world.engine().settle(None);
    ensure!(
        world.held(&mend_fix(1)).is_some(),
        "mend--spring-1 was not launched"
    );
    let change = World::id("change", "other");
    launched(
        &world
            .engine
            .launch(&launch("change", "other", Some("plan it"))),
    )?;
    for id in [&spring, &change] {
        ensure_eq!(
            world.status(id)?.contested,
            None,
            format!("{id}'s contested")
        );
        let json = status_json(&world, id)?;
        ensure!(
            json.get("contested").is_none(),
            "{id}'s contested in JSON: {json}"
        );
    }
    Ok(())
}

fn a_fixs_revision(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, Some(2))?;
    world.commit("main", &["README.md"]);
    let (_, onto) = forecast_conflict(&world, &[])?;
    world.engine().settle(None);
    let status = world.status(&spring)?;
    ensure_eq!(
        status.fixes.first().and_then(|fix| fix.onto.clone()),
        Some(onto.clone()),
        "mend--spring-1's onto"
    );
    let json = status_json(&world, &spring)?;
    ensure_eq!(
        json["fixes"][0]["onto"],
        serde_json::json!(onto.to_string()),
        "the fix's onto in JSON"
    );
    Ok(())
}

fn a_base_place_whose_first_fix_is_live(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, Some(2))?;
    world.commit("main", &["README.md"]);
    let (_, onto) = forecast_conflict(&world, &[])?;
    let read = world.host.now();
    world.engine().settle(None);
    let fix = mend_fix(1);
    world.settle(&fix);
    world.queue.log.clear();
    let status = world.status(&spring)?;
    ensure_eq!(world.queue.log.count("forecast"), 0, "the forecasts asked");
    let fix_kind = status.fix_kind.clone().ok_or("no fix_kind")?;
    ensure_eq!(
        (
            fix_kind.identity.spelled.as_str(),
            fix_kind.from.source.as_str()
        ),
        ("repo/mend@1", "repo"),
        "the kind its fixes run as and where it came from"
    );
    ensure_eq!(status.fix_limit, Some(2), "its bound");
    let forecast = status.forecast.clone().ok_or("no forecast")?;
    ensure_eq!(forecast.at, read, "when the forecast was read");
    ensure!(
        matches!(
            &forecast.forecast,
            Forecast::Conflict { files, onto: on, with, .. }
                if files == &vec!["README.md".to_string()] && *on == onto && with.is_empty()
        ),
        "the forecast: {:?}",
        forecast.forecast
    );
    ensure!(
        matches!(
            status.fixes.as_slice(),
            [BaseFix { number: 1, name, place, cause: FixCause::Forecast { .. }, ended: FixEnded::Live, .. }]
                if name == "spring-1" && *place == fix
        ),
        "its fixes: {:?}",
        status.fixes
    );
    ensure_eq!(
        status.waits_on,
        Some(flume_core::WaitsOn::Places),
        "whom it waits on"
    );
    ensure_eq!(status.on_branch, Some(vec![fix.clone()]), "on_branch");
    let json = status_json(&world, &spring)?;
    ensure_eq!(
        json["fix_kind"]["identity"]["spelled"],
        "repo/mend@1",
        "fix_kind in JSON"
    );
    ensure_eq!(json["fix_limit"], 2, "fix_limit in JSON");
    ensure_eq!(json["fixes"][0]["ended"], "live", "the fix's end in JSON");
    ensure!(
        json["forecast"]["forecast"]["conflict"]["files"][0] == "README.md",
        "the forecast in JSON: {}",
        json["forecast"]
    );
    ensure_eq!(world.queue.log.count("forecast"), 0, "the forecasts asked");
    Ok(())
}

fn the_fix_names_its_base_place(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.commit("main", &["README.md"]);
    forecast_conflict(&world, &[])?;
    world.engine().settle(None);
    let fix = mend_fix(1);
    let status = world.status(&fix)?;
    let of = status.fix_of.clone().ok_or("no fix_of")?;
    ensure_eq!(
        (of.place.clone(), of.number),
        (spring.clone(), 1),
        "the base place and number"
    );
    ensure!(
        matches!(of.cause, FixCause::Forecast { .. }),
        "its cause: {:?}",
        of.cause
    );
    ensure_eq!(
        (status.recipients.clone(), status.recipients_from.clone()),
        (vec!["ops".to_string()], Some(RecipientsFrom::BasePlace)),
        "its recipients"
    );
    let json = status_json(&world, &fix)?;
    ensure_eq!(
        json["fix_of"]["place"],
        spring.to_string(),
        "fix_of in JSON"
    );
    ensure_eq!(json["fix_of"]["number"], 1, "the number in JSON");
    ensure_eq!(
        json["recipients_from"]["from"],
        "base-place",
        "the recipients' source"
    );
    for field in ["fix_kind", "fix_limit", "forecast", "fixes"] {
        ensure!(json.get(field).is_none(), "the fix gives {field}");
    }
    Ok(())
}

fn fix_fields_left_out_of_other_places(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.engine().settle(None);
    let change = World::id("change", "plain");
    launched(
        &world
            .engine
            .launch(&launch("change", "plain", Some("plan it"))),
    )?;
    for place in [&spring, &change] {
        let json = status_json(&world, place)?;
        for field in ["fix_of", "fix_kind", "fix_limit", "forecast", "fixes"] {
            ensure!(json.get(field).is_none(), "{place} gives {field}: {json}");
        }
    }
    Ok(())
}

fn a_forecast_unread_in_status(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.queue.answer_forecast(
        REPOSITORY,
        "train/spring",
        Forecast::CouldNotRead {
            reason: "the reader's document is torn".into(),
        },
    );
    world.engine().settle(None);
    world.engine().settle(None);
    let status = world.status(&spring)?;
    ensure_eq!(
        status.forecast.map(|held| held.forecast),
        Some(Forecast::CouldNotRead {
            reason: "the reader's document is torn".into()
        }),
        "the forecast status gives"
    );
    ensure!(status.fixes.is_empty(), "fixes: {:?}", status.fixes);
    Ok(())
}

/// Two tidied fixes' landings pending for `bomdrive` past the host's span
/// are each given in the host's expired ends, naming `bomdrive`, a name
/// never confirmed under, with its delivery's key
/// (an-answer-of-what-is-pending-says-whether-the-readers-name-is-known).
fn two_expired_ends(_: &()) -> Outcome {
    let world = World::new();
    let mut ids = vec![];
    for name in ["one", "two"] {
        let mut launch = launch("fix", name, Some("mend it"));
        launch.recipients = vec!["bomdrive".into()];
        launched(&world.engine.launch(&launch))?;
        let id = World::id("fix", name);
        world.settle(&id);
        world.commit(&format!("fix/{name}"), &["fix.rs"]);
        world.settle(&id);
        ensure!(world.held(&id).is_none(), "fix--{name} did not land");
        ids.push(id);
    }
    world.host.advance(ENDS_EXPIRE);
    let Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("the host's status was refused".into());
    };
    let json = serde_json::to_value(&host).map_err(|error| error.to_string())?;
    for id in &ids {
        let short = id.0.rsplit('/').next().unwrap_or_default();
        let landing = json["expired"]
            .as_array()
            .ok_or("no expired in the JSON form")?
            .iter()
            .find(|end| end["place"] == id.0.as_str() && end["key"] == "submission/1/landed")
            .ok_or(format!("{short}'s landing is not expired: {json}"))?;
        ensure_eq!(
            (landing["recipient"].clone(), landing["known"].clone()),
            (serde_json::json!("bomdrive"), serde_json::json!(false)),
            format!("{short}'s expired landing")
        );
        let delivery = landing["delivery"].as_str().unwrap_or_default();
        ensure!(
            delivery.starts_with(&format!("{short}/"))
                && delivery.ends_with("/submission/1/landed"),
            "{short}'s delivery key: {delivery}"
        );
    }
    Ok(())
}

/// The field list holds each end's delivery, expiry, owed and confirmed
/// recipients and the host's expired ends, and an answer lacking one
/// fails naming it
/// (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
fn the_fields_kept(_: &()) -> Outcome {
    use super::answers::{full, missing};
    let (name, answer) = full().remove(0);
    for path in [
        "status.places[].ends[].delivery",
        "status.places[].ends[].expires_at",
        "status.places[].ends[].owed",
        "status.places[].ends[].owed[].known",
        "status.places[].ends[].owed[].expired",
        "status.places[].ends[].confirmed",
        "status.places[].ends[].confirmed[].at",
        "status.places[].ends[].number",
        "status.places[].ends[].own",
        "status.places[].ends[].deliveries",
        "status.places[].ends[].pending_for",
        "status.host.expired",
        "status.host.expired[].known",
    ] {
        let mut json: serde_json::Value =
            serde_json::from_str(&answer.to_json()).map_err(|error| error.to_string())?;
        let parts: Vec<&str> = path.split('.').collect();
        ensure!(drop_field(&mut json, &parts), "no field {path} to take out");
        let missed = missing(name, &json);
        ensure!(
            missed.contains(&format!("the answer status lacks its field {path}")),
            "the fields missed without {path}: {missed:?}"
        );
    }
    Ok(())
}

/// Takes the field `path` names out of `value` wherever it stands, an
/// array's every item under `[]`; true where it took any out.
fn drop_field(value: &mut serde_json::Value, path: &[&str]) -> bool {
    let Some((first, rest)) = path.split_first() else {
        return false;
    };
    let (name, each) = match first.strip_suffix("[]") {
        Some(name) => (name, true),
        None => (*first, false),
    };
    let Some(object) = value.as_object_mut() else {
        return false;
    };
    if rest.is_empty() {
        return object.remove(name).is_some();
    }
    let Some(inner) = object.get_mut(name) else {
        return false;
    };
    if each {
        let mut took = false;
        for item in inner.as_array_mut().into_iter().flatten() {
            took |= drop_field(item, rest);
        }
        took
    } else {
        drop_field(inner, rest)
    }
}

fn a_submission_whose_landing_the_forge_refused(_: &()) -> Outcome {
    use super::settling::{fix_held, FORGE};
    let world = World::new();
    let id = fix_held(&world, "one", true)?;
    world.host.advance(60);
    let t = world.host.now();
    world.settle(&id);
    world.host.advance(60);
    let status = world.status(&id)?;
    let submission = status.submission.clone().ok_or("no submission")?;
    ensure!(
        matches!(
            &submission.read,
            SubmissionRead::Found { submission }
                if submission.state == SubmissionState::Held { words: FORGE.into() }
        ),
        "the submission read {:?}",
        submission.read
    );
    let written = format!("the forge refused the submission's landing: {FORGE}");
    let waiting = status
        .waiting_on
        .clone()
        .ok_or("the place waits on nobody")?;
    ensure_eq!(
        waiting,
        WaitingOn {
            act: Act::Retry,
            stage: Some("code".into()),
            why: Waits::ForgeRefused,
            since: Some(t),
            words: Some(written.clone()),
            open_until: None,
            closed: None,
        },
        "the move the place waits on"
    );
    ensure_eq!(
        waiting.move_words(),
        "a retry of code",
        "the move in the person's form"
    );
    let json = status_json(&world, &id)?;
    ensure_eq!(
        json["waiting_on"],
        serde_json::json!({
            "act": "retry",
            "stage": "code",
            "why": "forge_refused",
            "since": t,
            "words": written,
        }),
        "the move in the JSON form"
    );
    ensure_eq!(
        json["submission"]["read"]["found"]["submission"]["state"],
        serde_json::json!({"held": {"words": FORGE}}),
        "the submission in the JSON form"
    );
    Ok(())
}

/// persona launched over two personas, its test stage's two sessions
/// begun.
fn persona_begun(world: &World, kind: Kind) -> Result<PlaceId, String> {
    world.commit("main", &["personas/a.md", "personas/b.md"]);
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    launched(&world.engine.launch(&launch("persona", "a", None)))?;
    let id = World::id("persona", "a");
    world.settle(&id);
    Ok(id)
}

fn persona_at_its_test_stage(_: &()) -> Outcome {
    let world = World::new();
    let id = persona_begun(&world, persona())?;
    world.commit("persona/a", &["results/personas/a.md"]);
    world.settle(&id);
    let status = world.status(&id)?;
    let chart = status.statechart.ok_or("status gives no statechart")?;
    let held = world.held(&id).ok_or("the place holds no state")?;
    let entered = held
        .chart
        .as_ref()
        .and_then(|chart| chart.state.entered_at.get("stages").copied());
    ensure_eq!(
        chart
            .regions
            .iter()
            .map(|region| (
                region.region.as_str(),
                region.state.as_str(),
                region.is_final
            ))
            .collect::<Vec<_>>(),
        vec![
            ("stages", "test", false),
            ("stages.test.run", "working", false)
        ],
        "the regions"
    );
    ensure_eq!(
        chart.regions[0].since,
        entered,
        "since when stages is at test"
    );
    ensure_eq!(
        chart
            .stages
            .iter()
            .map(|stage| (
                stage.stage.as_str(),
                stage.entry,
                stage.join,
                stage.sessions.clone()
            ))
            .collect::<Vec<_>>(),
        vec![(
            "stages.test",
            1,
            Join::All,
            vec!["stages.test#1/1".to_string(), "stages.test#1/2".to_string()]
        )],
        "the stages"
    );
    ensure_eq!(
        status
            .stages
            .iter()
            .map(|stage| (stage.name.as_str(), stage.state))
            .collect::<Vec<_>>(),
        vec![
            ("stages.test#1/1", StageState::Delivered),
            ("stages.test#1/2", StageState::Begun)
        ],
        "the sessions as stages"
    );
    ensure!(!chart.over, "the run reads over");
    Ok(())
}

fn a_decision_standing(_: &()) -> Outcome {
    let world = World::new();
    let mut kind = persona();
    if let Some(statechart) = kind.statechart.as_mut() {
        statechart
            .stages
            .values_mut()
            .for_each(|stage| stage.send_back_limit = Some(0));
    }
    let id = persona_begun(&world, kind)?;
    super::statecharts::stops_short(
        &world,
        ("persona", "a"),
        "stages.test#1/1",
        "personas/a.md fails.",
        StopKind::FoundWork,
    )?;
    world.settle(&id);
    world.settle(&id);
    let status = world.status(&id)?;
    let chart = status.statechart.ok_or("status gives no statechart")?;
    ensure_eq!(
        chart
            .decisions
            .iter()
            .map(|decision| (
                decision.region.as_str(),
                decision.kind.as_str(),
                decision.answers.clone()
            ))
            .collect::<Vec<_>>(),
        vec![(
            "stages",
            "stalled",
            vec!["retry".to_string(), "drop".to_string()]
        )],
        "the decisions standing"
    );
    let since = chart.decisions[0].since;
    ensure!(since.is_some(), "the decision gives no since");
    let waiting = status.waiting_on.ok_or("the place waits on nobody")?;
    ensure_eq!(
        (
            waiting.act,
            waiting.stage.as_deref(),
            waiting.why,
            waiting.since
        ),
        (Act::Decide, Some("stages"), Waits::Decision, since),
        "the move the place waits on, and since when"
    );
    Ok(())
}

fn two_agents(_: &()) -> Outcome {
    let world = World::new();
    let id = persona_begun(&world, persona())?;
    let status = world.status(&id)?;
    ensure_eq!(
        status
            .agents
            .iter()
            .map(|agent| (agent.identity.clone(), agent.stage.as_str()))
            .collect::<Vec<_>>(),
        vec![
            (
                World::identity("persona", "a", "stages.test#1/1", 1).to_string(),
                "stages.test#1/1"
            ),
            (
                World::identity("persona", "a", "stages.test#1/2", 1).to_string(),
                "stages.test#1/2"
            ),
        ],
        "the agents"
    );
    ensure!(
        status
            .agents
            .iter()
            .all(|agent| agent.settings.from.contains_key("program")),
        "an agent's settings say not where its program came from"
    );
    let simple = world.begun("plain", Some(Deliverable::Commits), "b")?;
    let json = serde_json::to_value(world.status(&simple)?).map_err(|error| error.to_string())?;
    ensure!(
        json.get("agents").is_none() && json.get("statechart").is_none(),
        "a simple kind's place gives a statechart or agents: {json}"
    );
    ensure!(
        json.get("agent").is_some_and(|agent| !agent.is_null()),
        "a simple kind's place gives no agent"
    );
    Ok(())
}

/// The stage `name` of a place's status.
fn stage_status(status: &PlaceStatus, name: &str) -> Result<flume_core::StageStatus, String> {
    status
        .stages
        .iter()
        .find(|stage| stage.name == name)
        .cloned()
        .ok_or_else(|| format!("status gives no stage {name}"))
}

fn a_hibernating_conversations_status(_: &()) -> Outcome {
    let world = World::new();
    world
        .host
        .set_every_agent(super::agent_settings::hibernates_after("30m"));
    let id = super::hibernation::research(&world, "one")?;
    world.settle(&id);
    world.host.advance(30 * 60);
    let at = world.host.now();
    world.settle(&id);
    let status = world.status(&id)?;
    let talk = stage_status(&status, "talk")?;
    ensure_eq!(
        (
            talk.state,
            talk.hibernates,
            talk.hibernated.map(|held| (held.since, held.why)),
            talk.hibernate_after,
            status.agent.is_none()
        ),
        (
            StageState::Hibernating,
            true,
            Some((at, HibernatedBy::Idle)),
            Some(Given {
                layer: Layer::Host,
                value: "30m".into(),
                file: None,
            }),
            true
        ),
        "talk's state, whether it hibernates, its hibernation, its hibernate_after and whether status gives an agent"
    );
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    let stage = &json["stages"][0];
    ensure_eq!(
        (
            stage["state"].clone(),
            stage["hibernated"]["why"].clone(),
            stage["hibernate_after"]["layer"].clone(),
            stage["hibernate_after"]["value"].clone()
        ),
        (
            serde_json::json!("hibernating"),
            serde_json::json!("idle"),
            serde_json::json!("host"),
            serde_json::json!("30m")
        ),
        "talk's state, why it hibernated and its hibernate_after in the JSON"
    );
    Ok(())
}

fn a_resumed_stages_status(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = super::hibernation::hibernated_talk(&world, "one")?;
    taken(&world.engine().message(&id, "where were we?"))?;
    let status = world.status(&id)?;
    let talk = stage_status(&status, "talk")?;
    ensure_eq!(talk.resumes.len(), 1, "talk's resumes");
    let resume = &talk.resumes[0];
    ensure_eq!(
        (
            resume.by,
            resume.conversation.carried,
            resume.conversation.cause
        ),
        (ResumedBy::Message, true, CarryCause::Hibernated),
        "talk's resume"
    );
    ensure!(
        resume.identity.to_string().ends_with("talk:1.1"),
        "the resume's agent's identity: {}",
        resume.identity
    );
    let agent = status.agent.ok_or("status gives no agent")?;
    ensure!(
        agent.identity.ends_with("talk:1.1"),
        "the agent status gives: {}",
        agent.identity
    );
    Ok(())
}

fn a_resume_not_carried_in_status(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = super::hibernation::hibernated_talk(&world, "one")?;
    let gone = "its transcript is gone, cleaned after thirty days";
    world.agent.carry_to(
        flume_fakes::FakeAgent::LOGIN,
        Carry::No { why: gone.into() },
    );
    taken(&world.engine().message(&id, "carry on"))?;
    let status = world.status(&id)?;
    let talk = stage_status(&status, "talk")?;
    let agent = status.agent.clone().ok_or("status gives no agent")?;
    ensure_eq!(
        (talk.starts, talk.resumes.is_empty(), agent.conversation),
        (
            2,
            true,
            Some(Conversation {
                from: 1,
                cause: CarryCause::Hibernated,
                carried: false,
                why: Some(gone.into()),
            })
        ),
        "talk's starts, its resumes and its agent's conversation"
    );
    let json = serde_json::to_string(&status).map_err(|error| error.to_string())?;
    ensure!(
        !json.contains("/homes/") && !json.contains("CLAUDE_CONFIG_DIR="),
        "status names a path: {json}"
    );
    Ok(())
}

fn a_hibernating_standing_role_with_nothing_pending(_: &()) -> Outcome {
    use super::standing_roles::{ops_hibernated, OPS};
    let world = World::new();
    let id = ops_hibernated(&world)?;
    // The talk confirms the end its first prompt carried, as a role that
    // acted on it does.
    world.confirm_every(OPS);
    let since = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .and_then(|start| start.hibernated)
        .map(|hibernated| hibernated.since)
        .ok_or("talk records no hibernation")?;
    let addresses = super::role_waking::addresses(&world)?;
    let ops = addresses
        .iter()
        .find(|status| status.address == OPS)
        .ok_or("status gives no east/ops")?;
    ensure_eq!(
        ops.standing_role.clone(),
        Some(flume_core::StandingRoleStatus {
            place: id.clone(),
            hibernating_since: Some(since),
        }),
        "east/ops' standing role"
    );
    ensure_eq!(
        (ops.pending.len(), ops.messages.len(), ops.run.clone()),
        (0, 0, Some(id)),
        "what is pending at east/ops, and its run"
    );
    Ok(())
}

fn a_standing_roles_checkouts(_: &()) -> Outcome {
    use super::standing_roles::{checkout_at, resumed_over_a_change, IN_THE_WAY};
    let world = World::new();
    let before = world.blueprints();
    let (id, tip) = resumed_over_a_change(&world)?;
    let (blueprints, _) = checkout_at(&world, &id, "blueprints");
    world.place.set_holds(
        &blueprints,
        Holds {
            untracked: vec!["notes.md".into()],
            ..Holds::default()
        },
    );
    let status = world.status(&id)?;
    ensure_eq!(status.branch, "", "the place's branch");
    let folders: Vec<&str> = status
        .checkouts
        .iter()
        .map(|checkout| checkout.folder.as_str())
        .collect();
    ensure_eq!(folders, vec!["repository", "blueprints"], "the checkouts");
    let checkout = &status.checkouts[1];
    ensure_eq!(
        (
            checkout.repository.as_str(),
            checkout.base.as_str(),
            &checkout.revision
        ),
        (BLUEPRINTS, "main", &before),
        "blueprints' repository, base and revision"
    );
    ensure_eq!(
        checkout.unmoved.clone(),
        Some(Unmoved {
            at: world.host.now(),
            tip: Some(tip),
            reason: IN_THE_WAY.into(),
        }),
        "blueprints' move not made"
    );
    match &checkout.read {
        PlaceRead::Live { head, holds, .. } => {
            ensure_eq!(head, &before, "blueprints' head as read");
            ensure_eq!(
                holds.untracked.clone(),
                vec!["notes.md".to_string()],
                "what blueprints holds"
            );
        }
        other => return Err(format!("blueprints read {other:?}")),
    }
    let first = &status.checkouts[0];
    ensure!(
        first.moved_at == Some(world.host.now()) && first.unmoved.is_none(),
        "the first checkout's move: {first:?}"
    );
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    ensure_eq!(
        json["checkouts"][1]["unmoved"]["reason"].as_str(),
        Some(IN_THE_WAY),
        "the JSON form's move not made"
    );
    Ok(())
}

fn a_place_of_a_run_gives_no_checkouts(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    let status = world.status(&id)?;
    ensure!(status.checkouts.is_empty(), "a fix's checkouts");
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    ensure!(
        json.get("checkouts").is_none(),
        "a fix's JSON holds checkouts"
    );
    ensure_eq!(json["branch"], "fix/one", "a fix's branch");
    Ok(())
}

/// A take open, then landed: a base place's take held under test gives
/// its number, its submission, the base's revision it took, when it was
/// asked and that it is open, in its JSON too. Once it lands, it gives
/// landed with the commit its branch stands at.
fn a_take_open_then_landed(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    let moved = world.commit("main", &["CHANGELOG.md"]);
    world.queue.plan_takes(vec![flume_fakes::Plan::Hold]);
    let asked = world.host.now();
    world.engine().take_base(&spring);
    let take = world.status(&spring)?.take.ok_or("status gives no take")?;
    let id = take
        .submission
        .clone()
        .ok_or("the take names no submission")?;
    ensure_eq!(
        (take.number, take.revision, take.asked, take.state),
        (
            1,
            Some(moved.clone()),
            Some(asked),
            flume_core::TakeState::Open
        ),
        "the take open"
    );
    let json = status_json(&world, &spring)?;
    ensure_eq!(
        json["take"],
        serde_json::json!({
            "number": 1,
            "submission": id,
            "revision": moved.0,
            "asked": asked,
            "state": "open",
        }),
        "the take's JSON while open"
    );
    world
        .queue
        .decide_take(REPOSITORY, "train/spring", flume_fakes::Plan::Land);
    world.settle(&spring);
    let head = world
        .git
        .branch_head(REPOSITORY, "train/spring")
        .ok_or("no train/spring")?;
    let take = world.status(&spring)?.take.ok_or("status gives no take")?;
    ensure_eq!(
        take.state,
        flume_core::TakeState::Landed {
            commit: head.clone()
        },
        "the take landed"
    );
    let json = status_json(&world, &spring)?;
    ensure_eq!(json["take"]["state"], "landed", "the take's state: {json}");
    ensure_eq!(json["take"]["commit"], head.0, "the take's commit: {json}");
    Ok(())
}

/// Neither a change nor a base place that was asked no take gives a take.
fn take_left_out_of_other_places(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring(&world)?;
    world.engine().settle(None);
    let change = World::id("change", "plain");
    launched(
        &world
            .engine
            .launch(&launch("change", "plain", Some("plan it"))),
    )?;
    for place in [&spring, &change] {
        let json = status_json(&world, place)?;
        ensure!(json.get("take").is_none(), "{place} gives take: {json}");
        ensure!(world.status(place)?.take.is_none(), "{place} gives a take");
    }
    Ok(())
}

/// The place-status spec's scenario "A review on the account's program":
/// a fill-first pool of other-1, of `other`, and agent-1, and the kind
/// `look`, whose one stage, review, names no program, so its review starts
/// on other-1 from the strategy and its account names its program.
fn a_review_on_the_accounts_program(_: &()) -> Outcome {
    let world = World::new();
    world.resolver.bind_agent("other", world.agent.clone());
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![
            Account {
                program: "other".into(),
                ..account("other-1", None)
            },
            account("agent-1", None),
        ],
    );
    world.host.set_host_pool(Some("work"));
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "look",
            false,
            vec![stage("review", Some(Deliverable::Commits), "{{brief}}")],
        )],
    );
    let id = of_the_surfaces(&world, "look", "a", None)?;
    let status = world.status(&id)?;
    let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
    ensure_eq!(
        (
            json["agent"]["stage"].as_str(),
            json["agent"]["program"].as_str(),
            json["agent"]["settings"]["from"]["program"].clone(),
            json["agent"]["account"]["name"].as_str(),
            json["agent"]["account"]["from"].as_str(),
        ),
        (
            Some("review"),
            Some("other"),
            serde_json::json!({"layer": "account", "value": "other"}),
            Some("other-1"),
            Some("strategy")
        ),
        "the review's agent, its program and its account in the JSON form"
    );
    Ok(())
}

/// Each stage of `status` that gives a `waits`, by its name.
fn stages_waiting(status: &PlaceStatus) -> Vec<(String, StageWait)> {
    status
        .stages
        .iter()
        .filter_map(|stage| Some((stage.name.clone(), stage.waits.clone()?)))
        .collect()
}

fn a_held_stage_waits_on_its_hold(_: &()) -> Outcome {
    let world = World::new();
    let since = world.host.now();
    launched(&world.engine.launch(&Launch {
        hold: vec!["code".into()],
        hold_words: std::collections::BTreeMap::from([(
            "code".to_string(),
            "read the plan first".to_string(),
        )]),
        ..launch("fix", "one", Some("x"))
    }))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::OnHold),
        "code"
    );
    ensure_eq!(
        stages_waiting(&world.status(&id)?),
        vec![(
            "code".to_string(),
            StageWait::Hold {
                words: Some("read the plan first".into()),
                since: Some(since),
            }
        )],
        "each stage's waits"
    );
    Ok(())
}

fn a_failed_readiness_waits_on_its_step(_: &()) -> Outcome {
    let world = World::new();
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", false, "no devenv")]);
    let since = world.host.now();
    launched(&world.engine.launch(&launch("change", "plan", Some("x"))))?;
    let id = World::id("change", "plan");
    world.settle(&id);
    let status = world.status(&id)?;
    let first = status.stages[0].name.clone();
    ensure_eq!(
        status.stages[0].state,
        StageState::WaitingOnReadiness,
        "the first stage"
    );
    ensure_eq!(
        stages_waiting(&status),
        vec![(
            first,
            StageWait::Readiness {
                words: Some("toolchain: no devenv".into()),
                since: Some(since),
            }
        )],
        "each stage's waits"
    );
    Ok(())
}

fn a_waiting_stage_gives_its_queues_want(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&World::id("fix", "one"));
    world.host.advance(30);
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let id = World::id("fix", "two");
    world.settle(&id);
    world.host.advance(30);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::WaitingForRoom),
        "the second fix's code"
    );
    let entry = host(&world)?
        .queue
        .into_iter()
        .find(|queued| queued.place == id)
        .ok_or("the host's queue holds not the second fix")?;
    ensure_eq!(
        entry.wants,
        RoomWanted::Host { bound: Some(1) },
        "its entry's want"
    );
    ensure_eq!(
        stages_waiting(&world.status(&id)?),
        vec![(
            "code".to_string(),
            StageWait::Host {
                wants: entry.wants.clone(),
                since: entry.since,
            }
        )],
        "each stage's waits"
    );
    ensure!(entry.since.is_some(), "its entry gives no since");
    Ok(())
}

fn status_gives_the_input(_: &()) -> Outcome {
    let world = World::new();
    // The repository's fix, whose stages ask for no brief, so a fix
    // launched with none is taken.
    let mut fix = crate::fake_harness::flumes_own()
        .into_iter()
        .find(|kind| kind.name == "fix")
        .ok_or("flume's own kinds hold no fix")?;
    for stage in &mut fix.stages {
        stage.prompt = stage.prompt.replace("{{brief}}", "");
    }
    world.kinds.set_kinds(REPOSITORY, vec![fix]);
    let brief = "Mend the parser.\nIt drops the last field.";
    launched(&world.engine.launch(&Launch {
        params: Some("{\"ticket\": 7}".into()),
        ..launch("fix", "given", Some(brief))
    }))?;
    launched(&world.engine.launch(&launch("fix", "bare", None)))?;
    let given = World::id("fix", "given");
    let bare = World::id("fix", "bare");
    let status = world.status(&given)?;
    ensure_eq!(
        (status.brief, status.params),
        (
            Some(brief.to_string()),
            Some(format!(
                "{}/{}",
                world.store.folder(&given),
                flume_core::PARAMS_FILE
            ))
        ),
        "the first fix's brief and parameters"
    );
    let status = world.status(&bare)?;
    ensure_eq!(
        (status.brief, status.params),
        (None, None),
        "the second fix's brief and parameters"
    );
    Ok(())
}

/// The priority status gives the place `id`, with its source.
fn priority_of(world: &World, id: &PlaceId) -> Result<(i64, PriorityHeld), String> {
    let status = world.status(id)?;
    Ok((status.priority, status.priority_from))
}

fn a_priority_from_each_source(_: &()) -> Outcome {
    let world = World::new();
    world.drive.speak(VERSIONS);
    let at = |name: &str, priority| -> Result<PlaceId, String> {
        launched(&world.engine.launch(&Launch {
            priority,
            ..launch("fix", name, Some("x"))
        }))?;
        let id = World::id("fix", name);
        world.settle(&id);
        Ok(id)
    };
    let launched_at = at("launched", 5)?;
    let changed = at("changed", 0)?;
    let controlled = at("controlled", 0)?;
    match world.engine.priority(&changed, 7) {
        Answer::Acted { .. } => {}
        other => return Err(format!("the caller's priority answered {other:?}")),
    }
    super::live_controls::reprioritised(&world, "ctl-priority", &controlled, 9)?;
    let from = |from| PriorityHeld {
        from,
        control: None,
    };
    ensure_eq!(
        priority_of(&world, &launched_at)?,
        (5, from(PriorityFrom::Launch)),
        "the launch's priority"
    );
    ensure_eq!(
        priority_of(&world, &changed)?,
        (7, from(PriorityFrom::Caller)),
        "the caller's priority"
    );
    ensure_eq!(
        priority_of(&world, &controlled)?,
        (
            9,
            PriorityHeld {
                from: PriorityFrom::Control,
                control: Some("ctl-priority".into()),
            }
        ),
        "the live control's priority"
    );
    spring_mended_at(&world, None, 3)?;
    world.commit("main", &["README.md"]);
    forecast_conflict(&world, &[])?;
    world.engine().settle(None);
    ensure_eq!(
        priority_of(&world, &mend_fix(1))?,
        (3, from(PriorityFrom::Origin)),
        "the base place's fix's priority"
    );
    Ok(())
}
