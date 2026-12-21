# Verify

The verify stage of `flumes-checks-outside-the-gate-install-no-nix`, on
`change/flumes-checks-outside-the-gate-install-no-nix` at `e9de734f1`,
against its base `bolt/flumes-checks-outside-the-gate-run-without-nix`.
The work holds: the checks pass, OpenSpec reads every task done and the
change valid, and each requirement and scenario of the delta spec
`the-gate` is met.

## The checks

`sluice exec bolt/flumes-checks-outside-the-gate-run-without-nix`, run
once with no command after it, exited 0: `passed: 27 tasks`, 2 of them
cached, `recorded 27 results under their keys for e9de734`. sluice ran
`nix:format` and `nix:lint` again where a replay held no result, and
both passed. `flume:calls` ran its 5 tests, all passing.

## OpenSpec

- `openspec instructions apply --change flumes-checks-outside-the-gate-install-no-nix --json`
  gives `"state": "all_done"`, each of the 5 tasks (1.1, 2.1, 2.2, 3.1,
  3.2) `"done": true`.
- `openspec validate flumes-checks-outside-the-gate-install-no-nix --strict`
  gives `Change 'flumes-checks-outside-the-gate-install-no-nix' is valid`,
  exit 0.

## The delta spec `the-gate`, read against the work

### Three layers, the gate and CI (modified)

`ci.yml`'s job `fast` runs `sh try-again.sh moon run ':#check-fast' --query 'taskTag!=devenv'`
on `ubuntu-latest` and `macos-latest`. `.config/sluice.toml` is
unchanged, so each branch still requires `#check-static` alone. `devenv`
matches neither `check-(fast|tools|live)` nor `check-static` in
`check-layers.sh`, so the scenarios "The layers each task is in" and
"flume's policy" read as before, and `root:layers` passed in the gate's
run.

### CI builds the flake's package (modified)

The job `flake` keeps Nix, devenv's cache and devenv, and runs
`sh try-again.sh devenv shell -- moon run nix:build nix:test` on both
systems. The case "The workflow's build job" of `nix/tests/workflow.nix`
reads that line.

### CI's conventional check runs the hook's convco (modified)

The job `conventional` names `CONVCO_VERSION: 0.6.3` and
`CONVCO_SHA256: 9c9998df…b4bd81ec`. It downloads `convco-ubuntu.zip`
through `sh try-again.sh curl`, checks it by `sha256sum --check --strict`,
unpacks it and runs `convco check --ignore-reverts` from the newest `v*`
tag, in that order, and installs no Nix. GitHub's API gives the release
asset's digest as `sha256:9c9998df44cebdace0813d12297685261ff91497e742d7afbb57f147b4bd81ec`,
the workflow's. `devenv.nix` names `convcoVersion = "0.6.3"` and asserts
it against `config.git-hooks.hooks.convco.package.version`; the shell
evaluated with the assert in this stage. The cases "The workflow's
conventional check", "The workflow's versions are devenv.nix's" and "A
workflow version that is not devenv.nix's" hold both scenarios.

### CI tries a download GitHub turns away again (modified)

The fast job's moon run, the flake job's devenv shell and the
conventional job's curl each run through `sh try-again.sh`; the jobs are
`conventional`, `fast` and `flake` alone. `try-again.sh` is unchanged,
and its three scenarios stay with `root:try-again`. The case "The
workflow's downloads from GitHub" holds the fourth.

### CI's fast job installs no Nix (added)

The job `fast` runs `rustup toolchain install`, then
`moonrepo/setup-toolchain@966619d7… # v0.6.5` with `auto-install: true`,
then `actions/setup-node@8fccf151… # v7.2.0` with `node-version: 24.20.0`,
then `npm install --global @fission-ai/openspec@1.14.3`, then the moon
run. GitHub gives `966619d7b96f9e64b8b672ae3e1f70dc3aeb6dfc` as the commit
of setup-toolchain's `v0.6.5` and `8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce`
as setup-node's `v7.2.0`. `devenv.nix` names `nodeVersion = "24.20.0"`,
asserted against `pkgs.nodejs.version`, beside `openspecVersion = "1.14.3"`.
The cases "The workflow's fast job", "The workflow's versions are
devenv.nix's" and "A workflow version that is not devenv.nix's" hold both
scenarios.

### Only CI's flake job installs Nix (added)

`installingNix` of `workflow.nix` reads each job but `flake`, its
comments left out, for `cachix/`, `install-nix`, or a command `nix` or
`devenv`. "Only the workflow's flake job installs Nix" runs it on the
tree's workflow and expects no job. "A workflow job that installs Nix"
runs it on a copy whose job `fast` takes `cachix/install-nix-action` and
runs `devenv shell`, and expects `fast`, and on a copy whose job
`conventional` runs `nix shell`, and expects `conventional`.

### A task that needs the devenv shell carries devenv (added)

`check-layers.sh` fails a task that carries `devenv` and no `check-fast`,
naming the task and its `moon.yml`. `moon query tasks "taskTag=devenv"`
gives these 21 tasks and no other, the list of task 2.2:
`models:typecheck`, `nix:format`, `nix:lint`, `nix:test`, `nix:typecheck`,
`plugin-claude:engine-types`, `plugin-claude:format`, `plugin-claude:test`,
`plugin-claude:typecheck`, `plugin-claude:validate`, `plugin-herdr:lint`,
`root:fence`, `root:format`, `root:hooks`, `root:lint`, `root:lint-cases`,
`root:marketplace`, `root:release`, `root:release-cases`, `root:toolchain`
and `site:build`. `taskTag=check-fast && taskTag!=devenv` gives 36 tasks,
the 57 of the layer less those 21. Each tagged task's comment names the
tool or the variable that only the shell gives.

## Boom

The decision `flumes-fast-job-takes-protos-pins-and-openspec-and-installs-no-nix`
(`09cb002bdd02`) and the new version of
`flumes-crates-take-bindgens-libclang-from-nixpkgs-through-one-list`
(`6573dbd2514e`, amending the accepted `9cf0128cd540`) are proposed, each
caused by `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`.
They wait on a person's accept.

## What the gate cannot hold

`nix:test`, which holds the workflow's cases above, is tagged
`check-fast` and `devenv`, not `check-static`, so the gate's run did not
run it and this stage ran no layer beyond the gate; task 3.2 names its
check, which the apply stage ran. The workflow first runs on GitHub after
it lands (design, Risks): nothing here holds that convco's Linux build
runs on `ubuntu-latest`, or that bindgen finds the runner's libclang.
