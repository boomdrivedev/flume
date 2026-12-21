# Design

## Context

See proposal.md for why. The change builds `an-agent-in-a-place-calls-no-git-remote-where-sluice-runs@c9153521cad9`, which `sluice-host-alone-fetches-and-only-when-an-act-asks` (point 15, at `34b95f7bcec1` and still at `8b34f363a28c`) caused.

What stands today:

- The guard is Claude Code's profile's alone. `guard.rs` reads a shell line as the commands it runs and finds `git push`, `sluice submit`, `wt submit` and `wt merge` wherever the line runs them. `hook.rs`'s PreToolUse refuses such a line, records `<act>: <line>` in the start's record, and status lists it under the place's `refused_acts` (`an-agent-never-submits-merges-or-pushes-and-flume-refuses-each-try`). The guard acts only in a session whose start names the place's branch, `FLUME_BRANCH`, never in a standing role's (`a-worktree-names-its-one-submitter`). The common profile of the other programs offers no guard (`Guarded::NotOffered`), so Claude Code is the one program that lets flume refuse a command.
- A hook builds the core (`build`) only for what it records or reads, the start's record and the deliver part's take.
- The merge queue seam gives `copies(repository)`, the age of each remote's copy as the merge queue's resident keeps it, with no call to a remote, and `CopiesStatus::of` gives it as status does, with each copy's age at the host's clock. `flume status` prints each copy as `copy of <remote>: fetched <age> ago, at <began>`, `never fetched`, and a refusal that stands (`print.rs`'s `copies_lines`; `a-host-fetches-only-for-an-act-even-under-load`).
- The seam also gives `checks(place)`, one line of text the sluice profile forms as `sluice exec <base>`, asking and running nothing (`an-agent-checks-its-places-changes-with-the-merge-queues-own-command`).
- sluice gives `sluice refresh [<branch>]`: with no branch, sluice host brings each remote's copy of the repository up through the repository's one fetcher, within its floor; it starts sluice host where none answers (`the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch`).
- No prompt or declaration of flume's own kinds names a fetch: a conflict's fix runs `git merge <revision>`, which the host's clone holds since sluice host fetched it for the round. The `setting-up-flume` skill's step 5 and the reference page of `flume status --binding` tell the reader to run `git fetch`. The hooks' tests and the plugin's fixture of a conflict's merge run `git fetch origin && git merge 4f2a9c1`.

The claims this design rests on, beside the three above: `code-outside-a-profile-names-no-tool` and `a-profile-implements-its-seams-interface-and-nothing-of-the-core` (the seam names no tool, and the sluice profile alone names `sluice refresh`), `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed` (the merge queue is the one the place's binding names), `flume-hosts-clone-is-the-hosts-one-clone-of-a-repository` (a place is a worktree of the host's one clone), `a-code-comment-says-its-point-or-names-a-claim`, and `no-task-reads-markdown` (the site's pages have no check). The design departs from no claim.

## Goals / Non-Goals

**Goals:**

- The guard refuses each of the four calls the claim names, wherever a line runs it, in a place whose merge queue keeps the host's copy, with words that say how to refresh the repository and how old the copy is.
- Each refusal is recorded and listed by status, as a push's is.
- The plugin's files and flume's own kinds name no call to a remote, and a test holds each.

**Non-Goals:**

- flume's own fetch at a launch, and the move of a launch's base to sluice host's head ask. The guide `places-and-herdr.mdx`, which describes that fetch, changes with that move.
- Other git commands that reach a remote: `git remote show <remote>`, `git remote prune`, `git remote set-head --auto`, `git submodule update` and `git clone`. The claim names four commands; a new version of it can name more, and the guard's read takes a new subcommand in one line.
- A guard in a program whose profile offers none. The claim binds the guard wherever the agent program lets it.
- The forge's API, which the claim does not bind.

## Decisions

### 1. A place's copy is kept where its merge queue names a refresh

flume reads "a host with sluice" from the place's binding: the place's merge queue names a refresh. The sluice profile always names one, since a repository that binds sluice reaches its remote through sluice host for every act, and sluice host is the host's one fetcher of its clone. A repository whose binding names no merge queue keeps flume's own fetch at a launch, and an agent's fetch there goes.

- Not taken: a key of flume's host configuration that turns sluice on. It would state again what the binding already says, and the two could disagree for one repository.
- Not taken: whether sluice host answers on its socket. sluice host starts on demand, so a host that keeps every copy through it can have none running at the moment of a fetch.
- Not taken: whether sluice's own host settings name the clone root. The core names no tool, and flume reads no other tool's configuration.

### 2. The merge queue seam gives the refresh as text

`MergeQueue::refresh(place) -> Option<String>` gives the one-line command that has the merge queue's resident bring the host's copy up, or none, which is the seam's default, so a profile that names none keeps no copy. It is formed as `checks` is: text, with no ask and nothing run. The sluice profile gives `sluice refresh`, the repository's refresh, which brings each remote's copy up and so covers whatever branch the agent meant to fetch. The fake gives `queue-refresh`, or none once a test sets it to keep no copy.

- Not taken: `sluice refresh <base>`. A fetch can name any branch, and the repository's refresh covers each one; an agent that wants the base's head as its remote holds it runs that ask itself.
- Not taken: the guard naming `sluice refresh` in Claude Code's profile. The command is the merge queue's, and a second merge queue profile would then need the agent profile changed.

### 3. The core answers the hook only when the line calls a remote

The engine gains `refresh(place)`, naming no tool: from the place's held state and its binding, `Kept { command, copies }` where the merge queue names a refresh, with the repository's copies as `CopiesStatus::of` gives them at the host's clock; `NotKept` where the binding names no merge queue or the merge queue names no refresh; `CouldNotRead { reason }` where the place or its binding cannot be read. The hook builds the core and asks it only for a line that calls a remote, so every other line costs no read. The copies are read from the merge queue's resident with no call to a remote; where they cannot be read, `copies` holds why and the refusal still names the refresh.

- Not taken: the refresh in the agent's environment at its start, as `FLUME_BRANCH` is. It changes the agent seam's `command` for every profile, a binding moved during a stage goes unseen, and the copy's age still needs a read at the refusal.

### 4. The guard reads a call to a remote as it reads a push

`guard::remote_call(line)` sits beside `guard::refused(line)` and walks the same commands and words: after `&&`, in a pipeline, a subshell, `$(...)`, `bash -c` and `eval`, behind `git -C` and `git -c`, and behind any command that runs another with its own arguments. It finds `git` with the subcommand `fetch`, `pull` or `ls-remote`, and `git remote` whose own subcommand, past its options such as `-v`, is `update`, and names the act as `git fetch`, `git pull`, `git ls-remote` or `git remote update`. A quoted text is one word, so a mention is never a call. Every `git fetch` is a call, whatever it names: the guard reads words, never a remote's URL. A line that pushes is refused as a push first, so the push's refusal holds wherever the merge queue keeps no copy.

### 5. The guard of a call to a remote acts where the push guard acts

It acts only in a place's own session, whose start names the branch, as the claim has it: "as it refuses a push". A standing role's session is not guarded: its place holds checkouts of several repositories, each with its own binding, and the line does not say which checkout it runs in. Where the core cannot be built or answers `CouldNotRead`, the line goes and nothing is recorded: the claim counts a refusal that does not name how to refresh the repository as a break, and the guard names the refresh only where it read one.

- Not taken: refusing in a standing role's session by each checkout's binding. A line's working folder is not in the hook's input, so the guard would guess the checkout.
- Not taken: refusing where the binding cannot be read, naming why. Such a refusal names no refresh, and on a repository whose merge queue keeps no copy it would refuse a fetch that flume allows.

### 6. The refusal's words and record

The words name the act, say that the place's merge queue alone calls the repository's remote, and only when an act needs it, give each copy as `flume status` prints it, and end with the refresh to run. `print.rs`'s `copies_lines` is shared with the hook, so the refusal and status print a copy alike. The record is the push's: `<act>: <line>` in the start's record, which status lists under `refused_acts`. A refused fetch leaves the stage where it was.

### 7. What tells an agent nothing about fetching

- The `setting-up-flume` skill's step 5 tells the agent to run `sluice refresh` before it reads the binding again, where it ran `git fetch origin`. Step 4 has set sluice up by then.
- The reference page of `flume status --binding` says that it reads `origin` as the host's copy last fetched it and gives that copy's age, and that the merge queue's refresh, `sluice refresh` under sluice, brings it up.
- The Claude Code guide names the guard's refusal of a call to a remote beside the push's, in its table of hooks and in its paragraph on the guard.
- The hooks' test and the plugin's fixture of a conflict's merge run `git merge 4f2a9c1` alone.
- A unit test of Claude Code's profile reads each file the binary writes into the plugin, and a unit test of the weir kinds profile reads each declaration and prompt of every version of flume's own kinds; neither finds `git fetch`, `git pull`, `git ls-remote` or `git remote update`. A plain search of the four is stricter than the guard's read: a mention in prose counts too, and no file of either needs one.

## Risks / Trade-offs

- [A place whose repository binds no merge queue lets an agent fetch on a host where sluice host runs for other repositories] → Such a repository has no fetcher but flume's own fetch at a launch, so its copy is not sluice host's to keep.
- [Reading the copies costs the hook an ask of the merge queue's resident at each refused line] → Only a line that calls a remote reads it, and the read makes no call to a remote.
- [An agent that needs a branch the copy lacks can no longer fetch it] → `sluice refresh` brings each remote's copy up, every branch with it, within sluice host's floor.
- [A conflict's fix that relied on fetching the revision] → The revision the merge queue tested against is in the host's clone, which the place is a worktree of.
