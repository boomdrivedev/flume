# Tasks

## 1. The gate requires check-static alone

- [x] 1.1 Tag `root:format`, `nix:format`, `nix:lint`, `nix:typecheck`, `models:typecheck`, `plugin-claude:format`, `plugin-claude:typecheck`, `plugin-herdr:lint`, and `format` and `lint` of each crate `check-static` beside `check-fast` (design 1 and 2). Check: `devenv shell -- moon query tasks --json` lists those twenty-two tasks under `check-static` and no other.
- [x] 1.2 `.config/sluice.toml` requires `"#check-static"` alone of `bolt/*` and `main`, nothing else moving, with a comment that quotes the user's word (design 3). Check: `sluice exec <base> -- moon run root:layers`.
- [x] 1.3 `check-layers.sh` fails where a task named `format`, `lint` or `typecheck` carries no `check-static`, where another task carries it, where it stands with no layer tag, and where a branch of `.config/sluice.toml` requires anything but `"#check-static"` alone; `/.config/sluice.toml` is an input of `root:layers` (design 4). Check: `sluice exec <base> -- moon run root:layers`.
- [x] 1.4 `.moon/workspace.yml`'s comment, CLAUDE.md's table of layers, the README and `openspec/config.yaml`'s context say that the gate requires `check-static` alone and that the layers are run by hand. Check: `sluice exec <base> -- moon run root:format`.
