//! A stage that proposes claims to the store its repository's claims
//! profile reaches. Its launch is refused whole where it cannot propose,
//! and the place keeps its origin
//! (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
//! flume-refuses-a-launch-that-asks-for-more-than-it-runs). Its prompt
//! gives its origin and its wait on the person's round. Where it would end
//! delivered, or a conversation at its caller's finish, its agent
//! hibernates and its session is kept, and it waits on the person's round,
//! never stuck, lost or past its limit. Each settle reads its round once;
//! an accept ends it as it would have ended where its agent came to the
//! stage's end, and resumes an agent that was cut off before, and a send
//! back resumes its own session with the person's notes, and a drop or a withdrawal drops
//! the place. A stage that finds no round of its own ends short in
//! flume's words, as a stuck stage does, and each round's end is taken
//! once. A caller's message, resume and drop take a hibernating stage's
//! paths, and status gives the round. The statement's clause list holds
//! no clause of this decision's own, so each scenario cites its kin's: 4
//! for a refusal, 28 for a prompt, 212 for the wait, 24 and 46 for a
//! stage's end and the place going on, 213 for a resume, 42 for an end
//! short, 52 for a drop, 56 for status.

use super::account_pools::{account, account_of, on, pool};
use super::statecharts;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::machine::materials;
use flume_core::Answer;
use flume_fakes::{FakeAgent, FakeClaimStore, Plan, CLAIMS_VARIABLE};
use flume_seams::*;
use serde_json::Value;
use std::collections::BTreeMap;

/// The study place `cache`, launched with the repository binding the fake claim store and gather begun.
pub fn studying(world: &World) -> Result<PlaceId, String> {
    studying_in(world, None)
}

/// The id of the launch of an elaboration's place here.
pub const LAUNCHED_BY: &str = "0123456789abcdef0123456789abcdef";

/// The launch of `kind` named `cache`, briefed "weigh it", of the
/// elaboration `elaboration` where one is given.
pub fn cache_of(kind: &str, elaboration: Option<&str>) -> Launch {
    Launch {
        id: elaboration.map(|_| LAUNCHED_BY.to_string()),
        elaboration: elaboration.map(str::to_string),
        ..launch(kind, "cache", Some("weigh it"))
    }
}

/// [`studying`], its place of `elaboration` where one is given.
pub fn studying_in(world: &World, elaboration: Option<&str>) -> Result<PlaceId, String> {
    studying_of(world, study(), elaboration)
}

/// [`studying_in`], its study kind as `kind` declares it.
fn studying_of(world: &World, kind: Kind, elaboration: Option<&str>) -> Result<PlaceId, String> {
    world.bind_claims();
    declaring(world, vec![kind]);
    let id = World::id("study", "cache");
    launched(&world.engine.launch(&cache_of("study", elaboration)))?;
    world.settle(&id);
    match world.stage_state(&id, "gather") {
        Some(StageState::Begun) => Ok(id),
        other => Err(format!("gather did not begin: {other:?}")),
    }
}

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "proposing stages: No claims profile: a repository whose profiles table names no claims profile launching a kind whose stage draft delivers claims is refused naming the kind, draft and that it binds no claims profile, and nothing is made or held",
            cites: &["4"],
            run: no_claims_profile,
        },
        Scenario {
            name: "proposing stages: An origin the claims profile refuses: the fake claim store refusing the repository, the launch of a kind whose stage draft delivers claims is refused naming the kind, draft and the profile's words, and nothing is made",
            cites: &["4"],
            run: an_origin_the_claims_profile_refuses,
        },
        Scenario {
            name: "proposing stages: A repeating stage that proposes: a kind whose stage build repeats per task group and delivers claims is refused naming the kind, build and that flume runs no repeating stage that proposes, and nothing is made",
            cites: &["4"],
            run: a_repeating_stage_that_proposes,
        },
        Scenario {
            name: "proposing stages: The words of a stage that proposes: conclude, delivering claims, is given its own text, then the elaboration that is its origin, that flume waits on the person's round, that a send back comes to its session, and that the elaboration goes on until it is closed, then the way to stop short; gather, which delivers commits, none of them",
            cites: &["28"],
            run: the_words_of_a_stage_that_proposes,
        },
        Scenario {
            name: "proposing stages: The words of a talk: conclude, a talk, is given its own text, then the elaboration that is its origin, how a send back reaches it, and that the elaboration goes on until it is closed, then the way to stop short; gather, which delivers commits, none of them",
            cites: &["28"],
            run: the_words_of_a_talk,
        },
        Scenario {
            name: "proposing stages: each ask of a stage that proposes holds Boom's last log entry: draft, delivering claims, starts while the fake claim store's sends on the place's drive end at entry 40, and its count holds entry 40 from one read of the sends after entry 0; it stops short, the sends then ending at 44, and takes its answer in its session, and its start's last ask holds entry 44; a read that could not run leaves its words in draft's count; and gather, proposing nothing, starts and takes an answer reading no sends, its count and its last ask holding no entry",
            cites: &["25", "198", "212"],
            run: each_ask_holds_booms_last_entry,
        },
        Scenario {
            name: "proposing stages: A delivered stage waits on its round: draft, delivering claims and not hibernated by its kind, proposes a@1 and goes quiet while a@1 waits, and its agent is closed, its start not live with its session kept, no end, waiting on the person's round, review not started and no room or account held",
            cites: &["212"],
            run: a_delivered_stage_waits_on_its_round,
        },
        Scenario {
            name: "proposing stages: After an answer only what was proposed since counts: draft, begun at entry 40, proposes a@1 in entry 41, stops short, and takes its answer at entry 44; quiet with a@1 alone waiting, it is not delivered and the stop check names a version proposed since the answer it took; and once b@1 waits too, proposed in entry 45, draft waits on its round",
            cites: &["198", "212"],
            run: after_an_answer_only_what_was_proposed_since_counts,
        },
        Scenario {
            name: "proposing stages: A turn that a failed call broke off opens no round: draft's agent, a@1 waiting, reads waiting with its turn broken off, and draft waits on no round and ends short past its quiet limit with the failure's words; in another run, its next turn ended, draft waits on its round",
            cites: &["42", "212"],
            run: a_turn_that_a_failed_call_broke_off,
        },
        Scenario {
            name: "proposing stages: A turn that a usage limit broke off opens no round: draft's agent, a@1 waiting, stops at its account's limit, and draft starts again under the pool's next account, and waits on its round once that agent's turn ended",
            cites: &["151", "212"],
            run: a_turn_that_a_usage_limit_broke_off,
        },
        Scenario {
            name: "proposing stages: An agent that exits in the middle of its turn opens no round: draft's agent, a@1 waiting, exits with its turn under way, or with a record that cannot say, and draft reads lost; with its turn ended, draft waits on its round",
            cites: &["42", "212"],
            run: an_agent_that_exits_in_its_turn,
        },
        Scenario {
            name: "proposing stages: A long wait: draft waiting on its round three hours past its quiet limit is never read stuck, lost or working past its limit, and nothing of the place changes",
            cites: &["212"],
            run: a_long_wait,
        },
        Scenario {
            name: "proposing stages: A conversation finished by its caller: a caller's finish of conclude, a talk, while n@1 waits on its origin, closes its agent and conclude waits on the person's round with its session kept, and no end of conclude is recorded",
            cites: &["212"],
            run: a_conversation_finished_by_its_caller,
        },
        Scenario {
            name: "proposing stages: The round goes on: draft waits while the fake claim store answers a@1 waiting at two settles of the watch, and the place is among those the watch settles, the fake claim store records one read of its origin for each, and nothing of the place changes",
            cites: &["212"],
            run: the_round_goes_on,
        },
        Scenario {
            name: "proposing stages: A read that could not run: draft waits, the fake claim store cannot read at a settle with \"the store cannot be opened\", and that settle records the words and changes nothing else",
            cites: &["212"],
            run: a_read_that_could_not_run,
        },
        Scenario {
            name: "proposing stages: An accept moves the place on: draft waits, and the fake claim store answers its origin's round ended accepted by ada, and draft reads delivered, review starts and no agent of draft starts again",
            cites: &["24", "46"],
            run: an_accept_moves_the_place_on,
        },
        Scenario {
            name: "proposing stages: An accept of a landing kind's last stage: draft, the last stage of a kind that lands, waits on its round, and the round ends accepted, and draft reads delivered and the place is submitted at its head",
            cites: &["24", "46"],
            run: an_accept_of_a_landing_kinds_last_stage,
        },
        Scenario {
            name: "proposing stages: An accept of a conversation: conclude waits after its caller's finish, and the round ends accepted, and conclude reads finished and the place goes on as its kind says",
            cites: &["24", "46"],
            run: an_accept_of_a_conversation,
        },
        Scenario {
            name: "proposing stages: Two notes sent back: draft waits, and ada sends a@1 back with a note on paragraph 2 and one on the words \"a drive\" of paragraph 3, and a fresh agent draft:1.1 starts carrying draft's session, its prompt flume's words naming the send back by ada, each note with a@1, its paragraph and its words, the second with \"a drive\", then the way to stop short, draft's starts still 1",
            cites: &["213"],
            run: two_notes_sent_back,
        },
        Scenario {
            name: "proposing stages: The next round: the resumed agent proposes a@2 under the same origin and goes quiet while a@2 waits, and draft waits on its round again with its session kept, and a later accept of a@2 ends draft delivered",
            cites: &["213"],
            run: the_next_round,
        },
        Scenario {
            name: "proposing stages: The person drops the proposal: draft waits, and ada drops a@1, and the place's work is over with the end over/dropped, no agent closed through the fake terminal, the end's words naming the drop by ada",
            cites: &["52"],
            run: the_person_drops_the_proposal,
        },
        Scenario {
            name: "proposing stages: The author withdraws the proposal: draft waits, and its origin's round ends dropped by a withdrawal with the reason \"folded into b\", and the place's work is over with the end over/dropped, its words naming the withdrawal and \"folded into b\"",
            cites: &["52"],
            run: the_author_withdraws_the_proposal,
        },
        Scenario {
            name: "proposing stages: Nothing proposed: draft commits and goes quiet having proposed nothing, and it is not delivered, and past its quiet limit it ends short as a stuck stage, its words naming flume retry",
            cites: &["42", "213"],
            run: nothing_proposed,
        },
        Scenario {
            name: "proposing stages: A finish with nothing waiting: a caller's finish of conclude, a talk, while no version waits on its origin, ends it finished, waiting on no round",
            cites: &["24", "212"],
            run: a_finish_with_nothing_waiting,
        },
        Scenario {
            name: "proposing stages: A round that waits on nothing: draft waits on its round, and the fake claim store then answers its origin waiting on no version, and draft ends short in flume's words naming the origin, its recipients sent the end short's one notice, whose end names flume retry",
            cites: &["42", "213"],
            run: a_round_that_waits_on_nothing,
        },
        Scenario {
            name: "proposing stages: A retry after a round starts afresh: draft waited on its round and ended short with no round of its own, and its caller's retry starts it with a fresh agent that holds no round, the wait of the start before it over; and it proposes a@1 and waits on a round of its own, whose accept ends it delivered",
            cites: &["42", "212"],
            run: a_retry_after_a_round_starts_afresh,
        },
        Scenario {
            name: "proposing stages: A resumed agent that proposes nothing: draft was sent back, and its resumed agent goes quiet having proposed nothing while the fake claim store answers the same send back again, and draft is not resumed a second time and ends short at once in flume's words that the agent stopped without an answer",
            cites: &["42", "213"],
            run: a_resumed_agent_that_proposes_nothing,
        },
        Scenario {
            name: "proposing stages: A round of an earlier place of the same elaboration: a place launched after an earlier place, whose round on the same origin ended accepted before the new stage began, goes quiet having proposed nothing, and its stage takes no round, is not read delivered and stands idle",
            cites: &["42", "213"],
            run: a_round_of_an_earlier_place_of_the_same_name,
        },
        Scenario {
            name: "proposing stages: An accept ends a stage that stands still: draft ended short by flume, its agent kept open; its caller stopped it once its turn ended; or its caller hibernated it; and ada then accepts a@1, and the next settle ends draft delivered once, its agent ended and never started again, and review starts",
            cites: &["24", "46", "212"],
            run: an_accept_ends_a_stage_that_stands_still,
        },
        Scenario {
            name: "proposing stages: An accept ends a stage whose agent came to its end and was lost after: draft waits on its round, a message resumes it, its agent is lost in the middle of that turn, and ada accepts a@1, and draft ends delivered with no agent started again",
            cites: &["24", "46", "212"],
            run: an_agent_lost_after_it_came_to_its_end,
        },
        Scenario {
            name: "proposing stages: An accept of a part resumes an agent that was cut off: draft's agent was lost in its turn with a@1 proposed, and ada accepts a@1, and draft:1.1 starts carrying draft's session, told of the accept and to propose what is left, draft not delivered; it ends its turn with nothing left, and the same accept ends draft delivered",
            cites: &["24", "46", "213"],
            run: an_accept_of_a_part_resumes_the_agent,
        },
        Scenario {
            name: "proposing stages: What was left is proposed: draft, cut off and resumed by the accept of a@1, proposes b@1 and goes quiet, and waits on its next round, whose accept ends it delivered",
            cites: &["212", "213"],
            run: what_was_left_is_proposed,
        },
        Scenario {
            name: "proposing stages: An agent that was cut off and cannot be resumed: draft's agent was lost in its turn with a@1 proposed, its profile carries no session, and ada accepts a@1, and draft ends short in flume's words naming a@1 and flume retry, with one notice, no agent of it starts, the place's line says cut off, and a later settle changes nothing",
            cites: &["42", "56", "213"],
            run: a_cut_off_agent_that_cannot_be_resumed,
        },
        Scenario {
            name: "proposing stages: An agent that is cut off again: draft, resumed by the accept of a@1, is lost in its turn again, and is resumed no second time on that accept and ends short, cut off",
            cites: &["42", "213"],
            run: an_agent_that_is_cut_off_again,
        },
        Scenario {
            name: "proposing stages: An accept starts no stage that its caller stopped: draft's caller stopped its agent in the middle of its turn, and ada accepts a@1, and draft stays stopped",
            cites: &["212", "213"],
            run: an_accept_starts_no_stopped_stage,
        },
        Scenario {
            name: "proposing stages: Each session of a statechart kind's stage waits on the round: the two sessions of main.work, which deliver claims, go quiet with versions waiting, and both hibernate by the round and the stage goes on, and an accept ends both delivered and the stage passes",
            cites: &["24", "175", "212"],
            run: a_statecharts_sessions_wait_on_the_round,
        },
        Scenario {
            name: "proposing stages: A session of a statechart kind's stage that was cut off: the first session of main.work is lost in its turn and the second waits on the round, and an accept ends the second delivered and resumes the first, the stage going on, until the first ends its turn and the stage passes",
            cites: &["175", "212", "213"],
            run: a_statecharts_session_that_was_cut_off,
        },
        Scenario {
            name: "proposing stages: A statechart kind that proposes with no claims profile: the launch of a statechart kind whose stage main.work delivers claims is refused naming the kind and main.work, and nothing is made",
            cites: &["4"],
            run: a_statechart_that_proposes_with_no_profile,
        },
        Scenario {
            name: "proposing stages: A place that stalled before the update ends by itself: draft ended short with no round of its own and its place reads stalled, flume host starts again, ada having accepted a@1, and the first settle of its watch ends draft delivered, and the next adds no end",
            cites: &["24", "42", "46"],
            run: a_stalled_place_ends_at_the_first_look,
        },
        Scenario {
            name: "proposing stages: A place whose accept an earlier version of flume took, and which it left stalled waiting for its caller's done, is over by itself: flume host starts again, its clock rings for the place at its first look, and the settle makes its work over as done, draft's one delivered end and the accept that ended its round standing as they were, and nothing withdrawn",
            cites: &["24", "114", "130"],
            run: a_place_stalled_for_its_done_is_over_at_the_first_look,
        },
        Scenario {
            name: "proposing stages: An accept before the start that went quiet: draft waits on its round, a message resumes it, and ada accepted a@1 a moment before; its agent goes quiet, and draft ends delivered and not short",
            cites: &["24", "212", "213"],
            run: an_accept_before_the_newest_start,
        },
        Scenario {
            name: "proposing stages: An accept by a clock that is behind: ada accepts a@1 within the minute of draft's start, in an entry after draft's own, at a time a minute before that start, and draft ends delivered and not short",
            cites: &["24", "212"],
            run: an_accept_by_a_clock_that_is_behind,
        },
        Scenario {
            name: "proposing stages: An accept before an answer: draft proposes a@1, stops short, ada accepts a@1 and then draft takes its answer; it goes quiet with nothing new, and past its quiet limit it ends delivered",
            cites: &["24", "198", "212"],
            run: an_accept_before_an_answer,
        },
        Scenario {
            name: "proposing stages: An open question keeps its stage open: draft stops short needing an answer, and a finish that says that it owes nothing is refused; ada accepts a@1, and draft still waits on its answer, its agent kept open",
            cites: &["42", "212"],
            run: an_open_question_keeps_its_stage_open,
        },
        Scenario {
            name: "proposing stages: A question asked again keeps a place open that stalled on its first: draft stops short, its place stalls, and draft asks anew; ada accepts a@1, and draft waits on the new question since it was asked, not stalled, its agent kept open, and so it reads after flume host starts again",
            cites: &["42", "130", "212"],
            run: a_question_asked_again_keeps_its_place_open,
        },
        Scenario {
            name: "proposing stages: A question after a send back is one of its own: draft was ended short by flume, ada sent a@1 back, and the resumed agent stops short; its question stands under a key of its own, and an accept leaves draft waiting on it",
            cites: &["42", "212", "213"],
            run: a_question_after_a_send_back,
        },
        Scenario {
            name: "proposing stages: An accept ends no conversation that its caller has not finished: conclude, a talk, goes on and in another run was lost, while its origin's round ends accepted, and conclude stands as it stood",
            cites: &["24", "212"],
            run: an_accept_ends_no_unfinished_conversation,
        },
        Scenario {
            name: "proposing stages: A drop drops a place that stands still: draft's agent was lost in its turn, and ada drops a@1, and the place's work is over with the end over/dropped, its words naming the drop by ada",
            cites: &["52"],
            run: a_drop_drops_a_place_that_stands_still,
        },
        Scenario {
            name: "proposing stages: A send back resumes a stage that flume ended short: ada sends a@1 back with two notes, and draft:1.1 starts carrying draft's session with the notes, begins, and is not ended short again with flume's old words; a stage that its caller stopped stays stopped",
            cites: &["213"],
            run: a_send_back_resumes_a_stage_ended_short,
        },
        Scenario {
            name: "proposing stages: Two settles read one accept: two settles at once read the round on draft's origin ended accepted, and draft ends once and review starts once",
            cites: &["42", "213"],
            run: two_settles_read_one_accept,
        },
        Scenario {
            name: "proposing stages: A message while the round goes on: draft waits on its round, and its caller messages the place \"add the term too\", and draft resumes its own session with that message and its confirm then the way to stop short, and once its agent has confirmed it and is quiet draft waits on its round again",
            cites: &["52", "213"],
            run: a_message_while_the_round_goes_on,
        },
        Scenario {
            name: "proposing stages: A caller's drop while the round goes on: draft waits on its round, and its caller drops the place, and its work is over with the end over/dropped, no agent closed through the fake terminal",
            cites: &["52", "213"],
            run: a_callers_drop_while_the_round_goes_on,
        },
        Scenario {
            name: "proposing stages: A drop takes back what nobody answered: a@1 and b@1 wait on the place's origin while draft's agent works, and in another run while draft waits on its round, and the caller's drop withdraws each once on the place's drive, and the place is removed",
            cites: &["52"],
            run: a_drop_takes_back_what_nobody_answered,
        },
        Scenario {
            name: "proposing stages: A drop leaves what a person proposed: a@1, an agent's, and b@1, a person's, wait on the place's origin, and the caller's drop withdraws a@1 alone, b@1 waits still, and the place is removed",
            cites: &["52"],
            run: a_drop_leaves_what_a_person_proposed,
        },
        Scenario {
            name: "proposing stages: A drop leaves what a person noted: a@1 with a note that ada did not send, b@1 with one that they sent and c@1 with none wait on the place's own id, and the caller's drop withdraws c@1 alone, with the reason that names the work, and tells its caller so",
            cites: &["52"],
            run: a_drop_leaves_what_a_person_noted,
        },
        Scenario {
            name: "proposing stages: A drop of an open elaboration's place takes back its drafts: draft waited with a@1, a message woke it, and it proposed b@1, and c@1 that ada noted, beside z@1 from before its stage; the caller's drop withdraws b@1 alone, once, and names it as a draft; while draft waits on its round the drop withdraws nothing",
            cites: &["52"],
            run: a_drop_takes_back_an_elaborations_drafts,
        },
        Scenario {
            name: "proposing stages: A drop of an open elaboration's talk: conclude, a talk with no deliverable, went quiet with a@1, works again and proposes b@1; the drop withdraws b@1 alone, after a restart of flume host too",
            cites: &["52"],
            run: a_drop_takes_back_a_talks_drafts,
        },
        Scenario {
            name: "proposing stages: An earlier place holds back no drafts: the first place of an elaboration was dropped, and its document stands for an end that nobody read; the caller drops the second one, whose draft proposed b@1, and b@1 is withdrawn",
            cites: &["17"],
            run: an_earlier_place_with_unread_ends_holds_no_drafts,
        },
        Scenario {
            name: "proposing stages: A round that the person dropped withdraws nothing: ada drops a@1 while draft waits on its round, and the place is dropped and removed with no withdrawal asked",
            cites: &["52"],
            run: a_round_that_the_person_dropped_withdraws_nothing,
        },
        Scenario {
            name: "proposing stages: A withdrawal owed while the claim store cannot be read: the caller's drop is taken, status says that the withdrawal is still owed with the store's words, flume host starts again, and the first settle that reads the store withdraws a@1 once and removes the place",
            cites: &["52"],
            run: a_withdrawal_owed_while_the_store_cannot_be_read,
        },
        Scenario {
            name: "proposing stages: A place that is done withdraws nothing: a@1 waits, the caller says that the place is done, and the place is removed with no withdrawal asked",
            cites: &["52"],
            run: a_place_that_is_done_withdraws_nothing,
        },
        Scenario {
            name: "proposing stages: Status of a waiting round: draft waits on its round, the last read giving a@1 waiting, and status gives draft waiting on the person's round on its origin with a@1 waiting and since when, and the place's line says it waits on the person's round",
            cites: &["56"],
            run: status_of_a_waiting_round,
        },
        Scenario {
            name: "proposing stages: The origin kept: a place launched for an elaboration keeps its id over a restart: status gives it, and its stage's prompt and each read of its round name it",
            cites: &["56"],
            run: the_origin_kept,
        },
        Scenario {
            name: "proposing stages: A place of no elaboration: study--cache launched for none has its own id in flume's store as its origin, and a second one, launched once the first was dropped and tidied, has another",
            cites: &["2"],
            run: a_place_of_no_elaboration_has_its_own_origin,
        },
        Scenario {
            name: "proposing stages: A store that takes a correlation id: draft's agent is given the place's own id in the store's variable and told to give no origin, a@1 waits under that id alone, and its accept ends draft",
            cites: &["56"],
            run: a_store_that_takes_a_correlation_id,
        },
        Scenario {
            name: "proposing stages: An older store: draft's agent is given no variable of the store and told the origin that the place's own id makes, and the accept of a@1 under the origin ends draft",
            cites: &["56"],
            run: an_older_store_is_given_no_id,
        },
        Scenario {
            name: "proposing stages: A store that cannot be asked: no agent of draft opens while the store cannot say what names its claims, and draft is refused with the store's words",
            cites: &["56"],
            run: a_store_that_cannot_be_asked_starts_no_proposal,
        },
        Scenario {
            name: "proposing stages: An open talk is told of a send back: conclude, a talk at work, proposed a@1, and ada sends it back with two notes; the next settle records one message at conclude's address, which gives both notes word for word, each with a@1, and says that the talk goes on; conclude goes on in its session, and no later settle, nor one after flume host starts again, records another",
            cites: &["24", "213"],
            run: an_open_talk_is_told_of_a_send_back,
        },
        Scenario {
            name: "proposing stages: A send back wakes a talk that is asleep: conclude hibernates at its caller's word, and ada sends a@1 back; the next settle resumes its own session as conclude:1.1 with the message, conclude's starts still 1; it proposes a@2, goes quiet and hibernates again, and its caller's finish has it wait on the round on a@2, begun at its last resume, with nothing held of its agent's last turn",
            cites: &["213"],
            run: a_send_back_wakes_a_talk_that_is_asleep,
        },
        Scenario {
            name: "proposing stages: Rounds one after another: a@1 is sent back, conclude proposes a@2 at once, so no settle reads the first round as the origin's last, and a@2 is sent back too; conclude is told of each round by one message of its own",
            cites: &["213"],
            run: rounds_one_after_another,
        },
        Scenario {
            name: "proposing stages: the next words tell of an answer: ada accepts, and in another run drops, what conclude proposed while it is asleep; nobody is woken, status gives the answer as not told, and the first of two messages, sent after flume host started again, begins with it and the second does not",
            cites: &["32", "49"],
            run: the_next_words_tell_of_an_answer,
        },
        Scenario {
            name: "proposing stages: the next words tell of an answer: conclude stopped short with a question and ada accepts a@1; the answer to the question, handed to the agent kept open, begins with the accept, and a message after it does not",
            cites: &["32", "49"],
            run: an_answer_tells_of_an_accept,
        },
        Scenario {
            name: "proposing stages: an answer leaves an elaboration open: draft, of a place of an elaboration, waits on its round, and ada accepts, and in another run drops, a@1; draft has no end and sleeps, review does not start and the place goes on, over a restart too; a message resumes draft's session beginning with that answer; draft proposes b@1 and goes quiet, ada sends it back, and the same session resumes with the notes",
            cites: &["32"],
            run: an_answer_leaves_an_elaboration_open,
        },
        Scenario {
            name: "proposing stages: a stage that answered a message is idle: ada accepted a@1 of draft, of a place of an elaboration, and a message resumes draft, which goes quiet with nothing new for longer than its quiet limit, and draft stands idle with its session kept and nobody gets a notice",
            cites: &["32"],
            run: a_stage_that_answered_a_message_is_idle,
        },
        Scenario {
            name: "proposing stages: A talk sleeps whatever its kind says: draft, which delivers claims, and conclude, which delivers nothing, each the talk of an open elaboration whose kind does not hibernate it, go quiet with nothing proposed; each stands idle with no notice, sleeps an hour on with its agent ended, and wakes in its session at a message",
            cites: &["109", "212", "213"],
            run: a_talk_sleeps_whatever_its_kind_says,
        },
        Scenario {
            name: "proposing stages: A quiet talk that delivers claims: the talk of research, of a place of an elaboration, delivers claims, proposed none, asks nothing and has been quiet for 31 minutes; it runs still, it reads as open and idle since it went quiet, no stop check sends it back and nobody gets a notice; past its hibernate time it sleeps and reads the same, and a message wakes it in its session",
            cites: &["32", "109", "212"],
            run: a_quiet_talk_that_delivers_claims,
        },
        Scenario {
            name: "proposing stages: Cut off, with nothing left: draft, of a place of an elaboration, was lost in its turn with a@1 proposed, and is resumed by ada's accept; it ends its turn with nothing new and stands idle",
            cites: &["32"],
            run: a_cut_off_agent_of_an_elaboration_stands_idle,
        },
        Scenario {
            name: "proposing stages: A send back behind a newer version: draft, of a place of an elaboration, was woken by a message, ada sends a@1 back with two notes, and draft proposes b@1 before a settle reads it; one message gives the notes, also once flume host started again, and draft then waits on b@1 with no resume by that send back",
            cites: &["32"],
            run: a_send_back_behind_a_newer_version,
        },
        Scenario {
            name: "proposing stages: An accept behind a newer version: ada accepts, and in another run drops, a@1, and draft, at work, proposes b@1 before a settle reads it; status gives the answer as not told, and the next message begins with it",
            cites: &["32"],
            run: an_answer_behind_a_newer_version,
        },
        Scenario {
            name: "proposing stages: A send back while a stage of claims asks: draft, of a place of an elaboration, stopped short with a question and ada sends a@1 back, in one run behind b@1 and in another as the last round; one message gives the notes, and the question stands with its agent kept open",
            cites: &["32", "42"],
            run: a_send_back_while_a_stage_of_claims_asks,
        },
        Scenario {
            name: "proposing stages: A send back that got no answer: ada sends a@1 back, flume host starts again, a message arrives meanwhile, and draft, of a place of no elaboration, answers the message and ends its turn; draft ends short in flume's words with one notice, the place goes on, and a retry gives its session the same notes",
            cites: &["32"],
            run: a_send_back_that_got_no_answer,
        },
        Scenario {
            name: "proposing stages: What answers a send back: after ada's send back of a@1, draft, in one run each, proposes b@1, withdraws a@1 itself, and asks a question that is then answered; no run ends draft short, and status names nothing as not answered",
            cites: &["32"],
            run: what_answers_a_send_back,
        },
        Scenario {
            name: "proposing stages: An older proposal answers no notes: draft, the talk of an open elaboration, proposed b@1 in entry 15, before it was told of ada's send back of a@1 in entry 14, and ends its turn with nothing more; status says that the notes on a@1 are not answered, a retry sends them again, and c@1 of entry 16 answers them",
            cites: &["32", "213"],
            run: an_older_proposal_is_no_answer,
        },
        Scenario {
            name: "proposing stages: A talk that did not answer a send back: conclude, a talk of an elaboration, reads ada's notes and goes quiet; it stays open and idle, status says that the notes are not answered, a retry sends it the same notes once more under its first start, and once a@2 waits status says it no more",
            cites: &["32", "213"],
            run: a_talk_that_did_not_answer,
        },
        Scenario {
            name: "proposing stages: A talk of claims that did not answer a send back: draft, which delivers claims in an open elaboration, reads ada's notes on a@1 and goes quiet with nothing proposed; it ends in no way, it stands idle, status names a@1 as not answered, and a retry wakes its session with the same notes; once b@1 waits status names it no more",
            cites: &["32", "213"],
            run: a_talk_of_claims_that_did_not_answer,
        },
        Scenario {
            name: "proposing stages: A message while the store of claims is away: draft, of a place of an elaboration, sleeps on a@1, the claim store cannot be read, a message arrives and flume host starts again; the message resumes draft's session once, and nothing is refused",
            cites: &["32", "49"],
            run: a_message_while_the_store_is_away,
        },
        Scenario {
            name: "proposing stages: A refused resume keeps its session: ada sends a@1 back and the terminal refuses the program, so draft is refused; flume host starts again, and a retry with words goes on with draft's session, its prompt ada's notes and then the retry's words",
            cites: &["32", "49"],
            run: a_refused_resume_keeps_its_session,
        },
        Scenario {
            name: "proposing stages: A crashed talk goes on in its session: the agent of draft, which delivers claims in an open elaboration, is lost in its turn on ada's notes, by a crash and in another run by a restart of its computer, and a retry with words starts draft's session again, its prompt ada's notes and then the retry's words; no fresh agent starts",
            cites: &["45", "49"],
            run: a_crashed_talk_of_claims_goes_on,
        },
        Scenario {
            name: "proposing stages: A crashed talk hears of the round as it stands now: draft, of an open elaboration, was lost in its turn while a@1 waited, and ada then drops a@1; a retry goes on in its session, its prompt the drop and then the retry's words, and status names no answer as not told",
            cites: &["45", "49"],
            run: a_crashed_talk_hears_of_the_round,
        },
        Scenario {
            name: "proposing stages: A refused retry of a crashed talk: draft, of an open elaboration, was lost, and the terminal refuses the program at its retry with words; flume host starts again, and the next retry goes on in the same session, its prompt ada's notes and then the first retry's words",
            cites: &["45", "49"],
            run: a_refused_retry_of_a_crashed_talk,
        },
        Scenario {
            name: "proposing stages: A refused retry tells the agent nothing: draft, of an open elaboration, was lost, ada drops a@1, and the terminal refuses the program at its retry with words; status names the drop as not told, and the next retry with words of its own gives the drop, the first retry's words and its own, each once",
            cites: &["45", "49"],
            run: a_refused_retry_tells_nothing,
        },
        Scenario {
            name: "proposing stages: A crashed talk whose session is gone: draft, which delivers claims, and conclude, which delivers nothing, each of an open elaboration, were lost and their session cannot be carried; a retry is refused saying so and starts no agent, the stage ends short in flume's words, a restart and later settles start none, and one more retry starts a new agent with what the first was to give",
            cites: &["45", "49"],
            run: a_crashed_talk_whose_session_is_gone,
        },
        Scenario {
            name: "proposing stages: A carried start of a crashed talk that does not begin: the program finds no such session as draft, of an open elaboration, is retried with words; draft ends short in flume's words that its session does not go on, no third start opens until one more retry, and that one gives the first retry's words",
            cites: &["45", "49"],
            run: a_carried_start_of_a_crashed_talk,
        },
        Scenario {
            name: "proposing stages: A talk of claims that its terminal brought back bare: after a restart of its computer draft's pane holds an agent that is not flume's; draft is lost with that agent left in its pane, a retry waits beside it, and once it exits draft goes on in its session",
            cites: &["45", "49"],
            run: a_talk_of_claims_brought_back_bare,
        },
        Scenario {
            name: "proposing stages: A talk that was cut off again goes on at a retry: draft, of an open elaboration, resumed by the accept of a@1, is lost in its turn again and ends short cut off, and its caller's retry goes on in its session",
            cites: &["45", "49"],
            run: a_talk_cut_off_again_goes_on,
        },
        Scenario {
            name: "proposing stages: A talk whose account is spent while it asks: draft, of an open elaboration, waits on its answer as its account is spent, and its agent is let go; the answer goes on in draft's session under the pool's other account, its prompt the question and the answer",
            cites: &["42", "49", "145"],
            run: a_talk_whose_account_is_spent_while_it_asks,
        },
        Scenario {
            name: "proposing stages: A talk whose other account does not reach its session: draft, of an open elaboration, asked as its account was spent, and its answer finds no account that reaches the session, so draft ends short in flume's words; a retry after the account's reset goes on in the session under that account, with the question and the answer, and a retry before it starts a new agent",
            cites: &["42", "49", "145"],
            run: a_session_that_is_reached_again,
        },
        Scenario {
            name: "proposing stages: Try again on a talk that sleeps: draft, of an open elaboration, sleeps for three weeks on its question, and a member's retry resumes it in the same session, its start the same and its question open; with no room it waits for it, a second press starts nothing beside it, and once there is room the one resume goes on; and one whose transcript is gone starts afresh, flume's words saying so",
            cites: &["49", "212", "213"],
            run: try_again_on_a_talk_that_sleeps,
        },
        Scenario {
            name: "proposing stages: A command's retry of a talk that sleeps: flume retry with no words starts the sleeping talk of an open elaboration anew, and so it does where its resume waits for room, and the answer names the session it left and whether its resume waited",
            cites: &["49", "213"],
            run: a_commands_retry_of_a_talk_that_sleeps,
        },
        Scenario {
            name: "proposing stages: A crashed stage of claims that is no talk: draft, of a place of no elaboration, was lost in its turn, and a retry starts it with a fresh agent that goes on with no session",
            cites: &["45", "49"],
            run: a_crashed_stage_of_claims_that_is_no_talk,
        },
        Scenario {
            name: "proposing stages: a talk of an elaboration waits: conclude proposed a@1 and is quiet, and status and the place's line say that the place waits on the person, with a@1; a message reaches conclude under its first start; and once ada accepted a@1 the place is open and idle since then",
            cites: &["32", "56"],
            run: a_talk_of_an_elaboration_waits,
        },
        Scenario {
            name: "proposing stages: A send back answers no question of the talk: conclude stopped short with a question that nobody answered, and ada sends a@1 back; the message waits at conclude's address, and the question stands with its agent kept open",
            cites: &["42", "213"],
            run: a_send_back_answers_no_question_of_the_talk,
        },
        Scenario {
            name: "proposing stages: A send back from before the talk: the round on the origin ended sent back before conclude's place was launched, and conclude is told nothing",
            cites: &["213"],
            run: a_send_back_from_before_the_talk,
        },
        Scenario {
            name: "proposing stages: A fresh start of a talk is told no send back that the start before it took: conclude, finished while a@1 waits, is resumed by ada's send back, lost and retried; its second start holds no round and is told nothing, and ada's send back of a@2 then reaches it as one message",
            cites: &["42", "213"],
            run: a_fresh_start_of_a_talk_that_took_a_round,
        },
        Scenario {
            name: "proposing stages: A read that could not run tells no talk anything: the fake claim store cannot read at the settle after ada's send back, which records no message, and the next settle that reads it records one",
            cites: &["213"],
            run: a_talks_round_that_could_not_be_read,
        },
    ]
}

