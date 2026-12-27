# Design

## Context

- `Claude::command` builds `claude --plugin-dir <flume's> --settings <file> …` and leaves the rest to the account: Claude Code loads the person's settings, skills, plugins, servers, instruction file and saved notes by itself.
- The core resolves a stage's settings from eight layers, each setting whole from the first that gives it (`crates/flume-core/src/settings.rs`), and refuses a start in `start.rs` once the account's environment is known (`with_drive`, `kind_started`). `drive_variables` is the model of a setting that runs through every part.
- No list of servers is built today: `flume-gives-each-agent-only-the-servers-it-lists@da10d1050768` is decided and open. The drive's gateway and a host's own servers do not exist in flume.
- A host can put a script named `claude` first on `PATH` that adds its person's plugins, servers and prompt files to each session. `wrapper.rs` reads only what nixpkgs' wrappers write, so it runs such a script as named.

What each switch does was tried on Claude Code 2.1.355 and read in its documentation (code.claude.com: settings reference, permission modes, plugins, memory, MCP, command line):

| Switch | What it does there |
|---|---|
| `--setting-sources project` | drops the person's settings with their skills, plugins, hooks, servers and `env`, and their `CLAUDE.md`; the repository's settings, skills and `CLAUDE.md` stay |
| `--strict-mcp-config --mcp-config <file>` | loads the file's servers and no other |
| `--tools <names>` | gives those tools and no other built-in one; server tools stay, and wait behind `ToolSearch` where it is named |
| `disableBundledSkills`, with `skillOverrides` `off` for `doctor` and `plugin-authoring`, and `enabledPlugins` `false` for `cc-plugin-plugin-authoring@builtin` | leaves none of the program's own skills |
| `skillOverrides` `off` | hides a skill or a command of the repository, `opsx:apply` among them; it does not hide a skill of a `--plugin-dir` plugin |
| `permissions.deny` `Agent(<name>)` | hides that sub-agent |
| a folder that links to a plugin's hooks and to one skill, by `--plugin-dir` | lists that skill alone, and runs the plugin's hooks and hooks module |
| `--add-dir <folder>` with `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1` | loads that folder's `CLAUDE.md` whole, through a link too |
| `autoMemoryEnabled` in `--settings`, with `CLAUDE_CODE_DISABLE_AUTO_MEMORY` in that file's `env` | turns saved notes on or off, over the opposite value of the variable in the process's environment; off, no saved note and no word on notes |
| `skipDangerousModePermissionPrompt: true` in `--settings` | opens with no dialog; without it, and with no user source, the dialog stands |

`--tools`, `--mcp-config` and `--add-dir` read on until the next option, so a prompt right after one is taken for a value.

With all of them together, on this repository and three plugins, a session listed four named skills and no other. Boom's and Sluice's hooks ran at the start, and Sluice's guard refused a push.

Claims this rests on: `a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name@c8efe00cffdf` (points 1 and 3 to 7), `flume-gives-each-agent-only-the-servers-it-lists@da10d1050768`, `a-server-name-comes-from-the-first-level-that-gives-it@74d35be74431`, `agents-that-run-as-their-person-may-keep-that-persons-claude-setup@12102cb7e0fb`, `code-outside-a-profile-names-no-tool@b5d4362bd9a3`, `an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order@7b737714437e`, `an-agent-ends-only-the-processes-it-started@0512a79835ee`, `an-agent-in-a-place-calls-no-git-remote-where-sluice-runs@c9153521cad9`, `a-kinds-content-matches-its-locks-hash-at-each-launch@7c168994e88d`, `a-plan-and-a-brief-name-each-rule-that-their-work-must-keep@954344b7fe88`, `booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills@7c612fdecebc`. It departs from none.

## Goals / Non-Goals

**Goals:** one place resolves what a session holds, the agent's profile alone knows how its program is told, and a start that would lack a guard never opens.

**Non-Goals:**

- The rules of a piece of work, whole, at its start (point 2), the rules for a stage that plans or judges, and the goals and the intent. Other changes add these to the standing prompt, which this change does not touch.
- Lists of skills, tools and servers for a program other than Claude Code. Its start goes on, and status names what was not passed.
- The drive's gateway and servers of the host in the list of servers.
- The refusal of `servers = "account"` on a host whose agents run as users of their own. flume has no such host yet; the change that brings one refuses the key there.

