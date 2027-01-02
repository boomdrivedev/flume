# the-gate Specification

## Purpose
The checks a change to flume is held to and how they run: treefmt, the
root project and each crate's and part's moon
project, the tools the tree pins, the layers `check-fast`,
`check-openspec`, `check-tools` and `check-live` and the branches that require each, and the check that
each gate adds on the pool.

## Requirements

### Requirement: Every tracked file has a formatter or a named reason

treefmt SHALL fail on a tracked file no formatter claims and no exclude
names, every exclude SHALL carry a comment saying why, and the root
project's `format` task SHALL run treefmt over the tree in the check-fast
layer (core.21).

#### Scenario: A file of a new type

- **WHEN** `root:format` runs over a tree holding a tracked file of a type no formatter claims
- **THEN** it fails naming the file

### Requirement: A format check writes nothing in the checkout

`root:format` and `plugin-claude:format` SHALL run `treefmt --ci` in a
copy of the tracked files, as they are on the disk. Where treefmt would
change a file, the task SHALL fail, name the file and print the change,
and SHALL leave each file of the checkout as it found it
(`a-check-leaves-each-tracked-file-as-it-found-it`).

#### Scenario: A badly formatted file

- **WHEN** `root:format` runs over a tree holding a tracked file that treefmt would change
- **THEN** it fails and prints that file's name and the change, and `git status --porcelain` prints what it printed before

### Requirement: The tree's tools are the versions it pins

Every tool a gate task runs SHALL be the version `devenv.nix` or
`.prototools` pins, Claude Code, OpenSpec, herdr, sluice and git-cliff
among them. The devenv shell SHALL refuse to evaluate where
`devenv.lock`'s nixpkgs gives a tool at another version than the one
`devenv.nix` names for it (`tools-at-their-pinned-versions`).

#### Scenario: A lock that moves a tool

- **WHEN** `devenv.lock`'s nixpkgs gives git-cliff at another version than `devenv.nix` names
- **THEN** the shell fails to evaluate, naming git-cliff and the two versions

#### Scenario: proto is devenv.nix's

- **WHEN** `nix:test` reads the version of proto that `.moon/toolchains.yml` names, which moon reads, and the `version` of the proto that `devenv.nix` builds
- **THEN** the two are one version
- **AND** where `.moon/toolchains.yml` names another version, the case fails and names proto and the two versions

### Requirement: Three layers and the gate

Each check but `root:pins` SHALL carry one layer, `check-fast`, `check-openspec`,
`check-tools` or `check-live`, and each that reads only what a change declares, with no
key and no network, `check-static` beside it.
`.config/sluice.toml` SHALL require `#check-static` and
`#check-openspec` of every branch, `#check-fast` and `#check-tools` of
`main` alone, and no other tag
(`a-check-that-reads-only-a-changes-declaration-is-in-the-static-layer`;
core.21, core.22).

#### Scenario: A candidate's checks

- **WHEN** main's gate tests a candidate
- **THEN** it runs each task that carries `check-static`, `check-fast`, `check-tools` or `check-openspec` of the projects the candidate affects, and none that carries `check-live`

#### Scenario: A bolt's candidate

- **WHEN** a bolt's gate tests a candidate
- **THEN** it runs each task that carries `check-static` or `check-openspec` of the projects the candidate affects, and no task for carrying `check-fast` or `check-tools` alone

### Requirement: The tools layer runs the programs the tree pins

Each `check-tools` task SHALL fail before its tests where a program that
it runs is not the one the devenv shell gives from the tree's pins, and
SHALL name the program (`tools-at-their-pinned-versions`). Its inputs
SHALL hold each file of the tree that it reads, the pins among them, so
it runs again only where one of them changed.

#### Scenario: A program of the computer's own

- **WHEN** `tests/pinned.sh herdr` runs with another `herdr` first on `PATH`
- **THEN** it fails, naming `herdr`, the one found and the one the tree pins

#### Scenario: A change that the layer does not read

- **WHEN** main's gate tests a candidate that changes the site alone
- **THEN** it runs no `check-tools` task again

### Requirement: The live walkthroughs pass under the pinned Claude Code

The `check-live` layer's walkthroughs SHALL carry a fix and a change from their launch to their landing with the pinned Claude Code under herdr, signed in by a test account's token, SHALL leave a stage whose pane goes quiet with no deliverable not ended (39, S3), and SHALL post one notice to a session flume started on a host with no setting of its own and read it back, no approval asked and its input left as typed (214); the operator runs them by hand, outside `sluice exec`.

