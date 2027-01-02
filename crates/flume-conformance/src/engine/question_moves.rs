//! A member's moves on a place's questions, over the fakes: the moves each
//! question takes now, and flume host doing each move once through the act
//! that flume's own command runs, only while its question takes it, and
//! answering it once in the world's drive store
//! (a-members-move-on-a-places-question-is-an-event-in-flumes-store,
//! flume-host-does-a-members-move-once-while-its-question-takes-it,
//! each-wait-of-a-place-on-its-caller-is-one-question). Each scenario
//! cites the clauses of the waits it holds.

use super::drive_store::{
    agreeing_with, facts_of_status, status_agreeing_with, wait_ended_at, waits_on_caller,
};
use super::selected::STAGE_STARTED;
use super::settling::{fix_begun, write_change};
use super::world::{launch, launched, World};
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answering, MemberMove, MovesDone, Retry};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "question moves: a stop-short the place waits on takes answer, retry and drop",
            cites: &["42", "130"],
            run: a_stop_short_waited_on,
        },
        Scenario {
            name: "question moves: a stage flume ended short for its quiet agent takes retry and drop, and no answer",
            cites: &["44", "130"],
            run: a_stage_ended_for_its_quiet_agent,
        },
        Scenario {
            name: "question moves: a stage flume ended short for finding no round of its own takes retry and drop, and no answer",
            cites: &["44", "130"],
            run: a_stage_ended_for_no_round,
        },
        Scenario {
            name: "question moves: a question of flume's own end that stands with an answer among its moves, as an older flume asked it, takes retry and drop now: an answer to it is answered not done, and a retry done",
            cites: &["44", "49", "130"],
            run: a_question_an_older_flume_asked,
        },
        Scenario {
            name: "question moves: a statechart decision the place waits on takes answer and drop",
            cites: &["176", "130"],
            run: a_decision,
        },
        Scenario {
            name: "question moves: a lost agent's question takes retry and drop",
            cites: &["45", "130"],
            run: a_lost_agent,
        },
        Scenario {
            name: "question moves: a stage its kind has wait takes retry and drop",
            cites: &["47", "130"],
            run: a_stage_its_kind_has_wait,
        },
        Scenario {
            name: "question moves: the delivered last stage of a kind that does not land takes drop",
            cites: &["114", "130"],
            run: a_kind_that_does_not_land_delivered,
        },
        Scenario {
            name: "question moves: a stop-short answered by flume retry with words takes no move",
            cites: &["42", "49"],
            run: answered,
        },
        Scenario {
            name: "question moves: a retry of a lost stage that flume retry started again is answered not done, naming retry and no move now, and starts no agent",
            cites: &["45", "49"],
            run: a_move_its_question_takes_no_longer,
        },
        Scenario {
            name: "question moves: a retry with words and an answer with none are answered not done, naming the move, and nothing is started",
            cites: &["45", "47", "49"],
            run: words_a_move_does_not_take,
        },
        Scenario {
            name: "question moves: a move of no question of its place is answered not done, naming the question's id",
            cites: &["130"],
            run: a_move_of_no_question,
        },
        Scenario {
            name: "question moves: a move of a place the store holds ended dropped is answered not done, its work over",
            cites: &["52", "63"],
            run: a_move_of_a_place_whose_work_is_over,
        },
        Scenario {
            name: "question moves: a move of a place the store holds live and this host holds no document of is left unanswered",
            cites: &["102"],
            run: a_place_this_host_does_not_hold,
        },
        Scenario {
            name: "question moves: a member's answer to a stop-short is recorded with the member as who gave it, and answered done",
            cites: &["42", "49"],
            run: a_members_answer_to_a_stop_short,
        },
        Scenario {
            name: "question moves: a member's answer to a decision is recorded with the member as who gave it, and answered done",
            cites: &["176", "130"],
            run: a_members_answer_to_a_decision,
        },
        Scenario {
            name: "question moves: a member's answer to a decision that the store refuses is answered not done with the store's words, and the decision holds no answer",
            cites: &["176", "130"],
            run: a_members_answer_the_store_refuses,
        },
        Scenario {
            name: "question moves: a member's retry of a lost stage starts its run 2 as flume retry does, and is answered done",
            cites: &["45", "49"],
            run: a_members_retry_of_a_lost_stage,
        },
        Scenario {
            name: "question moves: a retry whose claim the store refuses is answered not done with the store's words, and starts no agent",
            cites: &["45", "49"],
            run: a_claim_the_store_refuses,
        },
        Scenario {
            name: "question moves: a member's hold is answered not done, with the words that work has no hold, and the question takes retry and drop as before",
            cites: &["49", "130"],
            run: a_members_hold,
        },
        Scenario {
            name: "question moves: a member's drop ends the place dropped in the store, and is answered done",
            cites: &["52", "63"],
            run: a_members_drop,
        },
        Scenario {
            name: "question moves: a member's drop of a place whose agent is not quiet is answered not done with flume drop's words",
            cites: &["31", "52"],
            run: a_drop_flume_drop_refuses,
        },
        Scenario {
            name: "question moves: a member's retry of a lost stage ends its wait and starts its run 2 in the store before the move's answer",
            cites: &["102", "103"],
            run: the_wait_over_before_the_answer,
        },
        Scenario {
            name: "question moves: a move read again by a core built afresh is answered once, and its act runs once",
            cites: &["74", "77"],
            run: a_move_read_again,
        },
        Scenario {
            name: "question moves: a retry done while the store refuses its answer is recorded in the held state, and a core built afresh answers it done with no second run",
            cites: &["45", "49", "77"],
            run: a_restart_before_the_answer,
        },
        Scenario {
            name: "question moves: a member's answer whose fresh agent the terminal does not open is answered done with the terminal's words, alike after a restart before the answer",
            cites: &["42", "49", "77"],
            run: an_act_that_refuses_after_its_record,
        },
        Scenario {
            name: "question moves: a member's answer that the terminal does not send to the agent kept open for it is answered not done with the terminal's words, its claim let go, and its question still takes answer, alike after a restart before the answer",
            cites: &["42", "49", "77", "198"],
            run: an_answer_the_terminal_does_not_hand,
        },
        Scenario {
            name: "question moves: a member's retry claimed after flume retry started the stage again is refused in the act's own write, and starts no second run",
            cites: &["45", "49"],
            run: a_retry_claimed_after_a_retry,
        },
        Scenario {
            name: "question moves: a record whose move the store holds with no answer, or holds not at all, stays until the store holds the move's answer",
            cites: &["49", "77"],
            run: a_record_goes_with_its_answer,
        },
        Scenario {
            name: "question moves: a move commits events of its own place, and none of another",
            cites: &["49", "102"],
            run: a_move_changes_its_own_place,
        },
        Scenario {
            name: "question moves: a drop done while the store refuses its answer is tidied once, its record kept in the document the tidy keeps until its answer is committed done",
            cites: &["52", "62", "63"],
            run: a_drops_record_outlives_its_tidy,
        },
        Scenario {
            name: "question moves: a member's drop of a lost code stage in the store of an attached drive is answered done there, naming the host's id for that drive, and local's store holds nothing of it",
            cites: &["45", "52", "103"],
            run: a_move_in_an_attached_drives_store,
        },
    ]
}

