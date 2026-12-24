# The cases on the flake's packages and inputs, for each system the flake
# gives.
t:
let
  inherit (t)
    flake
    inputs
    lib
    lock
    outputs
    self
    systems
    ;
  gitCrates = import ./git-crates.nix { inherit lib; };
  crates = import ../packages/git-crates.nix;
  file = "nix/packages/git-crates.nix";
  cargoLock = builtins.fromTOML (builtins.readFile ../../Cargo.lock);
  inherit (builtins.fromTOML (builtins.readFile ../../.prototools)) rust;

  each = check: lib.concatMap (system: check system outputs.packages.${system}.flume) systems;

  # weir's revision as git-crates.nix gives it, and one it does not.
  weir = crates."weir-kinds-0.0.0".rev;
  moved = "1111111111111111111111111111111111111111";
  source = url: rev: "git+${url}?rev=${rev}#${rev}";
  weirAt = source "https://github.com/boomdrivedev/weir";
  package = name: version: src: ''
    [[package]]
    name = "${name}"
    version = "${version}"
    source = "${src}"
  '';
  lockOf = packages: builtins.fromTOML (lib.concatStringsSep "\n" ([ "version = 4" ] ++ packages));

  # Each of weir's crates git-crates.nix holds, `<name>-<version>`, at its
  # revision there, or at `moved` for the one `move` names.
  weirs =
    move:
    lib.mapAttrsToList (
      key: crate:
      let
        parts = builtins.match "(.*)-([^-]+)" key;
        name = builtins.elemAt parts 0;
      in
      package name (builtins.elemAt parts 1) (weirAt (if name == move then moved else crate.rev))
    ) crates;

  # A lock that moves weir-kinds alone, and one with a git package of no
  # entry beside weir's.
  movedLock = lockOf (weirs "weir-kinds");
  extraLock = lockOf (
    weirs null ++ [ (package "another" "0.0.0" (source "https://example.com/another" moved)) ]
  );
  movedFound = gitCrates file movedLock crates;
  extraFound = gitCrates file extraLock crates;

  # The flake's outputs where `self` carries `given`, a revision or a dirty
  # one, as nix gives a flake of a git tree, or neither.
  revised =
    given:
    let
      outs = flake.outputs (inputs // { self = me; });
      me =
        outs
        // {
          inherit (self) outPath;
          inherit inputs;
          outputs = outs;
          _type = "flake";
        }
        // given;
    in
    outs;
  commit = "0123456789abcdef0123456789abcdef01234567";
  dirty = "${commit}-dirty";

  rootInputs = lock.nodes.${lock.root}.inputs;
  follows = input: lock.nodes.${rootInputs.${input}}.inputs.nixpkgs or null;
  inputNames = [
    "nix-darwin"
    "nixpkgs"
    "rust-overlay"
  ];
