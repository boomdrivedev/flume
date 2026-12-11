# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The tests

- [x] 1.1 The unit test `a_pane_herdr_ran_its_own_shell_in_is_refused` in `crates/flume/src/profiles/terminal/herdr/mod.rs` holds the scenario "A refusal over herdr's answers". herdr's answers make the pane, answer its first output, and name `/bin/zsh` in its foreground. It fails before 2.1. Check: `devenv shell -- cargo test -p flume --lib a_pane_herdr_ran_its_own_shell_in_is_refused`.
- [x] 1.2 The tools test `a_shell_herdr_chose_is_refused_with_nothing_typed` in `crates/flume/tests/profiles/tools/terminal_herdr.rs` holds the scenarios "A shell herdr chose that asks a question as it starts" and "The same server in herdr's login mode". Its server's own `SHELL` prints a question, takes one key and writes it to a file, then runs `/bin/sh -i`. It fails before 2.1. Check: `sluice exec <base> -- devenv shell -- cargo test -p flume --features tools --test tools terminal_herdr::a_shell_herdr_chose_is_refused_with_nothing_typed`.

## 2. herdr

- [x] 2.1 `write_pane_shell` removes any `shell.ran` in the start's folder and writes a pane shell that makes it before it runs anything. herdr's open and run read it once the pane shows its first output. Where it is missing, they close the pane and refuse before `agent start` or `pane run`. The words name what `pane process-info` gives in the foreground and herdr's `[terminal] shell_mode = "login"` (design 1, 2). Check: as 1.1 and 1.2.
- [x] 2.2 The tools layer's herdr servers in `crates/flume/tests/profiles/tools/terminal_herdr.rs` run in herdr's login mode, under the set's configuration, except where a test names herdr's default mode. A walkthrough's herdr home in `crates/flume/tests/profiles/tools/walk.rs` holds the same configuration (design 3). Check: `sluice exec <base> -- devenv shell -- cargo test -p flume --features tools --test tools terminal_herdr::the_pane_keeps_flumes_path_under_herdrs_default_and_login_shell_modes`.
- [x] 2.3 The herdr profile's module documentation, and `write_pane_shell`'s, say that the pane shell marks its start and that a start without the mark is refused. Check: `sluice exec <base> -- moon run flume:lint`.

## 3. The spec

- [x] 3.1 The `terminal-profiles` delta adds "herdr types only into flume's pane shell". Check: `sluice exec <base> -- moon run root:changes`.
