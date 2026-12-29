# drive-repositories Specification

## Purpose
The repositories of each drive that the computer has: those that a client of flume host, the runner, gives it by the ask on flume host's socket, how flume host keeps them across a restart, those that it finds itself where no client gave any, and what it sends each attached drive of them on the cloud's socket, when it connects and when they change.

## Requirements

### Requirement: The repositories ask gives each drive's repositories whole

After the hello, a client MAY ask `{"ask":"repositories","drives":{<drive id>:[<owner>/<name>, ...]}}`. `flume host` SHALL take the ask's repositories of each drive, each once, in place of every drive's that an ask gave before, a drive the ask leaves out then having none, and SHALL answer `{"taken":true}` and close the connection (`a-connected-host-registers-the-repositories-its-configuration-gives-each-drive`).

#### Scenario: An ask taken

- **WHEN** a client says its hello and asks `{"ask":"repositories","drives":{"drv-a":["boomdrivedev/flume","boomdrivedev/boom","boomdrivedev/flume"]}}`
- **THEN** flume host answers its version, protocol and pid, then `{"taken":true}`, closes the connection, and holds `drv-a` with `boomdrivedev/boom` and `boomdrivedev/flume`

#### Scenario: A later ask in place of the earlier

- **WHEN** an ask gives `drv-a` and `drv-b` repositories, and a later ask gives `drv-b` alone
- **THEN** flume host holds `drv-b` with the later ask's repositories, and no repositories for `drv-a`

### Requirement: A repositories ask that does not read is refused whole

A repositories ask whose drive id is empty or longer than 128 characters, which names a repository that is not `<owner>/<name>` as version 2's `Repositories` reads it, or which gives one drive more than 512 repositories, SHALL be answered with one `error` line naming each drive and repository that does not read. `flume host` SHALL then keep the repositories it held before the ask.

#### Scenario: A name that does not read

- **WHEN** flume host holds `drv-a` with `boomdrivedev/flume`, and a client asks repositories giving `drv-a` `flume` and `boomdrivedev/boom`
- **THEN** the answer is one `error` line naming `drv-a` and `flume`, the connection closes, and flume host holds `drv-a` with `boomdrivedev/flume` alone

#### Scenario: An empty drive and too many names

- **WHEN** a client asks repositories giving the drive `""` one repository, and another asks giving `drv-a` 513 repositories
- **THEN** each is answered with one `error` line naming what does not read, and flume host holds what it held before

### Requirement: Each connection sends the repositories of each drive of its host.toml

Once a connection read a `v2.Drives` and kept its drives, `flume host` SHALL send, under an id each of its own, one `v2.Repositories` for each drive that the account's `host.toml` names, in the file's order: the repositories held for it, sorted, or none. Where no ask ever gave repositories, it SHALL send those that it finds, and nothing for a drive whose repositories it does not know.

#### Scenario: Two drives, one given

- **WHEN** repositories were given for `drv-a` alone, and a stand-in cloud whose account's `host.toml` names `drv-a` and `drv-b` takes the socket and sends `v2.Drives` naming both
- **THEN** after `v1.Capacity` the stand-in reads `v2.Repositories` giving `drv-a` its repositories, then `v2.Repositories` giving `drv-b` none, each under an id of its own

#### Scenario: A name given twice goes once

- **WHEN** an ask gives `drv-a` `boomdrivedev/flume` twice, and a stand-in cloud whose account's `host.toml` names `drv-a` takes the socket and sends `v2.Drives` naming it
- **THEN** the stand-in reads `v2.Repositories` giving `drv-a` `boomdrivedev/flume` once

#### Scenario: No repositories ever given

- **WHEN** no ask gave repositories, the store of the host holds none and the host's configuration names no root of clones, and the stand-in sends `v2.Drives`
- **THEN** the stand-in reads `v1.Capacity` and no `v2.Repositories`

### Requirement: A computer with no runner tells the repositories it has

While no ask ever gave repositories, `flume host` SHALL find, for each drive that a `host.toml` names, those of its `registered_repositories` whose clone stands under `[host] clones`, and SHALL send them as it sends those of an ask, each by the name that the file gives and with no path of the computer. It SHALL read them at its start, at each write of a `host.toml` that it makes, and once a minute. The first ask that a client gives SHALL stand in place of all that was found.

#### Scenario: A computer with no runner

- **WHEN** no ask gave repositories, the account's `host.toml` gives `drv-a` `example/atlas` and `example/tools`, the root of clones holds a clone of `example/atlas` alone, and the stand-in sends `v2.Drives` naming `drv-a`
- **THEN** the stand-in reads one `v2.Repositories` giving `drv-a` `example/atlas`

