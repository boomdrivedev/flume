# Spec Delta

## ADDED Requirements

### Requirement: The profile gives the requests to merge in the store's settled order

The profile SHALL read each `v9.MergeRequested` and `v9.MergeCancelRequested` from its store's log up to the upstream head that the cloud confirmed, where the store has a backend, and from the whole log where it has none. It SHALL read each `v9.MergeStatusChanged` from the whole log, and give all three to the fold in the store's order.

#### Scenario: A request, a status and a request again

- **WHEN** the test `the_profile_gives_the_merge_requests_in_the_stores_order` commits to a store of `local` request 1, its status `blocked`, and request 1 again at another head
- **THEN** the profile gives one request, open, at the second head, with its one status

### Requirement: The profile gives a wait on the open requests to merge

The profile SHALL give a wait through weir-resident on the requests of its store that are open, which a commit that changes them wakes, whether flume committed it or the store's sync brought it (`a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute`).

#### Scenario: A request asked, answered and canceled

- **WHEN** the test `a_merge_request_committed_wakes_the_wait_on_them` takes the wait on a store in weir-resident's kit, and commits request 1, its status `queued`, its cancel and its status `canceled`
- **THEN** the wait wakes after each before its minute, and gives the request, none, the request and none

### Requirement: The profile's commit holds a request's status against the store

The profile SHALL hold each `v9.MergeStatusChanged` of a commit against the requests of its whole log, as the drive store's guard says, under the profile's lock, so two commits at once never take one status twice.

#### Scenario: A status committed twice

- **WHEN** the test `a_repeated_status_of_a_merge_request_commits_nothing` commits request 1 and its status `queued`, and then that status again with a later time
- **THEN** the second commit takes nothing, and the profile gives the request one status

## MODIFIED Requirements

### Requirement: The profile reads each event it selects by its generated name

The profile SHALL take the name of each event that it selects from the store's log, a live control's ask and its answer, a request to merge, its cancel and its status, a delivery's four events, a launch's offer, a take and a decline, and a place's launch, from the event's generated type, never from a string it spells. A test SHALL hold each selection, with the versions it passes over, to the definition with flume-events' check (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The profile's selections held to the definition

- **WHEN** the unit test `the_profiles_selections_are_held_to_the_definition` reads the profile's selections and checks each as read, with version 9's four events of a delivery, `v7.LaunchOffered`, `v9.LaunchOffered` and `v9.PlaceLaunched` passed over
- **THEN** they are `v1.LiveControlAsked`; `v1.LiveControlAnswered`; `v9.MergeRequested` and `v9.MergeCancelRequested`; `v9.MergeStatusChanged`; `v4.Delivery`, `v4.Handover`, `v4.Confirmation` and `v4.Known`; `v1.LaunchOffered`, `v1.LeaseTaken` and `v5.LaunchDeclined`; and `v1.PlaceLaunched`, `v3.PlaceLaunched` and `v10.PlaceLaunched`; and the check names nothing of any
