# launch-offers Specification

## Purpose
What flume host does with each launch that the cloud's planning offers in a drive's store: which offers are open, the take and its settled order, the place it launches, the decline and its reason, the lease's renewal, its expiry by the host's clock, and its replacement.

## Requirements

### Requirement: An offer is open while its lease is the launch's newest and live

flume host SHALL read each launch's offers, takes and declines in its store's settled order. An offer SHALL be open where its lease's number is the launch's newest, the newest expiry offered at that number is after the host's clock, and no settled take names that lease. flume host SHALL take or decline only an open offer (`an-expired-offer-is-neither-launched-nor-acted-on`).

#### Scenario: An offer past its expiry

- **WHEN** the engine scenario `an_offer_past_its_expiry_is_left` brings an offer whose expiry is before the fake clock, of a repository the fake host has no clone of, and flume host decides the store's offers
- **THEN** the store holds no take and no decline of it

#### Scenario: An offer a settled take holds

- **WHEN** the engine scenario `an_offer_another_host_took_is_left` brings an offer and another host's take of its lease, and flume host decides the store's offers
- **THEN** the store holds no take and no decline of this host's

#### Scenario: An offer at an older number

- **WHEN** the engine scenario `only_the_newest_lease_is_open` brings offers of one launch at leases 1 and 2, each live, and flume host decides the store's offers
- **THEN** the host's one take names lease 2

### Requirement: flume host decides each attached drive's offers at each run of its lead

flume host SHALL decide the open offers of each store whose drive a `host.toml` names, with the host's id that the first such file gives, at each run of its lead and whenever the store's offers, takes or declines change. It SHALL decide no offer of a store that no `host.toml` names.

#### Scenario: An offer in an attached drive's store wakes the lead

- **WHEN** the unit test `an_offer_in_an_attached_drives_store_wakes_the_lead` leads flume host's stores with a `host.toml` naming a drive and the host `hst-` and 32 hexadecimal digits, and brings an offer into that drive's store as its sync would
- **THEN** the lead runs, and the store holds a decline or a take of the offer that names that host

### Requirement: A host takes an offer it lacks nothing for by its take

flume host SHALL take an open offer that it lacks nothing for by committing `v1.LeaseTaken` with the launch, the lease's number, a new place's id, the host's id and the time by the host's clock. A take of a lease that the host's copy already holds a take of by the host SHALL commit nothing (`flume-takes-a-launch-only-under-a-lease-while-its-stream-has-room`, `every-act-of-flume-is-safe-to-repeat`).

#### Scenario: A take, and the same offer decided again

- **WHEN** the engine scenario `a_host_takes_an_offer_it_can_run` holds the fake drive store's commits unsettled, brings an offer of a repository the fake host has a clone of, and flume host decides the store's offers twice
- **THEN** the store's copy holds one take of the lease, naming the host and a place's id of 32 hexadecimal digits, and no place is launched

### Requirement: A place launches only from the first settled take of its lease

flume host SHALL launch a place from its take only once the take is settled, is the first take of its lease in the store's settled order, and the lease's newest expiry is after the host's clock. A host whose take is not the first SHALL launch nothing and commit nothing more for that lease (`one-host-at-a-time-holds-a-launchs-numbered-lease`, `a-lease-goes-to-the-first-take-in-the-stores-order`).

#### Scenario: The first settled take

- **WHEN** the engine scenario `the_first_settled_take_launches_its_place` settles the host's take of an offer and flume host decides the store's offers again
- **THEN** the store holds one `PlaceLaunched` whose place is the take's and whose lease is the take's, and status gives the place

#### Scenario: The first of two settled takes

- **WHEN** the engine scenario `the_first_of_two_settled_takes_launches_its_place` settles the host's take of an offer, brings another host's take of the same lease after it, and flume host decides the store's offers again
- **THEN** the store's settled order holds the host's take first, and the store holds one `PlaceLaunched`, whose place is the host's take's

#### Scenario: Another host's take settled first

- **WHEN** the engine scenario `a_take_settled_second_launches_nothing` holds the host's take unsettled, brings another host's take of the same lease, then settles the host's take and decides the offers again
- **THEN** the store's settled order holds the other host's take first, no place is launched, and the host commits nothing more for that lease

#### Scenario: A take settled after its lease's expiry

- **WHEN** the engine scenario `a_take_settled_late_waits_for_its_renewal` settles the host's take once the fake clock is past the lease's expiry, decides the offers, then brings an offer at the same number with a later expiry and decides them again
- **THEN** no place is launched at the first decision, and one place is launched at the second

#### Scenario: A restart between the take and the launch

- **WHEN** the engine scenario `a_take_launches_once_across_a_restart` settles the host's take, decides the offers, restarts the engine over the same fakes and decides them again
- **THEN** the store holds one `PlaceLaunched` for the take's place

### Requirement: A place from an offer runs the offer's launch under its lease

