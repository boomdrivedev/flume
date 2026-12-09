# Tasks

The group is a heading for reading. Each task names the narrowest check
that shows it done, run as written.

## 1. The specs

- [x] 1.1 Each requirement of `seam-contracts`, `seam-fakes`, `claims-profile`, `kinds-profile`, `proposing-stages` and `launching` that names the seam a stage proposes through, its fake or its scenarios says the claim store, the fake claim store or the claim store scenarios; "The claims seam names an origin and reads a round" is renamed for the claim store, and "The fake claims scripts origins and rounds" and "The profile is held to the pinned boom" give way to requirements named for it, each 500 characters or less, with each scenario's words as they were but for the name. Check: `sluice exec <base> -- moon run root:changes`.

## 2. The words that cite them

- [x] 2.1 The conformance scenarios of proposing stages, the fake claim store's tests, the fake's seam test and the boom profile's tools test name the claim store as the specs do. Check: `sluice exec <base> -- moon run conformance:lint fakes:lint flume:lint`.
