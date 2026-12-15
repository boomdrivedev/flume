#!/bin/sh
# shellcheck disable=SC2016 # jq's own $v, read as its filter's text.
# check-release.sh [<root>]: what timber releases of flume, held to the
# spec versioning's requirements "timber's policy declares flume as one
# component", "timber's policy gives flume's bump", "timber's policy
# lists the workflow release as its signer main" and "main reaches the
# last tag of flume's own release job", in the tree at <root>, the
# repository by default (a-version-belongs-to-a-declared-component,
# the-flakes-set-is-each-tool-at-a-release-tag,
# a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it,
# timber-signs-in-a-ci-job-by-its-workflow-identity,
# a-versions-tag-names-the-commit-that-main-landed). It fails with one
# line `release: <file>: <what>` for each finding:
#
# - .config/timber.toml declares no component but flume, which packs no
#   output, has no projection and no build output, and carries the prefix
#   `v`;
# - each input that nix/moon.yml declares for nix:build, the build of
#   flume's package, and the plugins and the marketplace that Boomdrive's
#   set takes at a tag, `plugins/**` and `.claude-plugin/**`, lies under a
#   path of the component;
# - its [version] gives features_always_bump_minor = true and
#   breaking_always_bump_major = false, the bump cliff.toml's [bump] gave;
# - [signers.main] lists the workflow release on refs/heads/main, of the
#   kinds provenance and promotion, [acceptance] requires a provenance
#   claim of main, and <root> holds the workflow file the listing names;
# - HEAD reaches v0.55.0, the last tag of flume's own release job, so
#   timber's first publish counts from it.
#
# The policy is read as JSON by the nix devenv.nix pins, offline and
# read-only against a dummy store, as nix/check.sh reads the flake, with
# a scratch folder for nix's configuration and caches. nix:build's inputs
# are those `moon query tasks --project nix` gives in the repository where
# this script lies; moon's own configuration, the `/.moon/` glob moon adds
# to every task, is no part of flume's package and is skipped. An input
# `/<x>` or `/<x>/**/*` is held by a path `<x>`, for a file, or by a path
# `<d>/**` where <x> is <d> or lies under `<d>/`. The history is <root>'s,
# read by git. jq is devenv's.
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "${1:-$here}" && pwd) || exit 2
policy=.config/timber.toml
tag=v0.55.0
repository=https://github.com/boomdrivedev/flume
signer=$repository/.github/workflows/release.yml@refs/heads/main

found=0
# The finding $1, of the file or the ref $2, said; the check fails.
fail() {
  echo "release: $2: $1" >&2
  found=1
}

scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/flume-release.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
mkdir "$scratch/conf"
unset NIX_CONFIG NIX_PATH
NIX_CONF_DIR="$scratch/conf"
NIX_USER_CONF_FILES="$scratch/conf/nix.conf"
XDG_CACHE_HOME="$scratch/cache"
XDG_CONFIG_HOME="$scratch/config"
XDG_DATA_HOME="$scratch/data"
XDG_STATE_HOME="$scratch/state"
export NIX_CONF_DIR NIX_USER_CONF_FILES XDG_CACHE_HOME XDG_CONFIG_HOME \
  XDG_DATA_HOME XDG_STATE_HOME

# jq's answer of the JSON $1 to the filter $2, with `$v` the text $3.
of() {
  printf '%s' "$1" | jq -r --arg v "${3:-}" "$2"
}

# The policy, as JSON; empty where it cannot be read.
timber=
if [ ! -f "$root/$policy" ]; then
  fail "there is none, so timber would take the whole tree as one component, repository, under its given rule" "$policy"
elif ! timber=$(RELEASE_POLICY="$root/$policy" nix eval --raw --offline --read-only --impure \
  --store 'dummy://?store=/flume-check/store' \
  --extra-experimental-features nix-command \
  --expr 'builtins.toJSON (builtins.fromTOML (builtins.readFile (builtins.getEnv "RELEASE_POLICY")))' \
  2>"$scratch/nix"); then
  fail "could not be read as TOML: $(tr '\n' ' ' <"$scratch/nix")" "$policy"
  timber=
fi

