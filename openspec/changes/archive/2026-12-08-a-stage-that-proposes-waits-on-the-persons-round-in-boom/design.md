# Design

## Context

See proposal.md, "Why". The accepted decision `a-stage-that-proposes-waits-on-the-persons-round-in-boom@1bb83d5e4340` says what holds:

- While a stage that proposes waits, flume reads `boom wait --origin elaboration:<repository>/<place>` at its pass, and its agent sleeps.
- Accept ends the stage, and the place goes on as its kind says.
- Send back resumes the stage's own session with the notes as its message, as a message resumes a sleeping stage. The agent answers each note with a new version, and the stage waits again.
- Drop, or a withdrawal by the author, drops the place.

What flume has today, on this change's base:

- **The kind format.** flume pins weir's crates at e1109212. weir-kinds' `Stage` there holds `hibernate` and no `proposes`. weir landed `proposes`, the kinds of claims a stage proposes, at d30fa654 (`bolt/a-stage-names-the-boom-kinds-it-proposes`). There, `proposes` is a list of names on a simple kind's stage, empty where left out. A string, a non-string entry or an empty name is refused, naming the field. weir reads it on any stage and judges it against no other field. A statechart kind's stage parameters hold no `proposes`.
- **The end of a stage.** `read_end` in `crates/flume-core/src/end.rs` ends a delivered stage once its agent is quiet: it closes the agent and calls `ended`. A conversation ends at its caller's finish (`acts.rs`). `ended` already ends a `Hibernating` stage whose start is not live.
- **Hibernation.** `crates/flume-core/src/hibernate.rs` claims a start in one compare-and-set write (`hibernate_start`, `HibernatedBy`), closes the agent, and reads the start not live with the stage `Hibernating` (`end_hibernated`). `resume_stage` resumes the stage's own session with words. A message reaches it through `message_hibernating`, an answer through `answer_hibernated`. A drop of a hibernating place ends no agent (`give_up` in `acts.rs`). `pending()` in `pending.rs` reads a `Hibernating` stage as pending nothing, and the settle's `step` takes no step for it.
- **The seams.** No seam reaches a store of claims. The merge queue is the nearest kin. `Binding` holds `place`, `change` and `merge_queue`, read from `[profiles]` by the weir profile. `Resolver::merge_queue` maps a name to a profile, and `Engine::bind` gives `Bound`. `Engine::make_place` refuses a landing kind where no merge queue is bound. The sluice profile runs `sluice` from `PATH` as a short process and reads its JSON.
- **boom.** boom 0.38.0 gives `boom wait`. It exits 0 on accepted, 3 on sent back, 4 on dropped, a reject that says neither or a withdrawal, and 5 where `--timeout` ends first. It answers `boom-wait/1` with `ended`, `acts` and `waiting`. Exit 3 is also boom's exit where it cannot run, and its answer's format, `boom-not-run/1`, tells the two apart. `--drive` is a global option. `--timeout 0s` reads the store once. boom gives the last round that ended, and waits while a version of the origin waits or while no version names it (`a-round-of-an-origin-ends-when-none-of-its-versions-waits`, proposed in boom). `boom query` finds the repository of the working folder from Boom's registered remotes. The boom on this host is 0.29.3, with no `wait`.

The claims this design relies on, beside the decision above:

