# Design

## Context

- `claims_origin` of a place, `elaboration:<repository>/<place>`, is the one name by which flume reads a round (`round.rs`, `talk_round.rs`), withdraws drafts (`drafts.rs`) and finds the place of a sent note (`notes.rs`). `PlaceLaunched.claims_origin` holds it.
- `round_accepted` ends the stage, `round_dropped` drops the place, and `talk_round.rs` tells a talk of a send back alone.
- `finish_with` ends a talk by `CallerAsk::Finish`, and `finish_asking` ends one that waits on its question. Both refuse where versions wait, and the second refuses a stage that delivers claims.
- Nothing tells flume that an elaboration was closed. `merge_requests.rs` is the pattern of a request that the broker writes in flume's store by a launch, and that the host which holds the place does once.

### Which part needs a new form

| Part | What it needs | Where the form is |
|---|---|---|
| The elaboration of an offered launch (decision 1) | `LaunchOffered.elaboration` | the socket's and the store's version 10, in the publish that this change waits for |
| The elaboration that a place keeps (1) | `PlaceLaunched.elaboration` | flume's own store, version 10, in the same publish |
| Hearing a close (5, 6) | `ElaborationCloseRequested`: `launch`, `runs_later_stages`, `requested_by`, `at` | flume's own store, version 10, in the same publish |
| Whether the later stages run (7, 9) | `FinishRequested.runs_later_stages`, required | flume's own store, version 10, in the same publish |
| The launch that a sent note makes (10) | the text of `launch_id` of an elaboration | Rollway's store, in the same publish |
| Asking back (11) | `QuestionAskedBack` | flume's own store, version 10, in the same publish |
| A set that is asked again (11) | `set.replies` and `set.follows` | the questions' form, in the same publish |
| One id for a place's claims, and `BOOM_CORRELATION` (2) | no form: `PlaceLaunched.claims_origin` holds the id | |
| An answer that ends the round alone, and telling the agent (3, 4) | no form | |
| `flume finish` as the close of an elaboration's place (6) | only `runs_later_stages` | as above |
| Ending the talk and its question, the withdrawals, and passing over a later talk (8) | no form: `StageEnded` and `PlaceEnded` hold it | |
| A note that reaches an open place as a message (10) | no form | |
| What the host keeps of an origin (10) | no form: the origin's record as it is | |

One part waits on another tool's release besides. **Boom takes `--correlation`** on `propose`, `supersede` and `wait`, and gives the id of each noted version in `boom sends` (`a-version-carries-the-correlation-id-of-the-place-that-proposed-it@a99220c79976`). The pinned 0.51.0 does not. Decisions 2 and 10 need it.

### Rules

`an-elaboration-stays-open-until-it-is-closed@8d209592d9d0`, `a-stage-that-proposes-waits-on-the-persons-round-in-boom@1c9566b715d7`, `flume-reads-a-proposing-stages-round-at-each-settle-through-its-claims-seam@3370e8ef4e00`, `flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work@a94f4336ad27`, `a-conversation-ends-only-on-its-callers-finish@dad12e4ee889`, `a-version-carries-the-correlation-id-of-the-place-that-proposed-it@a99220c79976`, `rollway-keeps-each-elaborations-life-and-the-place-that-runs-it@caa33267999f`, `an-elaborations-talk-hibernates-once-idle-past-its-prompt-caches-lifetime@767cfdf427e2`, `a-stages-end-takes-the-policy-auto-or-manual@bab5f81d1e6c`, `a-question-has-one-form-in-each-store-and-on-each-page@832a77bd13e6`, `a-message-reaches-its-agent-or-waits-and-never-answers-its-question@9a1789bc996d`, `each-tool-keeps-its-own-store-for-each-drive@5cf2eaaa1a5a`, `each-event-of-a-place-holds-its-own-facts@d1727949994d`, and by name `an-act-is-done-only-after-its-event-is-committed`, `every-act-of-flume-is-safe-to-repeat`, `code-outside-a-profile-names-no-tool`, `the-author-of-a-proposal-withdraws-it`, `a-tool-builds-each-schema-only-from-its-pinned-set`.

