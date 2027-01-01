# Design

## Context

`proposal.md` says why. What stands today, at `8d468ef840`:

- One function decides each change of a place, on the state that is the fold of its events (`crates/flume-core/src/machine/`). A caller's request is one type of `machine/asks/requests.rs`; `SetPriority` is the model for a new one.
- A message is a delivery at the address of the place's agent. The agent gets a notice, reads its inbox and confirms (`message.rs`, `batch.rs`, `deliveries.rs`). A start's prompt carries what is unconfirmed. A delivery holds at most 12000 characters of words.
- Every place has one address. A stage of a statechart kind can run several agents, and a notice goes to the first live one alone (`tell_place`, `live_start`).
- A place is submitted by `Engine::submit`, whose claim is one decision, `SubmissionClaimed` (`machine/asks/merges.rs`). `SubmissionHeld.waiting` holds the words of a submission that waits on its caller, and `SubmissionBlocked` records them.
- In a statechart kind, as `change` is, a session whose stage's entry is over is never retried (`chart::over`, `chart::works`). After the run's end no entry works, so no retry reaches an agent.
- flume host sends `v10.Terminals` once on a connection where the cloud named version 10 in `v4.Spoken`. The cloud closes a socket with `1008` at a message whose name it does not know, and flume host then opens none for that account until its `host.toml` is written again or flume host starts again.
- Nothing of an amendment exists. The published forms are in version 10 of the store and of the socket at `71788b416dba`.

The claims that this rests on:

| Claim | What it asks here |
|---|---|
| `a-changed-claim-reaches-work-in-flight-as-an-amendment@a46d5061b2e4` | What an amendment holds, that the drive checks it before Flume gets it, and that a person can give one of their own |
| `an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session@fdd50c0e9a80` | The whole behavior in a place |
| `a-launch-fixes-what-its-place-runs@b2039bb75181` | The input, the brief and the settings stay as launched |
| `a-message-reaches-its-agent-or-waits-and-never-answers-its-question@9a1789bc996d` | No question is answered and no stage moved by one |
| `each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice@e83ce2b78f33` | The agent's confirm is the receipt; flume reads no transcript for it |
| `an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order@5270fd794471` | What differs between places comes last, in the prompt |
| `the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it@b9d4bdbf4131`, `each-event-of-a-place-holds-its-own-facts@d1727949994d` | An amendment is events and a fold, and no file of its own |
| `each-wait-names-whom-or-what-it-waits-on@0976537a1238`, `a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes@6496b294475d` | Each wait below names its end |
| `flume-submits-a-landing-place-after-its-last-stage-and-holds-no-wait-on-the-verdict@ed93cb7517f1` | The submission, which gains one condition |
| `flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition@b3cb33b546ac` | Flume moves no region |
| `a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`, `each-tool-offers-only-schema-versions-the-cloud-speaks@1d0eeebff959` | The forms come from the pin, and an answer goes only where the cloud spoke version 10 |
| `every-act-of-flume-is-safe-to-repeat@ce357261788a`, `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`, `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields@3fa3e02b37a9`, `each-command-of-flume-asks-flume-host@8e86b6dc83af` | The answers and the command |

## Goals / Non-Goals

**Goals:**

- One record of an amendment, one keeping for its three ways in, one place that decides who gets it, and one check before the submission.
- The present message path carries it to a running agent. No second channel.

**Non-Goals:**

- To judge an amendment. The drive's broker, or Rollway where a drive has no cloud, checks its claims, `made_by`, its attempt, and that it follows the newest one. Flume checks only that the place keeps the one that it follows.
- To prove that an agent did what an amendment says. Flume knows who has it; the stage's deliverable and the checks judge the work.
- A new tool of the MCP server, or a control of the herdr plugin. Both show what status gives.

## Decisions

### 1. An amendment is two events and a list in the place's state

`HeldState` gains `amendments`, in the store's order. Each holds the published object whole, when it was kept, whether the work was queued then, and its receipts: run, way and time. `v10.AmendmentKept` adds one and `v10.AmendmentReceived` adds a receipt; a second one of a run changes nothing. `queued` is in no event: the fold works it out from the submission's state at the `AmendmentKept`. `HOMES` gets a row for each field.

