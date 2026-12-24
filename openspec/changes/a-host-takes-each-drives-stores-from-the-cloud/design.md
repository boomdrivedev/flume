# Design

## Context

See proposal.md, "Why". What stands today:

- `told_of` in `crates/flume/src/host/socket.rs` takes `v2.Drives`, `v3.DriveRepositories`, `v4.Spoken` and `v7.DriveFollows`. `keep_drives` writes the account's `host.toml` where a `v2.Drives` differs from it, and gives each drive the stores that the file gave the drive of its id, and a new drive none.
- The cloud's main (`workers/control-plane/src/host/send-drives.ts`) sends `v2.Drives` and then `v8.Drives` as a connection's first two frames, and both again at each drive made or assigned. It sends `v8.Drives` alone where only the stores changed. `v4.Spoken` comes last, so a connection cannot know at its `v2.Drives` whether a `v8.Drives` follows.
- Each drive of `v8.Drives` holds `id`, `stores` and at most `name`, the drive of the attach's newest answer.
- flume host's lead reads the `host.toml` files again at each run, and opens a store again where its backend changed (`drive-stores`), so flume's own store follows a list with no work here.

The claims it rests on:

- `flume-host-keeps-each-attachments-drives-the-same-as-its-accounts@da5ddd7f3f10`, `host-toml-lists-every-drive-the-host-keeps@093c6804d7af` and `a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`: what the file holds, and what a store's place in it does.
- `flume-host-attach-writes-only-host-toml@f0cfeb33724a`: a person's file stays as written.
- `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`: no other tool changes.
- `a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`, `each-tool-offers-only-schema-versions-the-cloud-speaks@1d0eeebff959` and `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@59acd681838a`: where version 8 comes from.
- `a-gate-test-asserts-no-real-time-bound@c64dd66adb0a`: how the wait of decision 3 is tested.

The design departs from none of them, and proposes no claim: it builds what these say.

## Goals / Non-Goals

**Goals:**

- One path writes the account's drives, whichever message named them.
- One write at most for a `v2.Drives` and the `v8.Drives` after it.

**Non-Goals:**

- `v8.DrivePhases`. Its Rust is generated with its version, and its frame is left unread with one line, as today.
- Any change to the attach, to weir, or to how a tool reads `host.toml`.

## Decisions

### 1. Version 8 comes from the pinned published copy

The input `schemas` of `devenv.yaml` moves to `f3135766a4453a7ad47ccefc1886a829d7e2704b` of `boomdrivedev/schemas`, whose `sockets/flume-host/marks.json` marks version 8 stable. Versions 5 to 7 were taken the same way. `examples/schema-generated --write` writes `v8.rs` and `mod.rs`. weir names the message `v8::Drives`, and its variant of `Event` `V8Drives`.

- Not taken: a copy of the cloud's `v8/` in this repository, or a pin of the cloud's own repository. The first is a schema folder of the tool's own, which `a-tool-builds-each-schema-only-from-its-pinned-set` refuses. The second is a private repository, which a build of flume elsewhere cannot read.
- Not taken: a hand-written reader of `v8.Drives` until the set is published. It is a second definition of a published message.

### 2. One keeping, told where the stores come from

`Told` gains `DrivesWithStores(Vec<weir_attach::Drive>)` beside `Drives`. `keep_drives` takes a third argument, `Stores`:

- `Stores::OfTheFile`, for `v2.Drives`: each drive takes the stores that the file gives its id, a new drive none, as now.
- `Stores::OfTheMessage`, for `v8.Drives`: each drive keeps the stores that the message gives it, in the message's order.

The rest is one path: the comparison of drives whole, the registered repositories dropped with their drives, the person's file, the write through weir's attachment crate, and the write's time known as flume host's own, so that its own write opens no refused socket again.

The message is the whole answer. A drive that it gives no store has `stores = []` in the file, and a store that it leaves out goes from the drive's list, as at an attach. The cloud alone says which stores a drive has.

- Not taken: join the message's stores with the file's. A store that the cloud no longer keeps would stay listed, and the file would differ from an attach's.
- Not taken: compare the stores as a set. The cloud gives one order to the attach and to `v8.Drives`, so an exact comparison writes nothing in the steady state.

### 3. A `v2.Drives` waits for the frame after it

After a `v2.Drives` that reads, the connection reads one frame more before it keeps the drives, for at most `DRIVES_WITHIN`, 1 second:

- The frame is a `v8.Drives` that reads: the `v2.Drives` is not kept, and the `v8.Drives` is. One write at most.
- Anything else, that is another frame, a `v8.Drives` that its schema refuses, the connection's end or error, `stop`, or the second gone: the `v2.Drives` is kept at once as today, and then what was read is handled as if it had just come.

The frame read ahead is held in one variable of `connection`, which the loop's read takes before it asks the socket, so each frame keeps its one path, closes among them. The wait selects on `stop` too. A ping or a pong ends no wait, since neither is a message of the cloud's. Where what was read ahead is the connection's end, nothing is sent after the `v2.Drives` is kept: a send that fails on a closing socket would hide a close with `1000` or `1008`, and the socket would be opened again. A `v2.Drives` counts as read for the messages of version 2 whichever way it went; a `v8.Drives` alone does not count as one.

The two frames leave the cloud together, so with today's cloud the wait ends as soon as the second arrives. A cloud of version 7 or before sends `v3.DriveRepositories` next, which ends it as soon. Only a cloud that sends a lone `v2.Drives` runs the second out.

- Not taken: keep each message as it comes. It empties no list, but a new drive stands in the file with no stores until the second write, and each tool that reads the file between them opens the drive's store with no backend.
- Not taken: remember across connections that this cloud sends `v8.Drives`. A cloud rolled back would leave its drives unkept.

### 4. What else follows the drives

The connection takes the file's drives after a `v8.Drives` as after a `v2.Drives`: for the account's waiting stages of `v4.Capacity`, and for `v2.Repositories`, which goes only once the connection has read a `v2.Drives`.

## Risks / Trade-offs

- [The cloud gives a drive an empty list by mistake] → The host's tools stop that drive's sync until the next `v8.Drives`. The list is the cloud's to give, and each connection gives it again.
- [A drive with an empty id, which version 8's schema does not refuse] → weir refuses to write a file that it could not read back, so the file stays, and one line says why.
- [A `v2.Drives` of an older cloud is kept up to 1 second later] → Nothing waits on it but the version 2 messages of that connection.

## Migration Plan

Production already speaks version 8, and the person published it: `f3135766a4453a7ad47ccefc1886a829d7e2704b`, main of `boomdrivedev/schemas` since 17:46Z on 2026-12-23, holds what production runs, `sockets/flume-host/v8/` among it, and marks version 8 stable. What is left of the order is this change: it is built on that commit and lands. A bolt may pin a beta set, but `each_version_the_crate_gives_is_marked_stable` holds this repository's gate to a stable one.

Building on this version changes nothing on a host until its flume moves there. A host takes the fix with its next version of flume, and fills each empty list at its next connection with no act of a person. Rolled back, flume host leaves `v8.Drives` unread and keeps the lists that the file has.
