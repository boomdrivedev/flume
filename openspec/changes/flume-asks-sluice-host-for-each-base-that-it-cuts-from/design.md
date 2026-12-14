# Design

## Context

See proposal.md for why. Unit 6, `flume-reads-the-copy-and-gives-its-age-in-every-read`, moved every read to the copy. The acts still call the remote for themselves:

| Act | Read today | Call |
|---|---|---|
| a launch, where the merge queue lands the base | the sluice profile's `base_revision` | `git fetch <remote> +refs/heads/<base>:…` |
| a launch, where no merge queue lands the base | `History::origin_branch` | `git fetch origin …`, then `git ls-remote --exit-code` where it fails |
| a move of a standing role's checkout | `base_now`, as a launch | as a launch |
| a submit of a base place by name | `revision_of`, through `base_revision` | `git fetch` |
| a take | `revision_of`, through `base_revision` | `git fetch` |
| a launch in a copy with no `origin/HEAD` | `History::record_default_branch` | `git fetch origin` of every branch |

The CLI's `flume launch` with no `--base` also records the default branch through `GitHistory` in its own process (`crates/flume/src/commands/place.rs`).

sluice host answers the head ask from sluice 0.129.0: `{"ask": "refresh", "folder", "branch", "remote", "json"}` on its socket, answered by `stderr` lines every ten seconds while it fetches, then an `output` whose `stdout` is the refresh's document, `branch`, `remote`, `revision`, `began`, `ended` and `refused`, and whose `code` is 0 where the branch is there, 1 where the remote lacks it, 2 where the repository lacks the remote, and 3 where a refusal stands or sluice failed (`the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch@6cd552a63362`). Its fetch sets `refs/remotes/<remote>/HEAD` where it is unset, reading the remote's HEAD one time in each hour at most. flume pins 0.122.0, and deneb runs 0.126.0. Neither answers the ask.

flume has no setting that says whether a host runs sluice. The claims speak of "a host whose configuration turns sluice on" and "off".

The claims this design rests on:

- `sluice-host-alone-fetches-and-only-when-an-act-asks@8b34f363a28c`, points 2, 3, 7, 9 and 10: the acts that fetch, the floor, the head ask, reads that never fetch, and flume's fetch on a host with sluice off.
- `a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin@5ee1ddbf7b03`, `a-place-is-a-worktree-on-its-own-branch-cut-from-its-bases-current-revision@3abca5e52f0b`, `flume-hosts-clone-is-the-hosts-one-clone-of-a-repository@687b55780d3a`.
- `a-host-fetches-only-for-an-act-even-under-load@19964faff924`: a launch makes 1 head ask and 0 calls of its own; the gate runs the count.
- `code-outside-a-profile-names-no-tool@b5d4362bd9a3`, `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed@8f0310e47e14`, `a-profile-implements-its-seams-interface-and-nothing-of-the-core@31e73cfbee98`.
- `residents-ask-each-other-by-socket@1c25d836b9e1`, `sluice-host-sends-a-line-every-ten-seconds-while-it-makes-a-change@82eea48f0777`, `the-service-manager-starts-each-resident`.
- `flumes-git-calls-go-through-weir-residents-child-call@57cb10d7a357`, `weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote`, `flumes-reads-start-no-git-process@7eeb52773ee3`.
- `the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it@0770e491d65b`, `tools-at-their-pinned-versions@274efe1244ff`, `flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself@17d689a3fc35`.

## Goals / Non-Goals

**Goals:**

- One owner in flume of every call to a remote: the host's fetcher. The merge queue says where a base lives, and the fetcher reads it there.
- On a host whose fetcher is sluice, no flume process starts `git fetch` or `git ls-remote`.
- On a host whose fetcher is git, one fetch in each floor, at a launch alone, and no `git ls-remote`.

**Non-Goals:**

- The guard that refuses an agent's fetch in a place (`an-agent-in-a-place-calls-no-git-remote-where-sluice-runs@c9153521cad9`). Its change can read the same `[host] fetcher`.
- The fence of the modules that run git's `fetch` or `ls-remote`, which the chore `flumes-gate-fences-its-git-remote-calls` writes on the same bolt. This design keeps flume's one fetch in `crates/flume/src/git.rs`.
- Moving a launch from the command's process into flume host. The git fetcher runs where the act runs, as the acts' fetches do today.
- The forge's API, and sluice host's own floor, backoff and bound of 4 fetches, which are sluice's.

## Decisions

Decisions 1 to 7 are proposed to Boom as `flume-reads-each-acts-base-through-the-fetcher-its-host-names@db17560c74ce`.

