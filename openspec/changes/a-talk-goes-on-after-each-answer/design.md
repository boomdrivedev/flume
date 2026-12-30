# Design

## Context

- `claims_origin` of a place, `elaboration:<repository>/<place>`, is the one name by which flume reads a round (`round.rs`, `talk_round.rs`), withdraws drafts (`drafts.rs`) and finds the place of a sent note (`notes.rs`). `PlaceLaunched.claims_origin` holds it.
- `round_accepted` ends the stage, `round_dropped` drops the place, and `talk_round.rs` tells a talk of a send back alone.
- `finish_with` ends a talk by `CallerAsk::Finish`, and `finish_asking` ends one that waits on its question. Both refuse where versions wait, and the second refuses a stage that delivers claims.
- flume reads no store of the planning tool, and nothing tells it that an elaboration was closed.

### Which part needs a new form

| Part | What it needs | Where the form is |
|---|---|---|
| The elaboration of an offered launch (decision 1) | `LaunchOffered.elaboration` | the socket's and the store's version 10, in the publish that this change waits for |
| The elaboration that a place keeps (1) | `PlaceLaunched.elaboration` | flume's own store, version 10, in the same publish |
| Hearing a close (5, 6) | `ElaborationStarted`, `ElaborationEnded`, `IntentJoined`, `IntentLeft` | Rollway's store, version 1, in the same publish |
| Which send opened an elaboration again (10) | `ElaborationStarted.cause` of the type `send`, and the text of `launch_id` | Rollway's store, in the same publish |
| Asking back (11) | `QuestionAskedBack` | flume's own store, version 10, in the same publish |
| A set that is asked again (11) | `set.replies` and `set.follows` | the questions' form, in the same publish |
| One id for a place's claims, and `BOOM_CORRELATION` (2) | no form: `PlaceLaunched.claims_origin` holds the id | |
| An answer that ends the round alone, and telling the agent (3, 4) | no form | |
| What a close does once it is heard (7, 8, 9) | no form: `FinishRequested`, `StageEnded` and `PlaceEnded` hold it | |
| A note that reaches an open place as a message (10) | no form | |
| What the host keeps of an origin and of an elaboration (5, 10) | no form: the origin's record as it is, and a fold in memory | |

Two parts wait on another tool's release besides:

- **Boom takes `--correlation`** on `propose`, `supersede` and `wait`, and gives the id of each noted version in `boom sends` (`a-version-carries-the-correlation-id-of-the-place-that-proposed-it@a99220c79976`). The pinned 0.51.0 does not. Decisions 2 and 10 need it.
- **Rollway's resident serves its store** on the computer (`each-resident-serves-its-stores-to-a-caller-on-the-host@826b5d406c94`). It serves none today. Until it does, a read of an elaboration's life could not run: status says so, nothing of the place changes, and a caller ends a talk by `flume finish`.

### Rules

`an-elaboration-stays-open-until-it-is-closed@8d209592d9d0`, `a-stage-that-proposes-waits-on-the-persons-round-in-boom@1c9566b715d7`, `flume-reads-a-proposing-stages-round-at-each-settle-through-its-claims-seam@3370e8ef4e00`, `flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work@a94f4336ad27`, `a-conversation-ends-only-on-its-callers-finish@dad12e4ee889`, `a-version-carries-the-correlation-id-of-the-place-that-proposed-it@a99220c79976`, `rollway-keeps-each-elaborations-life-and-the-place-that-runs-it@caa33267999f`, `an-elaborations-talk-hibernates-once-idle-past-its-prompt-caches-lifetime@767cfdf427e2`, `a-stages-end-takes-the-policy-auto-or-manual@bab5f81d1e6c`, `a-question-has-one-form-in-each-store-and-on-each-page@832a77bd13e6`, `a-message-reaches-its-agent-or-waits-and-never-answers-its-question@9a1789bc996d`, `each-resident-serves-its-stores-to-a-caller-on-the-host@826b5d406c94`, `residents-ask-each-other-by-socket@1c25d836b9e1`, `residents-speak-json-lines-over-a-unix-socket@e206fd1f4f9f`, `each-tool-keeps-its-own-store-for-each-drive@5cf2eaaa1a5a`, and by name `news-from-outside-wakes-a-tool-and-decides-nothing`, `every-act-of-flume-is-safe-to-repeat`, `code-outside-a-profile-names-no-tool`, `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`, `the-author-of-a-proposal-withdraws-it`, `a-tool-builds-each-schema-only-from-its-pinned-set`, `each-event-of-a-place-holds-its-own-facts`.

One departure. `a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done@2338220fcef6` says that a round that ended dropped makes a place's work over. The two newer rules on elaborations leave an elaboration open there, so this holds only for a place that no elaboration started.

## Goals / Non-Goals

**Goals:**

- One name for a place's claims, which outlives the place.
- A close is done once, whole, after a restart too, and where a store cannot be read.
- A place that no elaboration started ends by its round as it does today.

**Non-Goals:**

- Deciding that an elaboration is closed, also one that closes by its kind. Rollway does (rule 8d209592d9d0, point 6).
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
5. **A new seam, `elaborations`.** `[host] elaborations = "rollway"` of the managed layer binds it, as `inbox` and `fetcher` are bound. With none, a place of an elaboration still runs, and status says that no close is heard. `lives(drive, after)` gives the facts of each elaboration's events after a position, with the last number; `follow(drive, wake)` calls back as an event enters the store. The core folds the facts of each drive in memory, with the number that it read to, and each settle of a place that names an elaboration reads on from there. A process that starts reads from the first event. Nothing of it is written, so the host's store needs no form: what flume does of a close is recorded in the place itself, once, and a second reading of the same close finds it done. The fold holds every elaboration of the drive, since a place can come after the events that name its intents. A read that could not run keeps its words and changes nothing.
   - Not taken: a key of a repository's `[profiles]`. An elaboration is a drive's and no repository's, and the published form of a place's binding holds four seams and no other.
   - Not taken: refusing the launch where none is bound. The elaboration would come back refused on each host that was not set up yet, and its talk works without it.
   - Not taken: the claims seam. Boom keeps no elaboration.
   - Not taken: a frame of the cloud's socket. A drive with no cloud closes elaborations too.
