## REMOVED Requirements

### Requirement: The host's deliveries document in the state directory

**Reason**: No host keeps a document of deliveries: each delivery is an event of the store of its drive (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`), and flume host holds each claim in its memory.
**Migration**: The release's notes name the host's reset, which removes `deliveries.json` and `deliveries.lock` with the rest of the earlier state.
