# Spec Delta

## ADDED Requirements

### Requirement: merge asks for a base place's merge and takes the ask back

`flume merge <launch> --number <n>` SHALL take exactly one of `--head <commit>` and `--cancel`, and `--drive <drive>` as `flume launches` takes it. It SHALL commit the request or its cancel to that drive's store through flume host, do the store's requests, and answer in the JSON form `merge`: the drive and the request with its statuses. It SHALL exit 0 once the store holds its event, whatever the status, and be refused where the store does not take it.

#### Scenario: A cancel of a request that flume never took

- **WHEN** the end-to-end test `a_merge_is_asked_for_and_taken_back_through_flume_host` runs `flume merge lch-none --number 1 --cancel --json` twice on a scratch host that serves `local` alone
- **THEN** each answer exits 0 and gives the drive `local` and the request 1 of `lch-none`, canceled, with one status, `canceled`, whose reason says that flume took no such request

#### Scenario: A request of a launch that the store does not hold

- **WHEN** the same test runs `flume merge lch-none --number 2 --head <commit> --json` with a full commit id
- **THEN** it exits 0, and the request's one status is `rejected`, its reason naming `lch-none`

#### Scenario: Words that do not parse

- **WHEN** the same test runs `flume merge lch-none --number 3` with neither option, with both, with the number 0, and with a `--head` that is no full commit id
- **THEN** each is refused naming the option, exits non-zero, and `flume store --json` gives no request 3

#### Scenario: The help

- **WHEN** the test `each_commands_help_says_its_words` reads `flume merge --help`
- **THEN** it names `--number`, `--head`, `--cancel` and `--drive`, and says that the same number asked again is the same request

### Requirement: A read gives each store's requests to merge

flume host's answer to a `read` ask SHALL give, for each open store, each request to merge that the store holds with its statuses under `merge_requests`, as the drive store gives them, beside the store's live controls. `flume store` SHALL print them.

#### Scenario: A read with a request

- **WHEN** the unit test `a_read_gives_the_stores_document` asks `read` of flume host's socket, served in the kit over the store of `local` that also holds a request and its status `queued`
- **THEN** the document's store of `local` gives the request under `merge_requests`, with its launch, number, head and that status
