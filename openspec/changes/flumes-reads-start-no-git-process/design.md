# Design

## Context

flume starts git in one place: `Git::command` in `crates/flume/src/git.rs`, which every `Git` helper goes through. `Git::at` finds where git runs, `-C <folder>` or `--git-dir <bare>`, from the file system alone. A read costs one process or more: `file` runs `cat-file -e` and then `show`, and `default_branch` runs `remote`, `symbolic-ref` and `rev-parse`.

The reads, by who makes them:

| Reader | Reads through git | Reached from |
|---|---|---|
| git's history, `GitHistory` (`host/history.rs`) | `rev-parse`, `merge-base --is-ancestor`, `rev-list`, `log -1 -- <path>`, `log <start>..<head> -- <path>`, `ls-tree -r`, `rev-parse --git-common-dir`, the default branch, `config --get remote.origin.url`, `check-ref-format --branch` | status, each settle, each wake, each offer, and the acts |
| the place profile, `git_worktree` | `worktree list --porcelain`, `status --porcelain=v2 --branch --untracked-files=all -z`, `rev-parse --git-common-dir` | status of a standing role's checkouts, a settle's undo, a tidy, a launch's location, a settle's forecast |
| the change profile, `openspec` | `rev-parse`, `ls-tree`, `cat-file` and `show`, `ls-tree -r -t`, and `archive` piped to `tar` for OpenSpec's checkout | status, each settle, a start, a launch |
| the kinds profile, `weir` | `rev-parse`, `cat-file` and `show` for each file of the kinds, the lock and the binding, and the default branch | a launch, a wake, a settle's notes, status `--binding` |
| the merge queue profile, `sluice` | `remote`, `rev-parse` and `cat-file` and `show` of its policy, `rev-parse` of a base as the copy holds it | status, a settle's outcome, a submit, a take |
| the command, `commands/place.rs` | `rev-parse --git-common-dir`, `--show-toplevel`, the default branch | a command naming a place or a launch with no base |

git also runs for acts: a place's `worktree add -b`, `worktree prune` and `branch -D` at its make, a checkout's `worktree add --detach`, `checkout --detach` and `worktree remove`, a place's `worktree remove`, a branch's `cherry` and `branch -D` at its removal, and `fetch` and `ls-remote` for a launch's base, a submit and a take.

One read path reaches a fetch. An offer's decision resolves the offered launch with no write (`offer_resolves`), and `resolve_launch` reads the base with `base_now`, which asks the merge queue's `base_revision` or the history's `origin_branch`. Each is a fetch. flume host decides the offers at each run of its lead, so each live offer it has not taken fetches its base at each run.

One read reads git's state through a program that flume starts. A settle of a base place forecasts its branch onto its base with the sluice profile's `forecast`, which runs `sluice submit <base> --check --head <branch> --json` in the repository. The `sluice` program asks sluice host's socket `forecast`, and sluice host forms the combination. The sluice profile already asks sluice host's socket for `status`, `overview` and the inbox (`flume-reads-sluices-records-on-sluice-hosts-socket`), and the pinned sluice, 0.122.0, answers `forecast` there.

sluice host already reads its repositories with gix in its own process, and starts git only to reach a remote or to change a repository (`sluice-host-reads-git-in-process-and-starts-git-only-to-reach-a-remote-or-change-the-repository`). Its workspace takes gix 0.89, with the features `max-performance-safe`, `sha1`, `basic`, `revision` and `status`.

## Goals / Non-Goals

**Goals:**

- Status, each settle, each wake and each offer read in flume's own process, and start no git process (`flumes-reads-start-no-git-process`).
- Every read of a repository moves to the reader, so an act's own reads start no process either.
- An offer's decision makes no call to a remote.
- No read of status, a settle, a wake or an offer reads git's state through a program that flume starts.
- A test over real git counts the git processes of the reads.

**Non-Goals:**

- An act's call to a remote. A launch's base, a submit and a take still read their base with `base_revision` or `origin_branch`. Moving them to sluice host's head ask is a later unit of `sluice-host-alone-fetches-and-only-when-an-act-asks`.
- The other programs that a read starts and that read no git state. `openspec` in the change profile reads the files of a checkout that holds no repository, where no kept reading answers. The inbox's `sluice inbox --json`, which runs only where no sluice host answers, reads sluice's records. The `tar` of the change profile goes, since the checkout is written from the reader's blobs.
- The child call. `flumes-git-calls-go-through-weir-residents-child-call` runs each git process of flume through weir-resident's child call, in a change of its own. This change takes git processes away and starts none.

## Decisions

