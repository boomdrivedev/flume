# Design

## Context

See proposal.md, "Why". What flume has today, on this change's base:

- **The tidy.** `Engine::tidy_place` (`crates/flume-core/src/tidy.rs`) removes the worktree, then asks the place seam's `remove_branch`. Where the branch holds a commit whose change its base lacks, the seam answers `BranchRemoved::Kept { commits }`. The tidy then names the branch once, in `Tidied::branches_kept`, and removes the place's held state. Nothing records the kept branch after that answer.
- **The launch.** `Engine::resolve_launch` (`crates/flume-core/src/launch.rs`) gives the place its branch, `<prefix>/<name>`, and its location, `<kind>--<name>`. `Engine::make_resolved` writes the held state and then asks the place seam's `make`. A branch that stands answers `MakeOutcome::BranchExists`. The launch is then refused with "the branch … already exists", and its held state is removed.
- **The seams.** The place seam (`crates/flume-seams/src/place.rs`) makes a worktree only on a new branch, and touches no branch or location that stands (`the-place-seam-makes-and-removes-a-worktree-all-or-nothing@ef0e21bbf5b1`). The history seam reads a branch's head from the copy's refs, in flume's own process (`History::head`; `flumes-reads-start-no-git-process@7eeb52773ee3`). The store seam keeps the host's own documents by `HostKey`, compare-and-set on a version (`crates/flume-seams/src/store.rs`). The state directory profile puts each kind of host document in a folder of its own.
- **flume's store of a drive.** `PlaceLaunched` holds the place's address, `owner/name`, which is none for a clone with no forge origin. It also holds the kind's identity, the name and the branch. `PlaceEnded` holds the end. Neither one records whether the tidy kept the branch. The store's schema is the cloud's (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@fb8b3b331320`).

The claims this design relies on, beside those the proposal names:

- the place and its branch: `a-launch-makes-one-place-whole-or-leaves-nothing@a8fe1abccdb7`, `no-act-leaves-a-worktree-or-branch-that-the-held-state-does-not-name@3586834dfec9`, `no-place-checks-out-its-base-and-no-two-live-places-share-a-branch@89f957800e72`, `a-place-is-a-worktree-on-its-own-branch-cut-from-its-bases-current-revision@3abca5e52f0b`, `the-place-seam-makes-and-removes-a-worktree-all-or-nothing@ef0e21bbf5b1`, `flume-never-commits-merges-rebases-or-lands@e9bef72e4e65`, `a-base-places-branch-is-the-merge-queues-to-make-and-close@5278a2c74a22`, `a-worktree-names-its-one-submitter@e3f949d727a0`, `a-place-is-made-ready-only-by-its-merge-queues-equipping@9b3e2f2f150b`;
- the records: `a-hosts-own-bookkeeping-stays-apart-from-every-drive@b134ed8b4a89`, `flumes-store-keeps-each-place-after-its-document-goes@60b51c67a32b`, `every-act-of-flume-is-safe-to-repeat@ce357261788a`, `an-upgrade-of-flume-or-sluice-starts-with-no-state@7b54881d4001`;
- the stages: `a-deliverable-counts-only-when-made-since-its-stage-started@9d02b07df660`;
- the surfaces: `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields@3fa3e02b37a9`, `flume-refuses-a-launch-that-asks-for-more-than-it-runs@1db83aa8ade3`, `names-use-the-domains-terms@2a24f1484f0d`;
- the code and the tests: `code-outside-a-profile-names-no-tool@b5d4362bd9a3`, `a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`, `one-conformance-suite-holds-every-profile-to-flumes-contracts@cfefdcfab3eb`, `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`.

## Goals / Non-Goals

**Goals:**

- A caller relaunches a place whose kept branch blocks its name. The caller names the branch's head, and the new place starts there with the kept work.
- flume takes up only a branch that it kept, for the same repository, kind and name.

**Non-Goals:**

- Branches that flume kept before this release. They have no record, so a launch over one is refused as before. No code converts earlier state (`an-upgrade-of-flume-or-sluice-starts-with-no-state@7b54881d4001`).
- A base place's branch, which the merge queue keeps, and a standing role's place, which has no branch. The tidy records neither, so a launch that names a head for one is refused as naming a head that flume kept no branch for.
- A head in the cloud's offer. `LaunchOffered` is the cloud's schema. An offered launch over a kept branch is refused, naming the branch and its head.
- Status or the store naming that a place took a branch up. The launch's answer is the place's status, as for any launch.
- The tidy naming the kept branch's head in its answer. The refusal of a launch that names no head gives the head.

