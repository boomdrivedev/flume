---
title: Commands
description: Every flume command and flag, with what each answers and how it exits.
sidebar:
  order: 1
---

| Command | |
|---|---|
| `flume launch` | Make one place and start its first stage, or queue it. |
| `flume status [<place>]` | Every fact of a place, or of every place, and of the host; with `--line`, each place's one line; with `--binding`, the repository's binding, its merge queue and which kinds land there. |
| `flume list` | A line for each place on the host, under its repository, and each stream, reading only what flume keeps; `--all` adds the places that landed or were dropped. |
| `flume clone <owner/name>` | The folder of the host's clone of a repository by its address, and when that clone was last fetched, fetching nothing. |
| `flume prompt <place> <stage>` | The standing prompt and the exact prompt a stage would be sent at its next start, starting nothing. |
| `flume intent [<place>]` | The words of the intent a place serves, and the claims accepted under it. |
| `flume message <target> <words>` | Leave words at the address of a place's agent, or at a role's, `<stream>/<role>`: a notice tells the agent, and it reads them by `flume inbox`; to an agent kept open for its answer, the answer, `--answers <key>` naming the stop-short it answers. `flume tell` runs it too. |
| `flume retry <place>` | Start a stage again with a fresh agent, hand an answer to the agent kept open for it, or submit the place again; `--answers <key>` names the stop-short the words answer, or the question the retry answers, and `--ask-back` asks back in place of an answer. |
| `flume answer <place> <region> <answer>` | Answer the decision standing at a region of a statechart place; the next settle applies it. |
| `flume stop <place>` | End the place's agent and nothing else. |
| `flume finish <place>` | End the agent of a conversation, or of a stage that stopped short on a question and owes nothing more; the stage counts as delivered, or, with `--owes-nothing`, ends with no deliverable made. Where the `manual` last stage of a kind that lands delivered, submit the place. Where a statechart's `manual` stage with another after it delivered, start the next stage. |
| `flume drop <place>` | Give up the place's work, and tidy it. |
| `flume done <place>` | Declare complete the work of a place whose kind does not land, and tidy it, where its last stage is `manual` or before its end. |
| `flume amend <place> …` | Give a place's work an amendment: a claim that rests under its unit got a newer version, and the unit's words changed with it; whole from a file with `--amendment <file>`, or a person's own by its arguments. |
| `flume priority <place> <n>` | Set the place's priority in the host's queue. |
| `flume tidy [<place>]` | Remove what is over, for one place or every place. |
| `flume settle [<place>]` | Move a place, or every place, on; with `--every <time>`, the places where something is pending, as a watch over the host. |
| `flume wait <place>` | Wait on a stage's end or the submission's outcome, as a recipient; `--confirm` confirms the end as it is answered. |
| `flume inbox [<place>]` | Collect every end and every message pending for a recipient, on every place of the host, or the ends of the place named alone; `--confirm` confirms on receipt what it gave from the recipient's position in each store; `--after <number> [--drive <drive>]` reads past a reader's own position in a drive's store, recording nothing. |
| `flume launches --after <number>` | Each place's launch and end past a reader's own position in a drive's store, of every host, recording nothing; `--drive <drive>` names the drive. |
| `flume merge <launch> --number <n>` | Ask for the merge of a base place's branch at `--head <commit>`, or take the ask back with `--cancel`, by the place's launch and a number of the caller's own; the same number asked again is the same request; `--drive <drive>` names the drive. |
| `flume confirm <key>…` | Confirm, as a recipient, each end's or message's delivery by its key, moving its position there, so that delivery and each earlier one owed to it are delivered and pending for it no more. |
| `flume wake <address>` | Wake a role's address, `<stream>/<role>`: launch its run where none stands, and nothing where an agent already holds it. |
| `flume kinds check [<folder>…]` | Read the kinds of a working copy, and of each package named, and say each fault for which a launch would refuse to read them. It starts nothing. |
| `flume kinds lock <identity>…` | Record each kind at its content's hash in a lock of kinds, or take it out. |
| `flume open [<session>]` | Show a session of a stream's, by the session's name, in its stream's view: a window its terminal app opens, its multiplexer's own app, or the line to run. |
| `flume relay <place>` | Relay the place's live agent's terminal to a program that carries a person's screen and keys: the screen out and the person's input in, as JSON lines. |
| `flume host attach --cloud <address> <code>` | Attach this host to an account of a cloud by the attach code its page shows, and write that account's `host.toml` beside flume's configuration; `--name` gives the computer its name. |
| `flume mcp` | Serve flume's status, and its `message`, `launch`, `wake`, `hibernate` and `resume`, over MCP on standard input and output. |
| `flume needs <words>` | From an agent flume started: its stage cannot deliver without an answer, or found work; `--to` names the role the words are for, and `--set` asks a set of questions whose answers can be picked. |
| `flume answered <question> --prompt <key>` | From an agent flume started, whose question is open: record what a person typed in its terminal as the answer. |
| `flume ack started`, `flume ack received` | From an agent flume started: it started, or it received a prompt. |
| `flume ack launched`, `flume ack exited` | From a command stage's run flume started: check its start and become its command, or record its command's exit. `flume ack launched` is also how a terminal starts a program with no profile of its own, in the program's place: it checks the agent's start and becomes the program. |
| `flume ack given` | From a terminal that writes a start's environment to a file: give the program the variables of its account's settings, which go into no file, and become the program. |
| `flume ack leased` | From a line the printed command printed: hold the start's lease while its command runs, so flume hears the command's exit. |
| `flume hook <event>` | From an agent program's hook: what flume does with the hook's input. |

`flume --help` and `flume <command> --help` print each command's own
words. `flume --version` prints the revision flume was built from and
the build that made it, `flume revision <revision>, built by <compiler>
for <target>`, and no version: a running flume reads its version from
`flume.version` beside its binary, and has none where none is there.

## Every command

Two flags work with every command:

| Flag | |
|---|---|
| `--json` | Print the answer as JSON, one document. The form only ever gains fields, and every surface, the MCP server included, gives the same one. |
| `--repository <dir>` | The repository, where it is not the one the command runs in. |

**The repository** is the one the command runs in, found from any of
its worktrees, a place's included. In a bare layout,
`project/project.git` beside its worktrees, it is `project`.

**A place** is its location, or `<kind>--<name>` in the
repository, such as `fix--the-parser-reads-tabs`.

**Times** are written `<n>`, `<n>s`, `<n>m` or `<n>h`: `90`, `90s`,
`10m`, `1h`.

**Exits.** A command exits `0` with its answer, and `1` with
`refused: <reason>` when flume refused it, the reason in flume's words.
Words that name no command or flag exit `2`, with the usage on standard
error. `flume wait` has exits of its own.

**flume host first.** Every command that builds flume's core reaches
the host's `flume host` on its socket before it acts. Where none
answers, it is refused before it acts, naming the socket and the host's
service manager, which runs flume host, and it writes nothing and
starts nothing. flume host runs the command and commits what it
changes; the command's own process opens no store. `flume host` itself, `flume status`, `flume store` and
a command's help reach nothing more than they ask.

**Settling first.** Every command that acts, `launch`, `message`,
`retry`, `stop`, `finish`, `drop`, `done`, `hibernate`,
`resume`, `take`, `priority`, `tidy`, `wait`, `inbox` and `wake`, settles the
places on the host where something is pending first, unless a caller
keeps watch over the host with `flume settle --every`. A place that
waits only on an answer, its caller's word or a drop is not read then;
the command that acts on it settles it.
`flume status`, `flume list`, `flume clone`, `flume prompt`, `flume store`,
`flume launches` and `flume mcp` only read, `flume status --line` and `flume hook status-line` among
them. `flume open` and `flume relay` settle nothing, and `flume kinds
lock` writes its lock and settles nothing. `flume merge` settles no
place, and does the requests to merge of its drive's store.

## `flume launch`

```sh
flume launch --kind <kind> --name <name> [--title <title>] [--brief <text> | --brief-file <file>] [flags]
```

