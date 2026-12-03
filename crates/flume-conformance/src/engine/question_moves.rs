//! A member's moves on a place's questions, over the fakes: the moves each
//! question takes now, and flume host doing each move once through the act
//! that flume's own command runs, only while its question takes it, and
//! answering it once in the world's drive store
//! (a-members-move-on-a-places-question-is-an-event-in-flumes-store,
//! flume-host-does-a-members-move-once-while-its-question-takes-it,
//! each-wait-of-a-place-on-its-caller-is-one-question). Each scenario
//! cites the clauses of the waits it holds.

use super::caller_waits::stall_and_settle;
use super::drive_store::{agreeing, facts_of_status};
use super::settling::{fix_begun, write_change};
use super::world::{launch, launched, World};
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answering, MovesDone, Retry};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "question moves: a stop-short the place waits on takes answer, retry, hold and drop",
            cites: &["42", "130"],
            run: a_stop_short_waited_on,
        },
        Scenario {
            name: "question moves: a statechart decision the place waits on takes answer, hold and drop",
            cites: &["176", "130"],
            run: a_decision,
        },
        Scenario {
            name: "question moves: a lost agent's question takes retry, hold and drop",
            cites: &["45", "130"],
            run: a_lost_agent,
        },
        Scenario {
            name: "question moves: a stage held at the launch takes retry and drop",
            cites: &["47", "130"],
            run: a_stage_on_hold,
        },
        Scenario {
            name: "question moves: the delivered last stage of a kind that does not land takes hold and drop",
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
            name: "question moves: a retry with words and a hold with none are answered not done, naming the move and what it takes, and nothing is started or held",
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
            name: "question moves: a member's retry of a lost stage starts its run 2 as flume retry does, and is answered done",
            cites: &["45", "49"],
            run: a_members_retry_of_a_lost_stage,
        },
        Scenario {
            name: "question moves: a member's hold holds the waiting move with its words, the place is not stalled, and it is answered done",
            cites: &["47", "130"],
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
            name: "question moves: the question's moves are committed before the move's answer",
            cites: &["102", "103"],
            run: the_questions_moves_before_the_answer,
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
            name: "question moves: a drop done while the store refuses its answer keeps the place's document whole past its tidy, until its answer is committed done",
            cites: &["52", "62", "63"],
            run: a_drops_record_outlives_its_tidy,
        },
    ]
}

/// The member every move of these scenarios is made by.
const MEMBER: &str = "member-7f3a";

const ASKED: &str = "Which base does this fix land on?";

fn words(moves: &[&str]) -> Vec<String> {
    moves.iter().map(|word| (*word).to_string()).collect()
}

/// The world's store brought into line, as each run of flume host's lead
/// does first.
fn keep(world: &World) -> Outcome {
    let kept = world.engine().keep_drive()?;
    ensure!(
        kept.refused.is_empty(),
        "the store refused: {:?}",
        kept.refused
    );
    Ok(())
}

/// The id of the place `id` in flume's store.
fn store_id(world: &World, id: &PlaceId) -> Result<String, String> {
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
fn question(world: &World, id: &PlaceId, key: &str) -> Result<QuestionFacts, String> {
    stored(world, id)?
        .questions
        .into_iter()
        .find(|question| question.key.starts_with(key))
        .ok_or_else(|| format!("the store holds no question {key}"))
}

/// Status and the store hold the place `id` alike, as the drive store's
/// agreement reads them.
fn agreeing_with_status(world: &World, id: &PlaceId) -> Outcome {
    let place = store_id(world, id)?;
    let status = world.status(id)?;
    let status = facts_of_status(&status).ok_or("status gives the place no store id")?;
    let stored = stored(world, id)?;
    ensure_eq!(
        agreeing(&stored),
        agreeing(&status),
        format!("the store's place {place} and status's")
    );
    Ok(())
}

/// A member's move `made` with `words` on the question `asked` of the
/// store's place `place`, committed to the world's store as its sync would
/// bring it, under an id of `n`: its id.
fn make(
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
    };
    world.drive.commit(&[stored.made_event(&made)])?;
    Ok(id)
}