A place launched from a take SHALL have the take's place id and run in the host's clone of the offer's repository, in the offer's drive, with the offer's kind, name, brief, base, stream, priority and intent, where the offer gives each. Its `PlaceLaunched` and each later event of the place SHALL name the lease (`each-leased-event-names-its-lease-and-each-act-runs-once`, `a-places-drive-is-the-one-its-launch-names`).

#### Scenario: The offer's launch

- **WHEN** the engine scenario `a_place_runs_the_offers_launch_under_its_lease` launches a place from a settled take of an offer of `acme/atlas`, the kind `flume/fix@2`, the name `store-drives` and a brief, and the place's code stage starts
- **THEN** status gives the place in the fake host's clone of `acme/atlas`, of that kind, name and brief, in the store's drive, and its `PlaceLaunched` and its `StageStarted` each name the launch and the lease's number

### Requirement: An offer brings its launch's parameters

flume host SHALL decide a `v7.LaunchOffered` as it decides a `v1.LaunchOffered`, and offers of one launch in the two forms SHALL be one launch, whose newest lease counts. The parameters of a `v7.LaunchOffered` SHALL be the launch's, byte for byte, and null SHALL be none. flume SHALL read none of them, and put none of them in a prompt, its log or a status (`a-launch-carries-parameters-that-flume-never-reads`).
#### Scenario: An offer's parameters

- **WHEN** the engine scenario `an_offers_parameters_reach_its_command` launches a place from a settled take of a `v7.LaunchOffered` of a kind whose first stage runs `rollway planning find {{params}}`
- **THEN** the command is given the path of a file that holds exactly the offer's parameters, and no event that flume commits, held state, status or line of its log holds them

#### Scenario: An offer of version 7 with null parameters

- **WHEN** the engine scenario `an_offer_of_version_7_with_null_parameters` brings one of a kind that asks for no parameters, and one of a kind whose command asks for them
- **THEN** the first launches its place with no parameters, and the host declines the second naming `kind`, its words saying first that the kind is here and the launch brought no parameters

#### Scenario: An offer that came before flume host started

- **WHEN** the engine scenario `an_offer_from_before_the_start_is_taken_once` brings a `v7.LaunchOffered` ten minutes before flume host starts, its lease still live, and flume host starts three times and decides the store's offers at each
- **THEN** the store holds one take of it and one launch

#### Scenario: Two forms of one launch's offers

- **WHEN** the unit test `offers_of_two_versions_are_one_launch` folds offers of one launch in versions 1 and 7, in either order
- **THEN** they give one launch, at its newest lease, with that lease's parameters

### Requirement: An offer of version 9 names its planned work

flume host SHALL decide, take, decline and renew a `v9.LaunchOffered` as it does the two older forms, which are one launch with it. It asks for no hold. Two launches SHALL be tries of one work where the offers of both name the same planned work, in one repository and under one kind and name. flume host SHALL neither take nor launch a launch whose work a later launch tries again (`a-unit-that-came-back-is-tried-again-or-dropped`).

#### Scenario: An offer of version 9

- **WHEN** the unit test `an_offer_of_version_9_names_its_work_and_its_saved_commit` folds an offer of version 1 at lease 1 and one of version 9 at lease 2 of one launch, and compares it with launches of the same work, of other work and of none
- **THEN** they give one launch at lease 2 with its parameters, its planned work, its saved commit and no hold, and only a launch of the same work under the same kind and name is another try of it

#### Scenario: A renewal in a newer form

- **WHEN** the unit test `a_renewal_in_version_9_is_the_offer_that_version_7_made` and the test `a_renewal_in_version_9_starts_no_other_place` offer a launch in version 7, and again in version 9 at the same number with a later expiry, once its place runs and between its take and its launch
- **THEN** they are one offer with one take and one place, which goes on past the first expiry, and a later try of the work that version 9 names goes on from its branch

#### Scenario: An offer's whole way through the stores

- **WHEN** the test `a_next_try_goes_on_from_the_branch_of_an_offer_in_the_store` writes an offer in version 9 to the store of a drive as flume host opens it, lets flume host decide it, commits on its branch, and offers the same planned work as another launch
- **THEN** the first offer is read from the store, taken and launched under its lease, and the second place takes up the first one's branch at its head

#### Scenario: An offer that is withdrawn or tried again

- **WHEN** the engine scenario `an_offer_withdrawn_or_tried_again_starts_nothing` brings an offer of version 9 that nobody renews until it expired, and then an offer whose work a later launch tries again, both live
- **THEN** the first is neither taken nor launched, and of the two the later launch alone is

### Requirement: An offer that names a computer is that computer's alone

flume host SHALL neither take nor decline an offer of version 10 whose `host` names another computer, whatever it lacks for it, and SHALL decide one that names itself as any other.

#### Scenario: Another computer's offer, and this one's

- **WHEN** the engine scenario `an_offer_of_another_computer_is_left` brings two offers that name another computer, one of a repository the fake host has no clone of, and one that names this host
- **THEN** the store holds a take of the last alone, and no decline

### Requirement: An event that does not read holds up no other launch

An offer, a take or a decline in the store that its version's schema refuses SHALL change no launch, and every other launch SHALL be decided as it is without it. While it can be an offer of its launch at a newer lease, or another host's take of the launch's newest lease, flume host SHALL take and launch nothing of that launch.

