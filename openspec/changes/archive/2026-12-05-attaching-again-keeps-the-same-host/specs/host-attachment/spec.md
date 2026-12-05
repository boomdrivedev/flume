## ADDED Requirements

### Requirement: The code names the account the attach is for

The command SHALL read the account's id from the code, of the form
`bda1.<account id>.<code id>.<secret>`, before it sends anything. A code
of any other form SHALL be refused, saying that it is not an attach code
of that form and holding neither the code, its id nor its secret. A code
whose account's id names no folder SHALL be refused, saying so. The
cloud SHALL then take no call, and no key SHALL be kept
(flume-host-attach-makes-a-new-key-only-on-the-persons-ask).

#### Scenario: A code of another form

- **WHEN** an attach runs with the code `ac-7f3a9c41d2e8b605`, with `bda1.acct-1.code-7f3a`, with `bda1.acct-1.code-7f3a.c2VjcmV0.bW9yZQ`, or with `bda1..code-7f3a.c2VjcmV0`
- **THEN** each is refused saying that the code is not an attach code of the form `bda1.<account>.<code>.<secret>`, no refusal holds `7f3a9c41d2e8b605`, `code-7f3a`, `c2VjcmV0` or `bW9yZQ`, the cloud takes no call, and no key is kept

#### Scenario: A code whose account names no folder

- **WHEN** an attach runs with the code `bda1.acct_7~Z.code-7f3a.c2VjcmV0`
- **THEN** it is refused saying that the account's id names no folder, the cloud takes no call, and no key is kept

### Requirement: The key kept for the code's account alone is sent

Where the code's account has a `host.toml` whose host's key the host
keeps, the command SHALL send that key, whatever cloud the file names,
and SHALL call the cloud once. It SHALL send no key kept for another
account. Where the cloud refuses the key, the command SHALL answer
`refused` with the cloud's words and send no other key, so that no
account's key is replaced without `--new-key`.

#### Scenario: The code chooses the key

- **WHEN** a host attached to `acct-1` and to `acct-2` attaches with the code `bda1.acct-2.code-7f3a.c2VjcmV0`
- **THEN** the cloud is called once, with that code whole and the key kept for `acct-2`, and the answer names `acct-2` and the host that `acct-2`'s `host.toml` named

#### Scenario: A key of another account

- **WHEN** a host attached to `acct-9` of another cloud attaches with a code of `acct-1`
- **THEN** the cloud is called once, with a key made new, and never with `acct-9`'s key

#### Scenario: The kept key refused

- **WHEN** a host attached to `acct-1` attaches with a code of `acct-1`, and the cloud refuses its key as `another-account`
- **THEN** the cloud is called once, the answer is `refused` with the cloud's words, and the key kept for `acct-1` and its `host.toml` are unchanged

#### Scenario: A host.toml whose key is not kept

- **WHEN** `acct-1`'s `host.toml` stands and the host's credential store keeps no key for it, and an attach runs with a code of `acct-1`
- **THEN** the cloud is called once, with a key made new, that key is kept under the path of `acct-1`'s `host.toml`, and the file names the host that the cloud gave

### Requirement: The answer's account is the code's

Where the cloud attaches the host to another account than the one the
code names, the command SHALL answer `refused`, its words saying that
the host is attached to that account and that the code named another,
and SHALL keep no key and write no `host.toml`.

#### Scenario: An answer of another account

- **WHEN** an attach runs with a code of `acct-1`, and the cloud's answer names `acct-2`
- **THEN** the answer is `refused`, its words name `acct-2` and `acct-1`, no key is kept, and no `host.toml` is written

## MODIFIED Requirements

### Requirement: The host is checked before the code is sent

Before it sends the code, the command SHALL check, in order, the
address, the code, each account's `host.toml`, the folder of the
accounts, the host's credential store and the machine's name. A failed
check SHALL be refused, naming what failed; the cloud SHALL take no
call, and no key SHALL be kept
(an-enrollment-checks-the-host-before-it-sends-the-token).

#### Scenario: A host.toml that a person wrote

- **WHEN** an account's `host.toml` holds text that does not begin with the attach's line, and an attach runs
- **THEN** it is refused naming the file, the cloud takes no call, and the file is unchanged

#### Scenario: A host.toml of the attach's that does not read

- **WHEN** an account's `host.toml` begins with the attach's line and names no `host_id`, and an attach runs
- **THEN** it is refused naming the file and `host_id`, and the cloud takes no call

#### Scenario: An address that is no origin

- **WHEN** an attach runs with `--cloud not-an-origin`
- **THEN** it is refused naming the address, the cloud takes no call, and no key is kept

#### Scenario: No credential store

- **WHEN** an attach runs on an operating system whose credential store weir keeps no key in
- **THEN** it is refused naming the operating system, and the cloud takes no call

#### Scenario: A machine with no name

- **WHEN** an attach runs where the machine's name is empty
- **THEN** it is refused saying the machine has no name, the cloud takes no call, and no key is kept

#### Scenario: The address before the code

- **WHEN** an attach runs with `--cloud not-an-origin` and a code of another form
- **THEN** it is refused naming the address, and the cloud takes no call

### Requirement: A host is attached to each account it is given a code for

Where the code's account has no `host.toml`, the command SHALL send a
key made new, and attach the host to the code's account beside each
account that it is attached to. Each other account's `host.toml` and key
SHALL stay as they were (each-account-takes-its-work-from-the-control-plane-it-names).

#### Scenario: A second account

- **WHEN** a host attached to `acct-1`, whose `host.toml` holds a tool's key, attaches with a code of `acct-2`
- **THEN** the cloud is called once, with a key made new and never with `acct-1`'s key, and the answer names `acct-2`, another host and `accounts/acct-2/host.toml`
- **AND** `acct-1`'s `host.toml` and kept key are unchanged, `acct-2`'s key is kept under its own path, and `acct-2`'s `host.toml` holds no key of `acct-1`'s tools

### Requirement: An attach again stays the same host

An attach with a code of an account that the host is attached to SHALL
send the key kept for it, wherever that account's `host.toml` names the
cloud, so the host stays the same host, and SHALL write the file with
the cloud's origin given, in place of the one it named. With
`--new-key` the command SHALL send a key made new for the code's
account, and the account SHALL then hold a new host (a-hosts-identity-is-a-key-pair-made-on-the-host;
flume-host-attach-makes-a-new-key-only-on-the-persons-ask).

#### Scenario: An attach again sends the kept key

- **WHEN** a host attached once attaches again with a new code of the same account
- **THEN** the cloud is called once, with the same key, and the answer names the same host

#### Scenario: An attach again at the cloud's new address

- **WHEN** a host attached to `acct-1` at `https://old.example`, whose `host.toml` holds a tool's key, attaches with a code of `acct-1` at `https://cloud.example`
- **THEN** the cloud is called once, with the key kept for `acct-1`, the answer names the same host and `https://cloud.example`, `acct-1`'s `host.toml` names `https://cloud.example` and holds the tool's key, and that key alone is kept for it

#### Scenario: A new key on the ask

- **WHEN** a host attached once attaches again with `--new-key`
- **THEN** the cloud is called once, with another key, the answer names another host, and that key alone is kept

## REMOVED Requirements

### Requirement: The kept keys are sent first

**Reason**: The attach reads the account from the code and sends the key
kept for that account alone ("The key kept for the code's account alone
is sent"), so it no longer tries each account's key of the cloud in
turn, nor skips a key kept for an account of another cloud.

**Migration**: None: an attach with a code of an account that the host
is attached to sends that account's key, and one of another account
sends a key made new, as before.
