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
  "weir-attach-0.0.0" = {
    rev = "def4ff558d4193eea85baed6f56e7c475cbc2d3f";
    hash = "sha256-C0pRTweqkw0TJ3XxqFKsbVB0wjZBjXr90Sn9Mx1uhQA=";
  };
  "weir-bounded-0.0.0" = {
    rev = "def4ff558d4193eea85baed6f56e7c475cbc2d3f";
    hash = "sha256-C0pRTweqkw0TJ3XxqFKsbVB0wjZBjXr90Sn9Mx1uhQA=";
  };
  "weir-cadence-0.0.0" = {
    rev = "def4ff558d4193eea85baed6f56e7c475cbc2d3f";
    hash = "sha256-C0pRTweqkw0TJ3XxqFKsbVB0wjZBjXr90Sn9Mx1uhQA=";
  };
  "weir-capture-0.0.0" = {
    rev = "def4ff558d4193eea85baed6f56e7c475cbc2d3f";
    hash = "sha256-C0pRTweqkw0TJ3XxqFKsbVB0wjZBjXr90Sn9Mx1uhQA=";
  };
  "weir-delivery-0.0.0" = {
    rev = "def4ff558d4193eea85baed6f56e7c475cbc2d3f";
    hash = "sha256-C0pRTweqkw0TJ3XxqFKsbVB0wjZBjXr90Sn9Mx1uhQA=";
  };
  "weir-engine-0.0.0" = {
    rev = "def4ff558d4193eea85baed6f56e7c475cbc2d3f";
    hash = "sha256-C0pRTweqkw0TJ3XxqFKsbVB0wjZBjXr90Sn9Mx1uhQA=";
  };
  "weir-kinds-0.0.0" = {
    rev = "def4ff558d4193eea85baed6f56e7c475cbc2d3f";
    hash = "sha256-C0pRTweqkw0TJ3XxqFKsbVB0wjZBjXr90Sn9Mx1uhQA=";
  };
  "weir-pack-0.0.0" = {
    rev = "def4ff558d4193eea85baed6f56e7c475cbc2d3f";
    hash = "sha256-C0pRTweqkw0TJ3XxqFKsbVB0wjZBjXr90Sn9Mx1uhQA=";
  };
  "weir-policy-0.0.0" = {
    rev = "def4ff558d4193eea85baed6f56e7c475cbc2d3f";
    hash = "sha256-C0pRTweqkw0TJ3XxqFKsbVB0wjZBjXr90Sn9Mx1uhQA=";
  };
  "weir-schema-0.0.0" = {
    rev = "def4ff558d4193eea85baed6f56e7c475cbc2d3f";
    hash = "sha256-C0pRTweqkw0TJ3XxqFKsbVB0wjZBjXr90Sn9Mx1uhQA=";
  };
}