- the decision's sources: `a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume`, `a-resume-goes-on-with-the-hibernating-stages-own-session`, `boom-wait-returns-when-the-persons-round-ends`, `a-persons-round-on-a-batch-ends-in-accept-send-back-or-drop`; and what it changes and makes possible: `an-elaboration-is-a-flume-kind-that-proposes-claims-to-boom`, `a-note-on-a-narrative-reopens-the-elaboration-that-made-it`, `an-elaboration-ends-with-its-findings-in-boom`;
- the kinds: `flume-defines-no-field-of-the-kind-format`, `a-kind-is-a-simple-kind-or-a-statechart-kind`, `a-repeating-stage-works-one-task-group-at-a-time`, `the-kinds-seam-gives-the-same-kinds-for-the-same-revision-and-changes-nothing`;
- the seams: `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`, `code-outside-a-profile-names-no-tool`, `a-profile-implements-its-seams-interface-and-nothing-of-the-core`, `the-merge-queue-seam-submits-and-reads-and-holds-no-wait`, `a-fake-is-proved-by-its-seams-suite-alone`, `one-conformance-suite-holds-every-profile-to-flumes-contracts`, `tools-at-their-pinned-versions`, `each-process-a-tool-starts-goes-through-weir-residents-child-call`;
- the launch: `flume-refuses-a-launch-that-asks-for-more-than-it-runs`, `a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`, `a-places-drive-is-the-one-its-launch-names`, `a-repositorys-kinds-are-read-at-its-bases-revision-and-its-binding-at-its-default-branch`;
- the stage: `a-stage-ends-only-when-its-deliverable-exists-or-its-agent-stops-short`, `a-delivered-stage-ends-once-its-agent-is-quiet-and-the-next-stage-follows`, `a-conversation-ends-only-on-its-callers-finish`, `a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended`, `a-stuck-stage-ends-short-in-flumes-words-with-one-notice`, `a-message-reaches-a-waiting-agent-or-nothing-at-all`, `each-prompt-gives-its-agent-the-one-way-to-stop-short`, `a-prompt-is-filled-whole-and-never-sent-with-a-blank`;
- the place: `a-drop-or-a-done-makes-the-work-over`, `a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done`, `a-place-moves-on-as-soon-as-a-settle-reads-that-it-may`, `a-settle-reads-only-the-places-where-something-is-pending`, `every-act-of-flume-is-safe-to-repeat`, `flume-never-judges-a-deliverables-content`.

## Goals / Non-Goals

**Goals:**

- A stage that proposes costs nothing while the person reads: no agent, no room, no account, and no process of flume's that waits.
- Boom alone judges its log. flume reads one answer, `boom wait`'s, and keeps no reading of Boom's entries of its own.
- A launch that cannot propose is refused before anything is made.

**Non-Goals:**

- Notes sent outside a round, which flume answers by launching the elaboration's kind again in a new place (`flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work`). That is a change of its own, and it reads the origin this change names.
- A statechart kind's stage that proposes. weir reads no `proposes` there.
- weir's `elaboration` section, its inputs, conclusion, ending and transcripts. flume keeps ignoring it, as `an_elaboration_section_is_ignored` holds.
- A notice of the waiting batch. Boom's page, and the rail with the cloud, show it to the person (`a-waiting-proposal-is-a-card-on-the-rail`).
- A finding beyond the brief, which the agent sends to millpond itself.
- `boom` in the word check of `code-outside-a-profile-names-no-tool`. Its test data names the repository `boomdrivedev/boom`, and comments name Boom's claims by name. The design keeps every boom command and flag inside the profile, and the claim's new version below says so.

## Decisions

### 1. weir's crates move to d30fa654

`Cargo.toml` takes every weir crate at d30fa6549133043236e8f835b2386a3bcf8b29b5, the landing of `bolt/a-stage-names-the-boom-kinds-it-proposes` on weir's main. It is the nearest revision that holds `proposes`. weir-kinds' API there adds `Stage.proposes` and changes nothing else that flume reads. The revision carries weir-resident's and weir-schema's work since e1109212 too, so `events:schema-generated` and the drive store's tests run again at the new pin, and the generated Rust is written again where weir writes it otherwise.

flume's `Stage` gains `proposes: Vec<String>`, `#[serde(default)]`, so a held state written before reads none. `map_stage` in the weir profile reads it from weir's `Stage.proposes` alone (`flume-defines-no-field-of-the-kind-format`). flume's own kinds propose nothing.

### 2. The claims seam

A new seam, `crates/flume-seams/src/claims.rs`, with one trait, `Claims: Send + Sync`:

- `origin(&self, repository: &Path, drive: &str, place: &str) -> OriginNamed`: `Named(String)` or `Refused { reason }`.
- `round(&self, origin: &str, drive: &str) -> RoundRead`: `Waiting { versions }`, `Ended { end, acts }` or `CouldNotRead { reason }`. `RoundEnd` is `Accepted`, `SentBack` or `Dropped`. `RoundAct` gives `act` (its word as Boom gives it), `entry`, `person`, `at`, `reason`, `versions` and `notes`. `RoundNote` gives `name`, `claim`, `version`, `paragraph`, `words` and `selected`, the selected words with the words before and after them.
- `kinds(&self) -> Vec<String>`: the kinds of claims its store keeps.

A read waits for nothing, as the merge queue's submit holds no wait (`the-merge-queue-seam-submits-and-reads-and-holds-no-wait`). The trait names no tool.

