# Tasks

The group is a heading for reading. Each task names the narrowest check
that shows it done, run as written.

## 1. The unread report

- [x] 1.1 `EndOf::Unread` and its key `unread/<stage>/<start>` read back, and a key in another form is refused (`an_unread_report_reads_back`, `every_ends_key_round_trips`, `a_key_in_another_form_is_refused`). Check: `sluice exec main -- moon run seams:test`.
- [x] 1.2 The settle records one unread report for a start whose agent it reads unread past its working limit, none for one a reading cleared before it, and its notice names what flume could not read (end-delivery scenarios "An agent unread past its limit is reported once: …" and "An agent read before its limit is not reported unread: …"). Check: `sluice exec main -- moon run conformance:test`.
- [x] 1.3 The site's held-state reference and the callers' guide name the end `of` `unread` and its key. Check: `sluice exec main -- moon run site:build`.
