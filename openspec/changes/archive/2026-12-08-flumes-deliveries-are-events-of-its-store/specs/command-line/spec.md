## MODIFIED Requirements

### Requirement: inbox takes a place

`flume inbox` SHALL take a place, named as `flume status` names one,
beside `--recipient`, `--confirm`, `--after <number>` and `--drive
<drive>`, refusing `--after` beside a place or `--confirm`, or with no
`--drive` where the host serves more than one drive. Its help SHALL say
that an inbox naming a place collects its ends alone, that an end stays
owed until confirmed, and that `--after` reads past a reader's position
in a drive's store. `flume launch` SHALL take no `--caller` (7, 43, 61).

#### Scenario: A reader's place collected

- **WHEN** `flume launch --recipient boomdrive --recipient ops` runs over a scratch repository, the place is dropped, `flume inbox <the place> --recipient boomdrive --json` runs, then `flume inbox <the place> --recipient boomdrive --confirm --json`
- **THEN** status gave the recipients `boomdrive` and `ops` before the drop; the first inbox gives the end `over/dropped` among the place's ends, each handed to `boomdrive` by the inbox and owed to it; the second gives them again, `boomdrive`'s position moved to the last one's number; and a third gives nothing (7, 43, 52)

#### Scenario: The helps

- **WHEN** `flume launch --help` and `flume inbox --help` run, and `flume launch` runs with `--caller boomdrive`
- **THEN** the first names no `--caller`, the second names the place it may be given, `--confirm` and `--after`, and the launch is refused naming the argument, nothing made

#### Scenario: A read after a position through the binary

- **WHEN** the managed layer names `runner` a reader with storage of its own, a fix launched with `--recipient runner` over a scratch repository is dropped, and `flume inbox --recipient runner --after 0 --json` runs twice on the host, which serves `local` alone
- **THEN** each answer gives the end `over/dropped` with its number in `local`'s store and the last number read, and exits 0, and status gives no hand-over to `runner`

#### Scenario: --after refused beside a place or --confirm

- **WHEN** `flume inbox <a place> --after 0` runs, and `flume inbox --after 0 --confirm` runs
- **THEN** each is refused naming `--after`, exits non-zero and hands nothing over; and over the fakes, on a host that serves `local` and an attached drive, `flume inbox --recipient runner --after 0` is refused naming `--drive` and each drive