A repository binds it in its `[profiles]` table, `claims = "boom"`, read as `merge_queue` is read. `Binding` gains `claims`, `Resolver` gains `claims(profile)`, `Bound` gains `claims`, and `Engine::bind` refuses a name no profile holds, as for the merge queue. A table that names none leaves the seam unbound.

- Not taken: bind it for the host, as the store and the window are bound. A kind's stage proposes for its repository, Boom serves repositories, and the launch must know the profile before it makes anything. The merge queue is bound the same way for the same reason.
- Not taken: the stage's agent waits on Boom by itself. The decision rules it out, since the agent stops while it sleeps.

The seam's binding is a new version of `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed`, proposed below.

### 3. The boom profile

`crates/flume/src/profiles/claims/boom/`, named `boom` in `BuiltIn`. It runs `boom` from `PATH`, as the sluice profile runs `sluice`: a short process, standard input closed, and no terminal session's variables. Every call names the place's drive with the global `--drive`, so it reads the store the stage's agent proposed to (`a-places-drive-is-the-one-its-launch-names`).

- **The origin.** It runs `boom --drive <drive> query --json` in the repository's folder and takes `repository` from its `boom-query/3` answer. Boom alone maps a folder's remote to its repository, so flume keeps no matching of remotes of its own. A refusal gives boom's words. The name is the place's folder name, `<kind>--<name>`, which is unique among the repository's live places. A name not of the form an elaboration's name takes, lowercase letters, digits and hyphens, beginning and ending with a letter or a digit, is refused naming it.
  - Not taken: `boom repo show --json`, with flume matching the folder's remote to Boom's. Two tools would then judge one mapping.
- **The version.** Before it names an origin, it reads `boom --version`. It refuses a boom older than 0.38.0, or none, naming the version found and 0.38.0.
- **The round.** It runs `boom --drive <drive> wait --origin <origin> --timeout 0s --json`. Exit 0, 3 and 4 with a `boom-wait/1` answer give an end with its acts. Exit 5 with `boom-wait/1` gives the versions that wait. Every other exit or answer, `boom-not-run/1` with exit 3 among them, could not read, with boom's words.
  - Not taken: one long `boom wait` per waiting stage, held by flume host. A read at each settle costs one short process, and no process of flume's waits on the person.
- **The kinds.** Boom's seven kinds: invariant, decision, assumption, term, context, narrative and outline.

The profile starts its process as every profile of flume's does today, outside weir-resident's child call. `each-process-a-tool-starts-goes-through-weir-residents-child-call` holds for every profile alike, and moving the profiles to that call is a change of its own. The process ends before the call returns.

### 4. The launch

`Engine::make_place` reads, for each stage that proposes, before it makes anything (`flume-refuses-a-launch-that-asks-for-more-than-it-runs`):

1. A stage that proposes and repeats is refused, naming the kind and the stage. A round of each repetition has no ruling, and flume guesses none.
2. The repository binds a claims profile, else the launch is refused naming the kind, the stage and that the repository binds none.
3. Each kind of claim the stage proposes is one the profile keeps, else it is refused naming the kind of claim.
4. The profile names the place's origin, else it is refused with the profile's words.

The place keeps the origin in its record, `PlaceRecord.claims_origin`, named apart from the clone's git origin that `address` comes from, with its binding (`a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`). Every prompt and every read of the place uses it. A kind with no stage that proposes reaches no claims profile, as a kind that does not land reaches no merge queue.

### 5. The prompt

`prompt.rs` gives a stage that proposes flume's words after its own text and before the way to stop short: the origin each claim names, the kinds the stage proposes, and that flume then waits on the person's round and brings a send back to this session with the notes. A stage that proposes nothing gets none of these words.

- Not taken: a prompt part `{{origin}}` for the kind's author to write. A prompt that left it out would propose under no origin, and no round would ever be found.

### 6. The wait

Where a stage that proposes would end, flume hibernates its agent instead:

- `read_end`, at a delivered stage whose agent is quiet, calls the hibernation step with `HibernatedBy::Round` in place of closing the agent and calling `ended`.
- The caller's finish of a conversation that proposes does the same, in place of finishing it.

The step is the one hibernation already takes (`a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume`): the claim on the start, the close of the agent, and the start not live, the stage `Hibernating`. The same write records `StageHeld.round`, a `RoundHeld`:

- `began`, when the start that proposed began, the resume's start for a resumed session;
- `since`, when the stage began to wait;
- `waiting`, the versions the last read gave;
- `unread`, the words of the last read that could not run;
- `taken`, the entry of the newest act of the last round taken.

