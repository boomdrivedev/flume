# flume's git crates: each git package of Cargo.lock, by
# `<name>-<version>`, to the revision its hash was taken at and the hash of
# fetchgit's tree there, which the package fetches it by. A revision moves
# with its hash, in one commit: nix:test fails where an entry's revision is
# not Cargo.lock's, or a git package has no entry. A hash is taken by
# building `fetchgit { url; rev; sha256 = lib.fakeHash; }` and reading the
# hash nix got.
{
  "livestore-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-core-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-macros-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-schema-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-sync-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-sync-cf-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "weir-attach-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-bounded-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-branch-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-cadence-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-capture-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-decide-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-delivery-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-duration-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-engine-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-instance-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-kinds-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-ledger-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-pack-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-policy-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-resident-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-schema-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-sign-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-tree-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
  "weir-words-0.0.0" = {
    rev = "a0c35e905f68204ee019336e1aa685d06b20773c";
    hash = "sha256-2vmUGbIgqVt1TeBrlwTn2JUwTqX/jh1KJLx/Pyyio24=";
  };
}