/// The elaboration that a place of these scenarios runs, `elb-1` in the
/// specs, by its id in Rollway's store.
pub const ELABORATION: &str = "5e0c3b1f9a2d47c8b6e1d0a4f7c92b35";

/// The repository's kind `study`, landing nothing: `gather`, delivering
/// commits, then `conclude`, a talk whose agent may propose claims.
pub fn study() -> Kind {
    let gather = stage(
        "gather",
        Some(Deliverable::Commits),
        "Gather {{name}}.\n\n{{brief}}\n\n{{needs}}",
    );
    let conclude = stage(
        "conclude",
        None,
        "Conclude {{name}}.\n\n{{#words}}{{words}}\n\n{{/words}}{{needs}}",
    );
    kind("study", false, vec![gather, conclude])
}

/// The world's repository declaring `kinds`.
fn declaring(world: &World, kinds: Vec<Kind>) {
    world.kinds.set_kinds(REPOSITORY, kinds);
}

/// The refusal of a launch of `kind` named `name`, with nothing made or
/// held, and no place's origin named.
fn refused_whole(world: &World, kind: &str, name: &str) -> Result<String, String> {
    let reason = refused(&world.engine.launch(&launch(kind, name, Some("weigh it"))))?;
    ensure!(
        world.place.log.count("make") == 0,
        "a place was made: {:?}",
        world.place.log.calls()
    );
    ensure!(world.store.places().is_empty(), "held state was left");
    Ok(reason)
}

/// `reason` names each of `named`.
fn names_each(reason: &str, named: &[&str]) -> Outcome {
    for word in named {
        ensure!(
            reason.contains(word),
            "the refusal names not {word}: {reason}"
        );
    }
    Ok(())
}

fn no_claims_profile(_: &()) -> Outcome {
    let world = World::new();
    declaring(&world, vec![paper(false)]);
    let reason = refused_whole(&world, "paper", "cache")?;
    names_each(
        &reason,
        &[
            "paper",
            "draft",
            "binds no claims profile for it to propose through",
        ],
    )?;
    ensure!(
        world.claim_store.log.calls().is_empty(),
        "the fake claim store was asked: {:?}",
        world.claim_store.log.calls()
    );
    Ok(())
}

fn an_origin_the_claims_profile_refuses(_: &()) -> Outcome {
    let world = World::new();
    world.bind_claims();
    declaring(&world, vec![paper(false)]);
    world
        .claim_store
        .refuse(REPOSITORY, "boom finds no repository for this folder");
    let reason = refused_whole(&world, "paper", "cache")?;
    names_each(
        &reason,
        &["paper", "draft", "boom finds no repository for this folder"],
    )
}

fn a_repeating_stage_that_proposes(_: &()) -> Outcome {
    let world = World::new();
    world.bind_claims();
    let mut build = stage(
        "build",
        Some(Deliverable::Claims),
        "Build {{change}}.\n\n{{group}}\n\n{{needs}}",
    );
    build.repeats = true;
    declaring(&world, vec![kind("make", false, vec![build])]);
    let reason = refused_whole(&world, "make", "cache")?;
    names_each(
        &reason,
        &[
            "make",
            "build",
            "flume runs no repeating stage that proposes",
        ],
    )
}

fn the_words_of_a_stage_that_proposes(_: &()) -> Outcome {
    let mut kind = study();
    kind.stages[1] = stage(
        "conclude",
        Some(Deliverable::Claims),
        "Conclude {{name}}.\n\n{{#words}}{{words}}\n\n{{/words}}{{needs}}",
    );
    concludes_with(
        kind,
        &[
            "flume waits on the person's round",
            "brings the send back to this session",
        ],
    )
}

fn the_words_of_a_talk(_: &()) -> Outcome {
    concludes_with(study(), &["reaches you as a message"])
}

