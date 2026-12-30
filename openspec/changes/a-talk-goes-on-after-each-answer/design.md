# Design

## Context

- `claims_origin` of a place, `elaboration:<repository>/<place>`, is the one name by which flume reads a round (`round.rs`, `talk_round.rs`), withdraws drafts (`drafts.rs`) and finds the place of a sent note (`notes.rs`). `PlaceLaunched.claims_origin` holds it.
- `round_accepted` ends the stage, `round_dropped` drops the place, and `talk_round.rs` tells a talk of a send back alone.
- `finish_with` ends a talk by `CallerAsk::Finish`, and `finish_asking` ends one that waits on its question. Both refuse where versions wait, and the second refuses a stage that delivers claims.
- Nothing tells flume that an elaboration was closed. `merge_requests.rs` is the pattern of a request that the broker writes in flume's store by a launch, and that the host which holds the place does once.

### The forms

The set that this tree pins, `8636a05e1e55`, holds them.

| Part | The form |
|---|---|
| The elaboration of an offered launch, and the one computer that may take it (decision 1) | `LaunchOffered.elaboration`, `.host` |
| The elaboration that a place keeps (1) | `PlaceLaunched.elaboration` |
| Hearing a close (5) | `ElaborationCloseRequested`: `launch_id`, `runs_later_stages`, `boom_entry`, `requested_by`, `at` |
| The close as flume decides by it (6, 7, 9, 10) | `FinishRequested.close`: `runs_later_stages` and `boom_entry`, or null for a finish that is no close |
| The launch that a sent note makes (10) | the text of `launch_id` of an elaboration, in Rollway's store |
| Asking back (11) | `QuestionAskedBack`, and the move `ask` |
| A set that is asked again (11) | `set.replies` and `set.follows` |
| A member's move (13) | `v10.MoveMade`, answered by `v1.MoveAnswered` |
| A member's message (14) | `MemberMessageSent`, answered by `MemberMessageAnswered` |

No part waits on another tool's release. A boom that takes `--correlation` on `propose`, `supersede` and `wait` gives the id of each noted version in `boom sends` (`a-version-carries-the-correlation-id-of-the-place-that-proposed-it@a99220c79976`). The pinned 0.51.0 does not. flume asks the boom that it runs which it is, and works with both (2). The pin in `devenv.nix` moves with the release of Boom, as a unit of its own.

### Rules

`an-elaboration-stays-open-until-it-is-closed@8d209592d9d0`, `a-stage-that-proposes-waits-on-the-persons-round-in-boom@1c9566b715d7`, `flume-reads-a-proposing-stages-round-at-each-settle-through-its-claims-seam@3370e8ef4e00`, `flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work@a94f4336ad27`, `a-conversation-ends-only-on-its-callers-finish@dad12e4ee889`, `a-version-carries-the-correlation-id-of-the-place-that-proposed-it@a99220c79976`, `rollway-keeps-each-elaborations-life-and-the-place-that-runs-it@caa33267999f`, `an-elaborations-talk-hibernates-once-idle-past-its-prompt-caches-lifetime@767cfdf427e2`, `a-stages-end-takes-the-policy-auto-or-manual@bab5f81d1e6c`, `a-question-has-one-form-in-each-store-and-on-each-page@832a77bd13e6`, `a-message-reaches-its-agent-or-waits-and-never-answers-its-question@9a1789bc996d`, `each-tool-keeps-its-own-store-for-each-drive@5cf2eaaa1a5a`, `each-event-of-a-place-holds-its-own-facts@d1727949994d`, and by name `an-act-is-done-only-after-its-event-is-committed`, `every-act-of-flume-is-safe-to-repeat`, `code-outside-a-profile-names-no-tool`, `the-author-of-a-proposal-withdraws-it`, `a-tool-builds-each-schema-only-from-its-pinned-set`, `a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done@41addb3e7fe9`, `a-lease-replaced-drops-its-old-place@8cfe175a2dd5`, `an-open-elaboration-stays-with-its-computer@afc3e466d03b`.

## Goals / Non-Goals

**Goals:**

- One name for a place's claims, which outlives the place.
- A close is done once, whole, after a restart too, and where the claim store cannot be read.
- flume decides by its own events, so a drive with no cloud works the same way.
- A place that no elaboration started ends by its round as it does today.

**Non-Goals:**

- Deciding that an elaboration is closed, also one that closes by its kind. Rollway does (rule 8d209592d9d0, point 6).
- Writing `ElaborationCloseRequested`. The cloud's broker does, from Rollway's `ElaborationEnded`.
- `PlaceLaunched.closes_itself` as a kind says it. The key is a field of weir's kind format, which weir's unit adds. flume writes false until its pin of weir reads the key.
- What the broker, Rollway and Millpond write or judge: `ElaborationAnswered`, `ElaborationEnded`, `ElaborationSignalsRead`, `IntentOwnerSet`, `BatchPassed.attaches`, and which computer an offer names.
- `size` in a sealed line of the socket. It is the terminal's, and belongs to no talk that goes on.
- Checking the signature of a move. The store's own method does, and flume does the move from its event.

