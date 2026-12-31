# host-attachment Specification

## Purpose
Attaches a host to an account of a cloud by an attach code that the
cloud's page shows: `flume host attach` checks the host, registers a key
of the host's with the code, writes that account's `host.toml` and
exits. A host is attached to each account it is given a code for, each
through a `host.toml` and a key of its own, and the host's tools read
each attachment from its file (a-host-has-no-runner;
each-account-takes-its-work-from-the-control-plane-it-names).

## Requirements

### Requirement: host attach takes the cloud's address and a code

`flume host attach --cloud <address> <code>` SHALL attach the host to the
account of the attach code `<code>` at the cloud at `<address>`, and
SHALL take `--new-key`, `--name <name>` and `--json` as its only options. `flume host`
with no subcommand SHALL run the host's resident as before. A missing
address or code, an option the command does not take, or `--every` given
with `attach`, SHALL be a usage error that exits 2 and sends nothing
(flume-host-attach-takes-json-and-exits-0-1-or-2).

#### Scenario: No code

- **WHEN** `flume host attach --cloud http://127.0.0.1:9` runs with no code
- **THEN** it exits 2 with words on its error stream, and the cloud takes no call

#### Scenario: A watch's bound given to the attach

- **WHEN** `flume host attach --every 5s --cloud http://127.0.0.1:9 <code>` runs
- **THEN** it exits 2, and the cloud takes no call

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

### Requirement: Each account's host.toml lies in flume's configuration folder

The command SHALL keep the host's attachment to each account at
`$XDG_CONFIG_HOME/flume/accounts/<account>/host.toml`, or under
`$HOME/.config/flume/accounts` where `XDG_CONFIG_HOME` names no absolute
folder, the folder named by the account's id, and SHALL name each
account's key by that file's path
(a-hosts-attachment-lies-in-flumes-configuration-folder;
a-hosts-key-is-kept-under-the-path-of-its-host-toml).

#### Scenario: The command run as its own process

- **WHEN** the built binary runs `flume host attach --cloud http://127.0.0.1:<port> <code> --json` as a process, with `XDG_CONFIG_HOME` naming a scratch folder whose `flume/accounts/acct-1/host.toml` a person wrote, and a listener held at the port
- **THEN** it prints a `refused` answer naming `<scratch folder>/flume/accounts/acct-1/host.toml`, exits 1, the listener takes no connection, and the file is unchanged

### Requirement: An account's id names one folder

An account's id that is one name of letters, digits, `-` and `_` SHALL
name its folder under the accounts' folder. Any other id SHALL name no
folder, and the attach SHALL be refused as a file that was not written.

#### Scenario: An id that names no folder

- **WHEN** the folder of an account is asked for the ids `..`, `a/b`, `a.b` or the empty id
- **THEN** each is refused, and `acct_7-Z` names `accounts/acct_7-Z/host.toml`

### Requirement: The attach writes the account's host.toml and nothing else

Once the cloud attaches the host, the command SHALL write that account's
`host.toml` whole: the attach's line, the host's id, its account, the
cloud's origin and each drive that the cloud gave, with its stores. It
SHALL keep each top-level key of a tool's own that the account's earlier
`host.toml` held, and SHALL copy no key from another account's file. It
SHALL write no other file and start no process
(flume-host-attach-writes-only-host-toml;
a-hosts-attachment-is-host-toml-alone).

#### Scenario: A first attach

- **WHEN** an attach runs on a scratch host with no attachment, and the cloud answers with the host, the account `acct-1` and the drives `atlas` and `bare`
- **THEN** `accounts/acct-1/host.toml` begins with the attach's line and names the host's id, `acct-1`, the cloud's origin and `atlas`, it is the one file under the scratch host's folders, and the key that the cloud took is kept under its path

#### Scenario: Each drive's stores

- **WHEN** the unit test `writes_each_drives_stores` runs an attach whose cloud answers the drive `atlas` with the stores `flume`, `notes` and `timber`, and the drive `bare` with none
- **THEN** the account's `host.toml` gives `atlas` `stores = ["flume", "notes", "timber"]` and `bare` `stores = []`, and weir reads each of those stores as syncing for `atlas` and none for `bare`

#### Scenario: Each drive's stores, through weir's call

- **WHEN** the integration test `an_attach_writes_each_drives_stores_through_weirs_call` runs the attach through weir's own call against a stand-in for the Worker on the loopback, whose answer gives the drive `atlas` the stores `flume`, `notes` and `timber`, and the drive `bare` none
- **THEN** weir posts the attach to `/host/v3/attach`, and the account's `host.toml` gives `atlas` `stores = ["flume", "notes", "timber"]` and `bare` `stores = []`, which weir reads as syncing each of those stores for `atlas` and none for `bare`

#### Scenario: An attach again keeps a tool's key