| Flag | |
|---|---|
| `--kind <kind>` | The kind by its name, `<name>` or `<name>@<version>`, resolved from the launch's `--kinds` file, then the repository's `.config/flume.toml` at the base, then flume's own. Or by its identity, `<source>/<name>` or `<source>/<name>@<version>`, from that source alone: `flume`, `repo`, `launch` or one the host declares ([where kinds come from](/guides/kinds/#where-kinds-come-from)). Required. |
| `--name <name>` | The work's name, which names its branch, `<prefix>/<name>`, and its place, `<kind>--<name>`. Required. |
| `--base <branch>` | The branch the place is cut from and lands on; where none is named, the repository's [default branch](/reference/configuration/#the-repositorys-configflumetoml), its remote's. |
| `--title <title>` | The line that the work lands under, for a reader of the release notes: one line of 1 to 200 characters, kept with the place as given. flume submits the place as `<type>: <title>`, the type the one its [kind lands as](/guides/kinds/#a-kinds-fields). A title that starts with a type of its own, such as `fix: `, keeps it. Where none is given, the title is the place's name in words. A [base place](/guides/kinds/#a-kind-with-no-stages) is submitted as `chore(bolt): <title>` instead, whatever its kind lands as, and with no title it lands under the merge queue's own line ([the line a place lands under](/guides/merge-queue/#the-line-a-place-lands-under)). |
| `--brief <text>` | What the work is, given whole to every stage whose `context` lists `brief` or whose prompt asks for `{{brief}}` ([what a stage starts with](/guides/kinds/#what-a-stage-starts-with)). |
| `--brief-file <file>` | The brief, read from a file once at the launch. |
| `--goals <text>` | The goals, for each stage whose `context` lists `goals`, in place of the repository's. Where none are given they are the repository's, from the file its `[context.goals]` names ([what an agent starts with](/guides/agent-settings/#what-an-agent-starts-with)). |
| `--goals-file <file>` | The goals, read from a file once at the launch. |
| `--rule <name>@<version>` | A rule that the work must keep. flume hands the names to the command of each source that a stage's `context` asks, in the order given ([`[context]`](/reference/configuration/#context)), and reads no rule itself. While a command fails, no agent of such a stage starts and the stage waits ([a stage that waits on its context](/guides/callers-and-waits/#a-stage-that-waits-on-its-context)). Repeatable, up to 100. The place keeps them as given, and flume takes none from the brief's words. |
| `--params-file <file>` | The launch's parameters, read whole from a file once at the launch. flume keeps the file in the place's own folder as `params`, and reads, rewrites and runs no word of it; a command stage's `{{params}}` is its path ([command stages](/guides/kinds/#command-stages)). A file that cannot be read, or is not UTF-8 text, refuses the launch before anything is made. |
| `--kinds <file>` | A declaration of kinds the launch carries, read from disk with its prompts beside it. |
| `--recipient <name>` | A recipient of the place's ends: a terminal's session by its name, or a role's address, `<stream>/<role>`, of any stream, whose run is woken for them. A name no pane holds is sent no notice: its ends wait for it, the place's record kept once it is tidied, until it collects them by `flume inbox` or `flume wait` as that name and confirms them ([the end of a place's work](/guides/callers-and-waits/#the-end-of-a-places-work)). Repeatable. With none, `$FLUME_RECIPIENT`, else the address a standing agent holds where the launch runs in its pane ([the agent's own commands](/guides/roles-and-wake/#the-agents-own-commands)), else the terminal session the launch runs in, else the answerer behind the place's stream ([who answers a place](/guides/callers-and-waits/#who-answers-a-place)). Every stall reaches that answerer too. |
| `--mark <mark>` | A mark the caller finds its places by, given back in status. |
| `--priority <n>` | The place's priority in the host's queue, a whole number, negative allowed; `0` where none is given. |
| `--stall-after <time>` | How long the place may wait on its caller under no hold's words before it is said stalled; five minutes where none is given. |
| `--agent [<stage>.]<field>=<value>` | One setting of every stage's agent, or of one stage's. The field is `program`, `model`, `effort`, `instructions`, `beside`, `session`, `mode`, `keep_open`, `hibernate_after` or `programs`. `model=<name>` gives the agent's model in its program's own name, and `model.<program>=<name>` one entry of a table of programs, several building one table ([the model](/guides/agent-settings/#the-model)). `effort=<word>` gives the agent's effort in its program's own word, as Claude Code's `low`, `medium`, `high`, `xhigh` or `max`, and `effort.<program>=<word>` one entry of a table of programs; a word its program does not take refuses the launch ([the effort](/guides/agent-settings/#the-effort)). A name and a table for the same stage's model, or a word and a table for its effort, refuse the launch naming both, and so does an entry that names no program. `session=<name>` opens the agent in that herdr session whatever its stream's, and `beside` opens it beside a pane before any session. `mode=<mode>` gives one of `plan`, `ask`, `edits` and `full`, and `mode.<program>=<value>` one entry of a table of programs, several building one table. A mode word and a table for the same stage refuse the launch. `keep_open=<time>` gives how long the agent is kept open for an answer once it stops short needing one, as a time, `0` keeping none; a `keep_open.<program>` refuses the launch ([how long an agent is kept open](/guides/agent-settings/#how-long-an-agent-is-kept-open)). `hibernate_after=<time>` gives how long a conversation whose kind hibernates it may idle before flume hibernates it, `0` never; a `hibernate_after.<program>` refuses the launch ([how long a conversation idles](/guides/agent-settings/#how-long-a-conversation-idles)). `programs.<program>.settings.<key>=<value>` gives one top-level key of a program's own settings, several building one entry. Its value is read as JSON where it parses and as the text written otherwise. A nested key, or one key given twice for one stage, refuses the launch. `programs.<program>.file=<path>` names a program's settings file, relative to the working directory, read once at the launch ([a program's own settings](/guides/agent-settings/#a-programs-own-settings)). Repeatable. |
| `--stream <stream>` | The stream the place runs in, one the host's configuration declares or an attached drive's own. Where none is named: the one the host's configuration names for the repository and kind, the repository or the kind, else the stream of the place's drive where an attachment of the host names it, else `default`. Taken at the launch, it holds until a live control's move of the place ([a place's stream](/guides/agent-settings/#a-places-stream)). |
| `--intent <name>` | The intent the place serves, by name, which status gives. It chooses no stream and no account: each start takes its conversation's account, else the pool's strategy's pick. Where none is named, the repository and base name the intent. |
| `--intent-brief <text>` | The words of the intent that `--intent` names, for each stage whose `context` lists `intent`. Where none are given they are those of the claims store the repository binds, where it holds the intent. Words with no `--intent` refuse the launch. |
| `--intent-brief-file <file>` | The intent's words, read from a file once at the launch. |
| `--elaboration <id>` | The elaboration that the place runs, by its id, 32 lowercase hexadecimal digits, for a tool that starts elaborations. The place keeps it to its end, and status gives it. Each claim that the place proposes then carries that id ([a stage that proposes](/guides/kinds/#a-stage-that-proposes)). A launch that names none makes a place of no elaboration. |
| `--drive <id>` | The drive whose store holds the place, by its id. The place takes it where an attachment of the host names it, and the host's own drive, `local`, otherwise, as where none is named. Fixed at the launch: status gives it as the place's `drive`. |
| `--take-up <head>` | The head of the branch that the launch's kind and name give, which the launch takes up, whoever made it: a commit's full id, the branch's head now, as the refusal of a launch over a branch that stands names it. The place is a worktree on that branch at that head, holding the work the branch holds, and no branch is cut; it runs its kind from the first stage ([`flume tidy`](#flume-tidy)). |
| `--id <id>` | An id of the caller's own for this launch: 1 to 64 letters, digits, `_` and `-`. The launch starts once for its id ([a launch asked again](#a-launch-asked-again)). |

The answer is the place's status. A launch is refused whole, leaving
nothing it made, when:

- the place or its directory already stands;
- its branch already stands, unless flume kept that branch for the
  launch's repository, kind and name and the launch names its head with
  `--take-up`;
- flume kept its branch for the launch's repository, kind and name, and
  the launch names no head, or a head that is not the branch's head
  now: the refusal names the branch and its head;
- it names a head with `--take-up` where flume kept no branch for the
  launch's kind and name, its branch standing with no such record or
  not standing at all;
- its `--title` is blank, holds a line break or another control
  character, or has more than 200 characters: the refusal names the title
  and what is wrong with it;
- a `--rule` is not one name, one `@` and one version, each of 1 to 200
  letters, digits, `-`, `_`, `.`, `:` and `/` that starts with a letter or
  a digit, two of them have one name, or there are more than 100: the
  refusal names the rule and what is wrong with it;
- a stage's `context` lists a name that stands for nothing or an entry
  twice, or the repository's `[context]` cannot be read and a stage lists
  an entry;
- a stage with a `context` has a prompt that asks for `{{brief}}`;
- its brief, goals, intent's words or a rule holds a secret, of a start or
  of a known form: the refusal gives its line and its length, and does not
  repeat it;
- the kind resolves to no declaration, or a declaration cannot be read;
- the kind names a source the host does not declare, or one whose file
  cannot be read, or a version its source does not hold;
- a kind from a source on the host is recorded in no lock, or its
  content's hash is not its lock's;
- the two locks give a kind two hashes, or a lock the launch needs
  cannot be read;
- the kind asks for more than flume runs, such as a stage with no agent
  or several;
- the kind lands and the repository binds no merge queue, or reads a
  change and binds no change tool;
- a stage's prompt asks for `{{brief}}` and the launch gives none;
- a command stage's command asks for `{{params}}` and the launch gives
  no parameters;
- the name gives no valid branch;
- the base's current revision cannot be read, a failed fetch among the
  causes;
- a declaration sets `env`, `keep_open` or `hibernate_after` in an
  agents table, or a
  setting names a stage the kind lacks, or a program no agent profile
  runs;
- a program's own setting is a key its agent profile reserves for
  another setting, holds a value shaped as a credential, or is given
  for a program whose profile takes none;
- the stream is one the host's configuration does not declare;
- the stream's multiplexer names no terminal profile flume carries,
  while a launch on another stream runs;
- it finds no recipient: no `--recipient`, no `$FLUME_RECIPIENT`, no
  terminal session it runs in, and no role standing behind its stream;
- it names no recipient, `$FLUME_RECIPIENT` is unset, and it runs in the
  pane of an agent its sources give more than one address, naming the
  agent and each address;
- it would take its stream's answerer, and two roles stand behind the
  stream, naming both;
- it names a role's address that no source declares, or two declare,
  and no role stands behind its stream to take its questions;
- it gives an `--id` that is not 1 to 64 letters, digits, `_` and `-`,
  or gives one on an attached drive, whose launches have their offers'
  ids, or where a store that may hold the id cannot be read.

```console
$ flume launch --kind deploy --name x --brief x
refused: the kind deploy resolves to no declaration
$ flume launch --kind chore --name 'bad..name' --brief x
refused: the name bad..name gives no valid branch: chore/bad..name
$ flume launch --kind fix --name one --brief x --rule names-are-lowercase
refused: the launch's rule "names-are-lowercase" names no version: a rule is <name>@<version>, and a launch names each once
```

A launch whose branch, `<prefix>/<name>`, stands already is refused until
it names the branch's head, and then takes the branch up at that head,
whether flume kept the branch or someone made it with git:

```console
$ flume launch --kind fix --name one --brief x
refused: the branch fix/one that flume kept for fix--one stands at 5598233e9f0c2b3a5598233e9f0c2b3a5598233e; a launch takes it up only where it names that head
$ flume launch --kind fix --name one --brief x --take-up 5598233e9f0c2b3a5598233e9f0c2b3a5598233e
launched ~/.local/share/flume/places/f5f5e14159a8/fix--one
~/.local/share/flume/places/f5f5e14159a8/fix--one: fix@1 (flume), live
  branch fix/one from main, head 5598233e9f0c2b3a5598233e9f0c2b3a5598233e
```

Every launch that is not refused is taken: one that finds the host at
its bound waits for room, and the answer says so.

### A launch asked again

A launch with an `--id` starts once for its id, so a caller that got no
answer asks again with the same words. Asked again, flume starts nothing
and answers with the place that the id has, though it ended:

```text
the launch try-1 started already, at 2026-12-12T09:15:00Z, as the place 0af7651916cd43dd8448eb211c80319c of the drive local; nothing was started
```

Under that line come its kind, name and base, how it ended, what differs
in this ask, and the place's status while this host holds it. With
`--json` the answer is `{"already_launched":{…}}`: `launch_id`; `place`,
the place's id in flume's store; `drive`; `launch` and `end`, as
[`flume launches`](#flume-launches) gives them, `end` null while the work
goes on; `status`, null where this host holds the place no more;
`mismatched_fields`, each of `repository`, `kind`, `name`, `base`,
`brief` and `rules` in which the ask differs; and `brief_compared`,
`false` where the place is held no more, so neither its brief nor its
rules could be compared.

A refusal before anything is made leaves the id free. After any end the
id is spent, and a new try takes a new id.

## `flume status`

```sh
flume status [<place>] [--line | --binding]
```

With a place, its status; with none, every place on the host. The
host's `flume host` answers it, so `flume status` starts no process of
its own; where no `flume host` runs, `flume status` is refused, naming
the socket it asked. Each place gives:

- its line, the one `--line` prints;
- its title, after the type that its landing shows, as `Title: fix: a
  long line wraps`; or, where its launch gave none, what it lands under
  instead: its name in words, or for a base place the merge queue's own
  words;
- its kind, version and origin, and its phase, live or tidied;
- its kind's identity, where it came from, and for a package its hash
  and the lock that recorded it;
- its branch, base and head, and where the base's revision was read:
  where its merge queue lands it, at `origin`, or the local branch's,
  with why;
- whether each readiness step passed or failed, with the last ten lines
  a failed step printed, its terminal escapes stripped;
- each stage's state and starts;
- its current agent's identity, program, settings with their layers
  and state, and whether it started, is asking or has its own work
  running;
- its current agent's own settings, each with its layer and its file,
  the keys left out of each file with their owners, and how they were
  passed;
- whether the deliverable exists, and a change's tasks;
- its submission;
- what it waits on, since when and in whose words, and whether it is
  stalled;
- each entry of its stages' `context` that nobody gives, with why;
- where its goals and its intent's words came from: the launch, the
  repository or the claims store, whose words come without the intent's
  signals, which it does not hold;
- its stream, its label and its intent, its current agent's account,
  the multiplexer and the session it opened in, each move between
  accounts, and each start that began without its settings;
- its priority, recipients and ends, and what flume could not
  read, among it each message of a hook, in the place's own folder, that
  does not read or that still waits
  ([the messages of the hooks](/reference/state/#the-messages-of-the-hooks)).

What the merge queue holds is read at each ask, within 10 seconds for
the whole answer. Where the merge queue gives no answer by then, a place,
a checkout or a repository gives that part as it was last read, under a
line that says so:

```text
the merge queue's part is as last read 60s ago: sluice overview: sluice host did not give its answer within 10s, the most a client waits on its socket
```

With `--json` that part carries `last_read`: `at`, when it was read, in
seconds since 1970, `age`, how many seconds ago that was, and `words`,
why there is none newer. It is left out where the merge queue answered.
Where flume host has read nothing since it started, the part could not
be read, and says why.

A place whose work is over, landed, dropped or done, is not read again
while nobody asks for it by name. Its status says when it was read, in the
computer's own time zone:

```text
as read at 2:10 PM
```

`flume status <place>` reads that place anew. With `--json` the place
carries `read_at`, in seconds since 1970. Before flume removes a worktree or
a branch, it reads git again, whatever the status says. A commit made on the
branch of a landed place after its landing keeps the place until the base
holds its change.

The host part gives the agents running, the bound, the room and the
queue, with the starts behind each count, `holding` with `--json`: each
start's place, stage, identity, its stage's state, its stream, label and
account, and its observation. Each count is the number of its starts,
from one reading of the host's starts, so a start closed delivered or
never begun whose agent still runs is among them until its agent exits.
Each stream's part gives its session, its multiplexer, view, terminal
app and title, each with where it came from, and its labels, each with
its starts under it, then each label a start ran under that the stream
gives no share, with its starts, then the starts of no label, each by
its place and stage, its account and its observation. The host part says
the name that the computer goes by, `computer` with `--json`, given by
its [attach](#flume-host-attach) or by the operating system, and once
which kinds its settings take
([`[host]`](/reference/configuration/#host)), `kinds_taken` with
`--json`, left out where they take every kind. flume host says both
lines as it starts:

```text
  this computer's name is studio-deploys
  this computer's settings take only timber/publish and timber/apply
```

Each stream's labels read:

```text
    label operation: owed 2, reserved 0, 2 agents running, 0 waiting
      deploy--d1 work on work/work-1: lives, working
      deploy--d2 work on work/work-2: lives, waiting
    no label: 1 agents running
      research--r1 work on no account: lives, working
```

Each account's line in its pool's part names the starts on it:

```text
    work-1 (agent): 1 agents running of 3
      holding deploy--d1 work
```

Under it comes a line for each drive for which a live control paused
the stream or drains it, each with its control and since when; with
`--json`, the stream's `controls`, each with its `drive`, its `paused`
and its `draining`, each a `control` and its `at`, left out where none
is. A stage waiting for room gives the one reason that holds it after
`waits:`, in place of what it is short of: a process of its
conversation, a pause, room, an account, else its turn, with how many
stages ahead of it can start. A stage that waits on a pause gives `a
pause`, `paused` with `--json`, naming the stream, the drive and the
control. Each stage of the stream's places that waits on its caller's
word follows as `waiting on its caller:`, with `waits:` and its hold's
words or its readiness's failed step.
Then come each pool's part, each source of kinds the host declares with
the kinds it holds or why it cannot be read, each base's count and the
role addresses with ends pending. Every address an agent already holds
is there too, with its agent, its session and where that came from, and
what the multiplexer found there when asked. Each multiplexer the host binds gives
what a tidy kept there. Then comes the host's configuration: whether
its local layer was taken, each value it set and each key passed over
with its pin. Last comes the host's watch: a caller keeping it, with
the bound it stated and when its newest settle began, or no caller
keeping it, and since when where one did. With none, the places where
something is pending move on at flume's commands, and a place when its
agent goes quiet. Under that line it gives what the terminal's own configuration
lacks for flume's plugin there, such as herdr's key for the popup, in
words you can act on.

**`--line`** gives each place's one line and nothing else, reading only
what a line holds: the place's state, the change at its head and
its agent's own record. It calls no terminal and no merge queue. Each
line holds the place, its kind and version, its current stage with a
repeating stage's group, how many times that stage started, a change's
tasks ticked and the place's state. A part the place has none of is
left out:

```console
$ flume status --line
change--parser · change@2 · code 1/2 · run 1 · tasks 0/3 · working
fix--the-parser-reads-tabs · fix@1 · code · run 2 · waiting on an answer
```

**`--binding`** gives, beside the places, the repository the command
runs in, or the one `--repository` names, as it holds its default
branch: the `[profiles]` table of its `.config/flume.toml`, the merge
queue it binds and whether that queue lands the default branch, each
source of [context](/reference/configuration/#context) with the file
that sets it and the program that its name finds, and each kind flume can run there, whether it lands and why a launch of it there
would be refused. It reads the branch as the host's copy of `origin`
last fetched it, else the repository's own, gives that copy's age, and
fetches, writes and launches nothing. Where `origin` moved since, run
the merge queue's refresh first, `sluice refresh` under sluice, which
brings the host's copy up. Where the merge queue is not ready, it names
what is missing:

```console
$ flume status --binding
no place stands on this host
…
repository /src/app
  binding: read at main (4f1c2a9, origin as last fetched) from .config/flume.toml
    place: none
    change: openspec
    merge_queue: none
  merge queue: not ready: .config/flume.toml at main (4f1c2a9) names no merge_queue in its [profiles]
  context handbook: handbook print, running /opt/bin/handbook; set in .config/flume.toml
  kinds:
    flume/fix@1 lands; refused: the kind flume/fix@1 lands, and no merge queue lands it: …
```

A caller about to launch reads it to offer only a kind the repository
can run. `flume host`'s `status` and `subscribe` asks take the same
report for each folder their `repositories` names. The Claude Code
plugin's `setting-up-flume` skill writes the `[profiles]` table from it.

The words are the ones status gives each place, the herdr plugin's
sidebar and popup show, and every agent's status line pins under its
prompt ([the status line](/guides/claude-code/#the-status-line)
lists the states). With `--json` the answer is
`{"lines":{"lines":[…]}}`, each line with the fields of status's
`line`.

flume reads each fact where it lives when asked, and keeps none
between asks. The [state reference](/reference/state/) lists the
JSON fields.

## `flume list`

```sh
flume list [--all]
```

A line for each place on the host and each stream its configuration
declares, for a person to see at a glance what flume holds and what
`flume open` can show. A place that landed or was dropped has nothing
left to open, so the list leaves it out; `--all` lists every place,
those among them. It needs no repository and always exits `0`. `flume
status <place>` gives a place's every fact.

Each repository's path stands on a line of its own, its places' lines
under it. A place's line is `<kind>--<name> · <stage> · <state>`, the
stage its line names, without a repeating stage's group, and the state
in the words its line gives it. A place that is not live names no
stage. A place whose launch gave a title has it after its name, cut to
the room there on a narrow terminal, and left out where fewer than 12 of
its characters fit; the name is never cut. Then come the parts that hold:

- whom it waits on: `waits on its caller`, where its next move is its
  caller's, stalled or not; `waits on the host`, where a stage waits for
  room; `waits on its session`, where a stage waits while a process
  runs the conversation its start would carry; or `waits on the merge
  queue`, where it is submitted;
- what keeps a place whose work is over, in a word: `kept by <step>`,
  the teardown's step that failed, such as `sluice release`; `kept
  holding work`, `kept holding a lock` or `kept holding work and a
  lock`; `kept while its agent runs`; `kept while its session runs`,
  while a process runs its conversation; or `kept unread`. A place removed
  whose branch and record are still to go reads `being tidied`, and a
  tidied place kept for an end pending reads `tidied`. A
  place that landed or was dropped shows these only under `--all`; a
  place its caller declared done shows them always.

After the places, under `streams`, comes a line for each stream, in
status's order, `default` among them: `<stream> · session <name> ·
<runs>`. The session is the stream's own, which `flume open` shows by
its name: the stream's `session`, else its name, and, for `default`
naming none, the multiplexer's own, named as the multiplexer names it. The last part is
`runs`, `not running`, `not read` where the multiplexer could not be
read, or `no profile for <multiplexer>` where the stream's multiplexer
names no profile flume carries. Then comes `session <name> · <runs>`
for each other session the stream names for a kind or a stage, each
once, so the line names every session a person can open for the
stream. Where no multiplexer was asked, the sessions come first and
`no profile for <multiplexer>` once after them. Under the printed
command, which holds no session, a stream's line reads `<stream> · no
session`. A host with no places to list prints `no places` before `streams`.

```console
$ flume list
/home/you/src/parser
  change--tabs-are-read-as-spaces · design · working
  fix--a-long-line-wraps · code · waiting for room · waits on the host
/home/you/src/site
  change--the-search-is-rebuilt · construct · waiting on an answer · waits on its caller
streams
  work · session work · runs
  personal · session personal · not running
  default · session flume · runs
```

With `--all`, the places that landed or were dropped are listed among
the others, in the same order:

```console
$ flume list --all
/home/you/src/parser
  change--tabs-are-read-as-spaces · design · working
  chore--the-docs-are-moved · landed · kept by sluice release
  fix--a-long-line-wraps · code · waiting for room · waits on the host
  fix--the-old-parser-is-removed · dropped · tidied
/home/you/src/site
  change--the-search-is-rebuilt · construct · waiting on an answer · waits on its caller
streams
  work · session work · runs · session work-design · not running
  personal · session personal · not running
  default · session flume · runs
```

The list reads each place's state, and a live agent's asking mark
from its own record, and asks each stream's multiplexer once whether
each of its sessions runs, all of them in one reading. It reads no worktree, head, deliverable, change or
submission, asks no merge queue, and starts no session. None of a
place's long words, a stop-short's, a failure's or a
teardown's, is in its lines or its JSON. It says what the last settle
left: where no caller keeps watch over the host, places move on only
at flume's commands and their agents' quiet. It settles, starts, sends and writes nothing.

With `--json` the answer is `{"list":{"places":[…],"streams":[…]}}`,
the same lines, without the titles, and their parts, each `title` among
them. The [state
reference](/reference/state/#the-answer-of-flume-list-json)
lists the fields.

## `flume clone`

```sh
flume clone <owner/name>
```

The folder of the host's one clone of the repository at the address
`<owner>/<name>`, and when that clone was last fetched. A program that
needs the clone asks flume for it, and keeps no rule of its own of
where the clone lies. The folder is `<clones>/<owner>/<name>`, where
the bare repository `<clones>/<owner>/<name>/<name>.git` stands under
the root of clones that the host's configuration names
([`[host] clones`](/reference/configuration/#host)), the folder
flume host launches an offered repository's places in. It needs no
repository to run in.

When the clone was last fetched comes from the record of the host's
fetcher ([`[host] fetcher`](/reference/configuration/#host)):
each remote's copy of the clone, with when its last answered fetch
began and ended, a refusal that stands since, and its age, the seconds
since that fetch began. The clone was last fetched when the newest of
those fetches began. The command reads the clone and the fetcher's
record alone: it fetches nothing, calls no remote and starts no git.
Its answer is the same in form whichever fetcher the host binds.

For a person it prints the address and the folder, then a line for
each copy as `flume status` prints it, or why the copies could not be
read:

```console
$ flume clone acme/atlas
acme/atlas: /home/you/clones/acme/atlas
  copy of origin: fetched 3m ago, at 2026-12-12T10:00:00Z
```

A repository the host keeps no clone of is an answer too, and exits
`0`, as an address that is not one owner and one name does:

```console
$ flume clone acme/gone
acme/gone: no clone on this host
```

With `--json` the answer is `{"clone":{…}}`, each field written,
`null` where it is none:

| Field | |
|---|---|
| `repository` | The address, as asked. |
| `folder` | The folder of the host's clone, `<clones>/<owner>/<name>`; `null` where the host keeps no clone of it. |
| `fetched` | When the newest answered fetch of any of its remotes began, in RFC 3339; `null` where none was answered or the copies could not be read. |
| `copies` | `{"read":[…]}`, each remote's copy with its `remote`, `began`, `ended`, `refused` and `age` in seconds, each `null` where it has none; or `{"could_not_read":<words>}`; `null` where there is no folder. |

```json
{"clone":{"repository":"acme/atlas","folder":"/home/you/clones/acme/atlas","fetched":"2026-12-12T10:00:00Z","copies":{"read":[{"remote":"origin","began":"2026-12-12T10:00:00Z","ended":"2026-12-12T10:00:02Z","refused":null,"age":180}]}}}
```

```json
{"clone":{"repository":"acme/gone","folder":null,"fetched":null,"copies":null}}
```

It exits `1` only where it could not ask: where no flume host answers,
or flume's core could not be built.

## `flume prompt`

```sh
flume prompt <place> <stage>
flume prompt <place> <stage> --start <n>
```

The [standing prompt](/guides/agent-settings/#what-an-agent-starts-with)
that the stage's agent would start with, then the exact prompt the stage
would be sent at its next start, every part filled, with nothing
started, sent, settled or written. With `--json` they are apart, as
`standing` and `text`; for a program with no way to take a standing
prompt, `text` begins with it. A prompt that asks for a part with nothing
to fill it is refused, naming the part.

With `--start`, what the agent of an earlier start was given, as it was
sent: the standing prompt and the first prompt of its first session and of
each resume, then each message, amendment and answer that it got later,
with its time and who sent it. No source is asked again, so a text stands
as the agent got it even where its source changed since. The place's own
folder holds these texts, and they go with the place. A start of an older
Flume that kept no standing prompt says so. Each prompt has a line that
names what it is made of, as the goals, the kind with its version, and the
brief; with `--json`, `parts` says where in the text each stands.

Flume shows `<secret>` in place of each secret that it finds, and says so:
the agent got the whole text. In a text that no member signed, it also
hides what only looks like a secret. A secret of no known form can still
stand.

It is what Flume gave the agent, and no more: the agent program's own
instructions and tools aren't in it.

## `flume intent`

```sh
flume intent [<place>]
```

The intent that a place serves: its name, its words and each claim
accepted under it, by name and version. With no place named it reads the
place `FLUME_PLACE` names, so an agent flume started runs it bare to read
again what its work is for. The words are those the place keeps, else
the claims store's as it holds them now, with their version. The claims
are read from the store at each ask; where they cannot be read, it gives
the words and says why. A place that serves no named intent is refused.
It changes nothing.

Ahead of it stands the standing prompt that its agent would start with,
where it has one: the texts of its stage's `context` and its instructions
([what an agent starts with](/guides/agent-settings/#what-an-agent-starts-with)).
flume asks the sources as a start does. Where one cannot be asked, the
command is refused with why.
A program that takes no standing prompt has it at the head of the
prompt itself.

## `flume message`

```sh
flume message <target> <words> [--answers <key>]
```

The target is a role's address where it is `<stream>/<role>`, each part
a word and neither `.` nor `..`, and otherwise a place, named as every
command names one; `./east/planner` names a place's location.

To a place, it records the words at once as a delivery to the address
of the place's agent, `place/<kind>--<name>/<token>`, whatever the agent
does, and has flume host settle the place. A notice of one line then
tells the agent, which reads the words by [`flume inbox`](#flume-inbox)
and confirms them. The answer gives the message's key and the place's
status, whose `messages` say whether each waits, was noticed or is
confirmed ([a message to an
agent](/guides/callers-and-waits/#a-message-to-an-agent)). No bound
passes on a message. It starts and ends no agent, and moves no stage but
one it answers or resumes. A target of the agent's address itself is
taken too. A place that does not stand, whose work is over, or that runs
no agent, as a base place, is refused, recording nothing.

To a place whose stage hibernates, the message resumes it at once: a
fresh agent carries the stage's own session, its prompt everything it
has not read, and flume answers with the place's status
([`flume hibernate` and `resume`](#flume-hibernate-and-resume)).

To a role's address, it records the words at once as a delivery to the
address, keyed `message/<stream>/<role>/<token>`, its first line naming
who sent it, and answers with the key, the address and what it found:
the address's run woken, live or waiting, its standing agent, carried
to another host, or its notice posted. It wakes the address's run
where none stands. The message waits at the address, with no bound,
until the address's session, told by a notice, reads it and confirms it
([a message to a role](/guides/callers-and-waits/#a-message-to-a-role)).
An address no source declares, two declare, or whose stream the host
does not declare is refused, recording nothing, and so is `--answers`
with an address.

`flume tell`, the command's earlier name, runs as `flume message`.

To a stage that ended short needing an answer, while its agent is kept
open for it, the message is the answer. flume types the question and the
words into that agent's session and records the answer on the
stop-short. The stage carries on there under the same start
([the answer in its session](/guides/callers-and-waits/#the-answer-in-its-session)).
Where its agent hibernated at the end of that time, the message is the
answer too: flume records it on the stop-short and resumes the agent's
session with the question and the words. Once the agent is let go
otherwise, only a retry answers, `flume retry <place> --words <answer>`,
as status says, and a message waits for the session the retry starts;
one that names the stop-short by `--answers` is refused, naming the
retry.

`--answers <key>` names the stop-short the words answer, by the key the
inbox and status give it, as `stage/construct/1/ended-short`. flume
takes the answer only while the place waits on that stop-short and no
answer was taken for it, and otherwise refuses with nothing typed,
naming the answer taken, who gave it and when, or the move the place
waits on now ([the answer's key](/guides/callers-and-waits/#the-answers-key)).

## `flume retry`

```sh
flume retry <place> [--stage <stage>] [--words <words>] [--answers <key>] [--force]
flume retry <place> --submission
flume retry <place> [<stage>] --ask-back --words <words> [--picked <json>]
```

| Flag | |
|---|---|
| `--stage <stage>`, or `<stage>` after the place | The stage to start again; the current one where none is named. The stages after it run again in order. |
| `--words <words>` | Words for the stage's agent, after the words its stage was sent back with and the question it stopped on; the answer, to an agent kept open for it. Kept until an agent has read them, and refused where none would. |
| `--answers <key>` | The key of the stop-short the words answer, as the inbox and status give it. Taken only while the place waits on that stop-short, once, with words and naming its stage; refused otherwise, before any agent is ended, naming the answer taken, who gave it and when, or the move the place waits on now ([the answer's key](/guides/callers-and-waits/#the-answers-key)). Or the key or the id of the question of another wait, a lost stage's among them, with no words needed: taken only while that question takes a retry, so a second retry naming it starts nothing. |
| `--force` | End an agent of the place that is not quiet. |
| `--submission` | Submit the place's head again, starting no agent. Refused while a stage of the kind is still to come, naming it. |
| `--ask-back` | Ask back on the question that the stage's agent stopped short with, in place of an answer: `--words` says what you ask. |
| `--picked <json>` | What you had picked in the set before you asked back, in the form of its answers (`flume answered --help`). It is kept beside your words, and is no answer. |

A place runs the agents of one stage entry at a time. A retry ends each
agent that runs in the place first, as `flume stop` ends one, each
recorded stopped, then starts the stage with a fresh agent and ends a
hold on it. An agent that is not quiet is ended only with `--force`:
without it, the retry is refused and nothing is ended. A retry of a
command stage, by its path or its session, ends its run with no
`--force` and runs its command again; one with `--words` is refused,
since a command takes no prompt
([command stages](/guides/kinds/#command-stages)). It never ends
an agent whose stage has started or begun: the retry is refused, forced
or not, naming the agent, and `flume stop <place>` ends it first.

A retry with `--words` naming a stage that ended short needing an
answer, while its agent is kept open for it, is the answer instead. It
starts and ends no agent. flume types the question and the words into
that agent's session once it waits, within ten minutes, and
records the answer on the stop-short. The stage carries on there under
the same start. An answer the agent does not take is refused with nothing
recorded, and the stage still waits
([the answer in its session](/guides/callers-and-waits/#the-answer-in-its-session)).
A retry with no words runs as above, the question alone in the fresh
agent's prompt.

A retry with `--words` naming a stage whose agent hibernated waiting on
its answer is that answer: it resumes the agent's session with the
question and the words, its starts unchanged. A retry of any other
hibernating stage starts it afresh, carrying no conversation. Where that
stage is a talk, or its resume waited for room, the answer names the session
that was left, which `flume resume` would have gone on with, and the
transcript of that session is kept.

A retry with `--ask-back` ends the question with no answer and gives your
words to the agent, in its session as an answer goes. The agent is told
that nothing is answered, and how it asks the same set again with a reply.
What the stage made before you asked back still counts. It is refused
where no agent asked anything, as where flume ended the stage itself, and
where `--picked` names an option or a question that the set does not have
([asking back](/guides/callers-and-waits/#asking-back)).

On a place of a statechart kind, `--stage` names one session by its
name, as `stages.test#1/2`, and starts that session again alone: the
other sessions of its entry work on, every other agent of the place is
ended first, and no stage after it is run again. A session of an entry
that is over, as `stages.test#1/2` once `stages.test#2/1` runs, is
never retried: the retry is refused, forced or not, naming the entry
that works and its retry, `flume retry <place> --stage stages.test#2/1`,
or, where no entry works, the decision standing and its answer.
`--stage` naming an agent stage by its path, as `stages.test`, is
refused, naming its sessions, each retried by its own name; naming a
command stage by its path runs its newest run again. The statechart decides where the run goes
next, never a retry.

A retry with `--words` is refused, ending and changing nothing, where
it names the submission or a command stage. Where readiness fails again,
it is refused with the step that failed and its words are kept for the
next retry with none
([retrying](/guides/callers-and-waits/#retrying)).

A retry with `--submission` answers by what became of the submit:

| The submit | The answer | Exit |
|---|---|---|
| the merge queue took the place's head, gave its open entry back, or holds it landed | done, with the place's status | `0` |
| a stage of the kind is still to come | refused: `not submitted: <stage> is still to come`; nothing is sent or kept, and flume submits the place by itself once each stage has delivered | `1` |
| the merge queue refused it, or flume could not make it | refused, with the words | `1` |
| flume host gave no answer | refused: it is not known yet whether the submit was made, and `flume status <place>` says once a settle has read it | `1` |

A submit that the merge queue takes and decides at once, as in conflict
with the base, answers done.

## `flume answer`

```sh
flume answer <place> <region> <answer>
```

Answers the decision standing at a region of a statechart place's
statechart. The region is its path, as status gives it with the
decision, and the answer is one of the words the decision takes. flume
records the answer with who gave it, the recipient the command runs as,
and when, and the place's next settle gives it to the statechart, which
applies it once. One answer is applied each settle, the oldest first.

The answer is a retry of the entry the decision offers. Before it is
recorded, each agent that runs in the place is ended as `flume stop`
ends one; while one is not quiet, the answer is refused, recording
nothing, naming the agent and `flume stop <place> --force`, which ends
it first.

The answer is refused, recording nothing, where the region carries no
decision standing, naming the regions where one does, and where an
answer given that decision is not yet applied, naming that answer, who
gave it and when. A place of a simple kind has no decision, and its
answer is refused. An answer that holds a secret, or what looks like
one, is refused too, with its line and its length and not the value.

## `flume stop`, `finish`, `drop` and `done`

```sh
flume stop <place> [--force]
flume finish <place> [--owes-nothing] [--force]
flume finish <place> --later-stages <run|skip> --boom-entry <number> [--by <name>] [--force]
flume drop <place> [--force]
flume done <place> [--force]
```

| Command | Ends the agent, then |
|---|---|
| `stop` | nothing more: the stage waits for a retry or a drop |
| `finish` | the conversation, or the stage that waits on its question, counts as delivered; the `manual` last stage of a kind that lands, which delivered, is finished, and the place is submitted; a statechart's `manual` stage with another after it, which delivered, passes, and the next stage starts |
| `drop` | starts nothing more and tidies the place |
| `done` | declares the work complete and tidies the place; refused for a kind that lands |

`drop` also withdraws each claim that the place proposed under its own id
and that a person did nothing on yet, in the name that proposed it. It says
so first: "Its 2 rules that wait are taken back." A claim that a person
answered, or wrote a note on, sent or not, stays. An open elaboration goes
on after a drop of its place, so what waits for you there stays, and only its
drafts are withdrawn: what its agent proposed and the place never waited with.
Where Boom
cannot be read,
the drop still stands: flume keeps the place, `flume status` says that
the withdrawal is still owed and why, and each settle asks it again. A
place that a newer try of its launch replaces keeps its drafts for the
next agent.

A `finish` of a `manual` stage holds for the commit at the branch's head when
you give it. Where another commit comes before the next stage starts or the
place is submitted, `flume status` says that a commit came after your word,
with both commits, and the place waits for `flume finish` again. Where the merge
queue took that later commit already, flume takes it out of the queue and tells
you. While the branch stands at the commit that you finished, that `finish`
stands, whatever older entry the queue still has: flume submits your commit in
its place. If the later commit landed first, the status says so, the place
stays, and your `flume finish` ends it. A `finish` also holds for each commit
before the one it was given at. It is refused while that head cannot be read.

Each ends an agent only once it is quiet, unless `--force` is given.
A place runs the agents of one stage entry at a time, since a retry and
an answer to a decision end each agent of the place first, so `stop`
names no entry.
`stop` waits on no other place: it answers once the agent has ended, or
says why it did not end and what to do.
Under the printed command flume cannot end an agent, and the act is
refused until the agent's session ends where it runs.

A place whose stage hibernates has no agent to end. `stop` ends its
hibernation and the stage reads stopped, or, where it waits on its
answer, leaves it waiting with its close read stopped, so nothing
resumes it. `finish` counts a hibernating conversation delivered, and
`drop` and `done` end its work.

`finish` also takes a stage that stopped short on a question, when you
want nothing more of it. Its agent is asked nothing and ended, and the
stage counts as delivered with what it made since it was entered, before
or after an answer. `finish` is refused, and `--force` does not change it:

- where the stage's deliverable does not exist, unless you say
  `--owes-nothing`: the refusal names what is missing, and the option
- where a file that git tracks holds an uncommitted change, with
  `--owes-nothing` or without: the refusal names the file
- while an answer to the question is being taken
- for a stage that delivers claims, and where versions of the place wait
  on the person

`--owes-nothing` says that nothing is left for the stage to do. The stage
then ends `finished` with no deliverable made, never `delivered`, and its
end names who said so. The place goes on from its head as it stands: the
next stage starts, or the place is submitted. Where its branch holds
nothing that its base lacks, the place is over as `done` and nothing is
submitted. A stage whose deliverable exists counts as delivered all the
same.

A place of an elaboration is refused a `finish` that gives no facts of a
close, with `--force` too, since the end of a place ends no elaboration.
Close the elaboration on its page or with Rollway's command. On a drive
with no cloud, Rollway's command runs `finish` with both facts:

| Option | What it gives |
|---|---|
| `--later-stages <run\|skip>` | whether the stages after the talk run; `skip` ends the place at once, as dropped |
| `--boom-entry <number>` | the newest entry of Boom's log as the elaboration closed, or `0`; a note sent in a later entry opens the elaboration again |
| `--by <name>` | who closed it |

One of the first two alone is refused, and so are both on a place of no
elaboration. The first close of a place counts, and a second one changes
nothing. [What a close does](/guides/callers-and-waits/#closing-an-elaboration)
is the same from the page and by `finish`.

`drop` first withdraws what the merge queue holds of the place
([A dropped place leaves the queue](/guides/merge-queue/#a-dropped-place-leaves-the-queue)).
Where the work landed first, its answer says so, with the commit, in
`landed` of `tidy` in the JSON form, and the place is over as landed.

## `flume hibernate` and `resume`

```sh
flume hibernate <place> [--force]
flume resume <place>
```

`hibernate` ends the agent of the place's current stage once it is
quiet, `--force` ending one that works, and keeps its session. The
stage reads `hibernating`, neither ended nor moved on, its room and its
account free, and counts no start. It is taken only for a stage whose
kind hibernates it ([a stage's fields](/guides/kinds/#a-stages-fields)),
and refused for any other, for a place with no live agent, and, unless
forced, while an answer is being handed to the agent, or while an end at
its address is unread or a message there unconfirmed, whose key the
refusal names; neither refuses it where the place waits on an answer.
flume also hibernates such a stage on its own: a conversation once it
idles its
`hibernate_after` ([how long a conversation
idles](/guides/agent-settings/#how-long-a-conversation-idles)),
and any such stage's agent kept open for an answer once its time
passes.

`resume` starts the hibernating stage again in its own session: one
fresh agent, named `<stage>:<start>.<resume>`, on the account the
hibernated agent ran under while that account is usable. It waits for
room, and while a process runs the session, as a lost conversation's
retry does. Its prompt is flume's words that the session resumes, then
the way to stop short. A message resumes it with everything it has not
read, each item with how long ago it was recorded, and an answer to the
stop-short its agent waits on with the question and the answer. Where
no account reaches the conversation, or its transcript is gone, the
stage starts afresh, saying why. A resume of a place with nothing
hibernating is refused, naming the place.

## `flume take`

```sh
flume take <place>
```

The base place takes its base in through the merge queue: flume submits
the base, by name at the revision where the merge queue says it lives,
to the base place's branch, from the repository, with no wait on the
verdict. The merge queue merges it with the base place's checks and no
agent, and only a conflict or a failure launches the base place's fix
([taking its base in](/guides/merge-queue/#taking-its-base-in)).
The answer is the place's status, its `take` naming the take's number,
its submission, the revision taken and its state.

A take is refused, naming why, for a place that is no base place, while
the base place's submission is open or its fix is live, and once its
work is over. Asked while a take is open, it answers that take and
submits nothing.

## `flume amend`

```sh
flume amend <place> --amendment <file> [--json]
flume amend <place> --claim <name>@<version> --replaces <name>@<version> --change <words> [--id <id>] <words>
```

Gives a place's work an amendment. A claim that rests under the place's
unit got a newer version, and the unit's words changed with it. flume
keeps the amendment with the place, whole and in the order that they
come, and gives it to the place's agents ([an amendment of the
unit](/guides/callers-and-waits/#an-amendment-of-the-unit)).

`--amendment` takes a whole one from a file, or from standard input for
`-`, and keeps it as it is. It holds exactly these fields:

```json
{
  "id": "5f0c91b7d245ae0c91b7d245ae0c91b7",
  "follows": null,
  "made_by": null,
  "claims": [{ "claim": "a-lock-is-one-files@5ae0c91b7d24", "replaces": "a-lock-is-one-files@4f0d6b7c8a91" }],
  "words": "The unit's new words, whole.",
  "change": "What to change in the work."
}
```

- `id`: 32 lowercase hexadecimal digits, made at random.
- `follows`: the id of the amendment before it, or `null` for the first.
- `made_by`: the planning run that made it, by its place's id in flume's
  store, or `null` for a person's own.
- `claims`: at least one claim, each with its newer version and the
  version that this replaces, as the claim's name, `@` and 12
  hexadecimal digits.
- `words` and `change`: 1 to 8000 characters each. Both may name a path of
  the computer. flume keeps it as written, and the agent reads it so. The
  drive's store holds it too, so it reaches the drive's cloud.

The other form is a person's own. Its last argument is the unit's new
words, whole. `--claim` and `--replaces` repeat, in pairs. flume draws
the id, unless `--id` gives it, and has the amendment follow the newest
one that the place keeps. Its answer gives the id and says which agent
gets the amendment next. Where the merge queue has the work, it says
that the work can land without the amendment:

```console
$ flume amend fix--parser --claim a-lock-is-one-files@5ae0c91b7d24 --replaces a-lock-is-one-files@4f0d6b7c8a91 --change "Take the lock on the file." "Lock the file, and not its folder."
kept the amendment 5f0c91b7d245ae0c91b7d245ae0c91b7: no agent has it: it waits for the running agent's confirm
```

The command refuses an amendment past this form before it asks flume
host. It names the field or the argument with its limit, and never
repeats the value. The same id again writes nothing and gets the same
answer, so the command is safe to run again.

With `--json`, both forms print the published answer alone, and nothing
of the amendment's words:

| Answer | Exit | What it says |
|---|---|---|
| `{"answer":"kept","queued":false}` | 0 | flume keeps it with the place. With `queued` `true` the work was in the merge queue as it was kept, so it can land without the amendment |
| `{"answer":"refused","reason":"landed"}` | 1 | the place's work landed; `ended` where its work ended in another way |
| `{"answer":"not_kept","reason":"secret_in_words"}` | 1 | the amendment itself keeps flume from holding it, and the same id never gets another answer until its fault is gone |

The reasons of `not_kept` are:

- `secret_in_words` and `secret_in_change`: the words hold a secret, of a
  start or of a known form;
- `path_in_words` and `path_in_change`: the published form has them, and
  flume never gives them, since both may name a path;
- `no_agent`: the place runs no agent of a unit, as a base place, a
  role's place or a kind of commands alone;
- `follows`: it follows an amendment that the place does not keep;
- `other`: any other fault of the amendment, such as a path of the computer
  among its claims.

Without `--json` the command explains the reason, and flume's log does
too. Neither repeats the value.

What is no fault of the amendment, a place that flume does not hold or a
store that takes no event, is flume's own refusal,
`{"refused":{"refusal":{"reason":…}}}`, with exit 1. The two differ in
their top key.

## `flume priority`

```sh
flume priority <place> <n>
```

Sets the place's priority, a whole number, negative allowed. A settle
starts waiting stages by their stream's priority, then their place's,
highest first, equals in the order they came to wait. The merge queue is
given the priority too: a change of it goes with the place's next
submission, and the one already queued keeps its own.

## `flume tidy`

```sh
flume tidy [<place>]
```

Removes what is over, for each place whose work landed, was dropped
or is done and whose agent stopped:

- its worktree, through the repository's teardown and
  `git worktree remove`, then whatever a tool left in its folder, and
  its repository's folder under `places/` once that holds no place.
  Where `git worktree remove` fails having let the place go, the place
  is kept with git's words, and the next settle removes what is left
  of its folder. flume removes a folder so only where it is in a
  `places/` folder flume makes places in and holds nothing of another
  repository's;
- its branch, where the base holds every commit of it, or where the
  place ended with
  [nothing left to do](/guides/kinds/#nothing-left-to-do) and nothing
  was committed to the branch since;
- in each multiplexer its agents opened in, under herdr its tab, and
  its base's workspace once that holds nothing else of flume's or
  yours.

It keeps a place
holding uncommitted or unignored work, and any other branch with commits
the base lacks, naming each. A branch it keeps is recorded on the host, with
its place's repository, kind and name and its head, so that a later
launch of the same kind and name takes it up by naming its head,
[`flume launch --take-up`](#flume-launch); a tidy that removes the
branch removes its record. What it closed or kept in a multiplexer is
named with that multiplexer, `profile` in the JSON form.

```console
$ flume tidy
removed ~/.local/share/flume/places/f5f5e14159a8/chore--tidy-the-readme
kept the branch chore/tidy-the-readme of ~/.local/share/flume/places/f5f5e14159a8/chore--tidy-the-readme, 1 commits not landed
closed the tab chore--tidy-the-readme of ~/.local/share/flume/places/f5f5e14159a8/chore--tidy-the-readme in the terminal herdr
```

## `flume settle`

```sh
flume settle [<place>] [--on-quiet]
flume settle --every <time>
```

Moves a place, or every place, on. It reads each stage's deliverable,
starts the next stage or the waiting ones there is room for, and
submits. It collects the merge queue's outcomes, delivers pending
ends, wakes roles and tidies. Safe to repeat. `--on-quiet` first reads the place's
agent until it is quiet, for up to sixty seconds, and starts again the
idle time of a conversation whose kind hibernates it, since a turn
ended. The Stop hook asks `flume host` for the same settle on its
socket, and runs no command.
No multiplexer and no plugin of one runs it.

Naming no place and no `--every`, it settles every place on the host,
one that waits on nothing among them. Run it so to have flume read a
move made outside it, such as a branch landed by hand while its place
waits on its caller; a watch reads no such move.

`--every <time>` settles the places where something is pending as a
watch over the host. `<time>` is the bound its runs come within, as
`flume wait --timeout` takes one: `<n>`, `<n>s`, `<n>m` or `<n>h`.
flume records in the host's state when the settle began, its bound and
the command running it. It then settles the places where something is
pending, an agent in them or none, steps each open submission's base,
starts the stages waiting for room the host now has, and records when
the settle ended. Something is pending on a place while a change that
calls flume nothing may have moved it: it is being made, or its work is
over and it is not yet tidied away; a stage of it starts or runs; its
submission is in flight; it is a base place; a time it waits on has
come, as a stall's bound; or an end of it, or a wake for it,
waits to be handed on. flume reads that from what it holds, and you name
none of it. A place that waits only on an answer, its caller's word or a
drop is not read: neither its merge queue, its multiplexer nor its agent.

Run it on that bound from a timer of the host's or whatever else keeps
time there. Every place then moves on within the bound with no command
of yours, a place whose submission waits on the merge queue among them.
While that settle runs, and until twice its bound has passed since it
ended, a caller keeps watch and flume runs unattended: the commands that
act settle no other place first, and `flume wait` leaves the settling to
the watch. A retry or a message, an answer by either among them, still
settles the place it names first where a stage of it runs, at once,
waiting only for a settle of that place that runs. No two settles of one
place run at once, whichever command runs them. A settle whose command
died before it ended keeps watch until twice its bound after it began.
Once its runs stop, the watch lapses and flume runs attended again. `flume status` gives the watch, its bound,
when its settle began and ended, or since when none is kept.
`--every` beside a place's name, or with a bound that is no positive
duration, is refused before anything is read:

```console
$ flume settle fix--one --every 2m
refused: --every settles the places where something is pending as a caller's watch over the host, and takes no place: fix--one was named
```

## `flume host`

```sh
flume host [--every <bound>]
```

flume's resident, which the host's service manager runs and keeps
running, one on a host. What happens to one place settles that place at
once and no other: a change in the merge queue the places on the branch
that changed, and an agent's end the agent's place. While flume host can't reach
the merge queue, it tries again once a minute, and no place is settled for it.
Once the queue is back, each place that waits on it is settled once. A place that waits
for a time, as one whose agent works waits a minute, is settled as that
time comes. A place whose settle still runs is passed over then. A stage
that waits for room starts as room comes free. A place whose work is over
and that is kept for files nobody committed is settled once a minute.
That settle first reads the place's folder. While something there keeps
the place, it ends at that read. Once nothing does, it goes on and
removes the place. Your `flume tidy` settles it at once.

Every `<bound>`, a minute by default, flume host looks over all places in
its memory. A look finds what moved and nobody announced, and flume's log
then names the place and what was missed. A look also settles each base
place whose branch or base was moved by hand, which no event tells of.

Each settle of a place runs in the place's own task, so a place whose
settle waits on the merge queue or another tool holds no other place and
not the watch. No more places settle at once than
[`[host] max_settles`](/reference/configuration/) gives, eight by
default, and fewer where the computer lets flume host open few files.
flume host raises its limit on open files itself as it starts. What still
finds no file free waits and is tried again, and flume host says so once.

flume host keeps the record of the newest version that has run as it,
`resident/newest` in flume's state folder. Once it holds its lock, a
flume host older than the record by SemVer precedence starts no
resident, and so does one of no version while the record is there, and
one where the record does not read. It writes why in one line to its
standard error, its time in UTC, then `flume host: starts no resident:`
and the words, naming the newer version and the record's file, which
you remove to run the older flume on purpose. It binds no socket and
exits 1. Otherwise it raises the record to its own version, never
lowering it, and marks its run in `resident/run` while it runs. A flume
host of no version writes no record.

flume host writes one line of why it ends: its time in UTC, then
`flume host: ends: ` and why, `signal SIGTERM` or `signal SIGINT`, or
`error: ` and the words of what ended it, such as a store of the host
that did not open, which `flume host` also prints as
`refused: <words>`. It then removes `resident/run`. A run that ended
with no line, as one killed by SIGKILL does, leaves its mark, and the
next start writes first that the last run, of its version or of no
version, with its process id and its start time, ended with no line.

It serves status on a socket of its own, `host-<key>.sock` in
`/tmp/flume-<uid>`, or in `$FLUME_USER_SCRATCH` where set, the key the
first 10 hex digits of the SHA-1 of flume's state folder. Each line is
one JSON object. A client says `{"hello":"<client>/<version>"}`, and
flume's own hello adds its `revision` and `build`. flume host answers
with its `version`, empty where its package names none, its `revision`
and `build`, as `flume --version` names them, its `protocol`, `5`, its
`pid` and `since`, and the client then asks one thing:

- `{"ask":"status"}`: one `{"document": …}` line, the answer
  `flume --json status` prints, and the connection closes;
- `{"ask":"subscribe"}`: a `document` line at once, and another each
  time the answer changes, until the client closes the connection.

Either ask may name a `place` by its location, and ask each place's
`line`.

flume host answers both from the status that it keeps in parts: one for
each place, one for each repository that a client names, and one for the
host. Each change has only the parts that it changed read again:

| the change | what is read again |
|---|---|
| a place's settle, an act on it, a message or a file in its own folder, or an event of it that a store takes | that place |
| a change heard in the merge queue of a repository | what the merge queue says of that repository, and each place there that its merge queue can move; the repository's binding and kinds only where its default branch moved |
| a pass of flume host's watch, another file of flume's state folder, or an event of no place | the host alone |
| a store that opens or shuts, or file events that were lost | everything |

The host's part is read again with each of them. Where it shows that an
agent of another place started or ended, that place is read again too,
and the same document shows it. flume host reads a
repository when a client first names it. It reads everything at its start
and once a minute after, with a pass of its watch, so a change that nothing told it of shows within the minute. No
ask waits for that read. An age, such as the one of a repository's copy,
is worked out when flume host answers, and an age that grew is no change:
it sends no `document` line.

A client may instead ask of flume's stores, one for each drive flume
host serves and its store of the host, which every process of flume's
but flume host reaches through these asks. An ask that names `host` in
the place of a drive reaches the store of the host:

- `{"ask":"read"}`: flume host opens each store that is not open, answers one
  `{"document": {"stores": [{"store": …, "drive": …, "places": […], "controls": […], "merge_requests": […], "sync": {…}}, …], "closed": [{"store": …, "drive": …, "why": …}, …], "host": {"store": "flume_host", "sync": {…}}}}`
  line, each open store of a drive in order of its drive's id with its
  live controls, its requests to merge and its `sync` read at the ask, as [`flume store`](#flume-store) gives it, each store
  of a drive that is not open with why, and the store of the host apart
  with its `sync`, and closes the connection;
- `{"ask":"place","drive":<id>,"place":<id>}`: that place's facts alone,
  read from the store of that drive with no run of the lead, as
  `{"place": {…}}`, or `{"place": null}` where the store does not hold
  it;
- `{"ask":"places","drive":<id>}`: every place's facts, read from the
  store of that drive with no run of the lead, as `{"places": […]}`;
- `{"ask":"places-of","drive":<id>,"places":[<id>, …]}`: the facts of
  those places alone, in order of id, as `{"places": […]}`, with none for
  an id that the store does not hold, so the answer does not grow with
  the places that ended;
- `{"ask":"unanswered","drive":<id>}`: each move of the store of that
  drive with no answer, in order of its id, as `{"moves": […]}`;
- `{"ask":"commit","drive":<id>,"events":[…]}`, each event written whole
  as `{"name": "v<N>.<Name>", "args": {…}}`, of any version of flume's
  store's schema, version 2's `StageEnded` of a failed command among
  them: flume host commits them
  through the store of that drive in one batch and answers
  `{"committed": <n>}`, how many events the store took. A launch or an
  end the store holds already takes nothing;
- `{"ask":"drives"}`: one `{"drives": [<id>, …]}` line, each drive whose
  store is open, in order of its id;
- `{"ask":"registered"}`: the id of each place that stands on this host,
  as `{"registered": [<id>, …]}`, from the store of the host;
- `{"ask":"records-of","place":<id>}`: that place's events in the store of
  the host, as `{"records": [{"name": …, "args": {…}}, …]}`;
- `{"ask":"own-records","after":<n>}`: the events of no place that the
  store of the host holds past the number, as
  `{"records": [{"number": <n>, "name": …, "args": {…}}, …]}`;
- `{"ask":"events-of","drive":<id>,"place":<id>}`: that place's events in
  the store of that drive, in order, as `{"events": [{"name": …, "args": {…}}, …]}`.
  With `records-of` it gives all that a place's state is built from;
- `{"ask":"deliveries","drive":<id>,"after":<n>}`: each delivery event
  that this host's copy of the store committed past the number, as
  `{"deliveries": [{"number": <n>, "writer": <client id>, "name": "v4.<Name>", "args": {…}}, …], "settled": <n>}`.
  `writer` is the store's client that wrote the event. `settled` is the
  number up to which the order is settled: an event past it waits for the
  cloud, and its number can still rise;
- `{"ask":"launches","drive":<id>,"after":<n>}`: each launch and end of
  the store's settled order past the number, of every writer, as
  `{"launches": [{"number": <n>, "name": …, "args": {…}}, …]}`.

No ask writes the store of the host's records: flume host alone does.

Three asks act on places:

- `{"ask":"settle","place":<location>}`: flume host settles the place, at
  once, or once its agent is quiet where the ask carries
  `"on_quiet":true`. It answers `{"taken":true}` before it does;
- `{"ask":"left","place":<location>}`: a hook or a command's run left a
  message in the place's own folder. flume host answers `{"taken":true}`
  at once and takes the place's messages in. It takes them in too before
  a `settle`, and before it answers a `status` or a `subscribe`;
- `{"ask":"command","id":<uuid>,"args":[…],"env":{…},"folder":<path>,"files":{…}}`:
  flume host runs one command of flume's for the process that asks, with
  the words after the program's name, the variables and the folder of that
  process, and the text of each file that only it can open. It sends
  `{"waiting": <words>}` lines until the command ends, then
  `{"out": <line>}` and `{"err": <line>}` for what it says, and
  `{"exit": <code>}`, or one `{"error": <words>}` where it ran none. One
  `id` runs once: asked again, it gets the first answer. A client that
  leaves stops nothing but a `flume wait`.

The `claims` ask holds the hand-overs in flight, in flume host's memory
alone, and the `submitter` ask makes one act of a place's submitter, a
claim, a submit, a take or a release. Both are for flume's own processes.

A `place`, a `places`, a `places-of`, an `unanswered`, an `events-of`, a
`deliveries`, a `launches` and a `commit` ask
each require their drive: a line that names none is not read, and its answer is
`{"error": <words>}`. Where the drive's store is not open, flume host
reads the host's attachments and its places again, and opens the store
where one names the drive, so an attach made while flume host runs takes
effect at the first ask that names one of its drives. Where none names
it, where the store does not open, as when another process holds its
folder, where the store refuses a commit, or where a `commit` ask holds an
event of a place other than a member's move, which the place's queue alone
writes, the answer is
`{"error": <words>}` naming the drive and why, and nothing is
committed; status and the other stores still answer. The
socket takes no `store` ask. A client that says its hello and closes
asked nothing: it reached flume host, which says nothing of it. Each
command that builds flume's core reaches flume host so before it acts.

A client that links the host's drives gives flume host each drive's
repositories with
`{"ask":"repositories","drives":{<drive id>:[<owner>/<name>, …]}}`. The
ask gives every drive's at once, in place of every drive's an earlier ask
gave, so a drive the ask leaves out has none. flume host keeps each name
once, answers `{"taken":true}`, and closes the connection. An ask whose
drive id is empty or longer than 128 characters, which names a
repository that is not `<owner>/<name>`, or which gives a drive more than
512 repositories is answered `{"error": <words>}`, naming each drive and
repository that does not read, and flume host keeps the repositories it
held. flume host keeps them in its own store, `flume_host`, written only
when an ask changes them, so a restart loses none of them. Where that
store cannot be read, flume host says so in one line, and holds none
until the next ask.

Where no client ever gave any, as on a computer that runs flume host and
no runner, flume host finds them itself: of the repositories that the
account's `host.toml` holds as registered to each drive, those with a
clone under `[host] clones`. It tells each drive of them by the drive's
own names, and gives no path. The first ask of a client stands in their
place.

flume host leads flume's store of each drive it serves, `flume_<drive>`:
the host's own drive, `local`, each drive that an attachment of the host
names, and each drive that a place registered on the host names, but never a drive
named `host`; beside them it keeps its store of the host, `flume_host`,
which belongs to no drive, reads no `host.toml` and never syncs, and
holds which places stand on the host, each message to an agent's address,
a role's or a place's, and what flume host keeps of the host itself
([flume's stores](/reference/state/)). Each place's
events go to the store of its drive. flume host opens every store at
its start, before it binds its socket, its store of the host first.
Its start rests on the store of the host: where that store does not
open, flume host does not start, binds no socket, and the host's
service manager starts it again. The store of a drive that does not
open, `local`'s among them, stays closed with its words, which flume
host says once on its standard error; the other stores serve, and each
run of the lead opens it again. Each run, and each ask that names a drive, reads the
accounts' `host.toml` files again, and opens a store again where they
give it another file or another backend: a drive that no file names
any more stops syncing, and a drive that a file names once flume host
runs starts, with no restart. Each core it builds reads and commits
through them.
Each run of the lead opens the stores that are not open, and does the
members' moves and the live controls that no answer stands for, and the
[requests to merge](#flume-merge) that are open or queued, one run
at a time, each store in order of its drive's id. It runs at once, after
each settle, after each commit, after each change of flume's state
folder, and when the sync brings a move, a control or a request to
merge. A place's own
events are committed by the act that makes them, and never by the lead.
What a store refuses is one line on flume host's standard error, and the
next run tries again.

flume host holds a socket to the cloud of each account the host is
attached to, one for each account's `host.toml`, and dials out for it.
The cloud knows that the host is alive, and how much room its streams
have, from this socket alone. A host with no `host.toml` opens no
socket and reads no key, and works as it does without one. A
`host.toml` written while flume host runs has its socket by the next
settle, and an account whose `host.toml` goes has its socket closed.

Each socket opens at the cloud's origin, with the statement that the
account's key signs for that open. Its first frame on each connection
is the host's capacity: the host's agents running, its bound and its
room, and each stream's name, priority, agents running, bound and room,
as `flume status` gives them, as one JSON object
`{"id": …, "name": "v1.Capacity", "args": {…}}`. Every account's socket
carries the same capacity. flume host reads the capacity again after
each settle and at each change of flume's state folder, and sends it
again only where it changed, under a new id. After a reconnect it sends
the whole capacity again, under the id it last sent where nothing
changed while the socket was closed. It sends nothing for the cloud to
compare.

The socket carries at most 16 streams, each named in at most 64
characters. A capacity leaves out each stream whose name is longer, then
each stream past the first 16 in status's order, and flume host says
which, and why, in one line. The cloud then shows no room in a stream
left out, so no launch goes to that stream on this host.

The cloud sends the account's drives on the socket, whole, as
`{"id": …, "name": "v2.Drives", "args": {"drives": [{"id": …, "name": …}, …]}}`,
when the socket opens and again when a drive is made, renamed or
removed. While the socket is open, flume host keeps those drives in the
account's `host.toml` where they differ from the file's, and keeps every
other key of the file as it is. The message names no stores, so each
drive that the file already names keeps its `stores`, and a drive new to
the file has none. It writes no other file. A `host.toml`
that does not begin with the attach's line is a person's: flume host
leaves it as it is, and says so in one line on each connection.

The cloud also sends the drives with their stores, whole, as
`{"id": …, "name": "v8.Drives", "args": {"drives": [{"id": …, "name": …, "stores": […]}, …]}}`,
right after `v2.Drives`, and alone when only a drive's stores change.
flume host keeps each drive in the account's `host.toml` with the
`stores` that the message gives it, in the message's order, and writes
nothing where the file already holds them. So the stores follow the
cloud with no new attach: a drive made or assigned after the attach
syncs its stores, a tool's new store syncs too, a store that the cloud
no longer keeps leaves the list, and a list that is empty fills at the
next connection. A `v2.Drives` and the `v8.Drives` after it make one
write: flume host waits up to 1 second after a `v2.Drives` for the next
frame, and keeps the `v2.Drives` by itself where that frame is no
`v8.Drives` it can read or none comes. A cloud that sends no `v8.Drives`
leaves each drive's `stores` as the file has them. A `host.toml` that a
person wrote stays as written, so its person keeps its `stores`.

The cloud also sends the repositories registered to each drive, one
drive at a time and whole, as
`{"id": …, "name": "v3.DriveRepositories", "args": {"drive": …, "repositories": […]}}`,
after the drives when the socket opens and again when a drive's
repositories change. While the socket is open, flume host keeps the
repositories registered to each drive that the account's `host.toml`
names in that file's `registered_repositories` table, keyed by the
drive's id, each drive's names once and sorted:

```toml
[registered_repositories]
drv-atlas = ["owner/atlas", "owner/tools"]
drv-boreas = []
```

It writes the file only where a drive's names differ from the file's.
A drive with no key is one whose repositories the cloud has not sent,
and an empty list is a drive with none registered. For a drive that the
file does not name, flume host writes nothing and says so in one line,
naming the account and the drive. A drive that the cloud's drives drop
takes its registered repositories with it, in the same write. A
`host.toml` that a person wrote stays as written. A write that fails is
said in one line naming the account, the drive and why, and the socket
stays open. Each tool of the host reads the table there, beside the
drives.

On each connection where the cloud has sent `v2.Drives`, flume host
sends each drive that the account's `host.toml` names its repositories,
those a client gave it or none, one frame for each drive,
`{"id": …, "name": "v2.Repositories", "args": {"drive": …, "repositories": […]}}`.
It sends again, for each drive whose repositories differ from those it
last sent on that connection, when a client gives other repositories or
the cloud's drives make the file name another drive. A drive no
`host.toml` names gets nothing, and a host that no client gave
repositories sends none. On a connection where the cloud sent no
`v2.Drives`, flume host sends `v1.Capacity` alone.

The cloud can name the versions of the socket it speaks, as
`{"id": …, "name": "v4.Spoken", "args": {"versions": […]}}`. A version
it names stays spoken for the rest of the connection, and flume host
writes no file for it. Where the cloud names version 4, flume host
sends the account's capacity as `v4.Capacity` in place of
`v1.Capacity`, at once and again at each change of it, each under a new
id. It holds the same host and streams, and for each stream the
account's stages that wait for room, in the order `flume status` gives
them. Each stage has its place's id in flume's store, its stage, its
place in line among every stage that waits in the stream, and the room
it lacks: `host`, `stream`, `label` for the room the stream's other
labels hold reserved, or `pool`. A stage is the account's where its
place's drive is one that the account's `host.toml` names. A stage of
another drive, or of `local`, counts in the line of each stage behind
it, and no account's capacity names it, so an account's lines can skip
a number. A stream lists the account's first 64 stages, and flume host
says in one line, naming the account, each stream that leaves stages
out and how many. After a reconnect, the capacity goes again at the
cloud's `v4.Spoken`, under the id it last went with where it did not
change. On a connection where the cloud does not name version 4, flume
host sends `v1.Capacity` alone, and a change of the waiting stages alone
sends it nothing.

Where the cloud names version 5 among the versions it speaks, flume
host also tells it the versions the host runs, as
`{"id": …, "name": "v5.Versions", "args": {"set": …, "tools": […]}}`:
`set` the set's version, as the managed layer's
[`[set]`](/reference/configuration/#set) gives it, or null with no
`[set]`, and `tools` each tool of `[set.tools]` with its version and
flume at its own version, the one its package names beside its
executable, where it names one, each tool once and sorted by name:

```json
{"set": "0.55.4", "tools": [
  {"name": "boom", "version": "0.38.0"},
  {"name": "flume", "version": "0.51.4"},
  {"name": "sluice", "version": "0.125.0"}
]}
```

They go after the account's `v4.Capacity` at that `v4.Spoken`, and
again under a new id at each change of them, which flume host reads
with the capacity after each settle, with no reconnect. After a
reconnect they go again whole at the cloud's `v4.Spoken`, under the id
they last went with where they did not change. Where no tool is left to
name, as for a flume whose package names no version on a host with no
`[set.tools]`, none goes. Every account's socket carries the same
versions under the same id. On a connection where the cloud does not
name version 5, flume host sends no frame of version 5.

Where the cloud names version 9, flume host also tells it the kinds the
host holds, so that the cloud knows before a launch whether a computer can
start its kind, as `{"id": …, "name": "v9.Kinds", "args": {"kinds": […]}}`:
each entry of the host's own lock of kinds,
[`$XDG_CONFIG_HOME/flume/flume.lock`](/reference/configuration/#the-locks-of-kinds),
its identity and its hash as they stand there, and the label that its
package declares, or null:

```json
{"kinds": [
  {"kind": "acme/review@1", "hash": "sha256:ab12…", "label": "a review"},
  {"kind": "boomdrive/research@1", "hash": "sha256:cd34…", "label": null}
]}
```

The label is null too where the host holds no package at the lock's hash.
A kind that only a repository declares or locks is never in it, since a
computer can serve two drives and each would read the other's names. The
list goes whole at that `v4.Spoken`, after the versions, and again whole
at each change of the lock, which flume host reads with the capacity after
each settle, each time under a new id. An empty lock, or none, sends an
empty list. A lock that cannot be read sends nothing, and flume host says
so in one line. Version 9 carries at most 256 kinds, each source and name
of at most 64 characters, and labels of at most 64, and flume host says in
one line what it leaves out. On a connection where the cloud does not name
version 9, flume host sends no frame of version 9.

Version 10 carries an agent's terminal to a page of the cloud's, so that a
member sees the agent at work and types to it. The page asks with one touch
of the member's passkey, good for 8 hours. flume host checks the touch
itself, by a key that stands for the member in the computer's own copy of
the account's ledger, and answers with a key made for that relay, signed by
the computer's own. Each screen and each key is then sealed between the
page and the computer, so the cloud passes on what it cannot read, and
flume host keeps nothing of it. A computer carries 8 such relays at once.
The page can ask that a sleeping agent wakes first, which gives the agent
none of the member's words and leaves its question open.
A relay ends when its page leaves or its connection drops, when the
agent's terminal goes, when the 8 hours pass, when the member's key no
longer stands, or when flume host stops. Where the cloud names version 10,
flume host says once on each connection that this computer relays
terminals, as `{"id": …, "name": "v10.Terminals", "args": {"relays": true}}`.
It says too that it takes [amendments](#flume-amend), as
`{"id": …, "name": "v10.Amendments", "args": {"takes": true}}`.
It reads the computer's key from its credential store again for each ask.
While the store is locked it refuses the ask and says why in one line, and
once the store is open the next ask is answered.

The cloud sends an amendment of a place's unit as
`{"id": …, "name": "v10.Amendment", "args": {"drive": …, "place": …, "amendment": {…}}}`,
the place by its id in the drive's store. flume host keeps it as
[`flume amend`](#flume-amend) does, those of one connection in the order
that they came, and answers each on that connection by its id, as
`{"id": …, "name": "v10.AmendmentAnswered", "args": {"drive": …, "place": …, "amendment_id": …, "answer": {"answer": "kept", "queued": false}, "at": …}}`.
It answers `kept` only once the drive's store holds the amendment, and
one sent again in the same way. For a place that the computer holds no
more, it answers from what the drive's store holds of it: `kept`,
`refused` with `landed`, or `refused` with `ended`, the last two only
where the store shows that end. One that is not kept stops none after
it. A fault of the computer, as a store that takes no event, an
amendment of a drive that the account's `host.toml` does not name, one
of a place whose work goes on and that this computer does not hold, and
one of a place that the computer's copy of the drive's store does not
know, since that copy can be behind, get no answer: one line names the
place and the amendment's id and why, and the cloud sends the amendment
again on a later connection.
No line holds an amendment's words.

The cloud also sends each drive's follows of other drives' releases
that stand, one drive at a time and whole, as
`{"id": …, "name": "v7.DriveFollows", "args": {"drive": …, "follows": […]}}`,
each follow with its id, its channel and each repository it reads with
its packages, after the drive's repositories when the socket opens and
again at each change of the drive's follows or of what one reads. flume
host writes no file for it. For a drive that the account's `host.toml`
does not name, it does nothing and says so in one line, naming the
account and the drive. For a drive that the file names, it hands the
follows to the host's inbox, on a task of its own, so the socket reads
on and carries the capacity while a recording runs. The inbox records
them only on the host whose configuration names the drive among those
whose sources it runs, `[host] sources`, as one source of the drive's
settings ([a drive's follows](/reference/configuration/#a-drives-follows)),
and every other host of the account does nothing with them and says
nothing.

flume host records the drives' follows one drive at a time, the newest
set of each: a set that comes while the drive's recording runs replaces
any set of the drive that waits, and is recorded after it. It reads
`[host] inbox` and `[host] sources` as the configuration stands at each
recording, and drops the set of a drive that `sources` no longer names
then. It says one line at each recording, naming the drive and how many
follows its source names, and none where the settings already named
each. A recording that fails is said in one line naming the drive and
why, and none for the same failure again. It is tried again while its
set is the newest, 1 minute after the failure, the pause doubling at
each failure in a row up to 1 hour; a newer set takes its place and is
recorded at once. Each connection hears every drive's follows again, so
a host started again, or a socket opened again, records only where the
settings differ.

flume host leaves unread each frame of the cloud's that it does not
take: one that is not text holding one JSON object with exactly `id`,
`name` and `args`, one that names a message other than `v2.Drives`,
`v3.DriveRepositories`, `v4.Spoken`, `v7.DriveFollows`, `v8.Drives`,
`v10.RelayAsked`, `v10.RelayKeys`, `v10.RelayLeft` or `v10.Amendment`, as `v6.DriveFollows`, which the cloud sends no more,
or one whose `args` its schema refuses. It says one line for each, naming the account and
the check it failed, and the socket stays open. It passes over a
`v8.DrivePhases`, which it has no use for, with no line.

flume host sends a WebSocket ping on each socket every 30 seconds, and
no message of its own to keep it. A socket that gives no frame within
30 seconds of a ping is taken as dropped. Each open, its connection,
its TLS and its upgrade, stops after 30 seconds. A socket that drops,
or an open that does not reach the cloud, is opened again after a
pause: its steps begin at 1 second and double to 30 seconds, each
pause its step and a random part of less than its step, and they begin
again at 1 second once a socket has stayed open for 30 seconds.

These stop an account's socket until its `host.toml` is written again
or flume host starts again, each said in one line naming the account
and why:

- the cloud refuses the open's statement, with `401`;
- no statement can be signed for the account, as for a key the
  credential store does not keep;
- the cloud closes the socket with `1008`, for a frame it does not
  take, as an older cloud does at `v10.Amendments` ([an older
  cloud](/guides/callers-and-waits/#an-older-cloud));
- the cloud closes the socket with `1000`, as it does once a newer
  connection of the host replaced this one.

Every other failure is tried again. flume host says one line when an
account's socket drops or its first open does not reach the cloud, and
one when it opens again, and none for each try between. Each line about
the cloud starts with its time, in RFC 3339 and UTC to the second, then
`flume host:` and its words. When flume host stops, it closes each
socket with `1001`, waiting no longer than 30 seconds for the cloud's
close.

### The main checkouts

Where the host's configuration names both `[host] clones` and
`[host] main_checkouts` ([`[host]`](/reference/configuration/#host)),
flume host keeps a main checkout of each repository that a drive of the
accounts' `host.toml` files registers: a worktree of the host's clone of
it, `<clones>/<owner>/<name>/<name>.git`, at
`<main_checkouts>/<owner>/<name>`, detached at origin's default branch
as the host's fetcher last fetched the clone, and never on a branch. It
keeps them once at its start and once each minute, one keep at a time,
reading the configuration and the `host.toml` files as they stand, and
a keep stops between repositories once flume host stops. flume host
makes no clone and fetches nothing: a repository with no clone has no
checkout, and is said once. A main checkout is no place, and no command
lists it. At each keep, for each repository:

- a missing checkout is made, never over a folder that stands there,
  which is left untouched and named;
- a checkout is moved to origin's default branch only while it stands
  detached where flume host left it, with no change to a tracked file;
  untracked files are carried across;
- a checkout flume host leaves away from origin is named once at each
  commit it is left at, with what holds it: the branch it is on, its
  changes, its HEAD's commits that the forge lacks, or, where none of
  these holds it, its HEAD, away from where flume host left it;
- the checkout of a repository that no drive keeps any more is removed
  once it holds no change and no commit that the forge lacks, whatever
  the clone's branches and places hold, and its records forgotten; until
  then each thing that holds it is named. flume host removes no clone;
- where the root has changed, the old checkout is removed once it holds
  nothing the forge lacks, and the new one made; while it holds
  anything, it is left and named, and none is made at the new path.

Where the host's own `host.toml`, beside the accounts' folder, asks with
`[workspaces] vscode = true`, flume host keeps each drive's VS Code
workspace at `<main_checkouts>/<drive>.code-workspace`, `<drive>` the
drive's name where it is 1 to 32 lower-case letters, digits and `-`,
starting with a letter, and its own, else its id. Its `folders` are the
drive's repositories, set at each keep, and every other member is kept
as it was. A file that does not read as a JSON object, a link or a
folder there is left as it is and named, never quoting the file. A
drive's workspace goes once no `host.toml` names the drive and no clone
records it.

While an account's `host.toml` does not read, flume host names the file
once, removes and forgets no checkout and keeps no workspace, since that
file may name them; the checkouts of the files that read are kept. Each
line starts with `flume host:`, as these do:

```
flume host: agentplot/flume: view made at /home/me/Code/agentplot/flume, at origin/main 1a2b3c4
flume host: agentplot/flume: view moved to origin/main at 5d6e7f8
flume host: agentplot/eddy: view left at /home/me/Code/agentplot/eddy, at 1a2b3c4, 2 commits behind origin/main, held by the branch mine; the view's changes in 1 file
flume host: agentplot/eddy: left: held by the view's HEAD, 1 commit the forge lacks
flume host: agentplot/eddy: removed: view
flume host: example/crew: no clone under /home/me/.local/share/boomdrive/repositories, so it has no view
flume host: workspace written at /home/me/Code/home.code-workspace: agentplot/flume, example/crew
flume host: workspace removed at /home/me/Code/work.code-workspace: its drive work has left host.toml
```

### `flume host attach`

```sh
flume host attach --cloud <address> <code> [--name <name>] [--new-key]
```

Attaches this host to an account of a cloud by the attach code the
cloud's page shows beside the command, and exits. It starts nothing and
reads no place. The code lapses in minutes, and one attach spends it.

A host is attached to as many accounts as it is given codes for, each
through a `host.toml` and a key of its own:
`$XDG_CONFIG_HOME/flume/accounts/<account>/host.toml`, the folder named
by the account's id. An attach for another account adds that account,
and leaves each account the host is attached to as it was.

Before it sends the code it checks the host and the code, in this
order, so a refusal spends no code:

1. the address names a cloud's origin: `https`, or `http` for
   `localhost`, `127.0.0.1` or `[::1]` alone;
2. the code is of the form `bda1.<account>.<code>.<secret>`, and its
   account's id names a folder; a code of another form is refused, and
   nothing is sent;
3. each account's `host.toml` was written by an attach and reads; a
   `host.toml` a person wrote is left as it is;
4. the `accounts` folder is there, or is made;
5. the host has a credential store, and the store reads the key it
   keeps for the code's account;
6. the computer has a name, and `--name` gives it no second one.

A computer goes by one name, on the cloud's page and in what flume
records. `--name` gives it at the first attach; without it, the name is
the operating system's. Each account's `host.toml` keeps it as
`host_name`, and a new name of the operating system changes nothing. A
name is 1 to 255 characters of one line.

Two users of one computer are two computers of a drive: each user runs
its own flume host, with its own configuration. Both have the operating
system's name, so give each a name of its own:

```sh
flume host attach --cloud <address> <code> --name studio-agents
```

flume cannot see the name that another user or another computer attached
under, so check the names on the account's page. [`flume
status`](#flume-status) says the name that this computer goes by, and
which kinds of work it takes, before you attach it and after.

The cloud keeps the name that a computer first attached under. So a
`--name` other than that one is refused, in a line that says what to do.
With `--new-key` the computer attaches as a new one, under the name
given; remove the earlier one on the account's page. A computer has one
name for every account. Where a new key leaves the account two computers
of one name, the answer names the earlier one, to remove.

The host's key for an account is a key pair made on the host. Its
private half lies in the host's credential store alone, under the name
of that account's `host.toml` path: on macOS, the user's keychain. Any
other operating system is refused, naming it. The code names its
account, and the attach sends the key kept for that account, whatever
address its `host.toml` names, and never another account's key. Once
the cloud takes it, the file is written with the address given, so the
host stays the same host when its cloud moves to a new address. A key
made new goes only to an account the host is not attached to, or whose
key the store does not keep, or with `--new-key`, in place of the one
kept for the code's account. A key made new is kept only once the cloud
takes it. Where the cloud refuses the key, the refusal gives the
cloud's words and no other key is sent, so a refused key is not
replaced and a refused attach leaves every key as it was.

The attach makes one try. Once the cloud attaches the host, the command
keeps the key and writes that account's `host.toml` whole: the host's
id, its account, the cloud's origin, each drive, the computer's name,
and each key of a tool's own that the account's earlier file held. It writes no other
file, and copies nothing from one account's file to another's. Where
the cloud's answer names another account than the code's, it keeps no
key and writes no file, and says so. Where the cloud attached the host
and its key could not be kept, or its file could not be written, the
refusal says so, and a new code attaches it again.

With `--json` the answer is
`{"attached":{"host":"hst-…","account":"…","cloud":"https://…","drives":[{"id":"…","name":"…"}],"file":"…/flume/accounts/<account>/host.toml","name":"studio-agents"}}`,
a drive's `name` left out where the cloud gave none, and `same_name`
beside them, the id of the host that this computer was, where the
account holds the name for that one too. A refusal is
`{"refused":{"refusal":{"reason":"…"}}}`, with the cloud's words or
the check that failed. No answer holds the code. It exits `0` once the
host is attached, `1` when refused, and `2` for a usage error: no
address or no code, an option it does not take, or `--every`.

## `flume store`

```sh
flume store [--json]
```

Asks flume host to read flume's stores: for each drive it serves, in
order of the drive's id, its store's id, `flume_<drive>`, the drive,
each place the store holds, each live control the store holds with each
host's answer of it, in the store's settled order, each [request to
merge](#flume-merge) the store holds with its statuses, and the store's
sync, or, for a store that is not open, why; and, apart from them under
`host`, its store of the host's id, `flume_host`, and its sync, which
is always none. flume host opens each store that is not open
before it reads them, and does no member's move, no live
control and no request to merge for the read. It answers only after each
run that a change heard before the read calls for, and that run does the
members' moves, the live controls and the requests to merge. With or without `--json`, it prints
the document:

```json
{"stores": [{"store": "flume_local", "drive": "local", "places": [{"id": "0af7…", "launch": {"name": "parser", "kind": "flume/fix@2", "repository": "madswan/atlas", "branch": "fix/parser", "base": "main", "launched_at": "…"}, "ended": {"outcome": "landed", "commit": "3213e81e", "ended_at": "…"}, "stages": […], "questions": […], "moves": […], "amendments": […]}], "controls": [{"id": "ctl-0001", "act": {"act": "pause", "stream": "work"}, "at": "…", "answers": [{"done": true, "words": "the stream work is paused for the drive local's places on this host: …", "host": null, "at": "…"}]}], "merge_requests": [{"launch": "spring-7", "request_number": 1, "head": "056c3fe5cfcbc85096f914c1e68d74ea88856225", "at": "…", "canceled": false, "open": false, "statuses": [{"status": "queued", "place": "4bf9…", "active_places": [], "head": "056c3fe5cfcbc85096f914c1e68d74ea88856225", "reason": null, "at": "…"}]}], "sync": {"backend": "none"}}], "closed": [], "host": {"store": "flume_host", "sync": {"backend": "none"}}}
```

A host that is not attached serves `local` alone, so the document printed holds
one store, `flume_local`, beside its store of the host, which is never
among `stores`. A store that is not open is in `closed`, with
its id, its drive and why, and the open stores answer as ever:

```json
{"stores": [{"store": "flume_local", "drive": "local", "places": […], "controls": […], "merge_requests": […], "sync": {"backend": "none"}}], "closed": [{"store": "flume_drv-a", "drive": "drv-a", "why": "…/accounts/acct-1/host.toml does not read: …"}], "host": {"store": "flume_host", "sync": {"backend": "none"}}}
```

Each open store's `sync` says whether anything of the store leaves the
host, read at each ask with no call to the network. A store whose drive
no account's `host.toml` names has no backend, and its sync is
`{"backend": "none"}`. A store whose drive an account's `host.toml`
names syncs with the cloud, and its sync gives each of its parts:

```json
{"backend": "cloud", "connected": false, "waiting": 2, "last_error": {"words": "…", "at": "2026-12-07T10:00:00Z"}, "token_refusal": null}
```

- `connected`: whether the store's socket to the cloud is open.
- `waiting`: how many of the store's events wait on the host for the
  cloud to take them.
- `last_error`: the sync's last failure, of a token ask, a connection, a
  push or a pull, in its own words, and when it happened, in UTC. A
  later failure replaces it, and nothing else clears it while the store
  is open. So an error older than a sync that is `connected` and has
  nothing `waiting` is past. It is `null` where the sync has not failed
  since the store opened.
- `token_refusal`: the cloud's refusal of the sync's token, in its
  words, which stops the sync's asks for a token for an hour, or `null`.

The command reads the sync when asked, and flume host says nothing of a
sync by itself.

Each place's `id` is its id in the store, the `store_id` that
`flume status` gives it: its trace's 32 hexadecimal digits. Its
`launch` gives its name, its kind's identity, its repository, branch
and base, and when it was launched. Its `ended` gives why its work
ended, `landed`, `dropped`, `done` or `refused`, the commit that landed,
and when flume read or took it, and is `null` while its work goes on.
Its `amendments` gives each [amendment](#flume-amend) of its unit whole,
in the order kept, as `flume status` gives them. The store keeps a place
once it is tidied, so it gives the amendments of a place that was removed
too. The command
builds no core and opens no store. Where no flume host answers on its socket, it is
refused, naming the socket and the host's service manager.

## `flume wait`

```sh
flume wait <place> --stage <stage> [--recipient <name>] [--timeout <time>] [--confirm]
flume wait <place> --submission [--recipient <name>] [--timeout <time>] [--confirm]
```

Waits as a recipient on the current start's end of a stage, or on the
submission's outcome. An end pending for the recipient is answered at
once and recorded handed to it by the wait. A hand-over delivers
nothing: the end stays pending, and the next wait answers it again,
until the recipient confirms it. With `--confirm` the wait confirms it
as it answers it, the hand-over and the confirmation recorded together.
An end the recipient confirmed is read again, handing nothing over.
Otherwise the wait follows the host's state until an end comes or the
timeout passes. With no timeout it waits until an end comes. The answer
gives the end's `delivery`, the key [`flume confirm`](#flume-confirm)
takes.

| Exit | |
|---|---|
| `0` | a stage delivered or finished, a submission landed, or the place ended with nothing left to submit |
| `2` | any other end |
| `3` | still waiting when the timeout passed |
| `1` | refused |

The recipient is `--recipient`, else `$FLUME_RECIPIENT`, else the role
a role's run serves, else the address a standing agent holds where the
command runs in its pane, else the terminal session the command runs
in ([the agent's own commands](/guides/roles-and-wake/#the-agents-own-commands)).
In the pane of an agent its sources give more than one address, a
command naming no recipient is refused, naming the agent and each
address, and does nothing:

```console
$ flume wait fix--one --stage code
refused: the agent east-planner this command runs in stands for east/ops and east/planner: name which with --recipient
```

## `flume inbox`

```sh
flume inbox [<place>] [--recipient <name>] [--confirm]
flume inbox --after <number> [--drive <drive>] [--recipient <name>]
```

Every end pending for the recipient, on every place of the host, a
tidied place's kept record among them, each recorded handed to it by
the inbox, each with its key, its delivery's key, the drive whose store
holds it and its number there, a drop's or a done's among them, and
whether it is expired; and, under `messages`, every message pending at
it, with its key, `drive`, whose store holds it, who sent it, when and
its words, each handed to it by the inbox. A hand-over delivers
nothing: an end the inbox gives stays owed, and the next inbox gives it
again, until the recipient confirms it or a later delivery, by
`--confirm` as the inbox gives it, or by [`flume
confirm`](#flume-confirm) naming its delivery's key or a later one's. The
inbox gives an end from the commit that records it, with the cloud away
too. A recipient holds one position in each store. `--confirm` moves its
position in each store to the last of the unbroken run of deliveries it
gave there from that position, never past a delivery owed to the
recipient that it did not give, as an end of another place is when the
inbox names one; `left_owed` names each delivery it gave and left owed.
Where a store could not be read, the inbox names it with why, under
`cannot_read`, since more may be owed than it gives; and `not_handed`
names each delivery it read and could not hand over, with why, owed
still. Prints `nothing pending for <recipient>` when there is none and
every store was read. The
recipient defaults as for `flume wait`: run in the session of a place's
agent, it is that agent's address.

With `--after <number>`, the inbox is a read for a reader that keeps its
own position, one [`[host] readers_with_storage`](/reference/configuration/)
names, in the store of the drive `--drive` names: under `read_after`,
its `drive`, and every delivery of that store naming the recipient whose
number lies past the one given, in order, each with its `drive`,
`number`, `key` and `message`, and an end whole while a record of its
place stands. It reads the settled order alone, so an end that waits for
the cloud to confirm it is not given until the cloud does. `last` is the
number up to which it read, for the reader to save with the drive as its position with what it did
with them. It records no hand-over, moves no position and confirms
nothing. `--drive` may be left out on a host that serves one drive;
where the host serves more, an `--after` naming none is refused, naming
`--drive` and each drive. `--after` beside a place or `--confirm` is
refused, naming `--after`.

Naming a place, as `flume status` names one, the inbox collects that
place's ends alone, and no message: those of its record, or, once it was tidied, of the
records kept for it, `<place>@<at>` naming one record. It reads them
before it moves anything on, so it collects nothing tidied since. A
name under which no record stands is refused, and nothing is handed
over.

Beneath them, `waiting` gives every place, or the place named, that
waits on its caller and on the recipient: one it is a recipient of, one whose stop-short named
it, or one whose stall of the move it waits on now reached it as the
answerer. Each comes with its kind, name, stream and brief's first
line, the move and since when, and the stop-short's words, key and the
role it asked. The inbox marks nothing for these
([flume inbox](/guides/callers-and-waits/#flume-inbox)).

## `flume launches`

```sh
flume launches --after <number> [--drive <drive>]
```

Each place's launch and end past a reader's own position in a drive's
store, for a reader that keeps its own position, as
[`flume inbox --after`](#flume-inbox) reads deliveries. Under
`launches`: its `drive`; `after`, the number given; `launches`, every
launch and end of the store of the drive whose number lies past `after`
in the store's order, of every host, in that order; and `last`, the
number of the last one read, or `after` where it read none, for the
reader to save with the drive as its position with what it did with
them.

Each launch and end comes with its `number` in the store, its `place`,
the place's id there, and either `launch`, with its `name`, `kind`,
`repository`, `branch`, `base`, `launched_at`, `stream` and
`priority`, the last two null for a launch that holds neither, and
`launch_id`, the id its caller gave it, or its offer's under a lease; or
`end`, with its `outcome`, its `commit`, null where nothing landed,
`ended_at`, the same `launch_id`, `reason`, why it ended, and `head`, the
commit at the head of the branch that flume keeps, which a new launch
goes on from by `--take-up`. `launch_id`, `reason` and `head` are each
left out where there is none. A launch or an end of this host's own that waits for the
cloud to confirm it is not read until the cloud confirms it, so a
position never passes one that the cloud puts before it.

`--after` is required, and a first read names `0`. The read records
nothing: no event, no hand-over, no position and no record. `--drive`
may be left out on a host that serves one drive; where the host serves
more, a read naming none is refused, naming `--drive` and each drive. A
read of a store that cannot be read is refused, saying why.

```console
$ flume launches --after 0
3 launched 0af7651916cd43dd8448eb211c80319c fix/one from main (launch try-1)
9 ended 0af7651916cd43dd8448eb211c80319c dropped, no commit, its branch kept at 5598233e9f0c2b3a5598233e9f0c2b3a5598233e (launch try-1)
the last number of the store of local: 9; save it with local as the reader's position
```

```json
{
  "launches": {
    "drive": "local",
    "after": 0,
    "launches": [
      {
        "number": 3,
        "place": "0af7651916cd43dd8448eb211c80319c",
        "launch": {
          "name": "one",
          "kind": "acme/fix@2",
          "repository": "acme/atlas",
          "branch": "fix/one",
          "base": "main",
          "launched_at": "2026-12-12T09:15:00Z",
          "stream": "default",
          "priority": 0,
          "launch_id": "try-1"
        }
      },
      {
        "number": 9,
        "place": "0af7651916cd43dd8448eb211c80319c",
        "end": {
          "outcome": "dropped",
          "commit": null,
          "ended_at": "2026-12-12T10:15:00Z",
          "launch_id": "try-1",
          "head": "5598233e9f0c2b3a5598233e9f0c2b3a5598233e"
        }
      }
    ],
    "last": 9
  }
}
```

## `flume merge`

```sh
flume merge <launch> --number <n> --head <commit> [--drive <drive>]
flume merge <launch> --number <n> --cancel [--drive <drive>]
```

Asks for the merge of a [base place's](/guides/merge-queue/#branches-that-land-on-branches)
branch into its base, or takes the ask back. `<launch>` is the id that
the base place was launched under, its [`--id`](#a-launch-asked-again).

| Flag | |
|---|---|
| `--number <n>` | The request's number, from 1, which the caller counts for the launch. The same number asked again is the same request, so asking twice merges once. A new try takes the next number. Required. |
| `--head <commit>` | The commit that the caller judged, by its full id. flume submits the branch only while it stands there. |
| `--cancel` | Take the request back. flume withdraws its submission from the merge queue where it has not landed. |
| `--drive <drive>` | The drive whose store holds the request. It may be left out on a host that serves one drive. Where the host serves more, an ask naming none is refused, naming each drive. |

Exactly one of `--head` and `--cancel` is given. The request goes into
the drive's store, and the host that holds the place does it. A cloud
that writes the same request into the store reaches the same act through
the sync. The answer gives the `drive` and the `request` with every
status it has, the last the one that stands:

| Status | What it says | What the caller does |
|---|---|---|
| `queued` | The branch is in the merge queue. | Wait for the next status. |
| `merged` | The branch landed. | Nothing. Where the request was canceled, the reason says that the merge came first. |
| `blocked` | A place on the branch still works, or a fix of the base place does. `active_places` names each by its id in flume's store. Nothing was submitted. | Ask the same number again once they ended. |
| `head-changed` | The branch stands at `head`, not at the commit asked, from the start or since a fix landed on it. | Judge the branch at `head`, and ask under the next number. |
| `rejected` | The ask can never be done: no such launch, a place that is no base place, work that is over, or the merge queue's refusal, in its words. | Read the reason. A new try takes the next number. |
| `failed` | The submission conflicted or failed, and flume launches no fix for it. | Fix the branch, and ask under the next number. |
| `canceled` | The request was taken back before it merged. | Ask under the next number to merge after all. |

A request with no status yet waits: for the cloud to confirm it on a
drive that syncs, for a take of the base place to end, for a branch or a
merge queue that could not be read, or for the host that holds the
place. flume host tries it again at each of its runs.

The command exits `0` once the store holds the ask, whatever the
status, and `1` where the store did not take it.

```console
$ flume merge spring-7 --number 1 --head 056c3fe5cfcbc85096f914c1e68d74ea88856225
spring-7 1 queued
$ flume merge spring-7 --number 1 --cancel
spring-7 1 canceled
```

```json
{
  "merge": {
    "drive": "local",
    "request": {
      "launch": "spring-7",
      "request_number": 1,
      "head": "056c3fe5cfcbc85096f914c1e68d74ea88856225",
      "at": "2026-12-27T10:00:00Z",
      "canceled": false,
      "open": false,
      "statuses": [
        {
          "status": "queued",
          "place": "4bf92f3577b34da6a3ce929d0e0e4736",
          "active_places": [],
          "head": "056c3fe5cfcbc85096f914c1e68d74ea88856225",
          "reason": null,
          "at": "2026-12-27T10:00:02Z"
        }
      ]
    }
  }
}
```

## `flume confirm`

```sh
flume confirm <key>… [--recipient <name>]
```

Confirms, as the recipient, each end's delivery by its key,
`<kind>--<name>/<token>/<end key>`, or each message's,
`message/<address>/<token>`, as the inbox, a wait, status and an
agent's prompt give it, each in the command that confirms it as its
recipient, `flume confirm --recipient <recipient> <key>`. A notice, a
wait, the inbox and a session's start hand an end over, and a hand-over
delivers nothing: the end stays pending for its recipient until the
recipient confirms it, so a recipient that stopped before it acted on
what it was handed is handed it again. A confirm moves the recipient's
position forward to the key's delivery, so it delivers that delivery
and each earlier one owed to the recipient. Each key answers with
whether it moved the position and when, and the answer gives the
position after it, with when it moved there; a key at or before the
position writes nothing and says where the position stands. A key no
end is under, or one whose end is another recipient's, is refused,
naming the key and what failed, and the keys after it are not
confirmed. Where a store could not be read, a key that no other store
holds is refused saying so and why: nothing of it was confirmed, and
the same command can run again. A recipient that keeps its own position, one [`[host]
readers_with_storage`](/reference/configuration/) names, is refused,
naming it and `--after`. The recipient defaults as for `flume wait`.

```console
$ flume confirm fix--one/0a1b2c3d/submission/1/landed --recipient ci
fix--one/0a1b2c3d/submission/1/landed confirmed by ci at 1794150120, moving its position
ci's position: 4, fix--one/0a1b2c3d/submission/1/landed, since 1794150120
```

An end nobody confirms is never dropped: once the host's span,
[`[host] ends_expire`](/reference/configuration/), passes since it
was read, status shows it expired with its recipient, and a name nothing
was ever confirmed under as never confirmed, so a misspelt recipient is
found and confirmed as that name.

| Exit | |
|---|---|
| `0` | every key confirmed |
| `1` | refused |

## `flume wake`

```sh
flume wake <address>
```

Wakes a role's address, `<stream>/<role>`: a role a source of the host
declares in its roles file, for a stream the host declares
([roles and wake](/guides/roles-and-wake/)). Where no run of the
address stands, it launches the run its source's entry gives, in the
address's stream. Otherwise it makes nothing, saying the run is live or
waits. It is refused, saying why, for a name that is no address, and
for an address that no source declares or two declare, whose stream the
host does not declare, whose entry is at fault, or that its source
declares carried, its run on another host:

```console
$ flume wake east/reviewer
refused: east/reviewer wakes nothing: no source of the host declares east/reviewer
$ flume wake north/planner
refused: north/planner wakes nothing on this host: acme declares it carried, its run on another host
```

An address its source gives an agent that already runs
([an address an agent already holds](/guides/roles-and-wake/#an-address-an-agent-already-holds))
launches nothing. The wake settles as any act does, then answers that
the agent holds the address. It names the agent, its session and where
that came from, and what the multiplexer found there, with the ends
pending for it beneath:

```console
$ flume wake east/design
east/design is held by the standing agent east-design in the session acme (the entry's), none of that name there, so nothing was launched; 1 end pending
  ~/.local/share/flume/places/f5f5e14159a8/fix--the-parser-reads-tabs: submission landed d185a879b51dba33555c036392b50443f4dfc5e8
```

With `--json` the answer is `{"woken":{…}}` for a run and
`{"held":{…}}` for an agent that holds the address, as the [state
reference](/reference/state/#the-answer-of-flume-wake-json)
gives them.

## `flume kinds check`

```sh
flume kinds check [<folder>…]
```

Reads the kinds of the working copy that the command runs in, or of
`--repository`'s, from its files as they stand, committed or not. It
reads `.config/flume.toml` with its `[agents]`, and each folder named: a
package, `<name>@<version>`, or a folder that holds packages. It needs no
flume host, starts nothing and writes nothing, so a repository's own
checks can run it.

It exits `0` and names each kind where all of them read. Otherwise it
exits `1` and names every fault at once: the file, the table, the key or
the tool, and the closest one that flume knows.

```console
$ flume kinds check kinds
repo/review@2 reads
$ flume kinds check kinds
refused: the package repo/review@2 at /w/kinds/review@2/kind.toml: kinds.review.stages[0].agents[0].modle: is no key of kinds.review.stages[0].agents[0]; the closest is model
```

It reads what a declaration says. What a launch resolves on its host, such
as the agent's program or the base, only the launch checks.

## `flume kinds lock`

```sh
flume kinds lock [--host] [--remove | --hash <hash>] <identity>…
```

Records each kind named, whole as `<source>/<name>@<version>`, at its
content's hash, beside any other version of the same kind the lock
holds, and over an entry of the same identity. A source's kind is read
as the host holds it, flume's own as flume carries it.

| Flag | |
|---|---|
| `--host` | Write the host's lock, `$XDG_CONFIG_HOME/flume/flume.lock`. Without it, the lock is `.config/flume.lock` in the working copy the command runs in, or `--repository`'s, which you commit. |
| `--remove` | Take each named entry out, reading no package, so a kind whose directory is gone can be taken out. |
| `--hash <hash>` | With one kind named, record it only where its content hashes to `<hash>`. Otherwise refuse, naming both hashes, and leave the lock as it was. |

It refuses, writing nothing:

- outside a working copy without `--host`, naming `--host`;
- an identity whose source is `repo` or `launch`, which no lock records;
- a kind no source holds, naming what its source does hold;
- a lock that cannot be read, which it never overwrites;
- `--hash` with more than one kind named.

`--remove` and `--hash` are never given together.

It writes the lock whole, beside it and renamed over it, while it holds
`$XDG_STATE_HOME/flume/kinds-lock.lock`, so two writers on the host
never lose each other's entries. It fetches nothing and commits
nothing, and run twice it leaves the same lock. The answer names the
lock and each entry recorded or removed:

```console
$ flume kinds lock --host acme/review@1
recorded acme/review@1 at sha256:ab12… in ~/.config/flume/flume.lock
$ flume kinds lock --host --remove acme/review@1
removed acme/review@1 from ~/.config/flume/flume.lock
$ flume kinds lock --host --remove acme/review@1
~/.config/flume/flume.lock is as it was
```

## `flume open`

```sh
flume open [<session>]
```

Shows a session of a stream's, by the session's name, in its stream's
view, and the `default` stream's own where none is named. It needs no
repository. What it opens is a session, never a stream:

- **A stream's own session**, the one its `session` names, else the
  one named by the stream's name, and, for `default` naming none, the
  multiplexer's own. So `flume open work` shows `work`'s own where
  `work` names none. Its window is titled with the stream's `title`,
  else its name.
- **A session a stream names for a kind or a stage**
  ([a stream's sessions](/guides/agent-settings/#a-streams-sessions)).
  Its window is titled with the session's name, and the answer gives
  the kinds and stages the stream names it for, each with its layer.
  Where it is the stream's own session too, it is shown as the stream's
  own.

Under herdr, a session not yet running is started first, as an agent's
start would start it, and stays running.

- **View `terminal`**, the default. The stream's multiplexer gives the
  command that attaches to the session, and the stream's terminal app
  opens a window running it, under its title. Where no terminal app is
  named, flume opens no window and prints the command on its last line,
  after `run: `, for you or a launcher of your own to run.
- **View `app`.** The multiplexer's own app shows the session. No
  title is given and no terminal app is read.

[Configuration](/reference/configuration/#host) gives the keys,
and [seeing a stream's agents](/guides/places-and-herdr/#seeing-a-streams-agents)
the views and the terminal apps.

```console
$ flume open work
opened a ghostty window titled "Work Agents" (the stream's title) on herdr's session work (the stream's name)
  stream work, multiplexer herdr (the host's), view terminal (the default), terminal app ghostty (the host's)
  its command /usr/local/bin/herdr session attach work
$ flume open personal
the terminal app printed opens no window; run this line to show herdr's session personal (the stream's name) titled "personal" (the stream's name):
  stream personal, multiplexer herdr (the host's), view terminal (the default), terminal app printed (the default)
  its command /usr/local/bin/herdr session attach personal
run: /usr/local/bin/herdr session attach personal
$ flume open work-design
opened a ghostty window titled "work-design" (the session's name) on herdr's session work-design (the stream's for its kind)
  stream work, multiplexer herdr (the host's), view terminal (the default), terminal app ghostty (the host's)
  the stream names the session work-design for the kind research (from managed)
  its command /usr/local/bin/herdr session attach work-design
```

The answer gives the stream, its multiplexer, session, view, title and
terminal app, each with where it came from, the kinds and stages the
stream names the session for, the command and what the window did. A variable the command needs is named, never its value:
the printed line gives it as `<name>=<set>`. With `--json` the answer
is `{"opened":{…}}`:

| Field | |
|---|---|
| `stream` | the stream's name |
| `multiplexer` | `profile` and `from`: `stream`, `host` or `neither` |
| `session` | `name`, `null` for the multiplexer's own, and `from`: `stream`, `stream-name`, `own`, `stream-kind` or `stream-stage` |
| `named` | the kinds and stages the stream names the session for: `name`, `kinds` and `stages`, each `name`, the kind or `<kind>.<stage>`, and `layer`, `managed` or `local`; left out where the stream names it for none |
| `view` | `view`, `terminal` or `app`, and `from` |
| `title` | `title` and `from`: `stream`, `stream-name`, or `session` for a session the stream names for a kind or a stage; `null` for the view `app` |
| `terminal_app` | `profile` and `from`; `null` for the view `app` |
| `command` | `program`, by its full path, `arguments`, and `environment`, the names of the variables it needs; `null` for the view `app` |
| `window` | `"opened"`, `{"printed":{"line":…}}` or `"app"` |

Each asking opens a window of its own. flume keeps nothing of a window:
it never finds, raises or closes one, and opens one only at your
asking, never at a launch, a settle or a start. It takes no lock and
writes nothing it holds. It is refused, opening nothing, when:

- the name is no session a stream's word gives, a stream's name that
  is not one of its sessions' among them, naming each stream's
  sessions, before the multiplexer or a window is asked anything;
- the session is given by two streams' words, naming both;
- the stream's multiplexer or terminal app names no profile flume
  carries, naming the profiles there are;
- the multiplexer holds no session to show, as the printed command,
  whose agents run in the commands it printed;
- the view is `app` and the multiplexer has no app of its own, as
  herdr;
- the terminal app refuses, in its own words: Ghostty not installed,
  Terminal.app not allowed to be controlled, or Terminal.app on a host
  that is not macOS.

## `flume relay`

```sh
flume relay <place>
```

Relays the place's live agent's terminal to a program that carries a
person's screen and keys, such as a terminal in a web page: what the
terminal shows of the agent goes out each time it changes, and the
person's input goes in as typed. The place is named as `flume status`
names one. The agent is the one the place's current stage runs, reached
through the terminal it opened in.

It speaks JSON lines whatever `--json` says, one object a line. Out,
on standard output:

| Line | |
|---|---|
| `{"screen": "<text>", "columns": …, "rows": …, "cursor": {"column": …, "row": …}}` | What the terminal shows of the agent, as a person's view of it shows it, colours as the terminal gives them. The first comes at once, then one each time it differs from the last. `columns` and `rows` are the terminal's own size, and `cursor` is where its cursor stands, each from 0. Each of the three is left out where the terminal does not give it: herdr 0.9.5 gives `rows`, and `columns` while a size that a relay asked for holds, and Rex 1.0.1 `columns` and `rows`. |
| `{"unread": "<why>"}` | A read the terminal did not answer, in its words, given once until a read answers again. |
| `{"untyped": "<why>"}` | An input not typed: a line of no form below, a key flume does not name, or the terminal's refusal, in its words. |
| `{"given": {…}}` | The answer to an ask for a start, and to nobody that did not ask: what [`flume prompt --start --json`](/reference/state/) holds under `given`, or `stage`, `start` and `refused`, why there is none. |
| `{"relayed": {"place": …, "agent": …, "ended": …}}` | The last line, its answer: the place, the agent by its identity, and `caller` or `gone` for what ended it. |

In, on standard input, one object a line, an empty line passed over:

| Line | |
|---|---|
| `{"text": "<text>"}` | Typed as it is. |
| `{"keys": ["<key>", …]}` | Each key typed in order, named by flume's key names. |
| `{"given": {"stage": "<stage>", "start": <n>}}` | An ask for what that start of the place was given, whether or not its agent still runs. Nothing of it is typed. |
| `{"size": {"columns": <n>, "rows": <n>}}` | An ask for the terminal to take that size, whole numbers from 20 to 500 and from 5 to 300. The newest ask counts. The computer gives the size only where nobody has the terminal open there, and the next `screen` says the size that holds. Under herdr 0.9.5 nobody may be attached to the agent's herdr session at all, since herdr does not say which tab a person sees; asking herdr that clears a window title set through its API. Once the relay ends, the terminal keeps the size. |

**Key names.** `enter`, `tab`, `esc`, `backspace`, `delete`, `insert`,
`home`, `end`, `pageup`, `pagedown`, `up`, `down`, `left`, `right`,
`space`, `f1` to `f12`, and any one printable character, each led by
any of `ctrl+`, `alt+` and `shift+` in that order: `ctrl+c`,
`shift+tab`, `ctrl+alt+x`. herdr 0.9.5
cannot type `delete`, `insert`, `home`, `end`, `pageup` or `pagedown`:
under it each is given back as untyped, named, and the keys around it
still go in. Rex 1.0.1 types as typed only some keys. Under
it, these characters go in as text when bare, and are given back as
untyped, named, when led: `!` `"` `#` `$` `%` `&` `(` `)` `*` `:` `<`
`?` `@` `^` `_` `{` `|` `}` `~`, every character outside ASCII and each
capital. So are `ctrl+shift+` and a character or `space`, `ctrl+` and
one of `i` `m` `'` `+` `,` `-` `.` `;` `=` `>` `[` `` ` ``, and
`alt+shift+` and a character its shift changes. The keys around them
still go in.

**A person's keys.** Nothing the agent holds typed is cleared first,
and no receipt is waited on: the input is a person's at the keyboard,
not a prompt of flume's. Text typed and not submitted stays typed.

**Ends and exits.** The relay ends when its input closes or its output
is no longer read, its answer ended by its caller, or once the agent's
terminal goes, ended `gone`; either way it exits `0`. A place with no
live agent, such as one whose stage waits for room, and a terminal that
offers no relay, the printed command's, are refused: the
refusal's JSON is the only line, and it exits `1`.

**Nothing kept.** The relay settles nothing, writes nothing and keeps
nothing it carried, and status and the list name no relay. Under herdr
and Rex alike, the screen is read again at most every 100 milliseconds,
each read and each input bounded at a second, and a screen is the
agent's visible screen, never its scrollback.

```console
$ printf '%s\n' '{"text":"yes"}' '{"keys":["enter"]}' | flume relay fix--the-parser-reads-tabs
{"screen":"> "}
{"screen":"> yes"}
{"relayed":{"place":"~/.local/share/flume/places/f5f5e14159a8/fix--the-parser-reads-tabs","agent":"flume:f5f5e14159a8:fix--the-parser-reads-tabs:code:1","ended":"caller"}}
```

## `flume mcp`

Serves MCP on standard input and output with six tools. `status` takes
an optional place, answers as `flume status --json` does and settles
nothing. `message`, with `target`, `words` and `answers`;
`launch`, with `kind`, `name`, `brief`, `goals`, `intent_brief` and the
command's other switches by their long names, `base`, `recipient`, `mark`, `priority`, `stall_after`, `agent`, `stream`,
`intent`, `drive`, `take_up` and `id`, a list where the switch is given again
and again;
`wake`, with `address`; `hibernate`, with `place` and `force`; and
`resume`, with `place`: each call is run as the command line runs the
same words, every default, check and refusal the command's, its result
the command's JSON and a refusal marked an error. An argument the tool
does not have is refused, naming it. A launch takes no
file over MCP: its brief, its goals and its intent's words are text. The server runs in its caller's
environment, so a launch over MCP from a role's run that names no
recipient reports to the run's address. flume's Claude Code plugin runs
it as its `flume` server.

At each tool call, before it runs the call, the server reads the host's
version from flume host's hello, the version flume host names first on
its socket. Versions compare by SemVer precedence, a prerelease below
its release, so `0.48.0-pre.2` is older than `0.48.0` and newer than
`0.48.0-pre.1`. A server whose version is older than the host's refuses
each call, marked an error: the refusal names both versions and says to
reconnect the server or start a new session, and the server reads and
writes nothing of the host's state. A server of no version, a build
with no `flume.version` beside it such as a build of main or of a
place, counts older than every version: while the host's hello names a
version, it refuses each call so, calling itself a flume of no version
and naming its revision. Reconnecting the server, or starting a new
session, starts the host's version. Starting the session and listing
the tools read no version, so an older server still lists its tools. A
server of the host's version or a newer one answers each call as above,
and so does every server, of a version or none, where the host's hello
names no version (an empty version, or text that is no SemVer version
with no build metadata, such as `dev` or `0.47.0+build.1`) or where no
flume host answers, each tool then refusing as it does.

## Run by agents

These run inside an agent flume started, where `FLUME_AGENT` and
`FLUME_SECRET` name its start, `flume ack launched` also in the
program's place where a terminal starts an agent through it, `flume ack
leased` from each line the printed command prints, and `flume
ack launched` and `flume ack exited` inside a command stage's run, from
its script
([command stages](/guides/kinds/#command-stages)). Elsewhere they
refuse, or in the hook's case do nothing but `session-start`, which
collects for the session
([a session of your own](/guides/claude-code/#a-session-of-your-own)).

| Command | |
|---|---|
| `flume needs [--found] [--to <role or address>] <words>`, `flume needs --set <file> [--to <role or address>]` | The stage ends short with the words: it needs an answer. `--set` asks a set of questions in place of the words, from a file of JSON or, with `-`, from standard input. A set that nobody could answer is refused, naming what to mend, and the stage goes on ([asking a set](/guides/callers-and-waits/#asking-a-set)). `--found` says it found work a stage before its own must do again instead. `--to` names the role the words are for, one the stage's prompt lists: a role alone, `<role>`, is the place's own stream's, and an address, `<stream>/<role>`, any stream's. The end goes to that role alone, in place of the place's recipients; a name the prompt did not list is refused, naming those it did, and the stage goes on ([asking a role](/guides/callers-and-waits/#asking-a-role)). Where its multiplexer can type into a running agent, the agent is kept open for the answer, but for found work that starts the kind's fix round ([the agent kept open](/guides/callers-and-waits/#the-agent-kept-open)). |
| `flume answered <question> --prompt <key>… [--answers <file>]` | The question is answered with what a person typed in the agent's terminal, and the stage goes on. The question's key and each prompt's come to the agent with the prompt. flume reads the prompts' words from the session itself. For a set, `--answers` gives the picks, numbers and words by each part, from a file of JSON or, with `-`, from standard input. It is refused, and the question stays open, where the answer does not fit the set, its words are not in the prompts, or a prompt is no person's or came before the question ([typing to the agent](/guides/callers-and-waits/#typing-to-the-agent)). |
| `flume ack started --session <id> --transcript <path> --plugin-version <v> [--source <how>]` | The agent started under its identity and secret, in a session with a transcript. `--source` says how the session began, `startup` where none is given. flume takes it only where the agent runs the program its start recorded and every variable of the record matches. Otherwise it refuses, naming each variable that differed and whether the program did, and starts a settle of the place. It reads the start's record from the file `FLUME_RECORD` names, is refused where the variable is unset, and leaves the ack as a message in the place's own folder, so it needs no answer from flume host. |
| `flume ack received --digest <hex> [--mode <mode>]` | The agent received a prompt, by the SHA-256 digest of its text with paste tags taken off and whitespace collapsed. At the start's first prompt, where its start passed a mode, flume takes it only where `--mode` names that mode as the program names it. Otherwise it refuses, naming the mode asked and the one given, records the start begun without its settings and starts a settle of the place. A later prompt compares no mode. It reads the start's record where `flume ack started` does. |
| `flume ack launched -- <program> [<argument>…]` | flume's launcher, of a command stage's run and of an agent whose program has no profile of its own, which a terminal runs in the program's place under the start's `FLUME_AGENT` and `FLUME_SECRET`. It finds the program as a command does, a path as given or the first file of that name on `PATH` that is not flume itself, and compares the start with its environment, each variable of the start's record and the program, found the same way. It writes its word once, in `ran/<identity>/launched.json` of the place's own folder: when, whether the start matched, each variable that differed, by its name alone, whether the program differed, and `pid`, its own process. Where the start matched, it becomes the program in that same process, its arguments whole: a command with `FLUME_AGENT` and `FLUME_SECRET` unset, so it runs as its own process and cannot speak as its start; an agent with both kept, so it can stop short through flume, its start taken once the terminal reads its program running in that process and waiting. Otherwise it runs nothing, an agent's place is settled through flume host, and it exits `125`, saying how the start began otherwise. A second launcher under one start, as one a person runs by hand in the pane, writes nothing, runs nothing and exits `125`, naming the process the first became; with no live start under its identity and secret, it writes nothing and runs nothing. |
| `flume ack given --settings <file> --names <names> -- <program> [<argument>…]` | The variables of `env` in the account's `settings.json`, for a start of Claude Code with a list. A terminal that writes a start's environment to a file leaves their values out of it and puts these words right before the program. It reads `<file>`, sets each of `<names>` that its environment does not hold, and becomes the program. Where the file does not read, it runs nothing and exits `125`, saying why. |
| `flume ack leased -- <command> [<argument>…]` | The lease of a start the printed command printed, which each line it prints runs first, before the hold's and the launcher's words. One whose secret is not its start's is refused, running nothing. Otherwise it writes the start's lease, `printed/<identity>.lease` in the place's own folder, runs its command as its one child, renews the lease every twenty seconds for sixty while the child runs, and at the child's exit writes the lease ended with its code, 128 and the signal for a child a signal ended, asks flume host to settle the place, and exits with that code. A lease whose holder is itself ended lapses once its time passes, and the start is read exited ([how flume hears an agent's exit](/guides/places-and-herdr/#how-flume-hears-an-agents-exit)). |
| `flume ack exited <code>` | The command of a command stage's run exited with `<code>`: it leaves the code as a message in the place's own folder and asks flume host to settle the place, as an agent's quiet does. flume host takes the message in and records `{"exit": <code>}` in `ran/<identity>/exit.json`. One whose secret is not its start's is refused, and writes nothing. |
| `flume hook <event>` | What the hook for the event does with the input on standard input: `session-start`, `user-prompt-submit`, `pre-tool-use`, `permission-request`, `post-tool-use`, `stop`, `stop-failure` or `session-end`. Any other event does nothing. It always exits `0`. |
| `flume hook status-line` | Prints the line of the place `FLUME_PLACE` names, as `flume status <place> --line` gives it, ending `· this session is not its agent` where `FLUME_AGENT` is not the current stage's live start. It needs `FLUME_PLACE` and `FLUME_AGENT` alone, and reads no standard input. It prints nothing where they are missing or the place cannot be read, writes nothing, settles nothing and always exits `0`. |
| `flume hook usage` | Leaves the usage windows its standard input reports, `{"rateLimits": […]}` as Claude Code gives them, as a message in the place's own folder with the time it ran. flume host keeps them beside the start's record and takes them as the reading of the account the start `FLUME_AGENT` names runs under, with `FLUME_SECRET`. A report with a window in no form it reads keeps nothing, and one taken no later than the reading kept changes nothing. It reads and writes nothing without `FLUME_AGENT` and `FLUME_SECRET`, prints nothing and always exits `0` ([the account's usage windows](/guides/claude-code/#the-accounts-usage-windows)). |

flume's Claude Code plugin runs `flume hook` for every event, and its
module runs `flume hook status-line` to pin the place's line and
`flume hook usage` to pass the account's usage windows;
[the Claude Code plugin](/guides/claude-code/#what-each-hook-does)
says what each does.

A hook leaves what it says as a message in the place's own folder,
whether or not flume host answers
([the messages of the hooks](/reference/state/#the-messages-of-the-hooks)).
What it needs of a place's state it asks flume host for, and where none
answers it goes without. It says that once on its standard error, naming the
socket and the host's service manager. It still gives its answer and
exits `0`, so it never holds up the agent.
