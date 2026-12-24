# Spec Delta

## MODIFIED Requirements

### Requirement: A host declares its streams

The host's configuration SHALL declare streams by name, each with its
bound on agents running, the host's bound alone holding it where it
gives none, its priority, a whole number, a stream of higher priority
starting first, zero where it gives none, and its pool. The stream
`default` SHALL always stand, held by the host's bound alone unless a
`[streams.default]` table states its own. The host's bound SHALL cap
every stream's agents together (70, 143, C.7).

#### Scenario: Two streams declared

- **WHEN** the host's configuration gives `[host] max_agents = 8`, `[streams.work]` with `max_agents = 5`, `priority = 10` and `pool = "work"`, and `[streams.personal]` with `max_agents = 3`
- **THEN** the host reads three streams, `work`, `personal` and `default`, `personal` at priority zero and `default` bounded by the host's eight alone (143, C.7)

#### Scenario: No streams

- **WHEN** the host's configuration declares no stream
- **THEN** every place runs in `default`, bounded by `[host] max_agents` alone (70)

### Requirement: The three settings' values

`multiplexer` and `terminal_app` SHALL be names and `title` a text, and
`view` SHALL be `terminal` or `app`, any other value refusing the
configuration; `[host] terminal`, the older name of `[host]
multiplexer`, SHALL refuse the configuration naming `multiplexer`
(186, 190, C.7;
`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`).

#### Scenario: The word written before

- **WHEN** the host's configuration gives `[host] terminal = "herdr"`, and then `[host] terminal = "herdr"` and `multiplexer = "printed"` together
- **THEN** each is refused as `[host] terminal is now multiplexer` (C.7)

#### Scenario: A view no word names

- **WHEN** `[streams.work]` gives `view = "tab"`
- **THEN** the configuration is refused naming `streams.work`'s `view` and its two values (C.7)

#### Scenario: A title that is no text

- **WHEN** `[streams.work]` gives `title = 3`
- **THEN** the configuration is refused naming `streams.work`'s `title` (C.7)

### Requirement: A bound on agents is a whole number from 1

The host's bound and each stream's SHALL each be a whole number of
agents from 1, the host's none where it gives none, and a bound of 0,
the host's or a stream's, SHALL refuse the configuration naming its
key (70, 143, C.7).

#### Scenario: A host's bound of zero

- **WHEN** the managed layer gives `[host] max_agents = 0`
- **THEN** reading the configuration is refused naming `[host] max_agents` and that it is a whole number from 1 (70, C.7)

### Requirement: A drive's stream takes the host's settings unless the host declares it

Where the host's configuration declares a stream of the drive's
stream's name, the drive's stream SHALL be that stream, with its own
settings. Otherwise the drive's stream SHALL have no settings of its
own: the host's bound alone SHALL cap it, its priority SHALL be zero,
its pool, multiplexer, view and terminal app SHALL be the host's, its
title its name, and its agents SHALL open in the session named by
the stream
(`an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place`).

#### Scenario: A drive's stream that the host does not declare

- **WHEN** the engine scenario `a_drives_stream_takes_the_hosts_settings` gives `[host] max_agents = 4` and `pool = "work"`, attaches the host to `drv-a`, named `vpp`, and launches a fix naming `drv-a`
- **THEN** its agent opens in the session `vpp`, from `stream-name`, on an account of `work`, and status gives `vpp` at priority zero with no bound of its own, its multiplexer from `host` and its title `vpp` from `stream-name`

#### Scenario: The host declares the drive's stream

- **WHEN** the engine scenario `a_declared_drives_stream_keeps_its_settings` declares `[streams.vpp]` with `max_agents = 1`, attaches the host to `drv-a`, named `vpp`, and launches two fixes naming `drv-a`
- **THEN** both fixes run in `vpp`, from `drive`, one agent runs, and the other fix waits on the host naming `vpp`'s bound of one
