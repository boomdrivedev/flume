# Design

## Context

See proposal.md, Why. The ruling is `a-worktree-names-its-one-submitter@e3f949d727a0`. sluice holds its half from 0.121.0 (`worktree-claims` in sluice's specs). sluice host takes `{"ask":"claim","worktree","branch","socket"}` and `{"ask":"release-claim","worktree","socket"}` on its socket, each answered `"ok"` or `{"error":<words>}`, only from the process that the kernel reports serving `socket`. It refuses a `submit` from a claimed worktree, or one that names the claimed branch, unless the process that sent the submit serves the claim's socket. The refusal exits 7 with an error document of kind `claimed`.

flume today:

- The sluice profile submits and takes by starting `sluice submit ... --no-wait --json` (`crates/flume/src/profiles/merge_queue/sluice/mod.rs`, `submitted`), after `sluice --version`, with each multiplexer's variables stripped from the command's environment. It already asks sluice host's socket for its reads (`ask.rs`, `flume-reads-sluices-records-on-sluice-hosts-socket@fc1d9d42ad23`).
- The core submits wherever it is built: in flume host's watch settle (`resident.rs`, `Watch::settle`), in a hook's settle that flume host runs (`served.rs`, `settle`), and in a command's own process, at `flume retry` (`acts.rs`), at a base place's take (`take.rs`) and at `flume settle` (`submit.rs`, `due`).
- Every engine is built in `profiles.rs` with flume host's socket client for the hand-over claims, and flume host gives the engines it builds its own claims in memory (`Opened::cores`, the proposed `flume-host-holds-the-claims-of-hand-overs-in-flight@df9cf9034b1f`). flume host builds a new engine for each settle, so memory that outlives one settle lives in flume host's `Opened`, not in an engine.
- The Claude Code profile's PreToolUse guard refuses a submit, merge or push in each session flume started: the stage of a place, and a standing role's session too (`hook.rs`, `guard.rs`).

## Goals / Non-Goals

**Goals:**

- sluice takes a place's work only from flume host, whatever an agent in the place runs.
- No act that the core makes as a place's submitter depends on the process that runs the command.
- A standing role's session may submit and push as a person does.

**Non-Goals:**

- The forecast (`sluice submit --check`), `sluice equip`, the teardown's `sluice release`, `sluice branch`, `sluice confirm` and the inbox's `sluice inbox` when no sluice host answers. Each is a read or a step that no claim checks, and each stays a command as it is.
- A user of its own for flume host, which `a-worktree-names-its-one-submitter` leaves untaken.
- A record of a claim in flume's store, or a field of status for it.

## Decisions

### 1. Only flume host's engine makes a submitter's act, and every other process asks it

The core makes four acts as a place's submitter: claim its worktree, submit, take a base, and release the claim (the proposed `flume-host-makes-each-act-of-a-places-submitter@fc7152237f14`). It makes them only in flume host's engine, or in an engine built with no submitter, as a test's is. An engine of any other process holds the submitter seam's client of flume host's socket, and asks flume host for the act. It makes no call of the merge-queue seam's submit, take, claim or release itself. flume host makes the act in its own engine, with the checks that the core makes for it: `submit(id, retried)`, the take's checks in `take.rs`, and the launch's and the tidy's claim and release.

- The seam: `flume_seams::Submitter`, one method that takes a `SubmitterAct` (`Claim`, `Submit { retried }`, `Take`, `Release`, each with its place's id, which is its location) and answers `Ok(())` once the act is made, or the words why not. `flume_fakes::FakeSubmitter` records each act. `crate::served::SocketSubmitter` is flume host's client.
- The engine: `Engine::with_submitter(Arc<dyn Submitter>)`, which `profiles.rs` gives every engine, as it gives `SocketClaims`. flume host's `Opened::cores` gives its engines no submitter and its one `WorktreeClaims` instead (decision 3), so they act themselves. An engine built with neither acts itself with a `WorktreeClaims` of its own.
- The ask: `{"ask":"submitter","act":"claim"|"submit"|"take"|"release","place":<location>,"retried":<bool>}`. flume host runs the act on the bounded blocking pool through `Tasks::core` (`a-residents-core-stays-synchronous-behind-a-tokio-edge@914dd32ed8dd`), and then answers one `{"taken":true}` line, or one `{"error":<words>}` line, and closes the connection. The client waits as `a-client-waits-on-a-busy-flume-host@3540721f757e` has it. A command whose flume host does not answer refuses before it acts (`each-command-of-flume-asks-flume-host@367267c1b6f8`).
- No act holds a lock that a command holds while it asks: a claim, a submit, a take and a release take no room.

Considered: flume host relays a raw sluice ask for any process. Rejected: any process of the user could then have flume host send any submit, past every check of the core. The `submitter` ask makes only an act that a command of flume's can already ask for, with the same checks, so it opens no new way to submit. Considered: a command marks the submission due and asks flume host to settle. Rejected: the settle ask answers before the settle, so a launch's claim could come after its first start, and a retry would answer before its submission. Considered: the profile sends from any process and lets sluice refuse. Rejected: every command's submit would be refused as `claimed`.

### 2. Each submission and take is a `submit` ask on sluice host's socket

The sluice profile's `submitted` sends one `submit` ask on sluice host's socket, with no `sluice` command (`residents-ask-each-other-by-socket@1c25d836b9e1`, `flume-reads-sluices-records-on-sluice-hosts-socket@fc1d9d42ad23`):

- A place from its worktree: `{"ask":"submit","folder":<location>,"branch":<base>,"drive":<drive>,"no_wait":true,"json":true}`.
- A base place by name: the folder is the repository, and `head` is the place's branch.
- A take: the folder is the repository, `branch` is the base place's branch, and `head` is the base.
- No `caller`: the ask carries no variable of flume's environment, so sluice names the worktree as the submitter and no session. This takes the place of stripping `HERDR_*`, `REX_*`, `ZELLIJ*`, `TMUX` and `TMUX_PANE` from a command's environment.

`ask.rs` gains a call that reads, after the hello, each line until `submitted` or `error`. It skips the `stdout` and `stderr` lines that sluice host sends while a command runs. It gives `submitted.output` as the command's output was given: its `stdout`, the document that `--json` prints, read as before, and its `code`, 0 for success. sluice's `claimed` refusal, code 7, reads as any refusal does, with sluice's message as the words. So a submit flume host did not send reads in sluice's words.

The release check (`flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself@17d689a3fc35`) reads the `version` of sluice host's hello on the same connection, before the ask. It no longer reads `sluice --version`. `LEAST_RELEASE` stays 0.114.0, the first release that takes a submission's drive. Considered: raise it to 0.121.0. Rejected: it would stop every landing on a host with an older sluice, for a claim that flume host already says is refused (decision 4).

flume now runs nothing in a place to submit it (`flume-runs-in-a-place-only-its-readiness-teardown-agents-and-commands@233dbfe3dabc`). sluice host is the service manager's to start, and flume starts none (`the-service-manager-starts-each-resident`). A submit that finds no sluice host on the socket is refused, naming the socket, as the reads are.

### 3. Where flume host claims, and what it remembers

- **At the launch.** A launch that makes a place with a worktree claims it once `place_seam.make` answers `Made`, before readiness and before the first start, for a simple kind and a statechart kind alike. A base place and a standing role's place have no worktree of their own, and are claimed nowhere.
- **At flume host's start.** flume host claims the worktree of each live place with a worktree once its stores are open, so a place made before this release is claimed (`an-upgrade-of-flume-or-sluice-starts-with-no-state@7b54881d4001`). This reads each live place once. A settle still reads only the places where something is pending (`a-settle-reads-only-the-places-where-something-is-pending@d78c0665c40e`).
- **After each settle.** flume host's watch claims again each place whose claim its memory holds refused.

The memory is `flume_core::WorktreeClaims`, which flume host's `Opened` holds and gives each engine it builds. For each place it holds taken, not offered, or refused with the words last said. A claim taken or not offered is not asked again while flume host runs. sluice keeps each claim in its own store, so flume keeps no copy in its own store, and no event schema changes. A claim names its socket and not a process, so a claim from before flume host started again still stands.

The profile's claim names the socket that flume host serves: `crate::served::socket_of(state)`, which `profiles.rs` hands the profile when it builds it. The profile reads no environment of its own for it. Its worktree is the place's location, and its branch the place's branch.

### 4. A refused claim leaves the launch whole

A refused claim, or one that no sluice host answered, does not refuse the launch (the proposed `a-refused-worktree-claim-leaves-the-launch-whole@95cac99774c1`). The launch goes on, and the first stage starts. flume host says each refusal in one line on its error stream, naming the place and the merge queue's words. It says a place's words again only when they change. The memory keeps what is still unsaid, and the watch says it after each settle and after each `submitter` ask. The guard still refuses submit words in the place's session until the claim is taken.

Considered: refuse the launch. Rejected: while sluice host is down or older than 0.121.0, every launch would stop, for a check whose gap the guard narrows and the next settle closes. This is cheap to change.

A profile that offers no claim answers `NotOffered`, which is remembered as taken. Only the sluice profile offers one.

### 5. The release comes before the removal, and a refused release keeps no place

The tidy releases a place's claim before it removes the place, beside the teardown (`flume-releases-what-the-merge-queue-holds-for-a-place-before-it-removes-it@373507cc6cab`). The release is not one of the repository's teardown steps, so a refused release keeps no place (`flume-removes-a-place-through-its-repositorys-teardown@67c002ea7d45`). sluice drops the claim of a worktree that is gone, at its next release of removed worktrees. The tidy's answer gives the refusal's words. The place's entry in `WorktreeClaims` goes with the place.

### 6. The merge-queue seam's claim and release

`MergeQueue::claim_worktree(&PlaceRef) -> WorktreeClaimed` (`Taken`, `Refused { reason }`, `NotOffered`) and `MergeQueue::release_worktree(&PlaceRef) -> WorktreeReleased` (`Released`, `Refused { reason }`, `NotOffered`). Each defaults to `NotOffered`, as `lands_on` has a default. The core names no tool (`code-outside-a-profile-names-no-tool@689dfd51f07b`). The words `claim` and `claims` already name the hand-overs in flight in flume (`claims.rs`, `{"ask":"claims"}`), so this change says `worktree` in each name it adds.

The fake merge queue keeps each claim with its branch until its release. It can be scripted to refuse claims or releases, or to offer none. The seam's claim scenarios run as their own list, over the fake (`the_fake_merge_queue_passes_the_claim_scenarios`) and over the pinned sluice (`the_sluice_profile_passes_the_claim_scenarios`), whose harness serves flume host's socket from the test's own process. So the claim is taken from the process that serves it.

### 7. The guard acts only where the start names a branch

The Claude Code profile's command sets `FLUME_BRANCH` to the place's branch, and only where the place has one. A standing role's place has an empty branch. The PreToolUse hook refuses a submit, merge or push only where `FLUME_BRANCH` is set and not empty. A standing role's session submits and pushes as its person does (`a-worktree-names-its-one-submitter`, point 6). `an-agent-never-submits-merges-or-pushes-and-flume-refuses-each-try@78707dbd0576` binds an agent and its place's branch, and a standing role's place has none, so nothing departs from it.

The guard is now the early word in a place's session. sluice refuses whatever gets past it. Considered: have the hook read the place from flume host at each PreToolUse. Rejected: that is a read through flume host at each shell command. Considered: tell a standing role's place by its folder. Rejected: the folder's shape is the place seam's, not the hook's to read.

### 8. sluice 0.122.0 pinned

`devenv.nix` pins sluice 0.122.0, with its three checksums. 0.121.0 is the first release whose sluice host takes a claim, its release and the check at submit. 0.122.0 records each claim in its store on every host. The tools tests and the walkthroughs then submit through a sluice host that checks claims (`tools-at-their-pinned-versions@274efe1244ff`). The comment over the pin names what flume needs of it.

## Risks / Trade-offs

- [A program of the same user removes flume host's socket and serves its own at that path] → `a-worktree-names-its-one-submitter` takes this as sabotage, not a mistake, and leaves its defence, a user of flume host's own, untaken.
- [An agent asks flume host's socket for a `submitter` act] → flume host makes the act with the core's checks, so it does no more than the `flume` command that asks for the same act, which the agent can already run, as before.
- [A launch starts its agent while its claim is refused] → flume host says the refusal and claims again after each settle, and the guard refuses submit words meanwhile.
- [A sluice host that does not answer within flume's bound while it checks the claim] → the submit is refused in the client's words, and the submission stays due for the next settle, as a refused submit does now.
- [A command and flume host disagree on flume host's socket] → both take it from `served::socket_of(state)`, which every client of flume host already uses.

## Migration Plan

Places live at the upgrade are claimed when flume host starts on the new release. A rollback to an earlier flume leaves the claims in sluice's store, and only the process that serves flume host's socket releases one. The earlier flume submits by starting `sluice submit`, which sluice refuses for a claimed worktree, so each place claimed before the rollback lands only once it is launched again. sluice drops its claim when the place is removed.
