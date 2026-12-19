# The NixOS module, nixosModules.flume: flume in the system profile, and
# its managed file, rendered from `settings` at evaluation, linked at
# ~/.config/flume/config.toml for services.flume.user by that user's own
# activation; after it, each source `sources` declares, rendered the same
# way, linked at ~/.config/flume/sources/<source>.toml, and the module's
# link of a source no longer declared removed; any other user's activation
# does nothing. When it installs a package, it declares the user unit
# `flume-host`, which runs that package's `flume host`, flume's resident,
# in that user's own manager alone, started with it and again whenever it
# ends (flumes-one-process-is-its-resident-and-no-other-command-waits-on-the-merge-queue);
# a command reads the new files at once, and the resident at its next
# settle. A step that fails says why and stops nothing else.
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
  # the store.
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

    # flume's resident: one `flume host`, in the manager of
    # services.flume.user alone, kept running. A terminal's server that one
    # of its starts brought up is the terminal's, and outlives the resident,
    # so systemd ends the resident's own process alone. An agent that the
    # host could hold in no scope of its own runs in that server's cgroup,
    # this unit's, so a memory kill of any process in it leaves the
    # resident running (a-memory-kill-ends-only-the-work-it-kills-in).
    systemd.user.services.flume-host = lib.mkIf (cfg.package != null) {
      description = "flume's resident, which keeps watch over the host";
      wantedBy = [ "default.target" ];
      unitConfig.ConditionUser = user;
      # In place of the unit's PATH of its own, made from `path`: the
      # user's own profiles, then the system's, then the user's
      # ~/.local/bin, last, where Claude Code's own installer puts
      # `claude`, so a tool a profile installs comes before anything
      # there. flume's modules own this list, and crew and Boomdrive cite
      # it where they run `claude`
      # (flume-hosts-service-path-ends-with-the-users-local-bin).
      environment.PATH = lib.mkForce (
        lib.concatStringsSep ":" [
          "/etc/profiles/per-user/${user}/bin"
          "%h/.nix-profile/bin"
          "%h/.local/state/nix/profile/bin"
          "/run/wrappers/bin"
          "/run/current-system/sw/bin"
          "/nix/var/nix/profiles/default/bin"
          "%h/.local/bin"
        ]
      );
      serviceConfig = {
        ExecStart = "${lib.getExe' cfg.package "flume"} host";
        Restart = "always";
        RestartSec = 30;
        KillMode = "process";
        OOMPolicy = "continue";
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
