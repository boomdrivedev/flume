# What every case reads: flake.nix imported as an attribute set, and its
# outputs called with the lock's inputs and `self` as this tree, as
# flake-compat calls them, and as Boomdrive's nix/tests/lib.nix does.
{ paths }:
let
  inherit ((import ../inputs.nix { inherit paths; })) inputs;
  flake = import ../../flake.nix;
  lock = builtins.fromJSON (builtins.readFile ../../flake.lock);
  outputs = flake.outputs (inputs // { inherit self; });
  # The tree by its path, never copied: the checks write nothing.
  self = outputs // {
    outPath = toString ../..;
    inherit inputs outputs;
    _type = "flake";
  };
in
{
  inherit
    flake
    inputs
    lock
    outputs
    self
    ;
  inherit (inputs.nixpkgs) lib;

  # The systems flume releases, which the flake gives.
  systems = [
    "aarch64-darwin"
    "aarch64-linux"
    "x86_64-linux"
  ];

  # A failure where `holds` is false, as a list of what fails.
  expect = holds: what: if holds then [ ] else [ what ];

  # A nix-darwin system of aarch64-darwin with the flake's module enabled
  # for the primary user alice, at /Users/alice, and the module `given`.
  darwinSystem =
    given:
    inputs.nix-darwin.lib.darwinSystem {
      modules = [
        outputs.darwinModules.default
        {
          nixpkgs.hostPlatform = "aarch64-darwin";
          system.primaryUser = "alice";
          users.users.alice.home = "/Users/alice";
          system.stateVersion = 6;
          services.flume.enable = true;
        }
        given
      ];
    };

  # A NixOS system of x86_64-linux with the flake's module enabled for the
  # normal user alice, beside the normal user bob, and the module `given`.
  nixosSystem =
    given:
    inputs.nixpkgs.lib.nixosSystem {
      modules = [
        outputs.nixosModules.default
        {
          nixpkgs.hostPlatform = "x86_64-linux";
          users.users.alice.isNormalUser = true;
          users.users.bob.isNormalUser = true;
          boot.loader.grub.enable = false;
          fileSystems."/" = {
            device = "/dev/disk/by-label/nixos";
            fsType = "ext4";
          };
          system.stateVersion = "26.11";
          services.flume = {
            enable = true;
            user = "alice";
          };
        }
        given
      ];
    };

  # The sources step's arguments for the sources of nix/tests/sources.nix
  # named in `names`: each name and its file under `pkgs`, rendered as
  # nix/tests/files/sources/<name>.toml.
  sourcesGiven =
    pkgs:
    inputs.nixpkgs.lib.concatMapStrings (
      name:
      " ${name} ${(pkgs.writeText "flume-source-${name}.toml" (builtins.readFile ./files/sources/${name}.toml)).outPath}"
    );

  # A `settings` naming the root of the host's clones alone, under the
  # home, and the file the module renders from it, which each platform's
  # activation links.
  rooted = {
    settings.host.clones = "~/.local/share/boomdrive/repositories";
    text = ''
      # Written by flume's module from services.flume.settings; a change goes there.

      [host]
      clones = "~/.local/share/boomdrive/repositories"
    '';
  };

  # The messages of the assertions a system fails.
  failures =
    evaluated: map (a: a.message) (builtins.filter (a: !a.assertion) evaluated.config.assertions);
}
