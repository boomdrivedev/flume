## ADDED Requirements

### Requirement: A repository's submissions and copies from one overview

The profile SHALL read a repository's submissions and its copies,
asked together, from one ask of sluice host's overview, and with no
branch asked SHALL ask no base's records
(`sluice-host-alone-fetches-and-only-when-an-act-asks`,
`flume-reads-sluices-records-on-sluice-hosts-socket`).

#### Scenario: A repository read once

- **WHEN** the stand-in sluice host's overview names `main` and `train/x` and gives `copies`, and the profile reads the repository for `fix/one`, then another repository for no branch
- **THEN** the first read gives what read-submission and copies give, asking `overview` once and then `status` of `main` and of `train/x`, and the second gives no submission and the one copy, asking `overview` alone
