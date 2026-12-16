# Design

## Context

proto's version is in two files. `.moon/toolchains.yml` holds it under `proto:` as `version: '0.63.1'`. moon reads it, and in CI's job `fast` `moonrepo/setup-toolchain` installs that proto. `devenv.nix` builds proto from its release as the binding `proto`, whose `let` names `version = "0.63.1";`. The devenv shell puts that proto on a host's path. Both are 0.63.1 now, and no check holds them to one version.

`nix/tests/workflow.nix` already holds the workflow's Node.js, OpenSpec and convco to `devenv.nix`'s `nodeVersion`, `openspecVersion` and `convcoVersion` by `versionsOff`. The case "The workflow's versions are devenv.nix's" fails where one differs. "A workflow version that is not devenv.nix's" changes each version in a copy of the workflow and expects the line that names it.

The claims this change relies on:

- `tools-at-their-pinned-versions@274efe1244ff`: two files that pin one tool need a check that fails when the two pins differ.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`: each new comment says its point.

## Decisions

1. **The workflow's version check holds proto too.** `versionsOff` reads `.moon/toolchains.yml` beside the workflow and `devenv.nix`. Where proto's two versions differ, it gives one line: `.moon/toolchains.yml names proto <version>, devenv.nix's proto <version>`. Where either file names no version, it says so. The case "The workflow's versions are devenv.nix's" then fails on proto as on the other tools. The workflow names no proto version of its own, since its action reads `.moon/toolchains.yml`, so that file is the workflow's side of the pair. A case of its own for proto would be a second check of one rule, so the check stays one function and one case.

2. **Each file is read by its own shape.** `.moon/toolchains.yml` gives the line `  version: <v>` in its block `proto:`, with or without quotes. `devenv.nix` gives the line `      version = "<v>";` in the block of its top-level binding `  proto =`. Each is read by the lines of its block, as `workflow.nix` reads the workflow's jobs. A read of each `version` in `devenv.nix` would also take the other packages' versions.

3. **A planted copy proves the check.** "A workflow version that is not devenv.nix's" changes proto's version in a copy of `.moon/toolchains.yml` to `0.0.1`. It expects the one line that names proto, `0.0.1` and `devenv.nix`'s version. The copy is checked to differ from the file, so a change of the file's shape fails the case and does not pass it unseen.

4. **The check stays in `nix:test`.** The task keeps its layer, `check-fast` and `devenv`. `.moon/toolchains.yml` joins its inputs, so moon runs it again when the file changes.
