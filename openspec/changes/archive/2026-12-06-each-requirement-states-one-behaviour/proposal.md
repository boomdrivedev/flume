# Each requirement states one behaviour

## Why

main fails `root:specs` at be6259c, on Linux and macOS (CI run
47733916478 of boomdrivedev/flume), so flume has released nothing since
v0.45.2. Eight requirements of five specs run past 500 characters, which
OpenSpec's `validate --strict` fails as an error:
`command-line` requirements[41], `deliveries` requirements[4],
`drive-stores` requirements[18], `end-delivery` requirements[0], [3],
[5] and [23], and `place-status` requirements[6]. The gate holds every
spec to `openspec validate --strict` (`the-gate-validates-specs-strictly`),
and an open change's specs to the same check as they would archive
(`open-changes-archive-cleanly`).

## What Changes

Each of the eight states one behaviour in 500 characters or less. No
behaviour is added, dropped or changed, and each scenario keeps its name
and stays in its spec, so each test that cites a scenario still names it.

- **Seven split in two, each half with the scenarios that prove it.**
  OpenSpec's archive keeps every scenario of a MODIFIED requirement
  (openspec 1.14.3 refuses a MODIFIED block that omits one), so each
  split removes the requirement and adds its halves, under names of
  their own, at the end of its spec:
  - `command-line`: "flume host answers a commit ask" becomes "flume
    host commits a commit ask's events in one batch" and "flume host
    commits nothing of a commit ask its store refuses".
  - `deliveries`: "A place's deliveries are let go of only once no
    document of it stands" becomes "An end's delivery is let go of only
    once no document of its place stands" and "A tidy removes a place's
    own document only once the document kept for its owed ends stands".
  - `drive-stores`: "A run's end is committed before the write that
    records it" becomes "A run's end is committed as StageEnded before
    the write that records it" and "A run's end the store does not take
    is not written and is read again".
  - `end-delivery`: "The settle delivers each end once to each
    recipient" becomes "The settle records each end and its delivery"
    and "The settle hands each end once to each recipient with no
    storage of its own". "A wait is by place" becomes "A wait names its
    place and answers at once with an end it finds" and "A wait with no
    end to answer follows the host until one or its timeout". "The inbox
    collects what is pending" becomes "The inbox gives and hands over
    what is owed to its recipient" and "The inbox confirms on receipt
    where --confirm is given".
  - `place-status`: "Status gives what waits, what was made and what is
    pending" becomes "Status gives a place's recipients, what waits,
    what was made and the ends owed to no role" and "Status gives each
    end's delivery and where it stands for each recipient".
- **A detail moved into its scenario.** `end-delivery`'s "A recipient
  takes every delivery pending for it as one prompt" stays one
  requirement, and leaves the items' join, one blank line, to "Two
  messages and an end while a role works", whose test compares the
  prompt with the items so joined.
- **A moved scenario stands alone.** "Collected and confirmed", now
  under the inbox's confirm, says the two owed ends and the inbox that
  gave them, which its test sets up and which "Collected after a
  restart" before it said.

No spec or test cites a removed requirement's name.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-line`: flume host's commit ask, in two requirements.
- `deliveries`: a delivery's let-go and a place's tidy, in two
  requirements.
- `drive-stores`: a run's end committed and a run's end refused, in two
  requirements.
- `end-delivery`: the settle's record and its hand-over, a wait, the
  inbox, and a recipient's prompt.
- `place-status`: a place's facts and each end's, in two requirements.

## Impact

- `openspec/specs/`: the five specs above, through this change's
  deltas.
- No code, test, kind, moon task or claim changes. Each scenario a test
  of `flume-conformance` cites keeps its name, so the suite and its
  clause coverage (`conformance:coverage`) read the same.
