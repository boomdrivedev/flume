#!/bin/sh
# Every task of every project carries exactly one layer tag, check-fast,
# check-tools or check-live, or none with a comment above it saying why the
# gate cannot run it (.moon/workspace.yml names the layers). A task carries
# check-static, the gate's tag, exactly where it is a format, lint,
# typecheck, schema-generated or fence task, each of which runs no test, or
# a calls task, the count of the calls to a remote under load that each
# gate runs (a-host-fetches-only-for-an-act-even-under-load), and keeps its
# layer's tag beside it; and every branch .config/sluice.toml names
# requires "#check-static" alone (the user, 2026-12-03). The projects are
# those .moon/workspace.yml lists, each read from its moon.yml.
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
  # number of check-static tags, and whether a comment stands directly
  # above it.
  tasks=$(awk '
    function done() {
      if (name != "") print name, layers, static, commented
      name = ""
    }
    /^tasks:/ { on = 1; next }
    on && /^[^ #]/ { done(); on = 0 }
    !on { next }
    /^  #/ { comment = 1; next }
    /^  [A-Za-z0-9_-]+:/ {
      done()
      name = $1
      sub(/:$/, "", name)
      layers = 0
      static = 0
      commented = comment
      comment = 0
      next
    }
    /^ *$/ { comment = 0; next }
    /^    tags:/ { intags = 1 }
    /^    [a-z]/ && !/^    tags:/ { intags = 0 }
    intags {
      line = $0
      n = gsub(/check-(fast|tools|live)/, "", line)
      layers += n
      static += gsub(/check-static/, "", line)
    }
    END { done() }
  ' "$file")
  while read -r name layers static commented; do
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
      if [ "$static" -gt 0 ]; then
        echo "check-layers: $file: $name carries check-static and is no format, lint, typecheck, schema-generated, calls or fence task" >&2
        status=1
      fi
      ;;
    esac
    if [ "$static" -gt 0 ] && [ "$layers" -eq 0 ]; then
      echo "check-layers: $file: $name carries check-static and no layer tag beside it" >&2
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

# Every branch the policy names requires "#check-static" alone, its
# required list on one line.
policy=.config/sluice.toml
branches=$(grep -Ec '^\[branches\.("[^"]*"|[^."]+)\]$' "$policy" || true)
static_required=$(grep -c '^required = \["#check-static"\]$' "$policy" || true)
required=$(grep -c '^required *=' "$policy" || true)
if [ "$branches" -eq 0 ]; then
  echo "check-layers: $policy names no branch" >&2
  status=1
elif [ "$required" -ne "$branches" ] || [ "$static_required" -ne "$branches" ]; then
  echo "check-layers: $policy: each of its $branches branches must require [\"#check-static\"] alone; $static_required of its $required required lists do" >&2
  status=1
fi

[ "$status" -ne 0 ] || echo "check-layers: $count tasks, each in one layer or saying why it is in none, check-static on each format, lint, typecheck, schema-generated, calls and fence task alone; $branches branches, each requiring #check-static alone"
exit "$status"
