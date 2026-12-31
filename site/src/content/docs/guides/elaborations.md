---
title: Elaborations
description: One elaboration from its launch to its close, what a host sets up first, a talk whose claims a person answers round after round, a question asked back, a member's message, a send of notes, a move to another computer, the close and the stages after it, and what to answer before flume is updated.
sidebar:
  order: 1.5
---

An elaboration is one talk on one subject between a person and an agent. It
goes on after each answer, until somebody closes it. This page follows one,
on what a shop's refunds are, from its launch to its close. Each part links
to the page that holds its rules.

## What a host sets up first

1. **The repository binds a claims profile**, so an agent's claims reach a
   person: `claims = "boom"` in `[profiles]` of `.config/flume.toml`
   ([profiles](/reference/configuration/)). Boom's store must serve the
   repository.
2. **A kind has a talk that proposes claims.** [Writing a
   kind](/guides/kinds/#writing-a-kind) says how a repository adds one, and a
   host can take one [from a source](/guides/kinds/#kinds-from-a-source-on-the-host). The kind here has the stages
   `gather`, `conclude`, the talk, and `publish`.
3. **The computer is attached to the account that holds the drive**, for an
   elaboration that starts on a page: `flume host attach`
   ([its command](/reference/commands/#flume-host-attach)). The computer then takes the
   launches that its drive offers, and keeps its own copy of the account's
   ledger, by which it knows a member's signature.
4. **`flume host` runs.** It alone reads the answers, the messages and the
   close, also those that came while the computer was off.

### Updates of flume and of Boom

A place that waits on its round goes on after an update of flume, and after
an update of Boom. flume asks the installed Boom what it can do, and finds the
claims that a place proposed before the update and those that it proposes
after it.

To go back to a flume without elaborations, first drop the places that were
launched since, since it reads no round of theirs:

```console
$ flume status
$ flume drop study--refunds
```

## Its launch

A tool starts the elaboration and names it, 32 hexadecimal digits. Rollway
does so from its page, and by hand it is:

```console
$ flume launch --kind study --name refunds --elaboration 3f0c9a17d2b84e6fa1c05d7e9b2486af --brief-file brief.md
```

The place keeps that id, and it is the origin of every claim that the place's
agents propose. `gather` runs and ends as any stage does, and `conclude`
starts the talk.

## The rounds

The agent proposes a claim on refunds and ends its turn. flume lets the agent
sleep, keeps its session, and waits on the person, with no bound. The person
answers in Boom:

- **They send it back with a note.** The agent wakes in its session with the
  note, and proposes a new version.
- **They accept it.** Nothing ends. The talk stands open and idle, and
  `flume status` says since when. The agent hears of the accept with the next
  words that it gets.
- **They drop it.** The same, with the drop.

A send back is owed an answer: a new version, a question, or the agent's own
withdrawal of what was sent back. Where the agent goes quiet with none, the
talk stays open and idle, and `flume status` says that the notes aren't
answered. `flume retry` sends the agent the same notes once more. In a place
that no elaboration started, a stage of claims ends short instead, and a retry
goes on in its session with the notes.

However long the talk is quiet, also before it proposed anything, it's idle:
flume never reports it stuck, and ends it only at the close. Its agent sleeps
meanwhile, whatever its kind says, and wakes at the next words. A member's
"Try again" wakes it too: the same session goes on, and a question that it
asked stays open. A second press while it wakes starts nothing more, and says
that its agent is being woken already.

Where the agent crashes, or its computer starts again, the talk reads lost, and
`flume retry` goes on in its session, whatever the talk delivers. So does your
answer where the agent's account was spent while it asked. The agent gets
what you did in the round meanwhile, the notes that it didn't answer, and your
words. Where that session can't go on, the talk ends short and says why, and no
new agent starts. One more `flume retry` tries the session again, such as after
the reset of its account. Where it still can't go on, that retry starts a new
agent, with the notes and the words that waited, and with what was said so
far: each question with its answer, your messages and the versions that wait.
Of a long talk it gets the newest part, and the commands that read the rest.
Where a question of the talk still had no answer, the new agent puts it to you
once more.

[In an elaboration](/guides/kinds/#in-an-elaboration) has the whole table.

## The talk goes on

Each of these reaches the same agent, which wakes for it:

- **A question asked back.** The agent asked "Who approves a refund above 300
  euros?", and the person wants to know what a refund is here before they
  answer. [Asking back](/guides/callers-and-waits/#asking-back) ends the
  question with no answer and gives the agent the words. It can ask again,
  and its new question names the one before it.
- **An answer.** The agent asked, and the person takes an hour, a night or a
  week. No clock ends the talk meanwhile. Its agent is kept open for an hour,
  then sleeps and holds no room, and the answer goes on in the same session.
- **A member's message.** It answers no question: where the agent sleeps on
  one, it wakes for the message, and the question stays open. An answer that
  you give while it wakes waits until its agent has begun. The member
  presses "Go on" with new words that came in about the shop's hours. flume
  checks their signature
  ([a member's message](/guides/callers-and-waits/#a-members-message)).
- **Notes sent from the book.** The person reads what was accepted, writes
  notes and sends them
  ([notes sent from the book](/guides/kinds/#notes-sent-from-the-book)).

Where Rollway launches the elaboration again on another computer, that one
goes on with it. Its agent's brief holds what was said before, and the place
on the first computer is dropped, with any uncommitted work kept.

## Its close

The person closes the elaboration on its page. The talk's agent is ended
whatever it does, a claim that nobody answered is withdrawn, and `publish`,
the stage after the talk, runs. The place then ends as its kind says.
[Closing an elaboration](/guides/callers-and-waits/#closing-an-elaboration)
gives each step, and what a close by a canceled intent leaves out.
`flume finish` alone closes nothing.

Notes that the person sends after the close open the elaboration again: flume
launches a new place of the same kind in it, whose brief holds the notes and
what was said before.
