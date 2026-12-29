# Proposal

## Why

A person accepts a new version of a rule while Flume works on a unit that rests on the old one. Planning then writes an amendment: the unit's new words and what to change. Flume has no way to hold one. A caller can only send a message, which reaches one agent, answers a question that is not its own, resumes a sleeping stage, and is lost to every later stage. So an agent builds from old words, and the work lands without the change.

This change makes an amendment a record that Flume keeps with the work and gives to each agent of it.

## Names

- **unit**: one part of a plan, which Flume works on in one place. The word that a person reads.
- **amendment**: a change of a unit's words, in the published form `unit_amendment`: `id`, `follows`, `made_by`, `claims` (each a `claim` with the version that it `replaces`), `words` (the unit's new words, whole) and `change` (what to change).
- **an agent has an amendment**: it confirmed the amendment's message, or it received a prompt that held the amendment.
- **receipt**: Flume's record that one run of an agent has one amendment, by `message` or by `prompt`.

## What Changes

- Flume keeps each amendment with its place, in the order that they came. It has three ways in, which all end in one keeping:
  - `flume amend <place> --amendment <file> --json` takes a whole published amendment unchanged. Rollway hands over by it on a drive with no cloud.
  - `flume amend <place>` with a person's own words and claims makes one, whose `made_by` is null.
  - The cloud sends one over the socket of flume host.
- The answer is the published one: kept, with whether the work is queued, or refused, as landed or ended. The same id again writes nothing and gets the same answer.
- An agent that runs gets the amendment as a message at the end of its session. Each agent that starts or resumes later gets it at the end of its first prompt.
- An amendment answers no question and resumes no stage. It goes with the answer, or with the resume, that comes for another reason.
- Flume submits the work, or ends it by itself, only once an agent has each amendment. Where none has one and no agent is left to start, the work waits on its caller, and status names the retry that gives it to an agent. A change's own kind refuses such a retry once its run ended, so this change lets that one retry run.
- A stage that delivered while an amendment's message waits for its agent keeps the agent until it confirms, for the stage's quiet limit at most.
- `flume status <place> --json` gives `amendments`, each whole, in the order kept, also for work that landed or ended while the host holds it. Beside them it gives the agents that have each, or what it waits for.
- Work in the merge queue keeps an amendment, and the answer says that the queued work can land without it.
- Flume host says its own version to the cloud on each connection that takes it, from which the cloud knows whether the host takes amendments.
- The pin of the published schemas moves to a commit that holds the four forms, all in version 10: the events `AmendmentKept` and `AmendmentReceived`, and the messages `Amendment` and `AmendmentAnswered`.

## Not in this change

- To find the units that a new claim touches, and to choose keep, amend, split or cancel, is planning's.
- To check that an amendment's claims are accepted, that it follows the newest one and that a planning run made it is the drive's: the cloud's broker, or Rollway on a drive with no cloud. Flume keeps what it is given.
- To take back a message or an amendment. A newer amendment holds the unit's words whole, so an agent that reads both knows which stands.
- The pages of the design book that draw the store's newest version.

## Capabilities

### New Capabilities

- `amendments`: how Flume keeps an amendment with its place, gives it to each agent, holds the submission until an agent has it, and answers for it.

### Modified Capabilities

- `settling`: a place is submitted only once an agent has each of its amendments.
- `stage-runs`: a delivered stage waits, for a bounded time, until its agent confirms an amendment's message.
- `statechart-kinds`: a run that ended waits, and takes one retry of its newest agent's session, for an amendment that no agent has.
- `hibernation`: the message of an amendment resumes no stage.
- `place-status`: a message left at an ended place leaves out those of amendments.
- `command-line`: `flume amend`, in both its forms.
- `host-socket`: flume host takes `v10.Amendment`, answers with `v10.AmendmentAnswered`, and says by its version that it takes amendments.
- `host-socket-schema`: the pinned schema holds the two messages.
- `drive-store-schema`: the pinned schema holds the two events.
- `place-decisions`: the table of each fact's home gains the facts of an amendment.
- `clause-coverage`: the suite's list of selected events gains the two.

## Impact

- Crates: `flume-seams` (the state and its table of homes), `flume-core` (the request, the prompts, the settle, the submission, status), `flume-events` and `flume-host-socket` (generated Rust), `flume` (the command, the socket, the tables of a drive's store, what is printed), `flume-fakes`, `flume-conformance` (scenarios).
- `devenv.yaml` and `devenv.lock`: the pin of `boomdrivedev/schemas`.
- The site's reference of commands and state, and its guide on callers.
- **Prerequisite.** `boomdrive/planner` names the commit of `boomdrivedev/schemas` that holds the four forms. The plan rests on them as the cloud has them at `6acc6b3e36`.
- **A claim to accept.** `each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one@a4de26740450` is proposed in Boom and waits for the person. It allows the one retry after a run's end; one task waits for it, and `design.md` says why.
