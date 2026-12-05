# Verify: attaching-again-keeps-the-same-host

Verified on `change/attaching-again-keeps-the-same-host` at `3cdb096`,
cut from `bolt/attaching-a-host-again-keeps-one-host`, on 2026-12-05.

## The whole checks

`devenv shell -- sluice exec bolt/attaching-a-host-again-keeps-one-host`
ran the gate's checks, `#check-static`, for the projects that the
branch's changes since `6cf1ed5` affect. Its outcome: **passed: 4
tasks**, exit 0, and sluice recorded the 4 results under their keys for
`3cdb096`.

| task | outcome |
|---|---|
| `flume:format` | passed |
| `flume:lint` | passed (replayed with no result sluice recorded, so run again, and passed) |
| `root:format` | passed: 479 files, 0 changed |
| `nix:typecheck` | passed: every case holds |

## OpenSpec

- `openspec instructions apply --change attaching-again-keeps-the-same-host --json`:
  `state` is `all_done`, the 12 tasks of `tasks.md` each `done: true`.
- `openspec validate attaching-again-keeps-the-same-host --strict`:
  `Change 'attaching-again-keeps-the-same-host' is valid`.

## The specs against the work

The delta `specs/host-attachment/spec.md` was read against
`crates/flume/src/host/attach.rs`, `crates/flume/src/commands/mod.rs`,
`crates/flume/tests/commands.rs` and
`site/src/content/docs/reference/commands.md`. To show each scenario
holds, the module's tests ran beside the whole checks, as the tasks
name them:
`devenv shell -- cargo test -p flume --lib host::attach::tests`, 31
passed, 0 failed; and
`devenv shell -- cargo test -p flume --test commands host_attach`, 1
passed, 0 failed.

### ADDED: The code names the account the attach is for

`account_of_code` reads `bda1.<account>.<code>.<secret>` with the
cloud's shape, and `Attach::run` calls it second, then `account_file`.

| scenario | test | holds |
|---|---|---|
| A code of another form | `checked_a_code_of_another_form`: the four codes refused with the form's words, no part of a code in the JSON or the person's text, no call, no key, no file | yes |
| A code whose account names no folder | `checked_a_code_whose_account_names_no_folder`: refused with `account_file`'s "names no folder", no call, no key, no file | yes |

### ADDED: The key kept for the code's account alone is sent

`kept_key` finds the `host.toml` at the code's account's path among
`held`, whatever origin it names, and gives its key, or none on
`NoneKept` or `AnotherHost`. `run` makes one call. A refusal is
`call_words`, and no second key is sent. `kept_keys`, `not_this_key`
and `NOT_THIS_KEY` are gone.

| scenario | test | holds |
|---|---|---|
| The code chooses the key | `key_chosen_by_the_code`: one call, the code whole and `acct-2`'s kept key, the answer names `acct-2` and its host | yes |
| A key of another account | `sends_no_key_of_another_account`: one call with the code of `acct-1`, never `acct-9`'s key | yes |
| The kept key refused | `key_kept_where_the_cloud_refuses_it`: one call with the kept key, `refused` with the cloud's words, key and file unchanged, one key kept | yes |
| A host.toml whose key is not kept | `key_made_new_where_none_is_kept`: one call, the key made new kept under `acct-1`'s path, the file names the cloud's host | yes |

### ADDED: The answer's account is the code's

`Attach::keep` compares the answer's account with the code's before it
keeps a key or writes a file.

| scenario | test | holds |
|---|---|---|
| An answer of another account | `refused_an_answer_of_another_account`: `refused`, words name `acct-2` and `acct-1` and say no `host.toml` was written, exit 1, no key, no file | yes |

### MODIFIED: The host is checked before the code is sent

`run` checks, in order: the address, the code (its form, then its
account's folder), `held`, the accounts' folder, the store and the
code's account's key, and the machine's name.

| scenario | test | holds |
|---|---|---|
| A host.toml that a person wrote | `checked_a_host_toml_a_person_wrote`; the process test `host_attach_refuses_a_host_toml_a_person_wrote`, its code now `bda1.acct-1.code-7f3a.c2VjcmV0` | yes |
| A host.toml of the attach's that does not read | `checked_a_host_toml_that_does_not_read` | yes |
| An address that is no origin | `checked_an_address_that_is_no_origin` | yes |
| No credential store | `checked_no_credential_store` | yes |
| A machine with no name | `checked_a_machine_with_no_name` | yes |
| The address before the code | `checked_the_address_before_the_code`: `not-an-origin` with `ac-7f3a9c41d2e8b605` is refused naming the address, no call | yes |

### MODIFIED: A host is attached to each account it is given a code for

| scenario | test | holds |
|---|---|---|
| A second account | `writes_a_second_account_beside_the_first`: the second attach is one call with the code of `acct-2` and a key that is not `acct-1`'s; `acct-1`'s file and key unchanged, `acct-2`'s key under its own path, no `mill` in `acct-2`'s file | yes |

### MODIFIED: An attach again stays the same host

`keep` no longer refuses an earlier file at another origin, and writes
the file with the answer's origin and the earlier file's tools' keys.

| scenario | test | holds |
|---|---|---|
| An attach again sends the kept key | `key_kept_for_an_attach_again` | yes |
| An attach again at the cloud's new address | `key_kept_for_an_attach_at_the_clouds_new_address`: the second call carries the first key, the answer names the same host and `https://cloud.example`, the file names it and keeps `[mill]`, one key kept | yes |
| A new key on the ask | `key_made_new_on_the_ask` | yes |

### REMOVED: The kept keys are sent first

Gone from the code: no loop over each account's key, and no pass over a
key that the cloud refuses as `another-account` or `taken`. Its
scenario's case, a key of another cloud, is held by "A key of another
account" above.

### The help and the page

- `flume host attach`'s help (`commands/mod.rs`) says the code names its
  account, the kept key goes wherever the cloud has moved, the file
  takes the address given, another account takes a key of its own, a
  refused key stays kept, and `--new-key` replaces it. It cites
  nothing; `host_help_cites_nothing` holds it, and `flume:lint` passed.
- The site's `flume host attach` section lists the code's form as the
  second of six checks, the key of the code's account whatever address
  its file names, the file written with the address given, a key made
  new only for an account with none kept or with `--new-key`, a refused
  key not replaced, the answer of another account kept nothing of, and
  one try.

### The other callers

No other tracked file passes an attach code that the attach reads:
the usage-error tests in `commands/mod.rs` exit 2, or are refused on
the address, before the code is read, and `crates/flume/tests/cloud.rs`
takes its code from the running cloud, which issues the `bda1` form.

## Outcome

The whole checks pass, OpenSpec reads every task done and the change
valid, and each requirement and scenario of the delta is met by the
work. The change is archived.
