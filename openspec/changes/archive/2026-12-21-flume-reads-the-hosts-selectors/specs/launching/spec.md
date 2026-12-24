## MODIFIED Requirements

### Requirement: A place keeps its address and its starts take its tables

A place SHALL keep the address its launch read. Its stream SHALL take
the host's selectors for that address at its launch, and its starts'
settings and its label the host's tables and selectors for it as the
configuration stands at each, a place held with no address taking its
folder's (8, 32, 143, 180).

#### Scenario: Its starts take the address's tables

- **WHEN** a place launched in a repository whose address is `acme/acme` starts its stage, the host giving `[repos."acme/acme".kinds.chore.agents] model = "haiku"` and a selector of `match = { repository = "acme/acme", kind = "chore" }` with `label = "construction"`
- **THEN** its agent starts with the model `haiku` from `host-repository`, and the place's label is `construction` from `host-repository-kind` (32, 180)

#### Scenario: A place held with no address

- **WHEN** a place whose held record has no address, launched before flume kept one in a repository whose origin is now `git@github.com:acme/acme.git`, starts its stage, the host giving its folder's `[repos."<folder>".kinds.chore.agents] model = "opus"` and `[repos."acme/acme".kinds.chore.agents] model = "haiku"`
- **THEN** its agent starts with the model `opus` from `host-repository` (32)

#### Scenario: A launch over git

- **WHEN** a launch runs in a scratch clone whose origin is `git@github.com:acme/acme.git`, fetched from a bare remote on the host by `url.<bare>.insteadOf`, the host declaring `work` and giving a selector of `match = { repository = "acme/acme" }` with `stream = "work"`
- **THEN** the place runs in `work` from `host-repository` and `flume status --json` gives its address `acme/acme` (56, 143)

### Requirement: Status gives a place's address and nothing holds its origin's URL

Status SHALL give a place's address beside its repository, and no part
of the origin's URL but the address SHALL be kept, given or written,
since a URL may carry a credential (56; core.30).

#### Scenario: The address kept and given, the URL never

- **WHEN** chore@1 is launched in a repository whose origin is `https://user:token@github.com/acme/acme.git`, the host declaring `work` and giving a selector of `match = { repository = "acme/acme" }` with `stream = "work"`, naming no stream
- **THEN** the place runs in `work` from `host-repository`, status gives its address `acme/acme` beside its repository, and neither its held state nor status holds `token` (56, 143; core.30)
