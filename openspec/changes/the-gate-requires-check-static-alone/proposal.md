# The gate requires check-static alone

## Why

The user's word on 2026-12-03, through afterthought-design and
boomdrive-design's ruling: no test runs in any gate of any boomdrive
kit ("We still want Crew, Flume, and Sluice running but we do not want
the slow tests running anywhere"). Each kit tags exactly its format,
lint and typecheck tasks with the moon tag `check-static`, the same name
in every kit, and every branch policy in its `.config/sluice.toml`
requires `"#check-static"` alone, for the projects a candidate affects.
No test task, no cargo, nix or site build, and no `check-fast`,
`check-tools`, `check-e2e` or `check-full` is in any gate. A flake
evaluation stays only where it builds nothing. The tasks themselves
stay, for agents and people to run by hand.

flume's policy requires `"#check-fast"` of every bolt and
`"#check-fast"` and `"#check-tools"` of `main`, which runs every
crate's tests, the profiles' tests against the pinned tools, the
walkthroughs and the site's build on every candidate.

## What Changes

- **Each format, lint and typecheck task carries the tag
  `check-static`** beside `check-fast`: `root:format`, `nix:format`,
  `nix:lint`, `nix:typecheck`, `models:typecheck`,
  `plugin-claude:format`, `plugin-claude:typecheck`,
  `plugin-herdr:lint`, and `format` and `lint` of `events`,
  `host-socket`, `seams`, `core`, `fakes`, `conformance` and `flume`.
- **`bolt/*` and `main` each require `"#check-static"` alone** in
  `.config/sluice.toml`. Their signer, trust, parallelism, batching,
  `flaky`, timeout and remote stay as they are.
- **The layers stay.** Every task keeps its layer's tag, `check-fast`,
  `check-tools` or `check-live`, for agents and people to run by hand.
- **`root:layers` holds the tree to this.** It fails where a task named
  `format`, `lint` or `typecheck` carries no `check-static`, where
  another task carries it, where a task carries it with no layer tag
  beside it, and where a branch of `.config/sluice.toml` requires
  anything but `"#check-static"` alone.
- The comments of `.config/sluice.toml` and `.moon/workspace.yml`,
  CLAUDE.md's table of layers, the README and `openspec/config.yaml`'s
  context say that the gate requires `check-static` alone and that the
  layers are run by hand.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `the-gate`: every branch's gate requires `check-static` alone, and
  the tasks tagged `check-static` are the tree's format, lint and
  typecheck tasks, each beside its layer's tag.

## Impact

- `.config/sluice.toml`, `.moon/workspace.yml`, `moon.yml`,
  `check-layers.sh`, `nix/moon.yml`, `models/moon.yml`,
  `plugins/claude/moon.yml`, `plugins/herdr/moon.yml` and each crate's
  `moon.yml`.
- `CLAUDE.md`, `README.md` and `openspec/config.yaml`: words only.
- No code of flume changes, and no clause of the statement.
- The Purpose of `the-gate` ("the layers `check-fast`, `check-tools`
  and `check-live` and the branches that require each") and of
  `clause-coverage` ("a check in the gate fails"), which no delta
  changes, no longer hold as written.
- Departs from the claims
  `a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier@fe209f764601`,
  which has a bolt's gate run the unit and seam tiers and main's add
  the binary tier, and `the-gate-validates-specs-strictly@d8e057526e31`,
  since `root:specs` and `root:changes` are neither format, lint nor
  typecheck. The user's word of 2026-12-03 is newer than each; the
  claims are for the whole system, boomdrive-design's to supersede, as
  crew, sluice and timber found in their own fixes.

## Out of scope

- `.github/workflows/ci.yml`'s fast job, which runs `:#check-fast` on
  GitHub's runners: it is no sluice gate, and the brief changes only
  what sluice requires.
- The verify stage's checks: it runs `sluice exec <base>`, the gate's
  checks, as before
  (`one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`).
