# Proposal

## Why

A session that flume launches starts with every skill, sub-agent, tool and server that its person ever installed, and with the notes that the account's earlier sessions saved. Of about 68,000 tokens in one build session's first request, its brief was about 1,300, and a stage that needs four skills reads the names of more than a hundred. `a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name@c8efe00cffdf` decides that a session holds what its stage and its repository name, and no other. This change builds its points 1, 3, 4, 5, 6 and 7. `a-plan-and-a-brief-name-each-rule-that-their-work-must-keep@954344b7fe88` gives the lines on rules in the kinds' prompts.

## What Changes

- **BREAKING** A session of Claude Code starts with the skills, sub-agents, tools and servers that its stage and its repository name, and lists no other. A stage's settings gain `skills`, `tools`, `subagents` and `plugins`, which a kind and a repository give and flume adds together.
- The person's own instruction file and the repository's come whole. 
- A new setting of an agent, `memories`, says whether a session uses the notes that its program saved in earlier sessions. It is off by default in every session that flume starts, a role's standing agent's too, resolves through the layers as `model` and `effort` do, and works for Claude Code and Codex. The setup guide asks for it.
- **BREAKING** `autoMemoryEnabled` in a layer's own settings for Claude Code is refused: write `memories = "off"`, or `"program"`, in its place.
- flume loads the plugin of each tool that the repository uses, for its hooks and the named skills alone. The host's configuration says in a new table, `[plugins]`, where each one stands. The terminal's own hook goes into flume's settings for the start.
- **BREAKING** A start that lacks one of those plugins or hooks fails and names it.
- A start in the mode that asks nothing opens with no dialog where the person gave their consent in the account's settings. Where they did not, it fails and says so.
- What an account's settings file gives for its sign-in, its permission rules and its answers' style still reaches the session.
- flume starts the Claude Code program itself, never a host's script that adds the person's plugins to it.
- `[agents] servers = "account"` in the host's configuration gives agents their person's own skills, tools, servers and hooks. It leaves `memories` as it is.
- Status says what a session was started with, and what was named and not found.
- flume's newest fix, chore and change name the skills and tools of each stage, and each stage that writes gets four short standing lines. The proposal's prompt gets one more on a changed requirement, and one to name each rule that the work must keep by its name and version. The code of a fix and of a chore searches the rules itself where its brief names none, and says so. The change's verify gets the brief, opens each artifact that it names and names each difference (`an-agents-start-links-each-file-that-its-rules-came-from@0534139c812d`). fix@3 and chore@3 put a retry's words last, as change@14 does.
- A change's proposal holds the context, and its tasks carry it (`a-stage-that-plans-holds-the-context-and-a-stage-that-builds-from-a-plan-holds-the-plan@dd34ca9079d1`, proposed). Propose writes all that binds the work into the change. Apply starts with the change alone: no brief, no rule and no plugin that gives the rules. Where a task leaves something open, it stops short and propose mends the change. Verify holds the change against its rules, and a demand that no task carried goes back to propose.
- A source of context names the plugin that comes with it, by `plugin` of its `[context.<name>]`. A stage whose context asks the source gets the plugin, and no other.

## Capabilities

### New Capabilities

- `session-contents`: what a launched session starts with: the settings that name it, how the layers add up, where a tool's plugin is found, what refuses a start, `memories`, and the host's way to keep the person's own setup.

### Modified Capabilities

- `agent-profile`: Claude Code loads the named things alone, keeps both instruction files, follows `memories`, holds each hook, opens with no dialog, and runs as the program itself. The keys of its own settings that flume passes and reserves change.
- `agent-programs`: Codex's entry gives a way for `memories`.
- `own-settings`: where no layer gives a key, the command passes the profile's own keys alone.
- `claude-code-plugin`: `/launch` and the plugin's servers are for a person's sessions; a launched agent gets the plugin's hooks. The setup guide asks whether agents remember.
- `kinds-profile`: the newest kinds name each stage's skills and tools, hold the standing lines and the lines on rules, and put a retry's words last.
- `terminal-profiles`: the terminal gives the hook that tells it the state of its agent.
- `host-configuration`: the table `[plugins]` and the key `servers`.
- `place-status`: status gives what a session was started with.

## Impact

- Code: `flume-seams` (settings, the agent's and the terminal's seams), `flume-core` (resolution, the start, status), `flume-conformance` and `flume-fakes`, and in `flume` the profiles of Claude Code, herdr and the kinds, the host's configuration and the printed command.
- The Nix module's keys, and the site's pages on agent settings, Claude Code, kinds, the configuration and the install.
- `devenv.nix` pins Codex, against whose release its keys are checked.
- This repository's `.config/flume.toml` names the plugin that its claims come through.
- A host must give `[plugins]` in the same deployment that installs this flume: without it, a place whose repository uses such a tool does not start.
