# Design

## Context

`sluice-host-alone-fetches-and-only-when-an-act-asks` makes sluice host each host's one fetcher of its clones. Its point 9 says that status, each settle, each wake and every read make no call to a remote and no head ask, and that status gives the age of the copy beside each base, each head of a bolt and each binding. Its point 6 has sluice host keep, for each repository and remote, when its last answered fetch began and ended, and the words of a refusal that stands. `a-host-fetches-only-for-an-act-even-under-load` asks flume's suite to count the calls, with fakes and over real git, and the gate to run the count.

flume made these calls to a remote from its reads:

| Read | Call | Who read it |
|---|---|---|
| the sluice profile's `base_revision` of a bolt | `git fetch` of the branch | status, at each bolt, at each read of status |
| the sluice profile's `base_revision` of a conflict's base | `git fetch` of the base | a settle reading a conflict whose record names no base |
| the weir profile's `read_binding` | `git fetch` of the default branch | a launch, a wake of a standing role, a notes launch |
| `Git::default_branch` with no `origin/HEAD` | `git ls-remote --symref`, then a fetch | status's read of a repository, a wake, an offer, a launch naming no base |

flume host reads status again after each settle, at each event in its state folder and at each commit that a store takes, so the first row ran many times a second while places worked.

## Decisions

1. **The default branch is `origin/HEAD` as the copy holds it.** Where the repository has `origin`, `Git::default_branch` gives the branch that `refs/remotes/origin/HEAD` names, where that branch names a commit. Where the ref is unset, it gives none, with words saying that the copy names no default branch of `origin` and that a fetch sets it. It runs no `git ls-remote`, no fetch and no `remote set-head`. A repository with no `origin` keeps its own `HEAD`'s branch (`sluice-host-alone-fetches-and-only-when-an-act-asks`, point 10).
2. **The binding is read from the copy.** The weir profile's `read_binding` reads the binding where `read_binding_held` reads it: `origin/<default>` as the copy holds it, else the repository's own branch. `default_revision`, the fetching read, goes. A launch reads the binding at the copy, and its base where today's act reads it, until unit 7.
3. **`base_held`: a base where it lives, as the copy holds it.** The merge queue seam gains `base_held(repository, base) -> BaseRevision`, with no call to a remote. The sluice profile reads `refs/remotes/<remote>/<base>` where the policy lands the base on a remote, `refs/heads/<base>` where it lands it locally, and `Unlanded` where it lands no such base. A tracking ref that the copy lacks is refused, naming the ref. `base_revision` keeps its fetch, and only the acts read it: a launch's base, a submit of a bolt and a take. Unit 7 moves those acts to sluice host's head ask.
4. **Status and settles read with `base_held`.** Status reads a bolt's head with it, and a settle reads the base of a conflict whose record names none with it, in the core and in the sluice profile's outcome. `base_place_head` and `revision_of` keep the act's read for a submit and a take, and status reads `base_place_held`.
5. **`copies`: the age of each copy, as its keeper gives it.** The merge queue seam gains `copies(repository) -> CopiesRead`: `Read { copies }`, each `RemoteCopy { remote, began, ended, refused }` with RFC 3339 times to the second, or `CouldNotRead { reason }`. The sluice profile asks sluice host `{"ask":"overview","folder":<repository>,"json":true}` and reads its top-level `copies` list, the shape that sluice's unit 2 (`sluice-host-gives-the-age-of-its-copy-of-each-repository`) settled. The list is empty for a repository whose branches live on no remote. An overview with no `copies` key, from a sluice host older than unit 2, reads as could not read, naming the key.
6. **Status gives `copies` with their age.** Status asks each repository's merge queue for `copies` once for every place of that repository in one read, beside the read of its submissions. It gives each place, each checkout and each repository `copies`: `{"read": [...]}`, each copy with `remote`, `began`, `ended`, `refused` and `age`, the seconds from `began` to the host's clock at the ask, or `{"could_not_read": <words>}`. A place, a checkout or a repository whose binding names no merge queue gets none. A copy that no fetch answered has no `began` and no `age`. `flume status` prints a line for each copy: `copy of <remote>: fetched <age> ago, at <began>`, or `never fetched`, with a refusal that stands.
7. **The count runs in the gate.** The conformance scenario `calls` and the test `calls` in `crates/flume/tests/profiles/calls/main.rs` are the count of `a-host-fetches-only-for-an-act-even-under-load` for flume. The tasks `conformance:calls` and `flume:calls` run them, each tagged `check-static` beside `check-fast`, in `target/calls`. `check-layers.sh` takes a task named `calls` as a gate task, as it takes `schema-generated`. The gate ran no test before (the user, 2026-12-03). The claim, accepted on 2026-12-12, asks each gate to run the count, so the count is the one test that the gate runs.

## The counts

- Over the fakes, on the fake host's clock: five live bolts, the last one's branch unreadable where the merge queue lands it, a change at work on the first, and a role's run live. 100 rounds, six seconds apart, of a settle, a status of every place, a status of each bolt and a wake of the role's address make no call to `origin_branch` or `base_revision`. Status still gives the first bolt's head and the last bolt's words. On main the count is 1,000.
- Over real git: a remote whose main binds sluice and whose policy lands main and `train/*` on `origin`, with five bolts. Three clones of it: one with `origin/HEAD`, one without, and one whose `origin` is unreachable. Each clone's `origin` runs an `upload-pack` that writes a line at each call. 100 rounds of each clone's default branch, its binding, its binding held and whether sluice lands main, and of each bolt's head held, write no line. On main the count is 1,002.

## What stays

- `origin_branch` and `base_revision` keep their fetch for the acts, until unit 7.
- A settle of a bolt whose kind names a fix asks sluice for a forecast, `sluice submit <base> --check --head <bolt>`. flume makes no call to a remote for it. Whether sluice host fetches for it is sluice's rule (`sluice-host-alone-fetches-and-only-when-an-act-asks`, point 5, the early check for conflicts).

## Risks

- A launch now reads its binding at the copy, which can be older than origin's default branch. sluice host's fetch for the act brings the copy up, and status shows the age.
- A clone with no `origin/HEAD` has no default branch until a fetch sets the ref. On deneb, only backoffice's and website's clones lack it, and neither holds a ref.
