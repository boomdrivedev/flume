# Spec Delta

## ADDED Requirements

### Requirement: What the subscription heard answers a settle

The sluice profile SHALL keep the last overview that its subscription heard of each repository, and SHALL give what it holds of a branch from it. Where no base of it names the branch, the profile SHALL answer none and ask sluice host nothing. Else it SHALL ask only `status <base> --all`, once for each version of a base. Where the subscription ended or does not follow the repository, nothing SHALL be heard (`flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription`).

#### Scenario: Heard, moved and ended

- **WHEN** the unit test `a_heard_overview_answers_a_settle` has a stand-in sluice host send an overview of 700 bases with `fix/one` queued on `main`, asks what is heard of `fix/one` twice and of `fix/none`, sends one where `main`'s version moved, asks again, and ends the subscription
- **THEN** the stand-in logs `status` of `main` once for each of the two versions and no `overview`, `fix/none` reads as none with no ask, and after the end nothing is heard

### Requirement: An overview from before flume's own ask is not heard

After a submit, a take, a withdrawal, a push again, an open or a close, whatever sluice host answered, the profile SHALL hear nothing of that repository until sluice host answered an `overview` that flume asked for since. Of two overviews, the one whose versions are later SHALL stand.

#### Scenario: A late overview after a submit

- **WHEN** the unit test `an_overview_from_before_a_submit_is_not_heard` submits `fix/one` to a stand-in sluice host, sends on the subscription an overview from before the submit, reads the branch, and sends that overview once more
- **THEN** the read asks `overview` and gives the new entry, the overview sent again changes nothing, and the next read hears the entry with no `overview` asked
