# flume's git crates: each git package of Cargo.lock, by
# `<name>-<version>`, to the revision its hash was taken at and the hash of
# fetchgit's tree there, which the package fetches it by. A revision moves
# with its hash, in one commit: nix:test fails where an entry's revision is
# not Cargo.lock's, or a git package has no entry. A hash is taken by
# building `fetchgit { url; rev; sha256 = lib.fakeHash; }` and reading the
# hash nix got.
{
  "livestore-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-core-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-macros-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-schema-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sync-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sync-cf-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "weir-attach-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
  "weir-bounded-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
  "weir-branch-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
  "weir-cadence-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
  "weir-capture-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
  "weir-delivery-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
  "weir-engine-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
  "weir-instance-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
  "weir-kinds-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
  "weir-pack-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
  "weir-policy-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
  "weir-resident-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
  "weir-schema-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
  "weir-sign-0.0.0" = {
    rev = "4c0aac17fc476088fca435263f0c89f47cdc4fe9";
    hash = "sha256-2cRap1lZw7SSHdMWqWnHIJvU7/6zpI6IcnCMLHx4Zyg=";
  };
}
