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
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-bounded-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-branch-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-cadence-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-capture-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-decide-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-delivery-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-duration-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-engine-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-instance-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-kinds-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-ledger-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-pack-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-policy-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-resident-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-schema-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-sign-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-tree-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-words-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
}
