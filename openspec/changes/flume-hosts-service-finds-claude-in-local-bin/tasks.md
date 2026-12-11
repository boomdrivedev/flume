# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The reproduction

- [x] 1.1 The case "Enabled on nix-darwin" in `nix/tests/darwin.nix` reads `flume-host`'s whole `PATH`, the list of design 1, `/Users/alice/.local/bin` last. Before 2.1 it fails, naming the `PATH` with no `/Users/alice/.local/bin`. Check: `sluice exec <base> -- moon run nix:test`.
- [x] 1.2 The case "Enabled on NixOS" in `nix/tests/nixos.nix` reads the unit's whole `PATH`, the list of design 1, `%h/.local/bin` last. Before 2.2 it fails the same way. Check: as 1.1.

## 2. The service's PATH

- [ ] 2.1 `nix/modules/darwin.nix` gives `flume-host` the list of design 1, `~/.local/bin` last, and names the claim `flume-hosts-service-path-ends-with-the-users-local-bin`. Check: as 1.1.
- [ ] 2.2 `nix/modules/nixos.nix` gives the unit the list of design 1, `/nix/var/nix/profiles/default/bin` and then `%h/.local/bin` after `/run/current-system/sw/bin`, and names the claim. Check: as 1.1.
- [ ] 2.3 `site/src/content/docs/install.mdx` says that the module runs `flume host` as the user's service, and that the service finds `claude` in `~/.local/bin` after the profiles and the operating system's folders. Check: `sluice exec <base> -- moon run site:build root:format`.