/// The member every move of these scenarios is made by.
pub(super) const MEMBER: &str = "member-7f3a";

const ASKED: &str = "Which base does this fix land on?";

fn words(moves: &[&str]) -> Vec<String> {
    moves.iter().map(|word| (*word).to_string()).collect()
}

/// The id of the place `id` in flume's store.
pub(super) fn store_id(world: &World, id: &PlaceId) -> Result<String, String> {
    world
        .held(id)
        .and_then(|held| held.trace.map(|trace| trace.trace))
        .ok_or_else(|| format!("the place {id} names no trace"))
}

/// The store's place of the place `id`.
fn stored(world: &World, id: &PlaceId) -> Result<PlaceFacts, String> {
    let store_id = store_id(world, id)?;
    world
        .drive
        .place(&store_id)?
        .ok_or_else(|| format!("the store holds no place {store_id}"))
}

/// The store's question of the place `id` whose key begins with `key`.
pub(super) fn question(world: &World, id: &PlaceId, key: &str) -> Result<QuestionFacts, String> {
    stored(world, id)?
        .questions
        .into_iter()
        .find(|question| question.key.starts_with(key))
        .ok_or_else(|| format!("the store holds no question {key}"))
}

/// The moves that the question of the place `id` whose key begins with `key`
/// takes now; none where the place asks no such question. The store's
/// question keeps the moves that it took as it was asked.
pub(super) fn taken_now(world: &World, id: &PlaceId, key: &str) -> Result<Vec<String>, String> {
    let held = world.held(id).ok_or("the place is gone")?;
    Ok(flume_core::drive::held_questions(&held)
        .into_iter()
        .find(|question| question.facts.key.starts_with(key))
        .map(|question| question.facts.moves)
        .unwrap_or_default())
}

/// Status and the store hold the place `id` alike, as the drive store's
/// agreement reads them.
fn agreeing_with_status(world: &World, id: &PlaceId) -> Outcome {
    let place = store_id(world, id)?;
    let status = world.status(id)?;
    let (_, status) = facts_of_status(&status).ok_or("status gives the place no store id")?;
    let stored = stored(world, id)?;
    ensure_eq!(
        agreeing_with(&stored, &status),
        status_agreeing_with(&status, &stored),
        format!("the store's place {place} and status's")
    );
    Ok(())
}

/// A member's move `made` with `words` on the question `asked` of the
/// store's place `place`, committed to the world's store as its sync would
/// bring it, under an id of `n`: its id.
pub(super) fn make(
    world: &World,
    place: &str,
    asked: &str,
    made: &str,
    words: Option<&str>,
    n: u8,
) -> Result<String, String> {
    let id = format!("019ad3b0-1a00-7b11-8c22-3d44e55f60{n:02x}");
    let stored = world
        .drive
        .place(place)?
        .ok_or_else(|| format!("the store holds no place {place}"))?;
    let made = MoveFacts {
        id: id.clone(),
        place: place.to_string(),
        question: asked.to_string(),
        r#move: made.to_string(),
        words: words.map(str::to_string),
        by: MEMBER.into(),
        made_at: "2026-11-30T09:30:00Z".into(),
        answer: None,
        answers: None,
        picked: None,
        said: vec![],
    };
    world.drive.commit(&[stored.made_event(&made)])?;
    Ok(id)
}

/// A member's move on the question of the place `id` whose key begins
/// with `key`: its id.
pub(super) fn make_on(
    world: &World,
    id: &PlaceId,
    key: &str,
    made: &str,
    words: Option<&str>,
    n: u8,
) -> Result<String, String> {
    let asked = question(world, id, key)?;
    make(world, &store_id(world, id)?, &asked.id, made, words, n)
}

/// flume host doing the moves with no answer, through the world's
/// engine, as a host that is not attached.
pub(super) fn answer_moves(world: &World) -> Result<MovesDone, String> {
    let done = world.engine.answer_moves(LOCAL_DRIVE, None)?;
    ensure!(
        done.refused.is_empty(),
        "the store refused: {:?}",
        done.refused
    );
    Ok(done)
}

