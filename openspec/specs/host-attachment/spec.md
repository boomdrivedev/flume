# host-attachment Specification

## Purpose
Attaches a host to a cloud by an attach code that the cloud's page
shows: `flume host attach` checks the host, registers its key with the
code, writes `host.toml` and exits, and the host's tools read the
attachment from that one file (a-host-has-no-runner).

## Requirements

### Requirement: host attach takes the cloud's address and a code

`flume host attach --cloud <address> <code>` SHALL attach the host to the
cloud at `<address>` by the attach code `<code>`, and SHALL take
`--new-key` and `--json` as its only options. `flume host` with no
subcommand SHALL run the host's resident as before. A missing address or
code, an option the command does not take, or `--every` given with
`attach`, SHALL be a usage error that exits 2 and sends nothing
(flume-host-attach-takes-json-and-exits-0-1-or-2).

#### Scenario: No code

- **WHEN** `flume host attach --cloud http://127.0.0.1:9` runs with no code
- **THEN** it exits 2 with words on its error stream, and the cloud takes no call

#### Scenario: A watch's bound given to the attach

- **WHEN** `flume host attach --every 5s --cloud http://127.0.0.1:9 <code>` runs
- **THEN** it exits 2, and the cloud takes no call

### Requirement: The host is checked before the code is sent

Before it sends the code, the command SHALL check that the address is a
cloud's origin; that `host.toml` is missing or was written by an attach,
and reads where it is there; that the folder of `host.toml` is there or
is made; that the host has a credential store, and the key kept or made
reads back from it; and that the machine has a name. A failed check
SHALL be refused, naming what failed, and the cloud SHALL take no call
(an-enrollment-checks-the-host-before-it-sends-the-token).

#### Scenario: A host.toml that a person wrote

- **WHEN** `host.toml` holds text that does not begin with the attach's line, and an attach runs
- **THEN** it is refused naming the file, the cloud takes no call, and the file is unchanged

#### Scenario: A host.toml of the attach's that does not read

- **WHEN** `host.toml` begins with the attach's line and names no `host_id`, and an attach runs
- **THEN** it is refused naming the file and `host_id`, and the cloud takes no call

#### Scenario: An address that is no origin

- **WHEN** an attach runs with `--cloud not-an-origin`
- **THEN** it is refused naming the address, the cloud takes no call, and no key is kept

#### Scenario: A credential store that gives back no key

- **WHEN** the host's credential store keeps a key without error and then gives back none, and an attach runs
- **THEN** it is refused naming the store, and the cloud takes no call

#### Scenario: No credential store

- **WHEN** an attach runs on an operating system whose credential store weir keeps no key in
- **THEN** it is refused naming the operating system, and the cloud takes no call

#### Scenario: A machine with no name

- **WHEN** an attach runs where the machine's name is empty
- **THEN** it is refused saying the machine has no name, and the cloud takes no call

### Requirement: host.toml lies in flume's configuration folder

The command SHALL keep the host's attachment at
`$XDG_CONFIG_HOME/flume/host.toml`, or at `$HOME/.config/flume/host.toml`
where `XDG_CONFIG_HOME` names no absolute folder, as flume finds its
configuration file, and SHALL name the host's key by that path.

#### Scenario: The command run as its own process

- **WHEN** the built binary runs `flume host attach --cloud http://127.0.0.1:<port> <code> --json` as a process, with `XDG_CONFIG_HOME` naming a scratch folder whose `flume/host.toml` a person wrote, and a listener held at the port
- **THEN** it prints a `refused` answer naming `<scratch folder>/flume/host.toml`, exits 1, the listener takes no connection, and the file is unchanged

### Requirement: The attach writes host.toml and nothing else

Once the cloud attaches the host, the command SHALL write `host.toml`
whole: the attach's line, the host's id, its account, the cloud's origin
and each drive that the cloud gave. It SHALL keep each top-level key of a
tool's own that the file it replaces held. It SHALL write no other file
and start no process (flume-host-attach-writes-only-host-toml;
a-hosts-attachment-is-host-toml-alone).

#### Scenario: A first attach

- **WHEN** an attach runs on a scratch host with no `host.toml`, and the cloud answers with the host, the account `acct-1` and the drive `atlas`
- **THEN** `host.toml` begins with the attach's line and names the host's id, `acct-1`, the cloud's origin and `atlas`, and it is the one file under the scratch host's folders

