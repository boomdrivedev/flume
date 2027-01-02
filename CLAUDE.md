# flume

One launch, carried into one worktree of its own at
`$XDG_DATA_HOME/flume/places/<id>/<kind>--<name>`, `<id>` its
repository's, on `<prefix>/<name>` cut from the
base, and worked through its kind's stages. Each stage is a fresh agent
whose prompt is confirmed against its transcript; once its deliverable
exists and its agent is quiet, the next stage starts. The place is
tidied once the work lands or is dropped. It runs: a fix and a change
are carried through to their landing by the walkthroughs of the
`check-e2e` layer.

The design is in Boom: the claims that bind flume, which
`boom query --repository flume` gives, and the narratives that include
them. Where the site and Boom disagree, Boom wins.

## The family

**The family.** This tool works with the others of the Boomdrive
family: sluice (the merge queue), Flume (places and their agents),
Boomdrive (the runner), timber, weir and boom. Each tool's claims are
in Boom: `boom query --repository <tool>`. Before designing or fixing a
behavior here, look at how the related tools do the same thing, in
their code and their claims: readiness,
configuration, credentials, retries, what a place is. Where two tools do
one thing, reconcile them into one design with one owner the others call
or cite, and say so in the design. Never fix one tool alone when the
cause is that the tools differ.

## Structure

The drawing of the structure, in C4, is `structure/flume.c4`, over the shared part that the shell lays in `.structure/`.
A box or an arrow changes in the commit that changes its code, and `root:lint-structure` checks the drawing.

## Specs

**Specs.** A fix or a chore that changes what a spec under
`openspec/specs/` states edits that spec's text in the same commit as
the fix. It writes no OpenSpec change: no proposal, no design, no tasks
and no archive. An OpenSpec change stays the way a change, new behavior
designed as one, alters the specs: a proposal, a delta spec and tasks,
validated with `sluice exec <base> -- check-openspec` and archived with
`openspec archive`, so the spec reconciles. The person ruled so on
2026-12-18, after a timber fix wrote a whole OpenSpec change for a
version-rule fix: "It just seems ridiculous to write an OpenSpec change
for what amounts to one tiny config version fix".

## Rules

**Rules.** flume's rules and decisions are claims in Boom, and this
repository keeps none of its own. Before you change a file, read the
claims that bind it: `boom query --path flume:<file>`, or
`boom search <words>`. A design or a commit that relies on a claim
names it. One that departs from a claim names it and says why. A new
rule or decision that guides other work in its scope (the whole system,
a context or this repository) is proposed to Boom as a claim, with
`boom propose`, naming its provenance; what one change builds stays in
its OpenSpec change
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
A change to one is a new version of the claim
that covers it. The claim stays proposed until the person accepts it in
Boom. Where Boom and the narrative docs disagree, Boom wins.

## Builds are the scarce thing

When to run tests:

- Not after each edit. Finish a piece that can work, then test it once.
- Commit the piece, then run `sluice exec <branch>`, the branch your
  work lands on, and change nothing until it ends. It asks Moon for what
  your change affects, saves each pass, and the merge reuses it. A
  `moon run` by hand saves nothing, and the merge runs it again.
  On a branch that lands on a bolt, write the test and run none: the
  bolt's whole tests run on another computer before it goes to main.
- After a failure, run the failed test alone until it passes.
- Then submit.
- Start tests through Moon, not `cargo test`: a run past Moon reuses
  nothing and saves nothing. One test while you debug is the exception.

## Checks

