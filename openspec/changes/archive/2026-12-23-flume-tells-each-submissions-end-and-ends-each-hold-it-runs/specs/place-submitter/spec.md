# Spec Delta

## ADDED Requirements

### Requirement: flume host's answer to a submit says why it was not made

flume host SHALL answer a client's retried submit with an `error` line holding the words where the merge queue refused it or flume host could not make it, and with `{"taken":true}` only where the merge queue took it, gave the entry back or holds it landed (`a-worktree-names-its-one-submitter`, `flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A refused submit over the socket

- **WHEN** the unit test `a_refused_submit_is_answered_with_its_words` asks a running flume host's socket for a retried submit that its fake merge queue refuses
- **THEN** the answer is an `error` line with the merge queue's words

### Requirement: A client with no answer never says that the submit was not made

Where flume host's client gets no answer to a submitter's act, its error SHALL differ from a refusal, and the words flume logs and answers SHALL say that whether the act was made is not known yet (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A socket that answers nothing

- **WHEN** the unit test `a_client_with_no_answer_says_it_is_not_known_yet` asks for a submit on a socket that takes the ask and closes
- **THEN** the client's error is one of no answer, and the words logged for it say `not known yet`
