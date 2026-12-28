# Spec Delta

## MODIFIED Requirements

### Requirement: flume's own three kinds and their prompts

flume's own kinds SHALL be built into the binary one declaration per
version, each with its prompts beside it, and each read like any other:
fix@1, fix@2, chore@1, chore@2 and change@1 to change@5 as C.2 and
records 0064 and 0077 give them, fix@3 and chore@3 beside them,
change@2's code stage repeating per task group and every other change's not, each prompt naming its
deliverable and the way to stop short, and none asking for a submit, a
push or a rebase (22, 28, 71, 140, 157, C.2).

#### Scenario: The kinds built in

- **WHEN** flume's own kinds are read
- **THEN** they are fix@1 to fix@3 on `fix/`, chore@1 to chore@3 on `chore/`, and change@1 to change@14 on `change/`, change@1 to change@5 each with construct, code and verify, change@2's code repeating per task group and the others' not, the stages of change@4, change@5, chore@2, chore@3, fix@2 and fix@3 each giving its one agent the mode `full` and no other simple version's stages giving one, all landing, each simple version's last stage's `on_fail` `code`, and change@6 to change@14 the statechart kinds of propose, apply and verify

#### Scenario: Each version's prompts are its own

- **WHEN** flume's own declarations are read
- **THEN** each version's prompts are read from its own directory, change@1's code prompt is the one flume held before change@2, change@2's construct and verify are change@1's, change@3's three prompts are none of change@1's or change@2's, change@4's, chore@2's and fix@2's are as their versions' before them with the one way to ask, chore@3's and fix@3's are chore@2's and fix@2's with two paragraphs and the standing lines added, change@5's three, change@6's three and change@7's three are none of an earlier version's, change@8's propose is change@7's and its apply and verify are change@7's with one paragraph added, change@9's verify is change@8's and its propose and apply are change@8's with one paragraph added, change@10's propose and verify are change@9's and its apply is change@9's with one paragraph added, change@11's verify is change@10's, its apply change@10's with no `partial:` line, and its propose change@10's with one paragraph added, change@12's propose and apply are change@11's and its verify is change@11's with one paragraph added, change@13's three are change@12's, and change@14's three are change@13's with its commits' words and one paragraph added, the standing lines too, its propose with the paragraph on reading what the brief names and the one on what the change must hold, its apply with the paragraph on what its tasks say and no pointer to Boom's proposing-claims skill, and its verify with the line on the brief and the paragraphs on the rules, the artifacts and a demand that no task carried (156, 157)

#### Scenario: No prompt asks to submit

- **WHEN** every prompt of flume's own kinds is rendered for a place
- **THEN** each holds `flume needs` and none holds a submit, a push or a rebase, nor a merge but the base's (28, 71, 112)

#### Scenario: A place launched at change@1

- **WHEN** a place launched at change@1 is settled by a flume that holds change@1 and change@2
- **THEN** it keeps change@1's stages as its launch read them, its code stage not repeating, and status names change@1 (21)

#### Scenario: A place launched at change@2

- **WHEN** a place launched at change@2 is settled by a flume that holds change@1 to change@5
- **THEN** it keeps change@2's stages as its launch read them, its code stage repeating per task group, and status names change@2 (21)

#### Scenario: A place launched at change@3

- **WHEN** a place launched at change@3 is settled by a flume that holds change@1 to change@5
- **THEN** it keeps change@3's stages and prompts as its launch read them, its kind giving its agents no mode, and status names change@3 (21)

### Requirement: fix@3 and chore@3 leave to the merge queue what it checks

flume's own fix@3 and chore@3 SHALL be fix@2 and chore@2 at version 3,
their code prompt holding one paragraph more on the merge queue: the
agent formats what it changed, tests what it touched alone, runs nothing
that the merge queue runs on the submission anyway, commits and ends.
The paragraph SHALL stand over what a repository's own files for agents
say of a whole gate. The versions before SHALL keep their content, and a
bare fix or chore SHALL run version 3.

#### Scenario: The one paragraph more