#### Scenario: The operator's run

- **WHEN** the operator runs `moon run flume:live` from the devenv shell with a test account's token
- **THEN** both walkthroughs land, and the quiet stage with no deliverable is not ended

#### Scenario: A role's session takes a batch with words half typed

- **WHEN** the live walkthrough `a_notice_reaches_the_pinned_claude_code_and_asks_no_approval` wakes the standing role `w/ops` under a scratch configuration home whose settings name nothing of an inbox, types words into its talk's pane without submitting them, and gives `w/ops` two messages each asking for one word
- **THEN** the talk's transcript holds one notice from another session, its pane asks for no approval, the talk reads both messages with `flume inbox` and answers each word, the pane's input still holds the words typed, and status gives both messages confirmed (54, 214, C.4)

### Requirement: A live walkthrough has a real agent answer a send back

The `check-live` layer SHALL have the pinned Claude Code propose one rule to the pinned boom over a scratch store, and a test member send it back with a note and accept the next version. It SHALL fail at once where flume's part is wrong, whatever the agent wrote. Where the agent did something else than asked, it SHALL try again on a fresh place, three places at most, and then fail saying that nothing was shown (`a-stage-that-proposes-waits-on-the-persons-round-in-boom`).

#### Scenario: A rule sent back with a note

- **WHEN** the live walkthrough `a_send_back_wakes_claude_code_which_proposes_the_next_version` has the agent propose a rule, and ada sends it back with a note and accepts the next version
- **THEN** status says that the place waits on the person with each version alone, the same session wakes with the note once in its prompt, the next version names the one before it or the note on it, and the accept ends the place, its caller told of each end once and asked nothing

#### Scenario: An agent that does something else

- **WHEN** the agent proposes nothing in its time, proposes another claim or several, asks a question or withdraws its version
- **THEN** the place is dropped and another is tried, and a version that waits in boom while status gives no wait on it fails the walkthrough instead

### Requirement: The flake is a project of its own

The flake SHALL be the moon project `nix`, at `nix/`, listed in
`.moon/workspace.yml` with `language: 'nix'`. Its `format`, `lint`,
`typecheck` and `test` tasks SHALL be in the check-fast layer. Its
`build` task SHALL be in no layer and no gate, with a comment above it
saying that it runs by hand (core.21).

#### Scenario: The build task's layer

- **WHEN** `moon run :#check-fast` runs
- **THEN** it runs the `nix` project's `format`, `lint`, `typecheck` and `test`, and not its `build`

### Requirement: The flake's checks need neither the network nor the daemon

`nix:typecheck` and `nix:test` SHALL evaluate `nix/tests` offline,
read-only and against a dummy store, from the inputs `devenv.nix`
fetches outside the sandbox and gives as `FLUME_FLAKE_INPUTS`, and
SHALL refuse to run where those are not given.

#### Scenario: The checks in the gate's sandbox

- **WHEN** `nix:typecheck` and `nix:test` run under `sluice exec`, in the gate's sandbox
- **THEN** each evaluates and reports `nix: <check>: every case holds`, having written nothing to any store

#### Scenario: No inputs given

- **WHEN** `nix:test`'s script cases run `nix/check.sh test` with `FLUME_FLAKE_INPUTS` unset
- **THEN** it exits non-zero saying the devenv shell sets it

### Requirement: The flake's tools are the versions the tree pins

nix, nixfmt, statix and deadnix SHALL be the versions `devenv.nix`
names, and the devenv shell SHALL refuse to evaluate where
`devenv.lock`'s nixpkgs gives one at another version
(`tools-at-their-pinned-versions`).

#### Scenario: A lock that moves a nix tool

- **WHEN** `devenv.lock`'s nixpkgs gives nixfmt at another version than `devenv.nix` names
- **THEN** the shell fails to evaluate, naming nixfmt and the two versions

### Requirement: The site installs its packages with no network

`site:install` SHALL install `site/bun.lock`'s packages offline, from
bun's cache as `site/packages.nix` builds it from the integrity the lock
gives each package, which `devenv.nix` builds outside the sandbox and
gives as `FLUME_SITE_PACKAGES`, and SHALL refuse to run where that is
not given (record 0059).

#### Scenario: The install in the gate's sandbox

- **WHEN** `site:install` runs under `sluice exec`, in the gate's sandbox, whose network reaches localhost alone
- **THEN** bun installs every package the lock names for the host from the cache, asking no registry