## Decisions

1. **Four settings, added together.** `Settings` gains `skills`, `tools`, `subagents` and `plugins`, each `Option<Vec<String>>`. The resolver joins the kind's and the repository's tables that speak of the stage, in the order kind, then repository, and keeps the layer of each name. Every other setting stays taken whole from the first layer: a repository that had to write the kind's list again would lose each skill that the kind adds later. The host's and the launch's tables refuse the four, as a kind's refuses `drive_variables`.
2. **Two spellings in a statechart.** The kinds profile reads the four from a stage's `params`, as the decision's example writes them, and from its `agents` entry, which is the one form that a simple kind's stage and a repository's `[agents]` have. weir passes over both, so no version of its format changes.
3. **Tools by flume's own words.** A kind names no program's tool, since a pool may choose the program. Claude Code's profile maps `shell` to `Bash`, `wait` to `Monitor` and `TaskStop`, `skill` to `Skill`, `read`, `edit` and `write` to `Read`, `Edit` and `Write`, `search` to `WebSearch` and `fetch` to `WebFetch`. It adds `Agent` where a sub-agent is named and `ToolSearch` where the list of servers is not empty. Every stage has the first six, so a kind that names nothing still works.
4. **One question before the start, then the command.** The agent seam gains `holds(place, env, contents) -> Result<Held, String>`. The core asks it beside `kind_started`, and a refusal leaves the stage refused until a retry, as the others do. `Held` is what was found, with each name's layer, what was not found and which server was dropped. `command` takes it, the start's record keeps it, and status reads it from there. It holds no value of a variable. The default answers that each named thing was not passed, so a common profile needs no code. A `command` that could fail would find a missing hook only after the start was claimed.
5. **A plugin's name comes from the profile, its folder from the host.** The merge queue's and the claims' seams gain `plugin() -> Option<&str>`, which the sluice and boom profiles answer. The host's `[plugins]` gives the folder, then the account's `CLAUDE_CODE_PLUGIN_DIRS`, matched by the name in each manifest. Not taken: the account's list of installed plugins, since it changes with the person's own choices.
6. **A view of each plugin, one for each start.** Under `<folder>/claude/<identity>/plugins/<name>/`, the profile writes the manifest without its `skills`, `commands`, `agents` and `mcpServers`, links every other entry but the folders of those names and `.mcp.json`, and links each named skill and sub-agent. flume's own plugin goes the same way. No setting hides one skill of a plugin that `--plugin-dir` loads, and a copy of the hooks would part from what the host updates. The start's own folder is tidied with the place.
7. **The hooks that must stand are a table in the profile.** For `boom` and `sluice` it names each event, the tools that its matcher must take, and the file that the hook runs where it is one of the plugin's. `holds` reads the plugin's `hooks.json` against it. flume's own is read against the plugin that the binary holds. `disableAllHooks` stays reserved, so no layer turns them off.
8. **The terminal's hook comes by the terminal's seam.** `Terminal::session_hook(kind, env) -> Result<Option<String>, String>` gives a command. The herdr profile answers it from the configuration home in `env`; the default gives none. The core asks it for a listed start alone. The profile adds it to `hooks.SessionStart` of the start's settings, after what a layer gives there.
9. **What is carried from the account's settings file.** Leaving out the person's settings must not sign an account out or widen what it may do. The profile reads `<home>/settings.json` at the start. It passes the reserved sign-in keys, the consent of point 6, `permissions` but for `defaultMode`, and `outputStyle`; a layer's own value stands first, and lists of rules join. Its `env` goes into the program's environment, beneath what flume, the terminal and the drive variables set, and into no file, since a value can be a secret. All else of the file is the person's setup, and stays out.
10. **The consent is read, never given.** The key stays reserved, so no table gives it. `holds` looks for it only for the two modes that have a dialog, and refuses in words that tell the person to start `claude` once in that mode and accept.
11. **The person's file by a folder of one link.** `<folder>/claude/<identity>/person/CLAUDE.md` links to the home's. The home itself is not given, since `--add-dir` also lets the agent read and write there.
12. **The program itself.** `wrapper.rs` tells a shell script by its first line, `sh`, `bash`, `dash`, `ksh` or `zsh`, that is no wrapper that it reads. `located` passes over one on `PATH`. A script of another interpreter is the program, as an installation by npm is. Under `servers = "account"` the script runs as today, since it is part of the person's setup.
13. **Reserved keys.** The keys of Claude Code that this list decides join `RESERVED`, so a table that gives one is refused and a named file's is left out.
14. **The kinds change in place.** change@14, fix@3 and chore@3 are on no main and in no release, so their content and their recorded hashes move together. The standing lines stand after the sentence on reading what the brief names, and in verify, which has no brief, after its first paragraph. Where the base has gone on to a next version, the change is made in that one.
15. **What the standing lines say.** No own kind's prompt names a submit, a push or a `git fetch`, which its specs hold, so two lines speak of a command that lands work and of asking a remote. The line that has a conflict resolved before the development shell opens is not among them: tried on this repository, opening the shell left files that hold conflict marks as they were, in each of eight kinds of file.
16. **Rules named, or searched for.** The proposal's writer names the rules, since the stage that builds starts without them. The line for a stage that builds covers the brief that names none, and speaks of the repository's rules and of no tool, since a kind runs where Boom does not. Apply gets the line too: it holds the brief as the code stages do.
17. **A retry's words last.** In fix@3 and chore@3 the block of the words moves whole, its conflict's part with it, to the end of the prompt. A stage sent back then reads last what it was sent back for, as in change@14.
18. **`memories` is one more setting of an agent.** `Settings` gains it as an option of an enum, `Off` and `Program`, written as a word so that a named memory system can stand there later. It resolves whole through the eight layers as `model` is, with `Off` as flume's default. A standing role's talk starts by the same path as a place's stage, and its entry in a roles file takes the key as a launch does, so one default holds for both. So a table with other settings hides nothing, and `servers` and the four lists do not touch it. The agent's seam gains `memories()`, which answers that flume can switch them, that the program has none, or that flume knows no way, the last by default. `Held` keeps the answer, and status gives it.
19. **Claude Code's switch.** Its variable outranks its key, in both directions, so flume gives both in the start's settings file. That file's `env` holds the one variable and no secret, and outranks the account's settings and the process's environment. With `"program"`, a listed start carries the account's `autoMemoryDirectory` with point 9's keys, since the person's settings are left out. The repository's settings may not choose that folder, by Claude Code's own rule.
20. **Codex's switch.** Codex runs under the common profile, whose entries hold a way only where the tree pins the release that it was checked against. So devenv.nix pins Codex, for its tests alone, and `Program` gains `memories`, the arguments for on and for off: `--enable` or `--disable` `memories`, and `-c` for `memories.use_memories` and `memories.generate_memories`. The feature goes with the keys because it is off by default, and the keys alone turn nothing on. Tried on 0.179.0, whose documentation names the feature and both keys. Codex's help calls `-c` deprecated and offers no flag of its own for the keys, so the test over the pinned release tells when it goes.
21. **`autoMemoryEnabled` is refused with the line to write.** It joins `RESERVED`, as `effortLevel` does. Its words give the table and `memories` with the word for the value that was written, so a host that has the key mends its configuration with one line. The commit that does this is marked as breaking, and its subject says the line, since the release's notes give a commit's first line.

## Risks / Trade-offs

- [A host with no `[plugins]` starts no place of a repository that uses Boom or Sluice] → the refusal names the plugin and the table; the Nix module takes the key in the same deployment.
- [A stage forgot a skill] → status names what a start held, and the agent stops short and says so.
- [A later Claude Code brings a skill or a sub-agent of its own that no list turns off] → the `check-tools` test names each switch that the pinned release lacks, and the walkthrough by hand reads the list of a real session.
- [The person's file is labelled as a project's instructions] → its words are whole. An `@` import in it is read from where the link leads.
- [A style of answers that the person wrote as a file of their own is not found] → the program answers in its default style; one of its own styles holds.
- [Changes beside this one touch the same prompts] → each adds paragraphs of its own, and the specs' blocks here are taken up to the base's text before the archive.

## Migration Plan

1. The host's configuration gets `[plugins]` for the plugins of its repositories' tools, in the deployment that installs this flume. An older flume does not read the table, so the two go together.
2. herdr's integration for Claude Code is installed under each account's configuration home, and each account of an agent in `full` has given its consent once.
3. A place that is live goes on as it started; its next start holds its list.
4. To go back at once on one host, give `[agents] servers = "account"`.