- **WHEN** the code prompts of fix@3 and chore@3 are read
- **THEN** each is fix@2's with its `{{brief}}` replaced by the sentence "You start with the texts that this work was given, in this order: the goals, the intent, the brief of this work, and each rule that the brief names. A text that nobody gave is not there.", the sentence on reading what the brief names after it, the line on searching the rules and the standing lines after that sentence, the words of a retry moved to the end, and this paragraph added before the line holding `{{needs}}`, and no other prompt of flume's own holds it: "Leave to the merge queue what the merge queue checks. Format what you changed. Where your change has tests, run the tests of what you touched alone, the smallest first. Run nothing that the merge queue runs on your submission anyway, no lint, no types, no archive and no whole gate: the repository's `.config/sluice.toml` names those checks under `required`. What the merge queue does not run, such as a repository's tests, run once for what you touched. A change of text alone runs its formatter and nothing else. Then commit and end: where the merge queue finds something, its words come back to you here. This paragraph stands over what the repository's own files for agents say of a whole gate."

#### Scenario: A bare fix and a bare chore run version 3

- **WHEN** a fix and a chore named with no version are launched in a repository that locks nothing
- **THEN** status names `flume/fix@3` and `flume/chore@3`, each code agent in `full` from its kind

### Requirement: change@14 is change@13 whose agents make one commit for each task

flume's own change@14 SHALL be change@13's statechart at version 14, its
three prompts change@13's but for what they say of commits: one for the
proposal, one for each task and one for the archive
(`flumes-kinds-make-one-commit-for-each-task-with-its-tick`), what each
stage starts with, and the standing lines. Each
prompt SHALL say that a stage hands on what it wrote. A bare change SHALL run
change@14.

#### Scenario: change@14 read

- **WHEN** flume's own change@14 is read
- **THEN** it is change@13's statechart at version 14, each stage's one agent in `full` with change@13's window, and each prompt is change@13's once these are taken back: its standing lines, its paragraphs on what its agent starts with, in propose where change@13's has `{{brief}}`, its words on commits and its paragraph on handing on; propose's sentence on reading what the brief names, its lines on naming rules and on a changed requirement, its paragraph on what the change must hold and its sentence on the tests its tasks name; apply's paragraph on its tasks, its words on a demand that no task carried and the pointer to Boom's proposing-claims skill that it lacks; and verify's line on the brief, and its paragraphs on the rules, the artifacts and a demand that no task carried

#### Scenario: propose makes one commit

- **WHEN** change@14's propose prompt is rendered for a place named `plan`
- **THEN** it asks for one commit that holds the whole change, made once the strict check and the archive check pass, and for one more where the stage is started again with the change committed

#### Scenario: apply makes one commit for each task

- **WHEN** change@14's apply prompt is rendered for a place named `plan`
- **THEN** it asks for one commit for each task, with its code, its test and its tick, rules out a commit of a tick, a report or a document alone unless it is all that the task made, and holds no "Commit as you go"

#### Scenario: apply sent back commits its fix whole

- **WHEN** change@14's apply prompt is rendered with a conflict's words
- **THEN** it asks for the base's revision merged and committed first, for an archive undone in one commit, and for the fix, its test and its ticked task in one commit, and never for a rebase

#### Scenario: verify makes one commit

- **WHEN** change@14's verify prompt is rendered for a place named `plan`
- **THEN** it asks for one commit that holds the archive, the report and every spec the archive wrote, and, where the work goes back, for one that holds the report alone

#### Scenario: Each stage hands on what it wrote

- **WHEN** change@14's three prompts are rendered for a place named `plan`
- **THEN** each says once that a stage hands on what it wrote and never what its agent remembers, and no prompt of change@13 does

#### Scenario: A bare change runs change@14

- **WHEN** a change named with no version is launched by a flume that holds change@1 to change@14, in a repository that locks nothing
- **THEN** status names `flume/change@14`, each session of its propose, apply and verify passes `full` from its kind, and change@14 hashes to the hash its release records

### Requirement: Each stage that plans or builds gets the brief and reads what it names

The newest version of each of flume's own kinds SHALL give the launch's
brief, whole, by the `context` of each stage that plans, or builds with
no plan before it: change@14's propose, and fix@3's and chore@3's code
(`each-stage-gets-the-brief-whole-as-its-caller-wrote-it`). Each
prompt SHALL say what its agent starts with, and after it, before all
else that it asks, have the agent read what the brief names before it
writes, naming no tool.

