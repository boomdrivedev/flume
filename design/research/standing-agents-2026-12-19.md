# How standing agents work and talk

An elaboration with the person, 2026-12-19 to 2026-12-23. It settles what
a standing agent is, what wakes it, what it may answer without a person,
and how agents of two drives talk.

**Status: decided.** The person accepted the narrative
`how-standing-agents-work-and-talk@0c984bae57b4` and its claims in Boom on
2026-12-23. Where this page and Boom disagree, Boom wins. Each part says
whether it is **built** (in code on main on 2026-12-23), **decided** (in
an accepted claim) or **proposed** (by this page alone, for the change
that builds it).

The examples have three drives: `toolkit`, and `shop` and `warehouse`,
which follow it.

## 1. What a standing agent is

A standing agent is a role at an address, such as `shop/design`, that
names a kind. It has one conversation of its own, which remembers the
drive's design or its operations. It sleeps between pieces of work, so it
costs nothing while nothing waits. Each wake starts on the newest version
of its tools. (`standing-agent@de8d6bc39d3f`)

![A standing agent sleeps between pieces of work](standing-agents-2026-12-19/life.svg)

flume keeps such a role today: one place at the role's address, with a
checkout of each repository that its entry names, moved to the tip at
each start. It commits nothing, and launches its work as places that
report back to it. It resumes on what waits for it, in one batch.
(Built: flume's spec `standing-roles`; `standing-role@1cf007a2651e`,
`a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch@6f9306030780`)

It differs from an agent whose pane stays open all day:

| | A pane open all day | A standing agent |
|---|---|---|
| While idle | A live session that holds its context | No process |
| Wakes on | Nothing, since it never sleeps | A message, the end of work that it launched, an event that its role names, or a person's words |
| Asks a person | In its pane | On the rail, and it goes on with other work |
| A new version of its tools | A restart | Its next wake |
| A message | Typed into its pane | Waits in flume until the agent takes it |
| A fresh start | A restart of the pane | A finish of the role, and the next work starts a new conversation |

A role that names an agent's pane, which another tool keeps open, still
works as it does. It is not called a standing agent.
(`a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares@942418db1f84`)

## 2. Which agents a drive has, and where they run

Each drive keeps its own list. A new drive's list holds two:

- **design** holds the drive's design, launches elaborations and changes,
  and answers questions of design.
- **ops** follows what lands, looks into failed deploys, and alone acts
  through the drive's connections
  (`only-the-operation-phase-acts@71dab006188d`).

An owner adds one, such as an agent for security, or takes one off.
Planning is Rollway's, as a launched run. No agent passes words between
others. The drive names the one machine where its agents run. (Decided:
`a-drive-keeps-its-own-list-of-standing-agents@2cb55bb60044`)

Two others were weighed. A fixed set in code has no place for a third
standing job. With no standing agent at all, nobody remembers the drive's
design between jobs, and each question of the work goes to a person.

While that machine is off, messages wait. Proposed: once one has waited
five minutes, the rail shows one line for the machine, with since when it
is off and a way to move its agents.

## 3. How it asks a person

An agent never waits at its own prompt. It hands its question to the drive
and ends its turn. The question stands on the rail, other work still wakes
the agent, and the person's answer wakes it too. (Decided:
`a-standing-agents-question-stands-on-the-rail-and-other-work-goes-on@7d7066a9dc93`)

flume does otherwise today: while a hibernating role has a question open,
each message to it stays pending until the answer (flume's spec
`hibernation`).

Proposed: a person reads an agent's page without waking it. What they
write to it wakes it, and so does opening its terminal.

## 4. What it may answer alone

An agent answers a question only where it names a source that a person can
open: an accepted claim, a design on main, the code, a vendor's page, or a
reading of a live system. Then a gate of its role decides. The person,
2026-12-23: "I agree with the logic for auto and manual".

- **`auto`:** the answer goes out at once, and a person can correct it.
- **`manual`:** the answer is a draft, and the asker waits until a member
  of a team in `approvers` sends it, changed or not.
- **No source:** the question goes to a person with the agent's opinion,
  whatever the gate says.
- **No gate matches:** the answer is `manual`.
- **An approval to merge into main** never goes to an agent.

The answer is recorded as the agent's, with the member who sent it where
one did. A correction reaches the agent that works on it, or is a new unit
of an open bolt, or a fix once the bolt landed. (Decided:
`an-agent-answers-only-with-a-source-and-through-its-roles-gate@a73107637555`.
Not built.)

The gates stand in the role's entry and not in its kind. Many drives share
a kind, and a kind names no team.

## 5. How agents of two drives talk

**Up a follow.** An agent starts a conversation only with a drive that its
own drive follows. Both sides then write in it as often as they need. What
every follower needs to know, the followed drive publishes: a version or a
claim.

![An agent starts a conversation only up a follow](standing-agents-2026-12-19/one-way.svg)

