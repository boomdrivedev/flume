# A Cargo.lock's git packages against git-crates.nix, as Boomdrive's
# nix/tests/git-crates.nix holds its own: each git package has an entry,
# each entry is a git package, and each entry's revision is the one
# Cargo.lock names. Each failure names the package, and a moved revision
# both revisions.
{ lib }:
file: cargoLock: crates:
let
  git = builtins.filter (package: lib.hasPrefix "git+" (package.source or "")) cargoLock.package;
  locked = builtins.listToAttrs (
    map (
      package:
      lib.nameValuePair "${package.name}-${package.version}" (
        lib.last (lib.splitString "#" package.source)
      )
    ) git
  );

  ofLocked =
    crate: rev:
    if !(crates ? ${crate}) then
      [ "${crate}: Cargo.lock names it at ${rev}, and ${file} holds no hash for it" ]
    else
      lib.optional (crates.${crate}.rev != rev)
        "${crate}: Cargo.lock names ${rev}, and ${file}'s hash is of ${crates.${crate}.rev}: the hash moves with the revision, in one commit";
  ofEntry =
    crate:
    lib.optional (
      !(locked ? ${crate})
    ) "${crate}: ${file} holds a hash for it, and Cargo.lock names no such git package";
in
lib.concatLists (lib.mapAttrsToList ofLocked locked)
++ lib.concatMap ofEntry (builtins.attrNames crates)