A stage that proposes hibernates at its round whatever its kind says of hibernating. Its `hibernates` still governs a conversation idle before its finish. Holding the wait as a hibernation keeps every act that a hibernating stage takes: a message or a resume goes on in its session, a drop ends no agent, and it is never stuck, lost or past its limit.

- Not taken: a stage state of its own for the wait. Every match on the stage's state would then need the hibernating stage's arms again.

This departs from `a-delivered-stage-ends-once-its-agent-is-quiet-and-the-next-stage-follows`, since a delivered stage that proposes waits on its round before it ends. The accepted decision rules it, and the claim's new version below says so.

### 7. The read at each settle

`crates/flume-core/src/round.rs` holds the read. `pending()` gives `Pending::Round` for a place whose current stage is `Hibernating` with a round, so the host's watch settles it (`a-settle-reads-only-the-places-where-something-is-pending`). The settle's `step` reads the round once through the place's bound claims seam, on the place's drive, and then:

- **Waiting** on one version or more: it records the versions and clears `unread`. Nothing else changes.
- **Ended** with its newest act at or after `began` and after `taken`:
  - **accepted:** `ended` ends the stage delivered at the head it reads, or finished for a conversation. The place goes on as its kind says.
  - **sent back:** `resume_stage` resumes its session with `ResumedBy::Round` and the words of decision 8. Once the resumed agent is quiet, decision 6 holds again with a new `began`.
  - **dropped:** the drop of `give_up`, `Over::Dropped`, with flume's words naming each act and who made it. No agent is ended.
- **No round of its own:** the round waits on no version, or its newest act came before `began` or at most at `taken`. The stage ends short in flume's words naming the origin, as a stuck stage does, with one notice naming `flume retry <place>` (`a-stuck-stage-ends-short-in-flumes-words-with-one-notice`). This covers a stage that proposed nothing, a resumed agent that proposed nothing, and an earlier place of the same name whose round ended before this stage began.
- **Could not read:** it records `unread`, and nothing else changes.

Each end is taken in one `update` of the held state, which reads the stage again and sets `taken` with the end it takes. So a second settle that read the same end finds nothing to take (`every-act-of-flume-is-safe-to-repeat`).

The acts' times are their makers' clocks, and `began` is the host's. A round whose newest act comes before the start that proposed began is not that start's: the person acts on versions that the start proposed.

The drop departs from `a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done`, since the person's drop in Boom ends the place's work, as the accepted decision rules. The claim's new version below says so.

### 8. The words of a send back

The resumed agent's prompt is flume's words, then the way to stop short:

- that the person sent the proposal back in Boom, with each act's person and entry;
- each note, with its claim and version, its paragraph, its words, and its selected words between the words before and after them;
- that the agent answers each note with a new version proposed under the same origin, and then stops.

Where the session cannot be carried, the start goes on afresh with the hibernated stage's words first, as any resume does.

### 9. Status

`StageStatus` gains `round`: the origin, `waiting`, `since` and `unread`. The place's line says `waits on the person's round` where it says `hibernating` for any other hibernating stage. Status gives the place's `claims_origin`. The JSON form only gains fields.

### 10. The fakes, the scenarios and the tests

- **The fake claims**, `crates/flume-fakes/src/claims.rs`: an origin a test gives for a place, or a refusal; rounds scripted for each origin and answered in turn, the last again; could not read while told; the kinds a test gives; and a log of each call with its origin and drive. `FakeResolver` binds it.
- **The seam's scenarios**, `crates/flume-conformance/src/seams/claims.rs`, under a `ClaimsHarness`, run against the fake by `the_fake_claims_pass_the_claims_scenarios` in `tests/seams.rs`, and listed in `suite::every()`. Each cites 105 and 106, a seam bound by its profile and a fake for each seam, since the clause list holds no clause of its own for this seam.
- **The boom profile's tests:**
  - against a stand-in boom, `crates/flume/tests/profiles/claims_boom.rs`: a `#!/bin/sh` script the test writes into its scratch folder, which logs each call and answers from the JSON fixtures under `tests/profiles/fixtures/boom/`, as sluice's documents test does. The fixtures' `README.md` names the boom version whose answers they follow. Neither adds a file type that treefmt does not claim;
  - against the pinned boom, `crates/flume/tests/profiles/tools/claims_boom.rs`, which passes the seam's scenarios over a scratch store. boom registers a security key alone and signs a person's act with the `ssh-keygen` on its `PATH`, and no authenticator is at hand in a test. So its harness holds an ed25519 key in software as an `sk-ssh-ed25519@openssh.com` key's, and a stand-in `ssh-keygen` first on the `PATH` of its own calls hands each message to the test, which signs it as the authenticator would, its person present. The pinned boom checks each signature as it checks a person's. The harness makes a scratch store with `boom init --person ada --key <key> --drive <scratch drive>`, registers a scratch repository's remote with `boom repo add`, and proposes, notes, sends back, accepts and withdraws as each scenario asks.
