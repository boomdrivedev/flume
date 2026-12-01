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
    rev = "a5346d4ac60f9046f39a10353dbe199e20703e39";
    hash = "sha256-dOZNokf5p19oPrst/++reGXPnChUEE5XdqjBpP0PK/0=";
  };
  "livestore-core-0.0.0" = {
    rev = "a5346d4ac60f9046f39a10353dbe199e20703e39";
    hash = "sha256-dOZNokf5p19oPrst/++reGXPnChUEE5XdqjBpP0PK/0=";
  };
  "livestore-macros-0.0.0" = {
    rev = "a5346d4ac60f9046f39a10353dbe199e20703e39";
    hash = "sha256-dOZNokf5p19oPrst/++reGXPnChUEE5XdqjBpP0PK/0=";
  };
  "livestore-schema-0.0.0" = {
    rev = "a5346d4ac60f9046f39a10353dbe199e20703e39";
    hash = "sha256-dOZNokf5p19oPrst/++reGXPnChUEE5XdqjBpP0PK/0=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "a5346d4ac60f9046f39a10353dbe199e20703e39";
    hash = "sha256-dOZNokf5p19oPrst/++reGXPnChUEE5XdqjBpP0PK/0=";
  };
  "livestore-sync-0.0.0" = {
    rev = "a5346d4ac60f9046f39a10353dbe199e20703e39";
    hash = "sha256-dOZNokf5p19oPrst/++reGXPnChUEE5XdqjBpP0PK/0=";
  };
  "weir-cadence-0.0.0" = {
    rev = "1170d080929c3fc2471d14c8b3a00ac59cceaf5f";
    hash = "sha256-EzCWrUSgsGaS2s5F5m8QIh2tF42BBEHC9uruhEXWHK8=";
  };
  "weir-capture-0.0.0" = {
    rev = "1170d080929c3fc2471d14c8b3a00ac59cceaf5f";
    hash = "sha256-EzCWrUSgsGaS2s5F5m8QIh2tF42BBEHC9uruhEXWHK8=";
  };
  "weir-delivery-0.0.0" = {
    rev = "1170d080929c3fc2471d14c8b3a00ac59cceaf5f";
    hash = "sha256-EzCWrUSgsGaS2s5F5m8QIh2tF42BBEHC9uruhEXWHK8=";
  };
  "weir-engine-0.0.0" = {
    rev = "1170d080929c3fc2471d14c8b3a00ac59cceaf5f";
    hash = "sha256-EzCWrUSgsGaS2s5F5m8QIh2tF42BBEHC9uruhEXWHK8=";
  };
  "weir-kinds-0.0.0" = {
    rev = "1170d080929c3fc2471d14c8b3a00ac59cceaf5f";
    hash = "sha256-EzCWrUSgsGaS2s5F5m8QIh2tF42BBEHC9uruhEXWHK8=";
  };
  "weir-pack-0.0.0" = {
    rev = "1170d080929c3fc2471d14c8b3a00ac59cceaf5f";
    hash = "sha256-EzCWrUSgsGaS2s5F5m8QIh2tF42BBEHC9uruhEXWHK8=";
  };
  "weir-policy-0.0.0" = {
    rev = "1170d080929c3fc2471d14c8b3a00ac59cceaf5f";
    hash = "sha256-EzCWrUSgsGaS2s5F5m8QIh2tF42BBEHC9uruhEXWHK8=";
  };
  "weir-schema-0.0.0" = {
    rev = "1170d080929c3fc2471d14c8b3a00ac59cceaf5f";
    hash = "sha256-EzCWrUSgsGaS2s5F5m8QIh2tF42BBEHC9uruhEXWHK8=";
  };
}