1. **flume reads with gix, as sluice host does.** flume takes gix at sluice's version, 0.89, with sluice's features: `max-performance-safe`, `sha1`, `basic`, `revision` and `status`. It opens the repository at each read, with none of git's variables of the environment applied, as sluice's `git_read::open` does, and keeps nothing between reads (`status-reads-each-fact-where-it-lives-and-changes-nothing`). sluice host and flume host read the same clones, so one library reads them, and the two tools cite one design (`sluice-host-reads-git-in-process-and-starts-git-only-to-reach-a-remote-or-change-the-repository`).
   - Not taken: git2. timber reads with git2, but git2 links libgit2, a C library, into flume's static binary. gix is Rust alone, and sluice already takes it.
   - Not taken: git's answers kept in a cache. A cache still starts git at each change of a repository, and flume keeps no fact between reads.
   - Not taken: a crate of weir that holds both tools' reads. flume reads refs, objects, trees, ancestry and a worktree's status. sluice also reads a session, its hooks' folder and a remote's address with its rewrites. They share the library and the opening of a repository. A crate of weir is a change to weir for its owner to propose.
2. **One reader beside `Git`.** `crates/flume/src/git.rs` keeps `Git::at`'s search of a folder, and gives it to both forms. The reader opens the repository that `Git::at` finds: the folder's repository, or the bare repository beside its worktrees. It answers each read that `Git` answered, with the same words where it cannot: a commit that a revision names, a file at a revision, the paths of a tree at a revision, the names in a folder of a tree, the common folder, the remotes, the default branch with `origin/HEAD` read from the copy, a ref's commit, a configuration value, ancestry, the commits between two revisions, a branch name's validity, the worktrees with their locks, and a worktree's branch, head and the paths it holds beyond its commits. `Git` keeps only the acts and the calls to a remote listed in Context. The branch's removal keeps its `git cherry`, which judges each commit by its change against the base (`a-branch-goes-only-when-its-base-holds-each-change-of-it`). It runs only for that act, and reading patch IDs in-process is a design of its own.
3. **git's history reads as git answers.** `GitHistory` reads each of its answers with the reader. `newest_touching` and `in_commit_since` walk the commits from the head with git's default simplification of history: a commit whose entry at the path equals its one parent's touches nothing, and a merge whose entry equals one parent's follows that parent alone. `newest_touching` gives the first commit that touches the path in the order `git log` gives, and `in_commit_since` asks whether any commit that touches the path is not reached from the start. `valid_branch` checks `refs/heads/<name>` as `git check-ref-format --branch` does. `origin_branch` keeps its fetch. A test reads a table of histories with each answer compared to git's own, run by the test.
4. **A place reads its worktree in-process.** The place profile reads the entry of a place from the repository's worktrees and their lock files. It reads the place's branch and head, `(detached)` at a detached head as `git status --porcelain=v2` names it, the uncommitted paths of the index against `HEAD` and of the worktree against the index, the paths in conflict, and every untracked path, ignored paths left out. The read writes nothing: `git status` could refresh the index, and the reader never does. A test reads a table of places, each compared with `git status --porcelain=v2 --branch --untracked-files=all` in it.
5. **The change profile writes OpenSpec's checkout from the reader.** `Inputs::of` lists the tree with the reader. `Checkout::of` writes each listed file's blob at its path in the checkout, a link as a link and an executable as an executable, where `git archive` and `tar` wrote them. The kept reading's key, the listing of mode, object and path, stays as it is, so a reading kept before this change still answers.
6. **The kinds and merge queue profiles read through the reader.** The kinds profile reads each kind's file, the lock and the binding at a revision with it. The merge queue profile reads its policy and a base as the copy holds it with it. Their answers and their words do not change.
7. **An offer's decision reads its base from the copy.** The history gains `origin_held`: a branch at `origin` as the host's copy holds it, `refs/remotes/origin/<branch>`, with no call to a remote. It answers `At`, `NoOrigin`, or `Lacks` where the copy holds no such ref. `resolve_launch` takes how it reads its base. An offer's decision reads it held: the merge queue's `base_held`, else `origin_held`, else the clone's own branch. A launch from a won take reads it now, as a launch does. `FakeHistory` gives `origin_held` and logs it. The conformance count `calls` adds a decision of a drive's offers to each of its 100 rounds, with one open offer declined for room, and still counts no `origin_branch` and no `base_revision` (`a-host-fetches-only-for-an-act-even-under-load`).
   - Not taken: the decision reads no base. The decision reads the kinds at the base's revision to find whether the host lacks a kind, so it needs a revision.
8. **A test counts the git processes.** The test `reads`, `crates/flume/tests/profiles/reads/main.rs`, is a target of its own with no libtest harness. Its `main` writes a `git` that appends its parent's process ID to a file at each call and runs the real `git` by its path, and puts the program's folder first on the process's path before any thread starts. The count is of the lines that name the test's own process, so a git that another program runs, as `openspec` may, is not counted as flume's. It makes its scratch repositories through that `git`, then begins the count again. It runs 100 rounds of each read that status, a settle, a wake and an offer make of `GitHistory` and of the profiles, and the count is 0. Then it moves a checkout, and the count is above 0. `flume:test` runs it in the fast layer.
   - Not taken: the test in the `calls` target. The gate runs that target whole, and the gate runs no test but the count of the calls to a remote (the user, 2026-12-03).
   - Not taken: a counter of processes in `Git`. A tool's build holds no item that only its tests use (`a-tool-has-no-mode-that-only-its-tests-use`).
   - Not taken: the path changed inside libtest's threads. A change of the environment races each thread that starts a process.

