# The module on NixOS: the module evaluated in a system of x86_64-linux
# whose normal users are alice, the module's, and bob, its system profile
# and its user activation read, and the module imported twice. The user
# activation runs the sources step after the link, with each source of
# nix/tests/sources.nix and its file, or with none, and links the file
# rendered from `settings`, the root of the host's clones in it where set.
t:
let
  inherit (t) lib;
  set = t.outputs.packages.x86_64-linux;

  base = t.nixosSystem { };
  cloned = t.nixosSystem { services.flume.settings = t.rooted.settings; };
  sourced = t.nixosSystem { services.flume.sources = import ./sources.nix; };
  none = t.nixosSystem { services.flume.package = null; };
  noUser = t.nixosSystem { services.flume.user = lib.mkForce "carol"; };
  twice = t.nixosSystem { imports = [ { imports = [ t.outputs.nixosModules.flume ]; } ]; };

  profileOf = evaluated: map (p: p.outPath) evaluated.config.environment.systemPackages;
  flumes =
    evaluated:
    builtins.filter (p: (p.pname or null) == "flume") evaluated.config.environment.systemPackages;

  # Compared as text: a regular expression may not hold a store path.
  activationOf =
    evaluated: builtins.unsafeDiscardStringContext evaluated.config.system.userActivationScripts.script;
  # alice's alone: the link with the file rendered as `text`, then the
  # sources step with `sources`, each source's name and its file rendered
  # from it, and nothing for any other user.
  link =
    text: sources: evaluated:
    builtins.unsafeDiscardStringContext ''
      if [ "$(id -un)" = alice ]; then
        ${evaluated.pkgs.runtimeShell} ${../modules/activate.sh} link ${(evaluated.pkgs.writeText "flume-config.toml" text).outPath} || true
        ${evaluated.pkgs.runtimeShell} ${../modules/activate.sh} sources${t.sourcesGiven evaluated.pkgs sources} || true
      fi
    '';
  runsWith =
    text: sources: evaluated:
    t.expect (lib.hasInfix (link text sources evaluated) (activationOf evaluated))
      "the user activation runs no ${
        builtins.toJSON (link text sources evaluated)
      }: ${builtins.toJSON (activationOf evaluated)}";
  # The file rendered from the default settings.
  runs = runsWith (builtins.readFile ./files/empty.toml);
  links = runs [ ];

  # Every systemd unit NixOS declares, the system's and the users', by its
  # name.
  units =
    evaluated:
    let
      inherit (evaluated.config) systemd;
    in
    builtins.attrNames systemd.services
    ++ builtins.attrNames systemd.user.services
    ++ builtins.attrNames systemd.timers
    ++ builtins.attrNames systemd.user.timers;
  says = evaluated: words: lib.hasInfix words (toString (t.failures evaluated));
  # flume's resident's user unit.
  unit = base.config.systemd.user.services.flume-host;
  # alice's profiles, then the system's folders, then her ~/.local/bin,
  # where Claude Code's own installer puts `claude`, each under systemd's
  # %h for her home (flume-hosts-service-path-ends-with-the-users-local-bin).
  path = lib.concatStringsSep ":" [
    "/etc/profiles/per-user/alice/bin"
    "%h/.nix-profile/bin"
    "%h/.local/state/nix/profile/bin"
    "/run/wrappers/bin"
    "/run/current-system/sw/bin"
    "/nix/var/nix/profiles/default/bin"
    "%h/.local/bin"
  ];
in
{
  "Enabled on NixOS" =
    t.expect (t.failures base == [ ]) "the system fails: ${toString (t.failures base)}"
    ++ t.expect (builtins.elem set.flume.outPath (profileOf base)) "the system profile holds not the flake's x86_64-linux flume"
    ++ links base
    ++
      t.expect (builtins.filter (lib.hasInfix "flume") (units base) == [ "flume-host" ])
        "the units declared for flume are not flume-host alone: ${toString (builtins.filter (lib.hasInfix "flume") (units base))}"
    ++ t.expect (builtins.elem "flume-host" (builtins.attrNames base.config.systemd.user.services)) "flume-host is no user unit"
    ++ t.expect (
      unit.serviceConfig.ExecStart == "${set.flume}/bin/flume host"
    ) "flume-host runs no flake's flume host: ${unit.serviceConfig.ExecStart}"
    ++ t.expect (unit.unitConfig.ConditionUser == "alice") "flume-host runs for others than alice"
    ++ t.expect (unit.serviceConfig.Restart == "always") "flume-host is not kept running"
    ++ t.expect (builtins.elem "default.target" unit.wantedBy) "flume-host is not started with alice's manager"
    ++
      t.expect (unit.environment.PATH == path)
        "flume-host's PATH is not alice's profiles, the system's folders, then her ~/.local/bin: ${unit.environment.PATH}";

  # A memory kill of a process in flume-host's cgroup, an agent's the host
  # held in no scope among them, leaves flume host running, and systemd
  # still ends its own process alone
  # (a-memory-kill-ends-only-the-work-it-kills-in).
  "A memory kill in flume host's cgroup on NixOS" =
    t.expect ((unit.serviceConfig.OOMPolicy or null) == "continue")
      "flume-host stops at a memory kill in its cgroup: OOMPolicy ${
        unit.serviceConfig.OOMPolicy or "unset"
      }"
    ++ t.expect (
      unit.serviceConfig.KillMode == "process"
    ) "flume-host ends more than its own process: KillMode ${unit.serviceConfig.KillMode}";

  "Sources on NixOS" =
    t.expect (t.failures sourced == [ ]) "the system fails: ${toString (t.failures sourced)}"
    ++ runs [
      "acme"
      "tools"
    ] sourced;

  "The root of the host's clones on NixOS" =
    t.expect (t.failures cloned == [ ]) "the system fails: ${toString (t.failures cloned)}"
    ++ runsWith t.rooted.text [ ] cloned;

  "No package on NixOS" =
    t.expect (t.failures none == [ ]) "the system fails: ${toString (t.failures none)}"
    ++ t.expect (flumes none == [ ]) "the system profile holds a flume from the module"
    ++ t.expect (
      !lib.any (lib.hasInfix "flume") (units none)
    ) "a unit is declared for flume with no package: ${toString (units none)}"
    ++ links none;

  "No such user on NixOS" =
    t.expect (t.failures noUser != [ ]) "the module evaluates for a user users.users does not declare"
    ++
      lib.concatMap
        (
          words: t.expect (says noUser words) "the failure names no ${words}: ${toString (t.failures noUser)}"
        )
        [
          "services.flume.user"
          "users.users.carol"
        ];

  "The module imported twice on NixOS" =
    let
      evaluates = (builtins.tryEval twice.config.system.build.toplevel.drvPath).success;
      declared = builtins.length twice.options.services.flume.enable.declarations;
    in
    t.expect evaluates "a system importing the module twice does not evaluate"
    ++ lib.optionals evaluates (
      t.expect (declared == 1) "services.flume.enable is declared ${toString declared} times"
    );
}