#### Scenario: No packages given

- **WHEN** `sh scripts/install.sh` runs in `site/` with `FLUME_SITE_PACKAGES` unset
- **THEN** it exits non-zero saying the devenv shell sets it

### Requirement: The site's install reads nothing of the host user's home

`site:install` SHALL run bun with a home of its own in the install's
scratch folder and with no registry set, so bun reads no configuration
of the host user's
(`a-site-installs-its-packages-with-no-network-from-its-lockfile`).

#### Scenario: The host user's configuration names another registry

- **WHEN** `site:install` runs where the host user's `~/.npmrc` names a registry other than npm's
- **THEN** bun reads none of it and installs every package from the cache, whose folders are named as npm's registry's

### Requirement: Every gate builds the site's archive on the pool

`.config/sluice.toml` SHALL require `site:release` of `main` and of
`bolt/*` on `linux-x64` alone, which the pool `forge` runs by
`.github/workflows/sluice.yml`
(`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`).
`site:release` SHALL install the packages `site/bun.lock` locks for the
build, frozen, with the pool's network, build the site, and pack
`dist/` as `site/flume-site.tar.gz`, the output of timber's component `site`
(`a-site-is-a-component-that-timber-publishes-and-applies`).

#### Scenario: A candidate of main or of a bolt that changes the site

- **WHEN** main's gate or a bolt's, requiring `site:release`, tests a candidate whose change touches `site/`
- **THEN** sluice dispatches `site:release` to the pool's `linux-x64`, the build checks every internal link, the checks job's timber push step sends the archive's cache entry to timber's store, and the pool's signed verdict of it counts for the landing

### Requirement: No gate asks for a build on GitHub while its jobs can't start

From 28 December 2026, while GitHub's jobs can't fetch moon's plugins at
their old address, the `required` lists of `main` and of `bolt/*` SHALL
hold `site:release` as a comment alone, until a sluice that gives the new
address runs in those jobs.

#### Scenario: A candidate that changes the site while GitHub's jobs can't start

- **WHEN** main's gate or a bolt's tests a candidate whose change touches `site/`
- **THEN** sluice dispatches nothing to the pool `forge`, and the checks that the hosts run decide the landing

### Requirement: Cheap checks run on the hosts and the pool's on proto

`.config/sluice.toml`'s `[place]` SHALL run `#check-static`,
`#check-fast`, `#check-tools` and `#check-openspec` on the hosts, and `site:release` in the pool
`forge` alone, as the person ruled on 2026-12-20: "Cheap on the host;
Linux and heavy tests on GitHub's pool"
(`a-policy-lists-where-a-check-may-run`). `forge` SHALL name the setup
`proto` alone (`a-pool-names-the-setup-of-its-machines`).

#### Scenario: Where a candidate's checks run

- **WHEN** main's gate or a bolt's tests a candidate
- **THEN** the hosts run `#check-static`, `#check-openspec` and, for main, `#check-fast` and `#check-tools`, and the pool `forge`, set up by proto, runs `site:release` where the gate requires it

### Requirement: The gate checks the commits' messages with git-cliff

`root:commits`, tagged `check-static` beside `check-fast`, SHALL run
git-cliff under `cliff.toml`, whose `require_conventional` is set, over
each commit since the newest `v*` tag that `HEAD` reaches, and SHALL
fail where one is not conventional. A parser of `cliff.toml` SHALL skip
a merge commit and a commit `git revert` wrote, its first line starting
`Revert "`. No git hook SHALL check a commit.

#### Scenario: The commits as they land

- **WHEN** `root:commits` runs over a tree whose commits since that tag are conventional, merges or reverts
- **THEN** it passes and writes nothing

#### Scenario: A commit that is not conventional

- **WHEN** a commit since that tag says `fixed it` with no type
- **THEN** `root:commits` fails, and git-cliff names the commit

### Requirement: The root project checks what spans the tree and reads no Markdown

The root project SHALL hold one check-fast task per check that spans
the tree, `format`, `commits` and `marketplace` (the marketplace manifest
and each plugin it lists) among them, and `openspec`, tagged
`check-openspec`, for the specs and the open changes; no task SHALL read
a Markdown file for its words or its form, a record's number among them
(core.21; record 0074).

#### Scenario: An open change that does not validate

- **WHEN** `root:openspec` runs over an open change whose requirement has no scenario
- **THEN** it fails naming the change and the requirement

