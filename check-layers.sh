#!/bin/sh
# Every task of every project carries exactly one layer tag, check-fast,
# check-tools or check-live, or none with a comment above it saying why the
# gate cannot run it (.moon/workspace.yml names the layers). A task carries
# check-static, the static layer every gate requires, where it is a
# format, lint, typecheck, schema-generated or fence task, each of which
# runs no test, or a calls task, the count of the calls to a remote under
# load that each gate runs (a-host-fetches-only-for-an-act-even-under-load),
# and else only where the comment above it names
# a-check-that-reads-only-a-changes-declaration-is-in-the-static-layer,
# saying it reads only what a change declares, with no key and no network;
# it keeps its layer's tag beside it; a task carries devenv, the tag of a check-fast
# task that runs a tool or reads a variable only the devenv shell gives,
# and so runs in a host's devenv shell and on no pool, only beside
# check-fast, and is named with its moon.yml where it carries it without;
# and every branch .config/sluice.toml names requires "#check-static" and
# "#check-fast", and no slow layer's tag: each other entry of its
# required list names a task (the user, 2026-12-03; the person,
# 2026-12-18). The projects are those .moon/workspace.yml lists, each
# read from its moon.yml.
set -eu

status=0
count=0
projects=$(awk '
  /^projects:/ { on = 1; next }
  on && /^[^ #]/ { on = 0 }
  on && /^  [A-Za-z0-9_-]+:/ {
    path = $2
    gsub(/["\047]/, "", path)
    print path
  }
' .moon/workspace.yml)
[ -n "$projects" ] || {
  echo "check-layers: .moon/workspace.yml lists no project" >&2
  exit 1
}

for project in $projects; do
  file="$project/moon.yml"
  [ -f "$file" ] || {
    echo "check-layers: $file is missing" >&2
    status=1
    continue
  }
  # One line per task: its name, the number of layer tags it carries, the
  # number of check-static tags, whether a comment stands directly above
  # it, the number of check-fast tags, whether it carries devenv, and
  # whether its comment names the static layer's claim. Each is a number,
  # so no field is empty.
  tasks=$(awk '
    function done() {
      if (name != "") print name, layers + 0, static + 0, commented + 0, fast + 0, devenv + 0, named + 0
      name = ""
    }
    /^tasks:/ { on = 1; next }
    on && /^[^ #]/ { done(); on = 0 }
    !on { next }
    /^  #/ {
      comment = 1
      if (index($0, "a-check-that-reads-only-a-changes-declaration-is-in-the-static-layer")) declared = 1
      next
    }
    /^  [A-Za-z0-9_-]+:/ {
      done()
      name = $1
      sub(/:$/, "", name)
      layers = 0
      static = 0
      fast = 0
      devenv = 0
      commented = comment
      named = declared
      comment = 0
      declared = 0
      next
    }
    /^ *$/ { comment = 0; declared = 0; next }
    /^    tags:/ { intags = 1 }
    /^    [a-z]/ && !/^    tags:/ { intags = 0 }
    intags {
      line = $0
      n = gsub(/check-(fast|tools|live)/, "", line)
      layers += n
      static += gsub(/check-static/, "", line)
      line = $0
      fast += gsub(/check-fast/, "", line)
      if ($0 ~ /(^|[^A-Za-z0-9_-])devenv([^A-Za-z0-9_-]|$)/) devenv = 1
    }
    END { done() }
  ' "$file")
  while read -r name layers static commented fast devenv named; do
    [ -n "$name" ] || continue
    count=$((count + 1))
    case $name in
    format | lint | typecheck | schema-generated | calls | fence)
      if [ "$static" -eq 0 ]; then
        echo "check-layers: $file: $name is a $name task and carries no check-static tag" >&2
        status=1
      fi
      ;;
    *)
      if [ "$static" -gt 0 ] && [ "$named" -eq 0 ]; then
        echo "check-layers: $file: $name carries check-static, is no format, lint, typecheck, schema-generated, calls or fence task, and its comment does not name a-check-that-reads-only-a-changes-declaration-is-in-the-static-layer" >&2
        status=1
      fi
      ;;
    esac
    if [ "$static" -gt 0 ] && [ "$layers" -eq 0 ]; then
      echo "check-layers: $file: $name carries check-static and no layer tag beside it" >&2
      status=1
    fi
    if [ "$devenv" -gt 0 ] && [ "$fast" -eq 0 ]; then
      echo "check-layers: $file: $name carries devenv and no check-fast tag beside it" >&2
      status=1
    fi
    if [ "$layers" -gt 1 ]; then
      echo "check-layers: $file: $name carries $layers layer tags" >&2
      status=1
    elif [ "$layers" -eq 0 ] && [ "$commented" -eq 0 ]; then
      echo "check-layers: $file: $name carries no layer tag and no comment saying why the gate cannot run it" >&2
      status=1
    fi
  done <<EOF
$tasks
EOF
done

# Every branch the policy names requires "#check-static" and
# "#check-fast", and names no other tag: a slow layer, check-tools or
# check-live, stays out of every gate, and a further check is a task by
# name. Each branch's required list is read from its `required =` line
# to the line that closes it.
policy=.config/sluice.toml
lists=$(awk '
  function done() {
    if (branch != "") print branch "\t" (seen ? list : "none")
    branch = ""
  }
  /^\[/ { done(); inlist = 0 }
  /^\[branches\.("[^"]*"|[^."]+)\]$/ {
    branch = $0
    sub(/^\[branches\./, "", branch)
    sub(/\]$/, "", branch)
    list = ""
    seen = 0
  }
  branch != "" && /^required *=/ { inlist = 1; seen = 1 }
  inlist {
    list = list " " $0
    if ($0 ~ /\]/) inlist = 0
  }
  END { done() }
' "$policy")
tab=$(printf '\t')
branches=0
while IFS="$tab" read -r branch list; do
  [ -n "$branch" ] || continue
  branches=$((branches + 1))
  if [ "$list" = none ]; then
    echo "check-layers: $policy: the branch $branch requires nothing, where it requires \"#check-static\" and \"#check-fast\"" >&2
    status=1
    continue
  fi
  entries=$(printf '%s\n' "$list" | grep -o '"[^"]*"' | tr -d '"')
  for tag in '#check-static' '#check-fast'; do
    printf '%s\n' "$entries" | grep -qxF -- "$tag" || {
      echo "check-layers: $policy: the branch $branch does not require \"$tag\"" >&2
      status=1
    }
  done
  for entry in $entries; do
    case $entry in
    '#check-static' | '#check-fast') ;;
    '#'*)
      echo "check-layers: $policy: the branch $branch requires \"$entry\", where no branch requires a tag but #check-static and #check-fast" >&2
      status=1
      ;;
    esac
  done
done <<LISTS
$lists
LISTS
if [ "$branches" -eq 0 ]; then
  echo "check-layers: $policy names no branch" >&2
  status=1
fi

[ "$status" -ne 0 ] || echo "check-layers: $count tasks, each in one layer or saying why it is in none, check-static on each format, lint, typecheck, schema-generated, calls and fence task and on each other that names the static layer's claim, devenv beside check-fast alone; $branches branches, each requiring #check-static and #check-fast and no other tag"
exit "$status"