#### Scenario: One bad offer among good ones

- **WHEN** the unit test `an_offer_that_its_schema_refuses_holds_up_no_other` brings into a store, as its sync would, an offer in version 9 whose planned work's id its schema refuses between two good ones, then two refused renewals of a good one, and then good offers of both launches
- **THEN** the two good ones are launched, each refused launch is said once, the refused renewals move no expiry, and the good offers stand in for the refused

#### Scenario: An event that does not read

- **WHEN** the unit test `an_event_that_does_not_read_is_passed_over` folds offers of two launches with an offer, a take or a decline of one of them that does not read
- **THEN** the offers are as they are without it, it holds back its own launch alone where it can be a newer offer or a take of the newest lease, and a later offer of its launch stands in for it

### Requirement: An event that does not read is said once

flume host SHALL say in its log, once while it stays so, each offer, take or decline that does not read, its launch, its lease and why. Status SHALL give it among the offers that wait, until it expired or a later offer of its launch stands in for it.

#### Scenario: A refused offer looked at again

- **WHEN** the unit test `an_offer_that_its_schema_refuses_holds_up_no_other` decides the store's offers three times while a refused offer stands, and again once a good offer of its launch followed
- **THEN** the log names the refused offer's launch once, each look gives it among what it left, and the looks after the good offer do not

### Requirement: An offer that names a saved commit is never begun anew in silence

flume host SHALL decline an offer that names a saved commit, naming `blocked` and, in its words, the commit, since flume fetches no saved commit yet. It SHALL start no place for it (`a-launch-granted-again-starts-from-its-base`).

#### Scenario: An offer that names a saved commit

- **WHEN** the engine scenario `an_offer_of_a_saved_commit_is_declined` brings an offer of version 9 whose `saved` names a commit, on a host that keeps a branch of the same work
- **THEN** the host declines it naming `blocked` and the commit, launches nothing, and the kept branch stands as it stood

### Requirement: A launch from a won take that flume refuses ends refused

A launch from a host's first settled take that flume refuses SHALL end its place `refused` under the lease. Where flume refuses it before its `PlaceLaunched`, flume host SHALL commit the place's `PlaceLaunched`, with the offer's name, kind and repository, the base offered or the clone's default branch and no branch, and its `PlaceEnded` `refused` in one commit, so no lease stays held by no place.

#### Scenario: A kind gone between the take and the launch

- **WHEN** the engine scenario `a_launch_refused_after_its_take_ends_refused` takes an offer whose kind a host source gives, removes that source before the take settles, settles the take and decides the offers again
- **THEN** the store holds the take's place launched and ended `refused`, each under the lease, and no place stands on the host

### Requirement: A place from an offer names no recipient

A place launched from an offer SHALL name no recipient, and SHALL NOT be refused for naming none: the drive's members answer its questions by moves in its store, and its end reaches planning as its `PlaceEnded` (`a-members-move-on-a-places-question-is-an-event-in-flumes-store`, `a-places-end-reaches-the-cloud-as-an-event-in-flumes-store`).

#### Scenario: No recipient

- **WHEN** the engine scenario `a_place_from_an_offer_names_no_recipient` launches a place from a settled take with `FLUME_RECIPIENT` unset, no session and no role behind its stream
- **THEN** the place is launched, and status gives it no recipient

### Requirement: An offer's repository is the host's clone of it

flume host SHALL find an offer's repository only at the host's one clone of it, the bare repository `<root>/<owner>/<name>/<name>.git` under the root of clones that the host's configuration names, by the offer's `owner/name`, and SHALL launch in the folder `<root>/<owner>/<name>`. With no root named, the host SHALL have no clone. It SHALL make no folder of its own and clone nothing (`flume-hosts-clone-is-the-hosts-one-clone-of-a-repository`).

#### Scenario: The clone under the root the configuration names

- **WHEN** the unit test `the_hosts_clone_of_a_repository_is_under_its_clone_root` names a scratch root of clones holding a bare repository at `acme/atlas/atlas.git` and a plain folder at `acme/other/other.git`, and asks the host for `acme/atlas`, `acme/other` and `acme/gone`, and then names no root and asks for `acme/atlas`
- **THEN** the host gives the folder `<root>/acme/atlas` for the first, none for the second and the third, and none once no root is named

### Requirement: A host declines an offer naming the first thing it lacks

flume host SHALL decline an open offer it cannot take by committing `v10.LaunchDeclined` with the first thing in the way as its `reason`, and words that say why: `repository`, no clone it can launch in; `kind`, a kind flume cannot run there, or an offer it cannot run as it is; `stream`, no stream it can run; `blocked`, something else in the way of a host that has the repository and the kind; `room`, no room (`a-launch-is-offered-only-to-hosts-that-can-take-it`).

#### Scenario: Each lack

