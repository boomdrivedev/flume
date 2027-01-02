# flume

flume runs: a fix and a change are carried from their launch to their
landing through sluice, and their place tidied, by the walkthroughs its
checks run. The design is in
[boomdrivedev/blueprints](https://github.com/boomdrivedev/blueprints).

flume carries one piece of work into one worktree and follows it until
it lands. A launch names a repository, a kind, a brief, a name and a
base, the branch the work is cut from and lands on. flume makes the
place, a worktree on a branch of its own, and runs the kind's stages
there, each with a fresh agent. Once the work lands or is dropped, flume
tidies the place.

<p align="center"><img src="docs/diagrams/flume.svg" alt="Five launches, each naming its kind, its points and its stream, wait for room in one host's streams: work, priority 10, under its bounds on agents and points in flight, and personal, priority 0, under its pace of 8 points a day, each on a pool of accounts. Each launch with room starts in a place of its own, its stages lit in turn with a fresh agent each; its last delivery submits it, sluice lands it on main and flume tidies the place." width="900"></p>

- **The site:** https://flume.boomdrive.dev
- **The design book:** https://boomdrivedev.github.io/blueprints/flume/
- **The statement**, flume's invariants as numbered clauses, is
  `design/flume/requirements.md` in boomdrivedev/blueprints.
- **The Claude Code plugin:** `/plugin marketplace add boomdrivedev/flume#v<version>`,
  at the tag of the flume you run, then `/plugin install flume@flume`.

`14d68be96` is v0.66.3 with the landings #328, #362 and #363.

## What it does

- **One launch, one place.** `flume launch` makes a worktree of the
  repository, `<kind>--<name>`, on the branch `<prefix>/<name>` cut
  from the base, under flume's data directory, inside no working tree
  of the repository, whether it is a clone or a bare repository beside
  its worktrees. The prefix is the kind's,
  `fix/`, `chore/` or `change/` for flume's own. The merge queue's
  policy says what a worktree needs to be ready.
- **A kind is a list of stages.** A fix is code, then a submission to
  sluice. A change is construct, which writes the OpenSpec change, then
  code, which ticks its tasks, then verify, which archives it, and a
  submission. A repository or a launch may declare kinds of its own.
- **A fresh agent for each stage.** Each stage starts a new agent in a
  herdr pane, or as a command flume prints. flume sends the stage's
  prompt only once the agent's own hook says it started, and sends it
  again when no hook says it was received.
- **A stage ends on its deliverable:** commits, the change written, its
  tasks ticked, the change archived or a report, made since the stage
  started.
  Once it exists and the agent is quiet, the next stage starts. An agent
  that stops short says what it needs, and the place waits for a retry
  or a drop. A quiet pane ends nothing.
- **One queue for the host.** Every launch on a host joins one queue.
  A place's first stage starts only while the host, its stream and an
  account of the stream's pool have room. Waiting places start by their
  stream's priority, then their own, and flume refuses no launch for
  want of room. A place's points, and a stream's bound on points in flight and its
  pace, are decided and wait on their build.
- **Tidied once it is done.** When the work lands or is dropped, flume
  removes the place. It removes only places it made, and keeps a branch
  that holds commits its base lacks. The branch of a place that ended
  with nothing left to do goes too, unless something was committed to it
  since.
- **Its state, live.** `flume status --json` gives each place's kind,
  its stage, its agent's state, whether the deliverable exists, and its
  submission, with a change's tasks ticked.
- **A place's line.** Each place has one line: its name, its kind, its
  stage with how many times it started, a change's tasks ticked and its
  state, as in `change--parser · change@2 · code 1/2 · run 1 · tasks 0/3 · working`.
  `flume status --line` prints it, and every agent flume starts under
  Claude Code shows it under its prompt.

An instruction with characters beyond ASCII reaches the agent whole
only when the pane's shell has a UTF-8 locale, `LANG` set to one, for
instance `en_US.UTF-8`.

In a watermill the flume is the channel that carries water from the
pond to the wheel, a measured flow to where it does work. flume carries
one piece of work to one worktree, where an agent does it; sluice gates
what lands.

## Under herdr

flume's herdr plugin shows the places in herdr, and keeps no process
and runs no settle. Each agent's sidebar entry gets the short form of
its place's line, such as `code 1/2 · run 1 · tasks 2/5 · working`, and
each workspace's row a count of its places, clues flume shows at the
settles that change them. A popup lists every place in flight by its
line, read from `flume status` when it opens and after each key that
acts, with keys that open, tell, stop or retry it.

The plugin changes none of herdr's configuration, and herdr's plugins
declare no keys. Until herdr's own `config.toml` holds what the plugin
needs, `flume status` says what it lacks under the line naming the
host's watch.

### The popup's key

The popup opens only from a key your herdr configuration binds:

```toml
[[keys.command]]
key = "prefix+f"
type = "plugin_action"
command = "agentplot.flume.places"
description = "flume: places in flight"
```

### The sidebar's rows

The sidebar shows flume's rows only where its rows name `$flume`, as
[the herdr plugin's README](plugins/herdr/README.md#the-sidebars-rows)
gives them.

## This repository

| path | what |
|---|---|
| `crates/` | the crates, each a moon project: `flume-events` (`events`) and `flume-host-socket` (`host-socket`), the Rust that weir writes from the pinned published schemas of flume's store and of flume host's socket, neither crate holding a schema, `flume-seams` (`seams`), `flume-core` (`core`), `flume-fakes` (`fakes`), `flume-conformance` (`conformance`) and the binary `flume` (`flume`), whose `tests/profiles/stand-in/` stands in for Claude Code |
| `plugins/claude` | flume's Claude Code plugin, the project `plugin-claude` |
| `plugins/herdr` | flume's herdr plugin, the project `plugin-herdr` |
| `flake.nix`, `nix/` | the flake: flume's package for each platform and the `services.flume` module for nix-darwin and NixOS, the project `nix` |
| `site/` | the project `site`: the site, Astro with Starlight; its diagrams are drawn at build time (`site/README.md`) |
| `docs/diagrams/` | the README's diagram, generated from the site's |
| `docs/taking-a-commit-of-weir.md` | how a bolt takes a commit that another repository's bolt has just built |
| `devenv.nix` | the shell: moon through proto, Vale, bun, and Playwright with its Chromium |
| `styles/Flume` | the prose rules, the design books' voice in Vale, for the pages' writers to run |
| `LICENSE-MIT`, `LICENSE-APACHE` | flume's two licenses, of which each user takes one |
| `deny.toml` | the licenses that a crate of flume's build may carry, which `root:lint` reads each crate's license against with cargo-deny |
| `CONTRIBUTING.md` | how a contribution comes in: its license and its sign-off |

moon runs the checks (`.moon/workspace.yml`). sluice's gate on main
requires `check-static`, every check that reads only what a
change declares, with no key and no network: each project's format,
lint and typecheck, `events:schema-generated`, and the root's reads of
the policies, the workflows, the manifests and the commits;
`check-openspec`, the specs and the open changes, by plugin-openspec's
program of that name; `check-fast` (every crate's format and lint, and the
root's checks over the whole tree); `check-contract` (every crate's tests,
the plugins' and the site's build), which GitHub runs before a landing on
`main`; and `check-e2e` (the profiles against the real programs at the
versions the tree pins, and the walkthroughs), which GitHub runs after it. A bolt's gate requires `check-static` and
`check-openspec` of these. One layer is run by hand: `check-live` (the
walkthroughs with the pinned Claude Code under herdr, with a test
account's token in `FLUME_LIVE_CLAUDE_CODE_OAUTH_TOKEN`).

```sh
devenv shell -- moon run :#check-static
devenv shell -- moon run :#check-fast
devenv shell -- moon run :#check-contract
devenv shell -- moon run :#check-e2e
devenv shell -- moon run :#check-openspec
devenv shell -- site-build   # the site, through moon
devenv shell -- prose        # the prose, through Vale, for its writers
```

## License

flume is licensed under either of

- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), or
- the MIT license ([LICENSE-MIT](LICENSE-MIT)),

at your option. Copyright (c) 2026 MadSwan LLC.

A contribution comes in under the same two licenses, with a Developer
Certificate of Origin sign-off on each of its commits
([CONTRIBUTING.md](CONTRIBUTING.md)).
