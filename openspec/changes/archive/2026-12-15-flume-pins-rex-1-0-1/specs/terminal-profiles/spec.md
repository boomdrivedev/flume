## MODIFIED Requirements

### Requirement: The terminal through Rex

The Rex profile SHALL open, send to, read and close agents through Rex,
and keep no watch and settle nothing; every command, field and refusal
it reads SHALL be checked against the pinned Rex, 1.0.1 or later at API
revision 12 (94 to 98, 119, 122, C.5; core.22).

#### Scenario: Seam scenarios against Rex

- **WHEN** the terminal seam's scenarios run against the profile, its servers under a state folder the test makes
- **THEN** each passes: no second agent under a live identity, and no close reported that did not happen (98)

#### Scenario: A quiet block with nothing delivered

- **WHEN** a stage's agent under Rex reports `done` with no deliverable and no stop-short
- **THEN** its state reads waiting, and no settle ends the stage or its agent (39, I1; core.9)

### Requirement: Rex's relay types a character send-key does not type as itself as text, and refuses it led

The Rex profile's relay SHALL type a character the pinned Rex's
`send-key` names none of, the nineteen of design section 4 and every
character outside ASCII, or types as another, each capital, as the text
it is by `send` where it is bare. Where it is led, the relay SHALL
refuse it, named as a key Rex 1.0.1 cannot type, sending nothing for it.
The keys around either SHALL go in, in order (222, C.5's Rex relay row
at blueprints bf9e16f; core.29).

#### Scenario: Keys and characters among keys over a stand-in rex

- **WHEN** the relay types the keys `a`, `!`, `?`, `b`, `ctrl+é` and `enter` over the stand-in `rex`
- **THEN** the stand-in ran, in that order, `send-key -s s1 -b block:b1 a`, `send -s s1 -b block:b1 -- !?`, `send-key -s s1 -b block:b1 b` and `send-key -s s1 -b block:b1 enter`, nothing for `ctrl+é`, and the input is refused naming `ctrl+é` as a key Rex 1.0.1 cannot type (222, C.5)

#### Scenario: Every key name against the pinned Rex

- **WHEN** the relay types alone into a block of the pinned Rex running `cat` in raw mode, its extended input off, each of flume's named keys, `f1` to `f12`, every printable character of ASCII and `é`, each bare and under each of `ctrl+`, `alt+` and `shift+`, their pairs and all three, then the keys `a`, `?` and `b` together, then `a`, `ctrl+?` and `b`, then `A`, `ctrl+shift+a` and `b`
- **THEN** each key the relay hands `send-key` types something, a bare character types itself, `alt+` and a character or `space` types ESC before what the key without `alt+` types, and `shift+` and a small letter types its capital. Each key the relay refuses is named as a key Rex 1.0.1 cannot type and types nothing. The pinned Rex's own `send-key` still refuses each of the nineteen and `é`, still types each capital as its small letter under the same leads, and still types each other key the relay refuses as nothing or as that key with a lead dropped. `cat` reads `a?b` for the first three keys, `ab` for the next, `ctrl+?` refused, named, and `Ab` for the last, `ctrl+shift+a` refused, named (222, C.5; core.29)

### Requirement: Rex's relay refuses a led key the pinned Rex types otherwise than typed

The Rex profile's relay SHALL hand `send-key` only a key the pinned Rex
was read to type as the person typed it. It SHALL refuse each other led
key, named as a key Rex 1.0.1 cannot type, sending nothing and building
no escape sequence for it, and the keys around it SHALL go in, in order
(222, C.5's Rex relay row at blueprints bf9e16f; core.29).

#### Scenario: Capitals and keys Rex types otherwise over a stand-in rex

- **WHEN** the relay types the keys `A`, `b`, `ctrl+shift+a`, `alt+shift+a`, `ctrl+i`, `shift+A` and `enter` over the stand-in `rex`
- **THEN** the stand-in ran, in that order, `send -s s1 -b block:b1 -- A`, `send-key -s s1 -b block:b1 b` and `send-key -s s1 -b block:b1 enter`, nothing for the four led keys, and the input is refused naming each of `ctrl+shift+a`, `alt+shift+a`, `ctrl+i` and `shift+A` as a key Rex 1.0.1 cannot type (222, C.5)