- **WHEN** the engine scenario `a_host_declines_naming_the_first_thing_it_lacks` brings an offer of a repository the fake host has no clone of, one of a kind that no lock records, one naming a stream the host does not declare, one whose stream has no room, and one of no clone naming no declared stream
- **THEN** the store holds one decline of each, naming `repository`, `kind`, `stream`, `room` and `repository` in turn, the kind's naming the lock

### Requirement: An offer of a kind that the host's settings do not take is declined

An offer of a kind that `[host] kinds` does not take SHALL be declined as `kind`, its words opening with "this computer's settings take", and flume host's log SHALL call it no lack. A name that gives its source SHALL be judged before the clone is looked for, and any other once it is resolved (`a-launch-is-offered-only-to-hosts-that-can-take-it`).

#### Scenario: A kind not taken

- **WHEN** the engine scenario `an_offer_of_a_kind_the_settings_do_not_take_is_declined` brings an offer of `timber/apply` whose repository has no clone, under `except`, then one of `fix` under `only`, and then has the settings take every kind
- **THEN** each is declined once as `kind` in the settings' words, and the second's lease is then taken with no new offer

#### Scenario: Two hosts of one drive on one computer

- **WHEN** the end-to-end test `two_users_of_one_computer_share_a_drive_by_their_kinds` gives two hosts, each with its own state, settings, data and clone of one bare origin, the stores of one drive, the settings of one `only` a publish and a deploy, those of the other `except` the two, and offers a chore, a talk, a publish and a deploy
- **THEN** each launch is taken by the host whose settings take its kind and declined once by the other, as `kind` in the words of its settings, and the host that declined asked no merge queue to equip anything and made no branch, worktree or place of it

### Requirement: A decline says its cause apart from its reason

Where something other than a lack is in the way, a decline's words SHALL open with it. Its `reason` SHALL be `blocked` for a branch, a saved commit, a base, settings, a folder, a merge queue, a change of the name or an older place that stands; `kind` for the name, a hold, or a kind that cannot run or settings do not take; and `stream` for one that is here and runs no agent. flume host's log SHALL call a thing lacking only where it is (`a-wait-or-a-failure-shows-where-the-person-acted`).

#### Scenario: Each cause of a decline

- **WHEN** the engine scenario `a_decline_says_each_cause_apart` brings an offer for each cause of its table: no clone, a kept branch, a branch flume did not make, a saved commit, a base and a binding that do not read, no such kind, a kind that the settings do not take, a change of the name on the base, a name that makes no place, a hold, no such stream, a full stream and a stage that waits before it
- **THEN** each is declined once for the reason its row names, its words open with its cause and say when flume looks again, and the log says "lacking" only of a clone, a kind, a stream and room that are not there

### Requirement: An offer that waits says when it is looked at again

Each decline's words, the log's line of an offer that is left and status SHALL say when flume host looks at the offer again: 60 seconds after the last run of its lead over every store, and at each change of the store's offers. Once nothing is in the way and its lease stands, flume host SHALL take the launch with no new offer (`a-launch-is-offered-only-to-hosts-that-can-take-it`).

#### Scenario: A kept branch taken away

- **WHEN** the engine scenario `a_kept_branch_taken_away_frees_its_offer` has an offer declined for a branch that flume kept, removes the branch while the lease stands, and decides the offers again
- **THEN** the host takes the same lease and launches its place from the base, with no new offer and no second decline

### Requirement: A stream has room for an offer while a stage would start in it now

A stream SHALL have room for an offer where no stage waits for room in it, and the agents running on the host and in the stream are under the host's bound and the stream's less what its other labels hold reserved, as a stage's start counts them. A host with no bound and a stream with none SHALL have room.

#### Scenario: A stream with a stage waiting

- **WHEN** the engine scenario `a_stream_with_a_stage_waiting_has_no_room` gives the stream `work` a bound of one agent, launches two places there so one stage waits for room, and brings an offer naming `work`
- **THEN** the host declines it naming `room`

### Requirement: An offer of a kind with no agent waits for no agent's room

An offer of a kind that runs no agent, each of whose stages runs a command or that is a base place's, SHALL be decided with no look at the room of the host or the stream, and no stage that waits there SHALL hold it. A kind with one stage of an agent SHALL need room (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`).

#### Scenario: A kind with no agent on a full host

- **WHEN** the engine scenario `a_kind_with_no_agent_waits_for_no_agents_room` brings offers of a kind of one command, of a base place and of a kind of a command and an agent, to a host and a stream each at its bound of one agent, where a stage waits
- **THEN** the first two are taken, the command runs and no agent opens, and the third is declined naming `room`

### Requirement: A host declines a lease once for each thing in the way

flume host SHALL commit a decline of a lease only where no decline of its own of that lease names the same thing, also where two things come and go in turn. No room SHALL be one thing, whatever its words, and other details in the words SHALL make no new decline. Once nothing is in the way, it SHALL take the offer (`a-launch-is-offered-only-to-hosts-that-can-take-it`).

#### Scenario: The same thing, then room

- **WHEN** the engine scenario `a_declined_offer_is_taken_once_it_can_be` declines an offer for `room`, decides the offers again with the stream still full, then ends the stream's running agent and decides them again
- **THEN** the store holds one decline of the lease and then the host's take of it

