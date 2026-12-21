# flume, built from this tree, as Boomdrive's nix/packages/flume.nix builds
# it: Rust at the version .prototools names, from rust-overlay, so the
# package and the gate compile with one toolchain
# (tools-at-their-pinned-versions); the crates by Cargo.lock's own
# checksums, and its git crates by the hashes git-crates.nix holds beside
# their revisions. The package names no version and reads nothing of
# Cargo.toml: it hands its build the flake's revision as FLUME_REVISION,
# its dirty revision for a tree with changes, else `unknown`, which the
# binary names in place of a version
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
# `withVersion "<version>"` gives the same files at that version, a SemVer
# version with no build metadata, a prerelease among them, with
# `bin/flume.version` beside the binary, which a running flume reads as
# weir-resident reads a version
# (a-tool-reads-its-version-from-the-package-that-installed-it), for an
# installer that takes a version's tag. `tests.prerelease` builds it at a
# prerelease and checks the file it writes. The source is the whole tree,
# since the binary's crates read files under plugins/claude/ and .config/
# too. The gate runs flume's tests, which need git, herdr and sluice, so the
# build runs none.
{
  lib,
  makeRustPlatform,
  rust-bin,
  stdenvNoCC,
  src,
  platforms,
}:
let
  read = file: builtins.fromTOML (builtins.readFile "${src}/${file}");
  # SemVer's grammar of a version with no build metadata: three release
  # numbers, each 0 or with no leading zero, and where a `-` follows them,
  # a prerelease of dot-separated identifiers, each a number with no
  # leading zero or of digits, letters and hyphens with one letter or
  # hyphen at least. It is the text that weir-resident's Version::parse
  # reads as a version, so the package writes only a version flume reads.
  identifier = "(0|[1-9][0-9]*|[0-9]*[a-zA-Z-][0-9a-zA-Z-]*)";
  semver = "(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)(-${identifier}(\\.${identifier})*)?";
  # The prerelease that tests.prerelease builds the package at.
  prerelease = "0.45.3-pre.2";
  rust = rust-bin.stable.${(read ".prototools").rust}.minimal;
  rustPlatform = makeRustPlatform {
    cargo = rust;
    rustc = rust;
  };
in
rustPlatform.buildRustPackage (
  finalAttrs:
  let
    # The package at `version`, a SemVer version with no build metadata, a
    # prerelease among them: its files copied whole, so bin/flume is the
    # same bytes and no link into a package of no version, and
    # bin/flume.version beside it. It compiles nothing. Any other text
    # fails, naming it.
    withVersion =
      version:
      if builtins.match semver version == null then
        throw "flume's withVersion takes a SemVer version with no build metadata, a prerelease among them, and \"${version}\" is not"
      else
        stdenvNoCC.mkDerivation {
          pname = "flume";
          inherit version;
          inherit (finalAttrs) src meta;
          buildCommand = ''
            cp -R ${finalAttrs.finalPackage}/. "$out"
            chmod -R u+w "$out"
            printf '%s\n' ${version} > "$out/bin/flume.version"
          '';
        };
  in
  {
    name = "flume";
    inherit src;
    env.FLUME_REVISION = src.rev or src.dirtyRev or "unknown";
    cargoLock = {
      lockFile = "${src}/Cargo.lock";
      outputHashes = lib.mapAttrs (_: crate: crate.hash) (import ./git-crates.nix);
    };
    # bindgen's libclang, as the devenv shell takes it (native-build-inputs.nix).
    nativeBuildInputs = import ./native-build-inputs.nix { inherit rustPlatform; };
    # The crates build the C libraries their features ask for, as Cargo.lock
    # locks them and as a cargo build in the devenv shell does: rusqlite's
    # `bundled` SQLite, which its `session` feature needs compiled in. Since
    # nixpkgs 26.11, cargoSetupHook points libsqlite3-sys, aws-lc-sys and
    # others at nixpkgs' own libraries, which the build has none of, unless a
    # package opts out
    # (each-tools-package-builds-sqlite-and-aws-lc-from-their-crates-sources).
    dontCargoUseSystemLibs = true;
    cargoBuildFlags = [
      "-p"
      "flume"
      "--bin"
      "flume"
    ];
    doCheck = false;
    passthru = {
      inherit withVersion;
      # The package built at a prerelease: it fails unless its
      # bin/flume.version is the one line of the prerelease and its
      # bin/flume is the package's bytes, and it writes an empty $out
      # (a-tool-reads-its-version-from-the-package-that-installed-it).
      tests.prerelease =
        let
          versioned = withVersion prerelease;
        in
        stdenvNoCC.mkDerivation {
          name = "flume-${prerelease}-check";
          buildCommand = ''
            printf '%s\n' ${prerelease} | cmp - ${versioned}/bin/flume.version
            cmp ${finalAttrs.finalPackage}/bin/flume ${versioned}/bin/flume
            : > "$out"
          '';
        };
    };
    meta = {
      description = "Places and their agents";
      homepage = "https://github.com/boomdrivedev/flume";
      license = [
        lib.licenses.mit
        lib.licenses.asl20
      ];
      mainProgram = "flume";
      inherit platforms;
    };
  }
)
