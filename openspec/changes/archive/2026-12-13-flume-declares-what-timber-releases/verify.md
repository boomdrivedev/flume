# Verify

The verify stage of `flume-declares-what-timber-releases`, on
`change/flume-declares-what-timber-releases` at `df5eaa209`, cut from
`bolt/flume-publishes-through-timbers-action`.

The change holds. The gate passes, every task is done, the change
passes `openspec validate --strict`, and the work meets each requirement
and scenario of its delta spec `versioning`.

## The checks

`sluice exec bolt/flume-publishes-through-timbers-action`, run once
with no command after it, ran the gate's checks for what the branch
touches: `root:lint` (replayed) and `root:format`. Both passed, with
exit 0. sluice recorded the result under its key for `df5eaa2`.
`root:lint`'s warnings say that the livestore crates give no license
field. The warnings come from the base, and cargo-deny still says
`licenses ok`.

To get evidence for the scenarios, each script named below was run once
by itself in the devenv shell. None was a suite or a layer:

| check | result |
|---|---|
| `sh check-release.sh` (`root:release`) | passes: "release: .config/timber.toml declares flume as one component of no output, whose paths hold each input of nix:build, the plugins and the marketplace, with flume's bump, and HEAD reaches v0.55.0" |
| `sh check-release-cases.sh` (`root:release-cases`) | passes: "release-cases: each of 16 cases holds" |
| `sh check-versions.sh` (`root:versions`) | passes: no file of the tree carries flume's version |
| `sh check-layers.sh` (`root:layers`) | passes: 69 tasks, each in one layer or saying why it is in none |

## OpenSpec

- `openspec instructions apply --change flume-declares-what-timber-releases --json`:
  state `all_done`, with 6 of 6 tasks done (1.1 to 1.5, 2.1).
- `openspec validate flume-declares-what-timber-releases --strict`:
  "Change 'flume-declares-what-timber-releases' is valid".

## The requirements

### timber's policy declares flume as one component

`.config/timber.toml` declares one `[[component]]`, `flume`, with
`outputs = []`, no `projections`, no `[build.outputs]` and
`prefix = "v"`. Its form is the same as crew's policy on `main`.
`nix/moon.yml` declares these inputs for `nix:build`: `/flake.nix`,
`/flake.lock`, `/nix/**/*`, `/devenv.nix`, `/devenv.lock`,
`/Cargo.toml`, `/Cargo.lock`, `/.prototools`, `/crates/**/*`,
`/plugins/claude/**/*` and `/.config/flume.toml`. A path of the
component holds each input, and the component also holds `plugins/**`
and `.claude-plugin/**`. Its twelve paths are the paths of design
decision 2.

- *The policy as it lands*: `check-release.sh` passes on the tree.
- *A policy that is not one component of no output*: the cases cover no
  policy, a second `[[component]]`, the name `cli`,
  `outputs = ["flume.tar.gz"]` and `prefix = "flume-v"`. Each fails and
  names `.config/timber.toml` and the break. A projection and a build
  output are covered too.
- *Paths that leave out what a version is made from*: the cases remove
  `crates/**`, `plugins/**` and `.claude-plugin/**`. Each fails and
  names the input of `nix:build`, or the path of the set, that no path
  holds.

### timber's policy gives flume's bump

`[version]` gives `features_always_bump_minor = true` and
`breaking_always_bump_major = false`.

- *The bump as it lands*: `check-release.sh` passes.
- *Another bump*: the cases cover no `[version]`,
  `breaking_always_bump_major = true` and
  `features_always_bump_minor = false`. Each fails, naming `[version]`
  and the key.

### main reaches the last tag of flume's own release job

`631b94cbc`, `chore(merge): main reaches v0.55.0, its newest release
tag`, merges `150da3e2b`, the commit that `v0.55.0` names. Its parent
is `7c1288bf7`. The merge commit's tree is the tree of its first parent
`3305d518a`, so the merge writes no version into the tree. Its body
names `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`,
says that no tag moves, and carries a `Signed-off-by` line.
`git merge-base --is-ancestor v0.55.0 HEAD` holds.

- *The history as it lands*: `check-release.sh` passes on the
  checkout.
- *A history that does not reach the tag*: the cases cover `v0.55.0` on
  a commit off `HEAD`, and no `v0.55.0`. Each fails, naming `v0.55.0`.

## The tasks against the work

- 1.1: the policy's comments say what each table declares and why,
  name the claims, and say that the signer, the acceptance and the
  installations come with main's job.
- 1.3: the root's `moon.yml` runs `release` tagged `check-fast`, with
  `cache: false` and the inputs of decision 6.
- 1.4: `release-cases` is tagged `check-fast`, and
  `check-release-cases.sh` is among its inputs.
- 1.5: the `check-fast` row of `CLAUDE.md` names "timber's policy for
  flume and that check's cases". `check-layers.sh` passes.
- 2.1: `install.mdx` says what decision 7 says, and its description
  names both ways to install. `index.mdx` says the same. The site's
  build was not run again here, because it is the apply stage's task
  check and not part of the gate.

## Findings

None.
