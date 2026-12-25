## MODIFIED Requirements

### Requirement: The live walkthroughs pass under the pinned Claude Code

The `check-live` layer's walkthroughs SHALL carry a fix and a change from their launch to their landing with the pinned Claude Code under herdr, signed in by a test account's token, SHALL leave a stage whose pane goes quiet with no deliverable not ended (39, S3), and SHALL post one notice to a session flume started on a host with no setting of its own and read it back, no approval asked and its input left as typed (214); the operator runs them by hand, outside `sluice exec`.

#### Scenario: The operator's run

- **WHEN** the operator runs `moon run flume:live` from the devenv shell with a test account's token
- **THEN** both walkthroughs land, and the quiet stage with no deliverable is not ended

#### Scenario: A role's session takes a batch with words half typed

- **WHEN** the live walkthrough `a_notice_reaches_the_pinned_claude_code_and_asks_no_approval` wakes the standing role `w/ops` under a scratch configuration home whose settings name nothing of an inbox, types words into its talk's pane without submitting them, and gives `w/ops` two messages each asking for one word
- **THEN** the talk's transcript holds one notice from another session, its pane asks for no approval, the talk reads both messages with `flume inbox` and answers each word, the pane's input still holds the words typed, and status gives both messages confirmed (54, 214, C.4)
