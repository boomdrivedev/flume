## MODIFIED Requirements

### Requirement: inbox takes a place

`flume inbox` SHALL take a place, named as `flume status` names one,
beside `--recipient`, `--confirm` and `--after <number>`, refusing
`--after` beside a place or `--confirm`. Its help SHALL say that an
inbox naming a place collects that place's ends alone, that an end it
gives stays owed until its recipient confirms it or a later delivery,
and that `--after` reads past a reader's own position, recording
nothing. `flume launch` SHALL take no `--caller` (7, 43, 61; core.35).

#### Scenario: A reader's place collected

- **WHEN** `flume launch --recipient boomdrive --recipient ops` runs over a scratch repository, the place is dropped, `flume inbox <the place> --recipient boomdrive --json` runs, then `flume inbox <the place> --recipient boomdrive --confirm --json`
- **THEN** status gave the recipients `boomdrive` and `ops` before the drop; the first inbox gives the end `over/dropped` among the place's ends, each handed to `boomdrive` by the inbox and owed to it; the second gives them again, `boomdrive`'s position moved to the last one's number; and a third gives nothing (7, 43, 52)

#### Scenario: The helps

- **WHEN** `flume launch --help` and `flume inbox --help` run, and `flume launch` runs with `--caller boomdrive`
- **THEN** the first names no `--caller`, the second names the place it may be given, `--confirm` and `--after`, and the launch is refused naming the argument, nothing made

#### Scenario: A read after a position through the binary

- **WHEN** the managed layer names `runner` a reader with storage of its own, a fix launched with `--recipient runner` over a scratch repository is dropped, and `flume inbox --recipient runner --after 0 --json` runs twice
- **THEN** each answer gives the end `over/dropped` with its number and the feed's last number, and exits 0, and status gives no hand-over to `runner`

#### Scenario: --after refused beside a place or --confirm

- **WHEN** `flume inbox <a place> --after 0` runs, and `flume inbox --after 0 --confirm` runs
- **THEN** each is refused naming `--after`, exits non-zero and hands nothing over

### Requirement: confirm, and wait --confirm

`flume confirm <KEY>...` SHALL confirm each delivery key as the
recipient it names by `--recipient`, else as `flume inbox`'s default,
answering in the JSON form each key with whether it moved the
recipient's position, and the position after the call with when it
moved there, and exiting non-zero on a refusal; `flume wait` SHALL take
`--confirm`. Each help SHALL say that a hand-over delivers nothing, and
that a confirm delivers each delivery up to the key's (43, 61; core.35).

#### Scenario: A key confirmed through the binary

- **WHEN** a fix launched with `--recipient boomdrive` over a scratch repository is dropped, `flume inbox <the place> --recipient boomdrive --json` gives its end's delivery key, and `flume confirm <the key> --recipient boomdrive --json` runs twice
- **THEN** the first answer gives the key moving `boomdrive`'s position to its number, with when, and exits 0; the second gives the key at the position, writing nothing, with the position and when it moved there; and the next `flume inbox` gives nothing

#### Scenario: A key refused through the binary

- **WHEN** `flume confirm no/such/key --recipient boomdrive --json` runs
- **THEN** it is refused naming the key, in the JSON form, and exits non-zero

#### Scenario: The helps of confirm and wait

- **WHEN** `flume confirm --help` and `flume wait --help` run
- **THEN** the first names the keys and `--recipient`, the second names `--confirm`, and each says a hand-over delivers nothing and a confirm delivers each delivery up to the key's
