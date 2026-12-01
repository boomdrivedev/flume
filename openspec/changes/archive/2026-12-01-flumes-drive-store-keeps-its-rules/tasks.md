# Tasks

## 1. A place's id

- [x] 1.1 Give each held-state document on the host that names no trace its trace once, by a command that is not committed. Check: no document under `$XDG_STATE_HOME/flume/places/` has a `state.trace` of null.
- [x] 1.2 Name a place in the store by its trace alone: `store_id` gives none for a document with no trace, and status gives no `store_id` for it. Remove the digest, its unit test and its conformance scenario. Check: `sluice exec main -- moon run core:test conformance:test`.

## 2. The store's commits

- [x] 2.1 Move the schema check into flume-events, and call it from the fake drive store and the LiveStore profile before a commit. Add the drive store scenario of an event that its schema refuses. Check: `sluice exec main -- moon run events:test fakes:test`, and the profile's tests in `flume:test`.
- [x] 2.2 Let `keep_drive` go on past a refused place and answer each refusal, and let flume host say each on a line of its own. Add the scenario of a refused place before a good place. Check: `sluice exec main -- moon run conformance:test flume:test`.

## 3. The profile on the resident's edge

- [x] 3.1 Start the profile's task on flume host's tracker with a child token, and give flume host its store through `profiles::drive_store`. Wait on LiveStore's sync states, take the lock with `File::try_lock`, and make the client id with `getrandom`. Check: `sluice exec main -- moon run flume:test`.
- [x] 3.2 Run the profile's tests on a paused runtime of one thread, and remove `rt-multi-thread` from the dev features. Check: `sluice exec main -- moon run flume:test`.

## 4. Words

- [x] 4.1 Cite flume's own claims in the comments and the specs, word the site and `flume store`'s help in flume's own terms, and name the claim in place of each numbered reference that the store's change wrote, or drop the number where a requirement has no room for the claim's name. Check: `sluice exec main -- moon run root:specs site:build`.
