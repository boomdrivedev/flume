# Design

## Context

`.github/workflows/ci.yml` runs on each pull request and each push to main, and holds three jobs:

- `fast`, on `ubuntu-latest` and `macos-latest`: it installs Nix with `cachix/install-nix-action`, takes devenv's cache with `cachix/cachix-action`, adds devenv with `nix profile add nixpkgs#devenv`, and runs `sh try-again.sh devenv shell -- moon run ':#check-fast'`.
- `flake`, on both systems: Nix, devenv's cache and devenv, then `sh try-again.sh devenv shell -- moon run nix:build`.
- `conventional`, on `ubuntu-latest`: Nix, then `nix shell "$nixpkgs#convco"` of the nixpkgs that `devenv.lock` pins, running `convco check --ignore-reverts` from the newest `v*` tag.

`nix:test` holds the workflow's text (`nix/tests/workflow.nix`), read line by line as yamlfmt lays it out: the flake job's step, the conventional job's convco, the steps that run through `try-again.sh`, and the job names `fast`, `flake` and `conventional` alone.

The check-fast layer has 57 tasks. In the devenv shell, a task finds what `devenv.nix` gives. These are moon and Rust, which proto installs from `.prototools`, and the tools that `devenv.nix` pins. It also finds the shell's variables: `FLUME_FLAKE_INPUTS`, `FLUME_SITE_PACKAGES`, `FLUME_HOOKS` and `FLUME_HOOKS_CONFIG`. Read task by task, the layer splits in two:

- **Rust, git, a POSIX shell, bash, dash, jq and OpenSpec.** The crates' format, lint, test, calls, coverage and schema-generated tasks need these, and so do `root:try-again`, `layers`, `targets`, `targets-cases`, `versions`, `versions-cases`, `specs`, `changes` and `changes-cases`, and `plugin-herdr:manifest` and `test`. flume's own tests run the pinned `openspec` (`crates/flume/tests/profiles/change_openspec.rs`, `built_in.rs`, `kinds_weir.rs`, `reads/`). GitHub's Linux and macOS runners carry git, sh, bash, dash, jq and curl, and rustup. bindgen, which libsqlite3-sys's build runs, finds the runner's libclang, where the shell gives nixpkgs' libclang by `rustPlatform.bindgenHook`.
- **A tool or a variable that only the devenv shell gives.** These are the tasks:
  - `root:format` and `plugin-claude:format`: treefmt, whose configuration `treefmt.nix` builds.
  - `root:lint` and `root:lint-cases`: cargo-deny.
  - `root:fence`: ast-grep.
  - `root:hooks`: devenv's hook shims and hook configuration.
  - `root:toolchain`: every release `devenv.nix` pins, nix among them.
  - `root:marketplace`, `plugin-claude:validate`, `plugin-claude:engine-types` and `plugin-claude:test`: Claude Code.
  - `root:release` and `root:release-cases`: nix.
  - `models:typecheck`: Allium.
  - The four check-fast tasks of the nix project: nix, nixfmt, statix, deadnix and `FLUME_FLAKE_INPUTS`.
  - `plugin-claude:typecheck`: TypeScript.
  - `plugin-herdr:lint`: shellcheck.
  - `site:build`: its dependency `site:install` refuses to run without `FLUME_SITE_PACKAGES` (`flumes-site-installs-its-packages-with-no-network`).

`devenv.nix` pins OpenSpec as `openspecVersion = "1.14.3"`. nixpkgs' build of it runs under `nodejs-24.20.0`, `pkgs.nodejs` of the nixpkgs that `devenv.lock` pins, which `devenv.nix` names nowhere. The commit-msg hook runs that nixpkgs' convco, 0.6.3, as `config.git-hooks.hooks.convco.package`, whose version `devenv.nix` names nowhere either. `.moon/toolchains.yml` pins proto at `0.63.1`, as `devenv.nix`'s build of proto does.

Claims this design relies on:

- `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`: a checks job that installs Nix or enters a shell that Nix builds breaks it, and a job that builds a flake's packages does not.
- `a-pool-names-the-setup-of-its-machines`: a fresh machine gets its tools by proto from `.prototools`, and the hosts keep devenv. The fast job takes the same setup.
- `a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action`: it binds the family's tools. moon, Node.js, OpenSpec and convco are none of the family's, so their setup steps are the job's own.
- `tools-at-their-pinned-versions`: two files that pin one tool are held equal by a check.
- `each-part-is-a-moon-project` and `one-task-per-check`: no task's command changes, and the tag `devenv` is no layer.
- `a-host-fetches-only-for-an-act-even-under-load`: the gate keeps requiring `#check-static` alone, and the new tag leaves it as it is.
- `no-file-of-a-tree-carries-a-version`: `root:versions` reads every workflow. The new steps make no version, tag or release.
- `flumes-site-installs-its-packages-with-no-network`: `site:build` keeps its offline install, so it carries `devenv`.
- `flumes-tasks-read-no-markdown-and-its-writers-keep-what-a-page-says`: `CLAUDE.md`'s table of the layers changes by its writer, and no task reads it.
- `one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`: each task below names its own check.

The design departs from one accepted claim. `flumes-crates-take-bindgens-libclang-from-nixpkgs-through-one-list` gives the package, the gate and CI one libclang, nixpkgs' by `rustPlatform.bindgenHook`. With no Nix, the fast job's bindgen takes the runner's libclang: LLVM's on `ubuntu-latest`, Xcode's on `macos-latest`. The package and the devenv shell keep nixpkgs' libclang through `nix/packages/native-build-inputs.nix`, so the gate and the package still build with the libclang that the tree pins. A new version of the decision, caused by `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`, says so (decision 7).

boom's and boomdrive's pages jobs make the same move in their changes. Their decisions, `booms-pages-job-takes-the-shells-bun-by-setup-bun-and-installs-no-nix` and `boomdrives-pages-job-takes-the-shells-bun-and-node-by-their-setup-actions-and-installs-no-nix`, are proposed. Each job takes its shell's pins by setup actions, and its own test holds the workflow's versions to `devenv.nix`'s. This design does the same for flume's checks.

The change touches no seam and no profile: it changes the repository's checks and its CI, and no code of flume's core or of a profile.

## Goals / Non-Goals

**Goals:**

- No job of `ci.yml` but `flake` installs Nix, takes a Nix cache or runs `nix` or `devenv`. `nix:test` fails a workflow where one does.
- The fast job still runs flume's own tests, every crate's checks and the root's checks that need no tool of the shell's, on Linux and macOS.
- Each version that the workflow names is held to `devenv.nix`'s by `nix:test`.

**Non-Goals:**

- No task's command, inputs or layer changes, and the gate does not change: `.config/sluice.toml` requires `#check-static` alone.
- The tasks tagged `devenv` do not get their tools in CI. They run on a host in the devenv shell, by hand, as the layer always runs, and the gate runs each of them tagged `check-static`.
- `.github/workflows/pages.yml` and `.github/workflows/release.yml` do not change. pages already installs no Nix, and release is one step of timber's action.
- `.prototools`, `.moon/toolchains.yml` and `rust-toolchain.toml` do not change, and the hosts' devenv shell gives what it gave.

## Decisions

### 1. The fast job takes proto's pins, Node.js and OpenSpec by setup actions

After the checkout, the fast job runs these steps:

1. `rustup toolchain install`, which installs the channel, components and profile that `rust-toolchain.toml` names. devenv's `flume:proto:install` task does the same before proto, so that proto finds the toolchain whole.
2. `moonrepo/setup-toolchain` with `auto-install: true`. It installs proto at the version `.moon/toolchains.yml` gives, which the action reads, then runs `proto install`, which installs `.prototools`' moon and Rust and puts them on the job's `PATH`.
3. `actions/setup-node` with `node-version` at `devenv.nix`'s `nodeVersion`.
4. `npm install --global @fission-ai/openspec@<openspecVersion>` at `devenv.nix`'s pin.

Each third-party action is pinned by its commit, with its release in a comment: `moonrepo/setup-toolchain@966619d7b96f9e64b8b672ae3e1f70dc3aeb6dfc # v0.6.5` and `actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0`, each the commit its release tag names, read on GitHub on 2026-12-16. `actions/checkout` and `actions/cache` stay as the workflow names them. The cache of `target` and cargo's registry stays as it is.

