# Spec Delta

## ADDED Requirements

### Requirement: The seams' reads for status answer within the bound they are given

The merge queue seam's `read_repository` and the fetcher seam's read of a repository's copies for status SHALL take the moment by which status needs their answer, and SHALL answer by it. An answer that the merge queue did not give in time SHALL be the last one that the profile read whole, with when it read it and the words saying why none is newer, or could not read where it holds none. A profile whose reads wait on no other process SHALL answer them as it reads them, with no such time.

#### Scenario: The seam's own read

- **WHEN** the unit test `a_read_that_waits_on_no_other_process_is_never_a_last_read` reads a repository through the fake merge queue and the fake fetcher, which keep the seams' own forms, with a bound already past
- **THEN** each answers what it holds, with no last read's time

### Requirement: A halted call of a seam ends its caller's call

A merge queue's or a fetcher's call that its process's halt ends SHALL give its caller no answer. It SHALL end the core's whole call there, by an unwinding that names what was asked, and flume host SHALL take that end as the call's refusal and serve on. So nothing after the halted call runs, and no answer that the merge queue did not give is written (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: A halted call's end is words

- **WHEN** the unit test `a_halted_call_ends_its_core_call_with_its_words` runs two calls of the core whose fake merge queue halts them: a settle at its submit, on the call's own thread, and a status at its reads of two repositories, side by side
- **THEN** each call ends with the halt's words, which name no panic, no step after the submit ran, so the place holds the submit's claim and no answer, and the panic hook was not called
