{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

let
  # nixpkgs trails proto by minor versions or more, so this takes its release
  # build: the static musl one on Linux, which needs no patched loader.
  # nix:test holds the version to .moon/toolchains.yml's.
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

  # In the git common dir, so every worktree shares one proto home.
  protoHome = ''
    PROTO_HOME="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-common-dir)/proto"
    export PROTO_HOME
  '';
  # proto's bun puts ~/.bun/bin on PATH, whose global packages would shadow the
  # pinned tools, so it is dropped again.
  activate = ''
    ${protoHome}
    eval "$(${proto}/bin/proto activate bash --export --no-bin --config-mode upwards 2>/dev/null)"
    PATH="$(printf '%s' "$PATH" | tr ':' '\n' | grep -Fvx "''${BUN_INSTALL:-$HOME/.bun}/bin" | paste -sd: -)"
    export PATH
  '';

  # To bump: the version, and the four hashes from the release's checksums file.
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

  # nixpkgs holds no Allium. To bump: the version, and the four hashes from the
  # release's assets' digests.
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
  # To bump: the version, the four checksums from the release's
  # manifest.zst.json, each fragment the check-tools tests name read again, and
  # the engine types it writes copied (plugins/claude).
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

  # The Codex that the check-tools tests read, for them alone. To bump: the
  # version and the four checksums of the release's .zst files.
  codexVersion = "0.179.0";
  codexAssets = {
    aarch64-darwin = {
      target = "aarch64-apple-darwin";
      sha256 = "11189a6281f11f5968cccdab91c5afa8a8458003c965ba84b5655d8598eba2df";
    };
    x86_64-darwin = {
      target = "x86_64-apple-darwin";
      sha256 = "a0e5dc61d25a7180a9413f9105053326894c99786aee17f8cb81939ab08dbe77";
    };
    aarch64-linux = {
      target = "aarch64-unknown-linux-musl";
      sha256 = "6ee653e0839d62a12f6ac2697b85a12b588be8df727f18bf3735db428806ae19";
    };
    x86_64-linux = {
      target = "x86_64-unknown-linux-musl";
      sha256 = "41ab5ebc88aabcbb53c854431142fbff32feb89a575f8a4a69699ed516a6fb6e";
    };
  };
  codexAsset = codexAssets.${pkgs.stdenv.hostPlatform.system};
  codex = pkgs.stdenvNoCC.mkDerivation {
    pname = "codex";
    version = codexVersion;
    src = pkgs.fetchurl {
      url = "https://github.com/openai/codex/releases/download/rust-v${codexVersion}/codex-${codexAsset.target}.zst";
      inherit (codexAsset) sha256;
    };
    dontUnpack = true;
    dontStrip = true;
    nativeBuildInputs = [ pkgs.zstd ];
    installPhase = ''
      mkdir -p $out/bin
      unzstd -q $src -o $out/bin/codex
      chmod 755 $out/bin/codex
    '';
  };

  # nixpkgs' builds, as devenv.lock gives them, are asserted to be the versions
  # named here, so a lock that moves one fails to evaluate.
  typescriptVersion = "7.0.2";
  typescript =
    assert lib.assertMsg (pkgs.typescript.version == typescriptVersion)
      "devenv.lock's nixpkgs gives TypeScript ${pkgs.typescript.version}, devenv.nix pins ${typescriptVersion}";
    pkgs.typescript;

  nixVersion = "2.34.8";
  nixfmtVersion = "1.5.0";
  statixVersion = "0.5.8-unstable-2026-07-17";
  deadnixVersion = "1.3.2";

  gitCliffVersion = "2.14.1";

  cargoDenyVersion = "0.20.2";

  astGrepVersion = "0.45.1";

  # headwater asks GitHub through it.
  ghVersion = "2.100.0";

  flakeInputs = import ./nix/inputs.nix { };

  sitePackages = import ./site/packages.nix { inherit pkgs lib; };

  # To bump: the version, each hash from the mismatch the build reports, then
  # .claude/'s skills and commands, by `openspec init --tools claude --profile
  # custom` with the ten workflows propose, explore, new, continue, apply, ff,
  # sync, archive, bulk-archive and verify.
  openspecVersion = "1.14.3";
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

  # To bump: the version, and the four checksums from the release's assets.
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

  # null on a platform Rex's flake does not package, where the Rex tests fail
  # naming it.
  rex = inputs.rex.packages.${pkgs.stdenv.hostPlatform.system}.rex or null;

  # To bump: the version, and the three checksums from the release's assets.
  # flume needs 0.129.0 or later, the first whose host answers `refresh`.
  # sluice publishes no x86_64-darwin build.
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
    # The release's libiconv is a store path of the machine that built it.
    postFixup = lib.optionalString pkgs.stdenv.hostPlatform.isDarwin ''
      for bin in $out/bin/*; do
        for lib in $(otool -L "$bin" | awk '/\/nix\/store\/.*libiconv/ { print $1 }'); do
          install_name_tool -change "$lib" ${pkgs.libiconv}/lib/libiconv.2.dylib "$bin"
        done
      done
    '';
  };

  # To bump: the version, and the three checksums from the release's assets.
  # The claims profile refuses a boom older than 0.38.0, and reads its version
  # from the boom.version beside it, which the release's archive leaves to the
  # package. boom publishes no x86_64-darwin build.
  boomVersion = "0.51.0";
  boomHashes = {
    aarch64-darwin = "7637d88b258fda4683ff4d12c18e3a0199b887998d74c0b0375f3ffe9a8beb1a";
    aarch64-linux = "1a1d57d17f6fdbecbcf36be0d24f254129cec2daf7476ebc4e4c75b091beed55";
    x86_64-linux = "1e9b9271b189c1f1620fa3fa3055f44193c84f5a154be9f35c5b19954bab0c78";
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
      echo "${boomVersion}" > $out/bin/boom.version
      runHook postInstall
    '';
  };

  # root:pins runs it. To bump: the version, and the three checksums from the
  # release's assets. headwater publishes no x86_64-darwin build.
  headwaterVersion = "0.11.0";
  headwaterHashes = {
    aarch64-darwin = "84e7261fa4f436988530cd29ff565b703efb2f394776a6910438fece4cf00691";
    aarch64-linux = "2457bfc6d7410a4a4873b2706be9294bbd8706afc0a9fea55db23c4ab0ed68f0";
    x86_64-linux = "4b003c51f5e0bda017c96a4fe7ca0ce30bae98583341ace8b14fd9b26ef5b5f5";
  };
  headwaterSystem = pkgs.stdenv.hostPlatform.system;
  headwater = pkgs.stdenv.mkDerivation {
    pname = "headwater";
    version = headwaterVersion;
    src = pkgs.fetchurl {
      url = "https://github.com/boomdrivedev/headwater/releases/download/v${headwaterVersion}/headwater-${headwaterSystem}.tar.gz";
      sha256 =
        headwaterHashes.${headwaterSystem}
          or (throw "headwater ${headwaterVersion}: no release build for ${headwaterSystem}");
    };
    sourceRoot = ".";
    dontStrip = true;
    installPhase = "install -Dm755 -t $out/bin headwater";
  };

in
{
  imports = [ "${inputs.boomdrive}/nix/devenv/structure.nix" ];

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
    (
      assert lib.assertMsg (
        pkgs.gh.version == ghVersion
      ) "devenv.lock's nixpkgs gives gh ${pkgs.gh.version}, devenv.nix pins ${ghVersion}";
      pkgs.gh
    )
    proto
    vale
    allium
    claude
    codex
    typescript
    openspec
    inputs.plugin-openspec.packages.${pkgs.stdenv.hostPlatform.system}.check-openspec
    herdr
    sluice
    boom
    headwater
    pkgs.bun
    pkgs.playwright-test
  ]
  ++ import ./nix/packages/native-build-inputs.nix { inherit (pkgs) rustPlatform; }
  ++ lib.optional (rex != null) rex;

  # Fetched by the shell, outside the gate's sandbox, which has no network.
  env.FLUME_FLAKE_INPUTS = builtins.toJSON flakeInputs.paths;

  # Fetched by the shell too, for site:install.
  env.FLUME_SITE_PACKAGES = "${sitePackages}";

  env.PLAYWRIGHT_BROWSERS_PATH = "${pkgs.playwright-driver.browsers-chromium}";

  # moon's and proto's maker is titon now, and ghcr.io/moonrepo gives their plugins to nobody; each line goes once this repository pins a release of its tool that asks titon by itself.
  env.MOON_BUILTIN_REGISTRY_NAMESPACE = "titon";
  env.PROTO_BUILTIN_REGISTRY_NAMESPACE = "titon";

  # A drive's store is its stores/flume/, the computer's own its
  # stores/flume-host-store/ and flume host's socket its
  # sockets/flume-host/, which events:schema-generated and
  # host-socket:schema-generated read.
  env.FLUME_PUBLISHED_SCHEMAS = "${inputs.schemas}";

  # Naming a server replaces devenv's default list, so devenv's own is named.
  # DeepWiki and Context7 give the docs of the terminals in CLAUDE.md's
  # Terminals section. Each server is hosted and needs no sign-in.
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
  };
  # Copies, never links: Claude Code watches a settings file by its real path,
  # and a link has it watch the whole store.
  files.${config.claude.code.settingsPath} = {
    json.enabledMcpjsonServers = lib.attrNames config.claude.code.mcpServers;
    copyMode = "copy";
  };
  files.".mcp.json".copyMode = "copy";

  enterShell = ''
    # A place's readiness sources this script and runs no devenv task, so
    # devenv's files are written here too, silently, since the caller reads the
    # environment from the output.
    (cd ${lib.escapeShellArg config.devenv.root} && ${config.tasks."devenv:files".exec}) >/dev/null
    # moon's task archives are shared by every worktree; the rest of .moon/cache
    # records the checkout's absolute paths and stays its own.
    if _moon_root="$(git rev-parse --show-toplevel 2>/dev/null)" &&
      _moon_common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
      _moon_cache="$_moon_root/.moon/cache"
      [ -L "$_moon_cache" ] && rm -f "$_moon_cache"
      mkdir -p "$_moon_common/moon-outputs" "$_moon_cache"
      if [ ! -L "$_moon_cache/outputs" ]; then
        rm -rf "$_moon_cache/outputs"
        ln -s "$_moon_common/moon-outputs" "$_moon_cache/outputs"
      fi
      # moon puts $MOON_HOME/bin on every task's PATH: this repository's, so no
      # moon of the user's runs in a task.
      MOON_HOME="$_moon_common/moon-home"
      export MOON_HOME
    fi
    unset _moon_root _moon_common _moon_cache
    # A sluice run keeps to its share of the host's cores.
    if [ -n "''${SLUICE_JOBS:-}" ]; then
      CARGO_BUILD_JOBS="$SLUICE_JOBS"
      RUST_TEST_THREADS="$SLUICE_JOBS"
      export CARGO_BUILD_JOBS RUST_TEST_THREADS
    fi
    # Only a session's own shell runs rustc under sccache; a gate's run and CI
    # build unwrapped.
    if [ -z "''${SLUICE_CHECKOUT:-}" ] && [ -z "''${CI:-}" ]; then
      RUSTC_WRAPPER="${pkgs.sccache}/bin/sccache"
      export RUSTC_WRAPPER
    fi
    # Only activates: sluice sources this where nothing may be installed.
    ${activate}
  '';

  # rustup installs Rust first, with rust-toolchain.toml's components: proto's
  # own install leaves them out, and races the one rustup's proxies start.
  # A task, not enterShell, so a check run that sources enterShell installs
  # nothing.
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
  scripts.site-shots = {
    description = "Screenshots of the built site at phone and desktop widths, in both themes";
    exec = ''
      set -euo pipefail
      cd "$(git rev-parse --show-toplevel)/site"
      bun scripts/shots.mjs "$@"
    '';
  };
}