/// In a place of `kind` that runs the elaboration, conclude's prompt holds
/// its own text, the elaboration, `told`, that the elaboration goes on until
/// it is closed and the way to stop short, in that order, and gather's
/// prompt holds none of the words of a stage that proposes.
fn concludes_with(kind: Kind, told: &[&str]) -> Outcome {
    let world = World::new();
    let id = studying_of(&world, kind, Some(ELABORATION))?;
    let gather = World::identity("study", "cache", "gather", 1);
    let gathered = world.prompt(&id, &gather).ok_or("gather's prompt")?;
    world.commit("study/cache", &["gather.md"]);
    world.settle(&id);
    let conclude = World::identity("study", "cache", "conclude", 1);
    let concluded = world.prompt(&id, &conclude).ok_or("conclude's prompt")?;
    let way = flume_core::way_to_stop_short(world.agent.as_ref(), &conclude);
    let closed = format!("until {ELABORATION} is closed");
    let order = ["Conclude cache.", ELABORATION]
        .into_iter()
        .chain(told.iter().copied())
        .chain([closed.as_str(), way.as_str()])
        .map(|words| {
            concluded
                .find(words)
                .ok_or_else(|| format!("conclude's prompt holds not {words:?}: {concluded}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    ensure!(
        order.windows(2).all(|pair| pair[0] < pair[1]),
        "conclude's prompt holds its own text, the origin, what it is told and the way to stop short out of order: {concluded}"
    );
    for words in [ELABORATION, "you propose", "person's round"] {
        ensure!(
            !gathered.contains(words),
            "gather's prompt holds {words:?}: {gathered}"
        );
    }
    Ok(())
}

/// The repository's kind `paper`, landing where `lands` says: `draft`,
/// delivering claims, which its kind does not hibernate, then `review`, delivering commits.
pub fn paper(lands: bool) -> Kind {
    let draft = stage(
        "draft",
        Some(Deliverable::Claims),
        "Draft {{name}}.\n\n{{brief}}\n\n{{#words}}{{words}}\n\n{{/words}}{{needs}}",
    );
    let review = stage(
        "review",
        Some(Deliverable::Commits),
        "Review {{name}}.\n\n{{needs}}",
    );
    kind("paper", lands, vec![draft, review])
}

/// draft's start `start` of the paper place `cache`.
pub fn draft_of(start: u32) -> Identity {
    World::identity("paper", "cache", "draft", start)
}

/// The paper place `cache`, of a kind landing where `lands` says, launched
/// with the repository binding the fake claim store and draft begun.
pub fn drafting(world: &World, lands: bool) -> Result<PlaceId, String> {
    drafting_of(world, paper(lands))
}

/// The place `cache` of the paper kind as `kind` declares it, draft begun.
fn drafting_of(world: &World, kind: Kind) -> Result<PlaceId, String> {
    drafting_in(world, kind, None)
}

/// [`drafting_of`], its place of `elaboration` where one is given.
pub fn drafting_in(
    world: &World,
    kind: Kind,
    elaboration: Option<&str>,
) -> Result<PlaceId, String> {
    world.bind_claims();
    declaring(world, vec![kind]);
    let id = World::id("paper", "cache");
    launched(&world.engine.launch(&cache_of("paper", elaboration)))?;
    world.settle(&id);
    match world.stage_state(&id, "draft") {
        Some(StageState::Begun) => Ok(id),
        other => Err(format!("draft did not begin: {other:?}")),
    }
}

/// The stage `stage` of the place `id` as its held state gives it.
pub fn stage_of(world: &World, id: &PlaceId, stage: &str) -> Result<StageHeld, String> {
    world
        .held(id)
        .ok_or("no held state")?
        .stages
        .into_iter()
        .find(|held| held.name == stage)
        .ok_or_else(|| format!("no stage {stage}"))
}

/// The paper place `cache` whose draft committed its deliverable and went
/// quiet, settled, while the fake claim store answers `round` on its origin:
/// the time draft began to wait.
pub fn delivered_draft(world: &World, id: &PlaceId, round: RoundRead) -> Result<Seconds, String> {
    world.answers(id, round);
    world.commit("paper/cache", &["draft.md"]);
    world.host.advance(60);
    let at = world.host.now();
    world.settle(id);
    Ok(at)
}

/// draft waits on its round since `since`: hibernating by its round with
/// its start not live and no end, its starts `starts`, and its round
/// recorded since then.
pub fn waits_on_its_round(world: &World, id: &PlaceId, since: Seconds, starts: u32) -> Outcome {
    let draft = stage_of(world, id, "draft")?;
    let start = draft.start.clone().ok_or("draft holds no start")?;
    ensure_eq!(
        (
            draft.state,
            draft.starts,
            draft.end.is_none(),
            !start.exited(),
            start.hibernated.map(|held| (held.since, held.why)),
            draft.round.as_ref().map(|round| round.since),
        ),
        (
            StageState::Hibernating,
            starts,
            true,
            false,
            Some((since, HibernatedBy::Round)),
            Some(since),
        ),
        "draft's state, its starts, whether its end is none, whether its start is live, its hibernation and since when its round"
    );
    Ok(())
}

/// How many agents the host runs, as status gives it.
fn running(world: &World) -> Result<u32, String> {
    match world.engine().status(None) {
        Answer::Status { host, .. } => Ok(host.running),
        other => Err(format!("status answered {other:?}")),
    }
}

/// The agent `who` of the place's stage `stage` at `index` stops short
/// needing an answer and goes quiet, and its caller's answer is handed to
/// it kept open: the stage begun again under the same start.
fn answered_in_session(
    world: &World,
    id: &PlaceId,
    stage: &str,
    index: usize,
    who: &Identity,
) -> Outcome {
    world.terminal.set_state(who, AgentState::Working);
    super::open_sessions::stops_short(
        world,
        id,
        index,
        who,
        "Which store holds the log?",
        StopKind::NeedsAnswer,
    )?;
    world.terminal.set_state(who, AgentState::Waiting);
    world.settle(id);
    let answered = world.engine.retry(
        id,
        flume_core::Retry::Stage(stage.into()),
        Some("The drive's.".into()),
        false,
    );
    ensure!(
        answered.refusal().is_none(),
        "the answer was refused: {answered:?}"
    );
    ensure_eq!(
        stage_of(world, id, stage)?
            .start
            .map(|start| (start.identity, start.answered)),
        Some((who.clone(), 1)),
        "the start that took the answer, and its answers"
    );
    Ok(())
}

fn each_ask_holds_booms_last_entry(_: &()) -> Outcome {
    // The entry at draft's entry, then at the answer it takes.
    let world = World::new();
    world.claim_store.give_sends(LOCAL_DRIVE, vec![], 40);
    let id = drafting(&world, false)?;
    let draft = stage_of(&world, &id, "draft")?;
    ensure_eq!(
        (
            draft.counts.and_then(|counts| counts.boom),
            draft.start.map(|start| start.last_ask().boom)
        ),
        (
            Some(BoomEntry::Read { entry: 40 }),
            Some(Some(BoomEntry::Read { entry: 40 }))
        ),
        "draft's count and its start's last ask"
    );
    ensure_eq!(
        world.claim_store.log.of("sends"),
        vec![format!("sends {LOCAL_DRIVE} 0")],
        "the reads of the sends"
    );
    world.claim_store.give_sends(LOCAL_DRIVE, vec![], 44);
    answered_in_session(&world, &id, "draft", 0, &draft_of(1))?;
    ensure_eq!(
        stage_of(&world, &id, "draft")?
            .start
            .map(|start| start.last_ask().boom),
        Some(Some(BoomEntry::Read { entry: 44 })),
        "draft's start's last ask once it took its answer"
    );
    // A read that could not run.
    let world = World::new();
    world
        .claim_store
        .cannot_read_sends(LOCAL_DRIVE, Some("the store cannot be opened"));
    let id = drafting(&world, false)?;
    ensure_eq!(
        stage_of(&world, &id, "draft")?
            .counts
            .and_then(|counts| counts.boom),
        Some(BoomEntry::Unread {
            reason: "the store cannot be opened".into()
        }),
        "draft's count, its read of the sends unrun"
    );
    // A stage that proposes nothing.
    let world = World::new();
    let id = studying(&world)?;
    let gather = World::identity("study", "cache", "gather", 1);
    ensure_eq!(
        stage_of(&world, &id, "gather")?
            .counts
            .map(|counts| counts.boom),
        Some(None),
        "gather's count"
    );
    answered_in_session(&world, &id, "gather", 0, &gather)?;
    ensure_eq!(
        stage_of(&world, &id, "gather")?
            .start
            .map(|start| (start.last_ask().boom, start.asked.map(|ask| ask.boom))),
        Some((None, Some(None))),
        "gather's last ask and the ask it took once it took its answer"
    );
    ensure_eq!(
        world.claim_store.log.of("sends"),
        Vec::<String>::new(),
        "the reads of the sends for gather"
    );
    Ok(())
}

fn after_an_answer_only_what_was_proposed_since_counts(_: &()) -> Outcome {
    let world = World::new();
    world.claim_store.give_sends(LOCAL_DRIVE, vec![], 40);
    let id = drafting(&world, false)?;
    let who = draft_of(1);
    world.claim_store.propose_in("a@1", 41);
    world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
    world.claim_store.give_sends(LOCAL_DRIVE, vec![], 44);
    answered_in_session(&world, &id, "draft", 0, &who)?;
    world.terminal.set_state(&who, AgentState::Waiting);
    world.host.advance(60);
    world.settle(&id);
    let draft = stage_of(&world, &id, "draft")?;
    ensure!(
        draft.state.running() && draft.round.is_none(),
        "draft, quiet with nothing proposed since its answer: {:?}, its round {:?}",
        draft.state,
        draft.round
    );
    let words = match world.engine().stop_check(&who.to_string()) {
        Answer::StopCheck { words } => words.unwrap_or_default(),
        other => return Err(format!("the stop check answered {other:?}")),
    };
    ensure!(
        words.contains("a version proposed since the answer it took"),
        "the stop check's words: {words}"
    );
    world.claim_store.propose_in("b@1", 45);
    world.answers(&id, FakeClaimStore::waiting(&["a@1", "b@1"]));
    world.host.advance(60);
    let at = world.host.now();
    world.settle(&id);
    waits_on_its_round(&world, &id, at, 1)
}

fn a_turn_that_a_failed_call_broke_off(_: &()) -> Outcome {
    let broken = || -> Result<(World, PlaceId), String> {
        let world = World::new();
        let id = drafting(&world, false)?;
        world.agent.set_turn(&draft_of(1), TurnRead::BrokenOff);
        world
            .agent
            .set_last_words(&draft_of(1), "the call failed (server_error)");
        world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
        Ok((world, id))
    };
    let (world, id) = broken()?;
    stuck_having_proposed_nothing(&world, &id)?;
    ensure_eq!(
        stage_of(&world, &id, "draft")?
            .end
            .and_then(|end| end.last_words),
        Some("the call failed (server_error)".to_string()),
        "the last words that draft's end carries"
    );
    let (world, id) = broken()?;
    world.settle(&id);
    let state = world.stage_state(&id, "draft");
    ensure!(
        state.is_some_and(StageState::running),
        "draft, its turn broken off: {state:?}"
    );
    world.agent.set_turn(&draft_of(1), TurnRead::Ended);
    world.host.advance(60);
    let at = world.host.now();
    world.settle(&id);
    waits_on_its_round(&world, &id, at, 1)
}

fn a_turn_that_a_usage_limit_broke_off(_: &()) -> Outcome {
    let world = World::new();
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("work-1", None), account("work-2", None)],
    );
    world.host.set_host_pool(Some("work"));
    let id = drafting(&world, false)?;
    world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
    world.terminal.comes_up(AgentState::Working);
    world.agent.set_spent(
        &draft_of(1),
        Spent::Yes {
            until: Some(world.host.now() + 3600),
            words: "a usage limit this test writes".into(),
        },
    );
    world.settle(&id);
    world.settle(&id);
    let draft = stage_of(&world, &id, "draft")?;
    ensure!(
        draft.state.running() && draft.round.is_none(),
        "draft after the limit: {:?}, its round {:?}",
        draft.state,
        draft.round
    );
    ensure_eq!(
        (
            draft.start.map(|start| start.identity),
            account_of(&world, &id, "draft")
        ),
        (Some(draft_of(2)), on("work", "work-2")),
        "draft's next start and its account"
    );
    world.terminal.set_state(&draft_of(2), AgentState::Waiting);
    world.host.advance(60);
    let at = world.host.now();
    world.settle(&id);
    waits_on_its_round(&world, &id, at, 2)
}

fn an_agent_that_exits_in_its_turn(_: &()) -> Outcome {
    for (turn, state) in [
        (TurnRead::UnderWay, StageState::Lost),
        (TurnRead::Unknown, StageState::Lost),
        (TurnRead::Ended, StageState::Hibernating),
    ] {
        let world = World::new();
        let id = drafting(&world, false)?;
        world.agent.set_turn(&draft_of(1), turn);
        world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
        world.terminal.kill(&draft_of(1));
        world.settle(&id);
        let draft = stage_of(&world, &id, "draft")?;
        ensure_eq!(
            (draft.state, draft.round.is_some()),
            (state, state == StageState::Hibernating),
            format!("draft and whether it waits on a round, its agent's turn {turn:?}")
        );
    }
    Ok(())
}

fn a_delivered_stage_waits_on_its_round(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    let at = delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    waits_on_its_round(&world, &id, at, 1)?;
    ensure_eq!(
        world.terminal.log.of("close"),
        vec![format!("close {}", draft_of(1))],
        "the agents closed through the fake terminal"
    );
    let draft = stage_of(&world, &id, "draft")?;
    let start = draft.start.ok_or("draft holds no start")?;
    ensure_eq!(
        draft.round.map(|round| round.began),
        Some(start.started_at),
        "the round began when draft's start did"
    );
    ensure_eq!(
        world.stage_state(&id, "review"),
        Some(StageState::NotReached),
        "review"
    );
    ensure_eq!(running(&world)?, 0, "the agents the host runs");
    Ok(())
}

fn a_long_wait(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    let at = delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    let before = world.held(&id).ok_or("no held state")?;
    for _ in 0..4 {
        world.host.advance(60 * 60);
        world.settle(&id);
    }
    waits_on_its_round(&world, &id, at, 1)?;
    let after = world.held(&id).ok_or("no held state")?;
    let start = stage_of(&world, &id, "draft")?
        .start
        .ok_or("draft holds no start")?;
    ensure!(
        !start.past_limit && start.first_quiet.is_none(),
        "draft read working past its limit or quiet: {start:?}"
    );
    ensure_eq!(
        (after.phase.clone(), after.current, after.ends.len()),
        (before.phase.clone(), before.current, before.ends.len()),
        "the place's phase, its current stage and its ends"
    );
    Ok(())
}

/// The study place `cache` with gather delivered and conclude begun.
pub fn concluding(world: &World) -> Result<PlaceId, String> {
    let id = studying(world)?;
    world.commit("study/cache", &["gather.md"]);
    world.settle(&id);
    match world.stage_state(&id, "conclude") {
        Some(StageState::Begun) => Ok(id),
        other => Err(format!("conclude did not begin: {other:?}")),
    }
}

/// conclude's start `start` of the study place `cache`.
pub fn conclude_of(start: u32) -> Identity {
    World::identity("study", "cache", "conclude", start)
}

/// The place's caller finishes its conversation: the time it did.
pub fn finished(world: &World, id: &PlaceId) -> Result<Seconds, String> {
    world.host.advance(60);
    let at = world.host.now();
    match world.engine().finish(id, false).refusal() {
        Some(reason) => Err(format!("the finish was refused: {reason}")),
        None => Ok(at),
    }
}

fn a_conversation_finished_by_its_caller(_: &()) -> Outcome {
    let world = World::new();
    let id = concluding(&world)?;
    world.answers(&id, FakeClaimStore::waiting(&["n@1"]));
    let at = finished(&world, &id)?;
    let conclude = stage_of(&world, &id, "conclude")?;
    let start = conclude.start.clone().ok_or("conclude holds no start")?;
    ensure_eq!(
        (
            conclude.state,
            conclude.end.is_none(),
            !start.exited(),
            start.hibernated.map(|held| (held.since, held.why)),
            conclude.round.map(|round| (round.began, round.since)),
        ),
        (
            StageState::Hibernating,
            true,
            false,
            Some((at, HibernatedBy::Round)),
            Some((start.started_at, at)),
        ),
        "conclude's state, whether its end is none, whether its start is live, its hibernation and its round"
    );
    ensure_eq!(
        world.terminal.log.of("close").last().cloned(),
        Some(format!("close {}", conclude_of(1))),
        "the agent closed last"
    );
    let held = world.held(&id).ok_or("no held state")?;
    ensure!(
        !held
            .ends
            .iter()
            .any(|end| matches!(&end.of, EndOf::Stage { stage, .. } if stage == "conclude")),
        "an end of conclude was recorded: {:?}",
        held.ends
    );
    ensure!(
        world
            .engine()
            .finish(&id, false)
            .refusal()
            .is_some_and(|reason| reason.contains("person's round")),
        "a second finish was not refused naming the round"
    );
    Ok(())
}

/// The settle of a caller's watch over the host: the places it settled.
fn watched(world: &World) -> Result<Vec<PlaceId>, String> {
    match world.engine().settle_every(60) {
        Answer::Settled { places, .. } => Ok(places),
        other => Err(format!("the watch's settle answered {other:?}")),
    }
}

fn the_round_goes_on(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    let at = delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    let before = world.held(&id).ok_or("no held state")?;
    ensure_eq!(
        before.stages[0]
            .round
            .as_ref()
            .map(|round| round.waiting.clone()),
        Some(vec!["a@1".to_string()]),
        "the versions that wait, as the settle that hibernated draft read them"
    );
    world.claim_store.log.clear();
    for n in 1..=2 {
        world.host.advance(60);
        let places = watched(&world)?;
        ensure!(
            places.contains(&id),
            "the watch's settle {n} settled not the place: {places:?}"
        );
        ensure_eq!(
            world.claim_store.log.of("round"),
            vec![format!("round {} local", world.origin(&id)); n],
            "the reads of the round"
        );
    }
    ensure_eq!(world.held(&id), Some(before), "the place's held state");
    waits_on_its_round(&world, &id, at, 1)
}

fn a_read_that_could_not_run(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    let at = delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    let before = world.held(&id).ok_or("no held state")?;
    world
        .claim_store
        .cannot_read(Some("the store cannot be opened"));
    world.host.advance(60);
    world.settle(&id);
    let mut after = world.held(&id).ok_or("no held state")?;
    ensure_eq!(
        after.stages[0]
            .round
            .as_ref()
            .and_then(|round| round.unread.clone()),
        Some("the store cannot be opened".to_string()),
        "the words of the read that could not run"
    );
    if let Some(round) = after.stages[0].round.as_mut() {
        round.unread = None;
    }
    ensure_eq!(after, before, "the place's held state but the read's words");
    waits_on_its_round(&world, &id, at, 1)?;
    ensure_eq!(
        round_of_status(&world, &id)?.and_then(|round| round.unread),
        Some("the store cannot be opened".to_string()),
        "the words status gives of the read that could not run"
    );
    world.claim_store.cannot_read(None);
    world.host.advance(60);
    world.answers(
        &id,
        FakeClaimStore::accepted("ada", 12, world.host.now(), &["a@1"]),
    );
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "draft"),
        Some(StageState::Delivered),
        "draft once a read ran and found the round accepted"
    );
    Ok(())
}

/// The fake claim store answers the round on `origin` ended accepted by ada,
/// now, and the place `id` is settled.
fn accepted_now(world: &World, id: &PlaceId) {
    world.host.advance(60);
    world.answers(
        id,
        FakeClaimStore::accepted("ada", 12, world.host.now(), &["a@1"]),
    );
    world.settle(id);
}

fn an_accept_moves_the_place_on(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    accepted_now(&world, &id);
    let draft = stage_of(&world, &id, "draft")?;
    ensure_eq!(
        (
            draft.state,
            draft.starts,
            draft.round.and_then(|round| round.taken)
        ),
        (StageState::Delivered, 1, Some(12)),
        "draft's state, its starts and the round it took"
    );
    ensure_eq!(
        world.stage_state(&id, "review"),
        Some(StageState::Begun),
        "review"
    );
    let opened: Vec<String> = world.terminal.log.of("open");
    ensure!(
        !opened
            .iter()
            .any(|line| line.contains(&draft_of(1).to_string()) && line.contains(":draft:1.")),
        "an agent of draft started again: {opened:?}"
    );
    ensure!(
        draft
            .start
            .is_some_and(|start| start.resumes.is_empty() && start.exited()),
        "draft's session was resumed"
    );
    Ok(())
}

fn an_accept_of_a_landing_kinds_last_stage(_: &()) -> Outcome {
    let world = World::new();
    world.bind_claims();
    let mut lone = paper(true);
    lone.stages.truncate(1);
    declaring(&world, vec![lone]);
    let id = World::id("paper", "cache");
    launched(
        &world
            .engine
            .launch(&launch("paper", "cache", Some("weigh it"))),
    )?;
    world.settle(&id);
    let head = world.commit("paper/cache", &["draft.md"]);
    world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
    world.host.advance(60);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "draft"),
        Some(StageState::Hibernating),
        "draft while its round goes on"
    );
    ensure_eq!(
        world.queue.log.of("submit"),
        Vec::<String>::new(),
        "submissions while it waits"
    );
    accepted_now(&world, &id);
    // The fake merge queue lands it at once, so the settle may have tidied
    // the place away by now.
    ensure!(
        matches!(
            world.stage_state(&id, "draft"),
            Some(StageState::Delivered) | None
        ),
        "draft once accepted: {:?}",
        world.stage_state(&id, "draft")
    );
    ensure_eq!(
        world.queue.log.of("submit"),
        vec![format!("submit paper/cache {head} main at 0")],
        "the place's submission"
    );
    Ok(())
}

fn an_accept_of_a_conversation(_: &()) -> Outcome {
    let world = World::new();
    let id = concluding(&world)?;
    world.answers(&id, FakeClaimStore::waiting(&["n@1"]));
    finished(&world, &id)?;
    ensure_eq!(
        world.stage_state(&id, "conclude"),
        Some(StageState::Hibernating),
        "conclude while its round goes on"
    );
    world.keeps(&id);
    accepted_now(&world, &id);
    ensure_eq!(
        world.stage_state(&id, "conclude"),
        Some(StageState::Finished),
        "conclude"
    );
    let held = world.held(&id).ok_or("no held state")?;
    ensure!(
        matches!(
            held.phase,
            Phase::Over {
                over: Over::Done,
                ..
            } | Phase::Gone {
                over: Over::Done,
                ..
            } | Phase::Tidied {
                over: Over::Done,
                ..
            }
        ),
        "the place's phase once its last stage finished: {:?}",
        held.phase
    );
    Ok(())
}

/// draft's first start names the session `s-1`, which the login
/// environment's configuration home reaches, so a resume carries it.
fn carrying(world: &World) {
    world.agent.set_session(&draft_of(1), "s-1");
    world.agent.carry_to(
        FakeAgent::LOGIN,
        Carry::Yes {
            session: "s-1".into(),
        },
    );
}

/// draft's start `start` resumed `resume` times.
fn draft_resumed(start: u32, resume: u32) -> Identity {
    Identity {
        resume,
        ..draft_of(start)
    }
}

/// The two notes ada writes on a@1: on paragraph 2, and on the words "a
/// drive" of paragraph 3.
fn two_notes() -> Vec<RoundNote> {
    vec![
        FakeClaimStore::note("a-2", "a", "1", 2, "say why it is read once", None),
        FakeClaimStore::note(
            "a-3",
            "a",
            "1",
            3,
            "say what a drive is",
            Some(("each place names ", "a drive", " when it is made")),
        ),
    ]
}

/// The paper place `cache` whose draft waits on its round, carrying its
/// session, and which ada then sends back with two notes, the resumed
/// agent coming up working: the place.
fn sent_back_twice_noted(world: &World) -> Result<PlaceId, String> {
    carrying(world);
    let id = drafting(world, false)?;
    delivered_draft(world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    world.terminal.comes_up(AgentState::Working);
    world.host.advance(60);
    world.answers(
        &id,
        FakeClaimStore::sent_back("ada", 14, world.host.now(), &["a@1"], two_notes()),
    );
    world.settle(&id);
    Ok(id)
}

fn two_notes_sent_back(_: &()) -> Outcome {
    let world = World::new();
    let id = sent_back_twice_noted(&world)?;
    let resumed = draft_resumed(1, 1);
    let draft = stage_of(&world, &id, "draft")?;
    let start = draft.start.clone().ok_or("draft holds no start")?;
    ensure_eq!(
        (
            &start.identity,
            !start.exited(),
            draft.starts,
            draft.state.running()
        ),
        (&resumed, true, 1, true),
        "draft's start, whether it is live, the stage's starts and whether it runs"
    );
    ensure_eq!(
        resumed.to_string(),
        format!("flume:{}:paper--cache:draft:1.1", resumed.repository),
        "the resumed agent's name"
    );
    let resume = start
        .resumes
        .last()
        .ok_or("draft's start holds no resume")?;
    ensure_eq!(
        (
            resume.by,
            resume.conversation.carried,
            start.start_record.session.as_deref()
        ),
        (ResumedBy::Round, true, Some("s-1")),
        "draft's resume, whether it carried the session, and the session its record names"
    );
    ensure_eq!(
        draft.round.and_then(|round| round.taken),
        Some(14),
        "the round draft took"
    );
    let prompt = world.prompt(&id, &resumed).ok_or("the resume's prompt")?;
    let way = flume_core::way_to_stop_short(world.agent.as_ref(), &resumed);
    let at = |words: &str| {
        prompt
            .find(words)
            .ok_or_else(|| format!("the resume's prompt holds not {words:?}: {prompt}"))
    };
    let order = [
        at("sent back")?,
        at("by ada in entry 14")?,
        at("a@1, paragraph 2, quoted:\n  > say why it is read once")?,
        at("a@1, paragraph 3, on the words \"a drive\"")?,
        at("say what a drive is")?,
        at(&way)?,
    ];
    ensure!(
        order.windows(2).all(|pair| pair[0] < pair[1]),
        "the resume's prompt gives the send back, its notes and the way to stop short out of order: {prompt}"
    );
    ensure!(
        prompt.ends_with(&way),
        "the way to stop short is not last: {prompt}"
    );
    Ok(())
}

fn the_next_round(_: &()) -> Outcome {
    let world = World::new();
    world.claim_store.give_sends(LOCAL_DRIVE, vec![], 10);
    let id = sent_back_twice_noted(&world)?;
    let resumed = draft_resumed(1, 1);
    world.commit("paper/cache", &["draft.md"]);
    world.answers(&id, FakeClaimStore::waiting(&["a@2"]));
    world.terminal.set_state(&resumed, AgentState::Waiting);
    world.host.advance(60);
    let at = world.host.now();
    world.settle(&id);
    waits_on_its_round(&world, &id, at, 1)?;
    let draft = stage_of(&world, &id, "draft")?;
    let start = draft.start.clone().ok_or("draft holds no start")?;
    let resume = start
        .resumes
        .last()
        .ok_or("draft's start holds no resume")?;
    ensure_eq!(
        (
            start.identity.clone(),
            draft
                .round
                .as_ref()
                .map(|round| (round.began, round.waiting.clone(), round.taken))
        ),
        (
            resumed.clone(),
            Some((resume.at, vec!["a@2".to_string()], Some(14)))
        ),
        "draft's start and its round, begun at the resume"
    );
    ensure_eq!(
        world.terminal.log.of("close").last().cloned(),
        Some(format!("close {resumed}")),
        "the resumed agent closed"
    );
    world.host.advance(60);
    world.answers(
        &id,
        FakeClaimStore::accepted("ada", 20, world.host.now(), &["a@2"]),
    );
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "draft"),
        Some(StageState::Delivered),
        "draft"
    );
    ensure_eq!(
        said_of_rounds(&world, "v10.WaitStarted", "review_start_boom_entry"),
        vec![Some(10), Some(14)],
        "the entries of Boom's log that draft's two rounds began at"
    );
    Ok(())
}

/// The place at `id`'s location, over, as the store holds it now, under
/// its own id or the id of the document its tidy kept for its ends: the
/// outcome its end in flume's store gives, and the words of its end of
/// the work.
pub fn over_end(world: &World, id: &PlaceId) -> Result<(String, Option<String>), String> {
    let held = world
        .store
        .places()
        .into_iter()
        .filter_map(|place| world.held(&place))
        .find(|held| held.place.location == id.0 && held.phase != Phase::Live)
        .ok_or("no held state of the place over")?;
    let outcome = world
        .ended(&held)
        .ok_or("flume's store holds no end of the place")?;
    let words = held.ends.iter().find_map(|end| match &end.of {
        EndOf::Over { words, .. } => Some(words.clone()),
        _ => None,
    });
    Ok((outcome, words.flatten()))
}