`devenv.nix` names `nodeVersion = "24.20.0"`, with a comment. It asserts the version against `pkgs.nodejs.version`, the Node.js that nixpkgs' OpenSpec runs under, as it asserts its other nixpkgs tools. So the shell's OpenSpec and CI's run under one Node.js.

The job then runs `sh try-again.sh moon run ':#check-fast' --query 'taskTag!=devenv'`. moon 2.6.1 reads a task's tags as `taskTag` in its query language: `moon query tasks "taskTag=check-fast && taskTag!=devenv"` gives the layer less the tagged tasks. The run goes through `try-again.sh` because cargo fetches weir's crates from GitHub.

Paths not taken:

- **Every tool of the shell from its own release in CI.** treefmt's configuration is a Nix module, and nix itself has no install without Nix, so some tasks would still need the shell. The rest would make a second list of about ten versions and digests. Each would need its own check, for a CI that the gate does not need.
- **The tagged tasks in the flake job's devenv shell.** The flake job may install Nix because it builds Nix packages. Running treefmt, Claude Code and the site there would make it a checks job that enters a shell Nix builds, which the claim breaks.
- **More tools in `.prototools`.** The hosts' shell would change with them, beyond this change's reach.
- **The runner's own Node.js.** Its version moves with GitHub's images, and OpenSpec 1.14.3 needs 20.19 or later.
- **The tasks listed in the workflow, or a tag on the tasks CI runs.** A list or a positive tag lets a new task fall out of CI unseen. With `devenv`, a new task runs in CI unless it is tagged. Where it needs the shell, CI fails and names it.

### 2. The tag `devenv` marks each task that needs the shell

Each check-fast task in Context's second group carries `devenv` in its `tags`, after its layer tags. A comment above it names the tool or variable that only the shell gives, unless an existing comment already names it. `check-layers.sh` also fails a task that carries `devenv` without `check-fast`, and names the task and its file. It reads a task's tags as it reads the layer tags today. The tag is no layer: `devenv` matches neither `check-(fast|tools|live)` nor `check-static`, so the existing counts do not change.

`.moon/workspace.yml`'s comment on the layers and `CLAUDE.md`'s table say that CI runs the fast layer on Linux and macOS, less the tasks tagged `devenv`.

### 3. The flake job keeps Nix and runs `nix:test` too

The flake job builds flume's package, so it keeps Nix, devenv's cache and devenv. Its step becomes `sh try-again.sh devenv shell -- moon run nix:build nix:test`. `nix:test` carries `devenv`, so the fast job no longer runs it. It is the case that holds this workflow, and the gate does not run it, so it runs here. It evaluates against no store and builds nothing.

Path not taken: **`nix build` with no devenv.** `nix:test` reads the flake's inputs from `FLUME_FLAKE_INPUTS`, which the shell gives.

### 4. The conventional job runs convco's own release at the hook's version

The job's environment names `CONVCO_VERSION: 0.6.3` and `CONVCO_SHA256: 9c9998df44cebdace0813d12297685261ff91497e742d7afbb57f147b4bd81ec`. That is the digest GitHub gives for `convco-ubuntu.zip` of convco's `v0.6.3` release, read on 2026-12-16. After the checkout, one step runs `sh try-again.sh curl --fail --silent --show-error --location` of `https://github.com/convco/convco/releases/download/v$CONVCO_VERSION/convco-ubuntu.zip` into `$RUNNER_TEMP`. curl's words for a refusal, `returned error: 429`, are among those that `try-again.sh` reads. The next step checks the archive with `sha256sum --check --strict` before it unpacks it. It then unpacks it, reads the newest `v*` tag as before, and runs the unpacked `convco check --ignore-reverts ${last:+"$last..HEAD"}`.

`devenv.nix` names `convcoVersion = "0.6.3"` and asserts it against `config.git-hooks.hooks.convco.package.version`, the convco that the commit-msg hook's `conventional` runs. A move of `devenv.lock` that moves convco fails the shell's evaluation, and the workflow moves with it.

Paths not taken:

- **`cargo install convco` at the version.** It builds convco and libgit2 at each run, and needs no digest only because crates.io checks the crate.
- **convco's newer release.** The hook and CI would hold a commit to two convcos.
- **git-cliff, which timber's publish runs, as the check.** It is not the rule the commit-msg hook holds a commit to.

### 5. `nix:test` holds the workflow's versions to `devenv.nix`'s

The workflow names each version as a literal: `node-version: 24.20.0`, `@fission-ai/openspec@1.14.3` and `CONVCO_VERSION: 0.6.3`. `nix/tests/workflow.nix` reads `devenv.nix`'s text and gives a function over the workflow's and `devenv.nix`'s texts. The function returns one line for each of Node.js, OpenSpec and convco whose version in the workflow differs from `devenv.nix`'s, naming the tool and the two versions. One case runs the function on the tree's texts and expects nothing. Another runs it on copies with each version changed, made by `builtins.replaceStrings`, and expects each tool and both versions named. `nix:test`'s inputs already hold `/devenv.nix` and `/.github/workflows/**/*`.

Path not taken: **a step that reads `devenv.nix` at run time.** It keeps one pin, but convco's digest belongs beside the version it is the digest of. The workflow reads plainly with its versions written, as boom's and boomdrive's pages jobs read.

### 6. `nix:test` holds that only the flake job installs Nix

`workflow.nix` gives a function over the workflow's text. It returns each job but `flake` that has a line, its comments left out, naming `cachix/` or `install-nix`, or running `nix` or `devenv` as a command. A command is the first word of a `run:` value or of a block's line, or the word after `;`, `&&`, `||`, `|`, `(` or `sh try-again.sh`. One case runs it on the tree's workflow and expects no job. Another runs it on a copy whose job `fast` takes `cachix/install-nix-action` and runs `devenv shell`, and expects `fast`. The existing cases change to the new steps: the flake job's step, the conventional job's download, checksum and convco, and the fast job's steps. Each step that downloads from GitHub runs through `try-again.sh`, and the job names stay `fast`, `flake` and `conventional`.

### 7. The decision goes to Boom

This design makes one decision for flume: `flumes-fast-job-takes-protos-pins-and-openspec-and-installs-no-nix`. It is a decision bound to flume, caused by `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages`, with the sources `a-pool-names-the-setup-of-its-machines` and `tools-at-their-pinned-versions`. It is proposed with this change and waits on a person's accept.

A new version of `flumes-crates-take-bindgens-libclang-from-nixpkgs-through-one-list` names the same cause. It keeps nixpkgs' libclang for the package and the devenv shell, and says that CI's fast job, which installs no Nix, takes the runner's. One accept of the cause takes both versions.

## Risks / Trade-offs

- [CI no longer runs the 21 tasks tagged `devenv` on Linux and macOS] → Each runs on a host in the devenv shell by hand, and the gate runs the ten of them tagged `check-static` on every landing. A Linux-only fault in Claude Code's hooks, the herdr plugin's lint, the site's build or the flake's evaluation shows later than it did.
- [The fast job's bindgen takes the runner's libclang, which the tree does not pin] → bindgen writes libsqlite3-sys's bindings from SQLite's header, which the crate pins, and only CI's build of the crates reads them. `ubuntu-latest` carries LLVM and `macos-latest` Xcode's clang, which clang-sys finds. Where it finds none, the crates' tasks fail and name libclang.
- [convco's Linux build needs a library that `ubuntu-latest` lacks] → The conventional job fails at its first run, naming the library, and a commit's check waits for the hook's on a host.
- [The new workflow runs first on GitHub, after it lands] → The gate cannot run it, and `nix:test` holds only its text. The landing's push to main runs it. Where a job fails, a fix lands as its own change.
- [A new check-fast task needs the shell and carries no `devenv`] → The fast job fails, naming the task's missing tool, and the task takes the tag.
- [`node-version` or OpenSpec's version moves in one file] → `nix:test` names the tool and both versions.
- [setup-toolchain reads proto's version from `.moon/toolchains.yml`, and the shell takes `devenv.nix`'s] → Both pin 0.63.1. No check holds the two equal today, and this change adds none.

## Migration Plan

The landing's push to main runs the new workflow at once. To roll back, revert the landing's commit. The next push runs the old workflow, and the hosts' shell is unchanged either way.
