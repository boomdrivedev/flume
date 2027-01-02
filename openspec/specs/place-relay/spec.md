# place-relay Specification

## Purpose
How a caller that carries a person's screen and keys relays a place's
live agent's terminal through flume: what the terminal shows goes out
as it changes, the person's input goes in as typed, a person's at the
keyboard and never a caller's send; the relay ends at the caller's
close or once the agent's terminal goes, is refused for a place with no
live agent or a terminal that offers none, and flume writes, settles
and keeps nothing of it (107, 120, 190, 221, 222; boomdrivedev/boomdrive
record 0004).

## Requirements

### Requirement: A relay reaches the place's live agent through the terminal its start recorded

The core SHALL relay the agent of the place's current stage whose start
is live, read once from the place's held state with no lock taken,
through the terminal that start recorded, the host's own for a start
that recorded none, and through no other terminal (107, 190, 221;
core.49).

#### Scenario: The current stage's agent

- **WHEN** a fix place named one has its code agent live under the fake terminal, and the core is asked to relay it with a link that closes at its first tick
- **THEN** the link is given the agent's screen first, and the answer is relayed, naming the place and the agent of code's first start, ended by the caller (221)

#### Scenario: A start recorded in another terminal

- **WHEN** the place's code start recorded the terminal `other`, a fake terminal the resolver carries, while the host's own is another fake terminal
- **THEN** the relay reads and types through `other`, and the host's own terminal is asked no relay (190, 221)

### Requirement: A relay of a place with no live agent, or of a terminal that offers none, is refused

The core SHALL refuse a relay of a place no live start holds an agent
of, naming the place, that it has no live agent and its state in its
line's words, asking no terminal; and SHALL refuse a relay the agent's
terminal refuses, in that terminal's words (4, 221, 222).

#### Scenario: A place waiting for room

- **WHEN** the core is asked to relay a place whose first stage waits for room
- **THEN** it is refused naming the place and that it has no live agent, and no terminal is asked to relay (4, 70, 221)

#### Scenario: A terminal that offers no relay

- **WHEN** the fake terminal is scripted to refuse relay with `no relay here`, and the core is asked to relay the place's live agent
- **THEN** it is refused with `no relay here`, and the link is given no line (4, 222)

### Requirement: A relay gives the screen at once and again only when it changes

The core SHALL give the caller what the terminal shows of the agent at
once, its text and, each only where the terminal gives it, its columns, its
rows and its cursor's column and row, each from 0; then read it again at
each tick of the bound the terminal's relay states and give it only where
any of them differs from the last given; a read
the terminal does not answer SHALL be given once as unread, until a read
answers again, and the agent's state read at once (96, 136, 221, 222).

#### Scenario: A screen given once while it stands

- **WHEN** the fake terminal shows `one` at the first three reads and `two` at the fourth, and the link ticks four times then closes
- **THEN** the link is given the screens `one` and `two`, two lines and no more (221, 222)

#### Scenario: A read the terminal does not answer

- **WHEN** the fake terminal's read is unread with `slow` at the second and third reads and answers `one` at the fourth
- **THEN** the link is given `one`, then `unread` with `slow` once, and no second screen, and the agent's state is read after the second read (96, 98)

### Requirement: The core tells how a place stands for a relay

The core SHALL answer, for a drive and a place's id in flume's store,
writing nothing and asking no terminal, that it holds no such place of that
drive; or the place, and that its agent lives, that its agent sleeps and a
resume brings its session back, also one that sleeps waiting on an answer,
or that it holds no agent any more.

#### Scenario: How a place stands

- **WHEN** the core is asked of a live fix, of the fix's id under another drive, of an id it does not hold, of the fix once dropped, of a talk that hibernates, of a code stage that hibernated waiting on its answer, and of that stage once resumed
- **THEN** it answers live, no place, no place, ended, asleep, asleep, and live, the stage's question still open

### Requirement: A relay types the person's input as typed

The core SHALL type each input the link gives, text or keys, through the
terminal's relay as it comes, with nothing cleared first and no receipt
waited on, never through the terminal's send; an input the terminal
refuses SHALL be given back as untyped, in the terminal's words, and the
relay SHALL go on (95, 107, 221, 222).

#### Scenario: Text onto what was left typed, then enter

- **WHEN** the agent holds `draft` typed, and the link gives the text ` more` and then the key `enter`
- **THEN** the agent took `draft more` as submitted, the terminal's send was asked nothing, and no ctrl+c went before the text (95, 107, 221)

#### Scenario: An input the terminal refuses

- **WHEN** the fake terminal refuses the next input with `no such key`, and the link gives the key `f12` and then the text `yes`
- **THEN** the link is given `untyped` with `no such key`, and `yes` is typed after it (222)

### Requirement: A relay gives what a start was given to a caller that asks