/// draft waits, and the fake claim store answers its round with `round` made
/// now: the place's end once settled, and the agents closed meanwhile.
fn dropped_by(
    world: &World,
    round: impl Fn(Seconds) -> RoundRead,
) -> Result<(String, Option<String>, usize), String> {
    let id = drafting(world, false)?;
    delivered_draft(world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    let closed = world.terminal.log.count("close");
    world.host.advance(60);
    world.answers(&id, round(world.host.now()));
    world.settle(&id);
    let (outcome, words) = over_end(world, &id)?;
    Ok((outcome, words, world.terminal.log.count("close") - closed))
}

fn the_person_drops_the_proposal(_: &()) -> Outcome {
    let world = World::new();
    let (outcome, words, closed) = dropped_by(&world, |at| {
        FakeClaimStore::dropped("ada", 16, at, &["a@1"])
    })?;
    ensure_eq!(
        (outcome.as_str(), closed),
        ("dropped", 0),
        "the place's end and the agents closed by the drop"
    );
    let words = words.ok_or("the end carries no words")?;
    ensure!(
        words.contains("dropped by ada in entry 16")
            && words.contains(&world.origin(&World::id("paper", "cache"))),
        "the end's words name not the drop by ada: {words}"
    );
    Ok(())
}

fn the_author_withdraws_the_proposal(_: &()) -> Outcome {
    let world = World::new();
    let (outcome, words, closed) = dropped_by(&world, |at| {
        FakeClaimStore::withdrawn(16, at, &["a@1"], "folded into b")
    })?;
    ensure_eq!(
        (outcome.as_str(), closed),
        ("dropped", 0),
        "the place's end and the agents closed by the withdrawal"
    );
    let words = words.ok_or("the end carries no words")?;
    ensure!(
        words.contains("withdrawn by its author") && words.contains("folded into b"),
        "the end's words name not the withdrawal and its reason: {words}"
    );
    Ok(())
}

/// draft ended short in flume's words naming its origin, its start's
/// resumes `resumes`.
fn ended_short_naming_the_origin(world: &World, id: &PlaceId, resumes: usize) -> Outcome {
    let draft = stage_of(world, id, "draft")?;
    let end = draft.end.clone().ok_or("draft has no end")?;
    let words = end.words.clone().unwrap_or_default();
    let origin = world.origin(id);
    ensure_eq!(
        (
            draft.state,
            end.needs,
            end.no_round_on.as_deref(),
            draft.start.map(|start| start.resumes.len()),
        ),
        (
            StageState::EndedShort,
            Some(StopKind::NeedsAnswer),
            Some(origin.as_str()),
            Some(resumes),
        ),
        "draft's state, what its end needs, the origin it found no round on, and its resumes"
    );
    ensure!(
        words.contains(&origin) && words.contains("flume retry paper--cache"),
        "draft's end's words name not the origin and the command that clears it: {words}"
    );
    Ok(())
}

/// draft, whose agent went quiet having proposed nothing, goes on until its
/// quiet limit passes, and then ends short as a stuck stage does, its start's
/// resumes `resumes`.
fn stuck_having_proposed_nothing(world: &World, id: &PlaceId) -> Outcome {
    world.host.advance(60);
    world.settle(id);
    let state = world.stage_state(id, "draft");
    ensure!(
        state.is_some_and(StageState::running),
        "draft, quiet for a minute: {state:?}"
    );
    world.host.advance(24 * 60 * 60);
    world.settle(id);
    let draft = stage_of(world, id, "draft")?;
    let end = draft.end.clone().ok_or("draft has no end")?;
    ensure_eq!(
        (
            draft.state,
            end.needs,
            end.no_round_on,
            draft.start.map(|start| start.resumes.len()),
        ),
        (
            StageState::EndedShort,
            Some(StopKind::NeedsAnswer),
            None,
            Some(0),
        ),
        "draft's state, what its end needs, the origin of no round, and its resumes"
    );
    let words = end.words.unwrap_or_default();
    ensure!(
        words.contains("flume retry paper--cache"),
        "draft's end's words name not the command that clears it: {words}"
    );
    Ok(())
}

fn nothing_proposed(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    world.answers(&id, FakeClaimStore::waiting(&[]));
    world.commit("paper/cache", &["draft.md"]);
    stuck_having_proposed_nothing(&world, &id)
}

fn a_finish_with_nothing_waiting(_: &()) -> Outcome {
    let world = World::new();
    let id = concluding(&world)?;
    world.answers(&id, FakeClaimStore::waiting(&[]));
    world.keeps(&id);
    finished(&world, &id)?;
    ensure_eq!(
        world.stage_state(&id, "conclude"),
        Some(StageState::Finished),
        "conclude"
    );
    Ok(())
}

/// The paper place `cache`, its draft ended short by flume, since the claim
/// store holds no round of its own on the place's origin.
pub fn draft_with_no_round(world: &World) -> Result<PlaceId, String> {
    let id = drafting(world, false)?;
    delivered_draft(world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    world.answers(&id, FakeClaimStore::waiting(&[]));
    world.settle(&id);
    ended_short_naming_the_origin(world, &id, 0)?;
    Ok(id)
}

fn a_round_that_waits_on_nothing(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session(CALLER, AgentState::Waiting);
    let id = draft_with_no_round(&world)?;
    let notices: Vec<String> = world
        .terminal
        .notices(CALLER)
        .into_iter()
        .filter(|item| item.contains("draft"))
        .collect();
    // The line tells what waits, and the inbox gives how to go on.
    ensure!(
        notices.len() == 1
            && notices[0].contains(&format!(
                "draft found no round of its own on {}",
                world.origin(&id)
            ))
            && world.noticed(CALLER, "clear: flume retry paper--cache") == 1,
        "the notices of draft's end: {notices:?}"
    );
    Ok(())
}

/// How many waits on a round the drive's store holds begun, and how many of
/// them stand open.
fn round_waits(world: &World) -> (usize, usize) {
    let events = world.drive.events();
    let ids = |name: &str, of: fn(&Value) -> bool| -> Vec<String> {
        let named = events.iter().filter(|event| event.name() == name);
        let args = named.map(|event| event.args()).filter(of);
        args.map(|args| args["wait_id"].to_string()).collect()
    };
    let begun = ids("v10.WaitStarted", |args| {
        args["waiting_on"] == "claims_review"
    });
    let ended = ids("v10.WaitEnded", |_| true);
    let open = begun.iter().filter(|id| !ended.contains(id)).count();
    (begun.len(), open)
}

fn a_retry_after_a_round_starts_afresh(_: &()) -> Outcome {
    let world = World::new();
    let id = draft_with_no_round(&world)?;
    world.host.advance(60);
    let retry = flume_core::Retry::Stage("draft".into());
    taken(&world.engine.retry(&id, retry, None, false))?;
    world.settle(&id);
    let draft = stage_of(&world, &id, "draft")?;
    ensure_eq!(
        (draft.state, draft.starts, draft.round, round_waits(&world)),
        (StageState::Begun, 2, None, (1, 0)),
        "draft's state, its starts, its round, and the waits on a round begun and open"
    );
    let at = delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    waits_on_its_round(&world, &id, at, 2)?;
    ensure_eq!(round_waits(&world), (2, 1), "the waits on a round");
    accepted_now(&world, &id);
    ensure_eq!(
        (
            world.stage_state(&id, "draft"),
            delivered_ends(&world, &id)?,
            round_waits(&world)
        ),
        (Some(StageState::Delivered), 1, (2, 0)),
        "draft once ada accepted, its ends delivered, and the waits on a round"
    );
    Ok(())
}

fn a_resumed_agent_that_proposes_nothing(_: &()) -> Outcome {
    let world = World::new();
    let id = sent_back_twice_noted(&world)?;
    ends_its_turn(&world, &id, 1);
    stopped_without_an_answer(&world, &id)?;
    ensure!(
        world.terminal.opened(&draft_resumed(1, 2)).is_none(),
        "draft was resumed a second time"
    );
    Ok(())
}

fn a_round_of_an_earlier_place_of_the_same_name(_: &()) -> Outcome {
    let world = World::new();
    world.claim_store.answer(
        ELABORATION,
        FakeClaimStore::accepted("ada", 9, world.host.now(), &["a@1"]),
    );
    world.host.advance(60 * 60);
    let id = drafting_in(&world, paper(false), Some(ELABORATION))?;
    for wait in [60, 24 * 60 * 60] {
        world.host.advance(wait);
        world.settle(&id);
    }
    let draft = stage_of(&world, &id, "draft")?;
    ensure_eq!(
        (
            draft.state,
            draft.end.is_none(),
            draft.round.is_none(),
            world.stage_state(&id, "review"),
        ),
        // Idle for a day, the talk of an open elaboration sleeps.
        (
            StageState::Hibernating,
            true,
            true,
            Some(StageState::NotReached),
        ),
        "draft's state, whether it has no end and holds no round, and review"
    );
    let stands = world.status(&id)?.elaboration.map(|of| of.stands);
    ensure_eq!(
        stands,
        Some(flume_core::ElaborationStands::Idle),
        "how the elaboration stands"
    );
    Ok(())
}

/// How the draft of a place came to stand still.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Still {
    EndedShort,
    Lost,
    Stopped,
    Hibernated,
}

/// The paper place `cache` whose draft stands still as `still` says, with no
/// round of it ended.
fn standing_still(world: &World, still: Still) -> Result<PlaceId, String> {
    let mut kind = paper(false);
    kind.stages[0].hibernates = still == Still::Hibernated;
    let id = drafting_of(world, kind)?;
    world.commit("paper/cache", &["draft.md"]);
    let state = match still {
        Still::EndedShort => {
            world.answers(&id, FakeClaimStore::waiting(&[]));
            stuck_having_proposed_nothing(world, &id)?;
            StageState::EndedShort
        }
        Still::Lost => {
            world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
            world.agent.set_turn(&draft_of(1), TurnRead::UnderWay);
            world.terminal.kill(&draft_of(1));
            world.settle(&id);
            StageState::Lost
        }
        Still::Stopped => {
            taken(&world.engine().stop(&id, true))?;
            StageState::Stopped
        }
        Still::Hibernated => {
            taken(&world.engine().hibernate(&id, true))?;
            StageState::Hibernating
        }
    };
    ensure_eq!(
        world.stage_state(&id, "draft"),
        Some(state),
        format!("draft, {still:?}")
    );
    Ok(id)
}

/// `answer`, which has to be taken.
fn taken(answer: &Answer) -> Outcome {
    match answer.refusal() {
        Some(reason) => Err(format!("it was refused: {reason}")),
        None => Ok(()),
    }
}

/// How many ends delivered of draft the place `id` holds.
fn delivered_ends(world: &World, id: &PlaceId) -> Result<usize, String> {
    let held = world.held(id).ok_or("no held state")?;
    let delivered = |end: &&EndHeld| matches!(&end.of, EndOf::Stage { stage, state: StageState::Delivered, .. } if stage == "draft");
    Ok(held.ends.iter().filter(delivered).count())
}

/// draft ended delivered once, by the round in entry 12, with no agent of it
/// live or started again, and review runs.
fn ended_by_its_round(world: &World, id: &PlaceId) -> Outcome {
    let draft = stage_of(world, id, "draft")?;
    let start = draft.start.ok_or("draft holds no start")?;
    ensure_eq!(
        (
            draft.state,
            draft.starts,
            draft.round.and_then(|round| round.taken),
            start.exited(),
            delivered_ends(world, id)?,
        ),
        (StageState::Delivered, 1, Some(12), true, 1),
        "draft's state, its starts, the round it took, whether its agent ended, and its ends delivered"
    );
    ensure!(
        world
            .stage_state(id, "review")
            .is_some_and(StageState::running),
        "review: {:?}",
        world.stage_state(id, "review")
    );
    Ok(())
}

fn an_accept_ends_a_stage_that_stands_still(_: &()) -> Outcome {
    for still in [Still::EndedShort, Still::Stopped, Still::Hibernated] {
        let world = World::new();
        let id = standing_still(&world, still).map_err(|why| format!("{still:?}: {why}"))?;
        accepted_now(&world, &id);
        ended_by_its_round(&world, &id).map_err(|why| format!("{still:?}: {why}"))?;
        world.host.advance(60);
        world.settle(&id);
        ensure_eq!(
            delivered_ends(&world, &id)?,
            1,
            format!("{still:?}: draft's ends delivered a settle later")
        );
    }
    Ok(())
}

fn an_agent_lost_after_it_came_to_its_end(_: &()) -> Outcome {
    let world = World::new();
    carrying(&world);
    let id = drafting(&world, false)?;
    delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    world.terminal.works_once_sent();
    world.host.advance(60);
    world.message(&id, "ops", "add the term too")?;
    let resumed = draft_resumed(1, 1);
    world.settle(&id);
    world.agent.set_turn(&resumed, TurnRead::UnderWay);
    world.terminal.kill(&resumed);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "draft"),
        Some(StageState::Lost),
        "draft, its resumed agent lost in its turn"
    );
    accepted_now(&world, &id);
    ended_by_its_round(&world, &id)?;
    ensure!(
        world.terminal.opened(&draft_resumed(1, 2)).is_none(),
        "draft was resumed after the accept"
    );
    Ok(())
}

/// The paper place `cache` whose draft, its session carried, was lost in its
/// turn with a@1 proposed, and which ada's accept of a@1 then resumed, the
/// resumed agent at work on its prompt: the place.
fn resumed_by_an_accept(world: &World) -> Result<PlaceId, String> {
    carrying(world);
    let id = standing_still(world, Still::Lost)?;
    world.terminal.works_once_sent();
    accepted_now(world, &id);
    let draft = stage_of(world, &id, "draft")?;
    let start = draft.start.ok_or("draft holds no start")?;
    let resume = start
        .resumes
        .last()
        .map(|of| (of.by, of.conversation.carried));
    ensure_eq!(
        (
            draft.state.running(),
            draft.starts,
            start.identity,
            resume,
            draft.round.and_then(|round| round.taken),
            delivered_ends(world, &id)?,
        ),
        (
            true,
            1,
            draft_resumed(1, 1),
            Some((ResumedBy::Round, true)),
            Some(12),
            0,
        ),
        "whether draft runs, its starts, its start, its resume, the round it took and its ends delivered"
    );
    ensure_eq!(
        world.stage_state(&id, "review"),
        Some(StageState::NotReached),
        "review"
    );
    Ok(id)
}

fn an_accept_of_a_part_resumes_the_agent(_: &()) -> Outcome {
    let world = World::new();
    let id = resumed_by_an_accept(&world)?;
    let resumed = draft_resumed(1, 1);
    let prompt = world.prompt(&id, &resumed).ok_or("the resume's prompt")?;
    let way = flume_core::way_to_stop_short(world.agent.as_ref(), &resumed);
    super::kept_words::in_order(
        &prompt,
        &[
            "You were cut off",
            "accepted by ada in entry 12: a@1",
            "Propose what is left",
            &way,
        ],
    )?;
    world.terminal.set_state(&resumed, AgentState::Waiting);
    world.host.advance(60);
    world.settle(&id);
    ended_by_its_round(&world, &id)
}

fn what_was_left_is_proposed(_: &()) -> Outcome {
    let world = World::new();
    let id = resumed_by_an_accept(&world)?;
    world.answers(&id, FakeClaimStore::waiting(&["b@1"]));
    world
        .terminal
        .set_state(&draft_resumed(1, 1), AgentState::Waiting);
    world.host.advance(60);
    let at = world.host.now();
    world.settle(&id);
    waits_on_its_round(&world, &id, at, 1)?;
    world.host.advance(60);
    world.answers(
        &id,
        FakeClaimStore::accepted("ada", 20, world.host.now(), &["b@1"]),
    );
    world.settle(&id);
    let draft = stage_of(&world, &id, "draft")?;
    ensure_eq!(
        (
            draft.state,
            draft.round.and_then(|round| round.taken),
            delivered_ends(&world, &id)?
        ),
        (StageState::Delivered, Some(20), 1),
        "draft's state, the round it took and its ends delivered"
    );
    Ok(())
}

/// draft ended short cut off, its start's resumes `resumes`: its end names
/// a@1, no end delivered stands, and the place's line says so.
fn ended_short_cut_off(world: &World, id: &PlaceId, resumes: usize) -> Outcome {
    ended_short_naming_the_origin(world, id, resumes)?;
    let end = stage_of(world, id, "draft")?.end;
    let words = end.and_then(|end| end.words).unwrap_or_default();
    ensure!(
        words.contains("cut off") && words.contains("a@1"),
        "draft's end's words say not that it was cut off, and what it had proposed: {words}"
    );
    ensure_eq!(delivered_ends(world, id)?, 0, "draft's ends delivered");
    let line = world.status(id)?.line.full;
    ensure!(line.contains("cut off"), "the place's line: {line}");
    ensure_eq!(
        world.stage_state(id, "review"),
        Some(StageState::NotReached),
        "review"
    );
    Ok(())
}

fn a_cut_off_agent_that_cannot_be_resumed(_: &()) -> Outcome {
    let world = World::new();
    // A notice goes to a session that waits, and the next one at once only
    // where its agent read what the last one named, here draft's loss.
    world.terminal.add_session(CALLER, AgentState::Waiting);
    let id = standing_still(&world, Still::Lost)?;
    world.reads(CALLER);
    accepted_now(&world, &id);
    ended_short_cut_off(&world, &id, 0)?;
    for agent in [draft_resumed(1, 1), draft_of(2)] {
        ensure!(
            world.terminal.opened(&agent).is_none(),
            "the agent {agent} started"
        );
    }
    ensure_eq!(
        world.noticed(CALLER, "draft cut off, ended short by flume"),
        1,
        "the notices of draft's end"
    );
    let before = world.held(&id);
    world.host.advance(60);
    world.settle(&id);
    ensure_eq!(world.held(&id), before, "the place a settle later");
    Ok(())
}

fn an_agent_that_is_cut_off_again(_: &()) -> Outcome {
    let world = World::new();
    let id = resumed_by_an_accept(&world)?;
    let resumed = draft_resumed(1, 1);
    world.settle(&id);
    world.agent.set_turn(&resumed, TurnRead::UnderWay);
    world.terminal.kill(&resumed);
    world.host.advance(60);
    world.settle(&id);
    ended_short_cut_off(&world, &id, 1)?;
    ensure!(
        world.terminal.opened(&draft_resumed(1, 2)).is_none(),
        "draft was resumed a second time on one accept"
    );
    Ok(())
}

fn an_accept_starts_no_stopped_stage(_: &()) -> Outcome {
    let world = World::new();
    carrying(&world);
    let id = drafting(&world, false)?;
    world.agent.set_turn(&draft_of(1), TurnRead::UnderWay);
    taken(&world.engine().stop(&id, true))?;
    accepted_now(&world, &id);
    ensure_eq!(
        (
            world.stage_state(&id, "draft"),
            world.terminal.opened(&draft_resumed(1, 1)).is_none()
        ),
        (Some(StageState::Stopped), true),
        "draft, stopped by its caller, and whether no agent of it was resumed"
    );
    Ok(())
}

/// The statechart kind `one`, landing, its stage `main.work` two sessions
/// that deliver claims.
fn charted() -> Kind {
    chart_kind(
        "one",
        &statecharts::one_stage(true, "stage", statecharts::ON_PASSED),
        vec![(
            "main.work",
            chart_stage(listed(2), Deliverable::Claims, "Work on {{brief}}."),
        )],
    )
}

/// The session `n` of `main.work`, by its name.
fn worker(n: u32) -> String {
    format!("main.work#1/{n}")
}

/// The place `a` of the kind `one`, both its sessions begun and a commit
/// made in it. The merge queue holds its submission, so the place stands to be
/// read once its stage passed.
fn charted_begun(world: &World) -> Result<PlaceId, String> {
    world.queue.plan_submits(vec![Plan::Hold]);
    world.bind_claims();
    declaring(world, vec![charted()]);
    launched(&world.engine.launch(&launch("one", "a", Some("weigh it"))))?;
    let id = World::id("one", "a");
    statecharts::settles(world, &id, 2);
    sessions_are(world, &id, [StageState::Begun; 2])?;
    world.commit("one/a", &["work.md"]);
    Ok(id)
}

/// The states of the two sessions of `main.work`.
fn sessions_are(world: &World, id: &PlaceId, states: [StageState; 2]) -> Outcome {
    let of = |n: u32| stage_of(world, id, &worker(n)).map(|stage| stage.state);
    ensure_eq!([of(1)?, of(2)?], states, "the two sessions");
    Ok(())
}

fn a_statecharts_sessions_wait_on_the_round(_: &()) -> Outcome {
    let world = World::new();
    let id = charted_begun(&world)?;
    world.answers(&id, FakeClaimStore::waiting(&["a@1", "b@1"]));
    world.host.advance(60);
    statecharts::settles(&world, &id, 2);
    sessions_are(&world, &id, [StageState::Hibernating; 2])?;
    ensure_eq!(
        statecharts::at(&world, &id, "main"),
        Some("work".to_string()),
        "the region main while the round goes on"
    );
    accepted_now(&world, &id);
    world.settle(&id);
    sessions_are(&world, &id, [StageState::Delivered; 2])?;
    ensure_eq!(
        statecharts::at(&world, &id, "main"),
        Some("done".to_string()),
        "the region main once the round was accepted"
    );
    Ok(())
}