/// A member's move on the question of the place `id` whose key begins
/// with `key`: its id.
fn make_on(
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
fn answer_moves(world: &World) -> Result<MovesDone, String> {
    let done = world.engine.answer_moves(None)?;
    ensure!(
        done.refused.is_empty(),
        "the store refused: {:?}",
        done.refused
    );
    Ok(done)
}

/// The store's answer of the move `id`.
fn answer_of(world: &World, id: &str) -> Result<MoveAnswerFacts, String> {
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
fn answered_done(world: &World, id: &str) -> Outcome {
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
fn answered_not_done(world: &World, id: &str, naming: &[&str]) -> Outcome {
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
/// needing an answer, settled, and the store brought into line.
fn fix_asking(world: &World, name: &str) -> Result<PlaceId, String> {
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
    keep(world)?;
    Ok(id)
}

/// The key of the fix's code stage's first stop-short.
fn asking_key() -> EndKey {
    EndKey::Stage {
        stage: "code".into(),
        start: 1,
        state: StageState::EndedShort,
        answered: 0,
    }
}

/// The fix `name` begun, its code stage's agent lost, settled, and the
/// store brought into line.
fn fix_lost(world: &World, name: &str) -> Result<PlaceId, String> {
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
    keep(world)?;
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
        words(&["answer", "retry", "hold", "drop"]),
        "the stop-short's moves"
    );
    Ok(())
}

fn a_decision(_: &()) -> Outcome {
    let world = World::new();
    let id = super::statecharts::to_decision(&world)?;
    keep(&world)?;
    ensure_eq!(
        question(&world, &id, "main#1")?.moves,
        words(&["answer", "hold", "drop"]),
        "the decision's moves"
    );
    Ok(())
}

fn a_lost_agent(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    ensure_eq!(
        question(&world, &id, "wait/lost/code/")?.moves,
        words(&["retry", "hold", "drop"]),
        "the lost wait's moves"
    );
    Ok(())
}

fn a_stage_on_hold(_: &()) -> Outcome {
    let world = World::new();
    let mut launch = launch("change", "plan", Some("plan it"));
    launch.hold = vec!["code".into()];
    launch
        .hold_words
        .insert("code".into(), "waiting on the schema card".into());
    launched(&world.engine.launch(&launch))?;
    let id = World::id("change", "plan");
    world.settle(&id);
    write_change(&world, "plan");
    world.settle(&id);
    world.settle(&id);
    keep(&world)?;
    ensure_eq!(
        question(&world, &id, "wait/on_hold/code/")?.moves,
        words(&["retry", "drop"]),
        "the hold's moves"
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
    keep(&world)?;
    ensure_eq!(
        question(&world, &id, "wait/delivered/")?.moves,
        words(&["hold", "drop"]),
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
        },
    );
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    keep(&world)?;
    let asked = question(&world, &id, &asking_key().to_string())?;
    ensure!(asked.answer.is_some(), "the question holds no answer");
    ensure_eq!(
        asked.moves,
        Vec::<String>::new(),
        "the answered question's moves"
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
    let hold = make_on(&world, &id, "wait/lost/code/", "hold", None, 2)?;
    answer_moves(&world)?;
    answered_not_done(&world, &retry, &["retry", "takes no words"])?;
    answered_not_done(&world, &hold, &["hold", "takes words"])?;
    ensure_eq!(
        world.terminal.log.count("open"),
        opened,
        "agents opened by the moves"
    );
    let held = world.held(&id).ok_or("the place is gone")?;
    ensure!(held.holds.is_empty(), "a hold was put: {:?}", held.holds);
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
        },
    );
    let asked = QuestionFacts {
        key: "wait/lost/code/1764494400".into(),
        id: "019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91".into(),
        stage: Some("code".into()),
        words: Some("lost".into()),
        addressee: None,
        asked_at: "2026-11-30T09:20:00Z".into(),
        moves: words(&["retry", "hold", "drop"]),
        hold: None,
        answer: None,
    };
    elsewhere.questions = vec![asked.clone()];
    world
        .drive
        .commit(&[elsewhere.launched_event(), elsewhere.asked_event(&asked)])?;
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
    ensure_eq!(asked.moves, Vec::<String>::new(), "the question's moves");
    Ok(())
}

fn a_members_answer_to_a_decision(_: &()) -> Outcome {
    let world = World::new();
    let id = super::statecharts::to_decision(&world)?;
    keep(&world)?;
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
        question(&world, &id, "wait/lost/code/")?.moves,
        Vec::<String>::new(),
        "the lost wait's moves"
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
    answered_done(&world, &made)?;
    let held = world.held(&id).ok_or("the place is gone")?;
    let hold = held
        .holds
        .iter()
        .find(|hold| hold.on == HoldOn::Waiting)
        .ok_or("no hold on the waiting move")?;
    ensure_eq!(
        (hold.words.as_deref(), hold.by.as_deref()),
        (Some("on the person's desk"), Some(MEMBER)),
        "the hold's words and who held it"
    );
    // The store's question holds the hold, with who held it, and takes no
    // hold while it stands; status and the store agree.
    let asked = question(&world, &id, "wait/lost/code/")?;
    ensure_eq!(
        (
            asked.hold.as_ref().map(|hold| hold.words.as_str()),
            asked.hold.as_ref().and_then(|hold| hold.by.as_deref()),
            asked.moves,
        ),
        (
            Some("on the person's desk"),
            Some(MEMBER),
            vec!["retry".to_string(), "drop".to_string()]
        ),
        "the store's question of the held wait"
    );
    agreeing_with_status(&world, &id)?;
    stall_and_settle(&world, &id);
    ensure!(!world.status(&id)?.stalled, "the held place stalled");
    Ok(())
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
        .filter(|start| start.live)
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

fn the_questions_moves_before_the_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let made = make_on(&world, &id, "wait/lost/code/", "retry", None, 1)?;
    world.drive.log.clear();
    answer_moves(&world)?;
    answered_done(&world, &made)?;
    let commits = world.drive.log.of("commit");
    let asked = commits
        .iter()
        .position(|commit| commit.contains("v1.QuestionMovesChanged"))
        .ok_or("no question's moves changed")?;
    let answered = commits
        .iter()
        .position(|commit| commit.contains("v1.MoveAnswered"))
        .ok_or("no answer was committed")?;
    ensure!(
        asked < answered,
        "the answer was committed before the question's moves: {commits:?}"
    );
    Ok(())
}

fn a_move_read_again(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    make_on(&world, &id, "wait/lost/code/", "retry", None, 1)?;
    answer_moves(&world)?;
    let again = world.engine().answer_moves(None)?;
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

/// The moves a document of the place `id` records done.
fn recorded(world: &World, id: &PlaceId) -> Vec<String> {
    world
        .held(id)
        .map(|held| held.done_moves)
        .unwrap_or_default()
}

fn a_restart_before_the_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let made = make_on(&world, &id, "wait/lost/code/", "retry", None, 1)?;
    world
        .drive
        .refuse_holding("v1.MoveAnswered", Some("the disk is full"));
    let first = world.engine.answer_moves(None)?;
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
    let again = world.engine().answer_moves(None)?;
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
    let made = make_on(&world, &id, "wait/lost/code/", "drop", None, 1)?;
    world
        .drive
        .refuse_holding("v1.MoveAnswered", Some("the disk is full"));
    let first = world.engine.answer_moves(None)?;
    ensure_eq!(first.refused.len(), 1, "the answers the store refused");
    ensure_eq!(world.place.log.count("remove"), 1, "the worktree's removes");
    ensure_eq!(
        recorded(&world, &id),
        vec![made.clone()],
        "the document's record of the drop"
    );
    world.engine().settle(None);
    ensure!(
        world.held(&id).is_some(),
        "the document went with its record"
    );
    world.drive.refuse_holding("v1.MoveAnswered", None);
    let again = world.engine().answer_moves(None)?;
    ensure!(
        again.refused.is_empty(),
        "the store refused: {:?}",
        again.refused
    );
    answered_done(&world, &made)?;
    world.engine().settle(None);
    ensure!(
        world.held(&id).is_none(),
        "the document stands once its move is answered"
    );
    Ok(())
}
