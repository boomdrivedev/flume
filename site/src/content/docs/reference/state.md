---
title: State
description: What flume keeps on the host and where, the events of its stores and each place's own folder, what flume host keeps of the host itself, accounts among it, made.jsonl, and the fields of flume status --json and flume list --json.
sidebar:
  order: 3
---

flume keeps the state of its places on the host, outside every
repository's content, in two homes. Each fact of a place is an event in
one of flume's stores, and a place's state is what its events make, in
their order. What a place's agents need as files, and what their hooks
say, stands in the place's own folder, which goes when the place is
tidied. flume host alone opens the stores and writes a place's state,
and every other command asks it. Nobody edits a store or a file of
flume's by hand: a command of flume's makes each change.

Everything else a reader needs, a stage's deliverable, a change's
tasks, a submission's outcome, flume reads where it lives each time it
is asked, and keeps no copy between asks. The one exception is
OpenSpec's reading of whether a change's planning is complete. flume
keeps it in its cache, made once for the files that `openspec status`
reads.

## On the host

```
$XDG_STATE_HOME/flume/              ~/.local/state/flume by default
  flume.log                         a timed line per display hint or notice that did not go through
  host.lock                         held while flume host runs
  kinds-lock.lock                   held while flume kinds lock reads and writes a lock of kinds
  fetches/<id>                      a repository's fetches where flume's own fetcher makes them, with its lock beside it: for each remote, when the last fetch began and ended, and the words of a refusal
  places/<place>/                   the place's own folder
    messages/<id>.json              what a hook or a command's run says to flume host, one file each, until flume host takes it in
    made.jsonl                      what a stage's run made, a JSON line each
    params                          the launch's parameters, where it gave any
    talk-round.json                 what the place's open conversation last read of the person's rounds: the versions of the round that went on, and the last round that its stage took
    claude/<identity>/              the record of one agent's start, which flume host writes from the messages of its hooks
      own-settings.json             the agent's own settings as the layers resolved them and the key that lets flume's notices in, which --settings names
      started.json                  the started ack: session, transcript, its length at the first ack, the plugin's version, the revision of the binary that wrote it
      received                      the digests of the prompts the agent received
      asking.json                   the asking mark, while a question is open
      refused                       each act the guard refused
      last-words                    why the agent's last turn failed
      last-words-after              the length of the transcript when that turn failed
      failure.json                  the failed turn's error, its words and when the hook ran
      unsettled.json                the agent began otherwise than its start recorded: each variable by name, whether the program differed, its session and transcript
      inbox.json                    the address of the inbox the session last named, and when the hook ran, never the token beside it
      windows.json                  the usage windows Claude Code last reported in the session, and when flume hook usage took them
      ended                         the SessionEnd hook's mark, Claude Code's own record, which flume reads nothing of
    ran/<identity>/record.json      an agent's start's record, written before its terminal opens it, which `FLUME_RECORD` names and its acks compare it with: its program, its account's name, its mode, the session it resumes, and each variable by name with a digest keyed by the start's secret, never a value
    ran/<identity>/launched.json    flume's launcher's word of a start, a command's run or an agent's, written once: `at`, `matched`, `differed`, each variable that differed by name, `program`, whether the program differed, `pid`, the process it became, and `missing`, the program that was not found and where it was looked for
    printed/<identity>              a mark: this start's command was printed once
    printed/<identity>.lease        the start's lease, which flume ack leased holds while its command runs: renewed, until, renewals, then ended with its code
    herdr/<digest>/                 a start's pane shell, and the link putting its program first on PATH
  places/<id>/materials/<sha256>    a text that an event of the place names, by the place's id in the store
  places/host/materials/<sha256>    a text that an event of the store of the host names
  terminal/herdr/servers/<digest>.log  what a herdr server that flume started wrote to its standard error, by the digest of its session
  terminal/rex/<session>.sock       where the Rex server flume runs for a session listens, its state folder `<session>.state` beside it
  stores/flume_<drive>/             flume's store of a drive flume host serves, which it alone opens through weir-resident: flume_local, and one for each drive an attachment or a registered place names
  stores/flume_host/                flume's store of the host, which belongs to no drive, reads no host.toml and never syncs
    eventlog.db                     the store's events, kept by LiveStore's leader
    state<hash>.db                  the tables the events make
    leader.lock                     held while flume host has the store open
    client-id                       the store's client, made at its first opening
```

`<place>` is the place's location with its leading `/` dropped and
each `/` written `%`, one name per place. `<id>` is the place's id in
flume's store, 32 hexadecimal digits. A tidy removes the place's own
folder, `made.jsonl` with it, and its materials.

`stores/` holds flume's store of each drive flume host serves,
`flume_<drive>`, each with its events in the order flume made them and
the places they make. flume host serves the host's own drive, `local`,
each drive that an attachment of the host names, and each drive that a
place registered on the host names, and opens the store of each through
weir-resident in `stores/flume_<drive>/`, as each tool of the family
opens its store for a drive. weir-resident keeps each folder, its
leader's lock and its client id. It lets the lock go only once LiveStore
lets the store's files go. A place's events go to the store of its
drive, the one its launch named where an attachment of the host named
it, `local` otherwise.