## Decisions

1. **A launch names its elaboration.** `Launch` and `PlaceRecord` gain `elaboration`, an id or none, from the offer's field or `flume launch --elaboration <id>`. A tool that starts elaborations with no cloud uses the option. `PlaceLaunched.elaboration` holds it, and `homes.rs` gets its row.
2. **`claims_origin` holds the one id.** At the launch it is the elaboration's id, else the id of an earlier place that this one follows for its notes, else the place's own id in flume's store. Every reader of it stays as it is. The claims seam gains `serves(repository, drive)`, which refuses a repository that the store does not know, and `variables(id)`, which gives the variables of an agent's environment, and none where the store takes no id. So the core never writes `BOOM_CORRELATION`. The seam's `origin(repository, drive, id)` makes the name by which a store that takes no id finds a version, `elaboration:<repository>/<id>`, from the id alone. So nothing beside the id is kept, and all places of one elaboration share it. Each agent of a place that keeps an id gets it, since any agent can propose. No layer's table can set it.
   - What boom can do is asked and never read from its version: `boom wait --help` once for each build of boom. A round is read by the id where boom takes it, and by the origin always, so a place goes on when its boom is updated under it.
   - A place that an earlier flume launched keeps its `elaboration:<repository>/<place>` in `claims_origin`, which is told from an id by its form. Its id is then its elaboration's or its own.
   - Not taken: a second field beside `claims_origin`. Two names of one thing part from each other.
3. **An answer ends the round alone.** `round.rs` asks one function, `ends_by_its_round(held)`: true where the place names no elaboration, and where its elaboration is closed. Where it is false, an accept or a drop records the round as taken and leaves the stage as it stands, asleep with its session kept. The agent goes on at the next message. A stage of claims that took a round and then goes quiet with nothing new is idle, and does not end short: it answered a message. One that never proposed still ends short.
4. **The agent hears of an answer with its next words.** `talk-round.json` holds the acts that the agent was not told of. The next words recorded for it, a message, a send back, a note or an answer to its question, begin with them, and the same write takes them out. Nobody is woken for an accept.
   - Not taken: a message for each accept. It would wake an agent that has nothing to do, and cost a session's whole context.
5. **A close comes as a request in flume's own store.** `close_requests.rs` of the core does the requests as `merge_requests.rs` does those to merge: flume host's lead reads the open ones of each store that it serves at its start, once a minute, and at each wake of its store's wait. So one that came while the computer was off is done at the start. A request is over for this host once the place of its launch holds a finish. It names a launch and never an elaboration, so a late one closes no newer place. A launch that a request names is neither taken nor launched. Where its place is still being made, the request waits until the place stands, and no agent starts in it.
   - Not taken: reading Rollway's store. It would need a seam, a profile and a resident of Rollway's, for a fact that flume decides by.
6. **A finish alone closes nothing.** `flume finish` of an elaboration's place is refused, since the end of a place ends no elaboration, and it names the way: close it on its page, or with Rollway's command. That command, on a drive with no cloud, gives flume the two facts of the close, `--later-stages run` or `skip`, and `--boom-entry <number>`, with `--by <name>` for who closed it. The two stand together or not at all. A finish that has them does what a request does, and the place's own event says so: a place is closed once it holds a `FinishRequested` whose `close` is not null. On a place of no elaboration they are refused, and a finish there does what it does today, so a stage of claims refuses it.
   - Not taken: a finish that takes the two facts from flume itself, as that all later stages run. Rollway would still hold the elaboration as open, and a sent note would have no entry to be held against.
7. **The first close counts.** The request and the finish of a caller can come together. The place's own turn takes one, and the other changes nothing. The finish holds `runs_later_stages` and `boom_entry`, and every later step reads them there.
8. **A close is a finish that flume asks itself.** For a request it records `CallerAsk::Finish`, forced, by the request's member or by nobody, with the request as its cause. Forced, since the page said what the press does and nothing can refuse it. It goes through `finish_with` with two differences: waiting versions and a stage of claims do not refuse it. The order is: the finish and the stage's end in one write, which ends an open question under its id with no answer; the agent's end; the withdrawals; the next stage.
   - A later stage that talks or delivers claims is passed over: it reads finished with no start, since nobody is there to answer it. Both formats of a kind take it as a finish, and status names each stage that was passed over. The other stages run in their order, and the place lands or is done as its kind says.
   - The withdrawals are `drafts_owed`, with the reason "its elaboration was closed". What the store did not take is owed: the place is kept and each settle asks again. The next stage does not wait for it.
   - Acts that the agent was not told of go with the talk.
   - Each step reads the held state first, so a settle after a restart goes on at the step that is left.
9. **A close that runs no later stage.** Where the finish says so, as after an intent that was canceled or rejected, the place ends as a drop does once its agent ended, with words that name the close. flume asks no tool how an intent ended.
   - A place with uncommitted work goes the way of a replaced lease: its end is written, the worktree stays, and status names the files.