fn a_statecharts_session_that_was_cut_off(_: &()) -> Outcome {
    let world = World::new();
    let id = charted_begun(&world)?;
    let first = World::identity("one", "a", &worker(1), 1);
    world.agent.set_session(&first, "s-1");
    world.agent.carry_to(
        FakeAgent::LOGIN,
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    world.agent.set_turn(&first, TurnRead::UnderWay);
    world.terminal.kill(&first);
    world.answers(&id, FakeClaimStore::waiting(&["a@1", "b@1"]));
    world.host.advance(60);
    statecharts::settles(&world, &id, 2);
    sessions_are(&world, &id, [StageState::Lost, StageState::Hibernating])?;
    world.terminal.works_once_sent();
    accepted_now(&world, &id);
    world.settle(&id);
    let resumed = Identity { resume: 1, ..first };
    let held = stage_of(&world, &id, &worker(1))?;
    ensure_eq!(
        (
            held.state.running(),
            held.start.map(|start| start.identity),
            stage_of(&world, &id, &worker(2))?.state,
            statecharts::at(&world, &id, "main"),
        ),
        (
            true,
            Some(resumed.clone()),
            StageState::Delivered,
            Some("work".to_string()),
        ),
        "whether the first session runs, its start, the second session and the region main"
    );
    world.terminal.set_state(&resumed, AgentState::Waiting);
    world.host.advance(60);
    statecharts::settles(&world, &id, 2);
    sessions_are(&world, &id, [StageState::Delivered; 2])?;
    ensure_eq!(
        statecharts::at(&world, &id, "main"),
        Some("done".to_string()),
        "the region main once the first session ended its turn"
    );
    Ok(())
}

fn a_statechart_that_proposes_with_no_profile(_: &()) -> Outcome {
    let world = World::new();
    declaring(&world, vec![charted()]);
    let reason = refused_whole(&world, "one", "a")?;
    names_each(
        &reason,
        &[
            "one",
            "main.work",
            "binds no claims profile for it to propose through",
        ],
    )
}

fn a_stalled_place_ends_at_the_first_look(_: &()) -> Outcome {
    let world = World::new();
    let id = draft_with_no_round(&world)?;
    world.host.advance(10 * 60);
    world.settle(&id);
    ensure!(
        world
            .held(&id)
            .and_then(|held| held.waiting)
            .is_some_and(|waiting| waiting.stalled),
        "the place does not read stalled"
    );
    world.answers(
        &id,
        FakeClaimStore::accepted("ada", 12, world.host.now(), &["a@1"]),
    );
    world.host.advance(13 * 60 * 60);
    world.restart();
    let settled = watched(&world)?;
    ensure!(
        settled.contains(&id),
        "the first look settled not the place: {settled:?}"
    );
    ended_by_its_round(&world, &id)?;
    world.host.advance(60);
    watched(&world)?;
    ensure_eq!(
        delivered_ends(&world, &id)?,
        1,
        "draft's ends delivered a look later"
    );
    Ok(())
}

/// Whole number `field` of each event `name` of a person's round that the
/// drive holds, in the store's order.
fn said_of_rounds(world: &World, name: &str, field: &str) -> Vec<Option<u64>> {
    let mut rounds: Vec<Value> = vec![];
    let mut said = vec![];
    for event in world.drive.events() {
        let args = event.args();
        if event.name() == "v10.WaitStarted" && args["waiting_on"] == "claims_review" {
            rounds.push(args["wait_id"].clone());
        }
        if event.name() == name && rounds.contains(&args["wait_id"]) {
            said.push(args[field].as_u64());
        }
    }
    said
}

/// flume starts again over the events of the drive, the kind that the place
/// was launched with put as `change` leaves it, and each round's begin with
/// the time that an earlier version of flume wrote in place of an entry of
/// Boom's log.
fn started_again_with(world: &World, change: impl Fn(&mut Kind)) -> Outcome {
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    for event in world.drive.events() {
        let args = event.args();
        let (Some(file), Some(of)) = (args["kind_file"].as_str(), args["place_id"].as_str()) else {
            continue;
        };
        let of = PlaceId::new(of);
        let text = materials::read(&*world.store, &of, file)?.ok_or("no file of the kind")?;
        let mut said: Value = serde_json::from_str(&text).map_err(|why| why.to_string())?;
        let mut kind: Kind =
            serde_json::from_value(said["kind"].take()).map_err(|why| why.to_string())?;
        change(&mut kind);
        said["kind"] = serde_json::to_value(kind).map_err(|why| why.to_string())?;
        let written = materials::write(&*world.store, &of, &said.to_string())?;
        files.insert(file.to_string(), written);
    }
    ensure!(!files.is_empty(), "no event names the place's kind");
    world.drive.write_as_earlier(|event| {
        let mut args = event.args();
        let written = args["kind_file"].as_str().and_then(|file| files.get(file));
        if let Some(written) = written {
            args["kind_file"] = written.as_str().into();
        }
        if event.name() == "v10.WaitStarted" && args["waiting_on"] == "claims_review" {
            args["review_start_boom_entry"] = 1_798_469_120.into();
        }
        Event::read(event.name(), args).expect("the event as the earlier flume wrote it")
    });
    world.restart();
    Ok(())
}

/// The earlier version had each place of a kind that lands nothing wait at its
/// kind's end for its caller's done. A stage that delivers commits for a
/// person's word waits so still, by the same events, so draft's kind says that
/// while the accept is taken and the place stalls.
fn a_place_stalled_for_its_done_is_over_at_the_first_look(_: &()) -> Outcome {
    let world = World::new();
    let mut ruling = paper(false);
    ruling.stages.truncate(1);
    let id = drafting_of(&world, ruling)?;
    delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    started_again_with(&world, |kind| {
        kind.stages[0].deliverables = vec![Deliverable::Commits];
    })?;
    world.host.advance(60);
    world.answers(
        &id,
        FakeClaimStore::accepted("ada", 25, world.host.now(), &["a@1"]),
    );
    world.settle(&id);
    world.host.advance(STALL_AFTER);
    world.settle(&id);
    started_again_with(&world, |kind| {
        kind.stages[0].deliverables = vec![Deliverable::Claims];
    })?;
    let held = world.held(&id).ok_or("no held state")?;
    ensure_eq!(
        (
            held.phase.clone(),
            held.stages[0].state,
            held.waiting
                .map(|waiting| (waiting.on.why, waiting.stalled)),
        ),
        (
            Phase::Live,
            StageState::Delivered,
            Some((Waits::Delivered, true))
        ),
        "the place as the earlier flume left it"
    );

    // flume host's first look, the places that its clock rings for, and the
    // settle of this one.
    world.host.advance(9 * 60 * 60);
    let engine = world.engine();
    let look = engine.look(60)?;
    let rung = engine.ring();
    engine.end_look(&look);
    ensure!(rung.contains(&id), "the clock rang for {rung:?} alone");
    engine.settle_beside(&id);
    ensure!(world.held(&id).is_none(), "{id} stands");
    super::end_delivery::end_keyed(&world, &id, "over/done")?;
    let count = |name: &str| {
        let events = world.drive.events();
        events.iter().filter(|event| event.name() == name).count()
    };
    ensure_eq!(
        ["v10.StageEnded", "v10.WaitOverdue", "v10.PlaceEnded"].map(count),
        [1, 1, 1],
        "the ends of draft, the stalls and the ends of the place"
    );
    ensure_eq!(
        said_of_rounds(&world, "v10.WaitEnded", "review_end_boom_entry"),
        vec![Some(25)],
        "the accept that ended the round"
    );
    ensure_eq!(withdrawals(&world), Vec::<String>::new(), "the withdrawals");
    ensure_eq!(world.place.log.count("remove"), 1, "the removals");
    Ok(())
}

fn an_accept_before_the_newest_start(_: &()) -> Outcome {
    let world = World::new();
    carrying(&world);
    let id = drafting(&world, false)?;
    delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    world.terminal.comes_up(AgentState::Working);
    world.host.advance(60);
    let accepted = world.host.now();
    world.host.advance(5);
    world.message(&id, "ops", "add the term too")?;
    world.answers(&id, FakeClaimStore::accepted("ada", 12, accepted, &["a@1"]));
    let resumed = draft_resumed(1, 1);
    ensure_eq!(
        stage_of(&world, &id, "draft")?
            .start
            .map(|start| (start.identity, start.started_at > accepted)),
        Some((resumed.clone(), true)),
        "draft's start and whether it began after the accept"
    );
    world.confirm_every(&world.address(&id)?);
    world.terminal.set_state(&resumed, AgentState::Waiting);
    world.host.advance(60);
    world.settle(&id);
    ended_by_its_round(&world, &id)
}

fn an_accept_by_a_clock_that_is_behind(_: &()) -> Outcome {
    let world = World::new();
    world.claim_store.give_sends(LOCAL_DRIVE, vec![], 10);
    let id = drafting(&world, false)?;
    let start = stage_of(&world, &id, "draft")?
        .start
        .ok_or("draft holds no start")?;
    let behind = start.started_at - 60;
    delivered_draft(
        &world,
        &id,
        FakeClaimStore::accepted("ada", 12, behind, &["a@1"]),
    )?;
    ended_by_its_round(&world, &id)
}

fn an_accept_before_an_answer(_: &()) -> Outcome {
    let world = World::new();
    world.claim_store.give_sends(LOCAL_DRIVE, vec![], 10);
    let id = drafting(&world, false)?;
    let who = draft_of(1);
    world.commit("paper/cache", &["draft.md"]);
    world.claim_store.propose_in("a@1", 11);
    world.answers(
        &id,
        FakeClaimStore::accepted("ada", 12, world.host.now(), &["a@1"]),
    );
    world.claim_store.give_sends(LOCAL_DRIVE, vec![], 14);
    answered_in_session(&world, &id, "draft", 0, &who)?;
    world.terminal.set_state(&who, AgentState::Waiting);
    world.host.advance(60);
    world.settle(&id);
    world.host.advance(24 * 60 * 60);
    world.settle(&id);
    ended_by_its_round(&world, &id)
}

fn an_open_question_keeps_its_stage_open(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    let who = draft_of(1);
    super::open_sessions::stops_short(
        &world,
        &id,
        0,
        &who,
        "Which store holds the log?",
        StopKind::NeedsAnswer,
    )?;
    world.terminal.set_state(&who, AgentState::Waiting);
    world.settle(&id);
    let finished = world.engine().finish_owing_nothing(&id, false);
    ensure!(
        finished
            .refusal()
            .is_some_and(|why| why.contains("which the person's round ends")),
        "a finish that says draft owes nothing: {finished:?}"
    );
    accepted_now(&world, &id);
    let draft = stage_of(&world, &id, "draft")?;
    ensure_eq!(
        (
            draft.state,
            draft.round.is_none(),
            draft.start.map(|start| start.exited()),
            draft.end.and_then(|end| end.words),
        ),
        (
            StageState::EndedShort,
            true,
            Some(false),
            Some("Which store holds the log?".to_string()),
        ),
        "draft's state, whether it holds no round, whether its agent ended, and its question"
    );
    Ok(())
}

/// draft waits on the question `words` of its start, asked at `since` as the
/// second of its start, with its agent kept open, no round and no stall.
fn waits_on_its_second_question(
    world: &World,
    id: &PlaceId,
    words: &str,
    since: Seconds,
) -> Outcome {
    let draft = stage_of(world, id, "draft")?;
    ensure_eq!(
        (
            draft.state,
            draft.start.map(|start| (start.answered, start.exited())),
            draft.end.and_then(|end| end.words),
        ),
        (
            StageState::EndedShort,
            Some((1, false)),
            Some(words.to_string()),
        ),
        "draft's state, its asks and whether its agent ended, and its question"
    );
    let status = world.status(id)?;
    ensure_eq!(
        (status.waiting_on.and_then(|on| on.since), status.stalled),
        (Some(since), false),
        "since when the place waits, and whether it is stalled"
    );
    let held = world.held(id).ok_or("no held state")?;
    let asked = held.ends.iter().rev().find_map(|end| match &end.of {
        EndOf::Stage {
            state: StageState::EndedShort,
            answered,
            end,
            ..
        } => Some((*answered, end.words.clone())),
        _ => None,
    });
    ensure_eq!(
        asked,
        Some((1, Some(words.to_string()))),
        "the newest stop-short that the place holds"
    );
    ensure_eq!(delivered_ends(world, id)?, 0, "draft's ends delivered");
    Ok(())
}

fn a_question_asked_again_keeps_its_place_open(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    let who = draft_of(1);
    let asks = |words: &str| {
        super::open_sessions::stops_short(&world, &id, 0, &who, words, StopKind::NeedsAnswer)
    };
    asks("Which store holds the log?")?;
    world.terminal.set_state(&who, AgentState::Waiting);
    world.settle(&id);
    world.host.advance(STALL_AFTER);
    world.settle(&id);
    ensure!(world.status(&id)?.stalled, "the place is not stalled");
    world.host.advance(60);
    let second = "Which of the drive's stores?";
    let since = asks(second)?;
    world.settle(&id);
    waits_on_its_second_question(&world, &id, second, since)?;
    accepted_now(&world, &id);
    waits_on_its_second_question(&world, &id, second, since)?;
    world.restarts_as_it_stood(&id)?;
    world.settle(&id);
    waits_on_its_second_question(&world, &id, second, since)
}

fn a_question_after_a_send_back(_: &()) -> Outcome {
    let world = World::new();
    carrying(&world);
    let id = standing_still(&world, Still::EndedShort)?;
    sent_back_now(&world, &id);
    world.host.advance(60);
    world.settle(&id);
    let resumed = draft_resumed(1, 1);
    let words = "Which drive do the notes mean?";
    let since =
        super::open_sessions::stops_short(&world, &id, 0, &resumed, words, StopKind::NeedsAnswer)?;
    world.terminal.set_state(&resumed, AgentState::Waiting);
    world.settle(&id);
    waits_on_its_second_question(&world, &id, words, since)?;
    world.host.advance(60);
    world.answers(
        &id,
        FakeClaimStore::accepted("ada", 20, world.host.now(), &["a@1"]),
    );
    world.settle(&id);
    waits_on_its_second_question(&world, &id, words, since)?;
    world.restarts_as_it_stood(&id)
}

fn an_accept_ends_no_unfinished_conversation(_: &()) -> Outcome {
    for lost in [false, true] {
        let world = World::new();
        let id = concluding(&world)?;
        if lost {
            world.terminal.kill(&conclude_of(1));
            world.settle(&id);
        }
        let before = world.stage_state(&id, "conclude");
        accepted_now(&world, &id);
        let expected = match lost {
            true => StageState::Lost,
            false => StageState::Begun,
        };
        ensure_eq!(
            (before, world.stage_state(&id, "conclude")),
            (Some(expected), Some(expected)),
            format!("conclude before the accept and after it, lost {lost}")
        );
    }
    Ok(())
}

fn a_drop_drops_a_place_that_stands_still(_: &()) -> Outcome {
    let world = World::new();
    let id = standing_still(&world, Still::Lost)?;
    world.host.advance(60);
    world.answers(
        &id,
        FakeClaimStore::dropped("ada", 16, world.host.now(), &["a@1"]),
    );
    world.settle(&id);
    let (outcome, words) = over_end(&world, &id)?;
    ensure_eq!(outcome, "dropped", "the place's end");
    let words = words.ok_or("the end carries no words")?;
    ensure!(
        words.contains("dropped by ada in entry 16")
            && words.contains(&world.origin(&World::id("paper", "cache"))),
        "the end's words name not the drop by ada: {words}"
    );
    Ok(())
}

/// ada sends a@1 back in entry 14 with two notes, a resumed agent working from
/// its prompt on, and the place settles.
fn sent_back_now(world: &World, id: &PlaceId) {
    world.terminal.works_once_sent();
    world.host.advance(60);
    world.answers(
        id,
        FakeClaimStore::sent_back("ada", 14, world.host.now(), &["a@1"], two_notes()),
    );
    world.settle(id);
}

fn a_send_back_resumes_a_stage_ended_short(_: &()) -> Outcome {
    let world = World::new();
    carrying(&world);
    let id = standing_still(&world, Still::EndedShort)?;
    sent_back_now(&world, &id);
    let resumed = draft_resumed(1, 1);
    let prompt = world.prompt(&id, &resumed).ok_or("the resume's prompt")?;
    ensure!(
        prompt.contains("by ada in entry 14") && prompt.contains("say why it is read once"),
        "the resume's prompt gives not the send back and its notes: {prompt}"
    );
    world.host.advance(60);
    world.settle(&id);
    let draft = stage_of(&world, &id, "draft")?;
    ensure_eq!(
        (
            draft.state,
            draft.starts,
            draft.start.map(|start| start.identity),
            draft.round.and_then(|round| round.taken),
        ),
        (StageState::Begun, 1, Some(resumed), Some(14)),
        "draft's state once its resumed agent began, its starts, its start and the round it took"
    );
    // The caller's stop holds until the caller's retry.
    let world = World::new();
    let id = standing_still(&world, Still::Stopped)?;
    sent_back_now(&world, &id);
    ensure_eq!(
        world.stage_state(&id, "draft"),
        Some(StageState::Stopped),
        "draft, stopped by its caller and sent back"
    );
    Ok(())
}

fn two_settles_read_one_accept(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    world.host.advance(60);
    world.answers(
        &id,
        FakeClaimStore::accepted("ada", 12, world.host.now(), &["a@1"]),
    );
    let other = world.engine();
    let place = id.clone();
    world.store.before_next_write(move || {
        other.settle(Some(&place));
    });
    world.settle(&id);
    let held = world.held(&id).ok_or("no held state")?;
    let ends: Vec<&EndHeld> = held
        .ends
        .iter()
        .filter(|end| matches!(&end.of, EndOf::Stage { stage, state: StageState::Delivered, .. } if stage == "draft"))
        .collect();
    ensure_eq!(ends.len(), 1, "draft's ends delivered");
    let review = stage_of(&world, &id, "review")?;
    ensure_eq!(
        (review.state.running(), review.starts),
        (true, 1),
        "whether review runs, and its starts"
    );
    Ok(())
}

fn a_message_while_the_round_goes_on(_: &()) -> Outcome {
    let world = World::new();
    carrying(&world);
    let id = drafting(&world, false)?;
    delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    world.terminal.comes_up(AgentState::Working);
    world.host.advance(60);
    let key = world.message(&id, "ops", "add the term too")?;
    let resumed = draft_resumed(1, 1);
    let draft = stage_of(&world, &id, "draft")?;
    let start = draft.start.clone().ok_or("draft holds no start")?;
    let resume = start
        .resumes
        .last()
        .ok_or("draft's start holds no resume")?
        .clone();
    ensure_eq!(
        (&start.identity, !start.exited(), resume.by, resume.conversation.carried, draft.starts),
        (&resumed, true, ResumedBy::Message, true, 1),
        "draft's start, whether it is live, what resumed it, whether it carried the session, and its starts"
    );
    ensure_eq!(
        world.prompt(&id, &resumed),
        Some(format!(
            "{}\n\n{}",
            world.carried(&key, &world.address(&id)?)?,
            flume_core::way_to_stop_short(world.agent.as_ref(), &resumed)
        )),
        "the resume's prompt"
    );
    world.terminal.set_state(&resumed, AgentState::Waiting);
    world.host.advance(60);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "draft").map(StageState::running),
        Some(true),
        "whether draft runs while its agent has not confirmed the message"
    );
    world.confirm_every(&world.address(&id)?);
    world.host.advance(60);
    let at = world.host.now();
    world.settle(&id);
    waits_on_its_round(&world, &id, at, 1)?;
    ensure_eq!(
        stage_of(&world, &id, "draft")?
            .round
            .map(|round| round.began),
        Some(resume.at),
        "the round begun at the message's resume"
    );
    Ok(())
}

fn a_callers_drop_while_the_round_goes_on(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    let closed = world.terminal.log.count("close");
    world.host.advance(60);
    if let Some(reason) = world.engine().drop_place(&id, false).refusal() {
        return Err(format!("the drop was refused: {reason}"));
    }
    let (outcome, words) = over_end(&world, &id)?;
    ensure_eq!(
        (
            outcome.as_str(),
            words,
            world.terminal.log.count("close") - closed
        ),
        ("dropped", Some("its caller dropped it".to_string()), 0),
        "the place's end, its words and the agents closed by the drop"
    );
    Ok(())
}

/// The withdrawals that the fake claim store was asked.
pub fn withdrawals(world: &World) -> Vec<String> {
    world.claim_store.log.of("withdraw")
}

/// The withdrawal of `version` as the fake claim store logs it, on the drive
/// of the place `held`.
fn withdrawal(held: &HeldState, version: &str) -> String {
    format!(
        "withdraw {version} {} The paper cache was dropped.",
        held.place.drive
    )
}

/// The place `id` dropped by its caller, whatever its agent does.
fn dropped_now(world: &World, id: &PlaceId) -> Outcome {
    match world.engine().drop_place(id, true).refusal() {
        Some(reason) => Err(format!("the drop was refused: {reason}")),
        None => Ok(()),
    }
}

/// The versions that the drop of `id` by its caller tells them it took back.
fn taken_back(world: &World, id: &PlaceId) -> Result<Vec<String>, String> {
    match world.engine().drop_place(id, true) {
        flume_core::Answer::Acted {
            tidy: Some(tidy), ..
        } => Ok(tidy
            .taken_back
            .into_iter()
            .flat_map(|taken| taken.versions)
            .collect()),
        other => Err(format!("the drop: {other:?}")),
    }
}

fn a_drop_leaves_what_a_person_noted(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    world.answers(&id, FakeClaimStore::waiting(&["a@1", "b@1", "c@1"]));
    let held = world.held(&id).ok_or("no held state")?;
    world.claim_store.note_on("a@1");
    let sent = super::sent_notes::note_on(None, "b", 1, "say why");
    let sent = super::sent_notes::send_of(3712, vec![sent]);
    world
        .claim_store
        .give_sends(&held.place.drive, vec![sent], 3712);
    ensure_eq!(
        taken_back(&world, &id)?,
        vec!["c@1"],
        "what the drop took back"
    );
    ensure_eq!(
        withdrawals(&world),
        vec![withdrawal(&held, "c@1")],
        "the withdrawals"
    );
    ensure_eq!(world.place.log.count("remove"), 1, "the removals");
    Ok(())
}

fn a_drop_takes_back_an_elaborations_drafts(_: &()) -> Outcome {
    // On its round, it waits with all that stands there.
    let world = World::new();
    let id = drafted_for_an_elaboration(&world)?;
    ensure_eq!(
        taken_back(&world, &id)?,
        Vec::<String>::new(),
        "on its round"
    );
    ensure_eq!(withdrawals(&world), Vec::<String>::new(), "on its round");
    ensure_eq!(world.place.log.count("remove"), 1, "the removals");

    let world = World::new();
    let id = drafted_for_an_elaboration(&world)?;
    world.terminal.comes_up(AgentState::Working);
    world.message(&id, "ops", "is that all?")?;
    world.confirm_every(&world.address(&id)?);
    world.claim_store.propose_in("z@1", 0);
    world.claim_store.note_on("c@1");
    round_ends(&world, &id, |_| {
        FakeClaimStore::waiting(&["a@1", "b@1", "c@1", "z@1"])
    });
    world.restarts_as_it_stood(&id)?;
    let held = world.held(&id).ok_or("no held state")?;
    match world.engine().drop_place(&id, true) {
        Answer::Acted {
            tidy: Some(tidy), ..
        } => ensure_eq!(
            tidy.taken_back,
            vec![flume_core::TakenBack {
                place: id.clone(),
                versions: vec!["b@1".into()],
                drafts: true,
            }],
            "what the drop tells its caller"
        ),
        other => return Err(format!("the drop: {other:?}")),
    }
    ensure_eq!(
        withdrawals(&world),
        vec![withdrawal(&held, "b@1")],
        "the withdrawals"
    );
    ensure_eq!(world.place.log.count("remove"), 1, "the removals");
    Ok(())
}

fn a_drop_takes_back_a_talks_drafts(_: &()) -> Outcome {
    let world = World::new();
    let id = talking_in(&world, true, Some(ELABORATION))?;
    let who = conclude_of(1);
    world.terminal.set_state(&who, AgentState::Working);
    world.host.advance(60);
    world.settle(&id);
    world.terminal.set_state(&who, AgentState::Waiting);
    round_ends(&world, &id, |_| FakeClaimStore::waiting(&["a@1"]));
    world.terminal.set_state(&who, AgentState::Working);
    round_ends(&world, &id, |_| FakeClaimStore::waiting(&["a@1", "b@1"]));
    world.restarts_as_it_stood(&id)?;
    ensure_eq!(taken_back(&world, &id)?, vec!["b@1"], "what the drop took");
    let asked = withdrawals(&world);
    ensure!(
        asked.len() == 1 && asked[0].contains("b@1"),
        "the withdrawals: {asked:?}"
    );
    Ok(())
}

fn an_earlier_place_with_unread_ends_holds_no_drafts(_: &()) -> Outcome {
    let world = World::new();
    world.bind_claims();
    declaring(&world, vec![paper(false)]);
    // Its ends go to a reader whom no pane holds, so nobody reads them.
    let owed = Launch {
        recipients: vec!["ops".into()],
        ..cache_of("paper", Some(ELABORATION))
    };
    launched(&world.engine.launch(&owed))?;
    let first = World::id("paper", "cache");
    world.settle(&first);
    lost_in_its_turn(&world, &first, "draft", &draft_of(1))?;
    dropped_now(&world, &first)?;
    world.settle(&first);
    ensure_eq!(
        super::end_delivery::kept_pending_for(&world)?,
        vec!["ops"],
        "whom the first place's document waits on"
    );

    let again = Launch {
        name: "again".into(),
        id: Some("fedcba9876543210fedcba9876543210".into()),
        ..cache_of("paper", Some(ELABORATION))
    };
    launched(&world.engine.launch(&again))?;
    let id = World::id("paper", "again");
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "draft"),
        Some(StageState::Begun),
        "draft of the second place"
    );
    // Still at work, so what it proposed is a draft, on no round yet.
    let start = stage_of(&world, &id, "draft")?.start.ok_or("no start")?;
    world
        .terminal
        .set_state(&start.identity, AgentState::Working);
    world.answers(&id, FakeClaimStore::waiting(&["b@1"]));
    ensure_eq!(taken_back(&world, &id)?, vec!["b@1"], "what the drop took");
    Ok(())
}

fn a_drop_takes_back_what_nobody_answered(_: &()) -> Outcome {
    for on_its_round in [false, true] {
        let world = World::new();
        let id = drafting(&world, false)?;
        let round = FakeClaimStore::waiting(&["a@1", "b@1"]);
        match on_its_round {
            true => {
                delivered_draft(&world, &id, round)?;
            }
            false => world.answers(&id, round),
        }
        let held = world.held(&id).ok_or("no held state")?;
        ensure_eq!(withdrawals(&world), Vec::<String>::new(), "before the drop");
        ensure_eq!(
            taken_back(&world, &id)?,
            vec!["a@1", "b@1"],
            "what the drop tells its caller"
        );
        ensure_eq!(
            withdrawals(&world),
            vec![withdrawal(&held, "a@1"), withdrawal(&held, "b@1")],
            format!("the withdrawals, on its round {on_its_round}")
        );
        ensure_eq!(world.place.log.count("remove"), 1, "the removals");
        ensure_eq!(over_end(&world, &id)?.0, "dropped", "the place's end");
    }
    Ok(())
}