*Not taken:* a file in the place's folder, as each fact of a place comes from its events; a message alone, as it reaches one agent.

### 2. One request, `Amend`, for the command and for the cloud

`Engine::amend(place, amendment)` checks the published form, looks for a secret and a path, then asks `Amend`, of the family of requests, with what it found. In this order:

1. The id is held: give the answer that it got, and write nothing. The first record of an id stands, whatever comes with it later.
2. The work is over: refuse, `landed` or `ended`.
3. A base place, a role's place, or a kind with no agent stage: not kept, `no_agent`.
4. Its words or its change hold a secret or a path: not kept, `secret_in_words`, `secret_in_change`, `path_in_words` or `path_in_change`. A secret in another field is `other`.
5. It follows an amendment that the place does not keep: not kept, `follows`.
6. Otherwise keep it, in the phase `Making` and in `Live`.

`queued` is true where a submission is being made or is open. An id asked again gets the `queued` of its keeping, since the answer to one id is one answer; status says where the work is now.

The claim says that no place that has not ended refuses an amendment because no agent runs. The three kinds of place in step 3 have no unit, or can never run an agent, so nothing there could take one.

`not_kept` is for a fault of the amendment itself, and is final for its id to who sent it. Flume writes nothing for one, and works its answer out anew each time. The answer is one word. The longer explanation, which names the field and never the value, goes to the log and to a person at the terminal.

A fault of the computer, such as a store that is behind or a full disk, is no answer of an amendment: `Engine::amend` gives its words apart.

A path of the computer is not kept, since the drive's store refuses such an event, and cleaned words would not be the unit's words.

### 3. The command has two forms

- `flume amend <place> --amendment <file>` reads one whole `unit_amendment`, from a file or, for `-`, from standard input, and keeps it unchanged, `made_by` and `follows` included. It takes none of the person's arguments beside it.
- `flume amend <place> --claim <claim> --replaces <claim> --change <words> <words>` is a person's own. `--claim` and `--replaces` repeat, in pairs by their order. Flume draws the id, unless `--id` gives it, writes `made_by` null, and has `follows` name the place's newest amendment, or null where it has none.

With `--json`, either prints the published `amendment_answer` alone, `{"answer":"kept","queued":…}` with exit 0, or `{"answer":"refused","reason":"landed"|"ended"}` or `{"answer":"not_kept","reason":…}` with exit 1, as every refusal of flume exits. What this form has no answer for, a place that flume does not hold or a store that is behind, is flume's own `refused` answer with exit 1. The two differ in their top key, `answer` or `refused`, so a caller never reads one as the other.

This departs from `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields` in one point: the object is the published form, which is closed, and not a form of flume's that gains fields. The reason is that Rollway reads one answer, whether the broker or the command gave it. Every other fact of an amendment is in status, which gains fields as the claim says.

flume host reads the file's words with the command, as it does for other files that a command names.

### 4. Who lacks it is worked out, never stored

A *session* here is one agent's conversation: a start and the starts that resume it. One function gives the amendments that a session lacks: those with no receipt of any start of the session. The message, the resume's prompt, the answer and status all ask that one function.

### 5. A running agent gets one message for each amendment

A settle's step, which `Engine::amend` also runs, records what the live agent lacks. It records only where the start has received its prompt, the place waits on no answer, no answer is being handed over and no hibernation began. The key is `message/<address>/amendment-<id>-<stage>-<start>`, the stage by its place in the kind and the start by its number, so a repeat records nothing. The sender is flume.

An amendment can hold 16000 characters beside its claims, and a delivery 12000. So the delivery's words name the amendment by its id, and flume's inbox gives it whole from the place's state, by the key: the new words, each claim with the version that it replaces, what to change, and that it answers no question.

`Engine::confirm` then asks for the receipt, by `message`. A settle asks for it again from the confirmed delivery, so that a stop between the two loses nothing. A confirm covers each earlier delivery, so one confirm of the second amendment is a receipt of both.

Several live agents share the place's address, and a confirm does not say which agent made it. So the messages of one run stand at a time, the message names the session, and `tell_place` posts to the run that the message is for. The next run's messages follow the confirm or the end of the run before.