if [ -n "$timber" ]; then
  # The component.
  components=$(of "$timber" '[.component[]?] | length')
  [ "$components" = 1 ] ||
    fail "declares $components components, where it declares flume alone" "$policy"
  name=$(of "$timber" '.component[0].name // "none"')
  [ "$name" = flume ] ||
    fail "its component is named $name, where it is flume" "$policy"
  outputs=$(of "$timber" '.component[0].outputs // [] | join(", ")')
  [ -z "$outputs" ] ||
    fail "the component packs $outputs, where it packs no output: a host takes flume through the flake at its tag" "$policy"
  projections=$(of "$timber" '.component[0].projections // {} | keys | join(", ")')
  [ -z "$projections" ] ||
    fail "the component projects $projections, where it projects nothing" "$policy"
  built=$(of "$timber" '.build.outputs // {} | keys | join(", ")')
  [ -z "$built" ] ||
    fail "[build.outputs] builds $built, where it builds nothing" "$policy"
  prefix=$(of "$timber" '.component[0].prefix // "none"')
  [ "$prefix" = v ] ||
    fail "the component's prefix is $prefix, where it is v, as each of flume's tags has been" "$policy"

  # What a version of flume is made from, each held by a path of the
  # component.
  of "$timber" '.component[0].paths // [] | .[]' >"$scratch/paths"
  if (cd "$here" && moon query tasks --project nix) >"$scratch/tasks" 2>"$scratch/moon"; then
    if [ "$(jq -r '.tasks.nix.build != null' "$scratch/tasks")" != true ]; then
      fail "declares no task build, the build of flume's package" nix/moon.yml
    else
      jq -r '.tasks.nix.build.inputs[] | (.file // .glob // empty)' "$scratch/tasks" >"$scratch/inputs"
    fi
  else
    fail "moon query tasks --project nix failed: $(tr '\n' ' ' <"$scratch/moon")" nix/moon.yml
  fi
  {
    [ -f "$scratch/inputs" ] && sed 's/^/build /' "$scratch/inputs"
    printf 'set %s\n' '/plugins/**/*' '/.claude-plugin/**/*'
  } >"$scratch/made"
  while read -r from input; do
    case $input in
    '!'* | /.moon/*) continue ;;
    esac
    x=${input#/}
    whole=no
    case $x in
    */'**/*')
      x=${x%/\*\*/\*}
      whole=yes
      ;;
    *'*'* | *'?'* | *'['* | *'{'*)
      # Another glob: held where its folder before the first wildcard is.
      x=$(printf '%s\n' "$x" | sed 's/[*?[{].*//; s:/[^/]*$::')
      whole=yes
      ;;
    esac
    held=no
    while read -r path; do
      case $path in
      */'**')
        d=${path%/\*\*}
        case $x in "$d" | "$d"/*) held=yes ;; esac
        ;;
      *) [ "$whole" = no ] && [ "$path" = "$x" ] && held=yes ;;
      esac
      [ "$held" = yes ] && break
    done <"$scratch/paths"
    [ "$held" = yes ] && continue
    if [ "$from" = build ]; then
      echo "release: $policy: nix:build reads $input, which no path of the component holds"
    else
      shown=${input#/}
      echo "release: $policy: Boomdrive's set takes ${shown%/\*} at a tag, which no path of the component holds"
    fi
  done <"$scratch/made" >"$scratch/unheld"
  if [ -s "$scratch/unheld" ]; then
    cat "$scratch/unheld" >&2
    found=1
  fi

  # The bump.
  for want in features_always_bump_minor=true breaking_always_bump_major=false; do
    key=${want%=*}
    given=$(of "$timber" '.version // {} | if has($v) then .[$v] | tojson else "nothing" end' "$key")
    [ "$given" = "${want#*=}" ] ||
      fail "[version] gives $key = $given, where it gives ${want#*=}, the bump cliff.toml's [bump] gave" "$policy"
  done

  # The signer main, the workflow release on main, and the acceptance.
  listing=$(of "$timber" '.signers.main.workflow // "nothing"')
  [ "$listing" = "$signer" ] ||
    fail "[signers.main] lists $listing, where it lists the workflow release on main, $signer" "$policy"
  for kind in provenance promotion; do
    [ "$(of "$timber" '.signers.main.kinds // [] | any(.[]; . == $v)' "$kind")" = true ] ||
      fail "[signers.main]'s kinds leave out $kind" "$policy"
  done
  [ "$(of "$timber" '[.acceptance.require[]? | select(.kind == "provenance" and any((.signers // [])[]; . == "main"))] | length > 0')" = true ] ||
    fail "[acceptance] requires no provenance of main" "$policy"
  case $listing in
  "$repository"/*@*)
    workflow=${listing#"$repository"/}
    workflow=${workflow%@*}
    [ -f "$root/$workflow" ] ||
      fail "there is none, where [signers.main] in $policy lists it" "$workflow"
    ;;
  esac
fi

# The history.
if ! git -C "$root" rev-parse -q --verify "refs/tags/$tag^{commit}" >/dev/null 2>&1; then
  fail "the checkout holds no tag $tag, the last of flume's own release job, which timber's first publish counts from" HEAD
elif ! git -C "$root" merge-base --is-ancestor "refs/tags/$tag^{commit}" HEAD 2>/dev/null; then
  fail "does not reach $tag, the last tag of flume's own release job, so timber's first publish would count from an older tag" HEAD
fi

[ "$found" -eq 0 ] || exit 1
echo "release: $policy declares flume as one component of no output, whose paths hold each input of nix:build, the plugins and the marketplace, with flume's bump and the workflow release as its signer main, and HEAD reaches $tag"