## Decisions

### 1. The record of a kept branch is a document of the host's own

When `remove_branch` answers `Kept { commits }`, the tidy reads the branch's head through the history seam and writes one host document:

```rust
HostKey::Kept { repository: String, branch: String }   // the clone's folder as the place names it, and the branch
HostDocument::Kept(KeptBranch {
    kind: String,      // the kind's name, `change`
    name: String,      // the place's name
    place: PlaceId,    // the place that kept it, its location
    head: Revision,    // the branch's head when it was kept
    kept_at: Seconds,
})
```

The state directory profile keeps each record in a file of its own under `kept/`. The file is named for the repository and the branch, flattened as a drive's notes are named, so that no name reaches outside the folder.

The record is written by compare-and-set at the version that the tidy read. That version is none where no record stands, so a stale record is written over. The place's held state goes only once the record is written. A write that does not land keeps the place, with the store's words in the host's log. The next settle's tidy reads the place gone, runs `remove_branch` again, which keeps the branch again, and writes the record again (`every-act-of-flume-is-safe-to-repeat@ce357261788a`). When `remove_branch` answers `Removed` or `Gone`, the tidy removes a record that stands for that repository and branch.

The record is a fact of the host, since the kept branch lives in the host's clone. It is kept apart from every drive, and it never syncs (`a-hosts-own-bookkeeping-stays-apart-from-every-drive@b134ed8b4a89`). It is "the store records the branch with the place's repository, kind and name" of the narrative `flumes-launches@f3864d1c9ab1`, in the store seam. It also makes good on `no-act-leaves-a-worktree-or-branch-that-the-held-state-does-not-name@3586834dfec9` for a kept branch: the store names it after the place's held state goes.

- Not taken: reading the kept branch from flume's store of each drive, as an ended place of the same address, kind and name on that branch. That store records the launch, not the keep. So a branch that the tidy removed and that something else made again under the same name would read as kept. The address is also none for a clone with no forge origin, so two such clones could not be told apart. The store would hold no head either.
- Not taken: a new event of flume's store. Its schema is the cloud's, so a new version would wait on boomdrive-cloud. A fact of the host belongs in no drive's store.
- Not taken: a mark in git, such as a ref or a config key. flume keeps nothing of its own in a repository.

### 2. The launch names the head, and flume compares it with the branch's head now

`Launch` gains `take_up: Option<Revision>`, the head of the kept branch that the launch takes up. It is serialized only where it is given, so the launch's form only gains a field (`each-surface-answers-from-one-core-in-one-form-that-only-gains-fields@3fa3e02b37a9`). `flume launch --take-up <head>` gives it, and so does `take_up` in the MCP tool `launch`. Each is passed to the core whole. The flag's name is the claim's own verb (`names-use-the-domains-terms@2a24f1484f0d`).

The head is a commit's full id, and it matches only where it equals the id of the branch's head now, read by `History::head`. The refusal gives that full id, so a caller copies it.

- Not taken: an abbreviated id. A prefix is cheap to accept later. Holding to the full id keeps "names the branch's head commit" exact.
- Not taken: comparing with the head in the record. A commit made on the branch after the keep is part of the work that the caller takes up, and naming the head now is how the caller agrees to take it. The record's head is kept for the words and for a reader.

### 3. The launch decides at its resolution, and makes at take-up

`resolve_launch` reads the branch's head after it gives the place its branch and location, and before anything is made:

| The branch | The record of `(repository, branch)` | `take_up` | The launch |
|---|---|---|---|
| stands at `H` | names the launch's kind and name | `H` | takes the branch up at `H` |
| stands at `H` | names the launch's kind and name | none, or not `H` | refused: "the branch `<branch>` that flume kept for `<kind>--<name>` stands at `<H>`; a launch takes it up only where it names that head" |
| stands | none, or one naming another kind or name | given | refused: the branch stands, and flume kept it for no place of `<kind>` `<name>` |
| stands | none, or one naming another kind or name | none | as before: `make` refuses "the branch … already exists" |
| does not stand | any | given | refused: no branch `<branch>` stands to take up at `<head>` |
| does not stand | any | none | as before: a new branch is cut |

