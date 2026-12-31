# boom's answers

The answers a stand-in `boom` gives the claims profile in
`claims_boom.rs`, each written from boom's code at the version that its row
names: `v0.38.0`, the oldest boom that the profile names an origin with, or
`v0.51.0`, the boom the tree pins. At `v0.38.0` `boom wait` first reads a person's round
(boom-wait-returns-when-the-persons-round-ends) and `boom sends` first
gives the sends after a reader's position
(boom-sends-gives-the-sends-after-a-readers-position). A field flume does not
read is kept to the shape the code prints; its value is made up.

| file | answers | exit | written from, at `v0.38.0` unless the row names another |
|---|---|---|---|
| `query-acme.json` | `boom --drive <drive> query --json` in a folder whose remote Boom registers as `acme` | 0 | `query` in `crates/boom/src/cli.rs`, its `boom-query/3` object |
| `query-refused.json` | the same in a folder Boom registers no remote of | 2 | the refusal of `query`, printed as `boom-refused/1` |
| `wait-accepted.json` | `boom --drive <drive> wait --origin <origin> --timeout 0s --json`, the round ended `accepted` by ada in entry 12 | 0 | `wait_answer` in `crates/boom/src/cli.rs`, its `boom-wait/1` object |
| `wait-sent-back.json` | the same, ended `sent_back` by ada naming two notes, the second with selected words | 3 | `wait_answer`, each note `note_json` and its `selected` `selected_json` of `crates/judge/src/notes.rs` |
| `wait-withdrawn.json` | the same, ended `dropped` by its author's withdrawal with a reason | 4 | `wait_answer` |
| `wait-waiting.json` | the same, the time ended while `a@1` waits; and `boom --drive <drive> wait --timeout 0s --json -- a@1`, which prints the same object | 5 | `wait_answer`, `Round::Waits` |
| `wait-not-run.json` | the same, where the drive's store holds no event; and `boom sends` too, which prints the same object | 3 | the `boom-not-run/1` object a command that cannot run prints |
| `show-version.json` | `boom --drive <drive> show --json -- a@1`, a version that waits, proposed in entry 3711, some fields left out | 0 | the `boom-show/3` object that boom prints for one version |
| `show-accepted.json`, `show-persons.json` | the same, where ada accepted the version, and where ada proposed it | 0 | the same object, its `status` and its `proposer` |
| `show-noted.json` | the same, a version that waits and that ada wrote a note on | 0 | the same object at `v0.51.0`; flume reads of its `notes` alone whether there is one, so the note's fields are made up |
| `withdrawn.json` | `boom --drive <drive> withdraw --reason=<reason> --provenance=<provenance> --json -- a@1` | 0 | flume reads its exit alone, so its fields are made up |
| `sends-two.json` | `boom --drive <drive> sends --after 3700 --json`, ada's send in entry 3712 of a note on paragraph 2 of `a@1` from the elaboration `elaboration:acme/study--cache`, and a note with selected words on a version of no elaboration, the log's last entry 3720 | 0 | `sends` in `crates/boom/src/cli.rs`, its `boom-sends/1` object, each send `Send::json` and each note `SentNote::json` of `crates/judge/src/sends.rs`, its `elaboration` `elaboration_json` of `crates/judge/src/notes.rs` |
| `sends-none.json` | the same after 3670, the log's last entry | 0 | `sends`, with no send |
| `sends-refused.json` | the same with `--after 9000`, after the log's last entry | 2 | the refusal of `sends`, printed as `boom-refused/1` |
| `intents-two.json` | `boom --drive <drive> intents --json`, `checkout-is-quick` in progress with a version that waits and two claims, and `search-is-quick`, no version of which is accepted | 0 | `intents_list` in `crates/boom/src/cli.rs` at `v0.51.0`, its `boom-intents/1` object, each intent `listed_json` of `crates/judge/src/intent.rs` |
| `intent-shown.json` | `boom --drive <drive> intent show --json -- checkout-is-quick`, its accepted version, the newer one that waits, a claim accepted under it and one proposed | 0 | `intent_show` in `crates/boom/src/cli.rs` at `v0.51.0`, its `boom-intent/1` object, `intent` of `crates/judge/src/intent.rs` |