### Requirement: A license off the list passes for one named crate alone

Where `deny.toml` allows a license that is not on its list, it SHALL allow it for one crate by its name, with the reason beside it, and `root:lint` SHALL fail any other crate under that license. A crate whose manifest names no license SHALL pass only where `deny.toml` names the crate, its license and the license file that says so (`a-license-check-passes-a-license-off-its-list-only-for-a-dependency-it-names`).

#### Scenario: A second crate under an excepted license

- **WHEN** `deny.toml` allows MPL-2.0 for `uluru` alone, and `root:lint` runs over a workspace that takes a second crate under MPL-2.0 alone
- **THEN** cargo-deny passes `uluru` and fails naming the second crate

#### Scenario: A crate that names no license in its manifest

- **WHEN** `root:lint` runs over the tree, whose `livestore` crate names no license and is clarified to Apache-2.0 by its repository's `LICENSE`
- **THEN** cargo-deny passes it as Apache-2.0

### Requirement: Main holds no commit that a producer's main lacks

`root:pins` SHALL run `headwater check` over `.config/headwater.toml`,
which names `main` for each repository of the family that a lock of
Cargo, devenv or the flake records, and `rust-write-cost-for-pins` for
`livestore-contrib`. The task SHALL carry no layer. `main` alone SHALL
require it, by its name, and `main`'s list SHALL hold it as a comment
until the gate can reach GitHub
(`each-pin-on-main-is-on-its-dependency-channel`).

#### Scenario: A commit of another repository's bolt

- **WHEN** `root:pins` runs over a tree whose `Cargo.lock` names a commit of weir that weir's `main` lacks
- **THEN** it fails naming the crate, the commit and the branch

#### Scenario: A bolt takes such a commit

- **WHEN** a bolt's gate tests a candidate that takes a commit of weir's bolt
- **THEN** it runs no `root:pins`

### Requirement: The pins' check reads every lock and names every producer

`root:pins-declared`, tagged `check-static` beside `check-fast`, SHALL
fail naming each repository of `boomdrivedev` that `Cargo.lock`,
`devenv.lock` or `flake.lock` records and `.config/headwater.toml` does
not name. It SHALL fail naming each tracked lock, manifest or workflow
that is no input of `root:pins`. It SHALL ask nothing outside the tree.

#### Scenario: A repository with no branch

- **WHEN** `root:pins-declared` runs over a tree whose `.config/headwater.toml` does not name weir
- **THEN** it fails naming weir and `Cargo.lock`

#### Scenario: A lock that is no input

- **WHEN** `root:pins-declared` runs over a tree whose `root:pins` leaves out `Cargo.lock`
- **THEN** it fails naming `Cargo.lock`

### Requirement: check-openspec checks the specs and the open changes

`root:openspec`, tagged `check-openspec`, SHALL run plugin-openspec's
program `check-openspec`, which `devenv.yaml` pins at a version, with the
`openspec` that `devenv.nix` pins. The repository SHALL keep no script,
case or task of its own for what the program checks
(`the-specs-check-is-one-plugins-check-that-sluice-runs`,
`the-open-changes-check-is-one-plugins-check-that-sluice-runs`).

#### Scenario: An open change that would not archive

- **WHEN** `root:openspec` runs over an open change that adds a requirement its spec already holds
- **THEN** it fails naming the change, with OpenSpec's words, and writes nothing in the tree

### Requirement: The tools layer runs its tests all at once

The `flume:tools` task SHALL run its tests as many at once as libtest
takes on the host, never the share of the host's cores a sluice run is
handed, since its tests wait on the pinned tools' sessions and the
stand-in rather than on a processor; every other task SHALL keep that
share for its builds and tests (core.21).

#### Scenario: A gate run on a host that hands each run two cores

- **WHEN** sluice runs `flume:tools` with `SLUICE_JOBS` set to 2
- **THEN** cargo builds with two jobs and libtest runs the tests with no `RUST_TEST_THREADS`, as many at once as the host has processors

### Requirement: A gate's tasks build in one target folder

No task that a gate requires SHALL set a `CARGO_TARGET_DIR`, so a gate
compiles each crate once. Where two tasks of a gate build one program,
the one SHALL depend on the other by moon's `deps`, so no build writes a
program while another task starts it (core.21).

#### Scenario: The plugin's hooks run flume's binary

