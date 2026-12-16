# Tasks

## 1. The check

- [ ] 1.1 `nix/tests/workflow.nix`'s `versionsOff` reads proto's version in `.moon/toolchains.yml` and in `devenv.nix`'s binding `proto`, and gives one line where the two differ or either names none. "A workflow version that is not devenv.nix's" changes proto's version in a copy of `.moon/toolchains.yml` and expects that line. The head comment names proto among the versions held (design decisions 1 to 3). True when `sluice exec bolt/flumes-checks-outside-the-gate-run-without-nix -- moon run nix:format nix:lint nix:test` passes.
- [ ] 1.2 `nix/moon.yml` gives `nix:test` `/.moon/toolchains.yml` among its inputs. The comments on proto in `.moon/toolchains.yml` and `devenv.nix` say that `nix:test` holds the two versions to one (design decision 4). True when `sluice exec bolt/flumes-checks-outside-the-gate-run-without-nix -- moon run nix:format nix:test root:format` passes.

## 2. The spec

- [ ] 2.1 The delta spec `the-gate` archives cleanly. True when `sluice exec bolt/flumes-checks-outside-the-gate-run-without-nix -- moon run root:changes` passes.