in
{
  "The package's version and toolchain are the tree's" = each (
    system: flume:
    let
      name = "packages.${system}.flume";
      # Each Rust the build takes, and no setup hook, bindgen's
      # `rust-bindgen-hook` among them (native-build-inputs.nix).
      rusts = builtins.filter (
        p: lib.hasPrefix "rust-" (p.name or "") && !lib.hasSuffix "-hook" p.name
      ) flume.nativeBuildInputs;
    in
    t.expect (
      toString flume.src == self.outPath
    ) "${name} is made from ${toString flume.src}, not this tree"
    ++ t.expect (!(flume ? version)) "${name} gives the version ${flume.version or ""}"
    ++ t.expect (
      rusts != [ ] && builtins.all (p: p.name == "rust-minimal-${rust}") rusts
    ) "${name}'s Rust is ${toString (map (p: p.name) rusts)}, not .prototools' ${rust}"
    ++
      t.expect ((flume.meta.mainProgram or null) == "flume")
        "${name}'s main program is ${toString (flume.meta.mainProgram or null)}, not flume"
  );

  # nixpkgs 26.11's cargoSetupHook points libsqlite3-sys at nixpkgs' own
  # SQLite unless the package opts out, and the build has none
  # (each-tools-package-builds-sqlite-and-aws-lc-from-their-crates-sources).
  "The package builds SQLite from its crates' own sources" = each (
    system: flume:
    t.expect ((flume.dontCargoUseSystemLibs or false) == true)
      "packages.${system}.flume takes nixpkgs' C libraries in place of its crates' own: it sets no dontCargoUseSystemLibs"
  );

  "The revision each system's package hands its build" = lib.concatMap (
    system:
    let
      name = "packages.${system}.flume";
      handed =
        given: want:
        let
          flume = (revised given).packages.${system}.flume;
          got = flume.FLUME_REVISION or null;
        in
        t.expect (got == want)
          "${name} of ${builtins.toJSON given} hands its build FLUME_REVISION ${builtins.toJSON got}, not ${want}"
        ++ t.expect (
          !(flume ? FLUME_VERSION) && !((flume.env or { }) ? FLUME_VERSION)
        ) "${name} of ${builtins.toJSON given} hands its build FLUME_VERSION";
    in
    handed { rev = commit; } commit ++ handed { dirtyRev = dirty; } dirty ++ handed { } "unknown"
  ) systems;

  "withVersion writes the version beside the binary" = each (
    system: flume:
    let
      name = "packages.${system}.flume.withVersion";
      # Its build and the package's path as words, read with no store path
      # they refer to.
      inherit (builtins) unsafeDiscardStringContext;
      package = unsafeDiscardStringContext flume.outPath;
      # The flake spec's "A version's tag" and "A prerelease's tag": each
      # version's package, its pname, its version, its source and its
      # build, which copies the package's files, writes the version and
      # builds nothing of flume's.
      versionedAt =
        version:
        let
          versioned = flume.withVersion version;
          build = unsafeDiscardStringContext (versioned.buildCommand or "");
        in
        t.expect (
          versioned.pname == "flume"
        ) "${name} \"${version}\"'s pname is ${versioned.pname}, not flume"
        ++ t.expect (
          versioned.version == version
        ) "${name} \"${version}\" gives the version ${versioned.version}"
        ++ t.expect (
          toString versioned.src == toString flume.src
        ) "${name} \"${version}\"'s source is ${toString versioned.src}, not the package's"
        ++ t.expect (lib.hasInfix "cp -R ${package}/. \"$out\"" build) "${name} \"${version}\" copies no file of the package: ${build}"
        ++ t.expect (lib.hasInfix "printf '%s\\n' ${version} > \"$out/bin/flume.version\"" build) "${name} writes no bin/flume.version of ${version}: ${build}"
        ++ t.expect (
          (versioned.nativeBuildInputs or [ ]) == [ ]
          && (versioned.buildInputs or [ ]) == [ ]
          && !(lib.hasInfix "cargo" build)
        ) "${name} \"${version}\" builds flume again: ${build}";
      # The flake spec's "Not a version": too few numbers, a `v`, a leading
      # zero, an empty prerelease and build metadata.
      refused =
        version:
        t.expect (
          !(builtins.tryEval (flume.withVersion version)).success
        ) "${name} \"${version}\" evaluates";
    in
    versionedAt "98.76.54"
    ++ versionedAt "0.45.3-pre.2"
    ++ lib.concatMap refused [
      "0.88"
      "v0.45.3"
      "01.2.3"
      "0.45.3-"
      "0.45.3+build.1"
    ]
  );

  # The flake spec's "The check is the package's": tests.prerelease reads
  # the files of withVersion "0.45.3-pre.2" and the package's own, checks
  # the one line of bin/flume.version and the bytes of bin/flume, and
  # builds nothing of flume's.
  "The package builds at a prerelease" = each (
    system: flume:
    let
      name = "packages.${system}.flume.tests.prerelease";
      check = flume.tests.prerelease or null;
      inherit (builtins) unsafeDiscardStringContext;
      build = unsafeDiscardStringContext (check.buildCommand or "");
      package = unsafeDiscardStringContext flume.outPath;
      versioned = unsafeDiscardStringContext (flume.withVersion "0.45.3-pre.2").outPath;
    in
    t.expect (check != null) "${name} is not there"
    ++ t.expect (lib.hasInfix "printf '%s\\n' 0.45.3-pre.2 | cmp - ${versioned}/bin/flume.version" build) "${name} reads no bin/flume.version of withVersion \"0.45.3-pre.2\": ${build}"
    ++ t.expect (lib.hasInfix "cmp ${package}/bin/flume ${versioned}/bin/flume" build) "${name} holds bin/flume to no bytes of the package's: ${build}"
    ++ t.expect (
      (check.nativeBuildInputs or [ ]) == [ ]
      && (check.buildInputs or [ ]) == [ ]
      && !(lib.hasInfix "cargo" build)
    ) "${name} builds flume again: ${build}"
  );

  "Every git crate is fetched by a hash taken at Cargo.lock's revision" =
    gitCrates file cargoLock
      crates;

  "A git crate's revision moves without its hash" = t.expect (
    builtins.length movedFound == 1
    && builtins.all (word: lib.hasInfix word (builtins.head movedFound)) [
      "weir-kinds-0.0.0"
      moved
      weir
      "the hash moves with the revision"
    ]
  ) "a Cargo.lock that moves weir-kinds to ${moved} gives ${builtins.toJSON movedFound}";

  "A git crate with no entry" = t.expect (
    builtins.length extraFound == 1 && lib.hasPrefix "another-0.0.0: " (builtins.head extraFound)
  ) "a Cargo.lock with a git package another of no entry gives ${builtins.toJSON extraFound}";

  "The inputs a taker follows" =
    t.expect (
      builtins.attrNames flake.inputs == inputNames
    ) "flake.nix's inputs are ${toString (builtins.attrNames flake.inputs)}, not ${toString inputNames}"
    ++ t.expect (
      builtins.attrNames rootInputs == inputNames
    ) "flake.lock's inputs are ${toString (builtins.attrNames rootInputs)}, not ${toString inputNames}"
    ++
      lib.concatMap
        (
          input:
          t.expect (
            (flake.inputs.${input}.inputs.nixpkgs.follows or null) == "nixpkgs"
          ) "flake.nix's ${input} does not follow nixpkgs"
          ++ t.expect (follows input == [ "nixpkgs" ]) "flake.lock's ${input} does not follow nixpkgs"
        )
        [
          "nix-darwin"
          "rust-overlay"
        ]
    ++ t.expect (!(flake ? nixConfig)) "flake.nix carries a nixConfig";
}
