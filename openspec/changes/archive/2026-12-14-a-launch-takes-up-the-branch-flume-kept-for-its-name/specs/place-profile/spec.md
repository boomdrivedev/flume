## ADDED Requirements

### Requirement: A kept branch is taken up by a plain git worktree

The place profile SHALL take up a kept branch by `git worktree add
<location> <branch>`, with no `-b` and no hook run, only where the
branch's ref stands at the head it is given, read in flume's own
process. It SHALL never delete or move the branch: a take-up that fails
SHALL remove what it made at the location and prune git's record of it,
the branch left at its head (78, 83;
`one-live-place-for-each-repository-kind-and-name`,
`flumes-reads-start-no-git-process`).

#### Scenario: A branch kept by remove-branch taken up at its head

- **WHEN** the test `a_kept_branch_is_taken_up_at_its_head` makes a place over a scratch repository, commits a file in it, removes the place, has remove-branch keep its branch, and then asks take-up at the branch's head and, at another location, at the head's parent
- **THEN** the first take-up gives a worktree on the branch at its head holding the file, with nothing uncommitted, and the second is refused naming the branch's head, the branch still at that head and nothing at the second location (78, 83)
