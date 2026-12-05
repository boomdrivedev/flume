# Tasks

Each task names the narrowest check that shows it done.

## 1. The attachments

- [x] 1.1 In `crates/flume/src/host/attach.rs`, `Accounts::attaching` gives the `host.toml` that attaches a drive's store and the backend it gives, read once, and `Accounts::attached` gives its file as before. Check: `devenv shell -- cargo test -p flume --lib a_drives_store_takes_the_first_accounts_host_toml_that_names_it`.

## 2. The lead

- [x] 2.1 In `crates/flume/src/profiles/drive/livestore.rs`, the open store shuts and returns once its locks are free. In `crates/flume/src/resident.rs`, the lead keeps the `host.toml` each store opened with, and at each run and each ask that names a drive opens a store again where the files give it another file or another backend, its events kept; a store whose file and backend are unchanged stays as it is. Check: `devenv shell -- cargo test -p flume --lib a_drives_sync_follows_its_host_toml_with_no_restart`.
- [x] 2.2 The lead's other tests hold as before: the stores at the start, a store that does not open, an attach while flume host runs, and a move in an attached drive's store. Check: `devenv shell -- cargo test -p flume --lib resident::tests::`.

## 3. The site

- [x] 3.1 The references to flume host and to flume's stores say that a drive's sync follows the accounts' `host.toml` files at each run and each ask that names the drive, with no restart. Check: `sluice exec <base> -- moon run site:build`.
