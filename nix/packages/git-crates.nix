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
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-bounded-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-branch-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-cadence-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-capture-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-decide-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-delivery-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-duration-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-engine-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-instance-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-kinds-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-ledger-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-pack-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-policy-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-resident-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-schema-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-sign-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-tree-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
  "weir-words-0.0.0" = {
    rev = "b315c9ff3d27227abdcb072d774302f34e1038ca";
    hash = "sha256-Yyg2T9XcIKHHYhTfVhg3OHat9n/SlxXBVuFpvc3ooyY=";
  };
}