fn a_drop_leaves_what_a_person_proposed(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    world.claim_store.propose_by_person("b@1");
    world.answers(&id, FakeClaimStore::waiting(&["a@1", "b@1"]));
    let drive = world.held(&id).ok_or("no held state")?.place.drive;
    dropped_now(&world, &id)?;
    ensure_eq!(
        world.claim_store.round(&world.origin(&id), None, &drive),
        FakeClaimStore::waiting(&["b@1"]),
        "what waits after the drop"
    );
    ensure_eq!(world.place.log.count("remove"), 1, "the removals");
    Ok(())
}

fn a_round_that_the_person_dropped_withdraws_nothing(_: &()) -> Outcome {
    let world = World::new();
    let (outcome, ..) = dropped_by(&world, |at| {
        FakeClaimStore::dropped("ada", 16, at, &["a@1"])
    })?;
    ensure_eq!(outcome, "dropped", "the place's end");
    ensure_eq!(withdrawals(&world), Vec::<String>::new(), "the withdrawals");
    ensure_eq!(world.place.log.count("remove"), 1, "the removals");
    Ok(())
}

fn a_withdrawal_owed_while_the_store_cannot_be_read(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
    let held = world.held(&id).ok_or("no held state")?;
    world
        .claim_store
        .cannot_read(Some("the store cannot be opened"));
    dropped_now(&world, &id)?;
    let owed = |world: &World| -> Outcome {
        let status = world.status(&id)?;
        let phase = serde_json::to_string(&status.phase).map_err(|why| why.to_string())?;
        ensure!(
            ["dropped", "still owed", "the store cannot be opened"]
                .iter()
                .all(|word| phase.contains(word)),
            "status does not say what is owed: {phase}"
        );
        ensure_eq!(world.place.log.count("remove"), 0, "the removals");
        Ok(())
    };
    owed(&world)?;
    world.restart();
    world.engine().settle(None);
    owed(&world)?;
    ensure_eq!(withdrawals(&world), Vec::<String>::new(), "while unread");
    world.claim_store.cannot_read(None);
    world.engine().settle(None);
    world.engine().settle(None);
    ensure_eq!(
        withdrawals(&world),
        vec![withdrawal(&held, "a@1")],
        "the withdrawals once it reads"
    );
    ensure_eq!(world.place.log.count("remove"), 1, "the removals");
    Ok(())
}

fn a_place_that_is_done_withdraws_nothing(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
    if let Some(reason) = world.engine().done(&id, true).refusal() {
        return Err(format!("the done was refused: {reason}"));
    }
    ensure_eq!(withdrawals(&world), Vec::<String>::new(), "the withdrawals");
    ensure_eq!(world.place.log.count("remove"), 1, "the removals");
    Ok(())
}

/// The round status gives draft waiting on.
fn round_of_status(world: &World, id: &PlaceId) -> Result<Option<flume_core::RoundStatus>, String> {
    let status = world.status(id)?;
    let draft = status
        .stages
        .into_iter()
        .find(|stage| stage.name == "draft")
        .ok_or("status gives no draft")?;
    Ok(draft.round)
}

fn status_of_a_waiting_round(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
    world.commit("paper/cache", &["draft.md"]);
    world.host.advance(60);
    let at = world.host.now();
    world.settle(&id);
    ensure_eq!(
        round_of_status(&world, &id)?,
        Some(flume_core::RoundStatus {
            origin: world.origin(&id),
            waiting: vec!["a@1".into()],
            since: at,
            ended: None,
            unread: None,
        }),
        "the round status gives draft"
    );
    let status = world.status(&id)?;
    ensure!(
        status.line.full.contains("waits on the person's round"),
        "the place's line: {}",
        status.line.full
    );
    ensure_eq!(status.claims_origin, status.store_id, "the place's origin");
    Ok(())
}

/// The id that draft's first agent was given, and its prompt.
fn draft_given(world: &World, id: &PlaceId) -> Result<(Option<String>, String), String> {
    let (command, _) = world
        .terminal
        .opened(&draft_of(1))
        .ok_or("no agent opened")?;
    let given = command.env.get(CLAIMS_VARIABLE).cloned();
    let prompt = world.prompt(id, &draft_of(1)).ok_or("draft's prompt")?;
    Ok((given, prompt))
}

fn a_store_that_takes_a_correlation_id(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting(&world, false)?;
    let own = world.status(&id)?.store_id.ok_or("no store_id")?;
    let (given, prompt) = draft_given(&world, &id)?;
    ensure_eq!(given, Some(own.clone()), "the agent's variable");
    ensure!(
        prompt.contains(&format!(
            "`{CLAIMS_VARIABLE}` of your environment names each claim that you propose: give none the origin {}",
            FakeClaimStore::origin_of(&own)
        )),
        "draft's prompt does not say to give no origin: {prompt}"
    );
    let waiting = FakeClaimStore::waiting(&["a@1"]);
    world.claim_store.answer(&own, waiting.clone());
    delivered_draft(&world, &id, waiting)?;
    ensure_eq!(
        world.stage_state(&id, "draft"),
        Some(StageState::Hibernating),
        "draft while its round goes on"
    );
    accepted_now(&world, &id);
    ensure_eq!(
        world.stage_state(&id, "draft"),
        Some(StageState::Delivered),
        "draft once accepted"
    );
    Ok(())
}

fn an_older_store_is_given_no_id(_: &()) -> Outcome {
    let world = World::new();
    world.claim_store.take_no_correlation();
    let id = drafting(&world, false)?;
    let origin = FakeClaimStore::origin_of(&world.origin(&id));
    let (given, prompt) = draft_given(&world, &id)?;
    ensure_eq!(given, None, "the agent's variable");
    ensure!(
        prompt.contains(&format!("under the origin {origin}")) && !prompt.contains(CLAIMS_VARIABLE),
        "draft's prompt: {prompt}"
    );
    world
        .claim_store
        .answer(&origin, FakeClaimStore::waiting(&["a@1"]));
    delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    world.host.advance(60);
    let at = world.host.now();
    let accept = FakeClaimStore::accepted("ada", 12, at, &["a@1"]);
    world.claim_store.answer(&origin, accept);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "draft"),
        Some(StageState::Delivered),
        "draft once accepted"
    );
    Ok(())
}

fn a_store_that_cannot_be_asked_starts_no_proposal(_: &()) -> Outcome {
    let world = World::new();
    world.bind_claims();
    declaring(&world, vec![paper(false)]);
    let id = World::id("paper", "cache");
    let why = "the store cannot be opened";
    world.claim_store.cannot_read(Some(why));
    launched(&world.engine.launch(&cache_of("paper", None)))?;
    world.settle(&id);
    ensure!(
        world.terminal.opened(&draft_of(1)).is_none(),
        "an agent opened with no words of what names its claims"
    );
    ensure_eq!(
        world.stage_state(&id, "draft"),
        Some(StageState::Refused),
        "draft"
    );
    let status = world.status(&id)?;
    let draft = status.stages.iter().find(|stage| stage.name == "draft");
    let words = draft.and_then(|draft| draft.refused_setting.clone());
    let words = words.ok_or("status says not why draft is refused")?;
    ensure!(words.contains(why), "why draft is refused: {words}");
    Ok(())
}

fn the_origin_kept(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting_in(&world, paper(false), Some(ELABORATION))?;
    world.restart();
    ensure_eq!(
        world.status(&id)?.claims_origin,
        Some(ELABORATION.to_string()),
        "the origin status gives"
    );
    let prompt = world.prompt(&id, &draft_of(1)).ok_or("draft's prompt")?;
    ensure!(
        prompt.contains(ELABORATION),
        "draft's prompt names not the origin kept: {prompt}"
    );
    world.claim_store.log.clear();
    world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
    world.commit("paper/cache", &["draft.md"]);
    world.host.advance(60);
    world.settle(&id);
    world.host.advance(60);
    world.settle(&id);
    // The first settle reads the rounds of the talk that goes on, what draft
    // proposed, and then the round that it waits on; the second reads the
    // round again.
    ensure_eq!(
        world.claim_store.log.of("round"),
        vec![format!("round {ELABORATION} local"); 4],
        "the reads of the round"
    );
    Ok(())
}

fn a_place_of_no_elaboration_has_its_own_origin(_: &()) -> Outcome {
    let world = World::new();
    let id = studying(&world)?;
    let origin_of = |world: &World| -> Result<String, String> {
        let status = world.status(&id)?;
        ensure_eq!(status.claims_origin, status.store_id, "the place's origin");
        status.claims_origin.ok_or_else(|| "no origin".to_string())
    };
    let first = origin_of(&world)?;
    dropped_now(&world, &id)?;
    ensure_eq!(world.place.log.count("remove"), 1, "the removals");
    launched(&world.engine().launch(&cache_of("study", None)))?;
    ensure!(
        origin_of(&world)? != first,
        "one origin of two places: {first}"
    );
    Ok(())
}

/// The study place `cache` with conclude begun, its session `s-1` carried by a
/// resume, and conclude hibernated by its kind where `sleeps`.
fn talking(world: &World, sleeps: bool) -> Result<PlaceId, String> {
    talking_in(world, sleeps, None)
}

/// [`talking`], its place of `elaboration` where one is given.
pub fn talking_in(
    world: &World,
    sleeps: bool,
    elaboration: Option<&str>,
) -> Result<PlaceId, String> {
    world.bind_claims();
    let mut kind = study();
    kind.stages[1].hibernates = sleeps;
    declaring(world, vec![kind]);
    world.agent.set_session(&conclude_of(1), "s-1");
    world.agent.carry_to(
        FakeAgent::LOGIN,
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    launched(&world.engine.launch(&cache_of("study", elaboration)))?;
    let id = World::id("study", "cache");
    world.settle(&id);
    world.commit("study/cache", &["gather.md"]);
    world.settle(&id);
    match world.stage_state(&id, "conclude") {
        Some(StageState::Begun) => Ok(id),
        other => Err(format!("conclude did not begin: {other:?}")),
    }
}

/// The round on the origin of the talk ends as `end` makes it of the time a
/// minute on, and the place settles.
pub fn round_ends(world: &World, id: &PlaceId, end: impl Fn(Seconds) -> RoundRead) {
    world.host.advance(60);
    world.answers(id, end(world.host.now()));
    world.settle(id);
}

/// ada's send back of a@1 in entry 14 with her two notes.
fn noted(at: Seconds) -> RoundRead {
    FakeClaimStore::sent_back("ada", 14, at, &["a@1"], two_notes())
}

/// The key of the message of the round that the act in `entry` ended.
fn round_key(world: &World, id: &PlaceId, entry: u64) -> Result<String, String> {
    Ok(format!("message/{}/round-{entry}", world.address(id)?))
}

/// The keys of the messages recorded at the address of the place's agent.
fn messages_at(world: &World, id: &PlaceId) -> Result<Vec<String>, String> {
    let at = format!("message/{}/", world.address(id)?);
    let owing = world.owing();
    let keys = owing.deliveries.keys();
    Ok(keys.filter(|key| key.starts_with(&at)).cloned().collect())
}

fn an_open_talk_is_told_of_a_send_back(_: &()) -> Outcome {
    let world = World::new();
    let id = talking(&world, false)?;
    world
        .terminal
        .set_state(&conclude_of(1), AgentState::Working);
    round_ends(&world, &id, |_| FakeClaimStore::waiting(&["a@1"]));
    ensure_eq!(
        messages_at(&world, &id)?,
        Vec::<String>::new(),
        "the messages while a@1 waits"
    );
    round_ends(&world, &id, noted);
    let key = round_key(&world, &id, 14)?;
    ensure_eq!(
        messages_at(&world, &id)?,
        vec![key.clone()],
        "the messages once a@1 was sent back"
    );
    let told = world.carried(&key, &world.address(&id)?)?;
    for words in [
        "by ada in entry 14",
        "a@1, paragraph 2, quoted:\n  > say why it is read once",
        "a@1, paragraph 3, on the words \"a drive\"",
        "say what a drive is",
        "This talk goes on.",
    ] {
        ensure!(
            told.contains(words),
            "the message gives not {words:?}: {told}"
        );
    }
    world.host.advance(60);
    world.settle(&id);
    world.confirm_every(&world.address(&id)?);
    world.restarts_as_it_stood(&id)?;
    world.host.advance(60);
    world.settle(&id);
    ensure_eq!(
        messages_at(&world, &id)?,
        vec![key],
        "the messages after two more settles and a restart"
    );
    let conclude = stage_of(&world, &id, "conclude")?;
    ensure_eq!(
        (
            conclude.state,
            conclude.starts,
            conclude.start.map(|start| start.identity)
        ),
        (StageState::Begun, 1, Some(conclude_of(1))),
        "conclude's state, its starts and its start"
    );
    Ok(())
}

/// [`talking`], and conclude hibernated at its caller's word.
fn asleep(world: &World) -> Result<PlaceId, String> {
    let id = talking(world, true)?;
    round_ends(world, &id, |_| FakeClaimStore::waiting(&["a@1"]));
    taken(&world.engine().hibernate(&id, false))?;
    match world.stage_state(&id, "conclude") {
        Some(StageState::Hibernating) => Ok(id),
        other => Err(format!("conclude does not hibernate: {other:?}")),
    }
}

fn a_send_back_wakes_a_talk_that_is_asleep(_: &()) -> Outcome {
    let world = World::new();
    let id = asleep(&world)?;
    ensure!(
        watched(&world)?.contains(&id),
        "the watch settles not the place whose talk is asleep"
    );
    world.terminal.works_once_sent();
    round_ends(&world, &id, noted);
    let resumed = Identity {
        resume: 1,
        ..conclude_of(1)
    };
    let prompt = world.prompt(&id, &resumed).ok_or("the resume's prompt")?;
    ensure!(
        prompt.contains("a@1, paragraph 2, quoted:\n  > say why it is read once"),
        "the resume's prompt gives not the note: {prompt}"
    );
    let conclude = stage_of(&world, &id, "conclude")?;
    let start = conclude.start.ok_or("conclude holds no start")?;
    ensure_eq!(
        (start.identity, conclude.starts),
        (resumed.clone(), 1),
        "conclude's start and its starts"
    );
    let woken = start.resumes.last().ok_or("conclude holds no resume")?.at;
    sleeps_again_and_is_finished(&world, &id, &resumed, woken)
}

/// The talk that the message woke at `woken` as `resumed` proposes a@2, goes
/// quiet, hibernates again at its caller's word and is then finished: it waits
/// on a round of its own.
fn sleeps_again_and_is_finished(
    world: &World,
    id: &PlaceId,
    resumed: &Identity,
    woken: Seconds,
) -> Outcome {
    world.confirm_every(&world.address(id)?);
    world.terminal.set_state(resumed, AgentState::Waiting);
    round_ends(world, id, |_| FakeClaimStore::waiting(&["a@2"]));
    taken(&world.engine().hibernate(id, false))?;
    let asleep = stage_of(world, id, "conclude")?;
    ensure_eq!(
        (asleep.state, asleep.round),
        (StageState::Hibernating, None),
        "conclude asleep again, and its round"
    );
    let at = finished(world, id)?;
    let conclude = stage_of(world, id, "conclude")?;
    let start = conclude.start.ok_or("conclude holds no start")?;
    ensure_eq!(
        (
            conclude.state,
            start.hibernated.map(|held| (held.since, held.why)),
            conclude.round.map(|round| (round.began, round.since)),
            (start.first_quiet, start.past_limit),
            round_waits(world),
        ),
        (
            StageState::Hibernating,
            Some((at, HibernatedBy::Round)),
            Some((woken, at)),
            (None, false),
            (1, 1),
        ),
        "conclude finished, its hibernation, its round, its last turn, and the waits on a round begun and open"
    );
    world.restarts_as_it_stood(id)
}

fn a_fresh_start_of_a_talk_that_took_a_round(_: &()) -> Outcome {
    let world = World::new();
    let id = talking(&world, false)?;
    round_ends(&world, &id, |_| FakeClaimStore::waiting(&["a@1"]));
    finished(&world, &id)?;
    world.terminal.works_once_sent();
    round_ends(&world, &id, noted);
    let resumed = Identity {
        resume: 1,
        ..conclude_of(1)
    };
    let conclude = stage_of(&world, &id, "conclude")?;
    ensure_eq!(
        (
            conclude.start.map(|start| start.identity),
            conclude.round.and_then(|round| round.taken),
        ),
        (Some(resumed.clone()), Some(14)),
        "conclude's start and the round it took"
    );
    world.host.advance(60);
    world.settle(&id);
    world.terminal.kill(&resumed);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "conclude"),
        Some(StageState::Lost),
        "conclude once its agent was killed"
    );
    let retry = flume_core::Retry::Stage("conclude".into());
    taken(&world.engine().retry(&id, retry, None, false))?;
    world.host.advance(60);
    world.settle(&id);
    let conclude = stage_of(&world, &id, "conclude")?;
    ensure_eq!(
        (conclude.starts, conclude.round, messages_at(&world, &id)?),
        (2, None, vec![]),
        "conclude's starts, its round and its messages after the retry"
    );
    round_ends(&world, &id, |at| {
        FakeClaimStore::sent_back("ada", 17, at, &["a@2"], vec![])
    });
    ensure_eq!(
        messages_at(&world, &id)?,
        vec![round_key(&world, &id, 17)?],
        "the messages once a@2 was sent back"
    );
    Ok(())
}

fn rounds_one_after_another(_: &()) -> Outcome {
    let world = World::new();
    let id = talking(&world, false)?;
    round_ends(&world, &id, |_| FakeClaimStore::waiting(&["a@1"]));
    world
        .claim_store
        .answer_on("a@1", noted(world.host.now() + 60));
    world.claim_store.propose_in("a@2", 15);
    round_ends(&world, &id, |_| FakeClaimStore::waiting(&["a@2"]));
    let first = round_key(&world, &id, 14)?;
    ensure_eq!(
        messages_at(&world, &id)?,
        vec![first.clone()],
        "the messages once a@2 waits"
    );
    round_ends(&world, &id, |at| {
        FakeClaimStore::sent_back("ada", 17, at, &["a@2"], vec![])
    });
    let second = round_key(&world, &id, 17)?;
    ensure_eq!(
        messages_at(&world, &id)?,
        vec![first, second.clone()],
        "the messages once a@2 was sent back"
    );
    let told = world.carried(&second, &world.address(&id)?)?;
    ensure!(
        told.contains("in entry 17: a@2") && !told.contains("a@1"),
        "the second message: {told}"
    );
    Ok(())
}

/// ada's accept of a@1 in entry 14.
pub fn accepted(at: Seconds) -> RoundRead {
    FakeClaimStore::accepted("ada", 14, at, &["a@1"])
}

/// ada's drop of a@1 in entry 14.
fn dropped(at: Seconds) -> RoundRead {
    FakeClaimStore::dropped("ada", 14, at, &["a@1"])
}

/// The words of the message `key`, as its reader gets them.
pub fn words_of(world: &World, key: &str) -> Result<String, String> {
    let owing = world.owing();
    let delivery = owing.deliveries.get(key).ok_or("no such message")?;
    Ok(delivery.message.clone())
}

/// The answers that status gives as not told, each its act and its versions.
pub fn untold(world: &World, id: &PlaceId) -> Result<Vec<(String, Vec<String>)>, String> {
    let of = world.status(id)?.elaboration.ok_or("no elaboration")?;
    let told = of.untold.into_iter();
    Ok(told.map(|act| (act.act, act.versions)).collect())
}

fn the_next_words_tell_of_an_answer(_: &()) -> Outcome {
    type Ends = fn(Seconds) -> RoundRead;
    let ends: [(&str, Ends); 2] = [("accepted", accepted), ("dropped", dropped)];
    for (act, end) in ends {
        let world = World::new();
        let id = asleep(&world)?;
        round_ends(&world, &id, end);
        ensure_eq!(
            (
                messages_at(&world, &id)?,
                world.stage_state(&id, "conclude"),
                world.held(&id).map(|held| held.phase),
            ),
            (vec![], Some(StageState::Hibernating), Some(Phase::Live)),
            format!("the messages, conclude and its place once a@1 was {act}")
        );
        world.restarts_as_it_stood(&id)?;
        world.settle(&id);
        let first = world.message(&id, "ops", "go on")?;
        let second = world.message(&id, "ops", "and on")?;
        let begins = format!("- {act} by ada in entry 14: a@1");
        let (first, second) = (words_of(&world, &first)?, words_of(&world, &second)?);
        super::kept_words::in_order(&first, &["Since you last heard", &begins, "go on"])?;
        ensure!(!second.contains("a@1"), "the second message: {second}");
    }
    Ok(())
}

fn an_answer_tells_of_an_accept(_: &()) -> Outcome {
    let world = World::new();
    let id = talking_in(&world, false, Some(ELABORATION))?;
    let who = conclude_of(1);
    super::open_sessions::stops_short(&world, &id, 1, &who, "which cache?", StopKind::NeedsAnswer)?;
    world.terminal.set_state(&who, AgentState::Waiting);
    round_ends(&world, &id, accepted);
    ensure_eq!(
        untold(&world, &id)?,
        vec![("accepted".to_string(), vec!["a@1".to_string()])],
        "the answers not told while the question stands"
    );
    taken(&world.engine().message(&id, "the first"))?;
    let sent = world.terminal.sent_to(&who);
    let handed = sent.last().ok_or("nothing was handed to conclude")?;
    super::kept_words::in_order(
        handed,
        &[
            "accepted by ada in entry 14: a@1",
            "which cache?",
            "the first",
        ],
    )?;
    ensure_eq!(
        untold(&world, &id)?,
        vec![],
        "the answers not told after it"
    );
    let next = world.message(&id, "ops", "go on")?;
    let next = words_of(&world, &next)?;
    ensure!(!next.contains("a@1"), "the message after it: {next}");
    Ok(())
}

