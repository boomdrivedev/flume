# Proposal

## Why

An agent that proposed something is done today once the person answers: an accept ends its stage, a drop drops its place, and a talk that goes on hears of a send back alone. A person who wants to go on starts a second elaboration, which knows nothing of the first. `an-elaboration-stays-open-until-it-is-closed@8d209592d9d0` decides that an elaboration goes on after each answer and ends when it is closed. This change builds flume's part of it.

## What Changes

- A place keeps the elaboration that it runs, which its launch names. Every claim that the place proposes carries one id, the elaboration's, or the place's own where no elaboration started it. The agent gets it in `BOOM_CORRELATION`.
- flume reads a round and a send by that id, and by the origin that the id makes, `elaboration:<repository>/<id>`, which names the versions of a boom that takes no id. It asks the installed boom which it is, and refuses none for it. A place that an earlier flume launched goes on under its own origin.
- In an open elaboration an accept and a drop end the round alone. The agent is told of them with the next words that it gets. A send back reaches it as before.
- A close reaches flume in its own store, as a request to merge does: `ElaborationCloseRequested`, by the launch. flume does it once, also where the computer was off.
- **BREAKING** `flume finish` of an elaboration's place is refused, and names the way to close it: on its page, or with Rollway's command. That command gives the two facts of the close, `--later-stages` and `--boom-entry`, and flume then closes the place.
- A close stops the agent, ends its open question, withdraws each version that still waits, runs the stages after the talk and ends the place. Where the close comes from an intent that was canceled or rejected, no stage runs and the place ends at once. A worktree with work that nobody committed stays.
- A sent note reaches an open elaboration as a message. Where its entry in Boom's log is above that of the close, it opens a closed one again, in a new place under the same id, whose brief holds what was said and proposed before.
- A person can ask back: `flume retry <place> <stage> --ask-back --words "<words>"`. Their words reach the agent, nothing counts as answered, and the agent asks again. A member does the same from the page.
- flume does each `v10.MoveMade` whole: an answer, also with steps, a failed step and files, a retry, a drop and an ask, with the new words that go along.
- A member's signed message, `MemberMessageSent`, reaches the agent of an open elaboration, and flume answers it.
- An elaboration that moves goes on. On its own computer the talk stands under the newer lease. On another it starts anew from the record, and the first computer drops its place.

The forms are published, and this tree pins their set. No part waits for a release of another tool.

## Capabilities

### New Capabilities

- `elaborations`: a place's elaboration and the one id of its claims, how a close reaches it, and what a close does.

### Modified Capabilities

- `proposing-stages`: an answer ends the round alone in an open elaboration, and the agent hears of it with the next words.
- `sent-notes`: a send goes to the elaboration itself, as a message or by opening it again.
- `claims-profile`: the variable and the origin of an id, and what Boom does not serve.
- `launching`: what a place keeps for its claims, and what refuses a launch.
- `launch-offers`: an offer of version 10 names its elaboration, and an elaboration that moves.
- `question-moves`: asking back, a set that is asked again, and each move of version 10.
- `drive-store-schema`: the elaboration in `PlaceLaunched`, the request to close, `QuestionAskedBack`, and a member's message with its answer.
- `start-integrity`: only an agent of a place that keeps an origin gets the variables of its claim store.
- `seam-contracts` and `seam-fakes`: the claim store's seam gives the variables of an agent's environment, and makes the origin of an id.

## Impact

- Code: `flume-events` and `flume-host-socket` (generated anew from the pinned forms), `flume-seams` (the claim store's seam, the held state), `flume-core` (launch, round, talk, notes, acts, status), `flume-fakes`, `flume-conformance`, and in `flume` the boom profile, the commands and flume host, which checks a member's signature by its copy of the account's keys.
- The site's pages on kinds, callers and commands.
- Other tools: The cloud's broker writes the request to close. Rollway's command closes an elaboration on a drive with no cloud. Weir's kind format takes the key `closes_itself`.
