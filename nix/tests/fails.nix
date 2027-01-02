# Evaluations that fail, each read by its words in nix/tests/scripts.sh,
# since a failure's message cannot be read by the evaluation it ends: a
# mistyped declared key, a selector's mistyped key, a telemetry collector
# off the host's loopback, a
# root of the host's clones under no home, a root of the host's main
# checkouts under no home, a set's version and a set's tool's version
# that flume does not read, a path where the file takes a
# string, and the package of a system the
# flake gives none for; and a source with no `kinds_dir`, one whose
# `kinds_dir` is under no home and one with a path value, each rendering
# its file.
let
  t = import ./lib.nix { paths = builtins.fromJSON (builtins.getEnv "FLUME_FLAKE_INPUTS"); };
  inherit (t) lib;
  toml = import ../modules/toml.nix { inherit lib; };
  linux = t.inputs.nixpkgs.legacyPackages.x86_64-linux;

  # options.nix enabled with `settings` and `sources` under `pkgs`.
  evaluate =
    pkgs: settings: sources:
    (lib.evalModules {
      modules = [
        (import ../modules/options.nix { inherit (t.outputs) packages; })
        {
          options.assertions = lib.mkOption {
            type = lib.types.listOf lib.types.unspecified;
            default = [ ];
          };
        }
        {
          _module.args = { inherit pkgs; };
          services.flume = {
            enable = true;
            inherit settings sources;
          };
        }
      ];
    }).config.services.flume;
  evaluated = pkgs: settings: evaluate pkgs settings { };
  text = settings: toml.text (evaluated linux settings).settings;
  # The file of the source acme, given `acme`.
  sourceText =
    acme: toml.render "services.flume.sources.acme" (evaluate linux { } { inherit acme; }).sources.acme;

  # x86_64-linux's packages, under a system the flake gives none for.
  elsewhere = linux // {
    stdenv = linux.stdenv // {
      hostPlatform = linux.stdenv.hostPlatform // {
        system = "riscv64-linux";
      };
    };
  };
in
{
  mistyped = text { streams.work.max_agents = "five"; };
  timeWithNoUnit = text { host.ends_expire = "48"; };
  selectorMistyped = text {
    selectors = [
      {
        match.kind = 3;
        stream = "work";
      }
    ];
  };
  collectorOffTheLoopback = text { telemetry.collector = "http://otel.example:4318"; };
  clonesUnderNoHome = text { host.clones = "repositories"; };
  mainCheckoutsUnderNoHome = text { host.main_checkouts = "Code"; };
  setVersion = text { set.version = "v0.55.4"; };
  setToolVersion = text {
    set = {
      version = "0.55.4";
      tools.sluice = "latest";
    };
  };
  path = text { kinds.change.agents.programs.scribe.file = ./every-key.nix; };
  unknownSystem = (evaluated elsewhere { }).package.outPath;
  noKindsDir = sourceText { roles = "~/roles.toml"; };
  kindsDirUnderNoHome = sourceText { kinds_dir = "kinds/acme"; };
  sourcePath = sourceText {
    kinds_dir = "/opt/kinds/acme";
    shelf = ./every-key.nix;
  };
}
