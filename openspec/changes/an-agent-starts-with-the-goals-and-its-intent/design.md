# Design

## Context

- `Settings.instructions` is the only standing text today. The Claude Code profile writes it to `standing-prompt.md` beside the start's record and names it by `--append-system-prompt-file`. The profile of every other program (`profiles/agent/common.rs`) builds no instructions part.
- `weir-kinds` at the pinned revision reads `standing` of a simple stage as a path, and leaves it in a statechart state's `params`. `map_stage` and `map_chart_stage` drop it.
- `weir-kinds` returns `[prompt]` of a declaration among its unnamed sections, as it returns `[agents]`.
- What only this computer reads of a launch is in `SettingsFile`. `PlaceLaunched.intent` holds a name and a digest of the intent's document, always null today.
- Boom gives `boom intents` and `boom intent show` from 0.46. The tree pins 0.38.0.

Claims this rests on: `an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order@9c6ed3d1c400`, `an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again@ba40813400d2`, `the-goals-and-briefs-are-the-callers-or-the-repositorys-and-never-a-kinds@2b850179b122`, `a-sessions-context-comes-in-layers-from-the-drive-to-the-piece-of-work@e7ad782b9aa7`, `claude-codes-standing-prompt-goes-by-a-file-of-the-starts-own`, `a-launch-fixes-what-its-place-runs`, `a-prompt-is-filled-whole-and-never-sent-with-a-blank`, `flume-defines-no-field-of-the-kind-format`, `code-outside-a-profile-names-no-tool`.

It departs from one sentence of `the-goals-and-briefs-…`: "The intent's brief is the launch's". Where the launch gives a name alone, Flume reads the words from the claims store. An offered launch and a place launched for notes have no field for the words, and `an-agent-that-works-for-an-intent-…` allows words that the agent's host reads from Boom's store. The planner agreed to this on 2026-12-27, with the place keeping the version that it read.

Two claims that wait for the person's signature part the context by stage: `a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name@2802b729b582` has a stage say which parts its agent starts with, by its kind and never by a name, and `a-stage-that-plans-holds-the-context-and-a-stage-that-builds-from-a-plan-holds-the-plan@dd34ca9079d1` has a stage that builds from a plan start with the plan alone. They narrow `an-agent-that-works-for-an-intent-…`, whose words are of each agent: an agent whose stage leaves out the intent does not start from it, and can still ask for it with `flume intent`. The person, 2026-12-27: "it is the proposal stage that needs most of the context. Honestly the apply stage theoretically should not get it."

One gap stays. The accepted claim on the intent has an agent start from its intent's words and its signals, and Boom's record of an intent holds no signals. So words read from the claims store are the words alone, and the person's form of status says so. A launch can give both in `intent_brief`, as a launch by the cloud does.

## Goals / Non-Goals

**Goals:** one pure function joins the layers, from what the place already keeps, so that two agents of one repository, intent and stage get the same bytes.

**Non-Goals:**

- The rules layer, a piece's own rules whole, and a session's skills and tools: three changes beside this one.
- The unit's bolt and its goal, which are in the brief.
- Goals for this repository or standing instructions for flume's own kinds.
- The prompts of flume's own kinds, and the skills, tools and rules that a stage names.
- A refusal of a launch that names an intent whose words nobody gives. Today's launchers give names alone; status says that the words are missing.

## Decisions

