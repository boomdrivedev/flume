# Proposal

## Why

`a-host-fetches-only-for-an-act-even-under-load` asks each tool's `check-static` to check the fence: it lists the modules of the tool that run git's `fetch`, `ls-remote`, `pull` or `remote update`, and it fails where any other file runs one. Each test's git reaches only the remotes that the test makes. sluice holds both: `root:fence`, an ast-grep scan of the rules in `.config/ast-grep/rules/git-remote-calls.yml`, and `tests/git-fence.gitconfig`, the global git configuration of every git its tests run. flume holds neither. Its gate runs no scan of where git's calls to a remote stand, and its tests' git reads no global configuration, or the user's: the lib's unit tests run flume's own fetch with the user's global git configuration, credential helpers among it.

## What Changes

- **The fence of flume's calls to a remote.** `root:fence`, tagged `check-static` beside `check-fast`, runs `check-fence.sh`: it proves each rule of `.config/ast-grep/rules/git-remote-calls.yml` by its cases, then scans the tree as git holds it. The rules are sluice's, one for each language the tree holds code in. Rust's lists `crates/flume/src/git.rs`, flume's one way to a remote, and `crates/flume/tests/common/mod.rs`, the tests' one way to a remote the test made. No other rule lists a file. `check-layers.sh` takes a task named `fence` as a gate task. `devenv.nix` pins ast-grep 0.45.1, sluice's pin, and `root:toolchain` checks it.
- **The tests' calls go through common.** The tests that fetched or listed a remote they made call `common::fetch`, `Repository::fetch`, `common::ls_remote` or `common::on_remote`. The guard's case of a line it does not refuse names no fetch. `check-hooks.sh` sends the checkout's head into its scratch clone rather than fetching the checkout from it.
- **Each test's git is fenced.** `tests/git-fence.gitconfig` is sluice's fence. `crates/flume/tests/common/git_fence.rs` writes it, with the system's temporary folder rewritten to itself, as the global configuration of the integration tests' process and of each git the lib's unit tests run, flume's own among them. `tests/git-fence.sh` writes it for a shell test's folder, and `check-hooks.sh` and `plugins/claude/tests/hooks.sh` name it to git. `a_tests_git_reaches_only_the_remotes_the_tests_make` proves it against real git.

## Capabilities

### New Capabilities

### Modified Capabilities

- `the-gate`: the fence of the files that run git's calls to a remote in every branch's gate, and the fence of each test's git.

## Impact

- `.config/sgconfig.yml`, `.config/ast-grep/`, `check-fence.sh`, `moon.yml`'s `fence`: the scan.
- `check-layers.sh`, `check-toolchain.sh`, `devenv.nix`, `.moon/workspace.yml`'s and `.config/sluice.toml`'s comments, and `CLAUDE.md`'s table: the gate task `fence` and its pinned ast-grep.
- `tests/git-fence.gitconfig`, `tests/git-fence.sh`, `crates/flume/tests/common/git_fence.rs`, `crates/flume/tests/common/mod.rs`, `crates/flume/src/lib.rs`, `crates/flume/src/git.rs`, `crates/flume/src/version.rs`, `crates/flume/src/profiles/change/openspec/mod.rs`, `check-hooks.sh`, `plugins/claude/tests/hooks.sh`: the fence of each test's git, and each task that reads it takes it as an input.
- No behaviour of flume's binary changes.