#### Scenario: Two things in turn

- **WHEN** the engine scenario `a_lease_is_declined_once_for_each_thing` has a kept branch and a base that does not read stand in an offer's way in turn, twice, with a restart between, and in another run a change of the name on the base and then one that does not read
- **THEN** the store holds two declines in each run, both `blocked`, one opening with each thing

### Requirement: A failure that stays is declined

A failure that says nothing of the launch, a merge queue or a branch that cannot be read, and an older place that still stands, SHALL be declined as `blocked` once it stood in an offer's way at each look for ten minutes, by flume host's memory, also over the launch's next lease (`a-host-declines-an-offer-once-for-each-lack-it-names`). Until then flume host SHALL leave the offer.

#### Scenario: A merge queue that stays away

- **WHEN** the engine scenario `a_failure_that_stays_is_declined` looks at an offer each minute while the merge queue cannot be read, then while its stream is full, then while the queue is away again, and then with nothing in the way
- **THEN** the store holds no decline before ten minutes, then one of the queue and one for `room`, and then the host's take of the lease

#### Scenario: A merge queue that read in between

- **WHEN** the engine scenario `a_failure_that_went_stands_anew` has the queue away for nine minutes, back for one look with the stream full, and away again
- **THEN** it is declined once it was away for ten minutes the second time

#### Scenario: A failure over two leases

- **WHEN** the engine scenario `a_failure_stands_over_two_leases` has the lease run out while the queue is away, and the launch offered at its next lease two minutes later
- **THEN** the next lease is declined ten minutes after the queue was first found away

#### Scenario: An old place that stays

- **WHEN** the engine scenario `an_old_place_that_stays_is_declined` offers a launch at lease 2 while its place holds a file that is not committed, for twelve minutes, and then the file goes
- **THEN** lease 2 is declined once, naming the file, and its place is launched once the file is gone

### Requirement: A lease's expiry is the newest offered at its number

flume host SHALL read a lease's expiry as the newest expiry that the store offers its launch at the lease's number, so each renewal that planning makes moves it. flume host SHALL commit no renewal of its own (`planning-renews-a-taken-lease-while-its-host-is-alive`).

#### Scenario: A renewal

- **WHEN** the engine scenario `a_renewal_moves_the_leases_expiry` launches a place from an offer, brings an offer at the same number with a later expiry, and moves the fake clock past the first expiry
- **THEN** the place's waiting stage starts, and the store holds no event of the host's that renews the lease

### Requirement: A place past its lease's expiry starts and submits nothing

While its lease's expiry is at or before the host's clock, a place SHALL start no stage run and submit nothing to its merge queue, and its running agent SHALL go on. A renewal at its lease's number SHALL let it go on (`an-expired-offer-is-neither-launched-nor-acted-on`, `the-drive-gives-its-leases-a-grace-after-an-outage`).

#### Scenario: A stage waiting past the expiry

- **WHEN** the engine scenario `a_place_past_its_leases_expiry_starts_nothing` moves the fake clock past the lease's expiry of a place whose next stage may start, settles, then brings a renewal at its number and settles again
- **THEN** the stage does not start at the first settle and starts at the second, and the place is not ended

#### Scenario: A submission past the expiry

- **WHEN** the engine scenario `a_place_past_its_leases_expiry_submits_nothing` moves the fake clock past the lease's expiry of a place whose last stage delivered and whose kind lands, settles, then brings a renewal at its number and settles again
- **THEN** the fake merge queue takes no submission at the first settle and takes one at the second

### Requirement: A replaced lease drops its place

Where the store's settled order offers a place's launch at a newer lease's number, flume host SHALL drop the place as a drop does, committing its `PlaceEnded` `dropped` under its own lease first (`a-host-has-no-runner`, `a-launch-granted-again-starts-from-its-base`). While an older place of the launch cannot be dropped or stands untidied, flume host SHALL leave the newer lease, saying what it waits on in its log and in status.

#### Scenario: An offer at the next number

- **WHEN** the engine scenario `a_replaced_lease_drops_its_place` launches a place from a take of lease 1, then brings an offer of the same launch at lease 2 and settles
- **THEN** the store holds the place ended `dropped` under lease 1, before any take of lease 2, and its agent is ended and its place removed as a drop removes them

#### Scenario: An old place that holds files

- **WHEN** the engine scenario `a_newer_lease_waits_for_an_old_place_with_files` offers a launch at lease 2 while its place holds a file that is not committed, with its end and without, and then the file goes
- **THEN** lease 2 is not taken while the place stands, its status names the folder and the file, and the launch is launched once the place is gone

### Requirement: A replaced lease's place starts and submits nothing

From the offer of the newer lease, or of a later try of its work, until its end, the old place SHALL start no stage run and submit nothing (`a-lease-replaced-drops-its-old-place`).

#### Scenario: A finished stage under a replaced lease