- **The engine's scenarios**, `crates/flume-conformance/src/engine/proposing_stages.rs`, run alone by `a_stage_that_proposes_waits_on_the_persons_round` in `tests/engine.rs`, as `the_drive_store_agrees_with_status` runs its own. The clause list at 3a3b287 holds no clause for this decision, and the coverage check reads clause numbers alone. So each scenario cites its kin's clauses: 212 and 213 for the wait and the resume, 24 to 45 for a stage's end, 52 for the drop, 4 for a refusal, and 56 for status.
- **The launch's refusals** are scenarios of the same module.

### 11. The pinned boom

`devenv.nix` pins boom 0.38.0 from its release as it pins sluice. Its builds are for aarch64-darwin, aarch64-linux and x86_64-linux, each with its hash, and it throws naming the system on any other (`tools-at-their-pinned-versions`). The `tools` tests run that boom. A host that binds `claims = "boom"` runs the boom on its own `PATH`, and the profile refuses one older than 0.38.0.

### 12. The site

`site/` gains the `claims` key of the profiles table, the boom it needs, and a stage that proposes: its origin, its wait, and how accept, send back and drop move its place. It names no cloud's product (`flumes-pages-and-help-speak-to-any-hosts-operator`).

### 13. The claims proposed to Boom

Each is caused by `a-stage-that-proposes-waits-on-the-persons-round-in-boom@1bb83d5e4340`, so the person takes them in one revision batch with `boom accept --cause a-stage-that-proposes-waits-on-the-persons-round-in-boom`.

| Claim | Version | What it is |
|---|---|---|
| `each-seam-is-bound-by-naming-one-profile-and-none-is-guessed` | `5c00dee9bd46` | New version: the claims seam is bound once for each repository, by its `[profiles]` table, and only a stage that proposes reaches it. |
| `code-outside-a-profile-names-no-tool` | `b5d4362bd9a3` | New version: the core names no store of claims either, and a `boom` command or flag outside a profile breaks the rule. |
| `a-delivered-stage-ends-once-its-agent-is-quiet-and-the-next-stage-follows` | `466cfc1948e7` | New version: a stage that proposes waits on the person's round before it ends. |
| `a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done` | `1a3d8d804385` | New version: a round that a stage of the place proposed, ended dropped by the person or withdrawn by its author, also ends its work. |
| `flume-reads-a-proposing-stages-round-at-each-settle-through-its-claims-seam` | `b9b502a05a4f` | New decision: decisions 3, 4, 6 and 7, the origin's name, the read at each settle, the round a stage takes, and a stage with no round of its own ending short. |

## Risks / Trade-offs

- [A host's boom is older than 0.38.0, as on this host today] → The launch is refused naming the version found and the one needed, so no stage waits on a read that cannot run.
- [The person's machine and the host disagree on the time] → A round counts as the stage's only where its newest act is at or after the start that proposed began. A clock behind by more than the time between a proposal and its accept would read an accept as an earlier place's, and the stage ends short with words naming the origin. A retry or a resume carries it on, and nothing is lost.
- [A settle reads each waiting round with one process] → `--timeout 0s` reads once, and only a place with a stage that waits on its round is read. A host with many waiting rounds spends one short process for each at each settle.
- [The weir pin moves 86 commits at once] → weir-kinds changes only by `proposes`, and the pin's other crates are run by the checks of their projects at verify.
- [A place relaunched with the name of a tidied place shares its origin] → Decision 7 reads an earlier place's round as no round of this stage's own. A later change that launches a new place for notes names the new place, so the origins differ.

## Migration Plan

A held state written before reads no `proposes`, no round and no origin, and runs as before. A repository's binding with no `claims` key runs as before. A repository that adopts a kind that proposes adds `claims = "boom"` to its `[profiles]` table on its default branch, and its hosts run boom 0.38.0 or later.
