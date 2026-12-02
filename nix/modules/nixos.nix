# The NixOS module, nixosModules.flume (the change
# flume-publishes-its-own-flake-and-module, design 5, 9 and 10): flume in
# the system profile, and its managed file, rendered from `settings` at
# evaluation (design 7), linked at ~/.config/flume/config.toml for
# services.flume.user by that user's own activation; after it, each source
# `sources` declares, rendered the same way, linked at
# ~/.config/flume/sources/<source>.toml, and the module's link of a source
# no longer declared removed (the change
# flumes-module-writes-the-hosts-sources, design 5 and 7); any other
# user's activation does nothing. Where it installs a package, it
# declares the user unit `flume-host`, which runs that package's `flume
# host`, flume's resident, in that user's own manager alone, started with
# it and again whenever it ends
# (`the-service-manager-starts-each-resident`), and its file says
# `[host] managed`, so a command starts none of its own; a command reads
# the new files at once, and the resident at its next settle. A step that
# fails says why and stops nothing else.
{ packages }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.flume;
  toml = import ./toml.nix { inherit lib; };
  file = pkgs.writeText "flume-config.toml" (toml.text cfg.settings);
  # Each source the host declares, by the order of the sources' names, and
  # its file, rendered under its own option and named as the module's in
  # the store (the change flumes-module-writes-the-hosts-sources, design 3
  # and 5).
  sourceFile =
    name:
    pkgs.writeText "flume-source-${name}.toml" (
      toml.render "services.flume.sources.${name}" cfg.sources.${name}
    );
  sourceArgs = lib.concatMapStrings (
    name: " ${lib.escapeShellArg name} ${lib.escapeShellArg (sourceFile name)}"
  ) (builtins.attrNames cfg.sources);

  inherit (cfg) user;
  account = config.users.users.${user} or null;
in
{
  imports = [ (import ./options.nix { inherit packages; }) ];

  options.services.flume.user = lib.mkOption {
    type = lib.types.str;
    example = "alice";
    description = "The user whose ~/.config/flume/config.toml the module links, a normal or a system user users.users declares.";
  };

  config = lib.mkIf cfg.enable {
    assertions = [
      {
        assertion = account != null && (account.isNormalUser || account.isSystemUser);
        message = "services.flume.user is ${user}, whom users.users.${user} does not declare: declare the user whose ~/.config/flume/config.toml the module links, or name one users.users declares.";
      }
    ];

    environment.systemPackages = lib.optional (cfg.package != null) cfg.package;

    # The service manager keeps the flume host it runs, so a command that
    # finds none refuses naming it and starts none
    # (the-service-manager-starts-each-resident).
    services.flume.settings = lib.mkIf (cfg.package != null) {
      host.managed = lib.mkDefault true;
    };

    # flume's resident (record 0082): one `flume host`, in the manager of
    # services.flume.user alone, kept running. A terminal's server one of
    # its starts brought up is the terminal's, and outlives it (core.13's
    # details), so systemd ends the resident's own process alone.
    systemd.user.services.flume-host = lib.mkIf (cfg.package != null) {
      description = "flume's resident, which keeps watch over the host";
      wantedBy = [ "default.target" ];
      unitConfig.ConditionUser = user;
      # In place of the unit's PATH of its own, made from `path`.
      environment.PATH = lib.mkForce (
        lib.concatStringsSep ":" [
          "/etc/profiles/per-user/${user}/bin"
          "%h/.nix-profile/bin"
          "%h/.local/state/nix/profile/bin"
          "/run/wrappers/bin"
          "/run/current-system/sw/bin"
        ]
      );
      serviceConfig = {
        ExecStart = "${lib.getExe' cfg.package "flume"} host";
        Restart = "always";
        RestartSec = 30;
        KillMode = "process";
      };
    };

    # Run by every user's activation, as that user.
    system.userActivationScripts.flume.text = ''
      if [ "$(id -un)" = ${lib.escapeShellArg user} ]; then
        ${pkgs.runtimeShell} ${./activate.sh} link ${file} || true
        ${pkgs.runtimeShell} ${./activate.sh} sources${sourceArgs} || true
      fi
    '';
  };
}
