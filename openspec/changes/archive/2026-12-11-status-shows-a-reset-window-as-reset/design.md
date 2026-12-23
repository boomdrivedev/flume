# Design

## Context

An account's reading is the windows its program last reported in a session flume started, each with its use and its reset. A window whose reset has passed reads as nothing used (`an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started`). `used_now` in `accounts.rs` holds that rule, and `holds_until`, `past` and `left` each read a window's use through it, so the choice, the threshold and most-left agree.

`AccountRoom::reading_status` builds status's `WindowStatus` from the reading as the document holds it: `used` is the window's last reported use, and only `past` is read through `used_now`. `reading_line` in `print.rs` prints `used` and `resets <time>`, whatever the time. So status gives a window that reset at its old use, beside a `past` of false, and a person reads the account as held.

The other places that give a reading: the pool's own line gives its strategy and threshold alone. An account's `past` line and `past` field come from `holds_until`, which reads through `used_now`. A move off an account past its threshold records the window and its end as they were at the move, which is the place's history. A place's status gives no reading. flume has no doctor. So `reading_status` and `reading_line` are the two places to change.

## Decisions

### 1. `used_now` decides whether a window reset

`reset_passed(window, now)` is true where the window names a reset at `now` or before. `used_now` reads 0 for such a window and its `used` otherwise, as today. `reading_status` gives each window `used: used_now(window, now)` and `reset: reset_passed(window, now)`. The choice and status read one rule at one clock, the queue's `now`.

The path not taken: the printer comparing `resets_at` with its own clock. That is a second rule at a second clock, and the JSON form would still give the old use.

### 2. The JSON form

`WindowStatus` gains `reset: bool`, serialized only while true, and read as false where absent. A reset window gives `used: 0`, its `resets_at`, `reset: true` and `past: false`. A window whose reset has not passed serializes as before, so a reader of today's form reads it unchanged.

The path not taken: `used` kept at the reading's use beside `reset: true`. A reader that compares `used` with the threshold, as a client's ops agent did with the person's form, would read the seat held again.

### 3. The person's form

A reset window prints as `<name> reset at <resets_at>, no reading since`, in place of its use and `(resets …)`. The reading's `taken at` and `stale` stay as they are, so the line still says when the reading was taken. A window whose reset has not passed prints as today.

## Risks

- A reading taken after its window's own reset, which no program reports, reads as reset too, as the choice reads it.
- crew's subscription page (`plugin/lib/page.py`, `window`) gives each window of its own readings at its reported use with "resets" and a time, whether or not that time has passed. It reads the host's `/usage` readings, not flume's status, so no rule is shared; the same reading of a passed reset there is crew's to make.
