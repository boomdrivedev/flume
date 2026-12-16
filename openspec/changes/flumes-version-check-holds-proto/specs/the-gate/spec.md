## MODIFIED Requirements

### Requirement: CI's fast job installs no Nix

CI's job `fast` SHALL run on Linux and macOS for each pull request and
each push to main with no Nix and no devenv shell. It SHALL take Rust's
toolchain by rustup from `rust-toolchain.toml`, proto at the version
`.moon/toolchains.yml` names, which is the version of the proto
`devenv.nix` builds, moon and Rust by proto from `.prototools`, and
Node.js and OpenSpec at the versions `devenv.nix` pins, and SHALL run
every check-fast task but those tagged `devenv`
(`nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`,
`tools-at-their-pinned-versions`).

#### Scenario: The workflow's fast job

- **WHEN** `nix:test` reads `.github/workflows/ci.yml`
- **THEN** the job `fast` runs on `ubuntu-latest` and `macos-latest`, runs `rustup toolchain install`, takes `moonrepo/setup-toolchain` with `auto-install: true`, takes `actions/setup-node`, installs `@fission-ai/openspec` with npm, and runs `moon run ':#check-fast' --query 'taskTag!=devenv'`

#### Scenario: The fast job's Node.js and OpenSpec are devenv.nix's

- **WHEN** `nix:test` reads the versions of Node.js and OpenSpec that `.github/workflows/ci.yml` names and the `nodeVersion` and `openspecVersion` of `devenv.nix`
- **THEN** each pair is one version
- **AND** where the workflow names another version of either, the case fails and names the tool and the two versions

#### Scenario: The fast job's proto is devenv.nix's

- **WHEN** `nix:test` reads the version of proto that `.moon/toolchains.yml` names, which `moonrepo/setup-toolchain` installs in the job `fast`, and the `version` of the proto that `devenv.nix` builds
- **THEN** the two are one version
- **AND** where `.moon/toolchains.yml` names another version, the case fails and names proto and the two versions
