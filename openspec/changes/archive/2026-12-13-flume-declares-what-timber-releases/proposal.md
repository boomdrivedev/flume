# Proposal

## Why

flume makes no version of its own: no file of its tree carries one, and
timber's publish names, tags and records each version of a landing on
`main` (`no-file-of-a-tree-carries-a-version@18dd08b92756`,
`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it@d130dd4a3ec3`).
timber reads what it releases from `.config/timber.toml` at a landed
revision (`the-policy-is-read-from-a-landed-revision@eb34397cb996`), and
flume's tree holds no such file. timber then takes the whole tree as one
component, `repository`, with its given rule: each landing of the site or
the specs makes a version, and a breaking change makes flume 1.0.0.
Main's job that runs `timber
publish` and then `timber follow`
(`mains-ci-job-runs-timber-follow-after-its-publish@5271b38ab406`) needs
the policy to name flume first.

`main` also does not reach `v0.55.0`, the last tag that flume's own
release job made, on a release commit off `main`. timber's first publish
would count from `v0.53.1`, the newest tag that `main` reaches, and claim
a name that another revision already holds. timber refuses that publish.

## What Changes

- **`.config/timber.toml` declares flume as one component.** Its name is
  `flume`. It packs no output: each host takes flume through Boomdrive's
  flake at the version's tag, with the flake's `withVersion`, so a
  version is a name and a tag. Its paths are the inputs of `nix:build`,
  the build of flume's package, with the plugins and the marketplace that
  the set takes at the tag. Its prefix is `v`, as each tag of flume's
  has been. Its `[version]` gives the bump that `cliff.toml`'s `[bump]`
  gave: a feature bumps the minor version, and a breaking change bumps
  the minor version while the major version is 0.
- **`main` reaches `v0.55.0`.** A merge of `v0.55.0`'s release commit
  keeps the tree as it is. So timber's first publish of flume counts from
  `v0.55.0`, and each tag after it names a commit that `main` landed
  (`a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`).
- **`root:release` holds the policy and the history to this.** It reads
  `.config/timber.toml` and the inputs of `nix:build`, and checks that
  `HEAD` reaches `v0.55.0`. `root:release-cases` plants each break in a
  scratch copy.
- **The install page says what a version is now.** Releases up to
  `v0.55.0` carry the archives. A version after it is a tag, and a person
  installs it through the flake at that tag.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `versioning`: timber's policy declares flume as one component, with
  its outputs, its paths, its prefix and its bump, and `main` reaches the
  last tag that flume's own release job made.

## Impact

- Files: a new `.config/timber.toml`; `check-release.sh` and
  `check-release-cases.sh` with their tasks in the root's `moon.yml`;
  `CLAUDE.md`'s table of the layers; the site's `install.mdx` and
  `index.mdx`.
- History: one merge commit, whose tree is the tree before it.
- Other repositories: the Boomdrive set takes flume at its tag, as
  before. timber reads the new policy once it lands on `main`.
- Out of scope: the signer of main's job, the claims that accept a
  version and the GitHub release that follows a channel. They come with
  the job that runs timber's publish through timber's action. Until that
  job runs, nothing publishes flume.
