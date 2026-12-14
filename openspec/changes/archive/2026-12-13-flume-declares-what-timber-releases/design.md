# Design

## Context

See proposal.md for why. Since `flume-is-versioned-by-timbers-publish`,
no file of flume's tree carries a version, the binary names its
revision, a running flume reads `flume.version` beside its executable,
and nothing of flume's makes a version, a tag or a release. `cliff.toml`
holds the template of flume's notes and no bump.

timber's policy profile alone reads `.config/timber.toml`, at a landed
revision of the branch that it governs
(`the-policy-is-read-from-a-landed-revision@eb34397cb996`,
`the-policy-seam-answers-the-repositorys-declarations@d6dd356a8a64`). It
answers the repository's declarations: each component with its outputs,
its paths and its tag prefix, each output's build task, the version rule
and the projections
(`a-version-belongs-to-a-declared-component@599ce9146994`). A version is
derived for one component, over the commits since its last release tag
that touch its paths, against the tags that carry its prefix and that
the landed revision reaches
(`a-version-is-derived-for-one-declared-component@e303ee4ad374`).

The other tools of the family declare themselves the same way. sluice
and timber pack three and two archives as `file` packages, each built by
a moon task whose verdict a pool on its own system signs, and their
paths are the inputs of those tasks
(`sluices-component-paths-are-its-archives-inputs@eac7109bef79`,
proposed). crew packs no output: a host takes crew through its flake at
the version's tag, so its version is a name and a tag. Boomdrive's flake
packs `install.sh` and `versions.json`.

Every host of the family takes flume through Boomdrive's flake: the set
builds flume from flume's own flake at a release tag, with `withVersion`
writing `flume.version` beside the binary, and Boomdrive's `install.sh`
adds the set from that flake through the family's cache
(`the-flakes-set-is-each-tool-at-a-release-tag@5abffe35a7d8`,
`a-tool-reads-its-version-from-the-package-that-installed-it@a33ec83c0784`).
The set takes flume's Claude Code plugin through the marketplace at the
tag, and its herdr plugin from the source at the tag
(`plugins-come-from-the-tools-flake@78305fd0bae0`).

flume's tags run from `v0.1.0` to `v0.55.0`. Each names a release
commit off `main`, which wrote the version into the manifests. `main`
reaches `v0.53.1` and not `v0.54.0` or `v0.55.0`. `v0.55.0` is the last:
its parent is `main` at `7c1288bf7`, and the next landing on `main`
removed the release job. `HEAD` reaches that parent.

This design's decisions are proposed to Boom as
`flume-is-one-timber-component-over-what-its-package-is-built-from@a0deb3a51559`,
which waits for the person's accept.

## Goals / Non-Goals

**Goals:**

- timber's publish names, tags and records each version of flume from a
  policy that the tree declares, and from nothing a publisher supplies.
- The first version that timber names counts on from `v0.55.0`.
- A check holds the policy to what a version of flume is made from, so a
  new input of flume's build cannot fall outside the component.

**Non-Goals:**

