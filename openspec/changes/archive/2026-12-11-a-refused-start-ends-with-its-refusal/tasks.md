# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The tests

- [x] 1.1 The conformance scenario "start: a start the terminal refuses is never begun at once, its end the terminal's words, no prompt sent" in `crates/flume-conformance/src/engine/starts.rs` holds the `stage-runs` scenario "A start the terminal refuses". It fails before 2.1. Check: `devenv shell -- cargo test -p flume-conformance --test engine`.
- [x] 1.2 The unit test `a_pane_herdr_ran_its_own_shell_in_is_refused` and the tools test `a_shell_herdr_chose_is_refused_with_nothing_typed` read `herdr server reload-config` in the refusal's words. Each fails before 2.2. Check: `devenv shell -- cargo test -p flume --lib a_pane_herdr_ran_its_own_shell_in_is_refused`, and `sluice exec <base> -- cargo test -p flume --features tools --test tools terminal_herdr::a_shell_herdr_chose_is_refused_with_nothing_typed`.

## 2. The refusal

- [x] 2.1 `not_opened` in `crates/flume-core/src/start.rs` writes the failure's words as the stage's end, in the write that reads the stage never begun (design 1). Check: as 1.1.
- [x] 2.2 herdr's refusal in `crates/flume/src/profiles/terminal/herdr/mod.rs` says that herdr ran its own shell, not flume's pane shell, so flume typed nothing, and names `[terminal] shell_mode = "login"` and `herdr server reload-config` (design 2). Check: as 1.2.

## 3. The spec

- [x] 3.1 The `stage-runs` delta adds "A start the terminal refuses ends with the refusal", and the `terminal-profiles` delta names the reload in "herdr types only into flume's pane shell". Check: `sluice exec <base> -- moon run root:changes`.