/// The paper place `cache` of an elaboration, its sessions carried, whose
/// draft waits on the round of a@1.
fn drafted_for_an_elaboration(world: &World) -> Result<PlaceId, String> {
    carrying(world);
    let id = drafting_in(world, paper(false), Some(ELABORATION))?;
    delivered_draft(world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    Ok(id)
}

/// draft stands idle, asleep with its session kept and no end, and review
/// waits.
fn stands_idle(world: &World, id: &PlaceId, resumes: usize) -> Outcome {
    let draft = stage_of(world, id, "draft")?;
    let start = draft.start.ok_or("draft holds no start")?;
    ensure_eq!(
        (
            draft.state,
            draft.end.is_none(),
            start.resumes.len(),
            world.stage_state(id, "review"),
            world.held(id).map(|held| held.phase),
        ),
        (
            StageState::Hibernating,
            true,
            resumes,
            Some(StageState::NotReached),
            Some(Phase::Live),
        ),
        "draft's state, whether it has no end, its resumes, review and the place"
    );
    let stands = world.status(id)?.elaboration.map(|of| of.stands);
    ensure_eq!(
        stands,
        Some(flume_core::ElaborationStands::Idle),
        "how the elaboration stands"
    );
    Ok(())
}

fn an_answer_leaves_an_elaboration_open(_: &()) -> Outcome {
    for end in [accepted, dropped] {
        let world = World::new();
        let id = drafted_for_an_elaboration(&world)?;
        round_ends(&world, &id, end);
        stands_idle(&world, &id, 0)?;
        world.restarts_as_it_stood(&id)?;
        world.host.advance(60);
        world.settle(&id);
        stands_idle(&world, &id, 0)?;

        world.terminal.comes_up(AgentState::Working);
        world.message(&id, "ops", "say more of the cache")?;
        let resumed = draft_resumed(1, 1);
        let prompt = world.prompt(&id, &resumed).ok_or("the resume's prompt")?;
        super::kept_words::in_order(
            &prompt,
            &["by ada in entry 14: a@1", "say more of the cache"],
        )?;

        world.confirm_every(&world.address(&id)?);
        world.terminal.set_state(&resumed, AgentState::Waiting);
        round_ends(&world, &id, |_| FakeClaimStore::waiting(&["b@1"]));
        let waits = stage_of(&world, &id, "draft")?.round.ok_or("no round")?;
        ensure_eq!(
            (waits.waiting, waits.ended),
            (vec!["b@1".to_string()], None),
            "the round that draft waits on"
        );
        round_ends(&world, &id, |at| {
            FakeClaimStore::sent_back("ada", 17, at, &["b@1"], two_notes())
        });
        let prompt = world
            .prompt(&id, &draft_resumed(1, 2))
            .ok_or("the second resume's prompt")?;
        ensure!(
            prompt.contains("say why it is read once") && !prompt.contains("in entry 14"),
            "the second resume's prompt: {prompt}"
        );
    }
    Ok(())
}

fn a_stage_that_answered_a_message_is_idle(_: &()) -> Outcome {
    let world = World::new();
    let id = drafted_for_an_elaboration(&world)?;
    round_ends(&world, &id, accepted);
    world.terminal.comes_up(AgentState::Working);
    world.message(&id, "ops", "is that all?")?;
    let resumed = draft_resumed(1, 1);
    world.confirm_every(&world.address(&id)?);
    world.terminal.set_state(&resumed, AgentState::Waiting);
    for wait in [60, 24 * 60 * 60, 60] {
        world.host.advance(wait);
        world.settle(&id);
        stands_idle(&world, &id, 1)?;
    }
    ensure_eq!(
        world.held(&id).map(|held| held.ends.len()),
        Some(0),
        "the ends that a notice tells of"
    );
    world.restarts_as_it_stood(&id)?;
    Ok(())
}

fn a_quiet_talk_that_delivers_claims(_: &()) -> Outcome {
    let world = World::new();
    carrying(&world);
    world.bind_claims();
    let mut research = super::world::research_that_hibernates();
    research.stages[0].deliverables = vec![Deliverable::Claims];
    declaring(&world, vec![research]);
    world.terminal.works_once_sent();
    launched(
        &world
            .engine
            .launch(&cache_of("research", Some(ELABORATION))),
    )?;
    let id = World::id("research", "cache");
    world.settle(&id);
    world.answers(&id, FakeClaimStore::waiting(&[]));
    let who = World::identity("research", "cache", "talk", 1);
    world.agent.set_session(&who, "s-1");
    world.terminal.set_state(&who, AgentState::Waiting);
    world.host.advance(60);
    world.settle(&id);
    let quiet = world.host.now();

    let idle = |state: StageState, since: Option<Seconds>| -> Outcome {
        let talk = stage_of(&world, &id, "talk")?;
        let of = world.status(&id)?.elaboration.ok_or("no elaboration")?;
        ensure_eq!(
            (talk.state, talk.end.is_none(), of.stands),
            (state, true, flume_core::ElaborationStands::Idle),
            "talk's state, whether it has no end, and how the elaboration stands"
        );
        if since.is_some() {
            ensure_eq!(of.since, since, "since when it is idle");
        }
        let line = world.status(&id)?.line.full;
        ensure!(line.contains("open and idle since"), "the line: {line}");
        ensure_eq!(
            world.held(&id).map(|held| held.ends.len()),
            Some(0),
            "the ends that a notice tells of"
        );
        Ok(())
    };
    world.host.advance(31 * 60);
    world.settle(&id);
    idle(StageState::Begun, Some(quiet))?;
    let check = world.engine().stop_check(&who.to_string());
    ensure!(
        matches!(check, Answer::StopCheck { words: None }),
        "the stop check: {check:?}"
    );

    world.host.advance(24 * 60 * 60);
    world.settle(&id);
    world.settle(&id);
    idle(StageState::Hibernating, None)?;
    world.restarts_as_it_stood(&id)?;
    world.message(&id, "ops", "is that all?")?;
    let start = stage_of(&world, &id, "talk")?.start.ok_or("no start")?;
    ensure_eq!(
        (start.identity.resume, start.start_record.session.as_deref()),
        (1, Some("s-1")),
        "talk's resume once a message came, and its session"
    );
    Ok(())
}

fn a_talk_sleeps_whatever_its_kind_says(_: &()) -> Outcome {
    for claims in [true, false] {
        let world = World::new();
        let (id, stage, who) = match claims {
            true => {
                carrying(&world);
                let id = drafting_in(&world, paper(false), Some(ELABORATION))?;
                (id, "draft", draft_of(1))
            }
            false => (
                talking_in(&world, false, Some(ELABORATION))?,
                "conclude",
                conclude_of(1),
            ),
        };
        world.answers(&id, FakeClaimStore::waiting(&[]));
        world.terminal.set_state(&who, AgentState::Waiting);
        // The hour that flume gives where no layer gives another.
        for (wait, state) in [
            (60, StageState::Begun),
            (31 * 60, StageState::Begun),
            (60 * 60, StageState::Hibernating),
        ] {
            world.host.advance(wait);
            world.settle(&id);
            world.settle(&id);
            let of = world.status(&id)?.elaboration.ok_or("no elaboration")?;
            let talk = stage_of(&world, &id, stage)?;
            let runs = talk.start.is_some_and(|start| !start.exited());
            ensure_eq!(
                (talk.state, of.stands, runs),
                (
                    state,
                    flume_core::ElaborationStands::Idle,
                    state == StageState::Begun,
                ),
                format!("{stage} after {wait} seconds more, and whether its agent runs")
            );
        }
        let short = world.held(&id).ok_or("no held state")?.ends;
        let short = short.iter().filter(
            |end| matches!(&end.of, EndOf::Stage { state, .. } if *state == StageState::EndedShort),
        );
        ensure_eq!(short.count(), 0, "the ends that say that it ended short");
        world.restarts_as_it_stood(&id)?;
        world.terminal.comes_up(AgentState::Working);
        world.message(&id, "ops", "is that all?")?;
        let start = stage_of(&world, &id, stage)?.start.ok_or("no start")?;
        ensure_eq!(
            (start.identity.resume, start.start_record.session.as_deref()),
            (1, Some("s-1")),
            format!("{stage}'s resume once a message came, and its session")
        );
    }
    Ok(())
}

fn a_cut_off_agent_of_an_elaboration_stands_idle(_: &()) -> Outcome {
    let world = World::new();
    carrying(&world);
    let id = drafting_in(&world, paper(false), Some(ELABORATION))?;
    world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
    world.agent.set_turn(&draft_of(1), TurnRead::UnderWay);
    world.terminal.kill(&draft_of(1));
    world.settle(&id);
    world.terminal.works_once_sent();
    accepted_now(&world, &id);
    let resumed = draft_resumed(1, 1);
    let prompt = world.prompt(&id, &resumed).ok_or("the resume's prompt")?;
    ensure!(prompt.contains("You were cut off"), "the prompt: {prompt}");
    world.terminal.set_state(&resumed, AgentState::Waiting);
    world.host.advance(60);
    world.settle(&id);
    stands_idle(&world, &id, 1)?;
    ensure_eq!(untold(&world, &id)?, vec![], "the answers not told");
    Ok(())
}

/// The paper place `cache` of an elaboration whose draft waited on a@1 and
/// works again, woken by a message that it confirmed.
fn drafting_again(world: &World) -> Result<PlaceId, String> {
    let id = drafted_for_an_elaboration(world)?;
    world.terminal.works_once_sent();
    world.message(&id, "ops", "say more of the cache")?;
    world.confirm_every(&world.address(&id)?);
    world.host.advance(60);
    world.settle(&id);
    ensure_eq!(
        stage_of(world, &id, "draft")?.start.map(|of| of.identity),
        Some(draft_resumed(1, 1)),
        "draft's start once a message woke it"
    );
    Ok(id)
}

/// The round on a@1 ended by `end`, and b@1, proposed in entry 15, waits
/// before a settle read that.
fn hidden_by_a_newer_version(world: &World, id: &PlaceId, end: impl Fn(Seconds) -> RoundRead) {
    world.claim_store.propose_in("b@1", 15);
    round_ends(world, id, |at| {
        world.claim_store.answer_on("a@1", end(at));
        FakeClaimStore::waiting(&["b@1"])
    });
}

/// One message of ada's round in entry 14 stands, with both of her notes.
fn told_of_both_notes(world: &World, id: &PlaceId) -> Outcome {
    let key = round_key(world, id, 14)?;
    let rounds: Vec<String> = messages_at(world, id)?
        .into_iter()
        .filter(|key| key.contains("/round-"))
        .collect();
    ensure_eq!(rounds, vec![key.clone()], "the messages of rounds");
    super::kept_words::in_order(
        &words_of(world, &key)?,
        &["say why it is read once", "say what a drive is"],
    )
}

fn a_send_back_behind_a_newer_version(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting_again(&world)?;
    hidden_by_a_newer_version(&world, &id, noted);
    told_of_both_notes(&world, &id)?;
    world.restarts_as_it_stood(&id)?;
    world.settle(&id);
    told_of_both_notes(&world, &id)?;

    world.confirm_every(&world.address(&id)?);
    world
        .terminal
        .set_state(&draft_resumed(1, 1), AgentState::Waiting);
    world.host.advance(60);
    world.settle(&id);
    world.settle(&id);
    let draft = stage_of(&world, &id, "draft")?;
    ensure_eq!(
        (
            draft.state,
            draft.round.map(|round| round.waiting),
            draft.start.map(|start| start.resumes.len()),
        ),
        (
            StageState::Hibernating,
            Some(vec!["b@1".to_string()]),
            Some(1),
        ),
        "draft's state, what it waits on and its resumes"
    );
    told_of_both_notes(&world, &id)
}

fn an_answer_behind_a_newer_version(_: &()) -> Outcome {
    type Ends = fn(Seconds) -> RoundRead;
    let ends: [(&str, Ends); 2] = [("accepted", accepted), ("dropped", dropped)];
    for (act, end) in ends {
        let world = World::new();
        let id = drafting_again(&world)?;
        hidden_by_a_newer_version(&world, &id, end);
        ensure_eq!(
            untold(&world, &id)?,
            vec![(act.to_string(), vec!["a@1".to_string()])],
            "the answers not told"
        );
        let key = world.message(&id, "ops", "go on")?;
        let begins = format!("- {act} by ada in entry 14: a@1");
        super::kept_words::in_order(&words_of(&world, &key)?, &[&begins, "go on"])?;
        world.host.advance(60);
        world.settle(&id);
        ensure_eq!(untold(&world, &id)?, vec![], "the answers told twice");
    }
    Ok(())
}

fn a_send_back_while_a_stage_of_claims_asks(_: &()) -> Outcome {
    for hidden in [true, false] {
        let world = World::new();
        let id = drafting_again(&world)?;
        let who = draft_resumed(1, 1);
        let question = "Which store holds the log?";
        super::open_sessions::stops_short(&world, &id, 0, &who, question, StopKind::NeedsAnswer)?;
        world.terminal.set_state(&who, AgentState::Waiting);
        world.settle(&id);
        match hidden {
            true => hidden_by_a_newer_version(&world, &id, noted),
            false => round_ends(&world, &id, noted),
        }
        world.settle(&id);
        told_of_both_notes(&world, &id)?;
        let draft = stage_of(&world, &id, "draft")?;
        ensure_eq!(
            (
                draft.state,
                draft.start.map(|start| start.exited()),
                draft.end.and_then(|end| end.words),
            ),
            (
                StageState::EndedShort,
                Some(false),
                Some(question.to_string()),
            ),
            "draft's state, whether its agent ended, and its question"
        );
    }
    Ok(())
}

/// The paper place `cache` of an elaboration whose draft waited on a@1, which
/// ada sent back with two notes, and whose session works on them.
fn sent_back_in_an_elaboration(world: &World) -> Result<PlaceId, String> {
    let id = drafted_for_an_elaboration(world)?;
    world.terminal.works_once_sent();
    round_ends(world, &id, noted);
    ensure_eq!(
        stage_of(world, &id, "draft")?.start.map(|of| of.identity),
        Some(draft_resumed(1, 1)),
        "draft's start once a@1 was sent back"
    );
    Ok(id)
}

/// draft's agent of `resume` ends its turn, and the place settles.
fn ends_its_turn(world: &World, id: &PlaceId, resume: u32) {
    let who = draft_resumed(1, resume);
    world.terminal.set_state(&who, AgentState::Waiting);
    world.host.advance(60);
    world.settle(id);
    world.settle(id);
}

/// How flume's words begin where an agent gave the notes no answer.
const NO_ANSWER: &str = "The agent stopped without an answer to your notes.";

/// draft ended short in flume's words that its agent gave no answer, with one
/// notice, and its place goes on.
fn stopped_without_an_answer(world: &World, id: &PlaceId) -> Outcome {
    let draft = stage_of(world, id, "draft")?;
    let words = draft.end.and_then(|end| end.words).unwrap_or_default();
    ensure!(words.starts_with(NO_ANSWER), "draft's end: {words}");
    let held = world.held(id).ok_or("no held state")?;
    ensure_eq!(
        (draft.state, held.phase, held.ends.len()),
        (StageState::EndedShort, Phase::Live, 1),
        "draft's state, its place and the ends that a notice tells of"
    );
    Ok(())
}

/// The versions whose notes the agent of the place `id` did not answer, as
/// status names them.
fn unanswered(world: &World, id: &PlaceId) -> Result<Vec<String>, String> {
    let of = world.status(id)?.elaboration.ok_or("no elaboration")?;
    Ok(of.unanswered)
}

fn a_send_back_that_got_no_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = sent_back_twice_noted(&world)?;
    world.restarts_as_it_stood(&id)?;
    world.message(&id, "ops", "is it raining?")?;
    world.confirm_every(&world.address(&id)?);
    ends_its_turn(&world, &id, 1);
    stopped_without_an_answer(&world, &id)?;
    world.restarts_as_it_stood(&id)?;
    world.settle(&id);

    taken(
        &world
            .engine()
            .retry(&id, flume_core::Retry::Current, None, false),
    )?;
    let again = draft_resumed(1, 2);
    let start = stage_of(&world, &id, "draft")?
        .start
        .ok_or("draft holds no start")?;
    ensure_eq!(
        (&start.identity, start.start_record.session.as_deref()),
        (&again, Some("s-1")),
        "draft's start once it was retried, and its session"
    );
    let prompt = world.prompt(&id, &again).ok_or("the retry's prompt")?;
    super::kept_words::in_order(&prompt, &["say why it is read once", "say what a drive is"])
}

fn what_answers_a_send_back(_: &()) -> Outcome {
    let quiet_with_no_end = |world: &World, id: &PlaceId, by: &str| -> Outcome {
        let draft = stage_of(world, id, "draft")?;
        ensure_eq!(
            (draft.state, draft.end.and_then(|end| end.words)),
            (StageState::Hibernating, None),
            format!("draft's state and end after {by}")
        );
        ensure_eq!(
            unanswered(world, id)?,
            Vec::<String>::new(),
            format!("after {by}")
        );
        Ok(())
    };

    let world = World::new();
    let id = sent_back_in_an_elaboration(&world)?;
    // The round of a@1 can still be read once b@1 waits.
    world.claim_store.answer_on("a@1", noted(world.host.now()));
    world.claim_store.propose_in("b@1", 16);
    world.answers(&id, FakeClaimStore::waiting(&["b@1"]));
    ends_its_turn(&world, &id, 1);
    quiet_with_no_end(&world, &id, "a new version")?;

    let world = World::new();
    let id = sent_back_in_an_elaboration(&world)?;
    let now = world.host.now();
    let round = FakeClaimStore::withdrawn(16, now, &["a@1"], "it says nothing new");
    world.claim_store.answer_on("a@1", round);
    ends_its_turn(&world, &id, 1);
    quiet_with_no_end(&world, &id, "its own withdrawal")?;

    let world = World::new();
    let id = sent_back_in_an_elaboration(&world)?;
    let who = draft_resumed(1, 1);
    let question = "Which drive do the notes mean?";
    super::open_sessions::stops_short(&world, &id, 0, &who, question, StopKind::NeedsAnswer)?;
    world.terminal.set_state(&who, AgentState::Waiting);
    world.host.advance(60);
    world.settle(&id);
    let asked = stage_of(&world, &id, "draft")?.end.and_then(|of| of.words);
    ensure_eq!(asked, Some(question.to_string()), "draft's question");
    taken(&world.engine().message(&id, "the first"))?;
    ends_its_turn(&world, &id, 1);
    quiet_with_no_end(&world, &id, "a question that was answered")
}

fn a_talk_of_claims_that_did_not_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = sent_back_in_an_elaboration(&world)?;
    ends_its_turn(&world, &id, 1);
    for wait in [0, 24 * 60 * 60] {
        world.host.advance(wait);
        world.settle(&id);
        stands_idle(&world, &id, 1)?;
        ensure_eq!(
            (
                unanswered(&world, &id)?,
                world.held(&id).map(|held| held.ends.len())
            ),
            (vec!["a@1".to_string()], Some(0)),
            "the versions that draft did not answer, and the ends that a notice tells of"
        );
    }
    world.restarts_as_it_stood(&id)?;

    taken(
        &world
            .engine()
            .retry(&id, flume_core::Retry::Current, None, false),
    )?;
    world.settle(&id);
    let start = stage_of(&world, &id, "draft")?.start.ok_or("no start")?;
    ensure_eq!(
        (&start.identity, start.start_record.session.as_deref()),
        (&draft_resumed(1, 2), Some("s-1")),
        "draft's start once it was retried, and its session"
    );
    let keys = messages_at(&world, &id)?;
    let last = keys.last().ok_or("no message of the notes")?;
    super::kept_words::in_order(
        &words_of(&world, last)?,
        &["say why it is read once", "say what a drive is"],
    )?;
    world.confirm_every(&world.address(&id)?);
    world.claim_store.propose_in("b@1", 16);
    world.answers(&id, FakeClaimStore::waiting(&["b@1"]));
    ends_its_turn(&world, &id, 2);
    ensure_eq!(
        unanswered(&world, &id)?,
        Vec::<String>::new(),
        "once b@1 waits"
    );
    Ok(())
}

fn an_older_proposal_is_no_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = drafted_for_an_elaboration(&world)?;
    world.terminal.works_once_sent();
    // b@1 stands in Boom before draft is told of the send back in entry 14.
    world.claim_store.propose_in("b@1", 15);
    world.claim_store.give_sends("local", vec![], 15);
    round_ends(&world, &id, noted);
    // The round of a@1 can still be read once b@1 waits.
    world.claim_store.answer_on("a@1", noted(world.host.now()));
    world.answers(&id, FakeClaimStore::waiting(&["b@1"]));
    world.restarts_as_it_stood(&id)?;
    ends_its_turn(&world, &id, 1);
    ensure_eq!(
        unanswered(&world, &id)?,
        vec!["a@1".to_string()],
        "what draft did not answer, with b@1 proposed before it was told"
    );

    taken(
        &world
            .engine()
            .retry(&id, flume_core::Retry::Current, None, false),
    )?;
    world.settle(&id);
    world.confirm_every(&world.address(&id)?);
    world.claim_store.propose_in("c@1", 16);
    world.answers(&id, FakeClaimStore::waiting(&["b@1", "c@1"]));
    ends_its_turn(&world, &id, 2);
    ensure_eq!(
        unanswered(&world, &id)?,
        Vec::<String>::new(),
        "once c@1 waits"
    );
    Ok(())
}

fn a_talk_that_did_not_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = talking_in(&world, false, Some(ELABORATION))?;
    let who = conclude_of(1);
    let unanswered = || -> Result<Vec<String>, String> {
        let of = world.status(&id)?.elaboration.ok_or("no elaboration")?;
        Ok(of.unanswered)
    };
    world.terminal.set_state(&who, AgentState::Working);
    round_ends(&world, &id, |_| FakeClaimStore::waiting(&["a@1"]));
    round_ends(&world, &id, noted);
    world.confirm_every(&world.address(&id)?);
    world.terminal.set_state(&who, AgentState::Waiting);
    world.host.advance(60);
    world.settle(&id);
    ensure_eq!(
        (unanswered()?, world.stage_state(&id, "conclude")),
        (vec!["a@1".to_string()], Some(StageState::Begun)),
        "the versions whose notes conclude did not answer, and conclude"
    );
    let line = world.status(&id)?.line.full;
    ensure!(
        line.contains("your notes aren't answered"),
        "the line: {line}"
    );

    taken(
        &world
            .engine()
            .retry(&id, flume_core::Retry::Current, None, false),
    )?;
    let keys = messages_at(&world, &id)?;
    ensure_eq!(keys.len(), 2, "the messages once it was retried: {keys:?}");
    for key in &keys {
        super::kept_words::in_order(
            &words_of(&world, key)?,
            &["say why it is read once", "say what a drive is"],
        )?;
    }
    ensure_eq!(
        stage_of(&world, &id, "conclude")?
            .start
            .map(|of| (of.identity.clone(), of.exited())),
        Some((who, false)),
        "conclude's start, and whether its agent ended"
    );
    world.confirm_every(&world.address(&id)?);
    world.claim_store.propose_in("a@2", 16);
    round_ends(&world, &id, |_| FakeClaimStore::waiting(&["a@2"]));
    ensure_eq!(unanswered()?, Vec::<String>::new(), "once a@2 waits");
    Ok(())
}

fn a_message_while_the_store_is_away(_: &()) -> Outcome {
    let world = World::new();
    let id = drafted_for_an_elaboration(&world)?;
    let why = "the store cannot be opened";
    world.claim_store.cannot_read(Some(why));
    world.terminal.comes_up(AgentState::Working);
    world.host.advance(60);
    world.settle(&id);
    world.message(&id, "ops", "say more of the cache")?;
    world.restarts_as_it_stood(&id)?;
    world.settle(&id);
    let draft = stage_of(&world, &id, "draft")?;
    let start = draft.start.ok_or("draft holds no start")?;
    ensure_eq!(
        (
            start.identity,
            start.start_record.session.as_deref(),
            draft.refused_setting,
            draft.state.running(),
        ),
        (draft_resumed(1, 1), Some("s-1"), None, true),
        "draft's start, its session, why it is refused and whether it runs"
    );
    let prompt = world
        .prompt(&id, &draft_resumed(1, 1))
        .ok_or("the resume's prompt")?;
    ensure!(
        prompt.contains("say more of the cache"),
        "the resume's prompt: {prompt}"
    );
    Ok(())
}

fn a_refused_resume_keeps_its_session(_: &()) -> Outcome {
    let world = World::new();
    let id = drafted_for_an_elaboration(&world)?;
    world.terminal.comes_up(AgentState::Working);
    world
        .terminal
        .refuse_kind("agent", "agent is not installed");
    round_ends(&world, &id, noted);
    ensure_eq!(
        world.stage_state(&id, "draft"),
        Some(StageState::Refused),
        "draft while the terminal starts no agent"
    );
    world.restarts_as_it_stood(&id)?;
    world.terminal.start_kind("agent");
    let words = Some("the tool is here again".to_string());
    taken(
        &world
            .engine()
            .retry(&id, flume_core::Retry::Current, words, false),
    )?;
    let resumed = draft_resumed(1, 1);
    let start = stage_of(&world, &id, "draft")?
        .start
        .ok_or("draft holds no start")?;
    ensure_eq!(
        (&start.identity, start.start_record.session.as_deref()),
        (&resumed, Some("s-1")),
        "draft's start once it was retried, and its session"
    );
    let prompt = world.prompt(&id, &resumed).ok_or("the retry's prompt")?;
    super::kept_words::in_order(
        &prompt,
        &[
            "say why it is read once",
            "say what a drive is",
            "the tool is here again",
        ],
    )
}

/// How flume's words begin where the session of a talk does not go on.
const SESSION_GONE: &str = "The session of this talk does not go on";