- The signer of main's job, `[signers.main]`, and `[acceptance]`. The
  signer is the workflow identity of the job that runs `timber publish`
  and `timber follow`
  (`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`,
  `timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).
  That job's change writes the job and names its identity.
- An installation, such as a GitHub release that follows a channel, and
  any channel's policy.
- Archives of flume for a host outside Nix.
- A change to `nix:build`'s inputs.

## Decisions

### 1. One component, `flume`, that packs no output

`.config/timber.toml` declares one `[[component]]`, named `flume`, with
`outputs = []`, and no `projections` and no `[build.outputs]`. A version
of flume is a name and a tag, as a version of crew is. Each host takes
the tagged tree through Boomdrive's flake, which builds flume with
`withVersion` at the tag's version.

- Not taken: three archives, `flume-<system>.tar.gz`, packed as `file`
  as sluice and timber pack theirs. Each archive would need a moon task
  that builds it on its own system, and a verdict of that task signed by
  a pool on that system, so that a publish builds nothing
  (`a-publish-with-verdicts-asks-the-build-seam-for-nothing@46d5e8f58815`).
  flume has no such task and no pool, and no host of the family installs
  an archive: Boomdrive's `install.sh` adds the set from the flake. A
  later policy can add outputs, and the versions keep their names.
- Not taken: no `[[component]]`. timber would take the whole tree as the
  one component `repository`, so a landing of the site or the specs
  alone would make a version.

### 2. The paths are what flume's package is built from and what the set takes at the tag

The component's paths are each input that `nix/moon.yml` declares for
`nix:build`, the build of flume's package, with the plugins and the
marketplace that the set takes at the tag:

```toml
paths = [
  ".claude-plugin/**",
  ".config/flume.toml",
  ".prototools",
  "Cargo.lock",
  "Cargo.toml",
  "crates/**",
  "devenv.lock",
  "devenv.nix",
  "flake.lock",
  "flake.nix",
  "nix/**",
  "plugins/**",
]
```

So each landing that changes what a version of flume is made from, or
what a host takes at its tag, moves the version, and no other landing
makes one. This is sluice's rule, with `nix:build` in place of the
archives' tasks. moon adds the workspace's own configuration,
`/.moon/*.{yml,...}`, to the inputs of every task; it is no part of
flume's package, so the component leaves it out and the check skips it.

timber matches each pattern with `*` matching `/` too, so `crates/**`
holds every file under `crates/`.

- Not taken: `crates/**` and the Cargo files alone. A change to a plugin
  or to the flake would make no version, and the set would never take
  it.
- Not taken: every path but the site's. A landing of the specs, the
  design models or the checks would make a version that changes nothing
  a host runs.

### 3. The prefix is `v`

`prefix = "v"`, as each of flume's tags from `v0.1.0` has been, and as
the old `tag_pattern`, `^v[0-9]+\.[0-9]+\.[0-9]+$`, read them. timber's
derivation then finds `v0.55.0` among the tags that carry the prefix.

### 4. The bump is the one `cliff.toml`'s `[bump]` gave

```toml
[version]
features_always_bump_minor = true
breaking_always_bump_major = false
```

A feature bumps the minor version, and a breaking change bumps the minor
version while the major version is 0, as `cliff.toml`'s `[bump]` gave
every version up to `v0.55.0`. The policy gives no initial version: the
component has a release tag.

- Not taken: timber's given rule. A breaking change would make flume
  1.0.0, which no one has decided.

### 5. `main` reaches `v0.55.0` by a merge that keeps the tree

A merge of the commit that `v0.55.0` names, by git's `ours` strategy,
keeps the tree of `HEAD` whole:

```sh
git merge --no-ff -s ours -m "chore(merge): main reaches v0.55.0, its newest release tag" "v0.55.0^{commit}"
```

`HEAD` already holds the release commit's parent, so the merge brings in
nothing but the release commit, whose writes of the version `ours`
drops. Once it lands, `main` reaches `v0.55.0`, timber's first publish
counts from it, and each tag after it names a commit that `main` landed
(`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`, whose
"does not break it" keeps the older tags as they are). The commit's
message says why, in the form of sluice's `chore(merge): main reaches
v0.127.1, its newest release tag`. The merge lands with the change, as
each landing is a merge.

- Not taken: leave the history. timber would count from `v0.53.1` and
  claim a name such as `v0.54.0`, which another revision holds, and
  refuse the publish, as timber's spec `component-versions` says of a
  name that another revision holds.
- Not taken: move or remove the old tags. That moves a tag, which
  `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73` names
  as a break.

### 6. `root:release` holds the policy and the history

`check-release.sh [<root>]`, the repository by default, is `root:release`,
in `check-fast`. It fails with one line `release: <file>: <what>` for
each break of the spec `versioning`'s three new requirements:

- It reads `<root>/.config/timber.toml` as JSON by the nix that
  `devenv.nix` pins (`tools-at-their-pinned-versions`), offline and read-only against a dummy store, as
  `nix/check.sh` reads the flake, with a scratch folder for nix's
  configuration and caches. A file that cannot be read is a finding.
- It reads the inputs of `nix:build` with `moon query tasks --project
  nix`, in the repository where the script lies, and skips the
  workspace's `/.moon/` glob. An input `/<x>` or `/<x>/**/*` is held by a
  path that is `<x>` itself, or `<d>/**` with `<x>` equal to `<d>` or
  under `<d>/`. `plugins/**` and `.claude-plugin/**` are held the same
  way.
- It reads `<root>`'s history with git: `v0.55.0` names a commit, and
  `git merge-base --is-ancestor` finds it under `HEAD`.

It reads the history and the tags outside its inputs, so the task never
replays (`cache: false`), as `root:toolchain`. Its inputs are
`/.config/timber.toml`, `/nix/moon.yml`, `/check-release.sh`,
`/devenv.nix` and `/devenv.lock`.

`check-release-cases.sh` is `root:release-cases`, in `check-fast`, as
`root:versions-cases` is for `root:versions`. Each case is a scratch
folder that holds a copy of the tree's `.config/timber.toml` and is a
git repository whose `HEAD` reaches a commit tagged `v0.55.0`. A case
plants one break of the spec's scenarios, runs `check-release.sh` over
the folder, and checks its exit and that its words name the file and
the break. The two history cases tag `v0.55.0` on a commit off `HEAD`,
and tag nothing.

A task of its own, beside `root:versions`, since each check is one task
(`one-task-per-check@1c550fb50c1d`): `root:versions` holds that no file
carries a version, and `root:release` what timber releases. sluice and
timber name their check of the same file `root:release`.

- Not taken: a case of `nix:test` that reads the policy with
  `builtins.fromTOML`, as Boomdrive's `nix/tests/publish.nix`. Nix cannot
  read the inputs of a moon task, so the paths could only be held to a
  list written in the test, and a new input of `nix:build` would pass.

### 7. The pages say what a version is

`install.mdx` says that each release up to `v0.55.0` carries the
archives, and that each version after it is a tag that timber's publish
makes, installed through the flake at that tag. `index.mdx`'s line on
the releases says the same. `CLAUDE.md`'s `check-fast` row names
timber's policy for flume and that check's cases.

## Risks / Trade-offs

- [A landing of `devenv.nix`, `devenv.lock` or `.config/flume.toml`
  alone makes a version, though flume's binary is the same] → The rule
  stays one: what `nix:build` reads. A version of such a landing is a
  prerelease unless its commits are a feature or a fix. sluice took the
  same cost.
- [The policy names no signer until main's job lands] → Nothing runs
  `timber publish` for flume before that job. The job's change adds
  `[signers.main]` and `[acceptance]`.
- [A checkout with no tags fails `root:release`] → CI's `fast` job
  checks out with `fetch-depth: 0`, which fetches the tags, and a place's
  worktree shares its repository's tags. The failure names `v0.55.0`.
- [`root:release` reads `nix:build`'s inputs from the repository, not
  from the copy] → The cases plant a drift through the policy's paths,
  which the same comparison reads.
- [No new version after `v0.55.0` has archives] → No host of the family
  installs an archive. A person who installs flume alone takes it
  through the flake.

## Migration Plan

The policy binds only once it lands on `main`, and timber reads it from
there. The merge commit lands with the change. The next landing on
`main` after main's job exists is the first that timber publishes, at
the version that the commits since `v0.55.0` that touch the component's
paths call for. To roll back, a change
removes `.config/timber.toml`; the merge stays, since it changes no
file.