- **WHEN** a gate tests a candidate that changes the Claude Code plugin or a crate
- **THEN** `flume:test` runs `plugins/claude/tests/hooks.sh` over the binary that it built, and no other task of the gate builds that binary

#### Scenario: The generated Rust and its crate's tests

- **WHEN** a gate runs `events:schema-generated` and `events:test`, which both build the example `schema-generated`
- **THEN** `events:test` starts once `events:schema-generated` has passed, and so for `host-socket`

### Requirement: The gate counts the calls to a remote

The tasks `conformance:test` and `flume:test`, tagged `check-fast`,
SHALL run the count of the calls to a remote under load among their
crate's tests, over the fakes on the fake host's clock and over real git
with an `origin` that counts each `upload-pack`. The count SHALL hold the reads, which ask the
host's fetcher nothing, and the acts, each of which asks it once
(`a-host-fetches-only-for-an-act-even-under-load`).

#### Scenario: The counts in the gate

- **WHEN** `moon run :#check-fast` runs
- **THEN** it runs `conformance:test` and `flume:test`, and the count of each passes: the reads with a count of 0, each act with one ask of the fetcher, the sluice fetcher with no call to `origin`, and the git fetcher with one call for the launches within one floor

### Requirement: The gate fences the files that run git's calls to a remote

The task `root:fence`, tagged `check-static` beside `check-fast`, SHALL
prove each rule of `.config/ast-grep/rules/git-remote-calls.yml` by its
cases, then fail, naming the file and the line, where a file the rules
do not list runs git's `fetch`, `ls-remote`, `pull` or `remote update`.
The rules SHALL list `crates/flume/src/git.rs` and
`crates/flume/tests/common/mod.rs` alone
(`a-host-fetches-only-for-an-act-even-under-load`).

#### Scenario: The tree as it is

- **WHEN** `root:fence` runs over the tree
- **THEN** each rule's cases pass, and the scan finds no call outside the files the rules list

#### Scenario: A call outside the fence

- **WHEN** a Rust file outside the list builds git's arguments as `["fetch", "origin"]`, or a shell script runs `git -C x pull`
- **THEN** `root:fence` fails, naming each file and line

#### Scenario: A rule with no case

- **WHEN** a rule has no cases, or a case names no rule
- **THEN** `root:fence` fails, naming the rules and the rules whose cases passed

### Requirement: Each test's git reaches only the remotes the tests make

Every git a test runs, flume's own among them, SHALL read the fence of
`tests/git-fence.gitconfig` as its global configuration: it SHALL reach
a repository under the tests' folder, by its path or by `file://`, and a
server on the loopback, and SHALL fail before it reaches any other
remote. The Rust tests' folder SHALL be the system's temporary folder,
and a shell test's its own scratch folder
(`a-host-fetches-only-for-an-act-even-under-load`).

#### Scenario: A remote the test made

- **WHEN** a test's git lists a bare repository the test made, by its path and by `file://`
- **THEN** it reaches it

#### Scenario: A remote no test made

- **WHEN** a test's git lists GitHub by https and by ssh, an http address off the loopback, this checkout by its path and by `file://`, or a path that climbs with `..`
- **THEN** git refuses each, naming a transport not allowed
- **AND** flume's own fetch of GitHub, run in the test's process, is refused alike

### Requirement: A task that needs the devenv shell carries devenv

Each check-fast task that runs a tool, or reads a variable, that only
the devenv shell gives SHALL carry the tag `devenv` beside `check-fast`,
so it is known to run in a host's devenv shell and on no pool set up by
proto alone.

#### Scenario: The devenv tag

- **WHEN** `moon run :#devenv` runs in the devenv shell
- **THEN** each task it runs carries `check-fast` too

### Requirement: The gate refuses a schema file of flume's own

`root:fence` SHALL fail, naming the file and the line, where a tracked JSON file holds the key `x-permission`, which weir requires of each event's and each message's file, whatever the file's name or folder. So no schema of a store or of a socket stands in flume's repository (`a-tool-builds-each-schema-only-from-its-pinned-set`).

#### Scenario: An event's file added

- **WHEN** a JSON file that holds the key `x-permission` stands anywhere in the tree and `root:fence` runs
- **THEN** it fails, naming that file and line and the pinned set that flume builds from

#### Scenario: The rule's cases

- **WHEN** `root:fence` runs the cases of the rule `own-schema`
- **THEN** an object with the key `x-permission` is refused whatever its value, and JSON that holds the words as a value or in a list alone is not
