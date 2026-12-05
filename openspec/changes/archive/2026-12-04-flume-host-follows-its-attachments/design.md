# Design: flume host follows its attachments

## Context

flume host serves `local`, each drive that an attachment names, and
each drive that a held place names, with one store for each
(`flume-host-serves-each-drive-an-attachment-or-a-held-place-names`).
It opens a drive's store with the first `host.toml`, in the order of
the accounts' ids, that reads and names the drive
(`a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it`),
through weir-resident
(`a-tool-opens-its-store-for-a-drive-through-weir-resident`), which
gives the store its backend at the opening and fixes it while the store
is open. Until now the lead opened a store only where it was not open,
so a store kept the backend of its opening until flume host stopped.
A store must sync only while a `host.toml` names its drive
(`a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

## Decisions

### Each run holds each store against the files

At each run of the lead, which comes at once, after each settle (at
least each minute, the watch's bound), after each change of flume's
state folder and at each `read` ask, and at each ask that names a
drive, flume host reads the files once for each drive it serves and
each drive whose store it opened. It holds what they give, the file
that attaches the drive and the backend that file gives, against the
file the store opened with and the store's backend. Where both agree,
the store stays as it is. Where either differs, or the files refuse the
drive because a file does not read and none that reads names it,
flume host shuts the store and opens it again with what the files give
now. Each open store's slot holds why it is not open between the shut
and the opening, so a read in that moment is refused naming the drive.
A shut that returns with the store's lock still held leaves the store
closed with its words, and the next run opens it again, as drive-stores'
"A drive's store that does not open holds back no other" has it
(`places-are-independent`).

The file is held as well as the backend, so a drive that moves from one
account's file to another's at the same origin syncs with the tokens
of the file that names it now. A store whose drive no attachment and no
held place names any more still opens again with no backend, so its
sync stops though flume host no longer serves the drive, and it stays
open until flume host stops.

The path not taken was a watch of the accounts folder, which would
follow a file a little sooner. A run comes at least each minute, and
the change happens once in a host's life. sluice host chose the same,
for the same reason (design decision 6 of sluice's
`sluices-store-syncs-a-landing-live`).

### flume writes the check itself, as sluice does

sluice host holds each store's backend against the files at each
commit, and its design says that the check moves into weir-resident
once flume needs it too. The accepted
`a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it`
lets each tool that writes the rule itself write it as the claim says,
and flume writes it so here. A check that weir-resident gives both
tools is weir's change, and this fix asks for none.

### A departure from one claim

`flume-host-serves-each-drive-an-attachment-or-a-held-place-names` says
that each store stays open until flume host stops. Before: a store kept
the backend of its opening until flume host stopped. Now: a store whose
file or backend the attachments no longer give it is shut and opened
again in the same run, with its events, and otherwise stays open until
flume host stops. This change proposes a new version of the claim that
says so.

## Claims this design relies on

- `a-store-syncs-with-its-object-while-host-toml-names-its-drive`
- `a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it`
- `a-hosts-attachment-lies-in-flumes-configuration-folder`
- `a-tool-opens-its-store-for-a-drive-through-weir-resident`
- `flume-host-serves-each-drive-an-attachment-or-a-held-place-names`,
  which this change gives a new version
- `flume-host-brings-flumes-store-into-line-with-the-held-state`
- `flume-host-opens-its-store-before-it-binds-its-socket`
