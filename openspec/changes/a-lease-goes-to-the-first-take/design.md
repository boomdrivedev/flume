# Design

## Context

A lease's holder is the first take of it in the order of Flume's store, which the cloud's one object fixes (`a-lease-goes-to-the-first-take-in-the-stores-order`, proposed; `one-host-at-a-time-holds-a-launchs-numbered-lease`). flume reads the store in two ways:

- **The fold.** `Offers::of` in `flume-events` folds `v1.LaunchOffered`, `v1.LeaseTaken` and `v5.LaunchDeclined` from the store's log, in its settled order, and `NumberFacts::first_take` gives the first take. The LiveStore profile's `offers` reads the log up to the upstream head, so only what the cloud confirmed. flume host's `decide_offers` launches a place only where the newest lease's first take is the host's own. This holds the rule already.
- **The tables.** The LiveStore profile's materializers make the store's tables from the same events. The `leases` table holds one row for each launch's numbered lease, and `v1.LeaseTaken` writes it with `insert or replace`, so the row is the last take. The rows of `offers` and `leases` are what the wait on the store's offers follows (`OFFERS_AND_TAKES`), and what a reader of the store's tables, a person or a tool, sees as the holder.

The broker keeps the first take. So a host's table and the broker name different holders wherever two hosts take one lease.

## Decisions

### 1. The table keeps the first take

`v1.LeaseTaken` inserts its row with `on conflict ("launch", "lease") do nothing`, on the table's unique index `leases_of_a_launch`. The first take of a lease in the order the store materializes it takes the row, and a later take changes nothing, as a repeated launch of a place changes nothing in `places`.

LiveStore materializes the log in its order, and a rebase rolls the host's unconfirmed events back and applies them again after what the cloud ordered before them. So once the cloud's order reaches the copy, the row is the first take there, as the fold's `first_take` is. While the host's own take waits to be confirmed, the row may name it; flume host decides from the fold of the settled log alone, never from the table, so it launches nothing on that row.

The path not taken: the wait's query reading the first take by `min(rowid)` over a table that keeps every take. That keeps a second rule for "first" in SQL beside the fold's, and the table would still hold rows that hold nothing.

### 2. The proofs

- The table: a test over a store of `local`, which has no backend, so its log is its settled order. It brings planning's offer and another host's take as its sync would, commits the host's own take of the same lease, and reads the wait's rows: the lease's row names the other host's take. The store opened again reads the same, so a store that materializes its log again keeps the first take.
- The launch: the engine scenario over the fake drive store, which settles the host's commits after the other writers' events taken meanwhile. The host's take settles first, and another host's take of the same lease is brought after it. The host launches one place, its own take's. Beside the scenario `a_take_settled_second_launches_nothing`, it shows the host starting a place on the take its copy reads first, whichever host made it.

## Risks

- A store that holds a last take in its `leases` table today keeps that row until LiveStore materializes the log again. No reader decides from the table, so the row misleads only a reader of the tables until then.
