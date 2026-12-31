# Taking a commit of another repository's bolt

flume takes weir, Boomdrive's drawing, plugin-openspec and the published
schemas by a commit. While weir's bolt and flume's are both built, flume's
bolt can name a commit of weir's bolt, once that commit is on GitHub.
Sluice lands a bolt by a merge commit, so that very commit is on weir's
`main` once weir's bolt has landed. Nothing is switched back.

weir's bolt lands first, then flume's.

## Move weir

Three files name weir's commit, and move in one commit of flume:

| file | what names it |
|---|---|
| `Cargo.toml` | the `rev` of each `weir-*` crate |
| `Cargo.lock` | the `source` of each package of weir, which cargo writes |
| `nix/packages/git-crates.nix` | the `rev` and the `hash` of each `weir-*` entry |

No single command moves them. From the root, with the new commit in full:

```sh
new=<the commit, forty digits>
old=$(sed -n 's/^weir-words = .*rev = "\([0-9a-f]*\)".*/\1/p' Cargo.toml)
hash_of() { nix flake prefetch --json "github:boomdrivedev/weir/$1" | jq -r .hash; }
old_hash=$(hash_of "$old") new_hash=$(hash_of "$new")
perl -pi -e "s|\Q$old\E|$new|g; s|\Q$old_hash\E|$new_hash|g" Cargo.toml nix/packages/git-crates.nix
devenv shell -- cargo fetch
git grep -n "$old"   # names nothing that still pins weir
```

Then:

- **LiveStore.** Where weir's `Cargo.toml` names another commit of
  `livestore-contrib`, move flume's the same way, so both build one crate.
  `.config/headwater.toml` names the branch that must hold that commit.
- **A crate that came or went.** Give it its entry in
  `nix/packages/git-crates.nix`, or take the entry out. `nix:test` names it.
- **The generated Rust.** Where weir's generator changed, write it again:

  ```sh
  devenv shell -- cargo run --locked -p flume-events --example schema-generated -- --write
  devenv shell -- cargo run --locked -p flume-host-socket --example schema-generated -- --write
  ```

## Move one of the others

Each stands in `devenv.yaml` and `devenv.lock`: change the commit in the
input's `url`, then run `devenv update <input>`. A new set of `schemas`
asks for the generated Rust again, as above.

## Is the commit on main?

```sh
devenv shell -- headwater check
```

It asks GitHub, by your login of `gh`, and gives one line for each pin:
`held` where the branch that `.config/headwater.toml` names holds the
commit, `refused` where it does not. It exits 0 where every pin is held.
On a bolt that holds a commit of another bolt, `refused` is what you
expect; before flume's bolt lands on `main`, every line says `held`.

The same check is the task `root:pins`. It is for `main` alone, never for
a bolt, and its line in `.config/sluice.toml` is still a comment: until it
is on, run the check by hand before a bolt lands.