1. **The fetcher is a seam the host binds.** `crates/flume-seams/src/fetcher.rs` holds `trait Fetcher`:
   - `head(repository, remote, branch, act: HeadFor) -> RemoteHead`, the head of `branch` on `remote` now, for an act. `HeadFor` is `Launch`, `Move`, `Submit` or `Take`. `RemoteHead` is `At { revision }`, `NoRemote`, `Lacks` or `Refused { reason }`, as `OriginBranch` is for origin.
   - `record_default_branch(repository) -> Result<(), String>`, a launch's ask that the copy record `origin/HEAD` where it names none: `Ok` once the remote answered, or the refusal's words. A repository with no `origin` is answered `Ok` with no call.
   - `copies(repository) -> CopiesRead`, the age of each copy that the fetcher keeps, with no call.

   It is the host's seam, as the terminal is, and no repository's: sluice host fetches every clone under the host's root, whatever each repository binds. So `[host] fetcher` names its profile, as `[host] multiplexer` names the terminal's, and no `[profiles]` table names it. This departs from the design rule that a profile is chosen from the `[profiles]` table alone, for that reason.
   - Not taken: the head ask as an operation of the merge queue seam. A repository that binds no merge queue, or one whose queue lands no such base, still reads `origin` on a host with sluice, and a sluice-bound repository on a host whose sluice host predates the ask would refuse every launch.
   - Not taken: a fetcher inside `GitHistory`. The history names no tool, and the sluice fetcher asks sluice host.

2. **`[host] fetcher` names `sluice` or `git`, from the managed layer alone, and `git` where unset.** `crates/flume/src/host/config.rs` reads it as a word, and `crates/flume/src/profiles.rs` builds the profile it names in `core_with`, refusing another word, naming `host.fetcher` and the profiles. A local layer that gives it is not taken, as `host.clones` is not: the set that runs sluice host names the fetcher of its clones.
   - Not taken: `sluice` where unset. Every launch would be refused on a host with no sluice host, and on deneb until its sluice host is 0.129.0. A host whose set does not yet name the fetcher keeps flume's own fetch at a launch, one time in each floor, which is the rule for a host with sluice off.
   - Not taken: a flag `[host] sluice = true`. Only a profile names its tool, so the setting names a profile, as `multiplexer` does.
   - Not taken: "a host with sluice" read from the place's binding, a merge queue that names a refresh, as the change `flumes-guard-refuses-an-agents-git-remote-calls-in-a-place` reads it. On a host with sluice, a repository that binds no merge queue would then keep flume's own fetch of a clone under the root, which point 10 and `flume-hosts-clone-is-the-hosts-one-clone-of-a-repository` rule out: sluice host fetches every clone under the root, whatever each repository binds. `[host] fetcher` is flume's one fact of whether sluice runs, and the guard reads it too: its refusal goes where the host's fetcher is sluice.

3. **The merge queue says where the base lives, and fetches nothing.** `MergeQueue::base_revision` goes. `MergeQueue::base_lives(repository, base) -> BaseLives` takes its place: `Remote { remote }`, `Local`, `Unlanded` or `Refused { reason }`, read from the copy with no call. The sluice profile answers it from the policy as `base_held` reads it (`lands`), and runs no `git fetch`. `base_held` stays, the read of status and settles.
   - Not taken: `base_revision` asking sluice host's refresh itself. Two profiles would then reach the remote for one act, and a sluice-bound repository on a host whose fetcher is git would still ask sluice host.

4. **Each act reads its base through the fetcher.** In `crates/flume-core/src/launch.rs` and `base.rs`, `base_now` and `revision_of` take the act:
   - `Remote { remote }`: the fetcher's head of the base on `remote`. `At` is the revision, `BaseFrom::MergeQueue`. `Lacks`, `NoRemote` and `Refused` refuse the act with words naming the remote.
   - `Local`: the host's own branch, `BaseFrom::MergeQueue`, with no ask.
   - `Unlanded`, or no merge queue: for a launch and a move, the fetcher's head on `origin`: `At` from `origin`, `Lacks` and `NoRemote` the host's own branch, `Refused` refuses. For a submit and a take, the host's own branch, as today.
   - `Refused`: refuses the act.

   A launch and a launch from a won take read `HeadFor::Launch`, a standing role's move `Move`, a base place's submit by name `Submit`, and a take `Take`. The engine is built with its fetcher by `Engine::with_fetcher`. An engine built with none refuses each act's read of its base, naming that it has no fetcher, so a builder that forgets it fails at once, not by reading a copy that may lag.

5. **A launch records its default branch through the fetcher, and never fails for that alone.** `launch_default_branch` reads `History::default_branch`. Where the copy names none, it asks `Fetcher::record_default_branch`, and then reads it as an offer's decision does, `decided_branch`: `origin/HEAD` where the record set it, else the branch the copy names. A launch is refused only where the fetcher refused, with its words, or the copy names no branch at all. The CLI's `default_base` takes the same read through the host's fetcher. `History::origin_branch` and `History::record_default_branch` go, and the history makes no call to a remote.
   - Not taken: refusing where the record set no `origin/HEAD`. sluice host reads a remote's HEAD one time in each hour at most, so a second launch within the hour would be refused for the copy alone, which point 10 rules out.

