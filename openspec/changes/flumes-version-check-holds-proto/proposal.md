# Proposal

## Why

Two files of the tree name proto's version. `.moon/toolchains.yml` names the proto that moon runs, which `moonrepo/setup-toolchain` installs in CI's job `fast`. `devenv.nix` builds the proto of the devenv shell, which a host runs. No check fails when the two differ, so CI and a host can run two protos. `tools-at-their-pinned-versions@274efe1244ff` breaks where two files pin one tool and no check fails when the two pins differ.

## What Changes

- The workflow's version check in `nix:test` reads proto's version in `.moon/toolchains.yml` and the `version` of the proto that `devenv.nix` builds. It fails where the two differ, and names proto and the two versions.
- A copy of `.moon/toolchains.yml` with another proto version shows that the check fails.
- `nix:test` takes `.moon/toolchains.yml` among its inputs, so a change to the file runs the test again.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `the-gate`: the requirement "CI's fast job installs no Nix" gains a scenario: `nix:test` holds the proto that `.moon/toolchains.yml` names, which the fast job installs, to the proto that `devenv.nix` builds.

## Impact

- `nix/tests/workflow.nix`: the version check and its case.
- `nix/moon.yml`: the inputs of `nix:test`.
- `.moon/toolchains.yml` and `devenv.nix`: their comments on proto name the check.
- Unchanged: `.github/workflows/ci.yml`, the layer of `nix:test`, and the gate.