/// The store's answer of the move `id`.
pub(super) fn answer_of(world: &World, id: &str) -> Result<MoveAnswerFacts, String> {
    world
        .drive
        .places()?
        .into_iter()
        .flat_map(|place| place.moves)
        .find(|made| made.id == id)
        .and_then(|made| made.answer)
        .ok_or_else(|| format!("the store holds no answer of the move {id}"))
}

/// The store's answer of the move `id`: done.
pub(super) fn answered_done(world: &World, id: &str) -> Outcome {
    let answer = answer_of(world, id)?;
    ensure_eq!(
        (answer.done, answer.words.as_deref(), answer.host.as_deref()),
        (true, None, None),
        "the move's answer"
    );
    Ok(())
}

/// The store's answer of the move `id`: not done, its words holding each
/// of `naming`.
pub(super) fn answered_not_done(world: &World, id: &str, naming: &[&str]) -> Outcome {
    let answer = answer_of(world, id)?;
    ensure!(!answer.done, "the move was done: {answer:?}");
    let words = answer.words.unwrap_or_default();
    for named in naming {
        ensure!(
            words.contains(named),
            "the answer names no {named}: {words}"
        );
    }
    Ok(())
}

/// The fix `name` launched, its code stage begun and stopped short
/// needing an answer, settled.
pub(super) fn fix_asking(world: &World, name: &str) -> Result<PlaceId, String> {
    let id = fix_begun(world, name)?;
    let start = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("the code stage has no start")?;
    let asked = world.engine.needs(
        &start.identity.to_string(),
        &start.secret.0,
        ASKED,
        StopKind::NeedsAnswer,
    );
    ensure!(asked.refusal().is_none(), "the stop-short: {asked:?}");
    world.settle(&id);
    Ok(id)
}

/// The key of the fix's code stage's first stop-short.
pub(super) fn asking_key() -> EndKey {
    EndKey::Stage {
        stage: "code".into(),
        start: 1,
        state: StageState::EndedShort,
        answered: 0,
    }
}

/// The fix `name` begun, its code stage's agent lost, settled.
pub(super) fn fix_lost(world: &World, name: &str) -> Result<PlaceId, String> {
    let id = fix_begun(world, name)?;
    world
        .terminal
        .kill(&World::identity("fix", name, "code", 1));
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "the code stage"
    );
    Ok(id)
}

/// The runs the store holds of the place's code stage.
fn code_runs(world: &World, id: &PlaceId) -> Result<usize, String> {
    Ok(stored(world, id)?
        .stage("code")
        .map_or(0, |stage| stage.runs.len()))
}

fn a_stop_short_waited_on(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_asking(&world, "one")?;
    ensure_eq!(
        question(&world, &id, &asking_key().to_string())?.moves,
        words(&["answer", "retry", "drop", "ask"]),
        "the stop-short's moves"
    );
    Ok(())
}

/// The fix `name` begun, its code stage ended short by flume for its agent,
/// quiet past its limit with nothing delivered and nothing said.
pub(super) fn fix_idled(world: &World, name: &str) -> Result<PlaceId, String> {
    world.agent.no_send_back();
    let id = fix_begun(world, name)?;
    world.settle(&id);
    world.host.advance(31 * 60);
    world.settle(&id);
    let end = world
        .held(&id)
        .and_then(|held| held.stages[0].end.clone())
        .ok_or("the code stage has no end")?;
    ensure!(end.idle_since.is_some(), "the end is no idle end: {end:?}");
    Ok(id)
}

fn a_stage_ended_for_its_quiet_agent(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_idled(&world, "one")?;
    let asked = question(&world, &id, &asking_key().to_string())?;
    ensure_eq!(
        asked.moves,
        words(&["retry", "drop"]),
        "the moves of the question of flume's own end"
    );
    ensure!(
        asked
            .words
            .as_deref()
            .is_some_and(|words| words.contains("flume retry fix--one")),
        "the question's words are not the end's: {:?}",
        asked.words
    );
    Ok(())
}

fn a_stage_ended_for_no_round(_: &()) -> Outcome {
    let world = World::new();
    let id = super::proposing_stages::draft_with_no_round(&world)?;
    ensure_eq!(
        question(&world, &id, "stage/draft/1/ended-short")?.moves,
        words(&["retry", "drop"]),
        "the moves of the question of flume's own end"
    );
    Ok(())
}

/// The store's question keeps the moves that it was asked with, `answer`
/// among them, and what it takes now is read from the place's end.
fn a_question_an_older_flume_asked(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_idled(&world, "one")?;
    let key = asking_key().to_string();
    let older = QuestionFacts {
        moves: words(&["answer", "retry", "drop"]),
        ..question(&world, &id, &key)?
    };
    let asked = stored(&world, &id)?.moves_changed_event(&older, "2026-11-30T09:30:00Z");
    world.drive.commit(&[asked])?;
    // The newer flume starts, and settles the place.
    world.engine().settle(Some(&id));
    let stands = question(&world, &id, &key)?;
    ensure_eq!(
        (stands.id, stands.moves),
        (older.id, older.moves),
        "the store's question, as the older flume asked it"
    );
    ensure_eq!(
        taken_now(&world, &id, &key)?,
        words(&["retry", "drop"]),
        "the moves the question takes now"
    );
    let answer = make_on(&world, &id, &key, "answer", Some("go on"), 1)?;
    answer_moves(&world)?;
    answered_not_done(&world, &answer, &["retry and drop", "no answer"])?;
    let retry = make_on(&world, &id, &key, "retry", None, 2)?;
    answer_moves(&world)?;
    answered_done(&world, &retry)?;
    ensure_eq!(code_runs(&world, &id)?, 2, "the code stage's runs");
    Ok(())
}

fn a_decision(_: &()) -> Outcome {
    let world = World::new();
    let id = super::statecharts::to_decision(&world)?;
    ensure_eq!(
        question(&world, &id, "main#1")?.moves,
        words(&["answer", "drop"]),
        "the decision's moves"
    );
    Ok(())
}