*Not taken:* an address for each session, which changes what each agent's inbox is; one message of an amendment in parts, whose confirm would not say that all were read.

### 6. Each prompt ends with the amendments

One text, made in `prompt.rs`, gives a list of amendments, whole and in order, and says that the later one stands where two differ. It is added last, after `after_roles`:

- to a fresh start, with all of them. This covers the first agent that waited for room, since the prompt is filled when the start is made. `PromptOf`, which says whether a prompt that was read still stands, takes in the number of amendments, so one that comes between the read and the start is not lost;
- to a resume, with what the session lacks;
- to an answer typed to an agent kept open, with what it lacks.

The start records the ids that its prompt held. The receipt by `prompt` is asked in the write that records the prompt received, and in the one of a start that began late (`BegunAfter`). An answer's is asked in the write that records the answer received.

The batch gives an amendment's unconfirmed message as its key and its confirm, without the words.

### 7. An amendment resumes and answers nothing

What resumes a hibernating stage (`batch_pending`, `resume_by_delivery`) passes over keys of amendments. By decision 5 none is recorded while a stage sleeps or waits on an answer; the pass covers one that was unread when a forced hibernation began.

### 8. A delivered stage waits for its agent's confirm

`read_end` does not end a delivered and quiet agent while an amendment's message for its run is unconfirmed, until the stage's quiet limit after the message. The precedent is the stage that proposes, which already waits for `waited_at`. After the confirm the agent works, so the deliverable is read again at the new head.

This holds for every agent stage, and not only for the last. The agent that made the work is the best one to change it, and a statechart's next stage is not known before its tick.

It departs from `a-delivered-stage-ends-once-its-agent-is-quiet-and-the-next-stage-follows@1596a3f239e0` by that bounded wait alone. The amendment claim says that a running agent gets the amendment, and an agent that is ended as it is told of one does not. The wait names a time that a policy sets, as `each-wait-names-whom-or-what-it-waits-on` allows. No caller's word is needed.

### 9. The submission is checked in its claim, and so is an end of flume's own

`SubmissionClaimed` answers with a new refusal where an amendment has no receipt, for a due submission and for a retried one. That is the one write from which work is in the queue, so an amendment is either before it, and is checked, or after it, and is answered as queued. The two writes by which flume itself ends work as done, `NothingLeft` and `RunOver`, make the same check: work with nothing to land can still owe the change that an amendment asks for. A caller's own `done` or `drop` ends the work as today.

The submission stays due while an amendment holds it, and no field beside `waiting` says so: one function works the wait out from the receipts, as decision 4 works out who lacks an amendment. Where the kind's stages are done, no agent runs and the merge queue does not have the work, the place waits on its caller. The fold reads the same function, so no event is needed for this wait but the published one of a wait on a caller. A settle asks the merge queue for nothing while the wait stands.

Status then gives `Act::Retry` with the stage and a new `Waits::Amendment`. The stage is the newest that ran an agent, by its last start. An amendment that comes while a place waits on the retry of its submission changes that wait to this one.

### 10. A statechart run that ended takes one retry

For a simple kind the retry of a delivered stage works today. For a statechart kind it is refused, so status would name a command that fails.

`chart::over` lets one retry pass: the run is over, no agent is live, no submission is being made or open, an amendment has no receipt, and the session is the newest that ran an agent. The state keeps that session as taken up again, which the fold works out from the `RetryRequested` after the run's end. `chart::works` is true for it, so its start, its prompt and its end are read as any session's. Once it delivers, the run's end is read again: a kind that lands is submitted. The mark ends with the claim of the submission, or with a tick that moves a region.

No region moves, so Flume decides no transition. Where the session stops short, is lost or fails, the place waits on its caller by that session's own wait, and nothing is submitted.

`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one@de93cc00a47b` allows this one retry: a session of an ended entry starts no agent since it would work beside a later entry, and after the run's end there is none.

*Not taken:*

