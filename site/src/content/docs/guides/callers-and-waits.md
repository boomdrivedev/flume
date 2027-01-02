---
title: Callers, waits and ends
description: Who answers a place and is told how its stages end, how one notice says what waits, a message to an agent or a role, flume wait and flume inbox, a stage its kind has wait, stops short and a question put to a role, the agent kept open for its answer, the answer taken once by its key, retries and stalls.
sidebar:
  order: 4
---

A caller is whoever launches a place and acts on it after: you at a
shell, a session running `/launch`, or a tool of your own. flume runs
the kind through on its own and tells the caller each end. It waits on
the caller only where its kind, a question or a failure says so, and it
says which, since when, and in whose words.

## Who answers a place

Each place has recipients, who are told how its stages end. A launch
takes them from the first of these that gives any:

1. `--recipient`, once per recipient: a terminal's session by its name,
   or a role's address, `<stream>/<role>`, of any stream
   ([roles and wake](/guides/roles-and-wake/));
2. `$FLUME_RECIPIENT` in the launching command's environment;
3. the terminal session the launch ran in: under herdr,
   `herdr:<pane>@<8 hex>`, the pane that ran `flume launch`, its server
   named by the first eight hex digits of the SHA-256 of its socket's path;
4. the answerer behind the place's stream, the role a source of the host
   declares to stand behind it
   ([the answerer behind a stream](/guides/roles-and-wake/#the-answerer-behind-a-stream)).

A launch that finds none of the four is refused, with nothing made, so
no place runs with nobody to tell:

```console
$ flume launch --kind fix --name the-parser-reads-tabs --brief "The parser drops a tab after a quote."
refused: the launch finds no one to answer it: it names no --recipient, $FLUME_RECIPIENT is unset, the terminal names no session it runs in, and no source of the host declares a role standing behind the stream default; give it one of the four
```

A launch is refused too where it would take the answerer and two roles
stand behind its stream, naming both, and where it names a role's
address that no source declares, or two declare, while no answerer
stands behind its stream. Where an answerer stands behind it, such a
launch is taken: the address's ends stay pending, status says it wakes
nothing, and its questions reach the answerer at their stall.

The recipients are fixed at the launch, and status gives them with
where they came from:

```text
  recipients: east/operator, from the stream's answerer, declared by acme
```

Three more may hear of a place's question, each in its turn:

- **the role its question names.** A stage's agent may put one
  question to a role of any stream, `flume needs --to <role>`, and that
  role alone is told ([stopping short](#stopping-short));
- **the answerer behind its stream**, at its stall, besides its
  recipients and the role its question named ([stalls](#stalls));
- **whoever answers it once**, by the question's key
  ([the answer's key](#the-answers-key)).

`flume wait` and `flume inbox` act as a recipient the same way:
`--recipient`, else `$FLUME_RECIPIENT`, else the role a role's run
serves, else the terminal session the command runs in.

## Ends

flume records an **end** each time something a caller would act on
happens:

| End | What it says |
|---|---|
| `<stage> delivered` | the stage's deliverable exists and its agent is quiet |
| `<stage> finished` | a conversation, or a `manual` stage that waited on its question or for your finish, ended by `flume finish` |
| `<stage> finished with no deliverable made` | a stage that waited on its question, ended by `flume finish --owes-nothing`; its words name who said that it owes nothing |
| `<stage> needs an answer` | the agent stopped short with a question, in its words, and until when its agent is kept open for the answer; the inbox adds both ways on, `flume retry <place> --words "<answer>"` and, where what stands is right as it is, `flume finish <place>` |
| `<stage> found work` | the agent stopped short with work a stage before its own must do again, in its words; where it waits on an answer, until when its agent is kept open for the answer |
| `<stage> never begun` | the agent never said it started, or never took its prompt; one that says so later goes on, its stage begun |
| `<stage> agent outlives its start` | the start closed never begun, and past the stage's limit its agent is not quiet, or the terminal has not answered whether it runs; it holds its room, and flume does not end it ([an agent that outlives its start](#an-agent-that-outlives-its-start)) |
| `<stage> lost` | the agent stopped with nothing delivered; a conversation's goes on in its session at a retry ([a lost conversation](#a-lost-conversation)) |
| `<stage> idle, ended short by flume` | the agent stayed quiet past the stage's limit with nothing delivered and nothing said, so flume ended the stage short needing an answer, in its words; the inbox adds `clear: flume retry <place>`, the one command that clears it, and the agent is kept open for an answer as for a stop-short |
| `<stage>'s session does not go on, ended short by flume` | a retry of an elaboration's lost talk could not go on in its session; its words say why, and one more retry tries the session again, or starts a new agent where it still can't go on |
| `<stage> stuck` | the agent stayed quiet past the stage's limit with nothing delivered |
| `submission landed <commit>` | the merge queue landed the place's submission; its notice adds the commit that was sent, and says that the work goes on where the branch holds more or a stage runs again |
| `submission failed` | the merge queue's checks failed, or the work conflicts with its base, with the merge queue's words and any contested files |
| `submission withdrawn` | the submission left the merge queue without landing |
| `flume took submission #<id> out of the merge queue` | the submission was of a commit that came after your `flume finish`; the line gives that commit and the one you finished, and `flume finish <place>`, which submits it |
| `submission refused` | the merge queue refused the submission |
| `earlier submission <n> <outcome>, submission <n+1> made since` | a submission before the place's last one landed, failed, conflicted or was withdrawn, and moves the place no more |
| `stalled: <move>` | the place waited on its caller past its bound |
| `dropped`, `done` | the place was dropped, or declared done; sent as no notice, it waits for each recipient that is no role's address ([the end of a place's work](#the-end-of-a-places-work)) |
| `its run failed: <why>` | a command's run failed, and its kind, which lands nothing, ends there; it stands in place of `done`, is keyed `over/done` as that is, and names the run, its exit and where its output lies |
| `nothing was left to do` | the place held no change against its base, so flume submitted nothing and its work is over as `done`; its words name the base, its revision and the last commit of the place's branch |

Each end is a **delivery** to each of its recipients, recorded once in
the store of its place's drive by the write that records the end, and
**pending** for each recipient from that commit, with the cloud away
too, until that recipient confirms it by its key. A hand-over delivers nothing: a recipient that was handed an end
and stopped before it acted on it is handed it again by its next inbox,
and the end stays pending until it confirms it.

A **notice** tells a recipient that something waits for it. It is one
line in the recipient's session, whatever waits, ends and messages
together, and it names the oldest of them and the command that reads
them all:

```text
flume: 2 wait for me. fix--the-parser-reads-tabs (The parser drops a tab after a quote.) code delivered. Read them: flume inbox --recipient me
```

The recipient reads each whole by [`flume inbox`](#flume-inbox), which
gives an end with the command that shows its place, a question with how
to answer it, and each with the command that confirms it.

One notice stands at a time. What comes while it stands waits for the
next one, and once the recipient has read its inbox, the next end or
message is told at once. A notice nobody read is posted again after ten
minutes, then after twice as long each time, a day at most. Something
new sets the wait back to ten minutes, counted from the last notice. An
agent at work gets no second line until it ends its turn, and one that
asks a person a question gets none until its question is answered.

How the line gets in depends on the recipient:

- **An agent flume started whose program takes a line by a channel of
  its own**, as Claude Code does by [its session's
  inbox](/guides/claude-code/#how-a-notice-gets-in), reads it at work
  or at rest, and what you typed into its pane stays as you left it.
- **Any other agent flume started** has the line typed into its pane by
  the multiplexer, only while it waits and asks nothing. A conversation's
  pane is a person's, so flume types nothing there: what waits is in the
  prompt of its next session.
- **A session of your own, or a standing agent**, has the line typed
  into its pane by the multiplexer while it waits. A recipient at work,
  asking a question, or one the multiplexer cannot read or find gets
  nothing typed, and a later settle tells it.

Under the printed command flume types nothing. flume claims each end and
message at flume host before it posts, so two settles at once post one
line.

A fresh agent's prompt carries everything still pending at its address,
each item with when it was recorded, how long ago, and the command that
confirms it, so an agent can judge an old message for what it is. A
resumed session's prompt carries what it has not read.

Status shows each end, whom it was handed to, and whom it is pending
for, each recipient under it with when its last notice was posted:

```text
  ended stage/code/1/delivered: code delivered; handed to me; pending for me
    me: pending, noticed at 14:22
```

A recipient confirms an end by its delivery's key, which the inbox, a
wait and status each give with the command that confirms
it as that recipient:

```console
$ flume confirm fix--the-parser-reads-tabs/0a1b2c3d/stage/code/1/delivered --recipient me
fix--the-parser-reads-tabs/0a1b2c3d/stage/code/1/delivered confirmed by me at 1794150120
```

A recipient holds one **position** in each store: one in the store of
each drive, and one in the store of the host, which belongs to no
drive, never syncs, and holds every message: a confirm
moves its position in the store that holds the key, delivering each
earlier delivery of that store owed to it, and leaves its positions in
the other stores where they stood. `flume inbox --confirm` and `flume
wait --confirm` confirm what they give as they give it, in each store,
so a caller that acts on what it collects does it in one call. A place whose work is over keeps only its record while an
end of it stays pending, and the record goes once each end is
confirmed by each recipient.

An end nobody confirms is never dropped. Once the host's span,
`[host] ends_expire`, a week where unset, passes since the end was
read, status shows it **expired** with its recipient, and the host's
status lists every expired end. A name nothing was ever confirmed under
shows as never confirmed, so a misspelt recipient stands out, and the
operator confirms its ends as that name:

```text
  ended submission/1/landed: submission landed d185a879b51dba33555c036392b50443f4dfc5e8; pending for bomdrive
    bomdrive: pending, expired since 1794754920, never confirmed
```

## flume wait

`flume wait <place>` waits as a recipient on one stage's end,
`--stage <stage>`, or on the submission's outcome, `--submission`:

```console
$ flume wait fix--the-parser-reads-tabs --submission --recipient me --confirm
~/.local/share/flume/places/f5f5e14159a8/fix--the-parser-reads-tabs submission landed d185a879b51dba33555c036392b50443f4dfc5e8 for me: handed over and confirmed by this wait
```

- An end pending for the recipient is answered at once and recorded
  handed to it by the wait. It stays pending until the recipient
  confirms it, as `--confirm` does with the hand-over.
- One the recipient confirmed is answered as read, handing nothing
  over.
- Otherwise the wait follows the host's state until an end comes, or
  until `--timeout` passes, as `<n>`, `<n>s`, `<n>m` or `<n>h`.
- A wait on the submission goes on while the merge queue holds the
  branch, since the submission has not ended.

It exits `0` for a stage delivered or finished or a submission landed,
`2` for any other end, and `3` for still waiting when the timeout
passes. flume keys a wait by the place, never by a process or a pane, so
a caller whose session restarted waits again and loses nothing. While
a caller keeps watch over the host, `flume settle --every`, the wait
only reads; while none does, it settles the places where something is
pending before each reading after its first.

## flume inbox

`flume inbox` gives every end pending for a recipient, on every place
of the host, and records each handed to it. It confirms nothing: the
next inbox gives them again, until the recipient confirms each, by
`flume confirm` or by `--confirm`, which confirms each as it gives it:

```console
$ flume inbox --recipient me --confirm
fix--the-parser-reads-tabs code delivered [stage/code/1/delivered]; read: flume status ~/.local/share/flume/places/f5f5e14159a8/fix--the-parser-reads-tabs; confirmed
$ flume inbox --recipient me
nothing pending for me
```

Beneath what it collected, the inbox gives every place that waits on
its caller and on the recipient: one it is a recipient of, one whose
stop-short named it, or one whose stall reached it as the answerer
behind its stream. Each comes with the move it waits on and since when,
the stop-short's words and key, and the role it named. The inbox marks
nothing for these, so a recipient that collected a question and then
restarted still finds it:

```console
$ flume inbox --recipient east/ops
nothing pending for east/ops
change--plan (one of two designs), in east, waits on east/ops; read: flume status ~/.local/share/flume/places/f5f5e14159a8/change--plan
  waits on its caller to retry construct (answer) since 1793287734: Which design does the brief mean?
  its stop-short stage/construct/1/ended-short needs an answer, asking east/ops
```

A session that starts runs it to catch up on what it missed. Under
herdr, flume's Claude Code plugin does that at a session's start, as the
pane the session runs in, confirming on receipt, and hands the agent
what the inbox gives
([a session of your own](/guides/claude-code/#a-session-of-your-own)).
Reading `flume status` hands nothing over and confirms nothing.

### The end of a place's work

A caller that reads a place's last state from flume, rather than from a
notice in a pane, names itself one more recipient at the launch, by a
name no pane holds, as `--recipient ci`. Naming any recipient drops the
defaults, so it names the others the place's ends are for beside it:

- flume sends a name no pane holds no notice. Each end of the place
  waits for it until it confirms it, as for a recipient whose session is
  gone.
- A drop or a done is an end too, keyed `over/dropped` or `over/done`.
  flume sends no notice of it to any recipient, and wakes no role for
  it. It waits for each recipient that is no role's address, and for no
  one where every recipient is one.
- A place that would be submitted and holds no change against its base
  ends with nothing submitted, keyed `over/nothing` in place of
  `over/done`. No caller asked for this end, so flume sends it as it
  sends a stage's: by a notice to each recipient, a role's address among
  them, whose run it wakes. A wait on the submission answers it, and
  exits 0.
- Once the place is tidied, its record stays while an end is pending,
  so `flume status <place>` still reads it:

```text
  recipients: me, ci, from the launch
  ended stage/code/1/delivered: code delivered; handed to me; pending for ci
    ci: pending
    me: confirmed at 1794150120
  ended submission/1/landed: submission landed d185a879b51dba33555c036392b50443f4dfc5e8; handed to me; pending for ci
    ci: pending
    me: confirmed at 1794150130
```

The caller then collects and confirms them by naming the place:

```console
$ flume inbox fix--the-parser-reads-tabs --recipient ci --confirm
fix--the-parser-reads-tabs code delivered [stage/code/1/delivered]; read: flume status ~/.local/share/flume/places/f5f5e14159a8/fix--the-parser-reads-tabs; confirmed
fix--the-parser-reads-tabs submission landed d185a879b51dba33555c036392b50443f4dfc5e8, sent at 5b0f3c7e92a41d86c0e7f1b2a9d4836e57c1f02a [submission/1/landed]; read: flume status ~/.local/share/flume/places/f5f5e14159a8/fix--the-parser-reads-tabs; confirmed
```

An inbox naming a place collects that place's ends alone, from the
records `flume status` reads under the name: the place's own, else
those kept once it was tidied, `<place>@<at>` naming one. It reads
them before it moves anything on, so it collects what the caller read
and nothing tidied since. A name under which no record stands is
refused, and nothing is handed over. A `flume wait` as that name
collects the end it waits on too. The next settle removes the record
once every end of it is confirmed by each recipient, and lets go of
their deliveries. A caller that never confirms keeps the record on the
host, its ends shown expired once the host's span passes; `flume drop`
of it is refused while an end is pending, naming each recipient and
`flume confirm`.

## A stage its kind has wait

Work has no hold: no command, option or word stops a place's next stage
or its submission. A kind can say that a stage waits for its caller, by
`wait = true` in the stage's declaration
([a kind's fields](/reference/configuration/#the-kind-format)). The
place runs through to that stage and starts nothing there until a retry
names it:

```console
$ flume launch --kind release --name spring --brief "Release what main holds."
launched ~/.local/share/flume/places/f5f5e14159a8/release--spring
~/.local/share/flume/places/f5f5e14159a8/release--spring: release@1 (repo), live
  branch release/spring from main, head d185a879b51dba33555c036392b50443f4dfc5e8
  stage publish: waiting_on_caller, started 0 times
  submission: none, submitted 0 times, sent back 0 times
  waits on its caller to retry publish (kind_waits) since 1793287734: its kind has publish wait for its caller
  recipients: me
$ flume retry release--spring --stage publish
```

The wait is a question to the caller as any other: it stalls past its
bound, and the answerer behind the place's stream is told. A stage that a submission's failure or found work
sends the place back to waits again where its kind has it wait. It keeps
those words, and the retry that names it gives them to its agent.

Once the last stage delivers, the submission is made. It waits on
nothing but its merge queue, the policy that queue lands by, or a
question to its caller.

## A stage that waits on its context

A stage starts only with [what it lists](/guides/kinds/#what-a-stage-starts-with).
While the command of a [source](/reference/configuration/#context) that it
asks fails, the stage waits with no agent. It holds no room and no
account, and other stages start past it. The place waits on its caller,
and `flume status` says which source failed, the file that sets it, the
program that its name found and the program's last words:

```text
waits on its caller to retry plan (context): the source handbook of its context, set in .config/flume.toml, could not be read: /opt/bin/handbook: it exited 2: no store for the drive. flume asks it again by itself, and a retry asks it at once
```

The caller gets one notice of it, once the wait stalls. Mend what the
words name: the command on the repository's default branch, or what it
needs on the host. The stage then goes on by itself. flume runs the
command again a minute after it failed, once there is room for the
stage, and before that where the sources changed, a message came for the
place, or a retry asked for it. A stage whose sources cannot be read at
all, such as for a key that flume does not know in `[context]`, waits
the same way.

## Stopping short

An agent that cannot deliver says why, from inside the place:

```sh
flume needs "Which README, the root's or the parser's?"
flume needs --found "The tokenizer test depends on a fixture nobody committed."
```

`flume needs` runs only in an agent flume started, with its start's
secret. The stage ends short with the words whole, and status says
whether it needs an answer or found work:

```text
  stage code: ended_short, started 2 times, saying: Which README, the root's or the parser's?
  waits on its caller to retry code (answer) since 1793287841: Which README, the root's or the parser's?
    its agent kept open for the answer until 1793291441: retry with --words, or message it
  ended stage/code/2/ended-short: code needs an answer; pending for me
```

A question starts no next stage: the place waits on its answer. Found
work is work a stage before the agent's own must do again. From the
kind's last stage it starts the kind's fix round on its own, as a failed
submission does, where the fix round is a stage before it, as a
change's `code` is before its `verify`
([kinds](/guides/kinds/#how-a-kind-runs-through)). From any other
stage, and from a last stage that is its kind's fix round, as fix's and
chore's `code` is, no stage before it can do the work again: the place
waits on its answer as a question does, the findings its question.

A stop-short is a stage's agent's one way to ask. Every prompt's way to
stop short says so: the agent writes no card and no message to a person
itself, since whoever answers the question decides whether it is a
person's ([prompt parts](/reference/prompt-parts/#what-flume-adds)).

### Asking a set

Where the answers can be picked, or there is more than one thing to
settle, the agent asks a set of questions in place of the words, from a
file or, with `-`, from standard input:

```sh
flume needs --set asked.json
```

```json
{
  "questions": [
    {
      "id": "who", "text": "Who may give a refund over £500?", "answer": "one",
      "options": [
        { "id": "second", "label": "A second person", "detail": "Anyone else on support says yes first." },
        { "id": "lead", "label": "The team's lead", "detail": "The lead of support says yes first." }
      ],
      "advice": { "option": "second", "why": "A second person is there on each shift." }
    },
    {
      "id": "days", "text": "Within how many days?", "answer": "number",
      "least": 1, "most": 90, "unit": "days",
      "only_if": { "question": "who", "option": "second" }
    }
  ]
}
```

A question is answered by `one` or `several` of its options, by a
`number`, or in `words`, as where it does not say. `flume needs --help`
gives every field. flume refuses a set that nobody could answer, such as
one whose `only_if` names no option, and says what to mend. The stage
goes on, and the agent asks again.

`flume status` and the inbox show the parts in plain words, and an
answer in words is taken as for any question. A member can also answer by
picks. flume holds them to the set first: each question that must be
answered is, a question behind an option has an answer only with that
option, and a number and a count lie within their limits. A person can
always answer in their own words. Picks that do not fit are answered not
done, with why, and change nothing. The agent gets the answer as one
text:

```text
Who may give a refund over £500? A second person. On a weekend, the lead.
Within how many days? 14 days.
```

The text names each question of the set. One that the person left empty
reads `Left empty.` after its words, and one that was never shown, since
its option was not picked, reads `Not asked.`

### Asking back

Where a question needs a word from the agent before you can answer it,
ask back:

```console
$ flume retry change--refunds code --ask-back --words "What does the second one cost?" --picked '{"who": {"options": ["second"]}}'
```

The question is over, with no answer, and it takes no move more. The
agent goes on in its session, kept open or asleep, and reads your words:

```text
The question: Who may give a refund over £500? …

The answer: none. Nothing is answered: the person asks back, and this question is over. They ask:

What does the second one cost?

Reply by asking the same set of questions again, with `flume needs --set`. In the set, `replies` holds what you say to each thing that they asked, and `follows` is the id of this question, 019ad3b0-1a00-7b11-8c22-3d44e55f6070
```

`--picked` keeps what you had picked till then beside the question. The
agent isn't told of it, since it is no answer. What the stage made before
you asked back still counts, so a stage that proposed a claim and is quiet
again waits on your round.

The set that the agent asks again holds the same `questions`, and two
fields more:

```json
{
  "questions": ["…"],
  "replies": [
    { "asked": "What does the second one cost?", "words": "An hour of a second person a week." }
  ],
  "follows": "019ad3b0-1a00-7b11-8c22-3d44e55f6070"
}
```

It is a question of its own, and takes an answer or another asking back.
Its text begins with each thing that you asked and the reply, in the inbox
and in `flume status`. flume refuses a set that holds one of the two
fields without the other, and one whose `follows` names a question that
nobody asked back on.

Only a question that an agent asked can be asked back on. A decision, a
wait and a stage that flume ended short itself take none.

### Asking a role

An agent's question may be another role's than the place's recipients':
a reading of a live system, say, where the place's owner plans the
work. Every prompt lists, after its way to stop short, each role the
agent may name, with what each answers in its source's words: every
role a source of the host declares with `answers`, the place's own
stream's first by the role alone, and every other stream's after by its
whole address. A role's run is not offered its own address.

```text
Where your words are for one of these roles rather than for the place's recipients, name it with `--to`, as `flume needs --to <name> "<words>"` or `flume needs --found --to <name> "<words>"`, the name written as listed here:
- `operator`: Whatever reaches the stream's work from outside it, and a question no role took up.
- `ops`: A live system: what is deployed, a credential, a deploy, a landing that failed.
- `west/ops`: A live system of the stream west.
```

```sh
flume needs --to ops "Which queue is deployed on the staging host?"
flume needs --to west/ops "Is west's deploy of the parser still running?"
```

A role alone, `ops`, is the place's own stream's; an address,
`west/ops`, is that stream's. flume reads the list from the sources at
each start, and records it with the start. A name the prompt did not
list is refused, naming those it did, and the stage goes on, so the
agent can ask again:

```text
refused: the stop-short names `design`, which its prompt did not list: it may name `operator`, `ops` and `west/ops`, or none
```

The stop-short's end goes to that role alone, in place of the place's
recipients: into its run's pane, or pending, waking its run in its own
stream. Status names the role it asked:

```text
  stage construct: ended_short, started 1 times, asking west/ops, saying: Is west's deploy of the parser still running?
```

Found work is work for a stage before the agent's own, not a question,
so status, the inbox and a session's words give the role a stop-short
that found work named as handed the words, not asked:

```text
  stage verify: ended_short, started 1 times, handed to west/ops, saying: The parser's tests fail on the staging queue.
```

A question only the caller can settle, a design choice, a ruling or a
fact outside the repository, is a stop-short that needs an answer,
never found work.

With no `--to`, the end goes to the place's recipients. flume reads
nothing of the words to choose a role: the agent picks, and a role that
takes a question not its own passes it on
([an answering run's way with a question](/guides/roles-and-wake/#an-answering-runs-way-with-a-question)).

## The agent kept open

The agent that stopped short needing an answer stays open for it, for
an hour unless its `keep_open` setting says otherwise ([how long an
agent is kept open](/guides/agent-settings/#how-long-an-agent-is-kept-open)).
Its stage still reads ended short, waiting on its answer. Its notice
says until when:

```text
flume: 1 waits for me. chore--tidy-the-readme (Say what the parser reads.) code needs an answer, its agent kept open for the answer until 1793291441. Read it: flume inbox --recipient me
```

While it is kept open, the agent holds the host's room, its stream's
and its account's, as a working agent does. An agent is kept open only
where its multiplexer can type words into a running agent: under herdr,
and never under the printed command, where its stage waits on a retry
as before.

### The answer in its session

While the agent is kept open, a retry with `--words` naming its stage,
or a message to the place, is the stage's answer. flume hands it to the
agent that asked. Under Claude Code it goes through the session's own
inbox, also while the agent works, so a line that you typed there and
did not send stays as it is. Where the agent's program has no inbox,
flume clears the prompt and types the answer once the agent waits, reads
it back as received, or sends it once more. The agent reads the question
and the answer:

```text
The question: Which README, the root's or the parser's?

The answer: The root's README.
```

```console
$ flume retry chore--tidy-the-readme --words "The root's README."
$ flume message chore--tidy-the-readme "The root's README."
```

Either way, the stage carries on in that session under the same start,
with everything the agent had read and decided. No agent starts and
none is ended, and the stage's start count does not move. flume records
the answer on the stop-short it answered, and status gives each answer
the stage's start took in its session beneath the stage:

```text
  stage code: begun, started 2 times
    answered by retry, received at 1793288012: asked Which README, the root's or the parser's?; answered The root's README.
```

An answer the agent does not take within ten minutes is refused with
nothing more typed, and the stage still waits on its answer.

The stage then runs as any running stage does. Its quiet limit runs
from the answer. It may stop short again: that is an end of its own,
delivered once, and its agent is kept open again for its own time. A
`flume wait` after an answer waits on that next end, never on the one
the answer answered.

A retry with no words is no answer: it ends the agent once quiet, or
with `--force`, and starts a fresh one with the question alone. To have
a fresh agent take your answer while the agent is kept open,
`flume stop <place>` it first, then retry with your words.

### Typing to the agent

You can also type to the agent in its own terminal, under Claude Code.
Nothing that you type closes its question by itself. With each prompt
flume tells the agent that its question is open, and the agent says what
your words are:

- **An answer.** The agent records it with `flume answered`, and the
  question closes everywhere, as with an answer from elsewhere. What it
  made since your prompt counts for its stage.
- **A part of one.** The agent says what is still open.
- **No answer**, such as a question back. The agent replies, and its
  question stays open.

flume reads your words from the session itself, and refuses a record
that rests on a prompt that no person typed or that came before the
question. The first answer that flume takes counts, wherever it came
from. Status says that it was typed in the agent's terminal, and on
which computer; it names nobody, since flume cannot tell who sat there.

An answer from elsewhere goes to the inbox of the agent's session, where
its program gives one. flume refuses it where the session does not read
it within a minute, but it still lies there. If the session reads it
later while the question is open, flume records it as the answer then,
with who gave it and when it was sent. Once the question is closed, it
changes nothing.

Nothing that takes your signature is done from the terminal: to accept,
send back or drop work, approve a plan or start work, use its button.

Each prompt starts the time that the agent is kept open anew. An agent
that commits, or proposes a version, while its question is open is sent
back once, to record your answer or to ask again. While your answer is
on its way, flume tells the agent so, and refuses a question that it asks
then.

A question stays open under its id until it is answered, its place ends,
or its agent asks another one. An agent that asks the same again has
asked nothing new: the same question waits for you, since the same time.
Other spaces or line breaks, and the same options in another order, make
no new question. Any difference that you can see does, and that question
takes the place of the open one. An answer to the earlier one is then
refused. The refusal gives the first line of the question that took its
place, and says whether that one was answered already.

To talk to an agent that hibernated on its question, wake it with
`flume resume <place>`. Its question stays open.

### Let go

A settle lets the agent go, and records when and why, once the first
of these holds:

- its caller stopped it, by `flume stop`;
- its watch heard its exit, as when the host or the terminal
  restarts, or the terminal brought back an agent in its pane that is
  not its start's;
- its account was spent, its own turn or another agent's having reached
  the account's limit;
- its time passed.

Once the agent is quiet, flume ends it, never forced, and its room and
its account go to whatever waits for them. The stage keeps waiting on
its answer, and the place's wait keeps its since: a place that stalled
is not told so again. Status says how it was let go and whether it is
ended:

```text
  waits on its caller to retry code (answer) since 1793287841: Which README, the root's or the parser's?
    its agent let go at 1793291441, its time passed, and ended at 1793291441: retry with --words
```

flume keeps no timer of its own. A settle reads the time passed: one
herdr's watch runs as any agent changes state, the settle every command
that acts runs first where no watch is kept, or your own `flume
settle`. Until one does, status gives the agent kept open with its time
past.

Once the agent is let go, a retry with `--words` starts a fresh agent,
whose prompt carries the question and the answer ([retrying](#retrying)).
A message is refused with nothing typed, naming that retry:

```text
refused: the stage code of ~/.local/share/flume/places/f5f5e14159a8/chore--tidy-the-readme waits on an answer and its agent is no longer kept open; give the answer as a retry: flume retry ~/.local/share/flume/places/f5f5e14159a8/chore--tidy-the-readme --words <answer>
```

A conversation's agent let go because it stopped with its host or its
terminal goes on in its session at the retry, as [a lost
conversation](#a-lost-conversation) does.

### Hibernated waiting on its answer

Where the stage's kind hibernates it, its agent's time passing
hibernates it rather than letting it go. flume ends the agent once it
is quiet and keeps its session, and the place waits on its answer as
before. The answer, by a message or a retry with `--words`, naming
its key or none, is recorded on the stop-short with who gave it and
when, and resumes the agent's session: one fresh agent carries it, its
prompt the question and the answer, and the stage carries on under its
start.
Status says so:

```text
    its agent hibernated at 1793291441, its time passed, ended at 1793291441: its answer resumes its session, by a message or a retry with --words
```

A stop of such a place reads its close stopped, so a later answer is a
retry with a fresh agent. An agent the terminal brought
back in a conversation's pane is left there, `and left in its pane`,
and only your `flume stop`, `drop` or `done` ends it.

## Retrying

`flume retry <place>` starts the current stage again with a fresh
agent, `--stage <stage>` another, and the stages after it run again in
order. `--words` gives your answer, after the question its stage
stopped on. While the stage's agent is kept open, the retry hands both
to that agent instead ([the answer in its session](#the-answer-in-its-session)).
Otherwise:

```console
$ flume retry chore--tidy-the-readme --words "The root's README."
```

The new agent's prompt carries both:

```text
This stage has been sent back to you with these words:

The question: Which README, the root's or the parser's?

The answer: The root's README.
```

A fresh agent's words are, in this order, each where there is one:

1. the words the stage was sent back with: a failed or conflicting
   submission's, or the work a later stage found
2. flume's own, where flume starts the agent itself
3. the question the stage's last agent stopped with
4. your `--words`

The stage keeps the words it was sent back with through every start,
wait and repetition, until it is sent back again or an earlier
stage is retried. It is sent back past its kind's bound too, so your
retry of it there gives the newest failure's. It keeps your words and
the question until an agent has read them. Where a start never began, a
retry with no words gives the same ones again, and one with other words
replaces yours. An agent kept open gets the question and your answer
alone.

Words that no agent would read are refused, and the retry changes
nothing:

| A retry with `--words` of | is refused, since |
|---|---|
| the submission | a submission runs no agent |
| a command stage | a command takes no prompt |

Where readiness fails again, a retry with words is refused with the step
that failed. Your words are kept, and the next retry with none gives
them.

A retry ends the place's agent first; `--force` ends one that is not
quiet. A retry never ends an agent whose stage has started or begun:
it is refused, forced or not, naming the agent, and
`flume stop <place>` ends it first. `flume retry <place> --submission`
submits the place's head again and starts no agent. It is refused while
a stage of the kind is still to come, even where no agent is live, and
flume submits the place by itself once each stage has delivered. A stage
that your retry of a later one passed over is still to come too: the
place then waits for your retry of it, and `flume status` names it.
Where a fix round's stage waits on an answer and owes nothing more,
`flume finish <place> --owes-nothing` ends it. A message answers a
stage only while its agent is kept open; otherwise only a retry
restarts a stage that ended.

A place runs one stage at a time, and a stage that waits for room is
that one run. A retry of a stage that waits for room ends that wait,
and its fresh run starts, or waits again at the back of the queue. Of
the words your retries gave it, it has the last alone. A start that
would run beside the place's one run is refused, naming that run. A
statechart kind's stage runs its sessions side by side as its join
says, and each session is a run of its own.

### A lost conversation

A conversation's stage reads `<stage> lost` when its agent stops with
nothing delivered, as when the host or the terminal restarts. Its
retry goes on in the lost agent's session, with its conversation as it
stood ([the conversation
carried](/guides/agent-settings/#the-conversation-carried)):

```console
$ flume retry ask--the-parsers-history --stage talk --words "Carry on where we stopped."
```

The terminal may have brought the lost agent back in its pane as it
restarted, or a person may have resumed the session in a pane of their
own. flume leaves either as it is: it sends that process nothing, and
ends none of it. The lost end says so: `talk lost, and flume left the
agent the terminal brought back in its pane`. Only your `flume stop`,
`drop` or `done` ends an agent left so.

While a process runs the session, the retry is taken at once, ends
nothing, and its stage waits, as for room and never stalled:

```text
  talk waits for its conversation to end since 1793290000: process 4242, started 1793289400
```

Once that process ends, the next settle starts the stage in the same
session, so what a person said there goes on with the retry. Nothing
they sent is lost. A drop or a done of the place keeps its worktree
while a process runs its conversation, `kept while its session runs`,
naming the process. A retry of a lost stage that is not a conversation
starts afresh from what its place holds.

The talk of an open [elaboration](/guides/elaborations/) is a conversation here,
also where it delivers claims. Where its session can't go on, flume starts no
new agent at that retry: the talk ends short and says why, and one more retry
starts it anew.

## An agent that outlives its start

A start can close never begun while its agent runs: one that came up
late, or one whose terminal gave its open no answer. flume ends that
agent once it is quiet. While it works, or while the terminal does not
say whether it runs, it holds its room. Past the stage's working limit
the place's recipients get one end of it, `outlives/<stage>/<start>`.

The end clears by itself once the agent exits. To end the agent sooner,
run the command the inbox gives with it:

```sh
flume stop change--plan --force
```

Where the start is that of a statechart's session at work, the inbox
gives `flume retry <place> --stage <stage> --force`, which ends that
agent alone.

While the terminal has not answered for a start whose open it gave no
answer, flume refuses a stop, a retry or a drop of the place, forced or
not. The inbox then names no command and says there is nothing to run,
even where another agent of the place is the one that outlives its start.

## The answer's key

Every end has a key, which every collected end, every waiting place the
inbox gives and status give:

| End | Key |
|---|---|
| a stage's | `stage/<stage>/<start>/<state>`, as `stage/construct/1/ended-short`, with `/<answered>` after it where the start had taken that many answers in its session, so a second stop-short of one agent kept open has a key of its own |
| a submission's | `submission/<n>/<outcome>`, as `submission/1/landed` |
| a base place's take that didn't land | `take/<n>`, as `take/1` |
| an agent flume could not read past its stage's working limit, reported once for its start | `unread/<stage>/<start>`, as `unread/code/1` |
| an agent waiting on its own work past its stage's working limit, counted from the wait, reported once for its start | `own-work/<stage>/<start>`, as `own-work/code/1` |
| an agent that outlives its start, closed never begun, past its stage's working limit, reported once for its start | `outlives/<stage>/<start>`, as `outlives/code/1` |
| a held branch's, reported once for each hold of the merge queue's that keeps the place's submission or take waiting | `branch-held/<branch>/<since>`, as `branch-held/main/1793288141` |
| a stall's | `stall/<since>`, as `stall/1793288141` |

A stop-short's key names its start, so a fresh agent that asks again
asks under a new key.

An answer may name the key of the stop-short it answers, by a retry or,
while its agent is kept open, a message:

```sh
flume retry change--plan --stage construct --answers stage/construct/1/ended-short --words "The second design."
flume message change--plan --answers stage/construct/1/ended-short "The second design."
```

flume takes it only while the place waits on that stop-short and no
answer was taken for it. It checks the key before anything is ended,
started or typed, so an answer refused for its key changes nothing. The
refusal names the answer taken, who gave it and when, and the move the
place waits on now:

```text
refused: the stop-short stage/construct/1/ended-short of the place ~/.local/share/flume/places/f5f5e14159a8/change--plan was answered by east/ops at 1793288012: The second design.; an answer is taken once, and it waits on no move of its caller's now
```

Two answers given at once are taken once as well. Before an answer is
typed into the agent kept open, or before a fresh agent is started to
carry one that names its key, flume claims the stop-short for it: the
take, naming who gives the answer, this host, the command that took it
and the answer's words. A second answer that finds the take is refused
with nothing typed, naming who gives the first, since when, and when
the take lapses. The take goes once the first answer is recorded, or
once the agent did not take it, so a later answer is then taken.

While a take holds, status gives it in place of the move, the place's
line reads `answer being taken`, and the place is not stalled:

```text
  an answer to stage/construct/1/ended-short is being taken, given by east/ops at 1793288012, taken by the command 4242@1793287990.123456 on deneb, and its take lapses at 1793288912
```

A command can end before it records the answer, as one stopped under
its caller's timeout does. The next settle of the place, or the next
answer, on the same host then reads the agent kept open. Where the
take's words reached it, flume records them as the answer, given by the
take's giver at the take's time, and the stage goes on. Where they did
not, flume lets the take go, and the next answer is typed and recorded.
An answer is never typed twice. A take made on another host holds until
it lapses.

A key naming another stage than the retry's, or an answer with no
words, is refused too, and a key in any other form is refused naming
the forms. The answer so taken is recorded on the stop-short's end
with its words, the key, and who gave it: the recipient the answering
command acts as, `$FLUME_RECIPIENT`, else the role of the run it runs
in, else the terminal's session. Status gives it beneath the end:

```text
  ended stage/construct/1/ended-short: construct needs an answer; answered at 1793288012 by east/ops, by a retry naming its key: The second design.
```

An answer with no `--answers` is taken as before, so two answerers
naming no key can both act. Name the key wherever more than one
recipient, role or answerer may see the question.

## A stage cut off

A restart of the computer ends the agents at work, and so does a
sign-out. The stage of such an agent is lost, or never begun, through no
fault of its work, and its place's question says so:

```text
The computer restarted while the agent was at work.
You signed out while the agent was at work.
```

A command stage's run that was cut off has failed, and says the same of its
command: `The computer restarted while the command ran.` A kind that takes
a command's failure on takes this one too.

A program reads the same in `flume status --json`: `waiting_on` holds
`cut_off_by`, `computer_stopped` or `user_signed_out`. It is left out for
every other reason. An agent that had died well before the stop wasn't
cut off by it, and a restart of flume host alone cuts nothing off.

At a stop, an agent can end a moment before flume host does. Its question
then says at first only that the stage was lost. When flume host starts
again after the restart or the sign-in, it looks once more at each agent
that ended, and each start that its terminal failed, in the last 90
seconds before flume host itself stopped. Where the system recorded a
shutdown or your sign-out at that time, and nothing else explains the end,
the same question now says what cut the agent off. An agent that you
stopped, or that asked you something, keeps its own words, and one whose
program exited with a code of its own ended by itself.

Once flume host is asked to end, it starts no stage. A stage that is due
then starts by itself when flume host runs again, and a retry is refused
until then.

flume reads a sign-out from when you last signed in: on macOS at the
console, and on Linux from your manager under systemd. Where the system
gives no such time, flume says nothing of a sign-out. Linux records its
shutdowns, in `/var/log/wtmp`, and no sign-out: an agent that ended just
before flume host at a sign-out there is said to be lost, and no more.

flume starts no agent for the stage by itself. A retry that names the
question, by its key or its id, starts it once:

```sh
flume retry fix--one --answers wait/lost/code/1793288141
```

A second retry that names the same question is refused, saying that it
was answered, and starts nothing. One that comes while the first is being
taken is refused too, saying so. So a program that was cut off itself
can ask again. Another restart asks a new question.

## A message to an agent

`flume message <place> <words>` leaves your words for a place's agent,
and `flume message <stream>/<role> <words>` leaves them for a role. Both
wait at an **address**. A role's is `<stream>/<role>`. A place's agent
has one of its own, `place/<kind>--<name>/<token>`, which stays the same
through every stage and every fresh agent of the place, and a role's
place uses the role's.

flume records the message at once, whatever the agent does: at work,
asking a person, between two stages or not running. A notice then tells
the agent ([ends](#ends)), and `flume inbox`, run in the agent's
session, reads the message whole. You wait for nothing, and no bound
passes on it. `flume message` answers with the place's status, which
gives each message at the agent's address with its state:

```console
$ flume message fix--the-parser-reads-tabs "Leave the lexer as it is."
```

| State | What it says |
|---|---|
| `waiting` | no notice covered it yet, with what it waits on: the next settle, when the next notice is due, the agent's next session, its prompt, the answer its stage waits on, its work, or its question to a person |
| `noticed` | a notice covered it, or the agent read it, with when, and by what it was read |
| `confirmed` | the agent confirmed it, with when |

An agent that reads a message and never confirms it is told no more of
it, and its next fresh agent's prompt carries it. A message to a place
whose stage hibernates resumes it at once. A stage does not hibernate on
its own while an end at its address is unread or a message there is
unconfirmed, and `flume hibernate` is refused, naming the key, unless
forced or the place waits on an answer.

Where the place's work ends with a message unconfirmed, flume tells the
sender: a message from `flume` at the sender's address names the place,
how it ended, the message's first line and its key. A message that
named no sender, or whose sender's own place ended, tells no one, and
`flume.log` says so. Status lists the
message under the host as `undelivered`, with the command that confirms
it, until someone does. A message to a place whose work is over is
refused, recording nothing.

A message never answers a question your stage left, unless its agent is
kept open for the answer ([the answer in its
session](#the-answer-in-its-session)). Once that agent is let go, the
stage waits on a retry, which status names, and the message waits for
the session the retry starts.

### A member's message

A member of the account can send a message to the agent of an open
[elaboration](/guides/elaborations/) from its page, such as by "Go on". It
holds the new words that they hand on, each with the signal that brought
it, and words of their own. An agent works from it, so the member signs it,
and `flume host` checks what was signed, whole, by a key that stands for the
member in this computer's own copy of the account's ledger. Then the message
waits at the agent's address as any other does, and an agent that sleeps
wakes for it. It answers no question.

flume answers each message once. A message whose signature does not hold, or
whose elaboration was closed or whose place ended, reaches no agent, and the
page shows why. While the ledger cannot be read, the message waits, and
`flume.log` says why once.

## An amendment of the unit

A unit rests on claims. Where a person accepts a newer version of one
while the unit's work goes on, the unit's words change, and the work must
follow. `flume amend <place>` gives the place that change as an
**amendment**: the claims with their newer versions, the unit's new words
whole, and what to change
([`flume amend`](/reference/commands/#flume-amend)). A drive's cloud can
send one too, and flume treats both alike.

flume keeps each amendment with the place, in the order that they came,
and sees that an agent gets it:

| The place | Who gets the amendment, and when |
|---|---|
| an agent works | that agent, as a message with a notice, and it has the amendment once it confirms the message |
| no agent has started, or one starts later | each agent that starts, at the end of its prompt, all of them in their order |
| its stage waits on your answer | the agent that takes the answer, at the end of it |
| its stage hibernates | the agent, once something else resumes it: an amendment wakes no one |
| its last stage delivered a moment ago | that agent, which flume keeps open until it confirms, at most the stage's quiet limit |
| the merge queue has the work | nobody, unless the work comes back: it can land without the amendment, and the answer says `queued` |

An amendment answers no question and starts no agent. A place is not
submitted, and its work is not done, before an agent has each amendment.
Where the work is delivered and no agent is left to take one, the place
waits on you: status names the retry that gives it to a fresh agent, and
the place is submitted once that agent delivers. This holds also for a
statechart place whose run ended, which takes one such retry.

```console
$ flume status fix--parser
  amendment 5f0c91b7d245ae0c91b7d245ae0c91b7: Lock the file, and not its folder.; no agent has it: it waits for the caller's retry of a stage
```

An amendment cannot be changed or taken back. Where its words were
wrong, give a newer one with the right words: the newest words stand, and
an agent gets both in their order.

### An older cloud

flume host tells each cloud that speaks version 10 that it takes
amendments. A cloud from before amendments does not know that message and
closes the connection. flume host then says one line that names the
account and `1008`, and opens no connection for that account until it
starts again. The places on the computer go on, but the drive's cloud
hears nothing of them, and they hear nothing of it.

So put this flume on a computer only once its drive's cloud takes
amendments. If it came first, have the cloud replaced, and then restart
flume host, which mends it.

## A message to a role

`flume message <stream>/<role> <words>` leaves your words at a role's
address as a delivery, beside the ends pending for it. flume records it
at once in its store of the host, `flume_host`, keyed
`message/<stream>/<role>/<token>`, its first line naming
who sent it, `ops messages east/planner:`, or `A message to
east/planner:` where the command names no one, and answers with the
key:

```console
$ flume message east/planner "The nightly job failed."
messaged east/planner: message/east/planner/0a1b2c3d
  its run /places/planner--east-planner was woken to take it
```

The message waits at the address, with no bound, until the address's
session, told by a notice, reads it and confirms it by its key. Where
no run of the address stands, the message wakes one, and the run's
first prompt carries what is pending for it after the kind's words; a
run that waits on the answer to its own question takes nothing until it
has its answer. The run's `flume inbox` gives the messages pending at
its address under `messages`, beside its ends, and `flume confirm`
takes a message's key as it takes an end's. An address no source
declares, two declare, or whose stream the host does not declare is
refused, recording nothing.

A place a role's run launches naming no recipient reports to the
run's address, so its ends join the role's other deliveries. Status
gives each role's address with the messages pending at it and each
place whose work is not over that reports to it:

```text
  0 ends pending for east/ops, its run /places/ops--east-ops
    messages:
      message/east/ops/0a1b2c3d from ops: The nightly job failed.; waiting: the next settle gives the notice
    reporting: fix--one, fix--two
```

flume's MCP server takes the same message by its `message` tool, and
a role's session launches its projects as places by its `launch` tool
([the Claude Code plugin](/guides/claude-code/)).

## Stalls

A place waits on its caller only as status says: which move, since
when, and the agent's words where there are any. A place whose agent shows a dialog before it takes its prompt
waits on a person to answer it in the agent's pane, with the dialog's
words. A place waiting so is **stalled** after five minutes, or the
launch's `--stall-after`, and its stall is delivered once to each of
these:

- each recipient of the place;
- the role its stop-short named by `--to`, of whichever stream;
- the answerer behind the place's own stream, where one stands, and
  never a role's run's own address.

The stall carries the move, and where the move answers a stop-short,
its words, whether it needs an answer or found work, its key and the
role it asked, so a reader who never saw the place has the question
whole:

```text
  ended stall/1793288141: stalled: a retry of construct; its stop-short needs an answer, asking west/ops, saying: Is west's deploy of the parser still running?; pending for east/operator, west/ops
```

A question that is being worked on stalls all the same: a stall says
how long the place has waited, and asks nothing again. A place waiting
for room on the host is never stalled.

## The other acts

| Command | What it does |
|---|---|
| `flume stop <place>` | ends the place's agent and nothing else; the stage waits for a retry or a drop |
| `flume drop <place>` | gives the work up: ends its agent, starts nothing more, and tidies the place, keeping a branch with commits not landed |
| `flume done <place>` | declares the work of a kind that does not land complete, and tidies the place; such a place needs it only where its last stage is `manual`, or to end it early |
| `flume finish <place>` | ends the agent of a conversation, or of a stage that stopped short on a question and owes nothing more; the stage counts as delivered, or, with `--owes-nothing`, ends with no deliverable made. Where the `manual` last stage of a kind that lands delivered, it submits the place, and where a statechart's `manual` stage with another after it delivered, the next stage starts. It holds for the commit that the branch stands at then: one that comes after it asks for your finish again |
| `flume priority <place> <n>` | sets the place's priority in the host's queue |
| `flume message <target> <words>` | leaves your words at the address of a place's agent or at a role's, where a notice tells the agent and it reads them by `flume inbox` ([a message to an agent](#a-message-to-an-agent)); to a stage whose agent is kept open, they are its answer, `--answers <key>` naming the stop-short they answer; `flume tell` runs it too |

Where a stage asks and nothing is left for it to do, finish it with
`--owes-nothing` in place of an answer: after an answer a stage owes new
work, and its agent is sent back until it makes some or asks again.

`stop`, `drop`, `done` and `finish` end an agent only once it is
quiet, unless you pass `--force`. Under the printed command flume
cannot end an agent: the act is refused until the agent's own session
ends where you ran it.

### Closing an elaboration

[An elaboration](/guides/kinds/#in-an-elaboration) stays open until it is
closed, on its page, with Rollway's command, or by its intent. `flume host`
does each request to close that its drive's store holds, at its start too,
so one that came while the computer was off is done then. A close reaches
the place of the launch that it names, and no newer one. It does this, in
this order:

1. The running stage reads `finished`, with who closed it, and its agent is
   ended whatever it does. A question that waits ends with no answer.
2. Each claim that an agent proposed and nobody answered is withdrawn. Where
   Boom cannot be read, the place goes on and is kept at its end until the
   withdrawal is made, and `flume status` says so.
3. The later stages run in their order. One that talks or delivers claims is
   passed over, since nobody is there to answer it, and `flume status` names
   it. The place ends with its last stage.

Where the close says that no later stage runs, as after an intent that was
canceled, step 3 starts none and the place ends as dropped. Either way, a
worktree with a change that nobody committed is kept, and `flume status`
names the files.

`flume finish` alone closes no elaboration and is refused. With
[both facts of the close](/reference/commands/#flume-stop-finish-drop-and-done)
it does the same as the page.