#### Scenario: A registered repository with no clone

- **WHEN** no ask gave repositories, and the file gives `drv-b` `example/tools`, of which the root of clones holds no clone
- **THEN** flume host finds `drv-b` with no repository

#### Scenario: A repository registered while the socket is open

- **WHEN** no ask gave repositories, the root of clones holds a clone of `example/atlas`, and the socket reads `v3.DriveRepositories` naming `drv-a` with `example/atlas`
- **THEN** the stand-in reads `v2.Repositories` giving `drv-a` `example/atlas`

### Requirement: A drive whose repositories are not known is told nothing

While no ask ever gave repositories, `flume host` SHALL send no `v2.Repositories` for a drive with no key in `registered_repositories`, nor for any drive where no root of clones is named or its folder is not there. For the drives of a `host.toml` that does not read, it SHALL say so in one line and send none.

#### Scenario: A drive whose repositories the cloud has not sent

- **WHEN** no ask gave repositories, and the file names `drv-c` and gives it no key in `registered_repositories`
- **THEN** no `v2.Repositories` names `drv-c`

### Requirement: An unchanged list is written once

On a connection opened again, `flume host` SHALL send a drive's repositories under the id they were last sent with where they did not change, so that the cloud, which applies an id once, writes them once, and under a new id where they did.

#### Scenario: A connection opened again

- **WHEN** the socket sent `drv-a`'s repositories, the cloud ends the connection, and the socket opens again and reads `v2.Drives` with the repositories unchanged
- **THEN** the stand-in reads `v2.Repositories` giving `drv-a` the same repositories under the same id

### Requirement: The repositories go again at each change

While a connection is open, when an ask changes the repositories held or a `v2.Drives` or a `v8.Drives` makes the account's `host.toml` name another drive, `flume host` SHALL send, under a new id each, one `v2.Repositories` for each drive of the file whose repositories differ from those last sent for it on that connection, and none for a drive whose repositories are alike.

#### Scenario: A repository added

- **WHEN** the socket sent `drv-a`'s repositories, and an ask gives `drv-a` one more
- **THEN** the stand-in reads one more `v2.Repositories`, giving `drv-a` all its repositories, and none for another drive

#### Scenario: A drive made on the page

- **WHEN** repositories were given for `drv-b`, which the account's `host.toml` does not name, and the stand-in then sends `v2.Drives` naming `drv-a` and `drv-b`
- **THEN** the stand-in reads one `v2.Repositories` giving `drv-b` its repositories, and none for `drv-a`, whose were sent before

#### Scenario: A drive made on the page, with its stores

- **WHEN** repositories were given for `drv-b`, which the account's `host.toml` does not name, and the stand-in then sends `v2.Drives` and `v8.Drives`, each naming `drv-a` and `drv-b`
- **THEN** the stand-in reads one `v2.Repositories` giving `drv-b` its repositories, and none for `drv-a`, whose were sent before

#### Scenario: A drive the client no longer gives

- **WHEN** the socket sent `drv-a`'s repositories, and an ask gives other drives and not `drv-a`
- **THEN** the stand-in reads one `v2.Repositories` giving `drv-a` none

### Requirement: A drive's repositories go only to an account whose host.toml names it

`flume host` SHALL send a drive's repositories only on the socket of an account whose `host.toml` names the drive, and SHALL send none for a drive that no `host.toml` names (`a-connected-host-registers-the-repositories-its-configuration-gives-each-drive`).

#### Scenario: Two accounts and a drive no file names

- **WHEN** `acct-1`'s `host.toml` names `drv-a`, `acct-2`'s names `drv-b`, an ask gives `drv-a`, `drv-b` and `drv-c` repositories, and each account's stand-in sends `v2.Drives` naming its own drive
- **THEN** `acct-1`'s stand-in reads `v2.Repositories` for `drv-a` alone, `acct-2`'s for `drv-b` alone, and no frame names `drv-c`

### Requirement: The repositories given stand in the store of the host

`flume host` SHALL commit the repositories it is given as `RepositoriesChanged` of the store of the host, only where an ask changes them, and SHALL hold after a start what those events give. A store that cannot be read or written SHALL leave the ask refused, saying why (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: A restart

- **WHEN** a client asks repositories giving `drv-a` `boomdrivedev/flume`, flume host stops and starts again, and the cloud of the account whose `host.toml` names `drv-a` takes its socket and sends `v2.Drives` naming `drv-a`
- **THEN** the stand-in reads `v2.Repositories` giving `drv-a` `boomdrivedev/flume`

#### Scenario: The same ask again

- **WHEN** a client asks the same repositories twice
- **THEN** the store of the host holds one `RepositoriesChanged` of them, and no socket sends a frame at the second
