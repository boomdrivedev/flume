# boom's answers at 0.38.0

The answers a stand-in `boom` gives the claims profile in
`claims_boom.rs`, each written from boom's code at `v0.38.0`, the boom the
tree pins, where `boom wait` first reads a person's round
(boom-wait-returns-when-the-persons-round-ends). A field flume does not
read is kept to the shape the code prints; its value is made up.

| file | answers | exit | written from, at `v0.38.0` |
|---|---|---|---|
| `query-acme.json` | `boom --drive <drive> query --json` in a folder whose remote Boom registers as `acme` | 0 | `query` in `crates/boom/src/cli.rs`, its `boom-query/3` object |
| `query-refused.json` | the same in a folder Boom registers no remote of | 2 | the refusal of `query`, printed as `boom-refused/1` |
| `wait-accepted.json` | `boom --drive <drive> wait --origin <origin> --timeout 0s --json`, the round ended `accepted` by ada in entry 12 | 0 | `wait_answer` in `crates/boom/src/cli.rs`, its `boom-wait/1` object |
| `wait-sent-back.json` | the same, ended `sent_back` by ada naming two notes, the second with selected words | 3 | `wait_answer`, each note `note_json` and its `selected` `selected_json` of `crates/judge/src/notes.rs` |
| `wait-withdrawn.json` | the same, ended `dropped` by its author's withdrawal with a reason | 4 | `wait_answer` |
| `wait-waiting.json` | the same, the time ended while `a@1` waits | 5 | `wait_answer`, `Round::Waits` |
| `wait-not-run.json` | the same, where the drive's store holds no event | 3 | the `boom-not-run/1` object a command that cannot run prints |