- To give the amendment to the kind as evidence, as a failed submission is. Each kind would need a new version, and the places that run today keep the old one.
- To report a failed submission that was never made. That is a false fact, and it counts against the kind's bound.
- To keep the last transition back until an agent has the amendment. It does not help one that comes after the run's end, as while a submission waits on its caller.

### 11. The cloud's amendment

`told_of` takes `v10.Amendment` and gives it to flume host's core, by the drive and the place's id in that drive's store. The answer, `v10.AmendmentAnswered`, goes back on the same connection. For a place that the host holds no more, the core reads that place in the drive's store: `kept` where the store has the id, `landed` where it landed, and `ended` where it ended in another way. It says `landed` or `ended` only where the store shows that end. A place whose work goes on in the store and that this host does not hold gets no answer, only a line: its work has not ended, and only the computer that holds it can say that it is kept. A place that the store does not know gets no answer and a line in the same way: this computer's copy of the store can be behind, and `ended` would be final for work that goes on.

A fault of the amendment itself is answered `not_kept` with its reason, and logged with the place, the id and the longer explanation. The amendments after it go on.

A fault of the computer gets no answer: a store that refuses the commit or cannot be read, a full disk, or an account whose attachment does not name the drive. Flume logs the place, the id and why, and the cloud sends the amendment again on a later connection.

### 12. flume host says by a message that it takes amendments

flume host sends `v10.Amendments` with `takes` true once on each connection, at the first `v4.Spoken` there that names 10, after `v10.Terminals` and under a new id, and before it answers any amendment there. The cloud sends `v10.Amendment` only to a host that sent it. It holds for every drive of the computer. This Flume always takes amendments, so `takes` never changes on a connection.

A cloud that names version 10 and does not know the message closes the socket with `1008`. flume host then does what it does at each such close: it says one line, and opens no socket for the account until its `host.toml` is written again or flume host starts again. Flume cannot tell such a cloud from a newer one before it sends, since both name the same versions. So the order of the deploys keeps it from happening, and a restart mends it.

*Not taken:* to say it by flume's version in `v5.Versions`. The broker would hold the number of the first version, and a Flume that no package names has none.

### 13. Status

Status of a place gains two lists, each in the order kept:

- `amendments`: each one the published `unit_amendment` whole and nothing else, so a reader of the published form reads it as it stands.
- `amendments_held`: for each, `amendment_id`, `kept_at`, `queued`, `agents` (stage, run, by, at) and, where that list is empty and the work is not over, `waits_for`.

Both stand for a place that landed or ended for as long as the host holds it. `flume store` gives the same `amendments` for each place, read from its events, so also for a place that was removed, for as long as its events are kept. Rollway tells by it a refused amendment from one that was taken there. A person's status prints one line for each amendment, with the first line of its words.

## Risks / Trade-offs

- [An agent of one session confirms the message of another in a stage of several] → One run's messages stand at a time and name their session. The other's prompt or message still follows if its run has no receipt.
- [A long list of amendments makes a prompt long, up to 16000 characters each] → Each is needed whole for the claim. The text says that the newest words stand.
- [The verify stage is the one retried after a change's run ended, and it may find work for the apply stage] → It stops short, and the place waits on its caller with its words. Flume moves no region.
- [Work is submitted since one agent has the amendment, and not the agent of the last stage] → Each agent that starts after it has it in its prompt, so the last one has it unless it was running, and then it got the message.
- [An amendment that a fault of the computer keeps out is sent again on each connection, and the cloud holds the place's later ones behind it] → The log names it each time, and it is taken once the fault is mended.
- [This Flume runs on a computer that serves a drive whose cloud names version 10 and does not read `v10.Amendments`] → That cloud closes the socket with `1008`, and the account has no socket. The log says so. The landing is held until each cloud reads it, and a restart of flume host mends it once the cloud is new.

## Migration Plan

1. The cloud of each drive is replaced by one that reads `v10.Amendments`. Ops hold this order, and the landing waits for it.
2. This change lands. Places that run go on: a place with no amendment folds, prompts and submits as before.
3. The cloud's broker sends amendments to the hosts that said that they take them, and Rollway writes them. Who reads comes before who writes.
4. To go back to a Flume without this change, no place may hold an amendment, since that Flume does not know the two events.
