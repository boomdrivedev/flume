# flume's git crates: each git package of Cargo.lock, by
# `<name>-<version>`, to the revision its hash was taken at and the hash of
# fetchgit's tree there, which the package fetches it by. A revision moves
# with its hash, in one commit: nix:test fails where an entry's revision is
# not Cargo.lock's, or a git package has no entry. A hash is taken by
# building `fetchgit { url; rev; sha256 = lib.fakeHash; }` and reading the
# hash nix got.
{
  "livestore-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-core-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-macros-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-schema-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-sync-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-sync-cf-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "weir-attach-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-bounded-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-branch-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-cadence-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-capture-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-decide-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-delivery-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-duration-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-engine-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-instance-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-kinds-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-pack-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-policy-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-resident-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-schema-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-sign-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-tree-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
  "weir-words-0.0.0" = {
    rev = "959b478c4697c192c0923b3e5150c2c28c5e950e";
    hash = "sha256-Sbpl/X7vTPZVaAO/GyDp+7Fx64xk7ZPeya6kB4KbA4E=";
  };
}
