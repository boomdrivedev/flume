{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

let
  # proto from its own release build: nixpkgs trails it by minor versions or
  # more. Linux takes the static musl build, so no loader needs patching.
  # Its version is the one .moon/toolchains.yml names, which moon takes;
  # nix:test fails where the two differ (nix/tests/toolchains.nix).
  proto =
    let
      version = "0.63.1";
      system = pkgs.stdenv.hostPlatform.system;
      target =
        {
          aarch64-darwin = "aarch64-apple-darwin";
          x86_64-darwin = "x86_64-apple-darwin";
          aarch64-linux = "aarch64-unknown-linux-musl";
          x86_64-linux = "x86_64-unknown-linux-musl";
        }
        .${system} or (throw "proto ${version}: no release build for ${system}");
      hashes = {
        aarch64-apple-darwin = "8bfde4c862381eeb6e82d0858bb6215732cbd1e384e4eae45da8fa08095e0ffd";
        x86_64-apple-darwin = "aaaff78c7125de1b765f00177f35da75ee16fb1363e07632ace27213ff5d893b";
        aarch64-unknown-linux-musl = "111f5b6a38d3979ebafbc095c8d91ef69c99d1f018addb3582179d4ab91b3441";
        x86_64-unknown-linux-musl = "8596b98ccd833d1203e71931ba25e866d3239f9d3859c922a035a7b830f29d17";
      };
    in
    pkgs.stdenvNoCC.mkDerivation {
      pname = "proto";
      inherit version;
      src = pkgs.fetchurl {
        url = "https://github.com/moonrepo/proto/releases/download/v${version}/proto_cli-${target}.tar.xz";
        sha256 = hashes.${target};
      };
      sourceRoot = "proto_cli-${target}";
      installPhase = ''
        runHook preInstall
        install -Dm755 -t $out/bin proto proto-shim
        runHook postInstall
      '';
    };

  # The application toolchain .prototools pins (moon), on PATH: what the
  # shell activates, and what a git hook, which runs outside any shell a
  # session opened, activates for itself. proto's home is this repository's,
  # in the git common dir so every worktree shares it, and only this
  # repository's pins are read.
  protoHome = ''
    PROTO_HOME="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-common-dir)/proto"
    export PROTO_HOME
  '';
  # proto's bun puts bun's own folder of global packages, ~/.bun/bin, on
  # PATH beside the pinned bun, where a user's global packages, an older
  # moon among them, would shadow the pinned tools and the system tools
  # above. The shell runs none of them, so it drops that folder again, as
  # sluice's shell does (sluice's 38c3aaa21).
  activate = ''
    ${protoHome}
    eval "$(${proto}/bin/proto activate bash --export --no-bin --config-mode upwards 2>/dev/null)"
    PATH="$(printf '%s' "$PATH" | tr ':' '\n' | grep -Fvx "''${BUN_INSTALL:-$HOME/.bun}/bin" | paste -sd: -)"
    export PATH
  '';

  # The lint gate, which the clippy-gate hook runs: every crate, every
  # target, a warning failing it.
  lint = pkgs.writeShellApplication {
    name = "lint";
    runtimeInputs = [ pkgs.git ];
    text = ''
      cd "$(git rev-parse --show-toplevel)"
      ${activate}
      cargo clippy --workspace --all-targets -- -D warnings
    '';
  };

  # convco, which the commit-msg hook's conventional below runs: nixpkgs'
  # build as devenv.lock gives it, asserted to be this version, so a lock
  # that moves it fails to evaluate (tools-at-their-pinned-versions). The
  # gate's root:commits runs the same convco over the commits since the
  # last release, so a session and the gate hold a commit to one convco.
  convcoVersion = "0.6.3";

  # The convco hook's check of a message (.versionrc), which takes one
  # `git revert` wrote, its first line starting `Revert "`, as root:commits'
  # `convco check --ignore-reverts` takes the commit: `--from-stdin`, how a
  # hook reads a message before its commit exists, skips no revert. git
  # runs the hook on a revert committed after a conflict or `--no-commit`.
  conventional = pkgs.writeShellApplication {
    name = "conventional";
    runtimeInputs = [
      (
        assert lib.assertMsg (config.git-hooks.hooks.convco.package.version == convcoVersion)
          "devenv.lock's nixpkgs gives convco ${config.git-hooks.hooks.convco.package.version}, devenv.nix pins ${convcoVersion}";
        config.git-hooks.hooks.convco.package
      )
    ];
    text = ''
      IFS= read -r first <"$1" || true
      case "$first" in
        'Revert "'*) exit 0 ;;
      esac
      exec convco check --from-stdin --config .versionrc <"$1"
    '';
  };

  # target/ grows unseen across worktrees until the disk is full.
  disk = pkgs.writeShellApplication {
    name = "disk";
    runtimeInputs = [
      pkgs.git
      pkgs.coreutils
      pkgs.gawk
    ];
    text = ''
      root="$(git rev-parse --show-toplevel)"
      limit=''${FLUME_TARGET_LIMIT_GB:-25}
      target=0
      [ -d "$root/target" ] && target=$(($(du -sk "$root/target" | cut -f1) / 1048576))
      used="$(df -P "$root" | awk 'NR == 2 { print $5 }' | tr -d '%')"
      echo "target/ ''${target} GB, the disk ''${used} per cent full"
      status=0
      if [ "$target" -gt "$limit" ]; then
        echo "target/ is ''${target} GB, over the ''${limit} GB bar: run 'cargo clean' here and in the worktrees beside this one" >&2
        status=1
      fi
      if [ "$used" -ge 90 ]; then
        echo "the disk is ''${used} per cent full: a build on a full disk is slow and its processes are killed" >&2
        status=1
      fi
      exit $status
    '';
  };

  # The commit hooks: prek, with the hook config this worktree's devenv
  # shell links, or the main checkout's before it has (git's main worktree,
  # or in a bare repository the worktree `main` beside it), and with
  # neither the commit goes through. devenv 2.4's own install writes the
  # config's absolute path into the hooks directory every worktree shares
  # (cachix/devenv#3270); this is sluice's shim, which stays once devenv's
  # fix lands. root:hooks installs the same shims in a scratch clone
  # ($FLUME_HOOKS).
  hookShim =
    type:
    pkgs.writeScript "prek-${type}" ''
      #!/bin/sh
      # flume's ${type} hook, installed by devenv.nix: prek, with the hook
      # config this worktree's devenv shell links, or the main checkout's
      # before it has.

      HERE="$(cd "$(dirname "$0")" && pwd)"
      PREK="${lib.getExe config.git-hooks.package}"

      # Check if the full path to prek is executable, otherwise fallback to PATH
      if [ ! -x "$PREK" ]; then
          PREK="prek"
      fi

      if [ -e .pre-commit-config.yaml ]; then
          exec "$PREK" hook-impl --hook-dir "$HERE" --script-version 4 --hook-type=${type} -- "$@"
      fi
      common="$(git rev-parse --path-format=absolute --git-common-dir)"
      if [ "$(git config --bool core.bare)" = true ]; then
          main="''${common%/*}/main"
      else
          main="''${common%/*}"
      fi
      exec "$PREK" hook-impl --hook-dir "$HERE" --script-version 4 --hook-type=${type} \
          --config "$main/.pre-commit-config.yaml" --skip-on-missing-config -- "$@"
    '';
  hookTypes = [
    "pre-commit"
    "commit-msg"
  ];
  hookShims = pkgs.runCommand "flume-hooks" { } ''
    mkdir -p $out
    ${lib.concatMapStrings (type: ''
      install -m 755 ${hookShim type} $out/${type}
    '') hookTypes}
  '';

  # Vale, for the pages' writers to run on their prose (.vale.ini,
  # styles/Flume); no check runs it
  # (flumes-tasks-read-no-markdown-and-its-writers-keep-what-a-page-says).
  # From its own release: nixpkgs trails it. Bump the version and the four
  # hashes from the release's checksums file.
  valeVersion = "3.24.0";
  valeAssets = {
    aarch64-darwin = {
      os = "macOS_arm64";
      sha256 = "87b513f26499f6657c15cf7175ba5b058a7c1ff2bb2d4e07265db2dd43451e44";
    };
    x86_64-darwin = {
      os = "macOS_64-bit";
      sha256 = "eeb39e86f1daac27cc2a77fef3af1824d50559bdc22329fb25fb921c80c79472";
    };
    aarch64-linux = {
      os = "Linux_arm64";
      sha256 = "104cbd349279e50c4cb40adb70adf345d93cc4a3a0191f9e68bdccb97086b582";
    };
    x86_64-linux = {
      os = "Linux_64-bit";
      sha256 = "867534ddb678abca7f214bc4706ead0922bd5252ffe8035fc227013f66c8b214";
    };
  };
  valeAsset = valeAssets.${pkgs.stdenv.hostPlatform.system};
  vale = pkgs.stdenvNoCC.mkDerivation {
    pname = "vale";
    version = valeVersion;
    src = pkgs.fetchurl {
      url = "https://github.com/errata-ai/vale/releases/download/v${valeVersion}/vale_${valeVersion}_${valeAsset.os}.tar.gz";
      inherit (valeAsset) sha256;
    };
    sourceRoot = ".";
    installPhase = "install -Dm755 vale $out/bin/vale";
  };

  # Allium's checker, run by models:typecheck over the design models
  # (models/). From its own release: nixpkgs holds none. Bump the version
  # and the four hashes from the release's assets' digests.
  alliumVersion = "3.7.2";
  alliumAssets = {
    aarch64-darwin = {
      target = "aarch64-apple-darwin";
      sha256 = "3de3acfbc7874d92c63ce4fbb92ff4333348743471b885ed15318e9401f6fc36";
    };
    x86_64-darwin = {
      target = "x86_64-apple-darwin";
      sha256 = "15bf4e8e46fb76634572a03b90b9ccb7c53bb3a05db8cbd5080634c783911393";
    };
    aarch64-linux = {
      target = "aarch64-unknown-linux-gnu";
      sha256 = "6a21afc1347bfcdb82e566ddf696e1e0b5aa56fe4acbc3428bd29f33c00a2465";
    };
    x86_64-linux = {
      target = "x86_64-unknown-linux-gnu";
      sha256 = "f299548d8401a761ea5059abd202d1918da4c4ec445dc6c62db287755bf961da";
    };
  };
  alliumAsset = alliumAssets.${pkgs.stdenv.hostPlatform.system};
  allium = pkgs.stdenvNoCC.mkDerivation {
    pname = "allium";
    version = alliumVersion;
    src = pkgs.fetchurl {
      url = "https://github.com/juxt/allium-tools/releases/download/v${alliumVersion}/allium-${alliumAsset.target}.tar.gz";
      inherit (alliumAsset) sha256;
    };
    sourceRoot = ".";
    installPhase = "install -Dm755 allium $out/bin/allium";
  };
  # Claude Code, which the agent profile starts and the plugin's checks run:
  # the release the hosts that run flume's agents run, and never the user's
  # own `claude`. Every entry of the agent profile is checked against it
  # (flume-runs-every-program-its-terminal-can-start-under-a-profile): bump
  # the version and the four checksums from the release's
  # manifest.zst.json, then read each fragment the check-tools tests name
  # again, and copy the engine types it writes (plugins/claude).
  claudeVersion = "2.1.322";
  claudeAssets = {
    aarch64-darwin = {
      platform = "darwin-arm64";
      sha256 = "a542c514a07d0ca09408df2b8608be6c524389f232327d196b26f5b41056b813";
    };
    x86_64-darwin = {
      platform = "darwin-x64";
      sha256 = "d81496870c5f569b718137d2e94ec4a7d05ed3333e904444cf5d99735786689b";
    };
    aarch64-linux = {
      platform = "linux-arm64";
      sha256 = "2c6be1e9fca1dcb894e47e11672f4432f4cf8a879f5e530289ad30802100c5d7";
    };
    x86_64-linux = {
      platform = "linux-x64";
      sha256 = "9bb7558bd992ca457e6458bf1686572f7a3156b8331dd8443391dbfe590c1eed";
    };
  };
  claudeAsset = claudeAssets.${pkgs.stdenv.hostPlatform.system};
  claude = pkgs.stdenvNoCC.mkDerivation {
    pname = "claude-code";
    version = claudeVersion;
    src = pkgs.fetchurl {
      url = "https://downloads.claude.ai/claude-code-releases/${claudeVersion}/${claudeAsset.platform}/claude.zst";
      inherit (claudeAsset) sha256;
    };
    dontUnpack = true;
    # The binary carries its program after the runtime; stripping drops it.
    dontStrip = true;
    nativeBuildInputs = [
      pkgs.zstd
      pkgs.makeBinaryWrapper
    ]
    ++ lib.optionals pkgs.stdenv.hostPlatform.isElf [ pkgs.autoPatchelfHook ];
    installPhase = ''
      mkdir -p $out/bin
      unzstd -q $src -o $out/bin/.claude
      chmod 755 $out/bin/.claude
      makeWrapper $out/bin/.claude $out/bin/claude \
        --set DISABLE_AUTOUPDATER 1 \
        --set DISABLE_INSTALLATION_CHECKS 1
    '';
  };

  # TypeScript, which plugin-claude:typecheck types the Claude Code
  # plugin's module and its tests with, against the engine types the pinned
  # Claude Code writes, which ask for 5.4 or later: nixpkgs' as devenv.lock
  # gives it, its version named here so a lock that moves it fails to
  # evaluate rather than typing the module with another
  # (tools-at-their-pinned-versions).
  typescriptVersion = "7.0.2";
  typescript =
    assert lib.assertMsg (pkgs.typescript.version == typescriptVersion)
      "devenv.lock's nixpkgs gives TypeScript ${pkgs.typescript.version}, devenv.nix pins ${typescriptVersion}";
    pkgs.typescript;

  # The nix project's tools: the nix its type check and test evaluate with,
  # nixfmt its format runs, and statix and deadnix its lint runs. nixpkgs'
  # builds as devenv.lock gives them, asserted to be these versions on the
  # shell's packages, so a lock that moves one fails to evaluate
  # (tools-at-their-pinned-versions). treefmt.nix's nixfmt and deadnix are
  # the same packages.
  nixVersion = "2.34.8";
  nixfmtVersion = "1.5.0";
  statixVersion = "0.5.8-unstable-2026-07-17";
  deadnixVersion = "1.3.2";

  # git-cliff, for a person's preview of the notes that timber's publish
  # renders under cliff.toml, `git cliff --unreleased`: nixpkgs' build as
  # devenv.lock gives it, asserted to be this version on the shell's
  # packages and by root:toolchain (tools-at-their-pinned-versions).
  gitCliffVersion = "2.14.1";

  # cargo-deny, which root:lint runs over the licence of each crate that
  # the workspace's build resolves, by deny.toml
  # (a-tools-dependencies-leave-its-license-free;
  # the-gates-use-cargo-deny-ast-grep-and-gitleaks): nixpkgs' build as
  # devenv.lock gives it, asserted to be this version on the shell's
  # packages (tools-at-their-pinned-versions).
  cargoDenyVersion = "0.20.2";

  # ast-grep, which root:fence runs over the tree for the code rules that
  # clippy cannot limit to a path, the files that run git's calls to a
  # remote among them (a-host-fetches-only-for-an-act-even-under-load;
  # the-gates-use-cargo-deny-ast-grep-and-gitleaks): nixpkgs' build as
  # devenv.lock gives it, asserted to be this version on the shell's
  # packages and by root:toolchain, so every host that runs the gate reads
  # the rules alike (tools-at-their-pinned-versions).
  astGrepVersion = "0.45.1";

  # The flake's inputs as flake.lock locks them, fetched by this shell
  # outside the gate's sandbox (nix/inputs.nix).
  flakeInputs = import ./nix/inputs.nix { };

  # The site's packages as site/bun.lock locks them, fetched by this shell
  # outside the gate's sandbox into bun's cache (site/packages.nix), so the
  # site installs them with no network
  # (flumes-site-installs-its-packages-with-no-network).
  sitePackages = import ./site/packages.nix { inherit pkgs lib; };

  # OpenSpec, which root:specs and root:changes validate with and the
  # change profile reads other schemas through: sluice's release, built as
  # nixpkgs builds its older one. Bump the version, then each hash from
  # the mismatch the build reports, then write OpenSpec's Claude Code
  # skills and commands under .claude/ again, which the tree tracks as
  # this release writes them (boomdrives-devenv-declares-its-mcp-servers):
  # `openspec init --tools claude --profile custom`, its workflows sluice's
  # ten, propose, explore, new, continue, apply, ff, sync, archive,
  # bulk-archive and verify.
  openspecVersion = "1.14.3";
  # Node.js, which nixpkgs' build of OpenSpec above runs under: nixpkgs'
  # as devenv.lock gives it, asserted to be this version, so a lock that
  # moves it fails to evaluate (tools-at-their-pinned-versions).
  nodeVersion = "24.20.0";
  openspec =
    assert lib.assertMsg (
      pkgs.nodejs.version == nodeVersion
    ) "devenv.lock's nixpkgs gives Node.js ${pkgs.nodejs.version}, devenv.nix pins ${nodeVersion}";
    pkgs.openspec.overrideAttrs (
      finalAttrs: _: {
        version = openspecVersion;
        src = pkgs.fetchFromGitHub {
          owner = "Fission-AI";
          repo = "OpenSpec";
          tag = "v${finalAttrs.version}";
          hash = "sha256-tdTX0nkDe/aNZgLckh6/B6BtoSb40w0Y5qzg+d1LjHU=";
        };
        pnpmDeps = pkgs.fetchPnpmDeps {
          inherit (finalAttrs) pname version src;
          pnpm = pkgs.pnpm_10;
          fetcherVersion = 3;
          hash = "sha256-fKm4sBdTDeQfIiE0k301jtRbiuJrBE7YIEBu8RZxuXI=";
        };
      }
    );

  # herdr, which the terminal profile drives: the release its commands are
  # checked against. One binary per platform; bump the version and the
  # four checksums from the release's assets.
  herdrVersion = "0.9.5";
  herdrAssets = {
    aarch64-darwin = {
      platform = "macos-aarch64";
      sha256 = "fb77c2232a05a8035421382c894392f4174e4e38a18e48af3dd0290157c3a7e2";
    };
    x86_64-darwin = {
      platform = "macos-x86_64";
      sha256 = "5fb0a908ec7f6745e3e245738b06bfad56c46391c391ab3c0955fbead01f1369";
    };
    aarch64-linux = {
      platform = "linux-aarch64";
      sha256 = "17d7536f2da50859523680ef279dffcac8e4a235f4e46fe8da6c2ec44141897c";
    };
    x86_64-linux = {
      platform = "linux-x86_64";
      sha256 = "14d9e8bc8b4a9e0118d77c32266f76d461f09b40342eb23752960bd89f59929d";
    };
  };
  herdrAsset = herdrAssets.${pkgs.stdenv.hostPlatform.system};
  herdr = pkgs.stdenvNoCC.mkDerivation {
    pname = "herdr";
    version = herdrVersion;
    src = pkgs.fetchurl {
      url = "https://github.com/ogulcancelik/herdr/releases/download/v${herdrVersion}/herdr-${herdrAsset.platform}";
      inherit (herdrAsset) sha256;
    };
    dontUnpack = true;
    nativeBuildInputs = lib.optionals pkgs.stdenv.hostPlatform.isElf [ pkgs.autoPatchelfHook ];
    installPhase = "install -Dm755 $src $out/bin/herdr";
  };

  # Rex, which the Rex terminal profile drives: the release devenv.yaml pins
  # from Rex's flake, on the platforms that flake packages, so the shell
  # evaluates elsewhere without it and the Rex tests fail naming it there
  # (tools-at-their-pinned-versions).
  rex = inputs.rex.packages.${pkgs.stdenv.hostPlatform.system}.rex or null;

  # sluice, which the merge-queue profile drives: a release that reads the
  # host's configuration as the hosts' own sluice writes it, and whose
  # sluice host answers the reads `overview` and `status` on its socket,
  # as flume asks them (from 0.104.1), and whose submit takes the
  # submission's drive, `--drive` (from 0.114.0), which flume names with
  # each submission; an older release refuses a key it does not know, and
  # no place's checks run. flume host claims each place's worktree for its
  # own socket and submits over sluice host's socket, with no `sluice`
  # command, which sluice host takes and checks from 0.121.0: it takes a
  # claim only from the process serving the socket it names, and refuses a
  # submit from a claimed worktree that process did not send; 0.122.0
  # records each claim in its store on every host
  # (a-worktree-names-its-one-submitter). sluice host answers the host's
  # fetcher's head ask, `refresh`, from 0.129.0, which the sluice fetcher
  # asks for each act's base and refuses a sluice host before it
  # (the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch,
  # flume-reads-whether-a-host-runs-sluice-from-one-fact).
  # sluice publishes no x86_64-darwin build. Its builds are Nix's: on
  # Linux the loader and libgcc_s, on macOS libiconv, are store paths of the
  # machine that built them, set here to this tree's. Bump the version and
  # the three checksums from the release's assets. A walkthrough's place
  # runs its equip and release in the login environment alone, with
  # no SLUICE_USER_SCRATCH, and a release since 0.95.1 makes
  # /tmp/sluice-<uid>/<key> even with nothing to free, which the gate's
  # sandbox refuses: the walk's login shell puts first a sluice of its own
  # that gives those steps the walk's state folder and the test's scratch
  # (a-check-finds-room-in-its-places-scratch-or-fails-naming-what-lacked-it).
  sluiceVersion = "0.129.0";
  sluiceHashes = {
    aarch64-darwin = "03109a205408ef1ec30f0bb8a8ea5e8a4014b16edbd9072dfec1732ee7cfcb85";
    aarch64-linux = "6627c5e2edc7c6654b1ec2414c2b45bcc424f5160abcb35891423ef497f3cc8d";
    x86_64-linux = "20e026c283ac8092e2b784404540c11e4552faa8fd7df6e2e378599f96c12122";
  };
  sluiceSystem = pkgs.stdenv.hostPlatform.system;
  sluice = pkgs.stdenv.mkDerivation {
    pname = "sluice";
    version = sluiceVersion;
    src = pkgs.fetchurl {
      url = "https://github.com/boomdrivedev/sluice/releases/download/v${sluiceVersion}/sluice-${sluiceSystem}.tar.gz";
      sha256 =
        sluiceHashes.${sluiceSystem}
          or (throw "sluice ${sluiceVersion}: no release build for ${sluiceSystem}");
    };
    sourceRoot = ".";
    nativeBuildInputs = lib.optionals pkgs.stdenv.hostPlatform.isElf [ pkgs.autoPatchelfHook ];
    buildInputs =
      lib.optionals pkgs.stdenv.hostPlatform.isElf [ pkgs.stdenv.cc.cc.lib ]
      ++ lib.optionals pkgs.stdenv.hostPlatform.isDarwin [ pkgs.libiconv ];
    installPhase = ''
      runHook preInstall
      install -Dm755 -t $out/bin sluice wt-submit
      runHook postInstall
    '';
    postFixup = lib.optionalString pkgs.stdenv.hostPlatform.isDarwin ''
      for bin in $out/bin/*; do
        for lib in $(otool -L "$bin" | awk '/\/nix\/store\/.*libiconv/ { print $1 }'); do
          install_name_tool -change "$lib" ${pkgs.libiconv}/lib/libiconv.2.dylib "$bin"
        done
      done
    '';
  };

  # boom, which the claims profile drives: a release that gives
  # `boom wait`, the person's round on an origin read once (from 0.38.0),
  # so the tools layer holds the profile to the claims seam's scenarios
  # against the boom it reads, over a scratch store of a scratch drive
  # (tools-at-their-pinned-versions,
  # a-stage-that-proposes-waits-on-the-persons-round-in-boom). A host that
  # binds `claims = "boom"` runs the boom on its own PATH, and the profile
  # refuses one older than 0.38.0. boom publishes no x86_64-darwin build.
  # Its Linux builds are static, and its macOS build links the system's
  # libraries alone, so it is installed as released. Bump the version and
  # the three checksums from the release's assets.
  boomVersion = "0.38.0";
  boomHashes = {
    aarch64-darwin = "033255266cc91e7b8e1d50688e8ab25d6775ba7a252b2fb9792bb85444e6b0c8";
    aarch64-linux = "a227371826c8cf2123420dac68254c06974a00dcbca42bc65131ee97b60a84ba";
    x86_64-linux = "8718cc42bdad3c85940ff7837b95601324bb4a82a48e130ac913c1587467565d";
  };
  boomSystem = pkgs.stdenv.hostPlatform.system;
  boom = pkgs.stdenv.mkDerivation {
    pname = "boom";
    version = boomVersion;
    src = pkgs.fetchurl {
      url = "https://github.com/boomdrivedev/boom/releases/download/v${boomVersion}/boom-${boomSystem}.tar.gz";
      sha256 =
        boomHashes.${boomSystem} or (throw "boom ${boomVersion}: no release build for ${boomSystem}");
    };
    sourceRoot = ".";
    dontStrip = true;
    installPhase = ''
      runHook preInstall
      install -Dm755 -t $out/bin boom
      runHook postInstall
    '';
  };

in
{
  # The system tools are this file's, pinned by devenv.lock; moon and Rust
  # are .prototools', installed by the flume:proto:install task on entering
  # the shell and activated by enterShell. Claude Code, OpenSpec, herdr,
  # sluice, boom and Rex are the releases pinned above, never the host's
  # (tools-at-their-pinned-versions).
  # shellcheck and dash are the herdr plugin's lint and its second shell. The
  # site's tools are bun, and Playwright with the one browser it drives,
  # from Nix, for the site's screenshots (site/scripts/shots.mjs). nix,
  # nixfmt, statix and deadnix are the nix project's, cargo-deny
  # root:lint's and ast-grep root:fence's, each asserted to its pin above.
  packages = [
    pkgs.git
    pkgs.jq
    pkgs.shellcheck
    pkgs.dash
    (
      assert lib.assertMsg (
        pkgs.nix.version == nixVersion
      ) "devenv.lock's nixpkgs gives nix ${pkgs.nix.version}, devenv.nix pins ${nixVersion}";
      pkgs.nix
    )
    (
      assert lib.assertMsg (
        pkgs.nixfmt.version == nixfmtVersion
      ) "devenv.lock's nixpkgs gives nixfmt ${pkgs.nixfmt.version}, devenv.nix pins ${nixfmtVersion}";
      pkgs.nixfmt
    )
    (
      assert lib.assertMsg (
        pkgs.statix.version == statixVersion
      ) "devenv.lock's nixpkgs gives statix ${pkgs.statix.version}, devenv.nix pins ${statixVersion}";
      pkgs.statix
    )
    (
      assert lib.assertMsg (
        pkgs.deadnix.version == deadnixVersion
      ) "devenv.lock's nixpkgs gives deadnix ${pkgs.deadnix.version}, devenv.nix pins ${deadnixVersion}";
      pkgs.deadnix
    )
    (
      assert lib.assertMsg (pkgs.git-cliff.version == gitCliffVersion)
        "devenv.lock's nixpkgs gives git-cliff ${pkgs.git-cliff.version}, devenv.nix pins ${gitCliffVersion}";
      pkgs.git-cliff
    )
    (
      assert lib.assertMsg (pkgs.cargo-deny.version == cargoDenyVersion)
        "devenv.lock's nixpkgs gives cargo-deny ${pkgs.cargo-deny.version}, devenv.nix pins ${cargoDenyVersion}";
      pkgs.cargo-deny
    )
    (
      assert lib.assertMsg (pkgs.ast-grep.version == astGrepVersion)
        "devenv.lock's nixpkgs gives ast-grep ${pkgs.ast-grep.version}, devenv.nix pins ${astGrepVersion}";
      pkgs.ast-grep
    )
    proto
    vale
    allium
    claude
    typescript
    openspec
    herdr
    sluice
    boom
    pkgs.bun
    pkgs.playwright-test
  ]
  # What a build of the crates takes beside Rust, bindgen's libclang among
  # it: the list the flake's package takes too (nix/packages/native-build-inputs.nix).
  ++ import ./nix/packages/native-build-inputs.nix { inherit (pkgs) rustPlatform; }
  ++ lib.optional (rex != null) rex;

  # root:hooks drives a commit through the hooks devenv installs: the
  # shims, and the hook config the shell links into a worktree.
  env.FLUME_HOOKS = "${hookShims}";
  env.FLUME_HOOKS_CONFIG = "${config.git-hooks.configFile}";

  # The flake's inputs, fetched by this shell outside the gate's sandbox and
  # given to nix:typecheck and nix:test by their store paths, which they
  # read with no network and no nix daemon (nix/check.sh).
  env.FLUME_FLAKE_INPUTS = builtins.toJSON flakeInputs.paths;

  # The site's packages, fetched by this shell outside the gate's sandbox
  # and given to site:install by their store path, from which it installs
  # with no network (site/scripts/install.sh).
  env.FLUME_SITE_PACKAGES = "${sitePackages}";

  env.PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers-chromium}";

  # The folder of the published schemas at the commit devenv.yaml pins, read
  # only in the Nix store: flume host's socket is its sockets/flume-host/,
  # from which weir's generator writes crates/flume-host-socket/src/generated/
  # (a-tool-builds-each-schema-only-from-its-pinned-set). The crate's
  # example schema-generated, which host-socket:schema-generated runs, and
  # the crate's tests read it.
  env.FLUME_PUBLISHED_SCHEMAS = "${inputs.schemas}";

  # Claude Code's project files: .mcp.json from the servers below and
  # .claude/settings.json, each a copy devenv writes afresh at every shell
  # and readiness, and git ignores. Neither is a link into the store: Claude
  # Code watches a project's settings by the file's real path, so a link had
  # every session watching the store and reading all of it again whenever a
  # build added or removed a path. Those reads froze deneb on 2026-11-11 and
  # again on 2026-12-21. Each server is hosted, needs no sign-in and starts
  # no process on the host. devenv's searches packages and devenv's options;
  # it is named because a list of the repository's own replaces devenv's
  # default. DeepWiki answers about a public GitHub repository and Context7
  # finds a library's docs: they give an agent the docs of the terminals
  # that CLAUDE.md's Terminals section lists. Every server
  # named is approved by name in the settings, so a session in a trusted
  # folder, a place among them, starts them and asks nothing.
  claude.code = {
    enable = true;
    mcpServers."mcp.devenv.sh" = {
      type = "http";
      url = "https://mcp.devenv.sh";
    };
    mcpServers.deepwiki = {
      type = "http";
      url = "https://mcp.deepwiki.com/mcp";
    };
    mcpServers.context7 = {
      type = "http";
      url = "https://mcp.context7.com/mcp";
    };
    # devenv's own hook, on wherever git-hooks are, runs prek after every
    # edit. An agent here runs each tool through `devenv shell --`, so prek
    # is not on its session's PATH and the hook would fail at each edit;
    # the pre-commit hook runs treefmt and clippy on what is staged.
    hooks.git-hooks-run.enable = false;
  };
  files.${config.claude.code.settingsPath} = {
    json.enabledMcpjsonServers = lib.attrNames config.claude.code.mcpServers;
    copyMode = "copy";
  };
  files.".mcp.json".copyMode = "copy";

  # moon's task archives (.moon/cache/outputs) are a link into the git common
  # dir, so every worktree shares them. The rest of .moon/cache records the
  # checkout's absolute paths and stays its own.
  enterShell = ''
    # devenv's files, Claude Code's above, made here as well as by devenv's
    # own task: a place's readiness is sluice's equip, which sources this
    # script from `devenv print-dev-env` and runs no task, and the agent
    # started after it reads them as it starts
    # (boomdrives-devenv-declares-its-mcp-servers).
    # Its words go to no output a caller reads the environment from.
    (cd ${lib.escapeShellArg config.devenv.root} && ${config.tasks."devenv:files".exec}) >/dev/null
    if _moon_root="$(git rev-parse --show-toplevel 2>/dev/null)" &&
      _moon_common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
      _moon_cache="$_moon_root/.moon/cache"
      [ -L "$_moon_cache" ] && rm -f "$_moon_cache"
      mkdir -p "$_moon_common/moon-outputs" "$_moon_cache"
      if [ ! -L "$_moon_cache/outputs" ]; then
        rm -rf "$_moon_cache/outputs"
        ln -s "$_moon_common/moon-outputs" "$_moon_cache/outputs"
      fi
      # moon puts $MOON_HOME/bin on every task's PATH too: this repository's,
      # beside proto's, so no moon of the user's runs in a task.
      MOON_HOME="$_moon_common/moon-home"
      export MOON_HOME
    fi
    unset _moon_root _moon_common _moon_cache
    # A sluice run is handed its share of the host's cores (SLUICE_JOBS):
    # cargo builds and runs tests with that many, so the runs the host's
    # bound lets go at once share its cores rather than each taking them
    # all. A session's own shell, with no SLUICE_JOBS, keeps every core.
    if [ -n "''${SLUICE_JOBS:-}" ]; then
      CARGO_BUILD_JOBS="$SLUICE_JOBS"
      RUST_TEST_THREADS="$SLUICE_JOBS"
      export CARGO_BUILD_JOBS RUST_TEST_THREADS
    fi
    # In a session's own shell rustc runs under sccache, whose server and
    # cache are the user's, under their home, so the agents' worktrees on
    # one host reuse each other's compiled crates ($RUSTC_WRAPPER
    # --show-stats). A run sluice starts, told by the SLUICE_CHECKOUT it
    # sets, runs rustc unwrapped, and so does CI, told by the CI its
    # runner sets: its cache starts empty, and its gate builds as
    # `sluice exec`'s does.
    if [ -z "''${SLUICE_CHECKOUT:-}" ] && [ -z "''${CI:-}" ]; then
      RUSTC_WRAPPER="${pkgs.sccache}/bin/sccache"
      export RUSTC_WRAPPER
    fi
    # Only activates: sluice sources this inside its executor, where
    # nothing may be installed.
    ${activate}
  '';

  # The versions .prototools lists, installed on entering the shell, before
  # enterShell activates them and before devenv's own treefmt run formats
  # with the pinned rustfmt. Rust is rustup's first, with the components
  # rust-toolchain.toml names: proto's own install of it leaves them out,
  # and on a host new to the pin it races the install rustup's proxies
  # start under that file, leaving a toolchain with no librustc_driver.
  # proto then finds it installed. A task, not part of enterShell: the
  # script `devenv print-dev-env` prints holds enterShell and none of the
  # tasks, so a check run sourcing it never installs.
  tasks."flume:proto:install" = {
    exec = ''
      cd "$(${lib.getExe pkgs.git} rev-parse --show-toplevel)"
      ${pkgs.rustup}/bin/rustup toolchain install
      ${protoHome}
      ${proto}/bin/proto install --config-mode upwards
    '';
    before = [
      "devenv:enterShell"
      "devenv:treefmt:run"
    ];
  };

  treefmt.enable = true;
  treefmt.config = {
    imports = [ ./treefmt.nix ];
    projectRootFile = "devenv.nix";
  };

  scripts.prose = {
    description = "Vale over the site's pages and the README, for their writers (.vale.ini)";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)"
      vale site/src/content/docs README.md "$@"
    '';
  };
  scripts.site-build = {
    description = "The site, built into site/dist: moon run site:build";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)"
      moon run site:build "$@" </dev/null
    '';
  };
  scripts.lint = {
    description = "The lint gate: cargo clippy -D warnings";
    exec = ''exec ${lint}/bin/lint "$@"'';
  };
  scripts.disk = {
    description = "What target/ and the disk have grown to";
    exec = ''exec ${disk}/bin/disk "$@"'';
  };
  scripts.site-shots = {
    description = "Screenshots of the built site at phone and desktop widths, in both themes";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)/site"
      bun scripts/shots.mjs "$@"
    '';
  };
  # The floor under every commit, installed into the common hooks directory
  # on `devenv shell`. convco refuses a message that is not a conventional
  # commit (.versionrc), but one `git revert` wrote (conventional above);
  # treefmt formats what is staged; clippy fails a warning when a Rust file
  # or the cargo manifests change.
  git-hooks.hooks = {
    convco = {
      enable = true;
      entry = lib.mkForce (lib.getExe conventional);
    };
    treefmt.enable = true;
    clippy-gate = {
      enable = true;
      name = "clippy (-D warnings)";
      entry = "${lint}/bin/lint";
      files = "\\.rs$|Cargo\\.(toml|lock)$";
      pass_filenames = false;
    };
  };

  # The shims above, in place of devenv's own install.
  tasks."devenv:git-hooks:install".exec = lib.mkForce ''
    set -euo pipefail
    hooks="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-path hooks)"
    mkdir -p "$hooks"
    ${lib.concatMapStrings (type: ''
      cmp -s ${hookShims}/${type} "$hooks/${type}" || install -m 755 ${hookShims}/${type} "$hooks/${type}"
    '') hookTypes}
  '';
}