fn a_lost_agent(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    ensure_eq!(
        question(&world, &id, "wait/lost/code/")?.moves,
        words(&["retry", "drop"]),
        "the lost wait's moves"
    );
    Ok(())
}

fn a_stage_its_kind_has_wait(_: &()) -> Outcome {
    let world = World::new();
    world.has_wait("change", &["code"]);
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    let id = World::id("change", "plan");
    world.settle(&id);
    write_change(&world, "plan");
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        question(&world, &id, "wait/kind_waits/code/")?.moves,
        words(&["retry", "drop"]),
        "the wait's moves"
    );
    Ok(())
}

fn a_kind_that_does_not_land_delivered(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    world.commit("build/one", &["built.txt"]);
    world.settle(&id);
    let waiting = world
        .status(&id)?
        .waiting_on
        .ok_or("the place waits on nobody")?;
    ensure_eq!(waiting.why, Waits::Delivered, "the move the place waits on");
    ensure_eq!(
        question(&world, &id, "wait/delivered/")?.moves,
        words(&["drop"]),
        "the moves of the wait on done"
    );
    Ok(())
}

fn answered(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_asking(&world, "one")?;
    let retried = world.engine.retry_answering(
        &id,
        Retry::Stage("code".into()),
        Some("local".into()),
        false,
        &Answering {
            key: Some(asking_key()),
            by: Some("design".into()),
            made: None,
            answers: None,
            asks_back: false,
            question: None,
        },
    );
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    let key = asking_key().to_string();
    let asked = question(&world, &id, &key)?;
    ensure!(asked.answer.is_some(), "the question holds no answer");
    ensure_eq!(
        taken_now(&world, &id, &key)?,
        Vec::<String>::new(),
        "the moves the answered question takes now"
    );
    ensure_eq!(
        asked.moves,
        words(&["answer", "retry", "drop", "ask"]),
        "the store's moves of the question, as asked"
    );
    Ok(())
}

fn a_move_its_question_takes_no_longer(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let asked = question(&world, &id, "wait/lost/code/")?;
    let retried = world
        .engine
        .retry(&id, Retry::Stage("code".into()), None, false);
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    let opened = world.terminal.log.count("open");
    let made = make(&world, &store_id(&world, &id)?, &asked.id, "retry", None, 1)?;
    answer_moves(&world)?;
    ensure_eq!(
        world.terminal.log.count("open"),
        opened,
        "agents opened by the move"
    );
    answered_not_done(&world, &made, &["retry", "no move now"])
}

fn words_a_move_does_not_take(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let opened = world.terminal.log.count("open");
    let retry = make_on(&world, &id, "wait/lost/code/", "retry", Some("now"), 1)?;
    let answer = make_on(&world, &id, "wait/lost/code/", "answer", None, 2)?;
    answer_moves(&world)?;
    answered_not_done(&world, &retry, &["retry", "takes no words"])?;
    answered_not_done(&world, &answer, &["answer"])?;
    ensure_eq!(
        world.terminal.log.count("open"),
        opened,
        "agents opened by the moves"
    );
    Ok(())
}

fn a_move_of_no_question(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let none = "019ad3a4-ffff-7a3c-9e21-4f0d6b7c8a91";
    let made = make(&world, &store_id(&world, &id)?, none, "retry", None, 1)?;
    answer_moves(&world)?;
    answered_not_done(&world, &made, &[none])
}

fn a_move_of_a_place_whose_work_is_over(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let place = store_id(&world, &id)?;
    let asked = question(&world, &id, "wait/lost/code/")?;
    let dropped = world.engine.drop_place(&id, false);
    ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    let made = make(&world, &place, &asked.id, "retry", None, 1)?;
    answer_moves(&world)?;
    answered_not_done(&world, &made, &["is over"])
}

fn a_place_this_host_does_not_hold(_: &()) -> Outcome {
    let world = World::new();
    let place = "4bf92f3577b34da6a3ce929d0e0e4736";
    let mut elsewhere = PlaceFacts::launched(
        place,
        None,
        LaunchFacts {
            name: "elsewhere".into(),
            kind: "flume/fix@1".into(),
            repository: Some("madswan/atlas".into()),
            branch: "fix/elsewhere".into(),
            base: "main".into(),
            launched_at: "2026-11-30T09:15:00Z".into(),
            stream: Some(DEFAULT_STREAM.into()),
            priority: Some(0),
            launch_id: None,
            elaboration: None,
        },
    );
    let asked = QuestionFacts {
        key: "wait/lost/code/1764494400".into(),
        id: "019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91".into(),
        stage: Some("code".into()),
        words: Some("lost".into()),
        addressee: None,
        asked_at: "2026-11-30T09:20:00Z".into(),
        moves: words(&["retry", "drop"]),
        hold: None,
        answer: None,
        set: None,
        asked_back: None,
    };
    elsewhere.questions = vec![asked.clone()];
    let launch = elsewhere.launched_event().ok_or("no launch")?;
    world
        .drive
        .commit(&[launch, elsewhere.asked_event(&asked)])?;
    let made = make(&world, place, &asked.id, "drop", None, 1)?;
    let done = answer_moves(&world)?;
    ensure_eq!(done.left, vec![made.clone()], "the moves left");
    ensure!(
        answer_of(&world, &made).is_err(),
        "the move of a place another host holds was answered"
    );
    Ok(())
}

