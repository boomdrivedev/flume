#!/bin/sh
# site:install (flumes-site-installs-its-packages-with-no-network): the
# packages bun.lock locks, installed with no network from bun's cache as
# site/packages.nix builds it, which the devenv shell fetches outside the
# gate's sandbox and gives as FLUME_SITE_PACKAGES. The store keeps it
# read-only, and bun copies a folder's mode with it, so a package that holds
# a nested node_modules could not take one: bun reads a writable copy, in a
# scratch folder removed after. It runs no package's install script, as
# packages.nix's build runs none: the build needs none, and workerd's,
# which Wrangler takes for timber's apply, runs a node that the shell does
# not give.
# It reads nothing of the host user's home
# (a-site-installs-its-packages-with-no-network-from-its-lockfile): bun
# names each cache folder by its registry's host where that is not npm's,
# and packages.nix names them as npm's, so a registry that the user's
# ~/.npmrc or ~/.bunfig.toml names, or a variable of the environment,
# would find none of them. bun runs with a home of its own in the scratch
# folder, as packages.nix's build runs it, and with no registry set.
set -eu

if [ -z "${FLUME_SITE_PACKAGES:-}" ]; then
  echo "site: install: FLUME_SITE_PACKAGES is not set: the devenv shell sets it" >&2
  exit 1
fi

scratch=$(mktemp -d "${TMPDIR:-/tmp}/site-install.XXXXXX")
trap 'chmod -R u+w "$scratch" && rm -rf "$scratch"' EXIT
cp -R "$FLUME_SITE_PACKAGES" "$scratch/cache"
chmod -R u+w "$scratch/cache"
mkdir "$scratch/home"
HOME=$scratch/home XDG_CONFIG_HOME=$scratch/home/.config
export HOME XDG_CONFIG_HOME
unset BUN_CONFIG_REGISTRY NPM_CONFIG_REGISTRY npm_config_registry
bun install --frozen-lockfile --offline --ignore-scripts --cache-dir "$scratch/cache"