Each refusal is made before the held state is written, so nothing is made and the branch and its record stand as they were (`a-launch-makes-one-place-whole-or-leaves-nothing@a8fe1abccdb7`). A record that the store cannot read refuses the launch, naming the document and why. A record is never read as absent.

`Resolution` carries the head that it takes up. `make_resolved` asks the place seam's `take_up` in place of `make`. A refused take-up refuses the launch as a refused make does, and the held state goes, but neither the branch nor the record is touched. Once the take-up is made, the launch removes the record at the version it read. A write that does not land is logged and refuses nothing, since a record that stands for a live place's branch takes no launch: the place's location, and so its id, is taken. Then the launch goes on as any launch does. flume host claims the worktree (`a-worktree-names-its-one-submitter@e3f949d727a0`), readiness runs at the revision of the base that the launch read (`a-place-is-made-ready-only-by-its-merge-queues-equipping@9b3e2f2f150b`), and the kind runs from its first stage. Two take-ups at once meet at the held state's first write, as two launches of one place do. One is made and the other is refused, naming it.

The kept commits count for no stage, since a deliverable counts only when it was made since its stage started (`a-deliverable-counts-only-when-made-since-its-stage-started@9d02b07df660`). A stage's agent finds the work in the worktree. The kinds' own prompts already let the agent go on from a change that stands.

### 4. The place seam's take-up

```rust
/// A worktree at `location` on the branch `branch`, which stands at `head`.
fn take_up(&self, repository: &str, branch: &str, head: &Revision, location: &str) -> TakenUp;

enum TakenUp {
    Made,
    NotAt { head: Option<Revision> },   // the branch's head now, none where it stands not
    LocationExists,
    Refused { reason: String },
}
```

`make` keeps its contract, and touches no branch that stands. Take-up is a separate operation, so that no caller of `make` can take up a branch by mistake. The git worktree profile reads `refs/heads/<branch>` in its own process and runs `git worktree add <location> <branch>`, with no `-b` and no hook. It then reads the worktree's head. Where the add fails, or the head is not `head`, it removes what stands at the location and prunes git's record of the worktree. It never deletes or moves the branch (`flume-never-commits-merges-rebases-or-lands@e9bef72e4e65`). The fake place does the same over the fake git. The fake is proved by the place seam's scenarios alone (`a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`). The core reaches git only through the seam and its profile (`code-outside-a-profile-names-no-tool@b5d4362bd9a3`).

### 5. The tests

- A place seam scenario of take-up, which runs against the fake and the git worktree profile. Beside it, a profile test of a branch that remove-branch kept over real git.
- A store seam scenario of a kept branch's record, by repository and branch. Beside it, a state directory profile test of the record's own file.
- An engine module, `crates/flume-conformance/src/engine/kept_branches.rs`, run alone as `a_launch_takes_up_the_branch_flume_kept` in `crates/flume-conformance/tests/engine.rs`. It holds the scenarios of launching and tidying that this change adds.
- In `crates/flume`: the parse of `--take-up`, the MCP tool's `take_up`, and a command-line test over the fakes, from the tidy's words to the take-up.

## Risks / Trade-offs

- [A person removes a kept branch by hand, and its record stays.] → A launch over a branch that does not stand cuts a new branch as before. That place's tidy writes the record over or removes it. A launch that names a head over a stale record is refused, since no branch stands.
- [Something makes a branch of the same name again after a person removed the kept one, before any launch.] → The record still names it, so it reads as kept. A launch takes it up only at the head that its caller names, and the refusal shows that head first. flume cannot tell that branch from its own without a mark in git, which it does not keep.
- [A caller takes up a branch whose base moved far on.] → The place is cut at the kept head, not the base. It conflicts or fails at its submission as any place does, and its kind's fix stage takes the base in.
- [Branches kept before this release stay blocked.] → Each one is named in the tidy's answer that kept it. The caller relaunches under another name, or the operator removes the branch.

## Migration Plan

None. The record is new and is written from the first tidy that keeps a branch under this release. An older flume host that runs no take-up ignores `take_up`. A newer client has an older resident start again as the newer one first.
