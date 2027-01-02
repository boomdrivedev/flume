# Contributing to flume

flume takes changes from anyone, as pull requests on
[boomdrivedev/flume](https://github.com/boomdrivedev/flume). The README's
"This repository" section says how to run flume's checks.

## The tests with the real programs

The layers `check-contract` and `check-e2e` run flume against the real
programs it drives: sluice, herdr, Rex, boom, Claude Code and Codex.

- **When they run.** No landing waits for them, on a bolt, a branch
  `bolt/<name>`, or on `main`. The preset that `.config/policy.toml`
  extends asks for them before stable. Run them by hand where you change
  a profile or move a program's pin.
- **How to run them.** In the devenv shell, which gives each program:

  ```sh
  devenv shell -- moon run :#check-contract :#check-e2e
  devenv shell -- moon run flume:tools   # the profiles and the walkthroughs alone
  ```

- **Which versions they run.** Those that `devenv.nix`, `devenv.yaml` and
  `devenv.lock` pin. Where `PATH` gives another copy of a program,
  the task fails and names it. To test a new version, move its pin.

They need no account and no key.

## A commit of another repository

[docs/taking-a-commit-of-weir.md](docs/taking-a-commit-of-weir.md) says how
a bolt takes a commit that another repository's bolt has just built, and
what tells that the commit is on that repository's `main`.

## License

flume is licensed under either of the Apache License, Version 2.0
([LICENSE-APACHE](LICENSE-APACHE)), or the MIT license
([LICENSE-MIT](LICENSE-MIT)), at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in flume by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms
or conditions. You keep the copyright in your contribution, and you sign
no agreement.

## Sign off each commit

Each commit of a contribution carries a `Signed-off-by:` line with its
author's name and email. With the line, the author certifies the
Developer Certificate of Origin 1.1, below. `git commit -s` writes it:

```sh
git commit -s -m "fix(flume): say why a launch is refused"
```

To sign off a commit that has no line, run `git commit --amend -s` for
the last commit, or `git rebase --signoff main` for each commit of a
branch.

## Developer Certificate of Origin 1.1

```text
Developer Certificate of Origin
Version 1.1

Copyright (C) 2004, 2006 The Linux Foundation and its contributors.

Everyone is permitted to copy and distribute verbatim copies of this
license document, but changing it is not allowed.


Developer's Certificate of Origin 1.1

By making a contribution to this project, I certify that:

(a) The contribution was created in whole or in part by me and I
    have the right to submit it under the open source license
    indicated in the file; or

(b) The contribution is based upon previous work that, to the best
    of my knowledge, is covered under an appropriate open source
    license and I have the right under that license to submit that
    work with modifications, whether created in whole or in part
    by me, under the same open source license (unless I am
    permitted to submit under a different license), as indicated
    in the file; or

(c) The contribution was provided directly to me by some other
    person who certified (a), (b) or (c) and I have not modified
    it.

(d) I understand and agree that this project and the contribution
    are public and that a record of the contribution (including all
    personal information I submit with it, including my sign-off) is
    maintained indefinitely and may be redistributed consistent with
    this project or the open source license(s) involved.
```