- **WHEN** an account's `host.toml` was written by an attach and holds a top-level key of a tool's own, and an attach for that account runs again
- **THEN** the new `host.toml` holds that key with its value as written

### Requirement: A host is attached to each account it is given a code for

Where the code's account has no `host.toml`, the command SHALL send a
key made new, and attach the host to the code's account beside each
account that it is attached to. Each other account's `host.toml` and key
SHALL stay as they were (each-account-takes-its-work-from-the-control-plane-it-names).

#### Scenario: A second account

- **WHEN** a host attached to `acct-1`, whose `host.toml` holds a tool's key, attaches with a code of `acct-2`
- **THEN** the cloud is called once, with a key made new and never with `acct-1`'s key, and the answer names `acct-2`, another host and `accounts/acct-2/host.toml`
- **AND** `acct-1`'s `host.toml` and kept key are unchanged, `acct-2`'s key is kept under its own path, and `acct-2`'s `host.toml` holds no key of `acct-1`'s tools

### Requirement: The attach goes under the words of host calls version 1

The command SHALL call the cloud under the words of host calls version 1,
the statement's first word `boomdrive` and the header's scheme
`BoomdriveHost`, as the cloud's calls name them, and with the computer's
name (weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller).

#### Scenario: The words and the machine

- **WHEN** an attach runs on a machine named `studio`
- **THEN** the cloud is called with the word `boomdrive`, the scheme `BoomdriveHost`, the machine `studio`, the address given and the code given

#### Scenario: The system's name

- **WHEN** the operating system's name for the computer is read
- **THEN** it is the name that `hostname` prints, whole

### Requirement: The first attach names the computer, and the computer keeps the name

The command SHALL give the cloud the name of `--name`, else the name that the host's attachments keep, the code's account's before another's, else the operating system's. It SHALL keep the name in the account's `host.toml` as `host_name`, a top-level key of flume's own. A `--name` that is not 1 to 255 characters of one line, with no space at either end, SHALL be refused, and nothing sent (a-host-is-named-once-at-its-first-attach).

#### Scenario: Two users of one computer

- **WHEN** the unit test `named_by_the_name_given_else_the_systems` attaches one host with `--name studio-agents`, another with `--name "Studio deploys"` and a third with none, each on a computer that its system names `studio`
- **THEN** the cloud is called with `studio-agents`, `Studio deploys` and `studio`, and each host's `host.toml` keeps its own

#### Scenario: The name is kept

- **WHEN** a host attached as `studio-agents`, whose system is named `garage` since, attaches again, attaches to a second account and attaches with `--new-key`, with no `--name`
- **THEN** the cloud is called with `studio-agents` each time, and each `host.toml` keeps it

#### Scenario: A name that is none

- **WHEN** an attach runs with `--name` empty, a space, `studio` with a space after it, two lines, or 256 characters
- **THEN** each is refused, and the cloud takes no call

### Requirement: flume names the computer by the name that its attach kept

Wherever flume names the computer, as in status and in its telemetry's `host.name`, it SHALL use the name that the first `host.toml` with one keeps, in the order of the accounts' ids, and the operating system's where none keeps one (a-host-is-named-once-at-its-first-attach).

#### Scenario: The name that flume uses

- **WHEN** the end-to-end test `the_name_that_an_attach_kept_is_the_computers` reads the built binary's status with no `host.toml`, with one that keeps no name, and with one that keeps `studio-agents`
- **THEN** status gives the system's name as not kept, twice, and then `studio-agents` as kept

### Requirement: A computer takes another name only as a new computer

A `--name` other than the code's account's name for the computer SHALL be refused before anything is sent, unless `--new-key` is given or the store keeps no key for the account. One other than another account's name for it SHALL be refused with `--new-key` too. A `host.toml` that keeps no name SHALL count as naming the operating system's. Each refusal SHALL say in one line the account, the name there and what to do.

#### Scenario: Another name for a computer that has one

- **WHEN** a host attached to `acct-1` as `studio` attaches again with `--name studio-deploys`, then with `--name studio`, then with `--name studio-deploys --new-key`, once with its `host.toml` keeping the name and once keeping none
- **THEN** the first is refused naming `acct-1`, `studio`, `--new-key` and the host's id, with no call and the file as it was; the second stays the same host; and the third is a new host named `studio-deploys`

#### Scenario: One name for every account

- **WHEN** a host attached to `acct-1` as `studio` attaches with a code of `acct-2` and `--name studio-agents`, with `--new-key` and without
- **THEN** each is refused naming `acct-1` and `studio`, the cloud takes no call, and `--name studio` is taken

### Requirement: An attach says that the account holds its name already, where flume knows it

Where an attach made the computer a new host of an account whose `host.toml` named an earlier one under the same name, the answer SHALL give the earlier host's id as `same_name`, printed as one line that says to remove that host on the account's page. No store that a host syncs holds another host's name, so any other name held twice is the cloud's to refuse, in its own words.