One departure. `a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done@2338220fcef6` says that a round that ended dropped makes a place's work over. The two newer rules on elaborations leave an elaboration open there, so this holds only for a place that no elaboration started.

## Goals / Non-Goals

**Goals:**

- One name for a place's claims, which outlives the place.
- A close is done once, whole, after a restart too, and where the claim store cannot be read.
- flume decides by its own events, so a drive with no cloud works the same way.
- A place that no elaboration started ends by its round as it does today.

**Non-Goals:**

- Deciding that an elaboration is closed, also one that closes by its kind. Rollway does (rule 8d209592d9d0, point 6).
- Writing `ElaborationCloseRequested`. The cloud's broker does, from Rollway's `ElaborationEnded`.
- A member's move `ask` from a page. Its form comes with the unit that changes the broker, and flume host's reading of it goes with that unit. Decision 11 gives the act that the move will run.
- The other new fields of the questions' form, `shows`, `stakes`, `steps` and `files`. The unit that publishes the forms writes flume's copies of them.
- An open elaboration whose lease gets a newer number, or that a member moves to another computer (`a-lease-replaced-drops-its-old-place@8cfe175a2dd5`, `an-open-elaboration-stays-with-its-computer@afc3e466d03b`). That is the broker's offer and flume's take of it, and no answer of a person's.

## Decisions

1. **A launch names its elaboration.** `Launch` and `PlaceRecord` gain `elaboration`, an id or none, from the offer's field or `flume launch --elaboration <id>`. A tool that starts elaborations with no cloud uses the option. `PlaceLaunched.elaboration` holds it, and `homes.rs` gets its row.
2. **`claims_origin` holds the one id.** At the launch it is the elaboration's id, else the id of an earlier place that this one follows for its notes, else the place's own id in flume's store. Every reader of it stays as it is. The claims seam loses `origin`, which made the name, and gains `serves(repository, drive)`, which refuses a repository that the store does not know, and `variables(id)`, which gives the variables of an agent's environment. So the core never writes `BOOM_CORRELATION`. Each agent of a place that keeps an id gets it, since any agent can propose. No layer's table can set it.
   - Not taken: a second field beside `claims_origin`. Two names of one thing part from each other.
3. **An answer ends the round alone.** `round.rs` asks one function, `ends_by_its_round(held)`: true where the place names no elaboration, and where its elaboration is closed. Where it is false, an accept or a drop records the round as taken and leaves the stage as it stands, asleep with its session kept. The agent goes on at the next message. A stage of claims that took a round and then goes quiet with nothing new is idle, and does not end short: it answered a message. One that never proposed still ends short.
4. **The agent hears of an answer with its next words.** `talk-round.json` holds the acts that the agent was not told of. The next words recorded for it, a message, a send back, a note or an answer to its question, begin with them, and the same write takes them out. Nobody is woken for an accept.
   - Not taken: a message for each accept. It would wake an agent that has nothing to do, and cost a session's whole context.
5. **A close comes as a request in flume's own store.** `close_requests.rs` of the core does the requests as `merge_requests.rs` does those to merge: flume host's lead reads the open ones of each store that it serves at its start, once a minute, and at each wake of its store's wait. So one that came while the computer was off is done at the start. A request is over for this host once the place of its launch holds a finish. It names a launch and never an elaboration, so a late one closes no newer place. A launch that a request names is neither taken nor launched. Where its place is still being made, the request waits until the place stands, and no agent starts in it.
   - Not taken: reading Rollway's store. It would need a seam, a profile and a resident of Rollway's, for a fact that flume decides by.
6. **A finish of an elaboration's place is its close.** `flume finish` gains `--by <name>` and `--skip-later-stages`, the two facts that a request brings. A tool that keeps elaborations with no cloud closes one so. Unforced, it is refused while the agent works, as today. With one meaning for a finish there, the events of the place alone say that it is closed: it names an elaboration and holds a `FinishRequested`. On a place of no elaboration a finish does what it does today.
   - Not taken: an option that tells a close from another finish. The published event has no field for it, and a finished talk whose elaboration stays open would have nobody to answer.