- **WHEN** the unit test `a_replaced_lease_stops_its_place_before_it_is_dropped` offers a launch at lease 2 while its place at lease 1 stands, and the engine scenario `a_newer_lease_goes_on_from_a_kept_branch` does so with a commit of a quiet agent on its branch and no watch kept over the host
- **THEN** the old place has no leave to start or submit, nothing of it lands, and the new place goes on from its commit

### Requirement: A later try replaces an earlier try's place

A place of an earlier try of a launch's planned work SHALL be dropped, and waited for, as a place of an older lease of the launch is (`a-unit-that-came-back-is-tried-again-or-dropped`).

#### Scenario: A second try beside files that nobody committed

- **WHEN** the engine scenario `a_second_try_waits_for_files` offers a work again while the place of its first try holds a file that is not committed, with its end and without, and then the file goes
- **THEN** the offer waits naming the folder and the file, and the new place then goes on from the first try's commit

### Requirement: Work that landed in any try starts nothing

Where a place of an offer's launch, or of an earlier try of its planned work, landed, flume host SHALL neither take nor decline the offer, and SHALL drop each other place of its own of those launches (`a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged`, `a-lease-replaced-drops-its-old-place`).

#### Scenario: A second try beside a submission

- **WHEN** the engine scenario `a_second_try_beside_a_submission` offers a work again while the merge queue holds the submission of its first try's place open, and in another run where that submission landed before the drop
- **THEN** in the first the submission is withdrawn and the new place goes on from the branch, and in the second the first place ends `landed` and the offer is neither taken nor launched

### Requirement: A replaced lease leaves the branch and the places on it

The end of a place for a newer lease of its launch SHALL remove no branch. A place on the branch of a base place SHALL neither hold up the base place's newer lease nor be ended by it (`places-are-independent`, `a-launch-granted-again-starts-from-its-base`).

#### Scenario: A place on the old one's branch that does not read

- **WHEN** the engine scenario `a_newer_lease_waits_for_no_place_on_its_branch` offers the launch of a base place again while a place on its branch does not read
- **THEN** the base place goes on at lease 2 with its branch at the head it had, and the place on its branch has no end

### Requirement: A launch granted again goes on from its branch

A launch from a take of a lease whose launch, or an earlier try of whose work, had an earlier place SHALL go on from that place's branch, at the branch's head, with no head named. A base place SHALL take its branch up where the merge queue lands it, on its remote or on the computer that holds it, and any other place the branch that this computer kept. Only where the branch is gone SHALL the launch start from its base (`a-launch-granted-again-starts-from-its-base`).

#### Scenario: An old place that had commits

- **WHEN** the engine scenario `a_newer_lease_goes_on_from_a_kept_branch` offers a launch at lease 2 whose place at lease 1, a fix and then a base place, holds work that its base lacks
- **THEN** the old place is dropped and tidied, and the new one stands on the same branch at the same head, with no branch removed, closed or opened for it

#### Scenario: A computer that slept over a base place

- **WHEN** the engine scenario `a_base_place_goes_on_when_its_computer_is_back` lands one unit on a base place's branch and leaves another with a commit, moves the clock past each lease, and offers the base place at lease 2 and then each unit, in a repository with a remote and in one without
- **THEN** the base place goes on at its branch's head, which holds the landed unit, while the other unit's place stands; the landed unit is not launched again; and the other goes on from its commit under its own lease 2

#### Scenario: A file that nobody committed

- **WHEN** the same engine scenario has the half built unit's place hold a file that is not committed
- **THEN** the base place goes on, the unit's lease 2 waits naming the folder and the file, and the unit goes on from its commit once the file is gone

#### Scenario: A second try over real git

- **WHEN** the test `a_second_offer_stands_on_the_commit_of_the_first_try` commits in the worktree of a first try over a real git repository, has it dropped by its caller or by the second offer after its computer slept, and offers the work again
- **THEN** the second try's worktree stands on that commit, on the same branch, and the base did not move

#### Scenario: A second try of a unit

- **WHEN** the engine scenario `a_second_try_goes_on_from_the_kept_branch` ends a fix with one commit on its branch and nothing merged, or leaves it, or a base place, standing past its lease, and offers the same planned work as another launch in version 9
- **THEN** the new place stands on the same branch at the same head, with no head named, no decline and no refusal

#### Scenario: A second try with no kept branch

- **WHEN** the engine scenario `a_second_try_with_no_kept_branch` offers a work again whose first try another computer took, and whose branch this computer does not hold
- **THEN** the new place starts from its base

### Requirement: A kept branch of other work moves aside

Where the newest place that this computer made under an offer's kind and name was of other planned work of the same drive, and flume keeps a record of its branch, flume SHALL move the branch to `<branch>--<launch>-<lease>` of the lease that left it, with every commit and its record. It SHALL name the branch, its head and its new name in its log, and start the new place from its base (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A branch of other work under the same name

- **WHEN** the engine scenario `a_branch_of_other_work_moves_aside` keeps a branch with one commit of one planned work, and offers another planned work under the same kind and name, with flume's record of the branch and without
- **THEN** with the record the commit stands on the branch's new name, its record with it, and the new place starts from its base; without it the branch stands as it stood and the offer is declined naming it