fn a_members_answer_to_a_stop_short(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_asking(&world, "one")?;
    let key = asking_key().to_string();
    let made = make_on(&world, &id, &key, "answer", Some("local"), 1)?;
    answer_moves(&world)?;
    answered_done(&world, &made)?;
    let held = world.held(&id).ok_or("the place is gone")?;
    let answer = held
        .ends
        .iter()
        .find(|end| end.of.end_key() == asking_key())
        .and_then(|end| end.answer.clone())
        .ok_or("the stop-short holds no answer")?;
    ensure_eq!(
        (answer.words.as_str(), answer.by.as_deref()),
        ("local", Some(MEMBER)),
        "the stop-short's answer"
    );
    let asked = question(&world, &id, &key)?;
    ensure_eq!(
        asked.answer.and_then(|answer| answer.by),
        Some(MEMBER.to_string()),
        "who the store's answer names"
    );
    ensure_eq!(
        taken_now(&world, &id, &key)?,
        Vec::<String>::new(),
        "the moves the question takes now"
    );
    Ok(())
}

fn a_members_answer_to_a_decision(_: &()) -> Outcome {
    let world = World::new();
    let id = super::statecharts::to_decision(&world)?;
    let made = make_on(&world, &id, "main#1", "answer", Some("retry"), 1)?;
    answer_moves(&world)?;
    answered_done(&world, &made)?;
    let held = world.held(&id).ok_or("the place is gone")?;
    let given = held
        .chart
        .as_ref()
        .and_then(|chart| chart.answers.first().cloned())
        .ok_or("the decision holds no answer")?;
    ensure_eq!(
        (given.answer.as_str(), given.by.as_str()),
        ("retry", MEMBER),
        "the decision's answer"
    );
    ensure_eq!(
        question(&world, &id, "main#1")?
            .answer
            .and_then(|answer| answer.by),
        Some(MEMBER.to_string()),
        "who the store's answer names"
    );
    // One turn takes the answer and ends the move.
    let taken = world.drive.taken();
    let turn: Vec<&str> = taken
        .iter()
        .find(|events| {
            events
                .iter()
                .any(|event| matches!(event, Event::MoveAnswered(_)))
        })
        .ok_or("no commit holds the move's answer")?
        .iter()
        .map(Event::name)
        .collect();
    ensure!(
        turn.contains(&"v10.QuestionAnswered") && turn.contains(&"v10.MoveClaimed"),
        "the turn of the move's answer: {turn:?}"
    );
    Ok(())
}

fn a_claim_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let made = make_on(&world, &id, "wait/lost/code/", "retry", None, 1)?;
    world
        .drive
        .refuse_holding("v10.MoveClaimed", Some("the disk is full"));
    answer_moves(&world)?;
    answered_not_done(&world, &made, &["the disk is full"])?;
    ensure_eq!(code_runs(&world, &id)?, 1, "the code stage's runs");
    Ok(())
}

/// The member gets the words of the store that refused the answer, and is
/// never told that no such place stands
/// (an-act-is-done-only-after-its-event-is-committed).
fn a_members_answer_the_store_refuses(_: &()) -> Outcome {
    const FULL: &str = "the store's disk is full";
    let world = World::new();
    let id = super::statecharts::to_decision(&world)?;
    let made = make_on(&world, &id, "main#1", "answer", Some("retry"), 1)?;
    let refused = "v10.DecisionAnswered";
    world.drive.refuse_holding(refused, Some(FULL));
    answer_moves(&world)?;
    answered_not_done(&world, &made, &[FULL])?;
    let chart = world.held(&id).and_then(|held| held.chart);
    let answers = chart.map(|chart| chart.answers.len());
    ensure_eq!(answers, Some(0), "the answers that the decision holds");
    Ok(())
}

fn a_members_retry_of_a_lost_stage(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let made = make_on(&world, &id, "wait/lost/code/", "retry", None, 1)?;
    answer_moves(&world)?;
    answered_done(&world, &made)?;
    ensure_eq!(code_runs(&world, &id)?, 2, "the code stage's runs");
    ensure!(
        world
            .stage_state(&id, "code")
            .is_some_and(StageState::running),
        "the code stage did not start again"
    );
    ensure_eq!(
        taken_now(&world, &id, "wait/lost/code/")?,
        Vec::<String>::new(),
        "the moves the lost wait's question takes now"
    );
    let asked = question(&world, &id, "wait/lost/code/")?;
    ensure_eq!(
        (asked.answer, asked.moves),
        (None, words(&["retry", "drop"])),
        "the store's question of the lost wait, as asked"
    );
    let place = store_id(&world, &id)?;
    let events = world.drive.events();
    let waits = waits_on_caller(&events, &place, "code");
    ensure!(
        waits.len() == 1 && wait_ended_at(&events, &waits[0]).is_some(),
        "the store holds not one lost wait, ended: {waits:?}"
    );
    Ok(())
}

fn a_members_hold(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let made = make_on(
        &world,
        &id,
        "wait/lost/code/",
        "hold",
        Some("on the person's desk"),
        1,
    )?;
    answer_moves(&world)?;
    answered_not_done(&world, &made, &["work has no hold"])?;
    let asked = question(&world, &id, "wait/lost/code/")?;
    ensure_eq!(
        (asked.hold, asked.moves),
        (None, words(&["retry", "drop"])),
        "the store's question once the hold was answered"
    );
    ensure_eq!(
        taken_now(&world, &id, "wait/lost/code/")?,
        words(&["retry", "drop"]),
        "the moves the question takes now"
    );
    agreeing_with_status(&world, &id)
}

fn a_members_drop(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let place = store_id(&world, &id)?;
    let made = make_on(&world, &id, "wait/lost/code/", "drop", None, 1)?;
    answer_moves(&world)?;
    answered_done(&world, &made)?;
    let ended = world
        .drive
        .place(&place)?
        .and_then(|place| place.ended)
        .map(|ended| ended.outcome);
    ensure_eq!(ended.as_deref(), Some("dropped"), "the place's end");
    Ok(())
}