Beside the stores of the drives, flume host keeps one store of the
host, `flume_host` in `stores/flume_host/`, which belongs to no drive.
It opens it through weir-resident as it opens a drive's store, with
`host` in the place of a drive's id and no attachment: it reads no
`host.toml`, has no sync backend and never syncs, and nothing of it
leaves the host. It holds what is so on this host alone. It says which
places stand here, at which path and in which drive
(`PlaceRegistered`, `PlaceUnregistered`). It holds each message to an
agent's address, a role's or a place's, what flume host read of an
agent, a screen or a process, flume's record of each agent, tab,
workspace and session that it made in a terminal, and
[what flume host keeps of the host](#what-flume-host-keeps-of-the-host). No list of
the host's drives holds it, and flume host serves no drive named
`host`, whose store would have that id.

### A place's state

A place's state is the fold of its events: those of its drive's store in
that store's order, then those of the store of the host, which say what
is so on this computer alone. There is no other record of it. Its
version is the count of its events.

flume host decides each change of a place in its turn. It reads the
place's state, decides the next one, and commits the events that make
it, so two commands that act on one place at once leave it as one or the
other would. A change that no event says is refused, naming the fact. Of
one change, flume host writes the materials first, then the events of the
store of the host, then those of the drive's store. A request, such as a
retry, a stop or a finish, is an event before anything is done of it.
What flume host reads again at each look, such as the merge queue's entry
of a submission, stands in its memory alone, and it reads it again after
a start.

An event holds short words. A long text, or one that only this computer
reads, is a material: a file named by the SHA-256 of its content, which
the event names. The kind the launch read, its settings, a start's file
and an agent's prompt are such. flume host writes each once, readable by
the host's user alone (mode `0600`), and checks it at each read. A place
whose material is missing or damaged is unreadable, and flume host says
so. It never takes the place as empty.

A tidy removes the place's worktree, its branch where its base holds the
work, its own folder and its materials, and then commits
`PlaceUnregistered`. While an end of the place stands pending, or a
member's move or a live control waits for its answer, its folder goes,
its materials stay, and it stays registered under `<place>@<time>`, with
the time of its tidy. The stores keep its events in either case.

### The messages of the hooks

A hook of an agent, and the wrapper of a command's run, open no store.
Each leaves what it says as a file in the place's `messages/`, whether or
not flume host answers, and tells flume host that it did. The file holds
the `agent`, the identity of its start, and what was `said`: a `hook`'s
word, or `exited` with the command's code. Its name is a UUID version 7,
so the messages stand in the order they were written. The file is
readable by the host's user alone, and is written beside its name and
then renamed.

flume host takes in the messages of a place before it settles the place
and before it answers for it, at its start too, and removes each once it
is taken in or is of a run that is over. A file that does not read as a
message stays, and `cannot_read` of the place names it, as it names one
that waits for the next look.

### The stores and the cloud

The store of `local` has no sync backend, and nothing of it leaves the
host. The store of a drive that an attachment names syncs with its
object in the cloud: flume host opens it with the first
`accounts/<account>/host.toml`, in the order of the accounts' ids, that
reads and names the drive, and its sync asks each token of the cloud at
that file's origin, signed by the host's key for that file. A
`host.toml` that does not read keeps a drive that no file that reads
names from opening, naming the file; the store of each other drive
opens and serves. A drive that no file names opens
with no backend. flume host reads the files again at each run of its
lead and at each ask that names a drive, and opens a store again, its
events kept, where they give it another file or another backend than it
opened with: a drive's sync stops once no `host.toml` names the drive,
and starts once one does, with no restart of flume host.

### What the store holds of a place

Each act that changes a place commits the events of its change, through
flume host, before the act goes on. A launch commits the place's
`PlaceLaunched` before it makes its worktree: its name, kind,
repository, branch, base, stream, priority and recipients, the id its
caller gave the launch, and when it was launched. A launch that makes no
place commits its `PlaceEnded`, with the `outcome` `refused`. A
drop or a done commits `dropped` or `done` before flume ends the place's
agent. A drop that has something to withdraw from the merge queue
commits that act, an `ExternalCallStarted` of the kind `withdraw`, before it asks,
and a submission that left the queue after the drop has its
`SubmissionEnded` after the `PlaceEnded`. A landing commits `landed`, with the commit that landed, and a
role's run that is done commits `done`, each when flume reads it. A
place of a kind that lands commits `done` too where flume would submit it
and it holds no change against its base. Each `PlaceEnded` gives when the
place ended, the launch's id, why it ended, and `head`, the head of the
branch that flume keeps, each null where there is none.

A start commits its run, `StageStarted`, before flume opens its agent:
its `run_id`, a UUID version 7, the stage's name, the run's number
within its stage, its account and stream, and whether it runs its kind's
command. `AgentOpened`, `AgentStarted`, `PromptSent` and `PromptReceived`
follow as each is so. `AgentStarted` gives `inbox`: whether an answer
reaches the agent's session with nothing typed in its terminal. A resume goes on with its run and
commits `SessionResumed`. An end of a run is a `StageEnded`: the run's id,
the end's number within its run, its `outcome`, its words and its head. A
run kept open for an answer ends once for each stop-short. Where the
store refuses a run, flume opens nothing: the stage stays as it stood,
its words kept, and the next settle starts it. Where the store refuses an
end, nothing changes, and the next settle reads the end again. A stuck
stage, a submission, a stall, a drop and a done make no end of a run, and
each has an event of its own.

A caller's change of a place's priority commits `PlacePriorityChanged`,
and a live control's move of the place `PlaceStreamChanged`. A stage that
waits for room commits `StageStartDelayed`, and `StageStartDelayEnded` once it
leaves the wait: it started, its place's work is over, or it left in
another way. A stage that waits again begins a new wait. Where the store
refuses any of them, flume changes nothing and gives the store's words.

[An amendment](/guides/callers-and-waits/#an-amendment-of-the-unit) of the
place's unit commits `AmendmentKept`, which holds it whole. Each agent
that has it commits `AmendmentReceived` once: the amendment's id, the
run's id, and `by`, `message` where the agent confirmed the amendment's
message, or `prompt` where the run's prompt or an answer carried it. flume
works out from these two who lacks an amendment, and stores it nowhere
else.

Of its submission a place's state holds how many it has had, the last
one's entry or pull request, its verdict and why the place waits on its
caller for it. Each earlier submission stays in the state until its end
is told. Of each stage the state holds the words that it was last sent
back with, which each fresh agent of it gets first, and what a retry gave
it that no agent has read: the question the last agent stopped with, and
the retry's words. Those go once a start of the stage began, or the stage
is sent back or run again from an earlier one.

flume builds its store's schema from the published schemas of the
Boomdrive cloud, their `stores/flume/`, at the commit that its release
pins, and its store speaks every version that the commit holds. flume
writes the events of a place in version 10, whose every event names its
place, the lease the place runs under, what caused it and when it
happened. A drive's store that does not speak version 10 takes no place.
A place's events stand whole in the table `place_events`, each in its
order. The moves of members and the offers of the cloud have the tables
`moves` and `offers`. The store of the host keeps each event of no place
in `own_events`. [`flume store`](/reference/commands/#flume-store) prints
what a store holds.

### Deliveries

Version 4 holds every delivery of an end, each hand-over of
it, each confirm and each name a recipient has confirmed under, as the
events `Delivery`, `Handover`, `Confirmation` and `Known`, each holding
the fields that weir's delivery form spells and no other, `format`
first, and none of them a number: a `Delivery` an end's or a message's
delivery, under its `key`, `<kind>--<name>/<token>/<end key>` or
`message/<address>/<token>`, to its `readers`, with its `message`, the
end's one line as the inbox gives it but the command that confirms it,
or the words sent, `recorded_at` and `expires_at`; a `Handover` one
hand-over of it to a `reader`, `by` `notice`, `wait`, `inbox`,
`session-start` or `message`, `at` a time; a `Confirmation` a reader's
confirm of a delivery by its `key`, `at` a time; and a `Known` a
`reader` that has confirmed under that name, with `known_at`. Times are
RFC 3339 in UTC. They go into the store's event log and into no table.

An end's delivery is an event of the store of its place's drive, in the
commit that records the end; where the store refuses it, nothing changes
and the next settle reads the end again. A message to an agent's address
is a delivery of the store of the host, in its sender's exact words. A
delivery that would carry a secret is refused in either store, naming the
field and never the value.

flume host reads, hands over and confirms only the deliveries its own
copy of a store committed, in the order it committed them. It reads each
from its commit and asks no cloud, so an end reaches its recipient with
the cloud away too. A delivery's number is its place in the store's
order. That order is settled up to the last event the cloud confirmed,
where the store has a backend, and up to the last event where it has
none. Past there, a number can still change, and flume finds a
recipient's position by the key of the delivery it confirmed, so an end
that is numbered again is not handed over twice.

A recipient holds one position in each store: none before its first
confirm there, then the newest delivery its confirms there name. A
delivery is owed to a recipient while it lies past that position, a
confirm moves the position forward to the delivery confirmed, so it
delivers each earlier one of that store owed to it too, and a hand-over
moves nothing. A reader the host names in [`[host]
readers_with_storage`](/reference/configuration/) keeps its own
position, reads the settled order alone, and flume holds none for it. The
store's log keeps every delivery event, and nothing is let go of.

A store that cannot be read gives no delivery: an end of a place of its
drive reads owed to each recipient with no key, nothing of it is handed
over or confirmed, and its tidied places are kept until it can be read
again. The claims of the hand-overs in flight, which keep two settles
from handing one delivery twice, are flume host's alone, in its memory,
and go with it.

### Launches the cloud offers

Version 10 holds a host's decline of a launch the cloud offers,
`LaunchDeclined`: the `launch`, the `lease`'s number, the `host`, its
`reason`, the first thing in the way, `repository`, `kind`, `stream`,
`blocked` or `room`, flume's `words` for why, from 1 to 1,000 characters,
and `at`. It names no place, and goes into the store's event log and into
no table. A host declines each offer it cannot take, once for each thing
in the way. flume also reads a decline of version 5, which calls the
reason its `lack` and has no `blocked`.

The cloud's planning offers each launch of a drive in the drive's store
by `LaunchOffered`: the `launch`, the `lease`'s number and its
`expires_at`, the repository's `owner/name`, the kind, the place's name,
its brief, base, stream, priority and intent, and whether its submission
is held. In version 7 it also holds the launch's `parameters`, text or
null, which flume keeps byte for byte for the kind's command stages and
never reads. In version 9 it holds no hold, and can hold the
`planned_work`, the unit or the bolt of the plan that the launch runs, and
`saved`, a saved commit to go on from. In version 10 it also names the
`elaboration` that the launch runs, or null, and the `host` that alone may
take it, or null. Another host neither takes nor declines such an offer.
It offers it again at the same number with a later expiry for each renewal
of a taken lease, and at the next number once a lease lapses.
flume host reads each launch's offers, takes and declines from its store's
log, of every writer, planning's and each host's, in the store's settled
order: those the cloud confirmed, where the store has a
backend, and every event of its log where it has none, so every host of
the drive reads one order. A lease's expiry is the newest offered at its
number, and flume commits no renewal of its own.

flume host decides the offers of each store whose drive a `host.toml`
names, as the host that file names, at each run of its lead and at each
change of the store's offers, takes and declines. An offer is open while
its number is its launch's newest, its expiry is after the host's clock,
and no settled take names it; an offer past its expiry, at an older
number, or that a take holds, is neither taken nor declined. An offer
that its version's schema refuses holds up no other launch: flume host
says it once in its log, and `flume status` gives it among the offers
that wait, until it expires or a later offer of its launch stands in for
it. Of an open
offer, flume host makes the launch's own resolution, writing nothing,
and the first thing in the way, in this order: `repository`, no bare
repository at `<clones>/<owner>/<name>/<name>.git` under the root
[`[host] clones`](/reference/configuration/) names, or none named;
`kind`, a kind flume cannot run there or an offer it cannot run as it is,
by its input, its name or a hold that it asks for; `stream`, a stream the
host does not declare or whose multiplexer flume does not carry;
`blocked`, something else in the way of a host that has the repository
and the kind, such as a branch or a change of the same name, a commit
that cannot be fetched or settings that cannot be read; and `room`, a
stage waiting for room in the stream, or its agents running not under
the host's bound and the stream's, which an offer of a kind that runs no
agent is never declined for. Where nothing is in the way, it takes the
offer by `LeaseTaken`: the `launch`, the `lease`'s number, a new
`place`'s id, its `host` and `at`, once for each number. Where something
is, it declines the offer by `LaunchDeclined`, once for each thing, and
takes it once nothing is in the way. flume fetches no saved commit yet,
so it declines an offer that names one, as `blocked`.

Where the host has the repository and the kind and something else is in
the way, such as a branch that already stands under the place's name,
the decline's `words` open with the cause: "a branch is in the way, and
the repository is here". They end with when flume host looks again:
about every 60 seconds, and at each change of the drive's offers. Once
nothing is in the way and the lease still stands, it takes the launch
with no new offer. So a branch that a person renames or removes frees
the launch within about a minute.

A failure that can pass by itself, such as a merge queue that cannot be
read, and an older place of the launch that still stands on the host,
only show in the log and in `flume status` at first. Once one of them
stood in the way for ten minutes, the host declines the offer for it, as
`blocked`.

A launch at a newer lease, and a later launch of the same planned work
under the same kind and name, goes on from the branch that this computer
kept of the earlier one, at its head. It waits while the earlier place
stands with files not committed, withdraws a submission that place left
open, and starts nothing where the earlier work landed. A branch that flume
kept of other planned work of the same drive under that name moves to
`<branch>--<launch>-<lease>`, named for the lease that left it, with every
commit; flume host's log gives its new name and its head. No other branch
is moved: the offer is declined naming the branch, and a later launch of the
same planned work is taken and ends `refused` with those words.

A take launches a place only once it is settled and the first take of
its number in the store's order, while its lease's expiry is after the
host's clock. A host whose take is not first launches nothing and
commits nothing more for that number, and a take settled past its expiry
waits for a renewal. The place takes the take's id, runs in the folder
`<clones>/<owner>/<name>`, in the offer's drive, with the offer's kind,
name, brief, base, stream, priority, intent, and
names no recipient: the drive's members answer its questions by moves in
the store, and its end reaches planning as its `PlaceEnded`. Its
`PlaceLaunched` names the lease, and so does each later event of it. A
launch from a won take that flume refuses before its `PlaceLaunched`
commits the place's `PlaceLaunched` and its `PlaceEnded` `refused` in one
commit, so no lease stays held by no place. Each decision reads the
store again, so a take launches its place once across a restart.

While its lease's expiry is at or before the host's clock, a place starts
no stage run and submits nothing, its running agent goes on, and flume
host says once for each expiry that it waits on its lease; a renewal at
its number lets it go on. An offer of its launch at a newer number drops
the place as `flume drop` does, its `PlaceEnded` `dropped` committed under
its own lease first.

The store keeps a place once it is tidied, its end with it. A
commit that repeats a fact the store holds takes nothing. One that
contradicts the store, or comes out of its turn, is refused, naming the
place or the run.

### Questions and members' moves

Each move that a place waits on its caller for is a question in the
store, `QuestionAsked`, by its key. A stop-short that needs an answer
has its end's key, `stage/<stage>/<start>/ended-short`, and a decision
of a statechart place its id, `<region>#<n>`. Any other wait has the key
`wait/<why>/<target>/<since>`: its reason as status writes it, the stage
it names or `submission`, and when flume first read it, in seconds. So a
lost agent is `wait/lost/code/1764494400`. A stall is its wait's
question, and asks none of its own. A question's words are the
stop-short's or the decision's. A stop-short that asked
[a set](/guides/callers-and-waits/#asking-a-set) has the set beside its
words, `question_set`, which the words say as one text. For any other wait, they are the word
the place's line gives its reason, then `: ` and the wait's own words,
as `not ready: setup: the setup command failed`.

Each question holds its `id`, a UUID version 7 of the time flume first
read it, its words, its stage, whom it is asked of, and the moves it
takes, of `answer`, `retry`, `drop` and `ask`. flume commits `QuestionAsked`
once for a key, in the commit that begins the wait, and
`QuestionAnswered`, with the answer and who gave it, once flume took one.
Where a person asked back, it commits `QuestionAskedBack` in its place,
with their words and what they had picked: the question is over, and has
no answer.

An agent's own stop-short that the place waits on takes all four moves.
A stage that flume ended short itself, for its quiet agent, for finding
no round of its own or for an agent that was cut off, asked nothing, so its question takes `retry` and
`drop`. A decision takes
`answer` and `drop`. Any other wait, a lost agent or a stage its kind has
wait among them, takes `retry` and `drop`. A question that is answered, whose wait moved on, or whose
place's work is over takes none.

A member of the drive moves a question by `MoveMade`: its `id`, its
place, the question's `id`, the `move`, its `words` and `by`, the
member. In version 10 it also holds `picked`, what the member had picked
before an `ask`, and `said`, the new words of signals that go along. An
`answer` to a set can hold `answers` in place of the words,
what the member picked and wrote for each part by its id. flume holds them
to the set first, and the answer it records has them beside the text that
flume writes of them. flume host follows the moves with no answer in its store, and
does each once, in order of its id. It runs the act that its own command
runs: an `answer` as `flume retry --answers` for a stop-short or as
`flume answer` for a decision, each given by the member, a `retry` as
`flume retry`, a `drop` as `flume drop`, and an `ask` as `flume retry
--ask-back`. The words of `said` reach the agent as one message after the
answer or the asking back, each with its signal. A `retry`, a `drop` and an
answer to a decision that carry some are answered not done, since no agent
would hear them. Work has no hold, so a
`hold` is answered not done, with words that say so. The act claims the
move first, `MoveClaimed`, and only while the question takes the move as
that write reads it. The act's first write that changes the place takes
the claimed move, `MoveApplied`. Then flume host answers the move once,
`MoveAnswered`: `done`, `words`, the host's id for the store's drive, as
the attachment of the account that holds the drive names it, and `at`.
The claim decides the answer. A move the act took is done, and where
the act refused after it took the move, its words say so. A claim that
the act never took changed nothing, and the move is not done, with
the act's words, as an answer that the terminal does not hand to the
agent kept open for it. A move the act did not claim is not done, with
the reason. A claim goes with its move's answer. An `answer`, a
`retry` or an `ask` that comes while a retry that names the question is
being taken, and each move that flume host did not take as it ends, gets
no answer yet: flume host does it at its next look, or once it runs
again, so nobody makes it twice. A move
of a place the store does not hold is the store's error, and flume host
says it once while it stands. A tidied place stays registered while it
holds one, as it does for its pending ends.

### Members' messages

`MemberMessageSent` is a member's message to the agent of an open
elaboration: its `message_id`, the `launch_id` that runs the elaboration,
the new words `said`, each with its signal, the member's own `words`, `by`,
and the `envelope`, DSSE's, of the in-toto statement that the member signed.
flume host does each that has no answer and whose launch's place is this
computer's. The statement must name the store's drive, the launch and the
message, with the digest of `said` and `words`, and its signature must be of
a key that stands for `by` in the account's ledger. flume host then keeps one
message at the agent's address and answers `MemberMessageAnswered`: `done`,
`words`, the `host`'s id for the drive, or null, and `at`. A message that no
agent will get is answered not done, with why. One whose place is still being
made, or whose ledger or place cannot be read, has no answer yet.

### Live controls

A member who holds `boomdrive.hosts.manage` for the drive asks a live
control by `LiveControlAsked`: its `id`, its act and `at`. The act is a
`pause`, `drain` or `resume` of a `stream`, a `reprioritise` of a
`place` to a `priority`, or a `move` of a `place` to a `stream`. flume
host follows the controls it has not answered in each store it serves,
and does each once, in the store's settled order: those the cloud
confirmed where the store syncs, and every one where it does not. A
control's id does not sort by time, and its `at` is the member's clock,
so neither orders them. Each answer is `LiveControlAnswered`: `done`,
`words`, the host's id for the store's drive, as the attachment of the
account that holds the drive names it, or none, and `at`.

A control of a stream holds for the places of the store's drive in that
stream on each host that serves the drive, and for no other drive's.
Each such host does it and answers it once, under its own id, whatever
another host answered. A `pause` marks the stream paused for the drive:
a stage of the drive's places due to start in it waits for room, its
want `paused`, naming the stream, the drive and the control, and holds
none of the host's or the stream's room, while agents running run on. A
`drain` marks it draining: a launch of a place of the drive into it is
refused, naming the stream and the control, with nothing made, while
the places in it run on to their end. Each leaves the other mark as it
stands, and `resume` ends both. A control that finds the stream as it
asks is done, saying that nothing changed, and the mark keeps its first
control and time. A host that runs no such stream answers the control
not done, naming it.

A control of a place is done by the host that registers the
place, and answered once. A `reprioritise` sets the place's priority
as `flume priority` does, by `PlacePriorityChanged`. A
`move` gives the place the stream asked for its later agents, from
`move`, by `PlaceStreamChanged`. Each event names the control. The
place's next stage starts in that stream, and its agent that runs stays where it opened. The move takes the check
a launch's stream takes: one to a stream the host does not run, or to
one that drains for the place's drive, is not done, naming the stream
and why, and changes and records nothing. A move to the stream the place
runs in is done, saying that nothing changed. A host leaves a control of
a place that the store holds live and that it does not register for
the host that does. Any host answers not done a control of a place
whose work is over. A control of a place the store does not hold is the
store's error, and flume host says it once while it stands. Where the
act refuses, the control is not done, with the act's words.

The act records the control in the write that changes what it asks: the
event of the stream's mark, in the store of the host, or of the place's
priority or stream. A control recorded is answered done
with its record's words, and never done again, after a restart too. A
tidied place stays registered while one of its controls waits for its
answer. A `read` ask's run does no control. Each answer has its host, or
none, with `done`, `words` and `at`, one answer for each host. The store
takes a stream control's answer once from each host, and a place
control's answer once from any host; it refuses an answer of a control
it does not hold, naming the control.

### An agent's own settings

`own-settings.json` is one JSON object, the agent's own settings for
its program as the layers resolved them, each key as its layer or its
file gave it and never a key left out. flume writes it whole before
the terminal opens the agent, a new file renamed over the old,
readable by the host's user alone (mode `0600`), and only where the
layers give a key. It is never a file a layer named.

### What flume host keeps of the host

flume host keeps facts of the host itself beside its places: they are
events of the store of the host, so they never sync, and each is what its
events make. flume host alone reads and writes them, and a command asks
it.

| What | What it holds |
|---|---|
| an account | its spent time and its reading, from `AccountSpent` and `AccountRead`. While it is spent: `until`, the time it is spent until; `words`, the usage limit's words; `recorded_at`, when flume recorded it; `unread`, `true` where flume read no reset in the words, so `until` is an hour after `recorded_at`, left out otherwise; and `again`, `true` where an agent that started while an earlier pause stood, which a reading had ended, recorded it, so no reading ends it before `until`, left out otherwise. A later time already recorded stands. Once a session flume started has reported its windows: `reading`, with `taken_at`, when flume took it; `agent`, the identity of the agent whose session reported it; `session`, that session, left out where its record named none; and `windows`, each with its `name` as the program gives it, `used`, the share of it used from 0 to 100, and `resets_at` where it names one ([an account's reading](/guides/agent-settings/#an-accounts-reading)). Times are RFC 3339's with their offset, in UTC. A report taken no later than the reading kept changes nothing. Recording the account spent keeps its reading, and taking a reading keeps its spent time |
| a drive's live controls | `streams`, for each stream that holds a mark, `paused` and `draining`, each with `control`, the id of the live control that set it, and `at`, when flume host did it, from `StreamPaused`, `StreamDrained` and `StreamResumed`. The queue and status read it |
| the host's watch | `began`, when the newest `flume settle --every` or look of flume host's own began; `bound`, the bound it stated; `own`, `true` where it is flume host's own; and `ended`, when it ended, left out while it runs. `WatchStarted` names the process of a caller's and none of flume host's own. `WatchFinished` is of flume host's own alone, which it writes as it stops, and not after each of its looks. The end of a caller's settle, and the command that runs a watch, stand in flume host's memory. A caller keeps watch while that settle runs, and until twice `bound` has passed since `ended`; where its command died with no end, until twice `bound` has passed since `began`. flume runs attended once it is not kept, or where there is none |
| a drive's notes | the notes a person sent on a place's work, and the launches flume owes for them |
| the kept branches | each branch that a tidy kept, its repository, kind, name and head, from `BranchKept` until `BranchReleased` |

When a recipient's last notice was posted, and how often it was posted
again, stands in flume host's memory alone.

flume keeps no affinity, no record of an earlier agent that picks a
later agent's account or a later place's stream ([flume keeps no
affinity](/guides/agent-settings/#flume-keeps-no-affinity)).

### A start's record

A start keeps no flag of whether its agent lives: that is the
observation of its agent, from the watch its terminal arms on the
agent's exit. A start records `named`, `true` once the terminal's open
named its agent, left out before; and `observed`, the last observation
a settle wrote, with `observation`, `is` one of `coming_up`, `lives`,
`unknown` with `why`, or `exited` with `exit`, `why` one of `code` with
its `code`, `ended`, `gone`, `lapsed`, `never_opened`, `never_renewed` or
`rebooted`, a start begun before the host's last
boot, and `at`, when it was written. A start whose open the terminal
gave no answer in time records `unanswered`, the call and its bound in
the terminal's words, left out for every other start. It has no `named`,
its stage is closed, and its observation still comes from its watch: `is`
is `unknown` until the terminal answers, `lives` once something of
the open is found, and `exited` once nothing of it is. The record is a
cache: status gives the observation now, with the record beside it where
they differ, and the next settle writes it again.

A start closed never begun whose agent still runs holds its room and
its account until its agent exits. It records `outlives_since`, when a
settle first read that agent not quiet, and `ended_quiet_at`, when a
settle ended it once quiet, each left out while unset. A settle that
finds `outlives_since` at least the stage's working limit old, the agent
neither exited nor ended quiet, records one end of the place for the
start, `of` `outlives`, with its `stage`, `start` and `since`, the
start's `outlives_since`, which goes to the place's recipients as every
end does. No settle ends or
reports the agent again once `ended_quiet_at` is set.

Each start in a place's state carries `start_record`: the
agent's `program`, its `account`, and `env`, a digest of each variable
by its name, leaving out those the agent program keeps from its hooks,
such as Claude Code's `CLAUDE_CODE_OAUTH_TOKEN`. Each digest is HMAC-SHA256, keyed by the start's secret,
over the variable's name, a zero byte and its value, in hex; no value
is kept. A start that carries a conversation, a spent agent's or a
lost one's, also records `session`, the session it resumes ([the
conversation
carried](/guides/agent-settings/#the-conversation-carried)).
Every start after a spent agent or a lost conversation's retry records
`conversation` in the state, as status gives it. A start whose
agent's profile does not build own work keeps `waiting_read`: `since`,
when a settle first read its agent waiting, and `at`, when one last did,
left out while none has, cleared at any other reading and at every
sending to the agent; status, the list and a wait's own readings write
nothing of it, and the settles a wait runs while no caller keeps watch
record it as every settle does. A live start whose agent the settles
read neither quiet nor working, asking or waiting on work of its own,
a part of it unread, keeps `unread_since`, when a settle first read it
so, left out while none has and cleared at any other reading or an
answer handed to its session; such an agent is not quiet, so its stage
is not read stuck, and its line says `agent unread`. A settle that reads
it so at or past its stage's working limit records one end of the place
for the start, `of` `unread`, with its `stage`, `start`, `since`, the
start's `unread_since`, and `unread`, what flume could not read, which
goes to the place's recipients as every end does. A live start whose
agent the settles read waiting, asking no one, with its own work
running keeps `own_work_since`, when a settle first read it so, left out
while none has and cleared at any other reading or an answer handed to
its session; such an agent is not quiet, so its stage is neither ended
nor read stuck. A settle that reads it so at or past its stage's working
limit, counted from the latest of `own_work_since`, the stage's
beginning, the last answer its agent took and the head's last move,
records one end of the place for the start, `of` `own_work`, with its
`stage`, `start`, `since`, the start's `own_work_since`, and `tasks`,
each task of its own work its profile named, `id`, `description` and
`since`, which goes to the place's recipients as every end does. A stage waiting
to carry a conversation, or to start a lost one afresh, keeps in its
`room` `carry`: `start`, the start whose conversation it carries,
`cause`, `lost` for a conversation reported lost and left out for a
spent agent, `carry` and `why`. Beside it, `live` holds each process
that ran that conversation when flume last read, by its `pid` and
`started`, when it started; or `live_unread`, what flume could not
read, naming a variable or the host's processes and never a path. A
lost stage's `end` holds `left_in_pane`, `true` where flume left the
agent the terminal brought back in its pane. Each start records `stream`,
the stream its agent opened in, which a live control's move of the place
leaves the agent in: a bare role its stop-short names is a role of that
stream, and status gives it as the agent's `stream`. Each
start records `terminal`, the
multiplexer its agent opened in, with `from`, and the place keeps
`terminals`, each multiplexer a start of it opened an agent in, once,
so its tidy reaches every one. The place's `unsettled`
lists each start whose agent began otherwise than its record says
([the start check](/guides/agent-settings/#the-start-check)).

### An agent kept open and its answers

A stage that ended short needing an answer keeps, in its `end`,
`open_until`, the time its agent is kept open for the answer until: the
time flume took the stop-short and the start's `keep_open`. It is left
out where the agent was not kept open, as under the printed command.
A stage that flume ended short because its agent was quiet past the
stage's limit also keeps `idle_since` in its `end`, flume's first
reading of the agent quiet, the time that limit ran from. Every other
end leaves it out.
Once a settle lets the agent go, the end records `closed`:

| Field | |
|---|---|
| `at` | when the settle read the agent let go |
| `by` | why: `time`, its time passed; `stopped`, its caller stopped it; `agent_ended`, it stopped, its session ended, or the terminal brought back an agent in its pane that is not its start's; `account_spent`, its account was spent |
| `ended_at` | when flume ended it; left out until it is |
| `left_in_pane` | `true` where the terminal brought back an agent in a conversation's pane and flume left it there; left out otherwise |

flume records the answer to a stop-short on its end in the place's
`ends`, as `answer`. It holds `words`, the answer; `act`, `retry` or
`message`; `at`, when the act began; `by`, who gave it, as the answering
command's recipient named it, left out where it named none; `key`, the
key the answer named, left out where it named none; and `session`,
where the agent kept open took it. That holds `sent_at`, when flume
last typed it, and `received_at`, when the agent's own record read it
received. Every retry with words of the stage whose stop-short the
place waits on records the answer, a fresh agent's with no `session`.
While an answer is being typed into the agent kept open, or one naming
its key starts a fresh agent, the end holds `claim`, the answer's take:
`by` and `key` as an answer gives them, `at`, when it was claimed,
`until`, past which a later answer may take the stop-short, `host`, the
name of the machine it was taken on, `process`, the command of flume's
that took it by its process's id and start, `words` and `act`, the
answer's, `handed`, `true` where its words go to the agent kept open,
and `sent`, when they were last sent there. All but `sent` are written
before any word is typed. A second answer that finds the claim is
refused with nothing typed, naming who gives the first, since when and
when its take lapses, and the claim goes once the answer is recorded or
not taken. Where the command that took it ends first, the next settle
or answer on its host settles it: recorded as the answer where its
words reached the agent kept open, let go where they did not. A take on
another host holds until it lapses. A start keeps `answered`, how many answers its agent took
in its session, left out while it is none. An end of a stage read after
an answer carries `answered`, the start's count then, in its `of`, so
each stop-short of one start is an end of its own. The start's
`settings` keep `keep_open` as its layer wrote it.

### A start hibernated and its resumes

A start whose agent hibernated records `hibernated`: `since`, when;
`why`, `idle`, its conversation idled past its `hibernate_after`,
`caller`, at `flume hibernate`, or `kept_open`, its time kept open for
an answer passed; and `account`, the account it ran under, left out
where it ran under none. Its stage reads `hibernating`, its `end` none,
or, where it waits on its answer, stays `ended_short` with its end's
`closed` `by` `hibernated`. A start's `resumes` lists each resume of
it, in order: `at`; `by`, `caller`, `message`, `answer` or `delivery`,
what waited at its agent's address; `identity`,
the resumed agent's, its start's number with the resume's after it;
`words`, the words it was given, left out at a bare resume and at a
resume by `message` or `delivery`, whose prompt is what waited; and
`conversation`, as a carried start's. A resume's start keeps its
start's number, head and answers, and its `conversation` `cause` is
`hibernated`. While an answer is being handed to its agent, a start
holds `handing`, until when at the latest. A stage waiting to resume
keeps in its `room` `carry` with `cause` `hibernated` and `resumed_by`.
The start's `settings` keep `hibernate_after` as its layer wrote it.

### The question and the stall

A stop-short that named a role by `flume needs --to` records, in its
stage's `end`, `addressee`, the role's address whole. Its end stands
pending for that address alone.

A stall's end, `of` `stall`, keeps `since`, when the place began to
wait, and `waiting`, the move. It keeps too
`answerer`, the role standing behind the place's stream as the sources
declared it when the stall was read; `stop_short`, where the move
answers one, with its `words`, `needs`, `key` and `addressee`;
and `answerer_read`, `true` once flume read the answerer and the
stop-short.

A launch keeps where its recipients came from, `recipients_from`:
`from` `launch`, `environment`, `standing` with its `agent` and
`source`, `session`, or `answerer` with its `source`; or `base-place`,
for a fix flume launched for a base place, which takes the base place's
recipients.

### A base place's fixes

A kind that lands with no stages may name the kind its fixes run as,
kept in the place's `kind` as `fix`, with `fix_limit`, how many fixes it
runs before its place waits on its caller. A base place whose kind names
one keeps, in its record, `fixes_as`: the `identity` its launch resolved
the name to and `from`, where that kind came from, as `kind_from` gives
it. It's written once, at the launch, and each fix launches that
identity.

Its state keeps `forecast`, the newest forecast a settle read of
its branch against its base, with `at`, when it was read. The forecast
is `clear` with its `head` and `onto`, the base's revision; `conflict`
with those, its `files`, `with`, `words` and `entries`; or
`could_not_read` with its `reason`. A conflict's `with` names each entry
queued ahead it meets, as words name it, and `entries` gives each by its
`id` and `from`, what submitted it, each left out where it meets the base
itself; its `words` are the merge queue's. A settle writes it only where its outcome, its head or the
base's revision changed. It keeps too `fixes`, each fix flume
launched for it, in order. A fix gives its `number`, from 1; its `name`,
the base place's name and the number joined by `-`; and its `place`, the
fix's location. Its `cause` is `forecast` with the `head` and `onto` it
was formed on, or `failed` or `conflicted` with the merge queue's
`submission`. It gives `launched`, when it was written; `onto`, the
base's revision it was launched against, by which the kind's bound
counts the fixes, left out where it was unread; and `ended`: `live`, `landed` with its `commit`, `dropped`, or
`refused` with the launch's `reason`. A fix's
own record keeps `fix_of`: the base place's `place`, the fix's `number`
and its `cause`. Each is left out where it does not apply.

A base place whose submission's, take's or forecast's conflict named an
entry still in the merge queue keeps `contested`, its wait on those
entries: `cause`, what found the conflict, as a fix's `cause` names it;
`queue`, the branch whose queue holds the entries, the base for a
submission or a forecast and its own branch for a take; `with`, each
entry by its `id` and `from`; `onto`, the base's revision tested
against; `files` and `words`, the merge queue's; and `since`, when a
settle held it. It's gone once the wait ends.

A base place asked to take its base in keeps `take`, its newest take:
`takes`, how many flume asked; `asking`, while flume calls the merge
queue and has not recorded its answer; `revision`, the base's revision
taken, and `asked`, when; `id`, the merge queue's entry, or `request`,
the request it answered with; `before`, the newest take read before the
submit, never read as this one; `verdict`, its outcome, `landed` with
its `commit`, `failed`, `conflict` with its `files`, `withdrawn` or
`refused` with the merge queue's words; `held`, the merge queue's
words for a landing the forge refused, which keeps the take open;
`follows`, whether the base place reads every take of its branch,
whoever made it, which its launch sets; and `fix_waits`, while the fix of a take
that conflicted or failed waits for the places on its branch. A take
the merge queue made after a landing on the base is counted as the next
take. A take is open while `asking`, or while flume asked one and holds
no verdict.
A fix launched for a take has the `cause` `take_conflicted` or
`take_failed` with the take's `submission`. A take that doesn't land is
an end of the place keyed `take/<n>`. Each field is left out where it
does not apply, and a place asked no take keeps no `take`.

### A standing role's checkouts

A standing role's place keeps `checkouts`, one for each repository its
entry names, in its order, the first the place's own `repository`. Each
holds the repository's location, its `address` where its clone has
one, its `folder` under the place's location, its `base`, its
`binding` as the wake read it, the `revision` it stands at on no
branch, `base_from`, where its base was read, `moved_at`, when a start
last moved it, and `unmoved`, its last move not made: `at`, `tip`, the
base's tip it was not moved to, and `reason`, git's words or why its
base could not be read. The place's `branch` is empty. Every other
place keeps no `checkouts`.

### The kind a place keeps

A place's state keeps the whole kind its launch read, its prompts
among it, as `kind`, and where it came from as `kind_from`, written
once at the launch with the fields status gives. Nothing a source, a
package or a lock does after the launch reaches it
([a place keeps its kind](/guides/kinds/#a-place-keeps-its-kind)).

A start whose program a layer gave own settings also holds `own`.
Its `files` are each file a layer named for the program, most specific
first, with its `layer` and its path as `written` and as `read`. Each
file's `left_out` gives the keys its program's profile reserves that
flume left out of it, unread, by their paths alone. Its `passed` is the
arguments of its command that name the file it wrote, as `--settings
<file>`. The record compares no own setting, since no release of the
program reads them back. The place's state keeps the launch's
`settings`, each program's file with its keys as the launch read it,
and `repository_agents`, the repository's `[agents]` as the launch read
it.

### A statechart place

A place of a statechart kind keeps, beside its kind's statechart in
`kind.statechart`, a `chart` of its run. Its `state` is the engine's:
`regions`, each region path with the state it holds; `entered_at`, when
each entered it, in seconds since the epoch; `counters`; `applied`, the
answers the engine took; and `set_aside`, each stage's earlier entries.
Its `template` is the stage template's text as the launch read it.
`answers` lists each answer a caller gave a decision, with its `id`,
`<region>#<n>`, its `region`, `answer`, `by` and `at`. `stages` gives
each stage by its path, with the `entry` whose sessions it recorded and
its `send_backs`. `words` holds a finding's or the merge queue's words
until the next sessions recorded take them, and `over` says whether
every top region held a final state at the last tick.

Each session is one of the place's `stages`, named
`<path>#<entry>/<n>`, as `stages.test#2/1`: the stage's path, the entry
counting from 1 each time the stage is entered, and the session's
number. Its `session` gives its `stage`, `entry`, `n`, the `file` its
rule gave it, and `declared`, its declaration: the stage's prompt, its
deliverables with `{{session}}` and `{{file}}` filled, and its one
agent's settings. Its starts, its end and its answers are kept as any
stage's are. A simple kind's place keeps no `chart` and no `session`.

## Elsewhere on the host

| Path | What |
|---|---|
| `$XDG_CONFIG_HOME/flume/config.toml` | the host's configuration ([configuration](/reference/configuration/#the-hosts-configuration)) |
| `$XDG_CONFIG_HOME/flume/sources/<source>.toml` | a source of kinds the host declares, which flume reads and never writes ([the host's sources](/reference/configuration/#the-hosts-sources)) |
| `$XDG_CONFIG_HOME/flume/accounts/<account>/host.toml` | the host's attachment to one account of a cloud, one for each account, which `flume host attach` writes and each tool of the host reads; its `host_name` is the name that the computer goes by; it holds no secret ([`flume host attach`](/reference/commands/#flume-host-attach)) |
| `$XDG_CONFIG_HOME/flume/host.toml` | the host's own `host.toml`, beside the accounts' folder, of the format `weir-host-drives/1`, which weir writes. flume reads its `[workspaces] vscode` alone, `true` asking flume host for each drive's VS Code workspace beside the main checkouts, and writes nothing in it. A file there that does not read, of another format, or whose `vscode` is not `true` or `false`, asks for no workspace, and flume host names it at each keep ([the main checkouts](/reference/commands/#the-main-checkouts)) |
| `<main_checkouts>/<owner>/<name>/` | the main checkout of a repository a drive keeps, a worktree of the host's clone detached at origin's default branch, which flume host keeps under the root `[host] main_checkouts` names ([the main checkouts](/reference/commands/#the-main-checkouts)) |
| `<main_checkouts>/<drive>.code-workspace` | a drive's VS Code workspace, where the host's own `host.toml` asks: its `folders` the drive's repositories, each `<owner>/<name>`, every other member kept as it was; written whole to `.<drive>.code-workspace.partial` beside it, then renamed over it |
| `<clones>/<owner>/<name>/<name>.git` | the host's clone of a repository, whose records flume host keeps of its main checkout: `refs/boomdrive/view`, the commit it last made or moved the checkout at, which keeps that commit reachable; and, in the clone's own configuration, `boomdrive.view`, the checkout's path, and `boomdrive.drive`, the word of the drive whose workspace lists it. Each is made again at each make or move, and forgotten once the checkout of a repository no drive keeps is removed. They are the records the runner kept under the same names, so flume host takes up its checkouts as they stand |
| `$XDG_CONFIG_HOME/flume/flume.lock` | the host's lock of kinds, written by `flume kinds lock --host` ([the locks of kinds](/reference/configuration/#the-locks-of-kinds)) |
| `$XDG_DATA_HOME/flume/kinds/<source>/` | where a program that fetches a source's packages may put them, each at `<name>@<version>/`; flume reads them and never writes them |
| `$XDG_DATA_HOME/flume/plugins/claude/<revision>-<digest>/` | the Claude Code plugin flume hands its agents, written once per revision and binary, its manifest naming the binary's revision as its version |
| `$XDG_DATA_HOME/flume/places/<id>/<kind>--<name>/` | a place, a worktree of its repository outside the repository's own directory; `<id>` is the repository's, as its agents' identities carry it. A base place, whose kind lands with no stages, takes its name from its location, and nothing stands there |
| `$XDG_CACHE_HOME/flume/openspec/readings/<key>` | OpenSpec's reading of whether a change's planning is complete, `true`, `false` or `none`. Its key is the files that `openspec status --change` reads at the revision, by their objects: the change's folder, `openspec/config.yaml` or `config.yml`, each project schema's `schema.yaml`, the store marks, and whether `openspec/specs/` stands. It also takes in the `openspec` that read them and the user's own schemas. A read of the same files at any revision takes it and runs no `openspec`. Each reading goes 7 days after it was made, and removing the folder loses nothing |
| `$XDG_CACHE_HOME/flume/openspec/checkouts/<id>/` | a checkout of those files alone, made for one making of a reading, beside its lock `<id>.lock`, which the reading's process holds. The read removes both after it. The next read removes those that a killed read left, whose lock no process holds |
| `$XDG_STATE_HOME/herdr/plugins/agentplot.flume/` | the herdr plugin's `setup.json`, its server's socket and what herdr's configuration lacks for the plugin, and `startup.log`, one directory per herdr server |

## In the repository

Nothing of flume's, but the lock of kinds `flume kinds lock` writes into
a working copy's `.config/flume.lock` where you run it there, which you
commit. A place is a worktree on a branch of its own,
under flume's data directory, inside no working tree or directory of
the repository, whether the repository is a clone or a bare repository
beside its worktrees. It holds only what its agents commit. A base
place has no worktree: it is its branch, which the merge queue makes
and removes at flume's asking, and the state flume holds of it
([branches that land on
branches](/guides/merge-queue/#branches-that-land-on-branches)).
flume writes no record into a repository's tree or onto a branch.

## The file made.jsonl

A stage whose kind declares `makes` records each thing it made as one
JSON line in the place's own `made.jsonl`, whose path the prompt part
`{{made}}` gives. A line names its thing by `name` and says what it is,
with its address, or the branch and revision that bring it up:

```json
{"name":"preview","what":"the tokenizer behind a flag","branch":"spike/try-it","revision":"9ba6b13"}
{"name":"notes","what":"the benchmark's raw numbers","address":"https://example.com/acme/bench/42"}
```

Only `name` is flume's to read: a stage is not delivered while a thing
it declares has no line since the stage started. Every other field is
the run's own, and flume carries each line as written in the stage's
end, in status, and in a wait's and the inbox's answer. It builds,
checks and rewrites no address. A line that is no JSON object is
carried as its text.

## The answer of flume status --json

```json
{"status":{"places":[{…}],"host":{…},"repositories":[{…}]}}
```

`repositories` is there only where the ask named a repository, by
`flume status --binding` or `flume host`'s `repositories`.

Each place:

| Field | |
|---|---|
| `place`, `repository` | the place's location and its repository |
| `store_id` | the place's id in flume's store, as `flume store` gives it: its trace's 32 hexadecimal digits |
| `drive` | the drive whose store holds the place: the one its launch named where an attachment of the host named it, `local` otherwise |
| `agent_address` | the address of the place's agent, where messages to it wait: `place/<kind>--<name>/<token>`, or the role's address for a role's place; left out for a base place |
| `messages` | each message at that address, in the order recorded: its `key`; `from`, who sent it, left out where no one was named; `at`, when it was sent; `line`, its words' first line; `handovers`, each hand-over of it, to whom, when and by what; `expired`; `state`, `waiting`, `noticed` or `confirmed`, and `since`; `noticed_at`, when the last notice of it was posted; `read`, when and by what its agent read it, `inbox`, `wait` or `session_start`; and, for one that waits, `waits`, what it waits on: `next_settle`, `next_notice` with its `at`, `next_session`, `prompt`, `answer`, `work` or `question`; and, for one its agent has not confirmed, `waits_until`, `confirmed`, since it waits until its agent confirms it; each of the last four fields left out where there is none. The field is left out where the address holds no message |
| `kind`, `version`, `declared` | the kind, its version, and where it was declared: `flume`, `repository`, `launch`, or `host` for a source the host declares |
| `identity` | the kind's identity as its launch read it, as `acme/review@2` |
| `kind_from` | where the kind came from, as its launch read it, each field given only where it applies. `identity` gives its `source`, `name`, `version` and `spelled`, and `source` the source's name. A source the host declares gives `source_file` and `kind_dir`, the package's directory. The repository's gives `declaration_file`, `.config/flume.toml`, and `revision`, the base's, and a launch's `declaration_file`, the file's path. A package gives `hash`, and `lock_file`, the lock that recorded it: the repository's where it does, else the host's |
| `name`, `branch`, `base`, `mark` | as the launch gave them |
| `title` | the title of its work, as the launch gave it; left out where it gave none |
| `subject` | the line that the place is submitted under, its type and its title or its name in words, which its landing shows first; status alone gives it, left out for a place whose kind lands nothing and for a base place with no title |
| `brief`, `params` | the place's input: its brief whole, as its launch kept it, and the file in the place's own folder that holds its launch's parameters, which flume never reads; each left out where the launch gave none |
| `goals`, `intent_brief` | the goals and the words of its intent, as the place's launch read them, for each stage whose `context` lists them: `text`, `from`, one of `launch`, `repository` and `claims`, and `version`, the intent's version where the claims store gave the words; each left out where nobody gave any. Status gives each with its text's SHA-256, `digest`, in place of the text |
| `rules` | the rules that its launch named for the work, each as `<name>@<version>`, in the launch's order; left out where it named none |
| `context_left_out` | each entry of its stages' `context` that nobody gives, by its stage and with why; status alone gives it, left out where there is none |
| `context_sources` | each source that its stages ask: `name`; `run`, its command, with `program`, the file that the program's name finds in the login environment, left out where it finds none, or `file`, the text file it reads; `from`, `repository` or `host`; `set_in`, the file that sets it; and `over`, the host's file that sets one of the same name, left out where none does; left out where they ask none |
| `token` | eight hex characters the place's launch took, by which its ends' deliveries are keyed, so two launches of one place never share a key |
| `lands` | whether the kind lands |
| `phase` | `live`, or `tidied` with when and why: `landed` with its commit, `dropped` or `done`, and `pending_for`, the recipients an end of it is pending for. A place whose work is over that still stands is `over`, with why and `kept`, what keeps it: among them `session_runs`, kept while its session runs, each process that runs its conversation in `processes`, by its `pid` and `started`, or `unread`, what flume could not read |
| `readiness` | each readiness step, whether it passed and what it printed |
| `stages` | each stage: `name`, `state`, `starts`, `end`, `conversation`, and the part or setting it was refused for. A lost conversation's `end` holds `left_in_pane`, `true` where flume left the agent the terminal brought back in its pane, left out otherwise. A stop-short's `end` holds `open_until` and `closed` ([an agent kept open and its answers](#an-agent-kept-open-and-its-answers)). For a stage whose kind hibernates it, `hibernates`, `true`, and `hibernate_after`, its current start's, with its `layer` and `value`; `hibernated`, where its agent hibernated, with `since`, `why` and `account`; and `resumes`, each resume of its current start ([a start hibernated and its resumes](#a-start-hibernated-and-its-resumes)); each left out where it has none. `answers`, each answer the stage's current start took in its session, in order: `question`, the question it answered, `words`, `act`, `at` and `session`, with `sent_at` and `received_at`; left out where there are none. `waits`, for a stage that waits to start, the one reason that holds it, by `on`: `caller`, its caller's retry, as its kind says, with `words`; `readiness`, its place's readiness, which failed and waits on its caller's retry, with `words`, the step that failed and its words, `<step>: <words>`; `context`, a source of its context that could not be read, with `words`, which source, the file that sets it, and the program with its own last words; or `host`, with `wants`, the reason its entry in the host's `queue` gives, the same as that entry; each with `since`, when the stage began to wait; left out for every other stage |
| `current` | the current stage's name |
| `agent` | the current agent: `identity`, `stage`, `program`, `settings` with `from`, the layer of each, each variable `env.<NAME>` from `account` as `<set>`; in `settings`, `programs` with the agent's program's entry alone, and `keep_open` as its layer wrote it, its layer in `from` as every setting's; in `from` each of its own settings, `programs.<program>.settings.<key>`, with its `layer`, its `value` as written and its `file` where it came from one; `own`, where a layer gave its program own settings, with `passed`, the arguments that named the file its start wrote, `read_back`, `false`, and `files`, each file a layer named with its `layer`, `written`, `read` and `left_out`, each key left out with its `key` and its `owner`; `account`, its `pool`, `name` and `from`, `strategy`, or `conversation`, the account a lost or hibernated conversation's start ran under, which holds it, and `pool_from`, where its pool came from, `stream`, the stream's own `pool`, or `host`, the host's; `mode`, where a layer gave one, with `passed`, the value its program was given, `entry`, the program whose entry of a table it took, and `read_back`, whether its program's word reads the mode back; `effort`, where a layer gave one, with `word`, as its layer wrote it, `layer`, `passed`, the value its program was given, `read_back`, `false`, since no program reads its effort back, and `outranked_by`, the variable its program reads over the effort, by its name, where the agent's account's `env` names it, left out otherwise; `state`, `observation`, the agent's observation now, `recorded`, the start's record of it with when it was written where the two differ, left out otherwise, `since`, when an unknown the record holds was written, `outlives_since`, when a settle first read the agent of a start closed never begun not quiet, while the start's record holds no exit, left out otherwise, `started`, `asking`, `own_work`, `own_tasks`, each task of its own work its profile names, with `id`, `description`, `since` and `running`, how long it had run when status read the place, the last three `null` where the profile gives no time, `past_limit`, `screen`, `dialog`, the words of a dialog it shows before it takes its prompt, `printed`, led by the command's `launcher` words, `<flume> ack launched --`, for a program its profile starts through flume's launcher, `last_words` and `notes`; `degraded`, each part of the agent seam its program's profile does not build, with its `part`, one of `started`, `received`, `asking`, `own_work`, `last_words`, `spent`, `windows`, `send_back`, `guard`, `on_quiet`, `notice`, `mode`, `instructions`, `carry` and `own_settings`, and `read`, how flume reads it, in that order, left out where none is; `session`, the herdr session it opened in, `name`, `null` for the terminal's own, and `from`: `launch`, `stream-stage`, the session its stream names for its kind's stage, `stream-kind`, the one its stream names for its kind, `stream`, `stream-name` or `own`, none where it opened beside a pane; `terminal`, the multiplexer it opened in, `profile` and `from`: `stream`, `host` or `neither`; `stream`, the stream it opened in, left out for a start an earlier release wrote; `left_in_pane`, `true` for an agent the terminal brought back in a lost conversation's pane, which flume left there and sends nothing, left out otherwise; `unscoped`, why the host, which holds its starts in systemd user scopes, could hold the agent's start in no scope of its own, so it runs in its terminal's cgroup, left out where it holds it in one or makes none; and, for the agent of a start after a spent agent or a lost conversation's retry, `conversation`: `from`, the start whose conversation it carries, `cause`, `lost` where that start's conversation was reported lost and left out where its agent was spent, `carried`, and `why` where it was not carried, naming a variable and never a path |
| `head` | the place's branch head; a base place's as the merge queue reads its branch, nothing read at its location |
| `delivered` | whether the current stage's deliverable exists |
| `tasks` | a change's tasks ticked and in all |
| `submission` | `read`, what the merge queue holds, its entry with `branch_hold` while a hold on the branch keeps it waiting: `check`, the check that read a file the tested files do not hold as it read it; `file`, that file; and `since`, when the hold began, in seconds; left out while no hold keeps it; `request`, the pull request flume's last submit opened or updated where the base takes them, and `read`'s entry names it once taken in; `submits`; `send_backs`; `verdict`; `waiting`, why the place waits on its submission; `held` |
| `refused_acts` | each act the guard refused |
| `cannot_read` | each fact flume could not read when asked; among them, each file in the place's `messages/` that is no hook's message, or that waits for the next look, by its path and why ([the messages of the hooks](#the-messages-of-the-hooks)); and each branch the merge queue could not read, in its words, which flume reads past unless it is the place's base, where the place's own submission is |
| `failures` | each act that failed, in flume's words |
| `recipients`, `recipients_from` | the place's recipients, and where its launch took them from: `from` `launch`, `environment`, `$FLUME_RECIPIENT`, `standing`, the address a standing agent holds whose pane it was launched in, with that agent's name, `agent`, and the `source` that declares it, `session`, the session it ran in, or `answerer` with the `source` that declares the answerer behind its stream, or `base-place`, a fix flume launched for a base place, whose recipients are its base place's; `recipients_from` left out for a role's run |
| `waiting_on`, `stalled` | what the place waits on its caller for, since when and in whose words, or, with `act` `answer` and `why` `dialog`, on a person to answer its agent's dialog, in the dialog's words; for an answer, `open_until`, the time its stage's agent is kept open until, while it is, and `closed`, once a settle let it go, as the stage's `end` gives it; for a base place with no place on its branch live and no take open, `act` `retry` and `why` `unsubmitted`, or `submission` with the merge queue's words where its submission failed, conflicted or was withdrawn, where the merge queue holds nothing of it, or where its take failed with no fix kind; `cut_off_by`, for a stage lost or never begun, or a command that failed, because the computer stopped, `computer_stopped`, or its user signed out, `user_signed_out`, and left out for every other reason ([a stage cut off](/guides/callers-and-waits/#a-stage-cut-off)); whether it is stalled |
| `answer_take` | while a take on the answer to the stop-short the place waits on holds: `stop_short`, its key, and `take`, the take as the end's `claim` holds it; the place then waits on no move of its caller's, `waiting_on` and `stalled` left out, and its line reads `answer being taken`. Left out otherwise |
| `waits_on` | whom a live place waits on, as the list gives it: `caller`, `host`, `session`, `merge_queue`, a base place's too while its take is open or it waits on the entries its conflict named, or `places`, a base place's while a place on its branch is live, which is never stalled; left out where it waits on nobody |
| `worktree` | `false`, for a base place alone, which has no worktree; left out for every other place |
| `on_branch` | for a base place alone, the places being made or live whose base is its branch, by their locations; left out for every other place |
| `fix_kind`, `fix_limit` | for a base place whose kind names the kind its fixes run as, that kind's `identity` as its launch resolved it and `from`, where it came from, as `kind_from` gives it; and how many fixes it runs before it waits on its caller, its kind's bound or flume's default; left out for every other place |
| `forecast` | for such a base place, the newest forecast a settle read of its branch, as its state keeps it ([a base place's fixes](#a-base-places-fixes)); status forms no forecast of its own; left out where no settle read one |
| `fixes` | for a base place, each fix flume launched for it, with its `number`, `name`, `place`, `cause`, `launched`, `onto` and `ended`, as its state keeps them; left out where it has none |
| `contested` | for a base place that waits on the entries its conflict named, its wait as its state keeps it ([a base place's fixes](#a-base-places-fixes)), never stalled; left out for every other place |
| `fix_of` | for a place flume launched as a base place's fix, the base place's `place`, the fix's `number` and its `cause`; left out for every other place |
| `take` | for a base place asked to take its base in, its newest take: `number`, from 1; `submission`, the merge queue's id of its entry, or `request`; `revision`, the base's revision it took; `asked`, when; and `state`, `open`, `held` with the forge's `words`, `landed` with its `commit`, `failed` with the merge queue's `words`, `conflict` with its `files` and `words`, `refused` with its `words`, or `withdrawn`; left out for every other place |
| `checkouts` | for a standing role's place, whose `branch` is empty, each checkout: `repository`, `address`, `folder`, `base`, `revision`, `moved_at`, when a start last moved it, `base_from`, where its base was read then, `unmoved`, its last move not made with `at`, `tip` and `reason`, and `read`, what flume reads of it when asked, its head and what it holds; left out for every other place |
| `waits_on_session` | the stage waiting on its session, as its line says `waiting on its session`: `stage`; `processes`, each process that runs the conversation its start would carry, by its `pid` and `started`; or `unread`, what flume could not read, naming a variable or the host's processes and never a path; and `since`, when it began waiting. It is as flume last read the session, which it reads again only once the host has room for the stage. It is never stalled. Left out where no stage waits so |
| `merge_queue_unreached_since` | for a place whose `waits_on` is `merge_queue`, since when flume host cannot reach the merge queue: the first try that did not. Left out while the merge queue is reached, and for a place that waits on anything else |
| `priority`, `priority_from` | the place's priority, and where it came from: `from`, `launch`, zero where the launch gave none, `offer`, `origin`, the place it was launched for, a base place's for its fix or the earlier place's for a place for notes, `role`, its role's entry, `caller`, a caller's change, or `control`, a live control's reprioritise, with that control's id in `control` |
| `stream` | the stream the place runs in, `name` and `from`: `launch`, `host-repository-kind`, `host-repository`, `host-kind`, `drive` or `default`; or `move`, with `control`, the id of the live control whose move gave it |
| `label` | the place's label as it would resolve at a start now, `name` and `from`: `host-repository-kind`, `host-kind` or `kind`; `null` where nothing gives one |
| `intent` | the intent the place serves: `from` `launch` with its `name`, or `base` with its `repository` and `base`; and its `digest`, the SHA-256, in hex, of `name:<name>` for an intent the launch named, else of `base:<repository id>:<base>`. It chooses nothing of where or when the place's agents run |
| `moves` | each move between accounts, of a stage (`on` `stage` with its `stage`), or of the intent as only an earlier version wrote it (`on` `intent` with its `program`, the program whose account moved, none on a move a version before that recorded): `from`, `to`, `why`, `spent`, `threshold` or `full`, `at`, and `cache`, `lost`; `window` and `until`, where `why` is `threshold`, the window that held the account and until when; and `carried`, whether a stage's conversation went with it, where its agent was spent |
| `unsettled` | each start whose agent began without its settings: `stage`, `start`, `at`, the variables `missing` and `different` by name, `program`, whether the program differed, `session`, `true` where it came up in another session than the one its start resumes, and `mode`, where the mode did, with `asked` and `began`, and `process`, `true` where its program runs in another process than the one its start's launcher became, left out otherwise |
| `uncarried` | each start that carried a conversation, a spent agent's or a lost one's, and did not begin: `stage`, `start`, `at` and `words`, what happened; its stage started afresh after it |
| `amendments` | each amendment of the place's unit, whole and in the order kept, in [the form of `flume amend`](/reference/commands/#flume-amend): `id`, `follows`, `made_by`, `claims`, `words` and `change` |
| `amendments_held` | for each of `amendments`, in the same order: `amendment_id`; `kept_at`; `queued`, whether the work was in the merge queue as it was kept; `agents`, each agent that has it, by its `stage` and `run`, `by`, `message` or `prompt`, and `at`; and, where none has it and the work is not over, `waits_for`: `confirm`, a running agent's; `next_agent`, whose prompt holds it; `resume`, of a stage that hibernates; `answer`, which goes to the agent with it; `merge_queue`, which has the work and can land it without this; or `retry`, the caller's |
| `ends` | each end, with its `key` as callers name it, `stage/<stage>/<start>/<state>[/<answered>]`, `submission/<n>/<outcome>`, `take/<n>`, `unread/<stage>/<start>`, `own-work/<stage>/<start>`, `outlives/<stage>/<start>`, `branch-held/<branch>/<since>`, `stall/<since>` or `over/<dropped\|done\|nothing>`; `deliveries`, each hand-over of it, to whom, when and by what, `notice`, `wait`, `inbox` or `session_start`, none of which delivers it; `delivery`, its delivery's key, which [`flume confirm`](/reference/commands/#flume-confirm) takes, given only once the store of its place's drive holds it, left out for an end with no recipient and one whose store holds no delivery of it; `drive`, the drive whose store holds its delivery, beside `delivery`; `number`, its delivery's number in that store's settled order; `expires_at`, when its delivery expires, the host's span after it was read; `owed`, each recipient that has not confirmed it, with `noticed_at`, when its last notice was posted, left out where none was, `expired`, whether its span has passed, and `known`, whether anything was ever confirmed under that name, `false` for a name never confirmed under, as a misspelt one; `confirmed`, each recipient's confirmation and `at`; and `pending_for`, each recipient of `owed`. A drop's or a done's end, `of` `over` with its `over`, `dropped` or `done`, is sent as no notice: it is pending for each recipient of the place that is no role's address until each confirms it, and for none where every recipient is one. The end of a place that held no change to submit, `of` `nothing` with its `words` and its `head`, the full id of the commit at the branch's head that flume compared, left out where an older flume recorded the end, stands in place of a done's, and is sent as a notice to every recipient. A stop-short's gives `open_until`, the time its agent was kept open until when the end was read, `answer`, once one answered it, with `by` and `key`, and in its `end` the `addressee` it named. A stall's gives its `answerer` and `stop_short` ([the question and the stall](#the-question-and-the-stall)) |
| `clues` | the display hints: the stage, the state, the pane's title and name, and where herdr shows them. The settles that change them show the terminal these with the line's `short` beside them, which herdr gives the agent's pane as its `flume` token, the sidebar's row |
| `line` | the place's one line: `name`, `<kind>--<name>`; `kind`, `<kind>@<version>`; `stage`, the current stage with a repeating stage's group, as `code 1/2`; `run`, how many times that stage started; `tasks`, the change's tasks ticked at the head, as `2/5`; `state`, the place's state in words; `full`, the parts joined by ` · `; and `short`, `full` less `name` and `kind`, as the herdr sidebar shows it. A base place's `state` is `<n> on its branch · open` while places on its branch are live, then `waiting on its caller`, `submitted` and the rest as any place's. `stage`, `run` and `tasks` are `null` where the place has none, and `full` and `short` leave them out. It is the line `flume status --line` gives, read from the place's state, its change and its agent's own record alone ([the status line](/guides/claude-code/#the-status-line) lists the states) |

A stage's `state` is one of `not_reached`, `waiting_on_readiness`,
`waiting_on_caller`, `waiting_for_room`, `starting`, `started`, `begun`, `delivered`,
`ended_short`, `finished`, `never_begun`, `lost`, `stuck`, `stopped`,
`hibernating`, `refused`, `failed` and `exited`. The last two are a
command stage's: `failed` where its run failed, and `exited` where its
kind took the run's exit
([nothing left to do](/guides/kinds/#nothing-left-to-do)). The `ran` of
such a stage's `end` gives the `exit`, the path of the `output` and, for
an exit taken, `went_to`, the state it went to. An agent's `started`, `asking` and
`own_work` are `yes`, `no` or `unknown`. Where the agent's profile does
not build `asking` or `own_work`, flume reads it from the agent's
terminal: `asking` while the terminal reads the agent waiting on a
question, and `own_work` `no` once two settles a minute or more apart
read the agent waiting, by its start's `waiting_read`, or once the
terminal reads it stopped.

The host:

| Field | |
|---|---|
| `running` | agents running on the host, every caller's |
| `holding` | each start behind `running`, from the one reading of the host's starts that every count is read from: `place`, `stage`, `identity`, `state`, its stage's state, `delivered` and `never_begun` among them, since a start holds its room until its agent exits whatever its close, `stream`, `label` and `account`, its `pool` and `name`, each `null` where it runs under none, and `observation`, the whole one its place's `agent` gives where status gives the start so, and whether it lives otherwise. Each stream, label and account gives its own `holding`, the starts behind its `running` |
| `bound`, `room` | the host's bound, and how many more may start; `null` with no bound |
| `queue` | the stages waiting for room, in the order they start, each with its stream, its `label`, its priority, `since`, and `wants`, the one reason that holds it, the first of these, by `room`: `conversation`, a process that runs the conversation its start would carry, each in `processes` by its `pid` and `started`, or `unread`, what flume could not read of whether one does; `context`, a source of its stage's context that flume could not ask, by its `source`, with `why` and `set_in`, the file that sets it ([a stage that waits on its context](/guides/callers-and-waits/#a-stage-that-waits-on-its-context)); `paused`, its stream, which the live control `control` paused for the `drive`'s places; `stream`, no room under its stream's `bound`; `kept-free`, no room past what its stream's other labels hold reserved and do not use, naming those `labels`; `host`, no room under the host's `bound`; `pool`, no usable account of its pool, with `until`, the soonest time an account of the pool is neither spent nor past its threshold, `null` where each is only at its bound; else `turn`, its turn, with `ahead`, how many stages ahead of it in that order can start now, `0` where the next settle starts it. A stage whose pool holds no account of its program waits for none: it is refused ([a pool that cannot run a stage](/guides/agent-settings/#a-pool-that-cannot-run-a-stage)). |
| `queue` | the stages waiting for room, in the order they start, each with its stream, its `label`, its priority, `since`, and `wants`, the one reason that holds it, the first of these, by `room`: `conversation`, a process that runs the conversation its start would carry, each in `processes` by its `pid` and `started`, or `unread`, what flume could not read of whether one does; `rule`, a rule of its place's launch that could not be read, its `rule`, `<name>@<version>`, and `why`; `paused`, its stream, which the live control `control` paused for the `drive`'s places; `stream`, no room under its stream's `bound`; `kept-free`, no room past what its stream's other labels hold reserved and do not use, naming those `labels`; `host`, no room under the host's `bound`; `pool`, no usable account of its pool, with `until`, the soonest time an account of the pool is neither spent nor past its threshold, `null` where each is only at its bound; else `turn`, its turn, with `ahead`, how many stages ahead of it in that order can start now, `0` where the next settle starts it. A stage whose pool holds no account of its program waits for none: it is refused ([a pool that cannot run a stage](/guides/agent-settings/#a-pool-that-cannot-run-a-stage)). |
| `streams` | each stream: `name`, `session`, the session its agents open in with `from`, `stream`, `stream-name` or `own`; `known_as`, the name its terminal knows that session by, left out where it is the session's own; `multiplexer` and `terminal_app`, each its `profile` and `from`, `stream`, `host` or `neither`; `view`, its `view`, `terminal` or `app`, and `from`; `title`, its `title` and `from`, `stream` or `stream-name`; `priority`, `running`, `holding`, the starts behind `running` as the host's `holding` gives them, `bound`, `room` and `queue`, `bound` and `room` `null` where the stream has no bound of its own; `starts`, each live start that `running` counts, from the same read, with its `place`, `stage`, `start`, its number, and `label`, the label it started under, left out where it started under none, so `running` is their number; `labels`, each with its `name`, `owed`, what of the stream's agents it is owed, `reserved`, those it holds reserved, `running`, `holding`, the starts under it behind `running`, and `waiting`, and `reserve` and `keep_free`, the same numbers as `owed` and `reserved` under the names a label's table gave before them; `answerer`, the role standing behind it as the sources declare it, `{"stands":{"address":…,"source":…}}`, or `{"contested":{"roles":[…]}}` where two or more each declare to, so none does, left out where no role stands behind it; `sessions`, each session it names for its kinds and their stages, `name`, `kinds` and `stages`, each `name`, the kind or `<kind>.<stage>`, and `layer`, `managed` or `local`, `kinds` or `stages` left out where it names the session for none; `faults`, each of its tables for a kind or a stage that refuses the starts that read it, `table`, its dotted key, and `refused`, the refusal's words; `reserves`, whether what its labels are owed is held: `held`, `passed-over` where the stream states no bound, or `none` where it gives no label a share; `refused`, why its labels, its multiplexer or its terminal app refuse it, `null` where none does; `view_refused`, the terminal app's refusal alone, which refuses its `flume open` and none of its stages, left out where it holds none; `pool`, the pool its agents take their accounts from, its own or the host's, and `pool_from`, `stream` or `host`, where it came from, each left out where neither names one; `threshold`, the whole percentage it states on its pool's accounts, left out where it states none; and `past`, each account of its pool that the stream's threshold holds past, read at the stream's threshold alone, with its `account`, the `window` that holds it and `until`, when that window stops holding it, left out where none is; and `waiting_on_caller`, each stage of its live places that waits to start on its caller's word or on its place's failed readiness, the earliest first, with its `place`, `stage`, `label`, `priority` and `waits`, as the stage's own gives it; its `queue` keeps the stages waiting for room alone |
| `pools` | each pool: `name`, `strategy`, `threshold`, `100` where the pool states none, and `accounts`, each account's `name`, `program`, `running`, `holding`, the starts on it behind `running`, `bound` and `spent_until`, `null` where it is not spent or a reading ended its pause, the account taking no start before it; `spent_unread`, while it is spent for an hour because flume read no reset in its agent's words or its reading, those words; `spent_window`, left out while none, while it is spent until its reading's reset because flume read none in its agent's words, `window`, that window, and `words`, those words; `reading`; `usage_unread`, left out while none, why the host's reading in the file its `usage` names was not read, naming no path; `past`, while it is past its threshold by its reading, or by the older of its two readings where the newer gives no window of that reset under the threshold, `window`, the window that holds it, and `until`, when that window resets, or, for a window that names no reset, when its reading stops being fresh, the account taking no start before it; `home`, the account's configuration home: the value its `env` gives the variable its program's profile names, Claude Code's `CLAUDE_CONFIG_DIR`, with its `~` and each `$VAR` read against the host user's login environment as a start reads it, and `null` where its `env` gives none or an empty one, or its program's profile names no variable, its agents then running their program's own default home; and `home_unread`, left out while none, why it has no home where the login environment lacks a variable the value names, naming the variable and the one lacking and no value. The home is the one value of an account's variables status gives. A `reading` is `read_at`, when it was read, `age`, how many seconds ago at the host's clock, `agent`, the identity of the agent whose session reported it, `session`, that session, left out where its record named none, `host`, `true` where it is the host's reading in the file the account's `usage` names, newer than its sessions', with no `agent` or `session`, left out otherwise, `fresh`, whether it was read less than fifteen minutes ago, and `windows`, each with its `name`, `used`, the percentage used now, which is the reading's, or `0` once its reset has passed, `resets_at` where the reading gives one, `reset`, `true` where that reset has passed and no reading has come since, left out otherwise, and `past`, whether that window holds the account past its threshold now; or `unread`, why there is none: `no session flume started has reported its windows`, or `its program's profile gives no windows` |
| `watch` | the watch a caller keeps over the host, `{"bound":{"seconds":…}}`, the bound its newest `flume settle --every` stated, whose settles settle the places where something is pending; or `none` where no caller keeps watch, and every command of flume's that acts settles the places where something is pending first |
| `watch_settled` | when the newest `flume settle --every` began, by the host's clock; left out where the host holds no watch |
| `watch_ended` | when that settle ended, by the host's clock; left out while it runs, where its command died before it ended, and where the host holds no watch |
| `watch_lapsed` | when the watch lapsed, twice its bound after its newest settle ended, or after it began where its command died before it ended, given while flume runs attended after one; left out while a caller keeps watch or where none ever has |
| `terminals` | each multiplexer the host binds, the host's own first, then each stream's by the stream's name, each once: `profile`, `kept`, what a tidy kept there, read from flume's records as `terminal_kept` is, and `watch`, `none` for every one, since no multiplexer keeps watch or settles |
| `bases` | for each repository and base, its places running, asking, waiting on their caller and stalled, and the line shown in herdr |
| `undelivered` | each message no one confirmed at the address of a place whose work is over: its `address`, `key`, `from`, `at` and `line`, `expired`, `told`, whether flume told its sender, and `confirm`, the command that ends it; left out where there is none |
| `addresses` | each role's address with ends pending, every address a source gives an agent that already runs, pending or not, every address whose standing role's place stands, and the answerer's run whose stall reached no one: `address`; `role`, the run's entry as its source declares it, with `stream`, the address's stream it runs in, `null` for any other address; `run`, the place of its run that stands; `pending`, each end with its `place`, `key` and `what`; `messages`, each message at it that is not confirmed, as a place's `messages` give one; `reporting`, each place whose work is not over that reports to it; `unwoken`, why its run was not woken, `null` for an agent's address; `carried`, its source and `answers`, where its source declares it carried to another host; `wakes_nothing`, why nothing is declared for it, as no source declares it or its entry is at fault; `stalled`, the newest stall of its run that reached no one, since the run is its own stream's answerer, with its `place`, `key` and `what`; `standing_role`, where the address's standing role's place stands, its `place` and `hibernating_since`, left out while it does not hibernate; and `standing`, `null` for a run's address, else `agent`, the name the multiplexer knows it by, `stream`, `session`, its `name`, left out for the multiplexer's own, and `from`: `role`, the entry's own, `stream`, `stream-name` or `own`, `terminal`, the profile the stream's multiplexer names, `null` where the host declares no such stream, and `found`, what the multiplexer found when asked: `{"one":{"at":…,"state":…}}`, the agent at the session name a notice reaches it by with its state, `working`, `waiting`, `asking`, `stopped` or `unknown`; `"none"`; `{"several":{"count":…}}`; or `{"unread":{"reason":…}}`, in the multiplexer's words or flume's |
| `expired` | each end expired for a recipient on the host, of every place, a tidied one among them, read from one read of each store's delivery events: its `place`, `key`, `delivery`, the `drive` whose store holds it, the `recipient`, `known`, `false` for a name never confirmed under, and `expires_at`. An expired end is never dropped: it stays pending until its recipient confirms it |
| `terminal_kept` | what a tidy kept in the host's own multiplexer because something flume did not make holds it, read from flume's records as the last tidy found it, with no call to the multiplexer: a herdr tab's record's `kept`, a workspace's, where no live place's tab is recorded in it, and a Rex window's or Rex session's. A record goes once a show, an open or a tidy hears its workspace, window or Rex session gone |
| `terminal_setup` | what the host's own multiplexer's configuration lacks for flume's plugin there, each in words a person acts on, naming the file read: under herdr, the popup's `[[keys.command]]` entry or the sidebar rows' `$flume`, as the plugin's startup read herdr's configuration for each server still running; empty where nothing is missing, no server's startup wrote any or the terminal reads none |
| `configuration` | the host's configuration: `local`, its local layer's `state`, `no-file`, `taken` or `not-taken` with each of its `keys` the local layer may not set or its `fault`; `values`, every value by its dotted `key`, as TOML writes it, with its `layer`, `managed` or `local`, an account's variables `<set>`; `passed_over`, each local `key` a `pin` holds; and `left_out`, only while the local layer is not taken: its `file` and its `faults`, each with the `line` and the `key` where the file gives them and `words`, what is wrong and what would be right, a value that could be a secret given as `<set>` |
| `sources` | each source of kinds the host declares, read when asked: `name`, `source_file`, `kinds_dir`, `kinds`, the identity of every package its directory holds, and `cannot_read`, the fault where the file or the directory cannot be read; `roles_file`, the roles file it names; `roles`, each address it declares; `roles_refused`, each `address` it declares nothing for with the `reason`; and `roles_cannot_read`, why its roles file declares no role, each left out where it has none |

Each repository the ask named:

| Field | |
|---|---|
| `repository` | the repository's folder |
| `binding` | `{"read":{…}}`, the binding at the default branch as the repository holds it: `branch`, `revision`, `from`, `origin` where read as `origin` was last fetched or `local` for the repository's own branch, `declaration`, `.config/flume.toml` where that revision holds it and `null` where not, and `binding`, the profile its `[profiles]` names for `place`, `change` and `merge_queue`, each `null` where none; or `{"could_not_read":{"reason":…}}` |
| `merge_queue` | `profile`, the merge queue the binding names, `null` where none; `ready`, whether flume has that profile and it lands the default branch; and `words`, what is missing where it is not ready, left out where it is: the declaration or its `merge_queue` missing, a profile flume does not have, or the merge queue's own words, such as its policy file missing |
| `context`, `context_unread` | each source of context there, the repository's and the host's, as a place's `context_sources` gives one, or why the repository's could not be read; each left out where there is none |
| `kinds` | each kind flume can run there, flume's own, the repository's, and each its lock records from a source of the host: `kind`, its identity; `lands`, `null` where flume could not read it; and `refused`, the words a launch of it is refused with by the binding, left out where none: a kind that lands while the merge queue is not ready, or one that reads a change where no change profile is bound |

## The answer of flume prompt --json

```json
{"prompt":{"place":"…","stage":"…","text":"…","standing":"…"}}
```

`text` is the prompt that the stage would be sent, and `standing` the
standing prompt that its agent would start with. `standing` is left out
where there is none, and where the agent's program takes none and `text`
begins with it.

With `--start <n>` it gives what that start was given:

```json
{"given":{"place":"…","stage":"code","start":2,"secrets_hidden":false,
  "sessions":[{"resume":0,"started_at":1767225600,"standing":"…","text":"…",
    "parts":[{"in":"standing","source":"goals","at":[0,412]},{"in":"prompt","source":"kind","version":"3","at":[0,96]}],
    "sent_at":1767225603}],
  "messages":[{"kind":"message","at":1767225900,"from":"east/ops","words":"…","read_at":1767225960}]}}
```

| Field | |
|---|---|
| `secrets_hidden` | whether `<secret>` stands for a secret in any text here; the agent got the whole text |
| `sessions` | the start's first session, `resume` 0, then each resume: `standing`, left out where there was none and where `text` begins with it; `standing_not_kept`, `true` where an older Flume kept nothing of it; `text`, the first prompt; `parts`, left out where an older Flume kept none; and `sent_at`, left out where it was never sent |
| `parts` | the parts of both prompts in their order: `in`, `standing` or `prompt`, the text that it stands in; `source`, as `goals`, `intent`, `brief`, `kind`, `settings`, `words`, `answer`, `message`, `amendment`, `change`, `setup`, `said`, `flume` for Flume's own words, or the name of a source of the stage's context; `version`, left out where that source has none; and `at`, its first byte in the UTF-8 text as it is shown here and the byte after its last |
| `messages` | each message that the agent got after its prompt, in order of time: `kind`, `message`, `amendment`, `answer`, or `typed` for what a person typed in its terminal as the answer to its question; `at`, when it was sent; `from`, left out where nobody is named; `words`; and `read_at`, left out where the agent was told of it and has not read it |

## The answer of flume wake --json

```json
{"woken":{"address":"east/ops","woke":"launched","place":{…}}}
{"held":{"address":"east/design","standing":{…},"pending":[{…}]}}
```

`woken` answers a run's address: `woke`, `launched` where this wake
launched the run, else `live` or `waiting` for the run that stands, and
`place`, that run's place as status gives one. `held` answers an
address an agent already holds, where nothing was launched: `standing`
and `pending` as the host's `addresses` give them, read in the same
ask.

## The answer of flume inbox --json

```json
{"inbox":{"recipient":"east/ops","ends":[{…}],"waiting":[{…}]}}
```

`ends` gives each end pending for the recipient, each recorded handed
to it by the inbox: `place`, `kind`, `name`, and `end`, as status's
`ends` gives one, its `key`, `delivery` and `drive` among it; `confirmed`,
`true` where this inbox confirmed it, as `--confirm` does; and
`expired`, whether its span has passed for the recipient. An end not
confirmed is given again by the next inbox. `cannot_read` gives each
store the inbox could not read, its `drive`, left out where the host's
drives could not be read, and `why`; and `not_handed` each delivery it
read and could not hand over, its `key` and `why`, owed still. Each is
left out where there is none. `waiting` gives each place that waits on its caller and
on the recipient, marked nothing: `place`, `kind`, `name`, `stream`;
`brief`, its brief's first line that holds anything, trimmed, left out
where it has none; `waiting_on`, the move as status gives it;
and `stop_short`, where the move answers one, its `words`, `needs`,
`key` and `addressee`.

## The answer of flume list --json

```json
{"list":{"places":[{…}],"streams":[{…}]}}
```

Read from each place's state, a live agent's asking mark, and each
stream's multiplexer once, as [`flume
list`](/reference/commands/#flume-list) says. A field the place or
the stream has none of is left out. Each place, by repository, then by
`<kind>--<name>`, one that landed or was dropped only under `--all`:

| Field | |
|---|---|
| `place`, `repository` | the place's location, which a tidied place gives with when it was tidied, and its repository |
| `name` | `<kind>--<name>` |
| `title` | the title that the place's launch gave, which `line` does not hold; left out where it gave none |
| `kind` | `<kind>@<version>` |
| `stage` | the stage the place's line names, without a repeating stage's group; left out for a place that is not live |
| `state` | the place's state in its line's words |
| `waits_on` | whom the place waits on: `caller`, `host`, `session`, a process that runs the conversation its waiting stage's start would carry, `merge_queue`, or `places`, a base place's while a place on its branch is live |
| `kept` | what keeps a place whose work is over, in its line's words: `kept by <step>`, `kept holding work`, `kept holding a lock`, `kept holding work and a lock`, `kept while its agent runs`, `kept while its session runs`, `kept unread`, `being tidied` or `tidied` |
| `line` | the parts but the title joined by ` · `, as `flume list` prints it for a place with no title |

Each stream, in status's order:

| Field | |
|---|---|
| `stream` | the stream's name |
| `session` | `name`, `null` for the multiplexer's own, and `from`: `stream`, `stream-name` or `own` |
| `multiplexer` | `profile` and `from`: `stream`, `host` or `neither` |
| `runs` | what the multiplexer read of the session: `{"runs":{"name":…}}`, `{"not_running":{"name":…}}`, each with the name the multiplexer knows it by; `{"no_part":{"reason":…}}`, where it holds no session; or `{"unread":{"reason":…}}`, where it could not read it, in its words |
| `uncarried` | in place of `runs`, why no multiplexer was asked: the stream's names no profile flume carries |
| `sessions` | each other session the stream names for a kind or a stage, by name: `name`, and `runs` as above, read in the same reading as the stream's own; left out where the stream names none |
| `line` | `<stream> · session <name> · <runs>` and each other session after it, as `flume list` prints it |

The JSON only ever gains fields, so a tool reading it keeps working
across releases.
