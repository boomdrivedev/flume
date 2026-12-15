# Tasks

## 1. The workflow

- [ ] 1.1 `.github/workflows/release.yml` is the workflow of design
  decisions 1 to 4: named `release`, on a push to `main` alone, its own
  `permissions` `contents: read`, one job `publish` on `ubuntu-latest`
  granted `contents: write`, `id-token: write` and `packages: write`, in
  the concurrency group `timber-publish` with
  `cancel-in-progress: false`, whose one step is
  `uses: boomdrivedev/timber-action@v1` with
  `registry: ${{ vars.TIMBER_REGISTRY }}` and
  `drive: ${{ vars.TIMBER_DRIVE }}`. Its comments say what the job does
  and why each permission, naming the claims by name. The comment at the
  head of `ci.yml` names `release.yml` as the workflow that runs
  timber's publish. True when
  `sluice exec bolt/flume-publishes-through-timbers-action -- moon run root:format root:versions`
  passes.
- [ ] 1.2 `nix/tests/release.nix` holds `release.yml` to the scenario
  "The workflow as it lands", read line by line as `workflow.nix` reads
  `ci.yml`, and `nix/tests/default.nix` imports it into `test`. True when
  `sluice exec bolt/flume-publishes-through-timbers-action -- moon run nix:format nix:lint nix:test`
  passes.

## 2. The policy's signer and root:release

- [ ] 2.1 `.config/timber.toml` gains the `[signers.main]` and
  `[acceptance]` of design decision 5, and its comments say who signs
  and what accepts a version, in place of the line that nothing
  publishes flume. True when
  `sluice exec bolt/flume-publishes-through-timbers-action -- moon run root:format` passes.
- [ ] 2.2 `check-release.sh` holds the policy to the requirement
  "timber's policy lists the workflow release as its signer main", as
  design decision 6 says, and the root's `moon.yml` gives
  `.github/workflows/release.yml` among the inputs of `release` and
  `release-cases`. True when
  `sluice exec bolt/flume-publishes-through-timbers-action -- moon run root:release` passes.
- [ ] 2.3 `check-release-cases.sh` copies `release.yml` into each case's
  tree and plants each break of the scenarios "Another signer, or no
  acceptance" and "No workflow at the signer's listing". True when
  `sluice exec bolt/flume-publishes-through-timbers-action -- moon run root:release-cases`
  passes.

## 3. The change

- [ ] 3.1 The change validates and archives into the spec `versioning`.
  True when
  `sluice exec bolt/flume-publishes-through-timbers-action -- moon run root:changes root:specs`
  passes before and after `openspec archive`.