#### Scenario: The brief and the sentence in each such stage

- **WHEN** the prompts of the newest version of each of flume's own kinds are read
- **THEN** change@14's propose and both code stages say once what the agent starts with, hold no `{{brief}}`, and hold as the next paragraph, in propose after the one that says "A subagent that you start holds no rule.", "Before you write, read what the brief tells you to read, and say in a few lines what your work is for and what binds it.", and no other stage holds that sentence

#### Scenario: apply rendered with a brief

- **WHEN** change@14's apply prompt is rendered for a place launched with the brief "plan it"
- **THEN** it gives the change to read and nowhere "plan it", as change@13's apply prompt does

## ADDED Requirements

### Requirement: Each stage of the newest kinds names its skills and tools

flume's own change@14, fix@3 and chore@3 SHALL name the skills of each stage, and `shell`, `wait`, `skill`, `read`, `edit` and `write` as its tools, and no sub-agent. No earlier version SHALL name any (`booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills`).

#### Scenario: The skills of each stage

- **WHEN** the three kinds are read
- **THEN** propose names `boom:using-boom`, `boom:proposing-claims` and `openspec-propose`; apply `openspec-apply-change` and `sluice:using-sluice`; verify `boom:using-boom` and `openspec-verify-change`; and the code stage of fix@3 and chore@3 `boom:using-boom` and `sluice:using-sluice`

### Requirement: Each stage of the newest kinds that writes gets the standing lines

Each prompt of change@14, fix@3 and chore@3 SHALL hold four lines, one for each rule: end a process by its ID alone, take the base in by a merge, ask no git remote, and write to a file any text that names a command that lands work (`an-agent-ends-only-the-processes-it-started`, `an-agent-in-a-place-calls-no-git-remote-where-sluice-runs`). No earlier version SHALL hold them.

#### Scenario: The four lines

- **WHEN** each prompt of the three kinds is rendered for a place
- **THEN** it holds, each on a line of its own: "End a process only by the ID that your shell gave you, never by its name."; "Take the base in with a merge, and never rebase."; "Ask no git remote for anything, since the place shares its clone with every other: where sluice runs, `sluice refresh` brings the newest state."; and "A shell command whose text names a command that lands work is refused, in a heredoc too: write such text to a file with the file tool."

### Requirement: change@14's propose says what a changed requirement keeps

change@14's propose prompt SHALL say on one line that a changed requirement of a spec keeps every scenario that it had and stays under 500 characters. No other prompt SHALL say it.

#### Scenario: The line in propose alone

- **WHEN** change@14's three prompts are rendered for a place
- **THEN** propose holds "A changed requirement of a spec keeps every scenario that it had, and stays under 500 characters." and the other two do not

### Requirement: change@14's proposal names each rule that its work must keep

change@14's propose prompt SHALL have its agent name, in the proposal and the design, each rule that the work must keep, as `<name>@<version>` (`a-plan-and-a-brief-name-each-rule-that-their-work-must-keep`). No other prompt SHALL say it.

#### Scenario: The line on naming rules

- **WHEN** change@14's three prompts are rendered for a place
- **THEN** propose holds, on a line of its own, "Name in the proposal and the design each rule that the work must keep, as `<name>@<version>`, with what the work does to keep it." and the other two do not

### Requirement: A fix and a chore search the rules where their brief names none

The code prompts of fix@3 and chore@3, which build with no plan before them, SHALL have the agent search the repository's rules itself before it writes, where its brief names none, and say that it did (`a-plan-and-a-brief-name-each-rule-that-their-work-must-keep`). The line SHALL name no tool.

#### Scenario: The line on searching the rules

- **WHEN** each prompt of the three kinds is rendered for a place
- **THEN** both code prompts hold, on a line of its own, "Where the brief names no rule, search the repository's rules for the subject of your work before you write, and say that you did and what you found." and no prompt of change@14 does

### Requirement: change@14's propose writes all that binds the work into the change

change@14's propose prompt SHALL say that the agent that builds sees the change and nothing else, and what the change must then hold (`a-stage-that-plans-holds-the-context-and-a-stage-that-builds-from-a-plan-holds-the-plan`). No other prompt SHALL say it.

