# What a build of flume's crates takes from nixpkgs beside Rust: the one
# list that the package (flume.nix) and the devenv shell (devenv.nix) both
# take, each from its own nixpkgs, so the gate, CI and the package build
# the crates with the same tools.
#
# bindgen's hook gives the build script of libsqlite3-sys nixpkgs' libclang
# and its C headers (LIBCLANG_PATH, BINDGEN_EXTRA_CLANG_ARGS). LiveStore's
# crates, at the revision weir's workspace names, turn on rusqlite's
# `session` feature, which turns on libsqlite3-sys's `buildtime_bindgen`:
# bindgen runs at each build, and no bundled bindings stand in for it.
# Without the hook bindgen finds no libclang in the package's sandbox, and
# in the devenv shell on Linux it finds the host's, which cannot load
# under the shell's loader.
{ rustPlatform }: [ rustPlatform.bindgenHook ]