9. **A settle's forecast asks sluice host's socket.** The sluice profile's `forecast` asks sluice host `{"ask":"forecast","folder":<repository>,"branch":<base>,"worktree":<repository>,"head":<branch>,"json":true}` on its socket, as `sluice submit --check` asks it, and reads the answer's code, output and errors as it read the program's exit, output and errors. Where no sluice host answers on the socket, the forecast could not read, with the words naming the socket, and the next settle forecasts again. A settle's inbox starts sluice host on a bare install where none answers, as it does today. The forecast submits nothing and starts no program. A unit test gives the profile a `sluice` that is no program and a stand-in sluice host on its socket, as `the_inbox_is_asked_of_sluice_host_on_its_socket_and_starts_no_sluice` does.
   - Not taken: the socket first and the program where no host answers, as the inbox does. The program reads git's state, and a read through it breaks `flumes-reads-start-no-git-process` whenever sluice host is down.

## Claims this design relies on

- `flumes-reads-start-no-git-process@7eeb52773ee3`: the rule this change builds, each of its lines: reads in flume's own process, no git process for status, a settle, a wake or an offer, git only for an act that writes or a call to a remote, no read of git's state through a program that flume starts, and each git process that stays through the child call of `flumes-git-calls-go-through-weir-residents-child-call`.
- `sluice-host-alone-fetches-and-only-when-an-act-asks` and `a-host-fetches-only-for-an-act-even-under-load`: reads use the copy, the acts that call a remote, and the count of the calls.
- `status-reads-each-fact-where-it-lives-and-changes-nothing`: the reader keeps nothing between reads and writes nothing.
- `sluice-host-reads-git-in-process-and-starts-git-only-to-reach-a-remote-or-change-the-repository`: the family's one design for reading git in-process, which flume cites.
- `each-process-a-tool-starts-goes-through-weir-residents-child-call` and `flumes-git-calls-go-through-weir-residents-child-call`: each git process that stays runs through the child call, in that change.
- `code-outside-a-profile-names-no-tool`: git and gix are named only in the `flume` crate's `git.rs`, `host/history.rs`, the profiles and `commands/place.rs`. The core reads through the history interface and the seams: the place seam through `git_worktree`, the change seam through `openspec`, the kinds seam through `weir` and the merge queue seam through `sluice`.
- `the-place-seam-makes-and-removes-a-worktree-all-or-nothing`, `the-change-seam-reads-a-change-at-a-revision-and-writes-nothing`, `the-kinds-seam-gives-the-same-kinds-for-the-same-revision-and-changes-nothing` and `a-branch-goes-only-when-its-base-holds-each-change-of-it`: what each profile reads and keeps.
- `a-launch-is-offered-only-to-hosts-that-can-take-it`: an offer's decision is the launch's own resolution, with no write.
- `flume-reads-sluices-records-on-sluice-hosts-socket` and `residents-ask-each-other-by-socket`: the forecast asked on sluice host's socket, as the records are.
- `a-tool-has-no-mode-that-only-its-tests-use`, `wrong-input-is-one-table-of-cases-for-each-input`, `a-leaked-child-fails-its-test` and `logic-is-tested-as-units-and-few-tests-run-the-binary`: the tests.
- `a-tools-dependencies-leave-its-license-free`: gix is MIT or Apache-2.0.

The decisions of this design are proposed to Boom as `flume-reads-a-repository-with-gix-as-sluice-host-does`, for flume.

## Risks / Trade-offs

- [gix answers a read otherwise than git] A racy file, a sparse checkout, a merge's simplification or a gitlink can differ. → The tables of histories and places compare each answer with git's, and the seam scenarios over real git stay as they are.
- [A repository gix cannot open] A reftable or SHA-256 repository is refused with gix's words. → The host's clones are made by sluice host and git with the files backend and SHA-1, as sluice host reads them.
- [The build grows] gix adds crates to the build. → sluice's build takes the same, and no C library is added.
- [The child call's change touches the same files] `flumes-git-calls-go-through-weir-residents-child-call` changes `Git::at` and each profile's `Git`. → Whichever lands second takes the other in: the reader takes no child call, and `Git` keeps only the acts that the child call runs.
- [An offer is decided on a stale copy] The copy can lag the remote. → The launch from a won take reads its base now, and a decision that the copy gets wrong is a take that its launch refuses, or a decline that the next run of the lead decides again.

## Migration Plan

Nothing moves. The kept readings of the change profile keep their key. A revert puts the git processes back, and nothing else reads what this change writes.