6. **The `rollway` profile asks Rollway's resident on its socket**, by weir's `after` and `subscribe` of the store `rollway_<drive>`, with weir's own types for the lines. It reads the events by Rust that weir generates from the pinned set. The path of the socket is the one that Rollway's release gives. The news wakes the places of that drive. Each is also read once a minute, for news that was lost.
7. **Which close is a place's.** An `ElaborationEnded` counts for a place where its `launch` is the place's own, or where it names no launch and came after the place's launch. So an older end never closes a place that opened the elaboration again, and a new yes never undoes a close that the place has not done yet: it brings a launch of its own.
8. **A close is a finish that flume asks itself.** It records `CallerAsk::Finish`, forced, by whoever closed the elaboration, with the end's number as its cause. Forced, since the page said what the press does and nothing can refuse it. It goes through `finish_with` with two differences: waiting versions and a stage of claims do not refuse it. The order is: the finish and the stage's end in one write, which ends an open question under its id with no answer; the agent's end; the withdrawals; the next stage.
   - A later stage that talks or delivers claims is passed over: it reads finished with no start, since nobody is there to answer it. Both formats of a kind take it as a finish. The other stages run in their order, and the place lands or is done as its kind says.
   - The withdrawals are `drafts_owed`, with the reason "its elaboration was closed". What the store did not take is owed: the place is kept and each settle asks again. The next stage does not wait for it.
   - Acts that the agent was not told of go with the talk.
   - Each step reads the held state first, so a settle after a restart goes on at the step that is left.
9. **A canceled intent.** `closed_by` with `intents` does not say whether an intent was done or canceled, so flume asks Boom. The place's facts give the intents that the elaboration covers. The claims seam's `intent` gains the acts that ended it, each with its entry. The newest such act at or before the close's `boom_entry` decides: canceled or rejected, no stage runs and the place ends as a drop does; done, the stages run. An intent that left since it was rejected counts as canceled. Until Boom reads, the agent is ended, the versions are withdrawn, and the place waits with the words in status.
   - A place with uncommitted work goes the way of a replaced lease: its end is written, the worktree stays, and status names the files.
10. **A send goes to the elaboration.** `owed_by` groups by the id that each noted version carries.
    - Where a live place of the id stands on this host and is not closed, the notes are one message at its agent's address, under the key `notes-<entry>`. This holds for a place that no elaboration started too, since two places never run one id.
    - Else the kind is launched again as today, under the same id. For an elaboration this host does it only where the last end names the launch that it kept, and the send's entry is after that end's `boom_entry`. So of two computers that ran it, the last one acts. Its launch id is the published `launch_id` of `elaboration:<drive>:<elaboration>:send:<entry>`, by which Rollway records the start, and by which a second ask makes nothing.
    - Where the elaboration was opened again and its place does not stand yet, the notes stay owed, and reach that place. Where it is open on another computer, they are that computer's.
    - The brief gains the words of the earlier place's launch and its questions with their answers, read from the drive's store.
    - The host's record of an origin stays in its form, and is keyed by the id. The elaboration, the launch and the questions come from the `PlaceLaunched` and question events of the drive's store. The kept launch is the one whose place has the kept name and base, and which this host took where it came by an offer.
11. **Asking back is an act of its own.** `flume retry <place> <stage> --ask-back --words "<words>" [--picked <JSON>]` writes `QuestionAskedBack`. It ends the question under its id, and the words resume the agent's session as a message does. The words say that nothing is answered, and give the question's id for `follows`. No `AnswerReceived` is written, so what the stage made counts from its last real ask. A set with `replies` or `follows` is refused where one stands without the other, or where `follows` names no question of the place that was asked back.
    - Not taken: `flume message`. It never touches a question, so the question would stay open.
12. **Status.** A place's line says that its elaboration is open and since when nothing of it works or waits, that it waits on the person, or that it was closed and by whom. It gives the acts that the agent was not told of, the withdrawals still owed, and the words of a read that could not run.

## Risks / Trade-offs

- [A place that waits on its round as flume is updated has a name that the newer boom does not know] → its caller answers it before the update, or drops it and launches again. The guide on the update says so.
- [A host binds no `elaborations`, or Rollway's resident serves nothing yet, so no close is heard] → status says so on each such place, and `flume finish` ends the talk.
- [A forced finish cuts an agent off in the middle of its work] → the page says so before the press, and uncommitted work stays in its worktree.
- [An agent waits long for the news of an accept] → it learns it at the next message, and reads Boom itself where it proposes again.
- [A flume host that starts reads Rollway's store of the drive from its first event] → once for each drive, and each elaboration is a few ids and numbers in memory.
- [An agent asked back asks nothing again] → it goes quiet with no deliverable, and ends short as any stage does.

## Migration Plan

1. The forms are published, and this tree pins the set that holds them.
2. A boom that takes `--correlation` is released, and the tree pins it.
3. Each host that runs elaborations gives `[host] elaborations = "rollway"`, in the deployment that installs this flume, since an older one does not know the key.
4. To go back, install the earlier flume and take the line out. Places launched since then are dropped first, as the earlier flume reads no round of theirs.