fn a_drop_flume_drop_refuses(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_asking(&world, "one")?;
    let held = world.held(&id).ok_or("the place is gone")?;
    let start = held.stages[0]
        .start
        .as_ref()
        .filter(|start| !start.exited())
        .map(|start| start.identity.clone());
    let Some(identity) = start else {
        return Err("the stop-short kept no agent open".into());
    };
    world.terminal.set_state(&identity, AgentState::Working);
    let made = make_on(&world, &id, &asking_key().to_string(), "drop", None, 1)?;
    answer_moves(&world)?;
    answered_not_done(&world, &made, &["not quiet"])?;
    ensure_eq!(
        world.held(&id).map(|held| held.phase),
        Some(Phase::Live),
        "the place's phase"
    );
    Ok(())
}

fn the_wait_over_before_the_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let place = store_id(&world, &id)?;
    let waits = waits_on_caller(&world.drive.events(), &place, "code");
    ensure_eq!(waits.len(), 1, "code's waits on the caller");
    let made = make_on(&world, &id, "wait/lost/code/", "retry", None, 1)?;
    let before = world.drive.commits().len();
    answer_moves(&world)?;
    answered_done(&world, &made)?;
    // The events the run committed, in order.
    let events: Vec<Event> = world
        .drive
        .commits()
        .into_iter()
        .skip(before)
        .filter(|(_, taken)| *taken)
        .flat_map(|(events, _)| events)
        .collect();
    let over = wait_ended_at(&events, &waits[0])
        .ok_or_else(|| format!("the lost wait did not end: {events:?}"))?;
    let started = events
        .iter()
        .position(|event| event.name() == STAGE_STARTED)
        .ok_or("no run of code was committed")?;
    let answered = events
        .iter()
        .position(|event| matches!(event, Event::MoveAnswered(answer) if *answer.id == made))
        .ok_or("no answer of the move was committed")?;
    ensure!(
        over < answered && started < answered,
        "the move's answer was committed before the wait's end or the run: {events:?}"
    );
    Ok(())
}

fn a_move_read_again(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    make_on(&world, &id, "wait/lost/code/", "retry", None, 1)?;
    answer_moves(&world)?;
    let again = world.engine().answer_moves(LOCAL_DRIVE, None)?;
    ensure_eq!(again, MovesDone::default(), "a second read of the moves");
    let answers = world
        .drive
        .events()
        .iter()
        .filter(|event| matches!(event, Event::MoveAnswered(_)))
        .count();
    ensure_eq!(answers, 1, "the move's answers");
    ensure_eq!(code_runs(&world, &id)?, 2, "the code stage's runs");
    Ok(())
}

/// The moves the held state of the place `id` records done, by their ids.
fn recorded(world: &World, id: &PlaceId) -> Vec<String> {
    world
        .held(id)
        .map(|held| held.done_moves.into_iter().map(|done| done.id).collect())
        .unwrap_or_default()
}

fn a_restart_before_the_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let made = make_on(&world, &id, "wait/lost/code/", "retry", None, 1)?;
    world
        .drive
        .refuse_holding("v1.MoveAnswered", Some("the disk is full"));
    let first = world.engine.answer_moves(LOCAL_DRIVE, None)?;
    ensure_eq!(first.refused.len(), 1, "the answers the store refused");
    ensure!(
        answer_of(&world, &made).is_err(),
        "the refused answer stands"
    );
    ensure_eq!(
        recorded(&world, &id),
        vec![made.clone()],
        "the move's record"
    );
    ensure_eq!(code_runs(&world, &id)?, 2, "the code stage's runs");
    // flume host restarts, and its store takes the answer.
    world.drive.refuse_holding("v1.MoveAnswered", None);
    let again = world.engine().answer_moves(LOCAL_DRIVE, None)?;
    ensure!(
        again.refused.is_empty(),
        "the store refused: {:?}",
        again.refused
    );
    answered_done(&world, &made)?;
    ensure_eq!(
        code_runs(&world, &id)?,
        2,
        "the code stage's runs, once more"
    );
    ensure_eq!(
        recorded(&world, &id),
        Vec::<String>::new(),
        "the move's record"
    );
    Ok(())
}

fn a_drops_record_outlives_its_tidy(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let place = store_id(&world, &id)?;
    let made = make_on(&world, &id, "wait/lost/code/", "drop", None, 1)?;
    world
        .drive
        .refuse_holding("v1.MoveAnswered", Some("the disk is full"));
    let first = world.engine.answer_moves(LOCAL_DRIVE, None)?;
    ensure_eq!(first.refused.len(), 1, "the answers the store refused");
    // The drop's tidy ran whole: its worktree removed, its document moved
    // to the one the tidy keeps, which records the drop.
    ensure_eq!(world.place.log.count("remove"), 1, "the worktree's removes");
    ensure!(world.held(&id).is_none(), "the place's own document stands");
    ensure_eq!(
        kept_records(&world, &place),
        Some(vec![made.clone()]),
        "the kept document's record of the drop"
    );
    // A settle keeps it, and tidies nothing again.
    world.engine().settle(None);
    ensure_eq!(
        kept_records(&world, &place),
        Some(vec![made.clone()]),
        "the kept document's record once settled"
    );
    ensure_eq!(world.place.log.count("remove"), 1, "the worktree's removes");
    world.drive.refuse_holding("v1.MoveAnswered", None);
    let again = world.engine().answer_moves(LOCAL_DRIVE, None)?;
    ensure!(
        again.refused.is_empty(),
        "the store refused: {:?}",
        again.refused
    );
    answered_done(&world, &made)?;
    world.engine().settle(None);
    // The record goes; the kept document stands only for the ends of the
    // place that stand pending.
    let kept = kept_document(&world, &place);
    ensure_eq!(
        kept.as_ref().map(|held| held.done_moves.len()),
        kept.as_ref().map(|_| 0),
        "the kept document's records once its move is answered"
    );
    if let Some(Phase::Tidied { pending_for, .. }) = kept.map(|held| held.phase) {
        ensure!(
            !pending_for.is_empty(),
            "the kept document stands with nothing pending and no record"
        );
    }
    Ok(())
}

