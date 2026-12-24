# Verify

Verified at `b5adbe7eb` against `bolt/an-ended-work-leaves-no-branch-behind`. The checks pass, and the work meets each requirement of the change's specs.

## The checks

`sluice exec bolt/an-ended-work-leaves-no-branch-behind`, run once, exits 0: 25 tasks passed. sluice replayed all 25 from its cache, as each had already passed on the same inputs. It left out `site:release`, which runs only in forge.

Each test that the tasks name is among those that passed. The site's build found every internal link valid.

## OpenSpec

- `openspec instructions apply --change ended-work-takes-its-branch-with-it --json`: 9 of 9 tasks done.
- `openspec validate ended-work-takes-its-branch-with-it --strict`: valid.

## Requirements

| Spec | Requirement | Scenarios | Result |
|---|---|---|---|
| `tidying` | A branch goes only where remove-branch lets it go | 3 of 3, by the suite's earlier scenarios (`tidying.rs`, `kept_branches.rs`) | met |
| `tidying` | The branch of ended work goes at the commit compared | 3 of 3, `kept_after_the_end` in `nothing_left.rs` | met |
| `settling` | A landing place with no change ends in place of its submission | 7 of 7, "Commits that add up to nothing" now reads the branch removed | met |
| `settling` | A script that merged its base and left no change ends its place | 2 of 2, "Two quick versions of one tool" now reads the branch removed | met |
| `end-delivery` | A place with nothing left to do tells every recipient | 4 of 4, the words with the branch's commit in full | met |
| `seam-contracts` | The type of an end with nothing left to do | 2 of 2, in `round_trip.rs` | met |
| `seam-contracts` | The place seam removes a branch at the commit its work ended at | 1 of 1, over the fake and over the git worktree profile | met |
| `place-profile` | A place is a plain git worktree | 4 of 4, by the suite's earlier tests | met |
| `place-profile` | A branch at the commit its work ended at goes with no judgement | 2 of 2, over real git in `place_git_worktree.rs` | met |

"Met" rests on reading the code and on each scenario's test, which the checks cover. The code follows the design's five decisions, and `a-branch-goes-only-when-its-base-holds-each-change-of-it@2840b3d22f90`, which it builds, is accepted in Boom.

## Limits

- No test asserts that the profile runs no `git cherry` for a branch at the commit given. The code returns before that call.
- No test holds a commit made between the comparison and the write of the end. The code records the head that it compared and never reads it again, and the scenario of a commit made after the end covers the judgement that follows.
- The tools and live layers were not run, as this stage runs only the gate's checks.
- The docs at the head of `crates/flume/src/profiles/place/git_worktree/mod.rs` still say that a branch goes only where `git cherry` names no commit. They leave out the branch at the commit given, which the docs of the seam and the comment in `remove_branch` do state. No task or spec names them, so this holds nothing up.
