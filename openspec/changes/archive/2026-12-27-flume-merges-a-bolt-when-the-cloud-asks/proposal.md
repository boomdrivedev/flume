# Proposal

## Why

A person who approves a plan on a drive's page expects it to be built and merged. The cloud asks for that merge with `v9.MergeRequested` in Flume's store, and Flume passes the event over: a base place is submitted only on `flume retry --submission`, typed on its own host. So the last step of the walk, from an approved plan to its merge, never happens.

## What Changes

- **A request to merge submits its base place.** `v9.MergeRequested` names a launch, a number and the commit that its caller judged. The host that holds the launch's base place submits it as a retry of its submission does, once for each number.
- **Flume's store says what became of the request,** by `v9.MergeStatusChanged`: `queued`, `blocked` with the places that still work, `head-changed`, `rejected`, `merged` or `failed`.
- **The caller can take the request back.** `v9.MergeCancelRequested` names the launch and the number. Flume withdraws the submission, and the store says `canceled`, or `merged` where the landing came first. The same cancel twice is one act, and one for a request that Flume never took says so.
- **The merge queue seam withdraws a submission,** and the sluice profile does it on sluice host's socket.
- **A command asks and takes back** where no cloud writes the store: `flume merge <launch> --number <n> --head <commit>`, and `--cancel` in place of `--head`. It commits the same events, so both ways are one act.
- **`flume store` prints each request** with its newest status.

Flume names a base place throughout, and nothing of the plan that it belongs to (`flume-never-names-a-bolt@a9ad73ec942e`).

## Capabilities

### New Capabilities

- `merge-requests`: a base place's merge asked for and taken back by its launch and a number, and the status that Flume's store gives of each request.

### Modified Capabilities

- `base-places`: a request to merge is a caller's ask beside the retry.
- `seam-contracts`: the merge queue's withdraw, and the drive store's requests to merge.
- `merge-queue-profile`: sluice's withdraw on sluice host's socket.
- `drive-store-profile`: the profile's read, wait, guard and selections of the three events.
- `command-line`: `flume merge`, and the requests in the stores' document.

## Impact

- `crates/flume-events`: the fold and the guard of the three events, in a file that no generator writes.
- `crates/flume-seams`, `crates/flume-fakes`, `crates/flume-conformance`: two operations, their fakes and their scenarios.
- `crates/flume-core`: the act that does the requests.
- `crates/flume`: the drive store's and the sluice profile, `flume host`'s lead, the command and the stores' document.
- `site`: the pages of the commands and of the merge queue.
- The events are those of the pinned schema. No schema changes, and nothing waits on another repository.
- After it stands, Rollway can take an ask back through Flume in place of its own call of `sluice withdraw`.
