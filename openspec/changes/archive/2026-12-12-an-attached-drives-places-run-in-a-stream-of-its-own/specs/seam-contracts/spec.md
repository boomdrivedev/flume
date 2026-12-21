## MODIFIED Requirements

### Requirement: The host gives the drives that its attachments name

The host's facts SHALL give each drive that an attachment of the host names, by its id with its name where the attachment gives one, in order of the id, and none on a host that is not attached or whose attachments cannot be read. A drive that two attachments name SHALL take the name that the first gives, in the order of the accounts' ids.

#### Scenario: The fake host's drives

- **WHEN** the test `the_fake_host_scripts_its_attached_drives` sets the fake host's attached drives to `drv-b` and `drv-a`, and names `drv-a` `vpp`
- **THEN** the core reads `drv-a`, named `vpp`, and `drv-b`, with no name, and none where the test sets none

#### Scenario: The host's attachments

- **WHEN** the unit test `the_attached_drives_are_each_drive_an_accounts_host_toml_names` gives two accounts' `host.toml` files in a scratch accounts folder, naming `drv-b`, and `drv-a`, named `vpp`, and `drv-c`, then a third account's file naming `drv-a` and `drv-b`, each named `atlas`
- **THEN** the drives read are `drv-a`, named `vpp`, `drv-b` and `drv-c`, each with no name, before the third file and after it, and none from an accounts folder that does not exist
