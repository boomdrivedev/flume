# Proposal

## Why

An agent that proposed something is done today once the person answers: an accept ends its stage, a drop drops its place, and a talk that goes on hears of a send back alone. A person who wants to go on starts a second elaboration, which knows nothing of the first. `an-elaboration-stays-open-until-it-is-closed@8d209592d9d0` decides that an elaboration goes on after each answer and ends when it is closed. This change builds flume's part of it.

## What Changes

- A place keeps the elaboration that it runs, which its launch names. Every claim that the place proposes carries one id, the elaboration's, or the place's own where no elaboration started it. The agent gets it in `BOOM_CORRELATION`.
- **BREAKING** flume reads a round and a send by that id, and no longer by `elaboration:<repository>/<place>`. It needs a boom that takes `--correlation`, and refuses an older one.
- In an open elaboration an accept and a drop end the round alone. The agent is told of them with the next words that it gets. A send back reaches it as before.
- flume reads an elaboration's life from the planning tool's store, through a new seam, `elaborations`. A host binds it with `[host] elaborations = "rollway"`. Where none is bound or the store does not answer, status says that no close is heard, and `flume finish` ends a talk as before.
- A close stops the agent, ends its open question, withdraws each version that still waits, runs the stages after the talk and ends the place. Where the close comes from a canceled intent, no stage runs and the place ends at once. A worktree with work that nobody committed stays.
- A sent note reaches an open elaboration as a message. It opens a closed one again, in a new place under the same id, whose brief holds what was said and proposed before.
- A person can ask back: `flume retry <place> <stage> --ask-back --words "<words>"`. Their words reach the agent, nothing counts as answered, and the agent asks again.

The code waits for the publish of the forms that it needs. The design's first table says which part needs which form, and which needs none.

## Capabilities

### New Capabilities

- `elaborations`: a place's elaboration and the one id of its claims, how flume reads an elaboration's life, and what a close does.

### Modified Capabilities

- `proposing-stages`: an answer ends the round alone in an open elaboration, and the agent hears of it with the next words.
- `sent-notes`: a send goes to the elaboration itself, as a message or by opening it again.
- `claims-profile`: the round and the sends are read by the correlation id, and an intent's end is read.
- `launching`: what a place keeps for its claims, and what refuses a launch.
- `launch-offers`: an offer of version 10 names its elaboration.
- `question-moves`: asking back, and a set that is asked again.
- `drive-store-schema`: the elaboration in `PlaceLaunched`, and `QuestionAskedBack`.
- `host-configuration`: the key `elaborations` of `[host]`.
- `seam-contracts` and `seam-fakes`: the claim store's seam names no origin and gives an intent's end, and the elaborations' seam with its fake.

## Impact

- Code: `flume-events` and `flume-host-socket` (generated anew from the pinned forms), `flume-seams` (the claim store's seam, the new seam, the held state), `flume-core` (launch, round, talk, notes, acts, status), `flume-fakes`, `flume-conformance`, and in `flume` the boom profile, a new `rollway` profile, the host's configuration, the commands and flume host.
- `devenv.nix` pins the first boom that takes `--correlation`.
- The Nix module's key `elaborations`.
- The site's pages on kinds, callers, commands and the configuration.
- Other tools: Boom gives `--correlation`, and Rollway's resident serves its store on the computer. The design says what each part does until then.