10. **A send goes to the elaboration.** `owed_by` groups by the id that each noted version carries.
    - Where a live place of the id stands on this host and is not closed, the notes are one message at its agent's address, under the key `notes-<entry>`. This holds for a place that no elaboration started too, since two places never run one id.
    - Else the kind is launched again as today, under the same id. For an elaboration this host does it only where the newest `PlaceLaunched` of the elaboration in the drive's store is a place that it made, and the send's entry is above the `boom_entry` of that place's close. No time is compared, since the clocks of two computers differ. So of two computers that ran it, the last one acts. Rollway judges the same send by the same two numbers. Its launch id is the published `launch_id` of `elaboration:<drive>:<elaboration>:send:<entry>`, by which Rollway records the start, and by which a second ask makes nothing.
    - Where a newer launch of the elaboration is offered and its place does not stand yet, the notes stay owed, and reach that place. Where it is open on another computer, they are that computer's.
    - The brief gains the words of the earlier place's launch and its questions with their answers, read from the drive's store. A place that a yes opens again, or that goes on from another computer, gets the same in its brief, since each launch that names an elaboration reads what the store holds of it.
    - The host's record of an origin stays in its form, and is keyed by the id. The elaboration, the launch and the questions come from the `PlaceLaunched` and question events of the drive's store. The kept launch is the one whose place has the kept name and base, and which this host took where it came by an offer.
11. **Asking back is an act of its own.** `flume retry <place> <stage> --ask-back --words "<words>" [--picked <JSON>]` writes `QuestionAskedBack`. It ends the question under its id, and the words resume the agent's session as a message does. The words say that nothing is answered, and give the question's id for `follows`. No `AnswerReceived` is written, so what the stage made counts from its last real ask. A set with `replies` or `follows` is refused where one stands without the other, or where `follows` names no question of the place that was asked back.
    - Not taken: `flume message`. It never touches a question, so the question would stay open.
12. **Status.** A place's line says that its elaboration is open and since when nothing of it works or waits, that it waits on the person, or that it was closed and by whom. It gives the acts that the agent was not told of, the withdrawals still owed, each stage that the close passed over, and the words of a read that could not run.
13. **flume does a `v10.MoveMade` whole.** It is read into the one list of moves beside version 1's, and answered by the same `v1.MoveAnswered`. An answer, a retry and a drop do what they do today. An `ask` runs decision 11 in the member's name. A question's `allowed_moves` holds `ask` only where an agent asked it, never where flume's own words ended the stage or where a decision or a wait stands.
    - An answer can hold steps, a failed step and files. flume holds them to the set, as the form's own words say, and writes them into the agent's text: each step as done or not, the failed one with what happened, and each file by its name, type and digest.
    - `said` goes to the agent after the answer or the ask, each with its signal. A move whose words no agent would get, a retry, a drop or an answer to a decision, is answered not done where `said` holds any, so they count as new again.
14. **A member's message reaches the agent.** flume host's lead does each `MemberMessageSent` with no answer, for the place of its launch that stands here. It checks the signature first: the statement's drive, launch and message, the digest of `said` and `words`, and a key that stands now for `by` in the computer's copy of the account's ledger, by the reader that a relay uses. It then records one message at the agent's address under the key `member-<message_id>`, and answers `done`. That wakes a sleeping agent, and answers no question.
    - Where the place has ended or was closed, or the signature does not hold, it answers not done, with why. Where the ledger or the place cannot be read, it answers nothing and asks again. A message for a place of another computer is left to that one, and one whose place does not stand yet waits for it.
15. **An elaboration that moves.** A lease of a newer number for a launch whose place stands here, open, is taken in that place's own id, and the place goes on under it with its session. Each later event of the place names the newer number, and no work of it is dropped or withdrawn. Until the take, the place starts nothing, as today past a lease.
    - Where the drive offers a later launch of the same elaboration, this computer's place of the earlier one is dropped, once it reads the offer. What waits in Boom is not withdrawn, since the elaboration goes on. A worktree with uncommitted work stays.
    - Not taken: the later launch as another try of the same work. A try goes on from the branch, and ends with the first landing. An elaboration lands many times.

## Risks / Trade-offs

- [A read of a round by two names costs two calls of boom] → each is short, and flume reads a round as its store changes.
- [A caller finishes a place of an elaboration by habit] → the refusal says where to close it, and nothing changes.
- [A send made in the moment of the close has a lower entry, and opens nothing] → flume's log names the send, and the page shows the elaboration closed.
- [The computer's copy of the account's keys cannot be read] → a member's message waits unanswered, its signals count as new, and the log says why.
- [A forced finish cuts an agent off in the middle of its work] → the page says so before the press, and uncommitted work stays in its worktree.
- [An agent waits long for the news of an accept] → it learns it at the next message, and reads Boom itself where it proposes again.
- [An agent asked back asks nothing again] → it goes quiet with no deliverable, and ends short as any stage does.

## Migration Plan

1. This flume is installed, with the boom that stands. A place that waits on its round goes on.
2. A boom that takes `--correlation` is installed when it is released. Each place goes on by both names.
3. To go back, install the earlier flume. Places launched since then are dropped first, as the earlier flume reads no round of theirs.
