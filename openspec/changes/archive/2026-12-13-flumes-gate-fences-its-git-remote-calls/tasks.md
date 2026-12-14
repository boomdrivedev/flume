# Tasks

Each task names the narrowest check that shows it done, run as written. `<base>` is the branch that the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The specs

- [x] 1.1 The delta spec of `the-gate` holds each requirement within OpenSpec's bound as the archive writes it. Check: `sluice exec <base> -- moon run root:changes`.

## 2. The fence of the files that run git's calls to a remote

- [x] 2.1 `devenv.nix` pins ast-grep 0.45.1, and `root:toolchain` checks it (design 6). Check: `sluice exec <base> -- moon run root:toolchain`.
- [x] 2.2 `.config/sgconfig.yml`, `.config/ast-grep/rules/git-remote-calls.yml` and its cases, and `check-fence.sh` hold sluice's rules with flume's list (design 1). The tests' fetches and listings go through `tests/common/mod.rs`, the guard's case names no fetch, and `check-hooks.sh` sends the checkout's head into its clone (design 2). Check: `sluice exec <base> -- sh check-fence.sh`.
- [x] 2.3 `root:fence` runs `check-fence.sh`, tagged `check-static` beside `check-fast`; `check-layers.sh` takes `fence` as a gate task; `.moon/workspace.yml`'s and `.config/sluice.toml`'s comments and `CLAUDE.md`'s table name it (design 3). Check: `sluice exec <base> -- moon run root:fence root:layers`.

## 3. The fence of each test's git

- [x] 3.1 `tests/git-fence.gitconfig` and `tests/git-fence.sh` are sluice's fence; `crates/flume/tests/common/git_fence.rs` writes it for each test process, `common::isolate` and `common::git_isolated` name it, and the lib's unit tests name it on each git they start (design 4, 5). `a_tests_git_reaches_only_the_remotes_the_tests_make` in `crates/flume/tests/scratch.rs` holds the scenarios "A remote the test made" and "A remote no test made". Check: `sluice exec <base> -- moon run flume:test-files -- --test scratch`.
- [x] 3.2 `check-hooks.sh` and `plugins/claude/tests/hooks.sh` name the fence to git, and their tasks take its files as inputs (design 5). Check: `sluice exec <base> -- moon run root:hooks plugin-claude:test`.