1. **What a launch gives.** `Launch` gains `goals` and `intent_brief`, both `Option<String>`. `Engine::launch` refuses either where it holds a start's secret, as it does the brief. `resolve_launch` refuses an `intent_brief` with no `intent`. A text of white space alone counts as none.
2. **What a place keeps.** `PlaceRecord` gains `goals` and `intent_brief`, each an optional `GivenText { from, text, version }`, `from` one of `launch`, `repository` and `claims`. `version` is that of the intent whose words the claims store gave, since what is done for an intent names its version, and none for any other text. Both go in `SettingsFile`, as `title` does, with their rows in `homes.rs`. The intent's words are also written as a plain material, and `PlaceLaunched.intent.digest` is its fingerprint, which is what the schema says that the field holds. `IntentKey` and its own digest stay.
3. **The repository's goals** are `[prompt] goals = "<path>"` of `.config/flume.toml`, the key that the site's roadmap names. The path is read as a stage's `prompt` is, from the declaration's folder at the base's revision. `KindsRead::Read` gains `goals`, so they come with the read of the kinds that each launch makes already. A path that is no string or names no file fails that read, naming `prompt.goals`. A launch's declaration and a package give none.
4. **Standing instructions.** `Stage` and `ChartStage` gain `standing: Option<String>`, defaulted, holding the text. A session's `declared` stage carries it. `Engine::runs`, which checks a launch's kind and the kind of a base place's fixes, refuses a stage whose standing instructions hold `{{<part>}}` for a part that flume knows, or `{{#words}}`.
5. **One function joins the layers.** `prompt::standing_prompt` takes the layers in order and joins those that are there with one constant, `\n\n---\n\n`. Nothing else is added: no heading, name or number. The rules layer is one more element between the first and the second. The caller, `Engine::standing_prompt_of`, takes the place, the stage and the resolved settings, and serves the start, the resume and `flume prompt`.
6. **The seam's `command` takes `standing: Option<&str>`.** A profile that builds the instructions part passes it in place of `settings.instructions`. `Settings.instructions` stays as the layers resolved it, so status is unchanged. With no goals, intent or standing text the bytes are today's.
7. **A program with no way to take a standing prompt** gets the layers at the head of its first prompt, joined by the same constant. Refusing it would stop each such agent on the day that its repository names goals. Instructions given for it by settings are still refused. A resume of its session does not repeat them, since the conversation holds them.
8. **The words from the claims store.** `ClaimStore` gains `intent(name, drive)`, giving `Read { words, claims }`, `Unknown` or `CouldNotRead`, the words with the version that they are. The boom profile finds the name in `boom intents --json`, so a missing name is told from a failure with no parsing of words, then reads `boom intent show --json -- <name>`. The words are the accepted version's subject, a blank line, and its body; an intent with no accepted version has none. The claims are those with the status `accepted`.
9. **A launch reads the store only when it makes a place** (`Resolving::Asked` and `Taken`), never at an offer's decision. A store that is unbound, holds no such intent or cannot be read leaves the place without words. The launch goes on, as it does where the store names no origin for a kind that proposes nothing, and flume's log gives why.
10. **`flume intent [<place>]`** answers from flume host, as `flume prompt` does. With no place it takes `FLUME_PLACE`. It gives the kept words, so a session reads what it started with, or the store's where the place keeps none. It then gives each claim accepted now as `<name>@<version>`, or why they cannot be given. It needs no secret, since status gives any caller of this host as much.
11. **The prompt points at it.** A constant paragraph stands just before the way to stop short where the place holds its intent's words. It is in the prompt and not in the standing prompt, whose layers are only what others wrote.
12. **Flume's own launches.** A fix carries its base place's goals only where they came `from: launch`; otherwise the repository gives them at the fix's own base. It carries the intent's name, and keeps the words as its base place keeps them, their source and version with them. A place for notes, an offer and a role's run get the repository's goals. The first two get the intent's words from the store, and a role's entry may give `intent_brief`.
13. **boom 0.51.0 is pinned**, the newest release with builds. `least_version` for an origin stays 0.38.0; an older boom answers an intent's read as one that could not run. Its archive holds the binary alone, so the pin writes the `boom.version` beside it that the profile reads. Checksums of the release's assets: aarch64-darwin `7637d88b258fda4683ff4d12c18e3a0199b887998d74c0b0375f3ffe9a8beb1a`, aarch64-linux `1a1d57d17f6fdbecbcf36be0d24f254129cec2daf7476ebc4e4c75b091beed55`, x86_64-linux `1e9b9271b189c1f1620fa3fa3055f44193c84f5a154be9f35c5b19954bab0c78`.
14. **A stage may leave out either layer.** The `params` of a statechart's stage take `goals = false` and `intent = false`, read raw as `standing` is, since weir passes a template's params through and names neither. Each is `true` where the stage says nothing, so every kind keeps both. `Stage` and `ChartStage` hold them as `without_goals` and `without_intent`, defaulted to `false`, so a place written before reads as one that takes both. `Engine::standing_prompt_of` skips the layer that the stage leaves out, and `Engine::fill` names `flume intent` only to a stage that takes the intent. A value that is not `true` or `false` fails the read, naming the key. The place still keeps both texts, and status still names them, since its other stages start with them.
15. **A simple kind's stage takes both.** weir's `Stage` holds no such key, and flume defines no field of the kind format. A kind that wants to leave one out is a statechart, as each new version of flume's own is.
16. **change@14's apply leaves out both,** by those two keys of its `kind.toml`. No release holds change@14, so its content changes in place, and its recorded hash with it. No other stage of flume's own names either key.

## Where the four pieces meet

- `Engine::standing_prompt_of`: the rules add one element.
- A stage's `params`: `goals` and `intent` stand beside `work_rules` and `repository_rules`.
- change@14: its prompts change beside this change, and its `kind.toml` here. Whichever lands second records the hash of both.
- The kinds profile's `read` and `KindsRead::Read`: the rules read `[rules]` beside `[prompt]`.
- `Engine::fill`: a piece's own rules follow the brief; this change adds one paragraph before the way to stop short.
- `Agent::command`: a session's skills and tools change its settings; this change adds `standing`.

## Risks / Trade-offs

- [Launchers still give an intent's name alone, and Boom holds no intent today] → status says `no words of its intent`, so the gap shows; each launcher passes `--intent-brief-file`.
- [Goals of many pages cost each session] → they stand first, so the prompt cache serves them; the file is the repository's to keep short.
- [boom 0.51.0 may answer another command in a new form] → the task that moves the pin runs the claim store's scenarios against it.
- [The store's read adds two calls of boom to a launch] → only for a launch that names an intent without words in a repository that binds a claims store.
