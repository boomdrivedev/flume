# flume's git crates: each git package of Cargo.lock, by
# `<name>-<version>`, to the revision its hash was taken at and the hash of
# fetchgit's tree there, which the package fetches it by (the change
# flume-publishes-its-own-flake-and-module, design 2). A revision moves with
# its hash, in one commit: nix:test fails where an entry's revision is not
# Cargo.lock's, or a git package has no entry. A hash is taken by building
# `fetchgit { url; rev; sha256 = lib.fakeHash; }` and reading the hash nix
# got.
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
    rev = "08916d6ad051bdb2a828a2107f71f9fc2602fdbe";
    hash = "sha256-IOX2HSxBGDJuRdUoRYU63kgbrq5Gn3NBbr2lYwdiGoM=";
  };
  "weir-bounded-0.0.0" = {
    rev = "08916d6ad051bdb2a828a2107f71f9fc2602fdbe";
    hash = "sha256-IOX2HSxBGDJuRdUoRYU63kgbrq5Gn3NBbr2lYwdiGoM=";
  };
  "weir-cadence-0.0.0" = {
    rev = "08916d6ad051bdb2a828a2107f71f9fc2602fdbe";
    hash = "sha256-IOX2HSxBGDJuRdUoRYU63kgbrq5Gn3NBbr2lYwdiGoM=";
  };
  "weir-capture-0.0.0" = {
    rev = "08916d6ad051bdb2a828a2107f71f9fc2602fdbe";
    hash = "sha256-IOX2HSxBGDJuRdUoRYU63kgbrq5Gn3NBbr2lYwdiGoM=";
  };
  "weir-delivery-0.0.0" = {
    rev = "08916d6ad051bdb2a828a2107f71f9fc2602fdbe";
    hash = "sha256-IOX2HSxBGDJuRdUoRYU63kgbrq5Gn3NBbr2lYwdiGoM=";
  };
  "weir-engine-0.0.0" = {
    rev = "08916d6ad051bdb2a828a2107f71f9fc2602fdbe";
    hash = "sha256-IOX2HSxBGDJuRdUoRYU63kgbrq5Gn3NBbr2lYwdiGoM=";
  };
  "weir-kinds-0.0.0" = {
    rev = "08916d6ad051bdb2a828a2107f71f9fc2602fdbe";
    hash = "sha256-IOX2HSxBGDJuRdUoRYU63kgbrq5Gn3NBbr2lYwdiGoM=";
  };
  "weir-pack-0.0.0" = {
    rev = "08916d6ad051bdb2a828a2107f71f9fc2602fdbe";
    hash = "sha256-IOX2HSxBGDJuRdUoRYU63kgbrq5Gn3NBbr2lYwdiGoM=";
  };
  "weir-policy-0.0.0" = {
    rev = "08916d6ad051bdb2a828a2107f71f9fc2602fdbe";
    hash = "sha256-IOX2HSxBGDJuRdUoRYU63kgbrq5Gn3NBbr2lYwdiGoM=";
  };
  "weir-resident-0.0.0" = {
    rev = "08916d6ad051bdb2a828a2107f71f9fc2602fdbe";
    hash = "sha256-IOX2HSxBGDJuRdUoRYU63kgbrq5Gn3NBbr2lYwdiGoM=";
  };
  "weir-schema-0.0.0" = {
    rev = "08916d6ad051bdb2a828a2107f71f9fc2602fdbe";
    hash = "sha256-IOX2HSxBGDJuRdUoRYU63kgbrq5Gn3NBbr2lYwdiGoM=";
  };
}
