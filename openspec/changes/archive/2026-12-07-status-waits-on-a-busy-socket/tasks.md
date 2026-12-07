# Tasks

The group is a heading for reading. Each task names the narrowest check
that shows it done, run as written.

## 1. The client

- [x] 1.1 `ask_at` goes through `Asking`, whose socket does not block: a read or a write that would block waits in `poll` until the socket is ready, at most `WITHIN` for each line; past the bound it refuses naming it, and any other error of the socket refuses with that error. Check: `sluice exec main -- moon run flume:lint`.
- [x] 1.2 The unit tests `a_busy_flume_host_gives_its_whole_answer`, `an_answer_in_parts_is_read_whole`, `no_answer_within_the_bound_is_refused_naming_it`, `a_host_that_takes_no_ask_within_the_bound_is_refused_naming_it` and `a_socket_that_fails_is_refused_with_its_error` pass. Check: `sluice exec main -- moon run flume:test`.

## 2. The spec

- [x] 2.1 The change's delta validates and archives cleanly. Check: `sluice exec main -- moon run root:changes`.