/// The moves that the document a tidy kept of the place whose id in
/// flume's store is `place` records, by their ids; none where no such
/// document stands.
fn kept_records(world: &World, place: &str) -> Option<Vec<String>> {
    kept_document(world, place)
        .map(|held| held.done_moves.into_iter().map(|done| done.id).collect())
}

/// The document a tidy kept of the place whose id in flume's store is
/// `place`, where one stands.
fn kept_document(world: &World, place: &str) -> Option<HeldState> {
    world
        .store
        .places()
        .iter()
        .filter_map(|id| world.held(id))
        .find(|held| {
            matches!(held.phase, Phase::Tidied { .. })
                && held
                    .trace
                    .as_ref()
                    .is_some_and(|trace| trace.trace == place)
        })
}

fn an_act_that_refuses_after_its_record(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_asking(&world, "one")?;
    let key = asking_key().to_string();
    // The stop-short's agent ends, so the answer is carried by a fresh
    // agent, which the terminal does not open.
    let identity = World::identity("fix", "one", "code", 1);
    world.terminal.set_state(&identity, AgentState::Stopped);
    world.settle(&id);
    world.terminal.refuse_opens("no room in the terminal");
    let made = make_on(&world, &id, &key, "answer", Some("local"), 1)?;
    // The store refuses the first answer, as a restart before it would
    // leave it: the record stands, with the terminal's words.
    world
        .drive
        .refuse_holding("v1.MoveAnswered", Some("the disk is full"));
    let first = world.engine.answer_moves(LOCAL_DRIVE, None)?;
    ensure_eq!(first.refused.len(), 1, "the answers the store refused");
    let words = world
        .held(&id)
        .and_then(|held| held.done_moves.into_iter().find(|done| done.id == made))
        .and_then(|done| done.words)
        .ok_or("the record holds no words")?;
    ensure!(
        words.contains("no room in the terminal"),
        "the record's words: {words}"
    );
    // A core built afresh answers it done, with the terminal's words.
    world.drive.refuse_holding("v1.MoveAnswered", None);
    let again = world.engine().answer_moves(LOCAL_DRIVE, None)?;
    ensure!(
        again.refused.is_empty(),
        "the store refused: {:?}",
        again.refused
    );
    let answer = answer_of(&world, &made)?;
    ensure_eq!(
        (answer.done, answer.words.as_deref()),
        (true, Some(words.as_str())),
        "the move's answer"
    );
    // flume took the member's answer: the store's answer names them.
    let asked = question(&world, &id, &key)?;
    ensure_eq!(
        asked.answer.and_then(|answer| answer.by),
        Some(MEMBER.to_string()),
        "who the store's answer names"
    );
    ensure_eq!(recorded(&world, &id), Vec::<String>::new(), "the records");
    Ok(())
}

fn an_answer_the_terminal_does_not_hand(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_asking(&world, "one")?;
    let key = asking_key().to_string();
    ensure!(
        world
            .held(&id)
            .and_then(|held| held.stages[0].start.clone())
            .is_some_and(|start| !start.exited()),
        "the stop-short kept no agent open"
    );
    // The terminal types nothing into the agent kept open for the answer.
    world.terminal.cannot_send();
    let made = make_on(&world, &id, &key, "answer", Some("main"), 1)?;
    // The store refuses the first answer, as a restart before it would
    // leave it: the claim stands until the answer ends it, and says that the
    // act never took the move.
    world
        .drive
        .refuse_holding("v1.MoveAnswered", Some("the disk is full"));
    let first = world.engine.answer_moves(LOCAL_DRIVE, None)?;
    ensure_eq!(first.refused.len(), 1, "the answers the store refused");
    let claims = world.held(&id).ok_or("no place")?.done_moves;
    ensure!(
        claims.iter().all(|claim| !claim.taken),
        "a move is recorded as taken: {claims:?}"
    );
    // A core built afresh reads the move again, and answers it alike.
    world.drive.refuse_holding("v1.MoveAnswered", None);
    let again = world.engine().answer_moves(LOCAL_DRIVE, None)?;
    ensure!(
        again.refused.is_empty(),
        "the store refused: {:?}",
        again.refused
    );
    answered_not_done(&world, &made, &["the terminal did not send the words"])?;
    ensure_eq!(recorded(&world, &id), Vec::<String>::new(), "the records");
    let asked = question(&world, &id, &key)?;
    ensure_eq!(
        (asked.answer, asked.moves),
        (None, words(&["answer", "retry", "drop", "ask"])),
        "the store's question, its answer and its moves"
    );
    ensure_eq!(
        taken_now(&world, &id, &key)?,
        words(&["answer", "retry", "drop", "ask"]),
        "the moves the question takes now"
    );
    agreeing_with_status(&world, &id)
}