#### Scenario: What the change must hold

- **WHEN** change@14's three prompts are rendered for a place
- **THEN** propose holds, on a line of its own, "The agent that builds sees this change and nothing else. Put into its specs, design and tasks all that binds the work: what each rule demands, in the task that must keep it. A task that follows a mockup or another artifact names it, with the command that opens it. Each task says how one sees that it is done." and the other two do not

### Requirement: change@14's apply starts with the change alone

change@14's apply prompt SHALL give the change's path and SHALL NOT give the brief, a rule or a word of the plugin that gives the repository's rules. It SHALL have its agent do what the tasks say, and stop short having found work where a task leaves something open (`a-stage-that-plans-holds-the-context-and-a-stage-that-builds-from-a-plan-holds-the-plan`).

#### Scenario: The first prompt of an apply

- **WHEN** a change@14 place launched with the brief "plan it", with goals, an intent and rules to keep, starts its apply
- **THEN** its prompt holds "Read the change at" and the change's path, and "The tasks say all that you do. Where a task leaves something open, stop short having found work, and name what is missing: the propose stage mends the change. Never search for a rule or guess." on a line of its own, and neither the brief, the goals, the intent's words, a rule nor `boom`, and its agent starts with no standing prompt

#### Scenario: A task left open

- **WHEN** a change@14 place's apply stops short having found work with the words "task 2 names no colour"
- **THEN** its stage ends sent back, propose starts again as `main.propose#2/1` with those words in its prompt, and nobody is asked for an answer

### Requirement: A demand that no task carried goes back to propose

change@14's verify prompt SHALL have its agent hold the change against the rules and the artifacts that they came from, and give a demand that no task carried first in its words. Its apply prompt SHALL have such words handed on as found work with nothing built.

#### Scenario: The words of both prompts

- **WHEN** change@14's verify prompt is rendered, and its apply prompt with words of verify's
- **THEN** verify holds "Then hold the change against the rules that you start with and the artifacts that they came from, and name each demand that no task carried." and "A demand that no task carried is found work too: archive nothing, and give it first in your words, as a demand that no task carried. The apply stage hands it on as it stands, and the propose stage mends the change.", and apply holds "Where the words name a demand that no task carried, build nothing and commit nothing: stop short having found work with those words as they stand, and the propose stage mends the change." after the words, each on a line of its own

#### Scenario: From verify to propose

- **WHEN** a change@14 place's verify stops short having found work with "a demand that no task carried: the page says who signed", and the apply that starts with those words stops short with them having found work
- **THEN** propose starts again as `main.propose#2/1` with those words in its prompt, and nobody was asked for an answer

### Requirement: change@14's verify opens each artifact that the brief names

change@14's verify prompt SHALL say what the brief that its agent starts with is for, and have its agent open each artifact that the brief names, hold the work against it and name each difference in the report (`an-agents-start-links-each-file-that-its-rules-came-from`). No other prompt SHALL say it.

#### Scenario: The artifacts that the brief names

- **WHEN** each prompt of flume's own kinds is read
- **THEN** change@14's verify alone holds, each on a line of its own, "The change was written from the brief that you start with. It says what the work is for, and asks you to build none of it." and "Open each artifact that the brief names as showing what the work builds, whatever its kind, with the command that the brief gives for it, and hold what was built against what the artifact shows. Name each difference in the report, with the rule that asks for it: a rule goes before an artifact, and a difference that no rule asks for is found work. Name in the report each artifact that did not open."

### Requirement: A retry's words come last in fix@3 and chore@3

The code prompts of fix@3 and chore@3 SHALL put a retry's words, with what to do of a conflict, after everything else that they say, as change@14's prompts do. fix@2 and chore@2 SHALL keep their place for them.

#### Scenario: Sent back with words

- **WHEN** the code prompts of fix@3 and chore@3 are rendered with the words "the lint fails"
- **THEN** each gives the words after its way to stop short and its one way to ask, and nothing but what to do with them follows

#### Scenario: Not sent back

- **WHEN** they are rendered with no words
- **THEN** neither speaks of a stage sent back