6. **The sluice fetcher asks sluice host's refresh.** `crates/flume/src/profiles/fetcher/sluice/` asks through the sluice profile's socket client, `crates/flume/src/profiles/merge_queue/sluice/ask.rs`, which gains the `refresh` ask and an answer read past each `stdout` and `stderr` line to the `output`.
   - `head`: where the copy holds no remote `remote`, `NoRemote` with no ask. Else `{"ask": "refresh", "folder": <repository>, "branch": <branch>, "remote": <remote>, "json": true}`. Code 0 gives `At` at the document's `revision`, 1 `Lacks`, 2 `NoRemote`, and 3 `Refused` with the remote's words and the copy's age, `as fetched at <began>`, or `never fetched`.
   - `record_default_branch`: `{"ask": "refresh", "folder": <repository>, "remote": "origin", "json": true}`. Code 0 is `Ok`. Any other is the refusal's words.
   - `copies`: the overview's `copies`, as the merge queue profile reads them.
   - A sluice host whose hello names a release before 0.129.0 is refused with no ask, naming its release and 0.129.0. No socket, an `error` line or no line within `WITHIN` is refused in the socket's words. flume starts no sluice host and no `sluice` command, and runs no git.

7. **The git fetcher fetches at a launch alone, one time in each floor.** `crates/flume/src/profiles/fetcher/git/` is built over flume's state folder, the child call and the host's clock.
   - `head` for `Move`, `Submit` and `Take` reads `refs/remotes/<remote>/<branch>` from the copy, with no call.
   - `head` for `Launch` and `record_default_branch` make the repository's one fetch, then read the copy. The fetch is `git -c remote.<remote>.followRemoteHEAD=create fetch --quiet --prune <remote> +refs/heads/*:refs/remotes/<remote>/*`, run by `Git::fetch_remote` in `crates/flume/src/git.rs` through the child call, stopped at `TRY_FOR`. One call answers both whether the branch is there and the default branch, so no `git ls-remote` runs.
   - The floor is 10 seconds, sluice's own. Under a lock of the repository's record, `<state>/fetches/<id>`, `<id>` named from the repository's common git directory, a fetch that began within the floor is joined: its answer, or its refusal, stands, and no call is made. The record keeps, for each remote, when the last answered fetch began and ended, when the last fetch began, and the words of a refusal that stands. A launch in another flume process waits on the lock and takes the answer.
   - `copies` gives the record, so status gives the age of that fetch.
   - `Git::fetch_branch`, `Git::remote_holds` and `Git::record_default_branch` go.
   - Not taken: a backoff after a refusal. A host with sluice off has no resident that fetches between launches, and the floor bounds the calls.

8. **Status gives the fetcher's copies where no merge queue keeps them.** A place, a checkout or a repository whose binding names no merge queue gives `copies` from `Fetcher::copies`. One whose binding names a merge queue gives the merge queue's, read with its submissions in one ask, as today. Status's JSON gains no field.

9. **The counts hold the acts.** Over the fakes, `crates/flume-conformance/src/engine/calls.rs` counts the fake fetcher's `head` and `record_default_branch` asks: the reads under load ask none, and a launch, a launch on a bolt, a standing role's start, a base place's submit and a take each ask one. Over real git, `crates/flume/tests/profiles/calls/main.rs` counts each `upload-pack` of a counting `origin`: the git fetcher's heads for 20 launches within one floor make 1 call, one a floor later 1 more, a record joined to a launch's fetch none, and heads for a move, a submit and a take none. The sluice fetcher, against a stand-in sluice host that answers the `refresh` ask from the clone and counts each ask, makes no call to `origin` and one ask for each head. The test's clock is the git fetcher's, stepped by the test, so the floor is read with no real time (`a-gate-test-asserts-no-real-time-bound@c64dd66adb0a`).

10. **flume pins sluice 0.129.0.** `devenv.nix` takes the first release whose sluice host answers the `refresh` ask, with its three checksums. The tools layer's sluice tests run the sluice fetcher against it. The module declares `host.fetcher` as a word.

## Risks / Trade-offs

- [A host whose set names `fetcher = "sluice"` while its sluice host predates 0.129.0 refuses every launch.] → The refusal names sluice host's release and 0.129.0. The set moves sluice and the setting together.
- [A host that runs sluice but whose set does not name the fetcher keeps flume's own fetch at a launch.] → It is one fetch in each floor, at a launch alone, which is the rule for a host with sluice off. Status gives `host.fetcher` with its layer.
- [On a host whose fetcher is git, a move, a submit and a take read the copy, which no act but a launch brings up.] → The rule for a host with sluice off. Status gives the age of the copy.
- [A launch whose copy names no default branch after its record takes the branch the copy names.] → sluice host sets `origin/HEAD` at its fetch where it is unset, so this holds only within the hour after a read of the remote's HEAD found none. Status gives the base.
- [The git fetcher runs in the command's process, a client.] → As the acts' fetches do today. On a host with sluice, no flume process calls a remote.
- [`base_revision` goes from the merge queue seam.] → The sluice profile and the fake are its only implementations, and both take `base_lives`.

## Migration Plan

1. This change lands with sluice pinned at 0.129.0. Every host keeps `git` as its fetcher until its managed layer names another.
2. Boomdrive's set writes `host.fetcher = "sluice"` in flume's managed layer where its sluice module is on, in the same move as a sluice of 0.129.0 or newer. That is a change to boomdrive, outside this repository.
3. Rollback: the set drops `host.fetcher`, and flume fetches for itself at a launch alone.
