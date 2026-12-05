# Design

## Context

See proposal.md, Why, for the incident.

`attach::attach` (`crates/flume/src/host/attach.rs`) is flume's one
caller of the cloud, through the trait `Cloud`, and the attachment
crate `weir-attach` keeps the file's form and the host's key. Today
`Attach::run` checks the address, every account's `host.toml`
(`held`), the accounts' folder, the credential store and the machine's
name. It then sends the code with `kept_keys`, the key of each account
whose file names the cloud's origin given, in turn, passing over a key
the cloud refuses as `another-account` or `taken` (`NOT_THIS_KEY`), and
last with a key made new. `Attach::keep` refuses to write a file that
holds the same account at another origin, after the cloud has taken the
key, so the code is spent.

The code is the cloud's: `bda1.<account id>.<code id>.<secret>`, the
form that the cloud's `attach-codes` spec makes and that its
`page-socket` reads with one shape,
`^bda1\.[^.\s]+\.[^.\s]+\.[A-Za-z0-9_-]+$`, to find the code's id.
`weir-attach` reads no part of the code: it checks only that the code
can be sent as a header, and signs its digest.

The claims this design rests on, of those that
`boom query --path flume:crates/flume/src/host/attach.rs` gives, and the
same for `crates/flume/src/commands/mod.rs`,
`crates/flume/tests/commands.rs` and
`site/src/content/docs/reference/commands.md`:

- `flume-host-attach-makes-a-new-key-only-on-the-persons-ask`: the
  decision this change builds, whole: the account read from the code,
  its key sent wherever its file names the cloud, a key made new only
  with `--new-key` or where the account has no file, kept only once the
  cloud takes it, and a code of another form refused before anything is
  sent.
- `a-hosts-attachment-lies-in-flumes-configuration-folder`: the code's
  account names its folder, and so its file and its key's name.
- `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`:
  the answer keeps its form; the new refusals are `refused` with words.
- `flumes-pages-and-help-speak-to-any-hosts-operator`: the help and the
  page say what the attach does, citing nothing.
- `logic-is-tested-as-units-and-few-tests-run-the-binary`: each
  scenario is a unit test of `attach.rs` over its fake cloud and
  in-memory store; the one process test keeps its case.
- `no-credential-in-the-repository`: the tests' codes are of the
  code's form and hold no secret the cloud issued.
- `every-act-of-flume-is-safe-to-repeat`: an attach again with a new
  code leaves the host one host, its file and key as before but for
  the origin given.

The sources of the decision bind the same behavior from the whole
system and weir: `an-enrollment-checks-the-host-before-it-sends-the-token`,
`a-hosts-key-is-kept-under-the-path-of-its-host-toml`,
`a-hosts-identity-is-a-key-pair-made-on-the-host` and
`each-account-takes-its-work-from-the-control-plane-it-names`. The design
keeps each.

The change reaches no seam and no profile: the cloud is no seam, and
the attach reaches it through `Cloud` alone, as before.

## Goals / Non-Goals

**Goals:**

- One call to the cloud for each attach, with one key: the code's
  account's kept key, or a key made new.
- The code's form read before anything is sent, so a code that is not
  an attach code spends nothing and keeps nothing.
- The account's `host.toml` written with the origin given, so the host
  follows its cloud to a new address.

**Non-Goals:**

- The check of every account's `host.toml` stays as it is: a file a
  person wrote, or one that does not read, still refuses an attach for
  any account.
- No change to `weir-attach`, its key store, its file's form or its
  call.
- No change to the answer's form or to the exit codes.

## Decisions

### flume reads the code with the cloud's shape

A new function in `attach.rs` reads the code's account: four parts
split at `.`, the first `bda1`, the account and the code's id each
non-empty with no whitespace, the secret non-empty of letters, digits,
`-` and `_`, as the cloud's `page-socket` shape reads it. The account's
id must then name a folder (`account_file`), so a code the cloud could
issue for an id that names no folder is refused before the call too.
The refusal says the code is not an attach code of the form
`bda1.<account>.<code>.<secret>`, and holds neither the code, its id
nor its secret. A code whose account names no folder is refused with
`account_file`'s words, which name the account's id and no other part.

The check runs second, after the address and before the files. The
address is checked first, as today, so a refusal of both names the
address.

Alternative: put the reading in `weir-attach`, beside the call that
sends the code. Not taken: the decision binds flume, flume is
`weir-attach`'s one caller of the attach, and `weir-attach` at its
pinned revision reads no part of the code. A second Rust reader would
move it there.

### One key, chosen by the code's account

`Attach::run` takes the account from the code and finds that account's
file among `held` by its path, `account_file(accounts, account)`. With
`--new-key`, or where no file of that account is held, the key is made
new. Otherwise `key_of` gives the key kept for the file: a key gives
the one call; `NoneKept` or `AnotherHost` gives a key made new, as
today a file whose key is not kept has none to try; any other error
refuses before the call. The cloud's origin that the file names is not
compared: `kept_keys`, the loop over the kept keys, `not_this_key` and
`NOT_THIS_KEY` go.

Where the cloud refuses the one key, the refusal is `refused` with the
cloud's words (`call_words`), whatever its check, `another-account` and
`taken` among them. No second key is sent, since a key made new in its
place would replace the account's key without `--new-key`.

Alternative: on `another-account`, fall back to a key made new. Not
taken: it is the path that made a new host at each attach after the
cloud moved, and the decision keeps the account's key unless the person
asks.

### The file takes the origin given

`Attach::keep` drops its refusal of an earlier file at another origin.
The file is written whole, as today, with the attachment that the cloud
gave, whose origin is that of the address given, and with the tools'
own keys of the earlier file. The key was the earlier file's key, so
the key kept under the file's path stays as it was.

### The answer's account must be the code's

`Attach::keep` refuses an attachment whose account is not the code's,
before it keeps a key or writes a file. Its words are those of an
unkept attach: the host is attached to the answer's account, the code
named another, and nothing was kept or written. Without it, a key kept
for one account could be kept under another account's file, against
`a-hosts-key-is-kept-under-the-path-of-its-host-toml`. The cloud binds
the code to its account, so this guards a cloud that answers wrongly,
and costs one comparison.

Alternative: write the answer's account's file, as today. Not taken:
the key sent was chosen by the code's account, so the file of another
account would name a key chosen for the wrong account.

### The tests take the code's form

The unit tests' `CODE`, `ac-7f3a9c41d2e8b605`, becomes
`bda1.acct-1.code-7f3a.c2VjcmV0`, a code of the form for `acct-1`, and the fake's `Told::Attach(account)` keeps the
account it answers, so a test of a second account passes a code of
`acct-2`. `Host::attach_as` takes the code. The process test
`host_attach_refuses_a_host_toml_a_person_wrote` passes a code of
`acct-1`, so it is refused for the file, as its scenario says, and not
for the code.

## Risks / Trade-offs

- [The cloud issues a code of a new form, with a new prefix] → flume
  refuses it before anything is sent, saying it is not an attach code;
  a new flume reads the new form. The decision accepts this.
- [Two clouds hold the same account's id] → an attach with a code of
  the other cloud sends the key kept for the first, and the file then
  names the other cloud. The decision accepts this: an account's id
  names one account.
- [The cloud refuses the kept key as `another-account`, as where a
  member removed the host] → the attach answers `refused` with the
  cloud's words, and the person attaches again with `--new-key`.
- [A person-written file of another account still refuses the attach]
  → kept as it is, a Non-Goal; the refusal names the file.

## Migration Plan

None: the files and keys keep their form, and the first attach after
the build sends the kept key of the code's account.