#### Scenario: An attach again keeps a tool's key

- **WHEN** `host.toml` was written by an attach and holds a top-level key of a tool's own, and an attach runs again
- **THEN** the new `host.toml` holds that key with its value as written

### Requirement: The attach goes under the words of host calls version 1

The command SHALL call the cloud under the words of host calls version 1,
the statement's first word `boomdrive` and the header's scheme
`BoomdriveHost`, as the cloud's calls name them, and with the machine's
name (weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller).

#### Scenario: The words and the machine

- **WHEN** an attach runs on a machine named `studio`
- **THEN** the cloud is called with the word `boomdrive`, the scheme `BoomdriveHost`, the machine `studio`, the address given and the code given

### Requirement: The host's key is kept, or made new on the ask

The command SHALL attach with the key that the host's credential store
keeps under the name of `host.toml`'s path, and SHALL make and keep one
where none is kept. With `--new-key` it SHALL make and keep a new key in
place of the one kept. The key's private half SHALL leave the store only
to sign (a-hosts-identity-is-a-key-pair-made-on-the-host;
the-hosts-key-is-kept-only-in-the-hosts-credential-store).

#### Scenario: An attach again sends the kept key

- **WHEN** a host attached once attaches again with a new code
- **THEN** the cloud is called with the same key, and the answer names the same host

#### Scenario: A new key on the ask

- **WHEN** a host attached once attaches again with `--new-key`
- **THEN** the cloud is called with another key, and the answer names another host

### Requirement: An attach answers in the one form

Once it attached the host, the command SHALL answer `attached`, naming
the host's id, its account, the cloud's origin, each drive by its id and
its name, and the file written, printed for a person or as its JSON with
`--json`, and SHALL exit 0. No answer and no refusal SHALL hold the code
or a byte of the key's private half
(each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).

#### Scenario: The JSON answer

- **WHEN** an attach of a scratch host answers as JSON
- **THEN** the text is `{"attached":{"host":…,"account":"acct-1","cloud":<the cloud's origin>,"drives":[{"id":…,"name":"atlas"}],"file":…}}`, the exit is 0, and the text holds no part of the code

#### Scenario: The answer for a person

- **WHEN** the same answer is printed for a person
- **THEN** the text names the host's id, the account, the cloud's origin, `atlas` and the file, and holds no part of the code

### Requirement: A refused attach writes nothing and says why

Where the cloud refuses the attach, or the call does not reach it, the
command SHALL answer `refused` with the cloud's words, or with the words
of what failed, exit 1, and write no file. Where the cloud refuses the
key as another account's host's, the words SHALL name `--new-key`. Where
the host is attached and `host.toml` cannot be written, the words SHALL
say that the host is attached to its account and that the file was not
written.

#### Scenario: A lapsed code

- **WHEN** the cloud refuses the attach as `lapsed`
- **THEN** the answer is `refused` with the cloud's words, the exit is 1, and no `host.toml` is written

#### Scenario: Another account's key

- **WHEN** the cloud refuses the attach as `another-account`
- **THEN** the words name `--new-key`, the exit is 1, no `host.toml` is written, and the kept key is unchanged

#### Scenario: No cloud at the address

- **WHEN** the call does not reach the cloud
- **THEN** the answer is `refused` naming the cloud's origin, the exit is 1, and no `host.toml` is written

#### Scenario: Attached, and the file not written

- **WHEN** the cloud attaches the host to `acct-1`, and the folder of `host.toml` takes no file once the checks passed
- **THEN** the answer is `refused`, its words say that the host is attached to `acct-1` and that the file was not written, and the exit is 1

### Requirement: An attach is proven against the cloud's local stage

`flume:cloud` SHALL serve the cloud's Worker in its local stage from a
checkout of the cloud that `FLUME_CLOUD_TREE` names, take a drive and an
attach code as the stage's stand-in member, and attach a scratch host by
them as the command attaches one, its key kept apart from the host's own
keychain. The task SHALL be in no layer, never cached and never run in
CI, and SHALL end the Worker whether its tests pass or fail.

#### Scenario: An attach to the local stage

- **WHEN** `flume:cloud` runs with `FLUME_CLOUD_TREE` naming a checkout of the cloud's main
- **THEN** the attach answers `attached` naming the drive that the member made, the Account that the member reads names the host, and the host's key is given a sync token for the cloud's `test` store of that drive
