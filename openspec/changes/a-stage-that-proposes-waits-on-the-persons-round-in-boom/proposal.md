# Proposal

## Why

A stage that proposes claims to Boom waits on the person, and on 2026-12-07 the person's notes on a proposal reached no one, since nothing in flume waited on Boom. The accepted decision `a-stage-that-proposes-waits-on-the-persons-round-in-boom@1bb83d5e4340` says what holds: flume waits on the person's round by `boom wait` for the stage's place, its agent asleep meanwhile; accept ends the stage, send back resumes the stage's own session with the notes, and drop drops the place. It changes `an-elaboration-is-a-flume-kind-that-proposes-claims-to-boom@a1ba8984e178`, whose send back was a retry, and it is how a note sent back reaches the work that wrote the page (`a-note-on-a-narrative-reopens-the-elaboration-that-made-it@d4a41b852ef9`).

Both halves flume needs now exist: weir's kind format reads the kinds of claims a stage proposes (weir's landing `bolt/a-stage-names-the-boom-kinds-it-proposes`, d30fa654), and boom 0.38.0 gives `boom wait` with the round's end, its acts and its notes (`boom-wait-returns-when-the-persons-round-ends@14c140b63be4`). flume reads neither: its weir pin, e1109212, holds no `proposes`, and no seam of flume reaches Boom.

## What Changes

- **A stage's `proposes`.** flume's pin of weir's crates moves to d30fa654, and the kinds profile reads each stage's `proposes`, the kinds of claims it proposes, from weir's `Stage` alone. A stage that names one or more proposes; a held state written before reads none.
- **The claims seam.** A new seam through which the core reaches the store of claims: it names a place's origin, reads the person's round on an origin once without waiting, and gives the kinds of claims the store keeps. A repository binds it by `claims` in its `[profiles]` table, as it binds its merge queue. A repository that names none leaves it unbound, and flume assumes no tool.
- **The `boom` profile.** It names the origin `elaboration:<repository>/<place>`, Boom's name of the repository that Boom finds for the repository's folder, and the place's folder name. It reads the round by `boom wait --origin <origin> --timeout 0s --json` on the place's drive, and reads its exit and its `boom-wait/1` answer: 0 accepted, 3 sent back, 4 dropped, 5 still waiting, and any other answer, `boom-not-run/1` among them, a read that could not run. It needs boom 0.38.0 or later, and the tree pins boom 0.38.0 for its tests against the real tool.
- **A launch that cannot propose is refused whole.** A launch is refused, naming the stage, where a stage proposes and the repository binds no claims profile, where the profile cannot name the place's origin, where a stage proposes a kind of claim the store does not keep, and where a stage that proposes repeats.
- **The prompt.** The prompt of a stage that proposes gives, after its own text, the origin each of its claims names and the kinds it proposes, and says that flume then waits on the person's round and brings a send back to the same session.
- **The wait.** Where a stage that proposes would end delivered, at its deliverable read while its agent is quiet or at a conversation's finish by its caller, flume hibernates its agent and keeps its session, whatever the kind says of hibernating. The stage then waits on the person's round, its room and account free. It is never stuck, lost or past its limit.
- **The round's end, read at each settle.** A place whose stage waits on its round is pending, so the host's watch settles it.
  - **Accept** ends the stage as it would have ended, and the place goes on as its kind says.
  - **Send back** resumes the stage's own session, the notes as its message, as a message resumes a hibernating stage. Once quiet again, it waits on its next round.
  - **Drop**, a reject that says neither, or a withdrawal drops the place with no agent to end, its end `over/dropped`.
  - **No round** of the stage's own: the store holds no version of the origin, or only a round whose acts all came before the start that proposed began. Then the stage ends short in flume's words, naming the origin.
  - **A read that cannot run** changes nothing, and status gives its words.
  - A round's end is taken once, in one write that records its newest act.
- **Status** gives a stage that waits on its round with its origin, the versions that wait, and the words of a read that could not run.

## Capabilities

### New Capabilities

- `proposing-stages`: a stage that proposes to Boom. It covers its origin and its words, and its wait on the person's round once delivered, its agent hibernated. It covers the round read at each settle, with accept, send back, drop, no round of its own and a read that cannot run. It covers a message while it waits, its status and the watch.
- `claims-profile`: the claims seam's `boom` profile. It covers the origin from Boom's repository and the place, the round from `boom wait` and its exits, the boom version it needs, the drive it reads, and the kinds of claims Boom keeps.

### Modified Capabilities

- `kinds-profile`: a stage's `proposes` read through weir's crate at its new pin; the `claims` key of the `[profiles]` table.
- `launching`: a launch of a stage that proposes is refused whole where it cannot propose.
- `seam-contracts`: the claims seam, one interface with its types, and its scenarios.
- `seam-fakes`: the fake claims scripts an origin, rounds and a read that cannot run.

## Impact

- `Cargo.toml`, `Cargo.lock`: weir's crates at d30fa654.
- `devenv.nix`: boom 0.38.0 pinned as sluice is, for the `tools` tests.
- `crates/flume-seams`: `claims.rs`, the seam and its types; `Stage.proposes`; `Binding.claims`; `Resolver::claims`; `StageHeld.round`; `HibernatedBy::Round`, `ResumedBy::Round`; `PlaceRecord.claims_origin`.
- `crates/flume-core`: `launch.rs` (the refusals, the origin kept); `end.rs` and `acts.rs` (the wait in place of the end and the finish); a new `round.rs` (the read and the round's end); `settle.rs`, `pending.rs`, `hibernate.rs`, `prompt.rs`, `status.rs`, `line.rs`; `lib.rs` (`Bound.claims`).
- `crates/flume`: `profiles/claims/boom/`; `profiles.rs` (the built-in resolver); the weir profile (`proposes`, the `claims` key).
- `crates/flume-fakes`: `claims.rs` and the fake resolver's binding.
- `crates/flume-conformance`: `seams/claims.rs`, the fake's harness, and the engine's `proposing_stages.rs`.
- `site/`: the `claims` key of the profiles table, and a stage that proposes.
- Other tools: none changes. A host runs boom 0.38.0 or later where a repository binds `claims = "boom"`.