/// The agent `who` of `stage` is gone in the middle of its turn, and the settle
/// after it reads the stage lost.
fn lost_in_its_turn(world: &World, id: &PlaceId, stage: &str, who: &Identity) -> Outcome {
    world.agent.set_turn(who, TurnRead::UnderWay);
    world.terminal.kill(who);
    world.host.advance(60);
    world.settle(id);
    ensure_eq!(
        world.stage_state(id, stage),
        Some(StageState::Lost),
        format!("{stage} once its agent was gone")
    );
    Ok(())
}

/// Its caller's retry of the place's stage, with `words` where some are given.
fn retried(world: &World, id: &PlaceId, words: Option<&str>) -> Answer {
    let words = words.map(str::to_string);
    let current = flume_core::Retry::Current;
    world.engine().retry(id, current, words, false)
}

/// The start `who` of `stage` is the one that stands, and goes on in the session
/// s-1: its prompt.
fn goes_on(world: &World, id: &PlaceId, stage: &str, who: &Identity) -> Result<String, String> {
    let start = stage_of(world, id, stage)?.start.ok_or("no start")?;
    ensure_eq!(
        (&start.identity, start.start_record.session.as_deref()),
        (who, Some("s-1")),
        format!("{stage}'s start, and its session")
    );
    world
        .prompt(id, who)
        .ok_or("the prompt of its start".to_string())
}

fn a_crashed_talk_of_claims_goes_on(_: &()) -> Outcome {
    for restarts in [false, true] {
        let world = World::new();
        let id = sent_back_in_an_elaboration(&world)?;
        world.settle(&id);
        let who = draft_resumed(1, 1);
        if restarts {
            world.agent.set_turn(&who, TurnRead::UnderWay);
            world.terminal.forget_all();
            world.restart();
        }
        lost_in_its_turn(&world, &id, "draft", &who)?;
        taken(&retried(&world, &id, Some("the power is back")))?;
        let prompt = goes_on(&world, &id, "draft", &draft_of(2))?;
        super::kept_words::in_order(
            &prompt,
            &[
                "say why it is read once",
                "say what a drive is",
                "the power is back",
            ],
        )?;
        ensure!(
            !prompt.contains("Draft cache."),
            "the prompt is a fresh agent's: {prompt}"
        );
        ensure_eq!(
            prompt.matches("say why it is read once").count(),
            1,
            "how often the prompt gives the first note"
        );
    }
    Ok(())
}

fn a_crashed_talk_hears_of_the_round(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting_again(&world)?;
    lost_in_its_turn(&world, &id, "draft", &draft_resumed(1, 1))?;
    round_ends(&world, &id, dropped);
    ensure_eq!(
        (world.stage_state(&id, "draft"), untold(&world, &id)?.len()),
        (Some(StageState::Lost), 1),
        "draft once ada dropped a@1, and the answers not told"
    );
    taken(&retried(&world, &id, Some("take the other way")))?;
    let prompt = goes_on(&world, &id, "draft", &draft_of(2))?;
    super::kept_words::in_order(
        &prompt,
        &["- dropped by ada in entry 14: a@1", "take the other way"],
    )?;
    ensure_eq!(untold(&world, &id)?, vec![], "the answers not told");
    Ok(())
}

fn a_refused_retry_of_a_crashed_talk(_: &()) -> Outcome {
    let world = World::new();
    let id = sent_back_in_an_elaboration(&world)?;
    world.settle(&id);
    lost_in_its_turn(&world, &id, "draft", &draft_resumed(1, 1))?;
    world
        .terminal
        .refuse_kind("agent", "agent is not installed");
    refused(&retried(&world, &id, Some("the power is back")))?;
    ensure_eq!(
        world.stage_state(&id, "draft"),
        Some(StageState::Refused),
        "draft while the terminal starts no agent"
    );
    world.restarts_as_it_stood(&id)?;
    world.terminal.start_kind("agent");
    taken(&retried(&world, &id, None))?;
    let prompt = goes_on(&world, &id, "draft", &draft_of(2))?;
    super::kept_words::in_order(
        &prompt,
        &[
            "say why it is read once",
            "say what a drive is",
            "the power is back",
        ],
    )
}

fn a_refused_retry_tells_nothing(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting_again(&world)?;
    lost_in_its_turn(&world, &id, "draft", &draft_resumed(1, 1))?;
    round_ends(&world, &id, dropped);
    world
        .terminal
        .refuse_kind("agent", "agent is not installed");
    refused(&retried(&world, &id, Some("take the other way")))?;
    world.restarts_as_it_stood(&id)?;
    ensure_eq!(
        untold(&world, &id)?,
        vec![("dropped".to_string(), vec!["a@1".to_string()])],
        "the answers not told while no start was made"
    );
    world.terminal.start_kind("agent");
    taken(&retried(&world, &id, Some("the tool is here again")))?;
    let prompt = goes_on(&world, &id, "draft", &draft_of(2))?;
    let given = [
        "- dropped by ada in entry 14: a@1",
        "take the other way",
        "the tool is here again",
    ];
    super::kept_words::in_order(&prompt, &given)?;
    for words in given {
        ensure_eq!(
            prompt.matches(words).count(),
            1,
            format!("how often the prompt gives {words:?}")
        );
    }
    ensure_eq!(untold(&world, &id)?, vec![], "the answers not told");
    Ok(())
}

/// `stage` ended short in flume's words that its session does not go on, and
/// the start `next` was not made, a restart and two settles later too.
fn stands_with_its_session_gone(
    world: &World,
    id: &PlaceId,
    stage: &str,
    next: &Identity,
) -> Outcome {
    for restarts in [false, true] {
        if restarts {
            world.restarts_as_it_stood(id)?;
            world.host.advance(60);
            world.settle(id);
            world.settle(id);
        }
        let held = stage_of(world, id, stage)?;
        let words = held.end.and_then(|end| end.words).unwrap_or_default();
        ensure!(words.starts_with(SESSION_GONE), "{stage}'s end: {words}");
        ensure!(words.contains("flume retry"), "{stage}'s end: {words}");
        ensure_eq!(
            (held.state, world.terminal.opened(next).is_none()),
            (StageState::EndedShort, true),
            format!("{stage}'s state, and whether no new agent started")
        );
    }
    Ok(())
}

fn a_crashed_talk_whose_session_is_gone(_: &()) -> Outcome {
    for claims in [true, false] {
        let world = World::new();
        let (id, stage, who, next) = match claims {
            true => (
                sent_back_in_an_elaboration(&world)?,
                "draft",
                draft_resumed(1, 1),
                draft_of(2),
            ),
            false => (
                talking_in(&world, true, Some(ELABORATION))?,
                "conclude",
                conclude_of(1),
                conclude_of(2),
            ),
        };
        world.settle(&id);
        lost_in_its_turn(&world, &id, stage, &who)?;
        let gone = "its conversation's transcript cannot be read";
        world
            .agent
            .carry_to(FakeAgent::LOGIN, Carry::No { why: gone.into() });
        let why = refused(&retried(&world, &id, Some("the power is back")))?;
        ensure!(
            why.contains(SESSION_GONE) && why.contains(gone),
            "the retry's answer: {why}"
        );
        stands_with_its_session_gone(&world, &id, stage, &next)?;

        taken(&retried(&world, &id, None))?;
        let start = stage_of(&world, &id, stage)?.start.ok_or("no start")?;
        ensure_eq!(
            (&start.identity, start.start_record.session.as_deref()),
            (&next, None),
            format!("{stage}'s start at one more retry, and its session")
        );
        let prompt = world.prompt(&id, &next).ok_or("the new agent's prompt")?;
        if claims {
            super::kept_words::in_order(
                &prompt,
                &["say why it is read once", "the power is back"],
            )?;
        }
        ensure_eq!(
            prompt.matches("the power is back").count(),
            1,
            "how often the new agent is given the first retry's words"
        );
    }
    Ok(())
}

fn a_carried_start_of_a_crashed_talk(_: &()) -> Outcome {
    let world = World::new();
    let id = sent_back_in_an_elaboration(&world)?;
    world.settle(&id);
    lost_in_its_turn(&world, &id, "draft", &draft_resumed(1, 1))?;
    world.agent.carried_starts_end();
    taken(&retried(&world, &id, Some("the power is back")))?;
    world.host.advance(60);
    world.settle(&id);
    stands_with_its_session_gone(&world, &id, "draft", &draft_of(3))?;

    taken(&retried(&world, &id, None))?;
    let start = stage_of(&world, &id, "draft")?.start.ok_or("no start")?;
    ensure_eq!(
        (&start.identity, start.start_record.session.as_deref()),
        (&draft_of(3), None),
        "draft's start at one more retry, and its session"
    );
    let prompt = world.prompt(&id, &draft_of(3)).ok_or("its prompt")?;
    super::kept_words::in_order(&prompt, &["say why it is read once", "the power is back"])
}

fn a_talk_of_claims_brought_back_bare(_: &()) -> Outcome {
    let world = World::new();
    let id = sent_back_in_an_elaboration(&world)?;
    world.settle(&id);
    let who = draft_resumed(1, 1);
    world.agent.set_turn(&who, TurnRead::UnderWay);
    let closed = world.terminal.log.count("close");
    world.terminal.forget_all();
    world.agent.bring_back_bare(&who);
    world.restart();
    world.settle(&id);
    let draft = stage_of(&world, &id, "draft")?;
    ensure_eq!(
        (draft.state, draft.end.map(|end| end.left_in_pane)),
        (StageState::Lost, Some(true)),
        "draft, and whether the agent was left in its pane"
    );
    taken(&retried(&world, &id, None))?;
    world.settle(&id);
    ensure_eq!(
        (
            world.stage_state(&id, "draft"),
            world.terminal.opened(&draft_of(2)).is_none(),
            world.terminal.log.count("close") - closed,
        ),
        (Some(StageState::WaitingForRoom), true, 0),
        "draft beside that agent, whether none started, and the agents closed"
    );
    world.terminal.kill(&who);
    world.host.advance(60);
    world.settle(&id);
    goes_on(&world, &id, "draft", &draft_of(2)).map(drop)
}

fn a_talk_cut_off_again_goes_on(_: &()) -> Outcome {
    let world = World::new();
    carrying(&world);
    let id = drafting_in(&world, paper(false), Some(ELABORATION))?;
    world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
    lost_in_its_turn(&world, &id, "draft", &draft_of(1))?;
    world.terminal.works_once_sent();
    accepted_now(&world, &id);
    world.settle(&id);
    let resumed = draft_resumed(1, 1);
    world.agent.set_turn(&resumed, TurnRead::UnderWay);
    world.terminal.kill(&resumed);
    world.host.advance(60);
    world.settle(&id);
    let draft = stage_of(&world, &id, "draft")?;
    let words = draft.end.and_then(|end| end.words).unwrap_or_default();
    ensure!(
        words.contains("cut off again") && words.contains("goes on with its session"),
        "draft's end: {words}"
    );
    taken(&retried(&world, &id, None))?;
    goes_on(&world, &id, "draft", &draft_of(2)).map(drop)
}

/// The question that draft asks before its account is spent.
pub(super) const WHICH_STORE: &str = "Which store holds the log?";

/// The paper place `cache` of an elaboration, on the first of two accounts,
/// whose draft asked [`WHICH_STORE`] and was let go as that account was spent
/// for two hours. `reached` says whether the other account reaches its session.
fn spent_while_asking(world: &World, reached: bool) -> Result<PlaceId, String> {
    let own = Carry::Yes {
        session: "s-1".into(),
    };
    let other = match reached {
        true => own.clone(),
        false => Carry::No {
            why: super::account_pools::UNREACHED.into(),
        },
    };
    super::account_pools::fill_first_at_homes(world);
    let home = super::account_pools::home;
    world.agent.set_session(&draft_of(1), "s-1");
    world.agent.carry_to(&home("work-1"), own);
    world.agent.carry_to(&home("work-2"), other);
    let id = drafting_in(world, paper(false), Some(ELABORATION))?;
    let who = draft_of(1);
    let needs = StopKind::NeedsAnswer;
    super::open_sessions::stops_short(world, &id, 0, &who, WHICH_STORE, needs)?;
    world.terminal.set_state(&who, AgentState::Waiting);
    world.settle(&id);
    let until = world.host.now() + 2 * 60 * 60;
    super::account_pools::spent(world, "work", "work-1", until);
    world.settle(&id);
    let draft = stage_of(world, &id, "draft")?;
    let closed = draft.end.and_then(|end| end.closed);
    ensure_eq!(
        (
            draft.state,
            closed.map(|closed| (closed.by, closed.ended_at.is_some())),
        ),
        (StageState::EndedShort, Some((ClosedBy::AccountSpent, true)),),
        "draft once its account was spent, and how its agent was let go"
    );
    Ok(id)
}

fn a_talk_whose_account_is_spent_while_it_asks(_: &()) -> Outcome {
    let world = World::new();
    let id = spent_while_asking(&world, true)?;
    world.restarts_as_it_stood(&id)?;
    taken(&retried(&world, &id, Some("the host's store")))?;
    let prompt = goes_on(&world, &id, "draft", &draft_of(2))?;
    super::kept_words::in_order(&prompt, &[WHICH_STORE, "the host's store"])?;
    ensure_eq!(
        account_of(&world, &id, "draft"),
        on("work", "work-2"),
        "the account that draft goes on under"
    );
    Ok(())
}

fn a_session_that_is_reached_again(_: &()) -> Outcome {
    for resets in [true, false] {
        let world = World::new();
        let id = spent_while_asking(&world, false)?;
        let why = refused(&retried(&world, &id, Some("the host's store")))?;
        ensure!(
            why.contains(super::account_pools::UNREACHED) && why.contains("wait for its reset"),
            "the answer of the retry: {why}"
        );
        stands_with_its_session_gone(&world, &id, "draft", &draft_of(2))?;
        if resets {
            world.host.advance(3 * 60 * 60);
        }
        taken(&retried(&world, &id, None))?;
        let start = stage_of(&world, &id, "draft")?.start.ok_or("no start")?;
        let (session, account) = match resets {
            true => (Some("s-1"), "work-1"),
            false => (None, "work-2"),
        };
        ensure_eq!(
            (
                &start.identity,
                start.start_record.session.as_deref(),
                account_of(&world, &id, "draft"),
            ),
            (&draft_of(2), session, on("work", account)),
            format!("draft's start, its session and its account, after the reset: {resets}")
        );
        let prompt = world.prompt(&id, &draft_of(2)).ok_or("its prompt")?;
        super::kept_words::in_order(&prompt, &[WHICH_STORE, "the host's store"])?;
        ensure_eq!(
            prompt.matches("the host's store").count(),
            1,
            "how often the prompt gives the answer"
        );
    }
    Ok(())
}

/// draft, a talk of an open elaboration in the session s-1, asks and sleeps
/// for three weeks: its place, and the key of its question.
fn sleeping_on_its_question(world: &World) -> Result<(PlaceId, String), String> {
    carrying(world);
    let id = drafting_in(world, paper(false), Some(ELABORATION))?;
    let who = draft_of(1);
    let needs = StopKind::NeedsAnswer;
    super::open_sessions::stops_short(world, &id, 0, &who, WHICH_STORE, needs)?;
    world.terminal.set_state(&who, AgentState::Waiting);
    world.settle(&id);
    world.host.advance(flume_core::KEEP_OPEN);
    world.settle(&id);
    let end = stage_of(world, &id, "draft")?.end.ok_or("no end")?;
    ensure_eq!(
        end.closed.map(|closed| closed.by),
        Some(ClosedBy::Hibernated),
        "how draft's agent was let go"
    );
    world.host.advance(21 * 24 * 60 * 60);
    world.settle(&id);
    let held = world.held(&id).ok_or("no held state")?;
    // Its stall is an end of its own, which asks nothing.
    let mut ends = held.ends.iter();
    let asked = ends.find(|end| matches!(end.of, EndOf::Stage { .. }));
    let asked = asked.ok_or("no end of draft")?;
    Ok((id, asked.of.end_key().to_string()))
}

fn try_again_on_a_talk_that_sleeps(_: &()) -> Outcome {
    use super::question_moves::{answer_moves, answered_done, answered_not_done, make_on};
    use super::question_moves::{question, taken_now};
    for room in [true, false] {
        let world = World::new();
        let (id, key) = sleeping_on_its_question(&world)?;
        if !room {
            world.host.set_bound(Some(0));
        }
        let first = make_on(&world, &id, &key, "retry", None, 1)?;
        answer_moves(&world)?;
        answered_done(&world, &first)?;
        if !room {
            let waits = stage_of(&world, &id, "draft")?;
            ensure_eq!(waits.state, StageState::WaitingForRoom, "draft, no room");
            let second = make_on(&world, &id, &key, "retry", None, 2)?;
            answer_moves(&world)?;
            answered_not_done(&world, &second, &["being woken already"])?;
            ensure_eq!(
                stage_of(&world, &id, "draft")?,
                waits,
                "draft after the second press"
            );
            world.host.set_bound(None);
            world.engine().settle(None);
        }
        let prompt = goes_on(&world, &id, "draft", &draft_resumed(1, 1))?;
        ensure!(
            prompt.contains(WHICH_STORE),
            "the resume's prompt: {prompt}"
        );
        ensure_eq!(
            (
                stage_of(&world, &id, "draft")?.starts,
                world.prompt(&id, &draft_of(2)),
                question(&world, &id, &key)?.answer,
                taken_now(&world, &id, &key)?.contains(&"answer".to_string()),
            ),
            (1, None, None, true),
            format!("draft's starts, a second start and its open question, room: {room}")
        );
    }

    let world = World::new();
    let (id, key) = sleeping_on_its_question(&world)?;
    let gone = "its transcript is gone, cleaned after thirty days";
    world
        .agent
        .carry_to(FakeAgent::LOGIN, Carry::No { why: gone.into() });
    let made = make_on(&world, &id, &key, "retry", None, 1)?;
    answer_moves(&world)?;
    answered_done(&world, &made)?;
    let start = stage_of(&world, &id, "draft")?.start.ok_or("no start")?;
    let why = start.conversation.and_then(|of| of.why);
    ensure_eq!(
        (
            &start.identity,
            start.start_record.session.as_deref(),
            why.as_deref(),
        ),
        (&draft_of(2), None, Some(gone)),
        "draft's start where its transcript is gone, its session, and why"
    );
    Ok(())
}

fn a_commands_retry_of_a_talk_that_sleeps(_: &()) -> Outcome {
    for waits in [false, true] {
        let world = World::new();
        carrying(&world);
        let id = drafting_in(&world, paper(false), Some(ELABORATION))?;
        world.terminal.set_state(&draft_of(1), AgentState::Waiting);
        world.settle(&id);
        taken(&world.engine().hibernate(&id, false))?;
        if waits {
            world.host.set_bound(Some(0));
            taken(&world.engine().resume(&id))?;
            ensure_eq!(
                world.stage_state(&id, "draft"),
                Some(StageState::WaitingForRoom),
                "draft while the host has no room"
            );
        }
        let left = match retried(&world, &id, None) {
            Answer::Acted { left, .. } => left,
            other => return Err(format!("the retry answered {other:?}, waits: {waits}")),
        };
        ensure_eq!(
            left,
            Some(flume_core::SessionLeft {
                stage: "draft".into(),
                session: Some("s-1".into()),
                waited_for_room: waits,
            }),
            "the session that the answer says was left"
        );
        // The start waits for the room that the resume waited for.
        world.host.set_bound(None);
        world.settle(&id);
        let start = stage_of(&world, &id, "draft")?.start.ok_or("no start")?;
        ensure_eq!(
            (&start.identity, start.start_record.session.as_deref()),
            (&draft_of(2), None),
            format!("draft's start, its resume waiting: {waits}")
        );
    }
    Ok(())
}

fn a_crashed_stage_of_claims_that_is_no_talk(_: &()) -> Outcome {
    let world = World::new();
    carrying(&world);
    let id = drafting(&world, false)?;
    lost_in_its_turn(&world, &id, "draft", &draft_of(1))?;
    taken(&retried(&world, &id, None))?;
    let start = stage_of(&world, &id, "draft")?.start.ok_or("no start")?;
    ensure_eq!(
        (&start.identity, start.start_record.session.as_deref()),
        (&draft_of(2), None),
        "draft's start once it was retried, and its session"
    );
    Ok(())
}

fn a_talk_of_an_elaboration_waits(_: &()) -> Outcome {
    let world = World::new();
    let id = talking_in(&world, true, Some(ELABORATION))?;
    world
        .terminal
        .set_state(&conclude_of(1), AgentState::Waiting);
    round_ends(&world, &id, |_| FakeClaimStore::waiting(&["a@1"]));
    let status = world.status(&id)?;
    let of = status.elaboration.ok_or("no elaboration")?;
    ensure_eq!(
        (of.stands, of.waiting),
        (
            flume_core::ElaborationStands::Waits,
            vec!["a@1".to_string()]
        ),
        "how the elaboration stands, and what waits"
    );
    ensure!(
        status.line.full.contains("waits on the person"),
        "the place's line: {}",
        status.line.full
    );
    world.message(&id, "ops", "go on")?;
    ensure_eq!(
        stage_of(&world, &id, "conclude")?
            .start
            .map(|start| start.identity),
        Some(conclude_of(1)),
        "conclude's start after a message"
    );
    world.confirm_every(&world.address(&id)?);
    round_ends(&world, &id, accepted);
    let at = world.host.now();
    let status = world.status(&id)?;
    let of = status.elaboration.ok_or("no elaboration")?;
    ensure_eq!(
        (of.stands, of.since, of.untold.len()),
        (flume_core::ElaborationStands::Idle, Some(at), 1),
        "how the elaboration stands, since when, and the answers not told"
    );
    ensure!(
        status.line.full.contains("open and idle since"),
        "the place's line: {}",
        status.line.full
    );
    Ok(())
}

fn a_send_back_answers_no_question_of_the_talk(_: &()) -> Outcome {
    let world = World::new();
    let id = talking(&world, false)?;
    let who = conclude_of(1);
    super::open_sessions::stops_short(
        &world,
        &id,
        1,
        &who,
        "Which store holds the log?",
        StopKind::NeedsAnswer,
    )?;
    world.terminal.set_state(&who, AgentState::Waiting);
    world.settle(&id);
    round_ends(&world, &id, noted);
    let conclude = stage_of(&world, &id, "conclude")?;
    ensure_eq!(
        (
            messages_at(&world, &id)?,
            conclude.state,
            conclude.start.map(|start| start.exited()),
            conclude.end.and_then(|end| end.words),
        ),
        (
            vec![round_key(&world, &id, 14)?],
            StageState::EndedShort,
            Some(false),
            Some("Which store holds the log?".to_string()),
        ),
        "the messages, conclude's state, whether its agent ended, and its question"
    );
    Ok(())
}

fn a_send_back_from_before_the_talk(_: &()) -> Outcome {
    let world = World::new();
    world
        .claim_store
        .answer(ELABORATION, noted(world.host.now()));
    world.host.advance(60 * 60);
    let id = talking_in(&world, false, Some(ELABORATION))?;
    world.settle(&id);
    ensure_eq!(
        messages_at(&world, &id)?,
        Vec::<String>::new(),
        "the messages of a talk that began after the send back"
    );
    Ok(())
}

fn a_talks_round_that_could_not_be_read(_: &()) -> Outcome {
    let world = World::new();
    let id = talking(&world, false)?;
    world
        .claim_store
        .cannot_read(Some("the store cannot be opened"));
    round_ends(&world, &id, noted);
    ensure_eq!(
        messages_at(&world, &id)?,
        Vec::<String>::new(),
        "the messages of a read that could not run"
    );
    world.claim_store.cannot_read(None);
    world.settle(&id);
    ensure_eq!(
        messages_at(&world, &id)?,
        vec![round_key(&world, &id, 14)?],
        "the messages once a read ran"
    );
    Ok(())
}