#### Scenario: The name of the host that this computer was

- **WHEN** a host attached as `studio` attaches again, and then with `--new-key`
- **THEN** the first answer gives no `same_name`, and the second gives the first host's id

#### Scenario: A name that the cloud refuses

- **WHEN** the unit test `named_as_another_computer_the_clouds_words_are_given` has the cloud refuse the attach with its words for a name that another computer holds
- **THEN** the answer is `refused` with those words, and no key and no file is kept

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

### Requirement: A key made new is kept only once the cloud takes it

A key made new SHALL be kept under the name of its account's
`host.toml`, in place of any key kept there, only once the cloud takes
it, so a refused attach leaves every key and `host.toml` as they were.
Where the file cannot then be written, the key that it names SHALL be
put back (the-hosts-key-is-kept-only-in-the-hosts-credential-store).

#### Scenario: A new key refused

- **WHEN** a host attached to `acct-1` attaches with `--new-key` and a code that has lapsed
- **THEN** the answer is `refused`, and the key kept for `acct-1` and its `host.toml` are unchanged

#### Scenario: A new key taken, and the file not written

- **WHEN** a host attached to `acct-1` attaches with `--new-key`, the cloud takes the key, and the account's `host.toml` cannot be replaced
- **THEN** the answer is `refused`, and the key kept for `acct-1` is the one its `host.toml` names

### Requirement: An attach answers in the one form

Once it attached the host, the command SHALL answer `attached`, naming
the host's id, its account, the cloud's origin, each drive by its id and
its name, the file written and the computer's name, printed for a person or as its JSON with
`--json`, and SHALL exit 0. No answer and no refusal SHALL hold the code
or a byte of the key's private half
(each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).

#### Scenario: The JSON answer

- **WHEN** an attach of a scratch host answers as JSON
- **THEN** the text is `{"attached":{"host":…,"account":"acct-1","cloud":<the cloud's origin>,"drives":[{"id":…,"name":"atlas"}],"file":…,"name":"studio"}}`, the exit is 0, and the text holds no part of the code

#### Scenario: The answer for a person

- **WHEN** the same answer is printed for a person
- **THEN** the text names the host's id, the account, the cloud's origin, the computer's name, `atlas` and the file, and holds no part of the code

### Requirement: A refused attach writes nothing and says why

Where the cloud refuses the attach, or the call does not reach it, the
command SHALL answer `refused` with the cloud's words, or with the words
of what failed in flume's own, naming the cloud as the cloud and no part
of how it is served. It SHALL exit 1, write no file and keep no key.

#### Scenario: A lapsed code

- **WHEN** the cloud refuses the attach as `lapsed`
- **THEN** the answer is `refused` with the cloud's words, the exit is 1, no `host.toml` is written, and no key is kept

#### Scenario: No cloud at the address

- **WHEN** the call does not reach the cloud
- **THEN** the answer is `refused` naming the cloud's origin and saying that the call did not reach the cloud, the exit is 1, no `host.toml` is written, and no key is kept

### Requirement: An attach that the host does not keep says so

Where the cloud attached the host and its key is not kept, the words
SHALL say that the host is attached to its account and that its key was
not kept, and no `host.toml` SHALL be written. Where its `host.toml`
cannot be written, the words SHALL say that the host is attached to its
account and that the file was not written.

#### Scenario: Attached, and the key not kept

- **WHEN** the cloud attaches the host to `acct-1`, and the host's credential store keeps the key without error and then gives back none
- **THEN** the answer is `refused`, its words say that the host is attached to `acct-1` and that its key was not kept, the exit is 1, and no `host.toml` is written

#### Scenario: Attached, and the file not written

- **WHEN** the cloud attaches the host to `acct-1`, and the account's folder takes no file once the checks passed
- **THEN** the answer is `refused`, its words say that the host is attached to `acct-1` and that its `host.toml` was not written, and the exit is 1

### Requirement: An attach is proven against a running cloud

`flume:cloud` SHALL take the origin of a running cloud from
`FLUME_CLOUD_ORIGIN`, which the person or the gate that runs it starts;
take a drive and an attach code as the cloud's stand-in member; and
attach a scratch host by them as the command attaches one, its key kept
apart from the host's own keychain. No file of flume's SHALL name how
the cloud is started or served. The task SHALL be in no layer, never
cached and never run in CI.

#### Scenario: An attach to a running cloud

- **WHEN** `flume:cloud` runs with `FLUME_CLOUD_ORIGIN` naming the origin of a running cloud whose stand-in member signs in
- **THEN** the attach answers `attached` naming the drive that the member made, the Account that the member reads names the host, and the host's key is given a sync token for the cloud's `test` store of that drive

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
