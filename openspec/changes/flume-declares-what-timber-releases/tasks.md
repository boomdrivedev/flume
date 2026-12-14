# Tasks

## 1. The policy, the history and root:release

- [x] 1.1 `.config/timber.toml` declares what design decisions 1 to 4
  give: one `[[component]]`, `name = "flume"`, `outputs = []`, the
  twelve paths of decision 2 and `prefix = "v"`, with no `projections`
  and no `[build.outputs]`; and `[version]` with
  `features_always_bump_minor = true` and
  `breaking_always_bump_major = false`. Its comments say what each table
  declares and why, naming the claims by name as the design does, in the
  form of the comments of sluice's and crew's `.config/timber.toml`, and
  say that the signer, the acceptance and the installations come with
  main's job. True when
  `sluice exec bolt/flume-publishes-through-timbers-action -- moon run root:format`
  passes.
- [x] 1.2 The branch reaches `v0.55.0` by the merge of design decision 5,
  `git merge --no-ff -s ours "v0.55.0^{commit}"`, with the subject
  `chore(merge): main reaches v0.55.0, its newest release tag`, a body
  that says the release commit's parent is `main` at `7c1288bf7`, which
  `HEAD` holds, that the merge keeps the tree so timber's first publish
  counts from `v0.55.0`, and that no tag moves, naming
  `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`, and a
  `Signed-off-by` line. The merge writes no version into the tree. True
  when
  `sluice exec bolt/flume-publishes-through-timbers-action -- moon run root:versions`
  passes.
- [ ] 1.3 `check-release.sh [<root>]` holds the tree at `<root>` to the
  spec `versioning`'s requirements "timber's policy declares flume as
  one component", "timber's policy gives flume's bump" and "main reaches
  the last tag of flume's own release job", as design decision 6 says:
  the policy read as JSON by the pinned nix offline against a dummy
  store, `nix:build`'s inputs by `moon query tasks --project nix` in the
  script's repository with moon's `/.moon/` glob skipped, and `HEAD`'s
  history by git. It fails with one line `release: <file>: <what>` per
  finding, and passes with one line that says what holds. The root's
  `moon.yml` runs it as `release`, tagged `check-fast`, `cache: false`,
  with the inputs that decision 6 names and a comment above it in the
  form of `versions`'s. True when
  `sluice exec bolt/flume-publishes-through-timbers-action -- moon run root:release`
  passes.
- [ ] 1.4 `check-release-cases.sh` plants each break of the spec's
  scenarios "A policy that is not one component of no output", "Paths
  that leave out what a version is made from", "Another bump" and "A
  history that does not reach the tag" in a scratch folder of its own,
  as design decision 6 says, runs `check-release.sh` over it, and fails
  naming the case where the script passes or its words do not name the
  file and the break. The root's `moon.yml` runs it as `release-cases`,
  tagged `check-fast`, with `check-release-cases.sh` among its inputs
  and a comment in the form of `versions-cases`'s. True when
  `sluice exec bolt/flume-publishes-through-timbers-action -- moon run root:release-cases`
  passes.
- [ ] 1.5 `root:release` and `root:release-cases` each carry exactly the
  layer tag `check-fast`, and `CLAUDE.md`'s `check-fast` row names
  timber's policy for flume and that check's cases beside "that no file
  of the tree carries flume's version and that check's cases". True when
  `sluice exec bolt/flume-publishes-through-timbers-action -- moon run root:layers`
  passes.

## 2. The pages

- [ ] 2.1 The site's `install.mdx` says what design decision 7 gives:
  each release up to `v0.55.0` on GitHub carries the three archives, with
  its install steps as they are, and each version after `v0.55.0` is a
  tag that timber's publish makes, which a person installs through the
  flake at that tag with `withVersion`; its description names both.
  `index.mdx`'s line on the releases says the same. True when
  `sluice exec bolt/flume-publishes-through-timbers-action -- moon run site:build`
  passes.
