# Design

## Context

See proposal.md for why. The change builds `flume-reads-whether-a-host-runs-sluice-from-one-fact@f088ee119fd2`, for the guard of `an-agent-in-a-place-calls-no-git-remote-where-sluice-runs@c9153521cad9`, under `sluice-host-alone-fetches-and-only-when-an-act-asks@bc314639bc63`.

What stands today:

- Every command builds its core in `profiles.rs` (`core_built`). It reads `[host] fetcher` of the managed layer once (`HostConfig::fetcher`), binds the host's fetcher from it (`profiles::fetcher`: the sluice profile for `sluice`, the git profile for `git` or none), and gives it to the engine (`Engine::with_fetcher`). Each act reads its base through that fetcher, and status reads its copies for a repository whose binding names no merge queue. A launch that names no base binds the same fetcher through `host_fetcher`.
- The fetcher seam (`flume-seams/src/fetcher.rs`) gives `head`, `record_default_branch` and `copies`. Nothing on it says whether flume fetches for itself. The sluice fetcher asks sluice host through the sluice merge queue profile's `ask` and its `Sluice`.
- The guard's question is `Engine::refresh(place)` (`flume-core/src/refresh.rs`). It answers `Kept { command, copies }` only where the place's binding names a merge queue that names a refresh (`MergeQueue::refresh`, `sluice refresh` under sluice), `NotKept` where it names none, and `CouldNotRead` where the place or its binding cannot be read. The PreToolUse hook (`hook.rs`'s `remote_refused`) refuses only on `Kept`, records `<act>: <line>`, and words the refusal with `remote_reason`, which says that "this place's merge queue alone" calls the remote.
- The fake fetcher answers from the fake git and logs each ask. The fake merge queue names `queue-refresh`, or none once a test calls `keep_no_copy`. The hooks tests in `crates/flume/tests/profiles/hooks.rs` build the engine with both fakes.
- About 56 comments, and one in `devenv.nix`, cite `flume-reads-each-acts-base-through-the-fetcher-its-host-names`, which its author withdrew into `flume-reads-whether-a-host-runs-sluice-from-one-fact`.

The claims this design rests on, beside the three above: `code-outside-a-profile-names-no-tool@b5d4362bd9a3` and `a-profile-implements-its-seams-interface-and-nothing-of-the-core@31e73cfbee98` (the core asks the seam and names no tool; the sluice profiles alone name `sluice refresh`), `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed@8f0310e47e14` (the fetcher is the one profile `[host] fetcher` names, never guessed), `the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch@6cd552a63362` (`sluice refresh` is the command that brings the copy up), `an-agent-never-submits-merges-or-pushes-and-flume-refuses-each-try@78707dbd0576` and `a-worktree-names-its-one-submitter@e3f949d727a0` (the guard acts in a place's own session alone, as for a push), `a-host-fetches-only-for-an-act-even-under-load@63287dfe65c7` (the guard reads copies with no call), `a-code-comment-says-its-point-or-names-a-claim@78105795d12c` (comments cite the claim that stands), and `no-task-reads-markdown@a25dda6425d7` (the site's pages have no check of their words).

The design departs from one claim's wording. `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed` says that a repository's binding is its `[profiles]` table alone. The host's fetcher is the host's seam, not a repository's, and `[host] fetcher` of the managed layer names it, as `flume-reads-whether-a-host-runs-sluice-from-one-fact` says. This change binds no new profile, and keeps that binding as it is.

## Goals / Non-Goals

**Goals:**

- One host gives one answer to the guard and to the fetcher of each act's base: both read the host's fetcher that one read of `[host] fetcher` bound.
- A refusal still names how to refresh the repository and the copy's age, where the place's merge queue names no refresh too.

**Non-Goals:**

- Status's copies. Status gives the merge queue's copies where the binding names one, else the host's fetcher's. That is where a copy is read, not whether a host runs sluice.
- Other rules that apply on a host with sluice. Each act's base and the git-reads rule already read the host's fetcher.
- The guard in a standing role's session, and in a program whose profile offers no guard. Both stay as they are.
- Whatever writes a host's managed configuration. `[host] fetcher` keeps its words and its default, `git`. A host that runs sluice host but does not name it keeps flume's own fetch, as the claim's consequences accept.
- The fake merge queue's setting `keep_no_copy` and its test. They keep their names: the setting still makes the fake name no refresh.

## Decisions

### 1. The guard reads the fact from the host's fetcher that the engine holds

`Engine::refresh` asks the engine's own host's fetcher, the one that reads each act's base, whether flume fetches for itself. Both rules read one binding of one read of `[host] fetcher`, so they cannot disagree.

- Not taken: the hook reading `[host] fetcher` itself. It is a second reader of one key, outside the binding that the fetcher's profile is chosen by.
- Not taken: the core comparing the profile's name with `sluice`. The core names no tool.
- Not taken: whether the place's merge queue names a refresh. That is the second fact that the claim removes.

### 2. The fetcher seam gives its refresh as text, with no default

`Fetcher::refresh(&self) -> Option<String>`: the one-line command that has the host's fetcher bring the host's copy of a repository up from its remotes, run in a place's worktree, where the host's fetcher is a resident other than flume; none where flume fetches for itself. It takes no place and no repository: the fetcher is the host's, and `sluice refresh` with no branch refreshes the repository of the folder it runs in. Forming it asks nothing and runs nothing. Each profile states it, with no default.

- Not taken: a yes or no part, such as "keeps the copies". A refusal on a host with sluice must name how to refresh the repository, also where the place's merge queue names no refresh, so the fetcher gives the command.
- Not taken: a default of none, as `MergeQueue::refresh` has. The fetcher's answer decides whether the guard refuses, and a profile that left it out would decide that by accident.

### 3. `sluice refresh` is formed in one place

The sluice merge queue profile holds the text as one constant, which `Sluice::refresh` and `SluiceFetcher::refresh` both give. The sluice fetcher already asks sluice host through that profile's `ask` and `Sluice`. The git fetcher gives none. The unit test `each_fetcher_says_whether_flume_fetches_for_itself` in `profiles.rs` binds each fetcher through `profiles::fetcher`, as `core_built` and `host_fetcher` bind it, from a managed layer that names `sluice`, `git` or none, and reads its refresh.

### 4. The engine's answer

`Engine::refresh(place)` reads, in order:

1. The engine's host's fetcher. With none, it answers `CouldNotRead` with the fetcher's words, since an engine with no fetcher reads no base either. Where the fetcher names no refresh, it answers `NotKept` and reads nothing of the place.
2. The place's held state. Where no place stands, it answers `Kept` with the fetcher's refresh and copies that could not be read, naming the place.
3. The place's binding. Where it names a merge queue that is bound and names a refresh, the answer is `Kept` with that refresh and the merge queue's copies of the repository. Otherwise, where the binding names no merge queue, the merge queue names no refresh, or the binding cannot be read, the answer is `Kept` with the fetcher's refresh and its copies of the repository.

Each set of copies is given by `CopiesStatus::of` at the host's clock, read with no call to a remote. `Refresh` keeps its three variants. `NotKept` now means that the host's fetcher is flume's own, and `CouldNotRead` that the engine has no host's fetcher.

- Not taken: letting the call go where the binding cannot be read. The fact is the host's. The fetcher's copies need no binding, and the fetcher's refresh names how to bring the copy up.
- Not taken: preferring the fetcher's refresh over the merge queue's. The claim keeps the merge queue's refresh as the command a refusal quotes, and its copies are the ones status gives for the place.

### 5. The refusal's words name the host's fetcher

`remote_reason` says that "this host's fetcher alone" calls the repository's remote, and only when an act needs it, where it said "this place's merge queue alone". The rest stands: each copy as `flume status` prints it, through `copies_lines`, and the refresh to run. The record and status's `refused_acts` do not change.

### 6. The fake fetcher names `fetcher-refresh`

The fake fetcher gives `fetcher-refresh`, naming no tool, until a test calls `fetch_for_itself`, after which it gives none. It logs no ask for either, as forming a command is no act. The default matches the fake merge queue's `queue-refresh`: the guard's tests read a refusal by default, and a test of the other side sets it. No other engine test reads the refresh, so the default changes nothing else.

### 7. The comments, the seam's comment and the pages

- `MergeQueue::refresh`'s comment says that it is the command a refusal quotes, and that the host's fetcher, not the merge queue, says whether flume fetches for itself. The message of `a_merge_queue_names_no_refresh_unless_its_profile_does` stops saying that such a merge queue keeps no copy.
- Each comment, and the one in `devenv.nix`, that cites `flume-reads-each-acts-base-through-the-fetcher-its-host-names` cites `flume-reads-whether-a-host-runs-sluice-from-one-fact`. The comments of `refresh.rs` and `hook.rs` say that the guard reads the host's fetcher.
- The Claude Code guide, its row of PreToolUse and its paragraph on the guard, says that the guard refuses a call to a remote where the host's fetcher is sluice, `[host] fetcher = "sluice"`, whatever the place's merge queue, and lets it go where flume fetches for itself. The configuration reference's row of `fetcher` says that the guard reads it too.

## Risks / Trade-offs

- [A host whose repositories bind a sluice merge queue, but whose managed layer names no fetcher, now lets an agent fetch] → It reads every base through flume's own git fetcher too. The claim accepts this consequence, and the configuration reference says which key turns both on.
- [A place on a host with sluice whose binding names no merge queue now refuses an agent's fetch] → This is the claim's point: sluice host alone fetches that clone. The refusal names `sluice refresh` and the copy's age.
- [A third fetcher profile] → `Fetcher::refresh` has no default, so the build refuses a profile that does not say whether flume fetches for itself.
- [The hook builds the core for every line that calls a remote] → As before: only such a line builds it, and the fetcher's answer is text, read with no call.