7. **The first finish counts.** The request and the finish of a caller can come together. The place's own turn takes one, and the other changes nothing. The finish holds `runs_later_stages`, true where nobody said otherwise, and every later step reads it there.
8. **A close is a finish that flume asks itself.** For a request it records `CallerAsk::Finish`, forced, by the request's member or by nobody, with the request as its cause. Forced, since the page said what the press does and nothing can refuse it. It goes through `finish_with` with two differences: waiting versions and a stage of claims do not refuse it. The order is: the finish and the stage's end in one write, which ends an open question under its id with no answer; the agent's end; the withdrawals; the next stage.
   - A later stage that talks or delivers claims is passed over: it reads finished with no start, since nobody is there to answer it. Both formats of a kind take it as a finish. The other stages run in their order, and the place lands or is done as its kind says.
   - The withdrawals are `drafts_owed`, with the reason "its elaboration was closed". What the store did not take is owed: the place is kept and each settle asks again. The next stage does not wait for it.
   - Acts that the agent was not told of go with the talk.
   - Each step reads the held state first, so a settle after a restart goes on at the step that is left.
9. **A close that runs no later stage.** Where the finish says so, as after an intent that was canceled or rejected, the place ends as a drop does once its agent ended, with words that name the close. flume asks no tool how an intent ended.
   - A place with uncommitted work goes the way of a replaced lease: its end is written, the worktree stays, and status names the files.
10. **A send goes to the elaboration.** `owed_by` groups by the id that each noted version carries.
    - Where a live place of the id stands on this host and is not closed, the notes are one message at its agent's address, under the key `notes-<entry>`. This holds for a place that no elaboration started too, since two places never run one id.
    - Else the kind is launched again as today, under the same id. For an elaboration this host does it only where the newest `PlaceLaunched` of the elaboration in the drive's store is a place that it made, and the send was made after that place's finish. So of two computers that ran it, the last one acts. Rollway judges the same send by its entry in Boom's log and takes no start of an older one. Its launch id is the published `launch_id` of `elaboration:<drive>:<elaboration>:send:<entry>`, by which Rollway records the start, and by which a second ask makes nothing.
    - Where a newer launch of the elaboration is offered and its place does not stand yet, the notes stay owed, and reach that place. Where it is open on another computer, they are that computer's.
    - The brief gains the words of the earlier place's launch and its questions with their answers, read from the drive's store.
    - The host's record of an origin stays in its form, and is keyed by the id. The elaboration, the launch and the questions come from the `PlaceLaunched` and question events of the drive's store. The kept launch is the one whose place has the kept name and base, and which this host took where it came by an offer.
11. **Asking back is an act of its own.** `flume retry <place> <stage> --ask-back --words "<words>" [--picked <JSON>]` writes `QuestionAskedBack`. It ends the question under its id, and the words resume the agent's session as a message does. The words say that nothing is answered, and give the question's id for `follows`. No `AnswerReceived` is written, so what the stage made counts from its last real ask. A set with `replies` or `follows` is refused where one stands without the other, or where `follows` names no question of the place that was asked back.
    - Not taken: `flume message`. It never touches a question, so the question would stay open.
12. **Status.** A place's line says that its elaboration is open and since when nothing of it works or waits, that it waits on the person, or that it was closed and by whom. It gives the acts that the agent was not told of, the withdrawals still owed, and the words of a read that could not run.

## Risks / Trade-offs

- [A place that waits on its round as flume is updated has a name that the newer boom does not know] → its caller answers it before the update, or drops it and launches again. The guide on the update says so.
- [A finish by hand closes the place, and Rollway still holds the elaboration as open] → its next note or yes opens a new place under the same id. The command's help says so.
- [A send is held against the close by time, and a clock can be far behind] → at worst one place starts that Rollway takes no start of, or one note waits to be sent again. flume's log names the send.
- [A forced finish cuts an agent off in the middle of its work] → the page says so before the press, and uncommitted work stays in its worktree.
- [An agent waits long for the news of an accept] → it learns it at the next message, and reads Boom itself where it proposes again.
- [An agent asked back asks nothing again] → it goes quiet with no deliverable, and ends short as any stage does.

## Migration Plan

1. The forms are published, and this tree pins the set that holds them.
2. A boom that takes `--correlation` is released, and the tree pins it.
3. To go back, install the earlier flume. Places launched since then are dropped first, as the earlier flume reads no round of theirs.