fn a_retry_claimed_after_a_retry(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let key = question(&world, &id, "wait/lost/code/")?.key;
    // flume retry at the host starts the stage again.
    let retried = world
        .engine
        .retry(&id, Retry::Stage("code".into()), None, false);
    ensure!(retried.refusal().is_none(), "flume retry: {retried:?}");
    let runs = world.held(&id).map(|held| held.stages[0].starts);
    // The member's retry of the lost wait, which the move's own read took
    // before: the act's own write refuses it.
    let claimed = world.engine.retry_answering(
        &id,
        Retry::Stage("code".into()),
        None,
        false,
        &Answering {
            made: Some(MemberMove {
                id: "019ad3b0-1a00-7b11-8c22-3d44e55f6001".into(),
                question: key.clone(),
                r#move: "retry".into(),
                host: None,
            }),
            ..Answering::default()
        },
    );
    let refusal = claimed.refusal().ok_or("the member's retry was taken")?;
    ensure!(
        refusal.contains(&key) && refusal.contains("no move now"),
        "the refusal: {refusal}"
    );
    ensure_eq!(
        world.held(&id).map(|held| held.stages[0].starts),
        runs,
        "the code stage's starts"
    );
    ensure_eq!(recorded(&world, &id), Vec::<String>::new(), "the records");
    Ok(())
}

fn a_record_goes_with_its_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let made = make_on(&world, &id, "wait/lost/code/", "retry", None, 1)?;
    world
        .drive
        .refuse_holding("v1.MoveAnswered", Some("the disk is full"));
    let first = world.engine.answer_moves(LOCAL_DRIVE, None)?;
    ensure_eq!(first.refused.len(), 1, "the answers the store refused");
    // A record of a move this store does not hold, as one of another
    // drive's store.
    let elsewhere = "019ad3b0-1a00-7b11-8c22-3d44e55f60ff";
    world.store.change(&id, |held| {
        held.done_moves.push(MoveDone {
            id: elsewhere.into(),
            taken: true,
            words: None,
        });
    });
    // A run whose answer the store refuses again keeps both.
    let again = world.engine.answer_moves(LOCAL_DRIVE, None)?;
    ensure_eq!(again.refused.len(), 1, "the answers the store refused");
    ensure_eq!(
        recorded(&world, &id),
        vec![made.clone(), elsewhere.to_string()],
        "the records while the store holds no answer"
    );
    // Once the store holds the answer, its record goes, and the other
    // stays.
    world.drive.refuse_holding("v1.MoveAnswered", None);
    answer_moves(&world)?;
    answered_done(&world, &made)?;
    world.engine.answer_moves(LOCAL_DRIVE, None)?;
    ensure_eq!(
        recorded(&world, &id),
        vec![elsewhere.to_string()],
        "the records once the store holds the answer"
    );
    Ok(())
}

fn a_move_changes_its_own_place(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let other = fix_lost(&world, "two")?;
    let other_place = store_id(&world, &other)?;
    // The other place's wait is over before the move is made.
    let retried = world
        .engine
        .retry(&other, Retry::Stage("code".into()), None, false);
    ensure!(retried.refusal().is_none(), "flume retry: {retried:?}");
    let made = make_on(&world, &id, "wait/lost/code/", "drop", None, 1)?;
    let before = world.drive.commits().len();
    answer_moves(&world)?;
    answered_done(&world, &made)?;
    let named: Vec<Event> = world
        .drive
        .commits()
        .into_iter()
        .skip(before)
        .flat_map(|(events, _)| events)
        .filter(|event| event.place() == Some(other_place.as_str()))
        .collect();
    ensure_eq!(
        named.len(),
        0,
        format!("the commits of the other place: {named:?}")
    );
    ensure_eq!(
        question(&world, &other, "wait/lost/code/")?.moves,
        words(&["retry", "drop"]),
        "the other place's question in the store, as asked"
    );
    Ok(())
}

/// question-moves' "A move in an attached drive's store": flume host does
/// the moves of each drive's store, in order of the drive's id, each
/// naming the host's id for that drive, as its attachment names it.
fn a_move_in_an_attached_drives_store(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_attached_drives(&["drv-a"]);
    let attached = world.drives.open("drv-a");
    let named = Launch {
        drive: Some("drv-a".into()),
        ..launch("fix", "one", Some("x"))
    };
    launched(&world.engine.launch(&named))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    world
        .terminal
        .kill(&World::identity("fix", "one", "code", 1));
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "the code stage"
    );
    let hosts = |drive: &str| (drive == "drv-a").then_some("hst-a");
    let place = store_id(&world, &id)?;
    let stored = attached
        .place(&place)?
        .ok_or_else(|| format!("drv-a's store holds no place {place}"))?;
    let asked = stored
        .questions
        .iter()
        .find(|question| question.key.starts_with("wait/lost/code/"))
        .ok_or("drv-a's store holds no question of the lost stage")?;
    let made = MoveFacts {
        id: "019ad3b0-1a00-7b11-8c22-3d44e55f60a1".into(),
        place: place.clone(),
        question: asked.id.clone(),
        r#move: "drop".into(),
        words: None,
        by: MEMBER.into(),
        made_at: "2026-11-30T09:30:00Z".into(),
        answer: None,
        answers: None,
        picked: None,
        said: vec![],
    };
    attached.commit(&[stored.made_event(&made)])?;
    for drive in world.drives.drives()? {
        let done = world.engine.answer_moves(&drive, hosts(&drive))?;
        ensure!(
            done.refused.is_empty(),
            "{drive} refused: {:?}",
            done.refused
        );
    }
    let after = attached
        .place(&place)?
        .ok_or_else(|| format!("drv-a's store holds no place {place}"))?;
    let answer = after
        .move_of(&made.id)
        .and_then(|made| made.answer.clone())
        .ok_or("drv-a's store holds no answer of the move")?;
    ensure_eq!(
        (answer.done, answer.host.as_deref()),
        (true, Some("hst-a")),
        "the move's answer"
    );
    ensure_eq!(
        after.ended.map(|ended| ended.outcome),
        Some("dropped".to_string()),
        "the place's end in drv-a's store"
    );
    ensure!(
        world
            .drive
            .events()
            .iter()
            .all(|event| event.place() != Some(place.as_str())),
        "local's store holds an event of the place {place}"
    );
    Ok(())
}
