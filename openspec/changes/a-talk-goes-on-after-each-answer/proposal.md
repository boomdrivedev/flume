# Proposal

## Why

An agent that proposed something is done today once the person answers: an accept ends its stage, a drop drops its place, and a talk that goes on hears of a send back alone. A person who wants to go on starts a second elaboration, which knows nothing of the first. `an-elaboration-stays-open-until-it-is-closed@8d209592d9d0` decides that an elaboration goes on after each answer and ends when it is closed. This change builds flume's part of it.

## What Changes

- A place keeps the elaboration that it runs, which its launch names. Every claim that the place proposes carries one id, the elaboration's, or the place's own where no elaboration started it. The agent gets it in `BOOM_CORRELATION`.
- **BREAKING** flume reads a round and a send by that id, and no longer by `elaboration:<repository>/<place>`. It needs a boom that takes `--correlation`, and refuses an older one.
- In an open elaboration an accept and a drop end the round alone. The agent is told of them with the next words that it gets. A send back reaches it as before.
- A close reaches flume in its own store, as a request to merge does: `ElaborationCloseRequested`, by the launch. flume does it once, also where the computer was off. On a drive with no cloud, `flume finish` of an elaboration's place is its close, with `--by` and `--skip-later-stages`.
- A close stops the agent, ends its open question, withdraws each version that still waits, runs the stages after the talk and ends the place. Where the close comes from an intent that was canceled or rejected, no stage runs and the place ends at once. A worktree with work that nobody committed stays.
- A sent note reaches an open elaboration as a message. It opens a closed one again, in a new place under the same id, whose brief holds what was said and proposed before.
- A person can ask back: `flume retry <place> <stage> --ask-back --words "<words>"`. Their words reach the agent, nothing counts as answered, and the agent asks again.

The code waits for the publish of the forms that it needs. The design's first table says which part needs which form, and which needs none.

## Capabilities

### New Capabilities

- `elaborations`: a place's elaboration and the one id of its claims, how a close reaches it, and what a close does.

### Modified Capabilities

- `proposing-stages`: an answer ends the round alone in an open elaboration, and the agent hears of it with the next words.
- `sent-notes`: a send goes to the elaboration itself, as a message or by opening it again.
- `claims-profile`: the round and the sends are read by the correlation id.
- `launching`: what a place keeps for its claims, and what refuses a launch.
- `launch-offers`: an offer of version 10 names its elaboration.
- `question-moves`: asking back, and a set that is asked again.
- `drive-store-schema`: the elaboration in `PlaceLaunched`, the request to close, and `QuestionAskedBack`.
- `seam-contracts` and `seam-fakes`: the claim store's seam names no origin, and gives the variables of an agent's environment.

## Impact

- Code: `flume-events` and `flume-host-socket` (generated anew from the pinned forms), `flume-seams` (the claim store's seam, the held state), `flume-core` (launch, round, talk, notes, acts, status), `flume-fakes`, `flume-conformance`, and in `flume` the boom profile, the commands and flume host.
- `devenv.nix` pins the first boom that takes `--correlation`.
- The site's pages on kinds, callers and commands.
- Other tools: Boom gives `--correlation`. The cloud's broker writes the request to close.