Every tool runs through the shell, one command at a time:
`devenv shell -- <command>`; a build, a check or a test runs through
sluice instead, `sluice exec <base> -- <command>`, whose run has the
devenv shell's tools
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`). moon runs the checks
(`.moon/workspace.yml`). `.config/policy.toml` extends
the preset `boomdrive/prototype`
(`a-preset-is-a-policy-that-a-repository-extends`), and sluice's gates
(`.config/sluice.toml`) ask what it asks, for the projects a candidate
affects: `check-static` on every branch, and `check-unit` and
`check-subcutaneous` on main too. No merge waits for `check-contract` and
`check-e2e`, which the preset asks for before stable; `check-live` stays
out of every gate. The person, 2026-12-18: "Agents shouldn't
be running by hand. They need to be part of the merge sluice gate and
then they could run by hand using `sluice exec`".
The tasks placed on GitHub alone, here `site:release`, are off in main's
gate and a bolt's since 28 December 2026, since GitHub's jobs can't fetch
moon's plugins at their old address, until a Sluice that gives the new
address runs in those jobs.
Every test's git reads the fence of `tests/git-fence.gitconfig` as its global
configuration, so it reaches only the remotes the tests make. Each check
is tagged with its layer, which is what it touches
(`logic-is-tested-as-units-and-few-tests-run-the-binary`), and a task that
runs tests of two layers carries both tags:

| tag | what | who runs it |
|---|---|---|
| `check-static` | every check that reads files alone and runs none of flume, with no key and no network (`a-check-that-reads-only-a-changes-declaration-is-in-the-static-layer`): each project's format and lint (rustfmt and clippy, nixfmt, statix and deadnix, shellcheck, treefmt), the root's lint among them (cargo-deny's read of the license of each crate that the workspace's build resolves, against `deny.toml`), the typecheck of the flake (an evaluation against no store, which builds nothing), of the design models and of the Claude Code plugin, `events:schema-generated` and `host-socket:schema-generated` (weir's check that the generated Rust of flume-events and of flume-host-socket is what weir writes from the pinned copy of the published schemas that the devenv shell names, each of which runs no test and writes nothing), `root:fence` (ast-grep's scan, which fails where a file that `.config/ast-grep/rules/git-remote-calls.yml` does not list runs git's `fetch`, `ls-remote`, `pull` or `remote update`, or where a JSON file is a schema of flume's own, by its key `x-permission`), the root's reads of the declarations, `root:release`, `root:marketplace`, `root:commits` and `root:pins-declared` (`check-pins.sh`: each repository of the family that a lock records has its branch in `.config/headwater.toml`, and each lock and manifest is an input of `root:pins`), `root:lint-structure` (LikeC4's check of the drawing and its format), `plugin-claude:validate` and `plugin-herdr:manifest`, `nix:test` (the flake's evaluated cases against no store, and its scripts' cases), `site:build`, which checks the site's links, and `root:openspec`: plugin-openspec's program `check-openspec`, pinned in `devenv.yaml`, over the specs and each open change, validated as it would archive | every branch's gate |
| `check-unit` | each crate's `test`, and `root:release-cases`, the cases of the check of timber's policy and the three workflows | main's gate |
| `check-subcutaneous` | `core:test`, `conformance:test` (the engine's scenarios over the fakes, the count of the calls to a remote under load and the clause coverage among them) and `flume:test` (whole commands over the fakes, every profile over real git and files on scratch repositories, and the Claude Code plugin's hooks against the built binary), each of which carries `check-unit` too; `plugin-claude:test`, the plugin's modules over a stand-in host; `plugin-herdr:test`, its scripts against stand-in herdr and flume under sh and dash | main's gate |
| `check-contract` | `flume:tools`, the sluice, herdr, Rex, boom and Claude Code profiles against the pinned tools, where `tests/pinned.sh` fails it if a program is not the one the tree pins; `plugin-herdr:install`, the herdr plugin linked into the pinned herdr; `plugin-claude:engine-types`, the engine types against those the pinned Claude Code writes | no merge: the preset asks for it before stable |
| `check-e2e` | `flume:tools` too, for its walkthroughs with the stand-in for Claude Code (`crates/flume/tests/profiles/stand-in/`) | no merge: the preset asks for it before stable |
| `check-live` | the walkthroughs with the pinned Claude Code under herdr (`crates/flume/tests/profiles/live/`) | by hand in the devenv shell, outside sluice, `FLUME_LIVE_CLAUDE_CODE_OAUTH_TOKEN=<token> devenv shell -- moon run flume:live`, the token a test account's from `claude setup-token` |

A task tagged `devenv` beside its layer needs a tool or a variable only the
devenv shell gives. `check-fast`, `check-tools` and `check-openspec` stand
beside a layer only where `[place]` of `.config/sluice.toml` names them, which
keeps those tasks on the hosts; no gate asks for them.

`root:pins` stands in no layer: it runs `headwater check`, which asks GitHub
whether each commit that flume takes of another repository of the family is on
that repository's main (`each-pin-on-main-is-on-its-dependency-channel`). main's
gate alone asks for it, by its name, once that gate can reach GitHub; a bolt's
never does. `docs/taking-a-commit-of-weir.md` says how a bolt takes such a commit.

Run suites through sluice, so the agents on this host take turns under
its bound, against your place's base, `<base>` here: the branch your
place was cut from and your work lands on, since a session runs its
branch's checks. `sluice exec <base>` runs the gate's checks, which a
change's verify stage runs once and no task of a change runs
(`one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`);
while iterating, `sluice exec <base> -- moon run
<project>:<task>`, and the tests with the real programs by hand, `sluice exec <base> -- moon
run :#check-contract :#check-e2e`. A task line names the base the same way, `sluice exec <base>
-- moon run <project>:<task>`. The projects are those
`.moon/workspace.yml` lists:
`events`, `host-socket` (`flume-host-socket`, the Rust of the pinned schema of flume host's socket), `seams`, `core`, `fakes`, `conformance` and `flume` (the crates under
`crates/`), `plugin-claude` (`plugins/claude`), `plugin-herdr` (`plugins/herdr`), `nix` (the flake, `nix/`), `site` and `root`. A task's own check runs as the task
names it, and beside it a quick, narrow call, `cargo check` or one unit
test, runs through sluice as well, `sluice exec <base> -- cargo check`
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`).
`sluice exec <base> -- moon run :#check-static :#check-unit
:#check-subcutaneous` runs the checks of main's gate, `sluice exec <base> --
check-openspec` the check of the specs and the open changes,
`:#check-contract :#check-e2e` the tests with the real programs; `sluice exec <base> --
site-build` runs the site's build, `sluice exec <base> -- cargo clippy
--workspace --all-targets -- -D warnings` the workspace's clippy, and `sluice exec <base> -- moon run <crate>:test` one
crate's tests (`events`, `host-socket`, `seams`, `core`, `fakes`,
`conformance`, `flume`)
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`); `prose`
runs Vale over the pages and the README for their writers, which no
check runs (`no-task-reads-markdown`). A project's `test` always runs its whole suite
and takes no argument after `--`; some of a crate's tests run by its
`test-files`, which is never cached, as
`sluice exec <base> -- moon run flume:test-files -- --test end_to_end host::<test>`
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`). The site's own notes
are `site/README.md`.

## Workflows

**Workflows.** `.github/workflows` holds three files and no other, which
`root:release` holds (`every-merge-and-each-deploy-runs-one-timber-workflow`,
`sluice-runs-in-a-workflow-by-its-own-action`). `timber.yml`, which
`timber init actions` writes from `.config/timber.toml`, its `registry`
line alone written by hand, runs one job of one step, timber's action: at
each push of main it publishes the landing, a version of `flume`, a tag
`v<version>` and no archive, and of `site`, `site-v<version>` with
`flume-site.tar.gz`, and follows each into `beta`; at the cloud's dispatch it
applies an installation, flume's GitHub release or the site's Worker
`flume-site` at https://flume.boomdrive.dev. `sluice.yml` runs main's
gate's runs that no host takes, on the pool `forge` of
`.config/sluice.toml`, by sluice's action: `site:release` on linux-x64,
whose cache entry timber's push step sends to timber's store. Its one
sign job, one step of sluice's action, signs a dispatched run and a pull
request's head alike and holds no secret; the host that leads the branch
records the signed result (`the-leading-host-records-a-pools-signed-result`).
`sluice-pr.yml` runs a pull request's head on the pool's runner. `sluice
init actions --force` writes the two from `.config/sluice.toml`, whose
`action` under `[pools.forge]` names the version of sluice's action, and
keeps timber's push step. No workflow installs Nix, and no job runs a
check or builds the site by steps of its own: a check is a moon task the
gate requires.

## License

**License.** flume is licensed MIT OR Apache-2.0, of which each user
takes one, `LICENSE-MIT` and `LICENSE-APACHE`, and its copyright line
names MadSwan LLC; a contribution comes in under the same licenses with
a Developer Certificate of Origin sign-off on each commit, as
`CONTRIBUTING.md` says (`each-tool-is-licensed-mit-or-apache-2-0`,
`each-tools-copyright-line-names-madswan-llc`,
`a-contribution-comes-in-with-a-dco-sign-off`). `root:lint` reads the
license of each crate of the workspace's build with cargo-deny against
`deny.toml`, and fails a crate with none or with one off its list
(`a-tools-dependencies-leave-its-license-free`).

## Claude Code

**Claude Code.** The MCP servers are `devenv.nix`'s
(`claude.code.mcpServers`), devenv's hosted `mcp.devenv.sh` among them,
each approved by name, so a session in a trusted folder starts them
unasked. devenv writes `.mcp.json` and `.claude/settings.json` on
entering the shell, and as a place's readiness sources it, and the
repository commits both: a Claude Code setting
of the repository's goes into devenv's options, never into those files.
OpenSpec's skills and commands under `.claude/` are tracked as the
pinned OpenSpec writes them (`openspec init --tools claude --profile
custom`), and written again when its pin moves.

## Terminals

**Terminals.** flume drives a terminal through a profile, under
`crates/flume/src/profiles/terminal/`. Read a terminal's docs before you
change its profile or design for it.

| terminal | state | docs | its agent skill | flume's profile |
|---|---|---|---|---|
| herdr, the TUI | bound and checked, pinned at 0.9.5 in `devenv.nix` | `github.com/herdrdev/herdr`, once `ogulcancelik/herdr`; https://herdr.dev/docs, with the socket API, plugins and the agent skill; https://herdr.dev/llms.txt lists each page's source at the stable release it names | `.claude/skills/herdr`, the repository's `skills/herdr` at v0.9.5 | `herdr/` |
| Rex | bound and experimental, not yet seen working end to end; pinned at 1.0.1 in `devenv.yaml`, from `pkgs.superlogical.com/rex`, which speaks API revision 31, where the profile needs 12 or later | https://www.superlogical.com/rex/docs, its pages listed as markdown at https://www.superlogical.com/rex/docs.md; it has no public repository | `.claude/skills/rex`, as the pinned `rex skill setup --project --agent claude` writes it | `rex/` |
| herdr-core (`hc`) | not bound; no GitHub release, its versions are tags and its changelog's | `github.com/herdrdev/herdr-core`, in `docs/` and `schema/`; https://herdr.dev/core | `skills/herdr-core` in its repository | none |
| cmux | not bound, to come later | `github.com/manaflow-ai/cmux`, in `docs/`; https://cmux.com/docs | `skills/cmux` in its repository | none |

- **The pinned version governs.** A profile follows the docs of the
  version that the tree pins. The newest docs, and what the servers below
  answer, can describe a later release. For a bound terminal,
  `devenv shell -- <tool> --help` gives the pinned command line,
  `devenv shell -- herdr --skill` and `devenv shell -- rex skill show`
  the pinned guide for an agent.
- **Two hosted servers answer from the docs**, both in `devenv.nix`'s
  `claude.code.mcpServers`. `deepwiki` answers a question about a public
  GitHub repository, by its `<owner>/<repo>` above, so none about Rex.
  `context7` searches a library's docs by its ID: `/herdrdev/herdr`,
  `/herdrdev/herdr-core`, `/manaflow-ai/cmux`, and
  `/websites/superlogical_rex` for Rex. A question goes to an outside
  service, so put nothing private in it.
- **The skills are for driving a terminal from inside it**, and change with
  the pin: the commit that moves a bound terminal's pin writes its skill
  again. Rex's is a short file that has the agent run `rex` for its guide;
  run that through `devenv shell --` for the pinned one. Rex's setup also
  writes a hook into `.claude/settings.local.json`, which the tree does not
  keep.

## Commits

Stage by pathspec and commit the paths you wrote: `git add <paths>`, then
`git commit -m "<subject>" -- <paths>`. Never `-a`, never `add .`.
Conventional Commits subjects, scope the part of the tree touched; the
gate's `root:commits` refuses any other. No git hook runs on a commit.