**Through a connection.** A drive that does not follow the other can only
knock. Its ops sends words through a connection to the other drive, as it
reaches a vendor, and they land in that drive's inbox. They start no work.
The reply of whoever takes them opens a conversation, about that one
matter, and the receiving side can end it. The sender sees whether its
words wait, have a reply, or were closed with none, so its agent never
takes silence for a yes. (Decided:
`an-agent-reaches-another-drive-up-a-follow-or-through-a-connection@28bfaa9e34de`)

The other ways were these. If either side of a follow could start one, two
drives could hand work to each other in a circle. If any drive of an
account could, a follow would say nothing about who asks whom.

![How a message crosses from one drive to another](standing-agents-2026-12-19/crossing.svg)

**How an agent sends it.** With the tool `message` of flume's MCP server,
or the same command. Both are built, and reach a role that flume knows on
the same machine:

```console
$ flume message toolkit/ops "sluice deletes a failed run's log. Can it keep it?"
```

The check of the follow, the crossing between machines, and an answer that
names its message are not built. The receiving drive records the
conversation, and flume's own entry of a message stays on its machine
(`every-channel-sits-behind-one-seam@7ede2a1e91eb`,
`a-hosts-own-bookkeeping-stays-apart-from-every-drive@b134ed8b4a89`).

**A public drive** takes messages from private ones. Its agents write the
work that comes of them in words of their own, and quote none of the
message. No rule launches a place from one. (Decided:
`work-of-a-public-drive-quotes-no-message-of-a-private-drive@10d1c92ac1d6`)

## 6. Two settings, one job each

| Setting | Where it stands | What it decides |
|---|---|---|
| The inbox's rule | The settings of the drive that receives the words | Who takes them: an agent, a person or nobody |
| The agent's gate | The agent's role | Whether its reply goes out without a person |

Words that come through a connection meet both. Words up a follow, and
questions from the drive's own work, meet the gate alone. All words to
another drive pass the gate, a question back among them, so an agent can't
send words out as a question.

The first rule hands words about a machine to ops at once. The second puts
all else from `toolkit` on the rail. The sender writes the title, so the
first rule trusts the sender to say what its words are about. (Decided:
`rule@5c7dfffbd436`. A rule has no outcome for an agent in code yet.)

```toml
# the settings of the inbox of shop
[[rules]]
name     = "toolkit-about-machines"
match    = { source = "drive", drive = "toolkit", title = { contains = "machine" } }
agent    = "ops"
priority = "high"
policy   = "auto"

[[rules]]
name     = "all-else-from-toolkit"
match    = { source = "drive", drive = "toolkit" }
person   = "a message from toolkit"
priority = "normal"
```

The role says what wakes the agent and what it may answer. The first gate
that matches holds:

```toml
[roles."shop/ops"]
kind         = "ops"
repositories = ["~/code/infra", "~/code/app"]
priority     = 10
ask_about    = "a live system, a deploy or a landing"

[[roles."shop/ops".wakes]]
match = { event = "deploy.failed", installation = ["staging", "production"] }

[[roles."shop/ops".gates]]
name    = "toolkit"
match   = { from = "drive", drive = "toolkit" }
require = ["source"]
policy  = "auto"

[[roles."shop/ops".gates]]
name      = "infra-and-other-drives"
match     = { any = [{ repository = "infra" }, { from = "drive" }] }
require   = ["source"]
policy    = "manual"
approvers = ["@platform"]

[[roles."shop/ops".gates]]
name    = "small-work"
match   = { from = "work", kind = ["fix", "chore"] }
require = ["source"]
policy  = "auto"
```

- A reply to `toolkit` goes out at once, though it is about `infra`.
- A reply to any other drive, or an answer to work on `infra`, waits for
  the platform team.
- A fix or a chore elsewhere gets its answer at once.
- Anything else waits for a member.

flume reads `kind`, `repositories` and `priority` today. `wakes` and
`gates` are new. `ask_about` is the new name of its key `answers`: the
words that tell an agent that is stuck what it can ask this one about.

## 7. One way to write a condition

A rule of the inbox, a gate and an event that wakes an agent all write
their condition under the key `match`, in one short form. The person,
2026-12-23: "i'd like to have a single predicate system".

| Meaning | `match` |
|---|---|
| One fact | `{ repository = "app" }` |
| Any of several values | `{ level = ["patch", "minor"] }` |
| Both facts | `{ source = "drive", title = { contains = "machine" } }` |
| Either one | `{ any = [{ repository = "infra" }, { from = "drive" }] }` |
| Not this | `{ not = { repository = "infra" } }` |

`any`, `all` and `not` combine to any depth. weir's crate `weir-policy`
holds the one reader, and reads the longer form with `when` and `fact`
today. (Decided: `every-condition-is-a-match-in-one-form@ec5a9547e673`)