### Requirement: Any other branch blocks an offer

An offer whose branch stands SHALL be declined naming the branch and its head, with the branch left as it stands, where the branch is neither of the offer's work nor kept of other planned work of the same drive. A branch of a launch by hand, of an offer that names no planned work and of another drive's work is such a branch (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A branch of other work in the stores

- **WHEN** the test `a_branch_of_other_work_is_told_by_the_stores` keeps a branch of an offer in version 9 that a drive's store holds, and offers another planned work under its name in the same drive, and in another
- **THEN** in the same drive the branch moves aside with its commit and the place starts from its base, and in another the offer is declined naming the branch and its head

#### Scenario: A branch of no planned work of the drive

- **WHEN** the engine scenario `a_branch_of_no_work_of_the_drive_is_never_moved` offers a planned work under the name of a branch that flume kept of a launch by hand, of an offer in version 1, and of another drive's planned work
- **THEN** each offer is declined naming `repository`, the branch and its head, and the branch and its record stand as they stood

#### Scenario: An offer that names no planned work

- **WHEN** the engine scenario `an_offer_of_no_planned_work_moves_nothing` offers a launch in version 1, and one in version 7, under the name of a kept branch of another launch
- **THEN** the offer is declined naming `repository` and the branch's head, and the branch stands as it stood

### Requirement: A later try whose branch is refused ends refused

flume host SHALL take a later try of planned work whose branch is refused, and end it `refused` with the words that name the branch and its head, so that its work comes back. It SHALL NOT decline it for that branch (`a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged`).

#### Scenario: A refused retry in the stores

- **WHEN** the test `a_refused_retry_ends_once_in_the_store` offers a work again, over the stores as flume host opens them, whose kept branch a person took up by hand
- **THEN** the store holds one take of it and one end `refused`, whose words name the branch and its head, and a flume host that starts again does nothing more of it

#### Scenario: A second try whose branch is refused

- **WHEN** the engine scenario `a_second_try_whose_branch_is_refused_ends_refused` offers a work again after a launch by hand took up the branch of its first try and was dropped
- **THEN** the store holds one take of the second try and one `PlaceEnded` `refused` under its lease that names the branch, and no decline, and the branch stands as it stood

### Requirement: A base place's branch is never opened anew while it may stand

While the branch of a base place granted again cannot be read, the take SHALL wait and say why. A host that lacks a branch that lands on no remote, and that another computer took before, SHALL decline the offer naming `repository` (`a-launch-granted-again-starts-from-its-base`).

#### Scenario: Another computer takes the newer lease

- **WHEN** the engine scenario `another_computer_takes_a_base_place_up` offers at lease 2 a base place that another computer took at lease 1, whose branch the host's copy lacks, with the branch on a remote and with none, and then has the first computer come back once another holds lease 2
- **THEN** the place stands at the branch's head on the remote, the offer with no remote is declined naming `repository` and the branch, and the first computer drops its old place and closes no branch

#### Scenario: A base place's branch that is gone from its remote

- **WHEN** the engine scenario `a_newer_lease_opens_a_branch_that_is_gone` offers a base place's launch at lease 2 while the host's copy still names the branch, which its remote no longer holds, with the remote out of reach and then in reach
- **THEN** the take waits with the fetcher's words while the remote is out of reach, and the branch is opened anew from the base once the remote answers that it holds none

### Requirement: An offer's decision reads the copy

flume host's decision of an open offer SHALL read the launch's base as
the host's copy holds it, where its merge queue lands it, else at
`origin`, else the host's own branch, asking the host's fetcher
nothing; a decision is made at each run of the lead, and it is no act.
The launch from the host's won take SHALL read its base through the
host's fetcher, as every launch does
(`a-host-fetches-only-for-an-act-even-under-load`,
`sluice-host-alone-fetches-and-only-when-an-act-asks`).

#### Scenario: An offer waiting for room

- **WHEN** the engine scenario `calls` brings an offer of a change on `main` into a stream bound at no agent and decides the drive's offers at each of 100 rounds
- **THEN** the host declines it once, naming `room`, each decision reads `main` with the fake merge queue's `base_held`, and the fake fetcher logs no `head` and no `record_default_branch`

### Requirement: A host decides an offer from its copy

flume host SHALL resolve an open offer's launch for its take or its decline with the base as the host's copy holds it: where its merge queue lands it, else `origin/<base>`, else the clone's own branch, with no call to a remote, no ask of the host's fetcher and no git process. Only a launch from a won take SHALL read its base as a launch reads it (`flumes-reads-start-no-git-process`, `sluice-host-alone-fetches-and-only-when-an-act-asks`).

#### Scenario: A decision reads the copy

- **WHEN** the engine scenario `an_offers_decision_reads_the_copy` brings an offer of a clone whose merge queue lands its base, then one of a clone whose binding names no merge queue, and flume host decides the store's offers three times
- **THEN** the store holds a take of each, the fake fetcher logs no `head` and no `record_default_branch`, and each take's kinds were read at the base as the copy holds it

### Requirement: An offer's decision records no default branch

An offer's decision SHALL record no default branch. Where the offer names no base and the host's copy names no default branch, the decision SHALL read the binding and the base at a branch the copy names, with no git process, and SHALL NOT decline the offer for that lack alone. The launch from the won take SHALL read the default branch as every launch does, and the take SHALL wait while the host's fetcher refuses to record it (`flumes-reads-start-no-git-process`).

#### Scenario: A decision over a copy that names no default branch

- **WHEN** the engine scenario `a_decision_records_no_default_branch` brings an offer naming no base, of a clone whose copy names no default branch, into a stream bound at no agent, and decides the drive's offers three times
- **THEN** the decisions read the binding at the clone's `main` alone, the host declines the offer once, naming `room`, and the fake fetcher logs no ask: no `record_default_branch` and no `head`

#### Scenario: A lack the take's launch finds

- **WHEN** the engine scenario `a_take_waits_for_the_default_branch_it_cannot_record` brings an offer naming no base, of a clone whose copy names no default branch and whose `origin` is out of reach, decides the offers, settles the take and decides them twice more
- **THEN** the first decision takes the offer and records nothing, each later one leaves the take with no place and no end, and the log says once that it waits, naming `remote set-head origin`

### Requirement: An offer waits while the merge queue cannot be read

While the merge queue cannot be read for an offer's branch, flume host SHALL leave the offer untaken, and undeclined for its first ten minutes, and SHALL leave a settled take with no place and no end. A settled take SHALL be left so too while the host's fetcher refuses the head of its base or the record of the repository's default branch; a base that its remote lacks SHALL end it refused. Each later look SHALL decide it again under its lease, and flume host's log SHALL say once why it waits.

#### Scenario: The merge queue away for some minutes

- **WHEN** the engine's scenario "launch offers: while the merge queue cannot be read" decides an offer three times while the queue cannot be read, once while it can, and its settled take three times while it cannot
- **THEN** the store holds no decline and no end, the log names each wait once, and the next look with the queue back launches one place

#### Scenario: The fetcher away as a take is launched

- **WHEN** the engine's scenario "launch offers: while the fetcher refuses the head of its base" looks three times at a settled take while the fetcher refuses the head of its base, or the default branch that the host's copy lacks, and again once it answers
- **THEN** the store holds no end while it refuses, the log says once why, and the next look launches one place, or ends the take refused where the remote holds the base no more

### Requirement: An offer that asks for a hold is refused

flume SHALL refuse an offer whose `hold_submission` is true, with the words that work has no hold.

#### Scenario: An offer that asks for a hold
- **WHEN** the test `no_command_takes_a_hold` brings an offer whose `hold_submission` is true
- **THEN** no place is made, and the refusal says that work has no hold

### Requirement: An offer of version 10 names its elaboration

flume host SHALL decide, take, decline and renew a `v10.LaunchOffered` as it does the older forms, which are one launch with it. The place of its launch SHALL keep the offer's `elaboration`, or none where that is null.

#### Scenario: An offer of an elaboration

- **WHEN** the engine scenario `an_offer_of_version_10_names_its_elaboration` launches a place from a settled take of an offer of version 10 that names `elb-1`, and another whose `elaboration` is null
- **THEN** the first place keeps `elb-1` in status and in its `PlaceLaunched`, and the second keeps none

#### Scenario: A renewal in version 10

- **WHEN** the unit test `a_renewal_in_version_10_is_the_offer_that_version_9_made` offers a launch in version 9, and again in version 10 at the same number with a later expiry
- **THEN** they are one offer with one take and one place

### Requirement: An open elaboration goes on under its host's newer lease

Where the drive offers a launch of an elaboration again at a newer number, and its place stands open on this host, flume host SHALL take the lease in that place's id and SHALL drop nothing. The place SHALL go on in its session, and each later event of it SHALL name the newer number (`a-lease-replaced-drops-its-old-place`, `an-open-elaboration-stays-with-its-computer`).

#### Scenario: Back after a weekend

- **WHEN** the engine scenario `an_elaboration_goes_on_under_a_newer_lease` offers the launch of a place of `elb-1` at lease 2 to its own host, and flume host then starts again
- **THEN** the store holds the take of lease 2 by the same place, its talk takes a message in its own session, and its next event names lease 2

#### Scenario: A place of no elaboration

- **WHEN** the same scenario offers a launch of no elaboration at lease 2
- **THEN** its old place is dropped, and a new one is launched

### Requirement: An elaboration that goes on elsewhere leaves its old place

Where the drive offers a later launch of an elaboration, flume host SHALL drop its own place of the earlier launch and SHALL withdraw nothing. The place of the later launch SHALL start with a brief that holds what the store has of the elaboration.

#### Scenario: Another computer

- **WHEN** the engine scenario `an_elaboration_goes_on_on_another_computer` offers a second launch of `elb-1` to `hst-two`, while `a@1` waits and its first place stands on `hst-one`
- **THEN** the place on `hst-one` is dropped and `a@1` waits still, and the brief of the place on `hst-two` holds the first launch's words, its question with the answer, and `a@1`
