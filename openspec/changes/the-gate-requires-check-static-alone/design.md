# Design

## Context

sluice's moon runner runs the tasks a branch's policy requires, by moon
tag, of the projects a candidate affects, read by `moon query tasks
--affected`, and lands a candidate that affects none with nothing run.
flume's policy requires `#check-fast` of `bolt/*` and `#check-fast` and
`#check-tools` of `main`. Every check is a moon task of its project, one
task per check (`one-task-per-check@1c550fb50c1d`), and `root:layers`
holds each task to exactly one layer tag.

crew, sluice and timber made the same fix on 2026-12-03; flume follows
their shape, so the kits agree on what `check-static` holds.

## Decisions

### 1. `check-static` is the tasks named format, lint and typecheck

The tag goes on each task whose check is a format, a lint or a type
check, and on no other:

| Project | Tasks |
|---|---|
| `root` | `format` (`treefmt --ci`) |
| `events`, `host-socket`, `seams`, `core`, `fakes`, `conformance`, `flume` | `format` (`cargo fmt --check`), `lint` (`cargo clippy`) |
| `nix` | `format` (nixfmt), `lint` (statix, deadnix), `typecheck` (`nix/check.sh typecheck`) |
| `models` | `typecheck` (`allium check`) |
| `plugin-claude` | `format` (treefmt over the plugin), `typecheck` (`tsc`) |
| `plugin-herdr` | `lint` (shellcheck) |

`cargo clippy` lints: it writes metadata and builds no binary, so it is
the crates' lint and no cargo build; crew, sluice and timber tag it so.
`nix:typecheck` evaluates every package and module offline and
read-only against a dummy store, so it is the flake evaluation that
builds nothing, which the ruling keeps.

Not tagged: every `test`, `flume:tools`, `flume:live`, `flume:cloud`,
`conformance:coverage`, `nix:test`, `nix:build`, `site:build`,
`plugin-claude:validate`, `plugin-claude:engine-types`,
`plugin-herdr:manifest`, `plugin-herdr:install`, `root:marketplace`,
`root:specs`, `root:changes`, `root:toolchain` and the root's other
script checks. Each is a test, a build or a check of another kind, and
none is named format, lint or typecheck. sluice and timber leave their
plugins' `validate`, `root:marketplace`, `root:specs` and
`root:changes` out too.

### 2. The layer's tag stays beside `check-static`

Each tagged task keeps `check-fast`, so `moon run ':#check-fast'` still
runs every fast check by hand, and nothing that a person or an agent
runs by a layer changes. `check-static` is no layer: `root:layers`
counts it apart.

### 3. Every branch requires `#check-static` alone

`bolt/*` and `main` each require `["#check-static"]`. Their signer,
trust, parallelism, batching, `flaky`, timeout and remote stay. So a
change to `site/` alone runs `root:format`, the static task whose
inputs hold its files, and no build of the site.

### 4. `root:layers` checks the tags and the policy

The name of a task says its check (`one-task-per-check@1c550fb50c1d`),
so `check-layers.sh` holds the rule by name: a task named `format`,
`lint` or `typecheck` carries `check-static`, no other task does, and a
task that carries it carries a layer tag beside it. It also reads
`.config/sluice.toml`: each `[branches.<name>]` table has one
`required` line, and each is `required = ["#check-static"]`. A list on
more than one line fails it, which keeps the check a line match with
no TOML parser. `/.config/sluice.toml` joins `root:layers`' inputs.
crew, sluice and timber add no such check; flume's specs rule asks a
moon task to prove each scenario, so flume adds it.

## Risks

- A bolt's gate and a landing on main no longer prove flume's
  behaviour, its profiles against the pinned tools nor its
  walkthroughs. The proof is an agent's or a person's run of the
  layers by hand. That is the user's ruling.
- `root:toolchain`, `root:specs` and `root:changes` no longer run in a
  gate, so a host whose tools are not the tree's pins, or a spec or an
  open change that does not validate, is found when a person or an
  agent runs `check-fast`, not at a landing.
