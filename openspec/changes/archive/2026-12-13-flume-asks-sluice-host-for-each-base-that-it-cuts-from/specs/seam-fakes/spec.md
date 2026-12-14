## ADDED Requirements

### Requirement: The fake fetcher answers from the fake git and logs each ask

The fake fetcher SHALL answer each head from the fake git's state of the remote, bringing the copy to it as a fetch would, and each record by setting the default branch the fake git was made with. A test SHALL script a remote's refusal, and read back each ask, `head <repository> <remote> <branch> <act>` or `record_default_branch <repository>`, in order. The fake merge queue's base scripted at a revision SHALL live on a remote of the fake git.

#### Scenario: A head, a refusal and a record

- **WHEN** a test sets the fake git's `origin` `main` at `R2`, reads its head for a launch, scripts `origin` to refuse, reads it for a take, and records the default branch of a repository whose copy names none
- **THEN** the first head is `R2` and the copy's `origin/main` is `R2`, the second is refused in the scripted words, the record sets the default branch, and the log gives `head /r origin main launch`, `head /r origin main take` and `record_default_branch /r` in order

#### Scenario: A base the fake merge queue scripts

- **WHEN** a test scripts the fake merge queue's base `main` at `d00d`
- **THEN** the merge queue says `main` lives on its remote, and the fake fetcher's head of `main` there is `d00d`
