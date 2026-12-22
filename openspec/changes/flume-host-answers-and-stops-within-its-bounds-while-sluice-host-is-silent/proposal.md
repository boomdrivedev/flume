# Proposal

## Why

On 2026-12-21 sluice host stopped answering reads on a client's box, and flume host stopped with it. Each `flume status` was refused at its client's 60 seconds, clients' submits were refused the same way, and at SIGTERM flume host waited for every call in flight until systemd killed it at 90 seconds, before it wrote why it ended. It happened again on deneb on 2026-12-22 (trackers/flume-fixes/rca-a-silent-sluice-host-holds-every-path-of-flume-host.md). Each of those paths waits on sluice host inline, for as long as its client waits or longer.

The person has accepted the rules that this breaks: `no-wait-on-another-tool-holds-a-resident-past-its-bounds` and `a-read-holds-each-change-before-its-ask-and-waits-for-no-pass`.

## What Changes

- **A status answer waits a bounded time for the merge queue.** One status answer gives the merge queue 10 seconds in all, for every repository and every line of its answers. Two reads in a row, the most that one ask waits for, so leave 40 of the client's 60 seconds for the rest of the answer.
- **A status answer gives the merge queue's part as last read, with its age.** Where sluice host does not answer in that time, the submissions and the copies are those flume host last read, and a new field, `last_read`, says when, how old that is and why. Where flume host never read them, status says that they could not be read, as now.
- **flume host sends its client lines while it makes a submitter's act.** While flume host makes a client's claim, submit, take or release, it sends the client a line of where the act stands every ten seconds. The client waits its 60 seconds for each line and never bounds the whole answer. The ask says that its client reads lines, so an older client gets one line, as now.
- **A stop ends each wait on sluice host.** flume host's stop sets one halt, weir-bounded's, that each ask of sluice host's socket reads: a settle's, a status read's, a submit's, a claim's, a fetcher's and the subscription's. The core's call that waited ends there and writes nothing more, so no silent merge queue is ever recorded as a refusal. flume host then writes why it ends, as it does now.
- **A stop waits for no idle client.** A connection that waits for its client's next line ends at the stop.
- **A submit or a take that a stop cut off goes on at the next start.** Today a place whose submit was cut off stays marked `submitting`, and no settle reads it again. flume host's start now marks each one, and the place's next settle takes the entry that the merge queue made of it, or submits again where it made none. A take cut off with no entry made is refused with words, so its caller can ask it again.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `place-status`: status gives the merge queue 10 seconds in all, and gives its part as last read, with its age, where it does not answer.
- `place-submitter`: flume host sends lines while it makes a submitter's act, and its client bounds each line alone.
- `settling`: a stop ends each wait on the merge queue and each idle connection; a submit cut off goes on at the next start.
- `base-places`: a take cut off goes on at the next start, or is refused with words.
- `seam-contracts`: a repository's read and a fetcher's copies take a bound and may answer as last read; a halted call ends its caller's call.
- `seam-fakes`: the fakes script a silent merge queue, a halted call and an entry given back.
- `merge-queue-profile`: each ask of sluice host is bounded from its connect on and ends at the halt; a repository's last whole read is kept.
- `fetcher-profile`: the sluice fetcher's copies answer within the bound, and its asks end at the halt.

## Impact

- `crates/flume-seams`: `merge_queue.rs` (`read_repository`'s bound, `LastRead`), `fetcher.rs` (`read_copies`), `held.rs` (`cut_off` of a submission and of a take), a new `halted.rs`.
- `crates/flume-core`: `status.rs`, `repository.rs`, `answer.rs`, `submit.rs`, `take.rs`, `pending.rs`.
- `crates/flume`: `served.rs`, `resident.rs`, `profiles.rs`, `commands/mod.rs`, `commands/print.rs`, `main.rs`, a new `line.rs`, `profiles/merge_queue/sluice/` and `profiles/fetcher/sluice/`.
- `crates/flume-fakes`, `crates/flume-conformance`: the scripts and the scenarios.
- `site/`: `guides/merge-queue.md`, `reference/commands.md`.
- The JSON of status gains `last_read`, and flume host's socket gains the submitter ask's `lines` and its `waiting` line. Neither removes a field, so the socket's protocol stays at 4.
- No new crate. `nix`, already a dependency of `flume`, gains its `socket` feature.
- The close and the open of a base place's branch still run a sluice process. They stay with the held fix fix--main--flume-host-makes-and-tidies-a-places-branch-by-asking-sluice-host, and until it lands a stop still waits for one that is running.