At the link's ask for a start of one of the place's stages, the core SHALL give what `flume prompt --start` gives of that start, its secrets hidden, or why it gives none, naming the stage and the start. It SHALL do so for a start whose agent has ended too, from the place's own files. It SHALL type nothing of the ask, and a caller that asks for none SHALL get no such line.

#### Scenario: Two starts, and one that is not there

- **WHEN** a fix's code is started again, and the link of its relay asks for the starts 1, 2 and 3
- **THEN** it is given the prompt of each of the first two and, for the third, that the stage's last start is 2, and the agent is typed nothing

### Requirement: A place whose agent has ended is relayed for its starts alone

Of a place no agent of which lives or sleeps, the core SHALL give a link that asks for such a relay one unread line with `ended` true, and then what each start that the link asks for was given. It SHALL ask no terminal and wake no agent, SHALL answer an input as not typed, and SHALL end only as its link closes or takes no more. `flume relay` SHALL refuse such a place as before.

#### Scenario: An ended fix

- **WHEN** the agent of a fix's code has ended, and the link asks for its start 1, types `yes` and closes
- **THEN** it is given the line that says so, the start's prompt and why nothing was typed, and no terminal is asked to relay

### Requirement: A relay asks for the newest size and says the size that holds

At each tick the core SHALL ask the terminal for the newest size that the link asked for since the last, and for no earlier one, and SHALL then give a screen whether or not it differs, with the size that holds. A terminal that keeps its size SHALL end no relay and give no other line. A link that asks for none SHALL change no size (`a-page-asks-for-a-terminals-size-and-its-computer-decides`).

#### Scenario: Two asks at once, and one that the computer refuses

- **WHEN** the link of a relay of 80 columns and 24 rows asks for 200 and 50 and then for 120 and 40 before a tick, and later for 60 and 30 while the fake terminal refuses sizes
- **THEN** the terminal is asked for the second and the third, and the screens say 80 and 24, then 120 and 40, then 120 and 40 again

### Requirement: A relay ends at its caller's close or once the agent's terminal goes

The core SHALL end a relay as the caller's when the link closes or
takes no more lines, and as gone when a read answers that the terminal
holds the agent no more, or when the agent's state, read at the first
tick of each second of the host's clock, reads stopped; its answer SHALL
name the place, the agent and which ended it (96, 120, 221).

#### Scenario: The caller closes

- **WHEN** the link closes after one tick
- **THEN** the answer is relayed, ended by the caller (221)

#### Scenario: The agent stops while its screen still reads

- **WHEN** the fake terminal reads the agent stopped once the host's clock moves a second, its screen still answering, and the link ticks, the clock moved, and ticks again
- **THEN** the relay ends gone at that tick, its answer naming the agent (96, 221)

#### Scenario: The agent closed

- **WHEN** the agent is closed while the relay runs
- **THEN** the next read answers gone, and the relay ends gone (221)

### Requirement: A relay writes, settles and keeps nothing

A relay SHALL write no event and no file, record no act, settle nothing and keep nothing it carried but the last screen given, held to compare with; status and the list SHALL name no relay (56, 120, 200, 221; core.16, core.57).

#### Scenario: Nothing written

- **WHEN** a relay types `secret-typed` and is given a screen holding `secret-screen`, then its link closes
- **THEN** the place is at the version it was before, it holds no new act, the place's status answers as it did before the relay, and no event the fake stores hold has `secret-typed` or `secret-screen` (56, 221)

#### Scenario: Through the binary under herdr

- **WHEN** a fix is launched on a host whose terminal is herdr, with the stand-in agent program, `flume relay fix--one` runs once the fix's agent has said it started, the text `relay-marker` is written to its input and then the input is closed
- **THEN** its first line is a screen of the agent's pane, a later line is a screen holding `relay-marker`, its last line is the relayed answer ended by the caller, it exits 0, the place is at the version it was before, and no file under the host's state directory holds `relay-marker` (107, 221, 222, C.5)

### Requirement: A place whose agent runs in Rex is relayed as one under herdr is

The core SHALL relay a place whose current stage's agent runs in Rex
through the Rex profile's relay, the terminal its start recorded, with
the same lines, inputs, ends and nothing kept as under herdr (107, 190,
221, 222, C.5; core.49, core.57).

#### Scenario: Through the binary under Rex

- **WHEN** a fix is launched on a stream whose multiplexer is Rex, with the stand-in agent program echoing what is typed, `flume relay fix--one` runs once the fix's agent has said it started, the text `relay-marker` is written to its input and then the input is closed
- **THEN** its first line is a screen of the agent's block, a later line is a screen holding `relay-marker`, its last line is the relayed answer naming the agent of code's first start, ended by the caller, it exits 0, the place's held state is at the version it was before, and no file under the host's state directory holds `relay-marker` (107, 221, 222, C.5)
