# Design

## Context

The change `flume-host-does-each-live-control-the-cloud-asks` does five acts of a live control. Four of them, `pause`, `drain`, `resume` and `reprioritise`, keep to the claims that bind flume. The fifth, `move`, departs from `a-launch-fixes-what-its-place-runs@85e2be778812`, and the change proposed a new version of that claim to allow it. boomdrive-design ruled against the move: a launch fixes a place's stream, and the page sends no move. The design agent withdrew the new version and the move's decision, and proposed new versions of the three claims that the change proposed, which say how a move is answered:

- `flume-host-does-each-live-control-and-each-host-answers-it@ad9842561c3d`: the host that holds a place answers not done a control that moves the place's agent to another stream, names why, and changes nothing.
- `flume-host-does-each-live-control-once-and-its-record-decides-the-answer@2ae61f8460a3`: a move is no act, and flume host answers it not done, once, naming that the launch fixes a place's stream. A control that the act did not record is not done, with the reason.
- `a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place@b27be51eea9d`: the marks, as built.

This fix brings the code and the specs to those claims.

## Decisions

### A move is answered not done, by the host that holds the place

`answer_controls` takes a move as it takes each control of a place, up to the act: a move of a place the store does not hold is a stray; a move of a place whose work is over is answered not done by any host, as now; a move of a live place that this host holds no document of is left for the host that holds it. The host that holds the place answers it not done, its words naming the place, the stream asked, and the stream the launch fixed, and saying that the launch fixes a place's stream. It writes nothing, so the place's document holds no record of it. The answer is committed once, as each answer is, and a host never does a control answered for it again, so the move is answered once. Where the store refuses the answer, the next run answers it again with the same words, which the claim allows: a control answered not done, whose act recorded nothing, is done again at the next run.

The words name no other reason. A move to a stream the host does not run, or to one that drains, is refused for the same reason as any other move.

- Not taken: answering a move to the place's own stream done, since it changes nothing. A move is no act, and the claim answers every move not done.
- Not taken: leaving a move unanswered. The page shows a control as asked until flume answers it, and a move nobody answers would stand forever.

### What only the move needed goes

- `Engine::move_stream`, and `StreamFrom::Control` with the words that name it in a launch's refusal and in status's stream line. A held document of a version that wrote `control` was never written outside this bolt, which has not landed.
- The exception in `accounts.rs` that kept an intent's affinity off a stream that a live control gave its place.
- The `Places` fold's keeping of each move and its setting of a place's stream at a move's done answer; `PlaceFacts::stream`; `drive::facts_of_held`'s stream now; the conformance suite's clearing of it where status and the store are compared.
- The `places` table's `stream_now`, and the update that `LiveControlAnswered`'s materializer ran for a done move.

`done_controls` stays: a `reprioritise` records itself there. `ControlActFacts::Move` stays: version 1 of the schema holds the act, and flume host reads it to answer it.

### The proofs

- The engine scenario `a_move_is_answered_not_done` moves a running change of `work` to `personal` and does the controls twice: one answer not done, the words naming the launch's rule, the change still in `work`, its agent where it opened, `work` counting it, its document recording no control, and its next stage opening in `work`'s session.
- The engine scenario `a_live_controls_move_keeps_the_launchs_stream`: a place whose stream came from the host's word for its repository keeps it from there after a move, for its later stages.
- The seam scenario `a_control_and_its_answers` reads a move and its answer not done back through the controls, the place as launched throughout.
- `the_tables_give_what_the_events_mean` commits a move answered not done through the profile and the fold, which give the same places.
- `a_live_control_changes_no_place` in `crates/flume-events/tests/places.rs`: the fold of a launch, a move and an answer of it equals the fold of the launch alone.

## Risks

- A store that a host of this bolt wrote before the fix holds `stream_now`. LiveStore makes the `places` table again from its log where its columns differ, so the column goes at the next opening.
