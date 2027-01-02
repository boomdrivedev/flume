#!/usr/bin/env bash
# hooks.sh <flume>: the plugin's hooks, each run by the built binary
# <flume>, which flume's own tests give it
# (crates/flume/tests/profiles/hooks_claude.rs), as Claude Code 2.1.322
# runs it: `flume hook <event>` with the hook's input on standard input
# (fixtures/, as that release handed them to a hook) and the agent's
# environment, over a fixture transcript and a scratch state directory.
# No Claude Code runs: this script's own shell stands in for the program
# a hook runs under, a scratch `claude` on the hooks' PATH naming it. Nothing
# of the user's state, configuration or git is read or written.

set -u

here=$(cd "$(dirname "$0")" && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
fixtures=$here/fixtures

flume=${1:?usage: hooks.sh <flume>}

scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/flume-plugin.XXXXXX")
residents=()
# Each resident the script started ends with it, then its scratch goes.
end() {
  local pid
  for pid in "${residents[@]}"; do
    kill "$pid" 2>/dev/null
    wait "$pid" 2>/dev/null
  done
  rm -rf "$scratch"
}
trap end EXIT
scratch=$(cd "$scratch" && pwd -P)

# Nothing of the caller's flume, terminal or Claude Code session, and git
# with no configuration but the scratch's and the fence of the tests' git,
# which reaches no remote but the scratch's (tests/git-fence.sh,
# a-host-fetches-only-for-an-act-even-under-load).
for name in $(env | grep -Eo '^(FLUME_|HERDR_|REX_|CLAUDE)[A-Za-z0-9_]*=' | tr -d =); do
  unset "$name"
done
export XDG_STATE_HOME=$scratch/state XDG_CONFIG_HOME=$scratch/config \
  XDG_DATA_HOME=$scratch/data HOME=$scratch/home FLUME_USER_SCRATCH=$scratch/resident
sh "$root/tests/git-fence.sh" "$scratch" >"$scratch/gitconfig"
unset GIT_ALLOW_PROTOCOL
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=$scratch/gitconfig GIT_TERMINAL_PROMPT=0 \
  GIT_AUTHOR_NAME="flume tests" GIT_AUTHOR_EMAIL=tests@flume.invalid \
  GIT_COMMITTER_NAME="flume tests" GIT_COMMITTER_EMAIL=tests@flume.invalid
mkdir -p "$HOME" "$XDG_STATE_HOME" "$XDG_CONFIG_HOME" "$XDG_DATA_HOME"

failures=0
fail() {
  echo "FAIL: $*" >&2
  failures=$((failures + 1))
}

# The hook for event $1 with the fixture $2, the transcript ($transcript,
# else the scratch's own) and the place filled in, in the environment the
# rest of the words set.
hook() {
  local event=$1 fixture=$2
  shift 2
  sed -e "s#__TRANSCRIPT__#${transcript:-$scratch/transcript.jsonl}#" -e "s#__CWD__#${place:-$scratch}#" \
    "$fixtures/$fixture" | env "$@" "$flume" hook "$event"
}

# Every file under flume's state directory, with its digest.
state() {
  (cd "$XDG_STATE_HOME" && find . -type f -exec shasum {} + | sort)
}

cp "$fixtures/transcript.jsonl" "$scratch/transcript.jsonl"

# The hook's parent is this script's shell, so the program a start's record
# names, `claude`, is found on the hooks' PATH as that shell
# (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
mkdir -p "$scratch/bin"
ln -s "$BASH" "$scratch/bin/claude"
hookpath=$scratch/bin:$PATH

# A repository bound to git-worktree alone, and a place launched in it
# under the printed command, its agent Claude Code.
repo=$scratch/repository
git init --quiet -b main "$repo"
mkdir -p "$repo/.config"
printf '[profiles]\nplace = "git-worktree"\n' >"$repo/.config/flume.toml"
git -C "$repo" add -A
git -C "$repo" commit --quiet -m "the binding"
# The host's resident for the state folder $XDG_STATE_HOME names, as its
# service manager runs it, which answers status, started before the
# first command that acts, since each reaches it first; read once its
# first settle has ended, so it writes nothing after.
resident() {
  local log
  log=$scratch/host-${#residents[@]}.log
  "$flume" host --every 1h 2>"$log" &
  residents+=($!)
  for _ in $(seq 1 600); do
    (cd "$repo" && "$flume" status --json 2>/dev/null) |
      jq -e '.status.host | .watch_ended != null and .watch_ended >= .watch_settled' >/dev/null 2>&1 && return
    sleep 0.1
  done
  fail "flume host never settled: $(cat "$log")"
}
resident
(cd "$repo" && "$flume" launch --kind fix --name one --brief "fix the parser" \
  --kinds "$fixtures/kinds.toml" --recipient caller --json >/dev/null) || fail "the launch"
# The place, named by its kind and name where flume made it: under its
# data directory, as every place is
# (a-place-is-a-git-worktree-under-flumes-own-data-directory).
located() {
  (cd "$repo" && "$flume" status "$1" --json) | jq -r '.status.places[0].place'
}
place=$(located fix--one)
case $place in "$XDG_DATA_HOME"/flume/places/*/fix--one) ;; *) fail "the place is at $place" ;; esac
[ -z "$(git -C "$repo" status --porcelain --untracked-files=all)" ] || fail "the repository shows its place"

status() {
  (cd "$repo" && "$flume" status "$place" --json) | jq '.status.places[0]'
}
printed=$(status | jq -r '.agent.printed')
# The command's environment is in the file the line names, never in the
# line.
envfile=$(printf '%s\n' "$printed" | tr ' ' '\n' | tr -d "'" | grep '\.env$' | head -n 1)
[ -f "$envfile" ] || fail "the printed command names no environment file: $printed"
word() {
  sed -n "s/^$1=//p" "$envfile" | tr -d "'"
}
# The words of flume's own that the agent's command gives its environment
# ($given): each FLUME_* word, and BOOM_CORRELATION, of the file that the
# printed line reads whole.
# FLUME_RECORD among them names the start's record, by which alone a hook
# finds the place's folder, and which lists the others, so an agent without
# one of them is not its start's. FLUME_BRANCH is there only where the
# command names the place's branch, which the guard reads
# (a-worktree-names-its-one-submitter).
given() {
  local name
  given=()
  while IFS= read -r name; do
    given+=("$name=$(word "$name")")
  done < <(sed -n 's/^\(FLUME_[A-Z_]*\)=.*/\1/p; s/^\(BOOM_CORRELATION\)=.*/\1/p' "$envfile")
}
# The start's lease, held as the printed line holds it while its agent
# runs: `flume ack leased` in the start's environment (the words given),
# its command standing in for Claude Code until `unleash` ends it, or the
# scratch goes, so the start is heard living and then exited by its lease
# (an-agent-lives-until-its-machine-sends-its-exit).
lease() {
  local held log=$scratch/lease-${#residents[@]}.log
  unleashed=$scratch/unleashed-${#residents[@]}
  # The command's own shell expands its arguments.
  # shellcheck disable=SC2016
  (cd "$place" && exec env "$@" "$flume" ack leased -- sh -c \
    'while [ ! -e "$0" ] && [ -d "$1" ]; do sleep 0.1; done' "$unleashed" "$scratch") \
    >"$log" 2>&1 &
  holder=$!
  residents+=("$holder")
  for _ in $(seq 1 100); do
    held=$(find "$XDG_STATE_HOME" -path "*$(basename "$place")*" -name '*.lease' | head -n 1)
    [ -n "$held" ] && jq -e '.until != null' "$held" >/dev/null 2>&1 && return
    sleep 0.1
  done
  fail "the start's lease was not held: $(cat "$log")"
}
# The agent's exit: the lease's command ends, and `ack leased` ends the
# lease and asks flume host to settle the place.
unleash() {
  : >"$unleashed"
  wait "$holder" || fail "flume ack leased exited $?"
}
plugin=$(printf '%s\n' "$printed" | tr ' ' '\n' | sed -n '/^--plugin-dir$/{n;p;}')
given
agent=("${given[@]}" CLAUDE_PLUGIN_ROOT="$plugin" PATH="$hookpath")
[ -n "$(word FLUME_SECRET)" ] || fail "the printed command's environment holds no secret"
case $printed in *"$(word FLUME_SECRET)"*) fail "the printed command holds its secret" ;; esac
[ -f "$plugin/hooks/hooks.json" ] || fail "no plugin at $plugin"
grep -q "\"command\": \"$flume\"" "$plugin/hooks/hooks.json" ||
  grep -q "\"command\": \"$(cd "$(dirname "$flume")" && pwd -P)/flume\"" "$plugin/hooks/hooks.json" ||
  fail "the plugin's hooks do not name the binary by its path"

# A session the operator started: no FLUME_* in its environment. Each hook
# allows what it was asked, writes nothing and exits 0; SessionStart, which
# there runs the inbox as the session the terminal names, finds none under
# the printed command and gives nothing.
before=$(state)
for pair in session-start:session-start.json user-prompt-submit:user-prompt-submit.json \
  pre-tool-use:pre-tool-use-push.json pre-tool-use:pre-tool-use-ask.json \
  permission-request:permission-request.json post-tool-use:post-tool-use.json \
  stop:stop.json stop-failure:stop-failure.json session-end:session-end.json; do
  out=$(hook "${pair%%:*}" "${pair#*:}")
  code=$?
  [ "$code" -eq 0 ] || fail "${pair%%:*} outside flume's agent exited $code"
  [ -z "$out" ] || fail "${pair%%:*} outside flume's agent answered: $out"
done
out=$("$flume" hook status-line </dev/null)
code=$?
[ "$code" -eq 0 ] || fail "status-line outside flume's agent exited $code"
[ -z "$out" ] || fail "status-line outside flume's agent printed: $out"
[ "$(state)" = "$before" ] || fail "a hook outside flume's agent wrote flume's state"

# The status line in the code agent's environment, as the plugin's module
# runs it: the place's line as status gives it asked alone, one line, and
# every file under flume's state as it was
# (status-reads-each-fact-where-it-lives-and-changes-nothing).
before=$(state)
line=$(cd "$repo" && "$flume" status "$place" --line)
[ "$line" = "fix--one · fix@1 · code · run 1 · starting" ] || fail "status --line: $line"
for _ in 1 2 3; do
  out=$(env "${agent[@]}" "$flume" hook status-line </dev/null)
  code=$?
  [ "$code" -eq 0 ] || fail "status-line exited $code"
  [ "$out" = "$line" ] || fail "status-line printed '$out', status --line '$line'"
done
[ "$(state)" = "$before" ] || fail "status-line wrote flume's state"

# The started ack, its agent run under its lease.
lease "${given[@]}"
[ "$(status | jq -r .agent.started)" = no ] || fail "started before the ack"
hook session-start session-start.json "${agent[@]}" >/dev/null || fail "session-start exited non-zero"
[ "$(status | jq -r .agent.started)" = yes ] || fail "the started ack was not taken"

# The asking mark: a question put to a person, answered.
hook pre-tool-use pre-tool-use-ask.json "${agent[@]}" >/dev/null
[ "$(status | jq -r .agent.asking)" = yes ] || fail "a question open is not asking"
hook post-tool-use post-tool-use.json "${agent[@]}" >/dev/null
[ "$(status | jq -r .agent.asking)" = no ] || fail "a question answered is still asking"
# A permission prompt, then the next prompt clears it.
hook permission-request permission-request.json "${agent[@]}" >/dev/null
[ "$(status | jq -r .agent.asking)" = yes ] || fail "a permission prompt is not asking"
hook user-prompt-submit user-prompt-submit.json "${agent[@]}" >/dev/null
[ "$(status | jq -r .agent.asking)" = no ] || fail "the next prompt left the mark"

# The guard, in a place's own session, whose command names the place's
# branch: a push refused and reported; a merge of the base allowed.
[ "$(word FLUME_BRANCH)" = "$(git -C "$place" branch --show-current)" ] ||
  fail "the command does not name the place's branch: '$(word FLUME_BRANCH)'"
out=$(hook pre-tool-use pre-tool-use-push.json "${agent[@]}")
[ "$(printf '%s' "$out" | jq -r .hookSpecificOutput.permissionDecision)" = deny ] ||
  fail "a push was not refused: $out"
status | jq -e '.refused_acts | map(select(contains("git push"))) | length == 1' >/dev/null ||
  fail "status does not report the refused push"
out=$(hook pre-tool-use pre-tool-use-merge.json "${agent[@]}")
[ -z "$out" ] || fail "a merge of the base was refused: $out"
# A start whose environment names no branch, as a standing role's does:
# the same push allowed and nothing more recorded.
unbranched=()
for name in "${agent[@]}"; do
  case $name in FLUME_BRANCH=*) ;; *) unbranched+=("$name") ;; esac
done
out=$(hook pre-tool-use pre-tool-use-push.json "${unbranched[@]}")
[ -z "$out" ] || fail "a push in a start with no branch was refused: $out"
status | jq -e '.refused_acts | length == 1' >/dev/null ||
  fail "a push in a start with no branch was recorded: $(status | jq -c .refused_acts)"

# The stop check: nothing made, so the stop is sent back.
out=$(hook stop stop.json "${agent[@]}")
[ "$(printf '%s' "$out" | jq -r .decision)" = block ] || fail "a stop with nothing made: $out"
printf '%s' "$out" | jq -r .reason | grep -q "flume needs" || fail "the stop's words: $out"

# The failed turn's reason is the agent's last words.
hook stop-failure stop-failure.json "${agent[@]}" >/dev/null
status | jq -e '.agent.last_words | startswith("Not logged in")' >/dev/null ||
  fail "the failed turn's reason is not the last words"

# A usage limit's failure, its words the test's: the last words, and the
# agent's record holding its error, its words and when the hook ran.
ran=$(date +%s)
hook stop-failure stop-failure-limit.json "${agent[@]}" >/dev/null
status | jq -e '.agent.last_words | startswith("You'"'"'ve hit your session limit")' >/dev/null ||
  fail "the usage limit's words are not the last words"
failure=$(find "$XDG_STATE_HOME" -name failure.json | head -n 1)
[ -n "$failure" ] || fail "the failed turn is not in the agent's record"
jq -e --argjson ran "$ran" '.error == "rate_limit"
  and (.words | startswith("You'"'"'ve hit your session limit")) and .at >= $ran' "${failure:-/dev/null}" >/dev/null ||
  fail "the agent's record does not hold the failure's error, words and time: $(cat "${failure:-/dev/null}")"

# On quiet: the prompt received, a commit made, the stop let through, and
# once the session ended and its agent exited the place settles itself on
# to the next stage.
prompt=$(cd "$repo" && "$flume" prompt "$place" code --json | jq -r .prompt.text)
jq -c --arg prompt "$prompt" --arg transcript "$scratch/transcript.jsonl" --arg cwd "$place" \
  '.prompt = $prompt | .transcript_path = $transcript | .cwd = $cwd' \
  "$fixtures/user-prompt-submit.json" | env "${agent[@]}" "$flume" hook user-prompt-submit
printf 'fixed\n' >"$place/parser.txt"
git -C "$place" add parser.txt
git -C "$place" -c core.hooksPath=/dev/null commit --quiet -m "fix the parser"
out=$(hook stop stop.json "${agent[@]}")
[ -z "$out" ] || fail "a stop with the deliverable made was blocked: $out"
hook session-end session-end.json "${agent[@]}" >/dev/null
unleash
for _ in $(seq 1 40); do
  [ "$(status | jq -r .current)" = review ] && break
  sleep 0.25
done
[ "$(status | jq -r .current)" = review ] || fail "the stop did not settle the place: $(status)"

# The start checked against its settings: a place whose start runs under
# an account giving CLAUDE_CONFIG_DIR a scratch folder.
mkdir -p "$XDG_CONFIG_HOME/flume" "$scratch/account-1"
cat >"$XDG_CONFIG_HOME/flume/config.toml" <<TOML
[host]
pool = "work"

[pools.work]
strategy = "fill-first"
accounts = [{ name = "work-1", program = "claude", env = { CLAUDE_CONFIG_DIR = "$scratch/account-1" } }]
TOML
(cd "$repo" && "$flume" launch --kind fix --name two --brief "fix the lexer" \
  --kinds "$fixtures/kinds.toml" --recipient caller --json >/dev/null) || fail "the launch under an account"
place=$(located fix--two)
printed=$(status | jq -r '.agent.printed')
envfile=$(printf '%s\n' "$printed" | tr ' ' '\n' | tr -d "'" | grep '\.env$' | head -n 1)
given
two=("${given[@]}" CLAUDE_PLUGIN_ROOT="$plugin")
unsettled() {
  find "$XDG_STATE_HOME" -path "*fix--two*" -name unsettled.json | head -n 1
}

# A variable with another value: no started ack, the agent's record naming
# the variable as different and holding no value, a settle of the place
# started, which reads the start begun without its settings.
hook session-start session-start.json "${two[@]}" PATH="$hookpath" \
  CLAUDE_CONFIG_DIR="$scratch/account-elsewhere" >/dev/null || fail "session-start exited non-zero"
[ "$(status | jq -r .agent.started)" = no ] || fail "the ack was taken with another CLAUDE_CONFIG_DIR"
word_file=$(unsettled)
jq -e '.different == ["CLAUDE_CONFIG_DIR"] and .missing == [] and .program == false' \
  "${word_file:-/dev/null}" >/dev/null || fail "the record does not name CLAUDE_CONFIG_DIR as different: $(cat "${word_file:-/dev/null}")"
grep -q "account-" "${word_file:-/dev/null}" && fail "the record holds a value"
for _ in $(seq 1 40); do
  [ "$(status | jq '.unsettled | length')" = 1 ] && break
  sleep 0.25
done
[ "$(status | jq -r '.unsettled[0].different[0]')" = CLAUDE_CONFIG_DIR ] ||
  fail "the settle did not read the start begun without its settings: $(status | jq -c .unsettled)"

# Another program: the hook's parent runs other than the `claude` its PATH
# finds.
mkdir -p "$scratch/elsewhere"
ln -s /bin/sh "$scratch/elsewhere/claude"
hook session-start session-start.json "${two[@]}" PATH="$scratch/elsewhere:$PATH" \
  CLAUDE_CONFIG_DIR="$scratch/account-1" >/dev/null || fail "session-start exited non-zero"
[ "$(status | jq -r .agent.started)" = no ] || fail "the ack was taken under another program"
jq -e '.program == true' "$(unsettled)" >/dev/null || fail "the record does not say the program differed"

# Another mode: a place launched with flume's full, which the start passes
# as bypassPermissions, its session begun in `default`, as Claude Code
# begins where the account's configuration disables the mode asked.
# SessionStart's input names no mode, so the started ack is taken on the
# program and the variables; the start's first prompt names `default`, so
# it is blocked, no received ack is written, and the agent's record names
# the mode asked and the mode begun, `default` read as `manual`
# (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
# The account's settings hold the person's consent to the mode, without which
# a start in it is refused
# (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
printf '{"skipDangerousModePermissionPrompt": true}\n' >"$scratch/account-1/settings.json"
(cd "$repo" && "$flume" launch --kind fix --name three --brief "fix the reader" \
  --kinds "$fixtures/kinds.toml" --recipient caller --agent mode=full --json >/dev/null) || fail "the launch in full"
place=$(located fix--three)
[ "$(status | jq -r .agent.mode.passed)" = bypassPermissions ] ||
  fail "the start does not record bypassPermissions: $(status | jq -c .agent.mode)"
printed=$(status | jq -r '.agent.printed')
envfile=$(printf '%s\n' "$printed" | tr ' ' '\n' | tr -d "'" | grep '\.env$' | head -n 1)
given
three=("${given[@]}" CLAUDE_PLUGIN_ROOT="$plugin" PATH="$hookpath" CLAUDE_CONFIG_DIR="$scratch/account-1")
hook session-start session-start.json "${three[@]}" >/dev/null || fail "session-start exited non-zero"
[ "$(status | jq -r .agent.started)" = yes ] || fail "the started ack was not taken on the program and the variables"
blocked=$(hook user-prompt-submit user-prompt-submit-default.json "${three[@]}") || fail "user-prompt-submit exited non-zero"
printf '%s' "$blocked" | jq -e '.decision == "block"' >/dev/null ||
  fail "the first prompt in another mode was not blocked: $blocked"
# The hook left its word as a message, which flume host takes in to the
# agent's record before it answers a status: both are read after one, or an
# ack left would not be in the record yet.
status >/dev/null
received=$(find "$XDG_STATE_HOME" -path "*fix--three*" -name received | head -n 1)
[ ! -s "${received:-/dev/null}" ] || fail "the prompt held back was acked received"
word_file=$(find "$XDG_STATE_HOME" -path "*fix--three*" -name unsettled.json | head -n 1)
jq -e '.mode == {"asked": "bypassPermissions", "began": "manual"} and .different == [] and .missing == [] and .program == false' \
  "${word_file:-/dev/null}" >/dev/null || fail "the record does not name both modes: $(cat "${word_file:-/dev/null}")"

# A carried start in another session: a pool of two accounts whose homes
# share one projects folder by a link. The fix's code agent under carry-1
# takes its prompt in the fixtures' session, its transcript in carry-1's
# home; its turn fails at the session limit, its session ends and its agent
# exits, and a settle reads it spent and starts the stage under carry-2, resuming that
# session. That start's SessionStart names another session: no started
# ack, and the agent's record says it came up in another session, naming
# neither
# (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
mkdir -p "$scratch/home-1/projects/place" "$scratch/home-2"
ln -s "$scratch/home-1/projects" "$scratch/home-2/projects"
cat >"$XDG_CONFIG_HOME/flume/config.toml" <<TOML
[host]
pool = "carry"

[pools.carry]
strategy = "fill-first"
accounts = [
  { name = "carry-1", program = "claude", env = { CLAUDE_CONFIG_DIR = "$scratch/home-1" } },
  { name = "carry-2", program = "claude", env = { CLAUDE_CONFIG_DIR = "$scratch/home-2" } },
]
TOML
(cd "$repo" && "$flume" launch --kind fix --name four --brief "fix the writer" \
  --kinds "$fixtures/kinds.toml" --recipient caller --json >/dev/null) || fail "the launch on a pool of two"
place=$(located fix--four)
printed=$(status | jq -r '.agent.printed')
envfile=$(printf '%s\n' "$printed" | tr ' ' '\n' | tr -d "'" | grep '\.env$' | head -n 1)
given
four=("${given[@]}" CLAUDE_PLUGIN_ROOT="$plugin" PATH="$hookpath" CLAUDE_CONFIG_DIR="$scratch/home-1")
resumed=$scratch/home-1/projects/place/4e3c05c8-51c4-4449-8577-4f7038e394bf.jsonl
cp "$fixtures/transcript.jsonl" "$resumed"
lease "${given[@]}"
transcript=$resumed hook session-start session-start.json "${four[@]}" >/dev/null
[ "$(status | jq -r .agent.started)" = yes ] || fail "the first start under carry-1 was not acked"
prompt=$(cd "$repo" && "$flume" prompt "$place" code --json | jq -r .prompt.text)
jq -c --arg prompt "$prompt" --arg transcript "$resumed" --arg cwd "$place" \
  '.prompt = $prompt | .transcript_path = $transcript | .cwd = $cwd' \
  "$fixtures/user-prompt-submit.json" | env "${four[@]}" "$flume" hook user-prompt-submit
transcript=$resumed hook stop-failure stop-failure-limit.json "${four[@]}" >/dev/null
transcript=$resumed hook session-end session-end.json "${four[@]}" >/dev/null
unleash
(cd "$repo" && "$flume" settle "$place" >/dev/null) || fail "the settle of the spent start"
[ "$(status | jq -c .agent.conversation)" = '{"from":1,"carried":true}' ] ||
  fail "the start after the spent one does not carry its conversation: $(status | jq -c .agent)"
printed=$(status | jq -r '.agent.printed')
case $printed in
*"--resume 4e3c05c8-51c4-4449-8577-4f7038e394bf"*) ;;
*) fail "the carried start's command resumes no session: $printed" ;;
esac
envfile=$(printf '%s\n' "$printed" | tr ' ' '\n' | tr -d "'" | grep '\.env$' | head -n 1)
given
carried=("${given[@]}" CLAUDE_PLUGIN_ROOT="$plugin" PATH="$hookpath" CLAUDE_CONFIG_DIR="$scratch/home-2")
other=$scratch/home-2/projects/place/9b1f6a2e-0c4d-4e8f-a1b2-c3d4e5f60718.jsonl
cp "$fixtures/transcript.jsonl" "$other"
transcript=$other hook session-start session-start-another-session.json "${carried[@]}" >/dev/null ||
  fail "session-start exited non-zero"
[ "$(status | jq -r .agent.started)" = no ] || fail "the ack was taken in another session"
word_file=$(find "$XDG_STATE_HOME" -path "*fix--four*" -name unsettled.json | head -n 1)
jq -e '.session == true and .different == [] and .missing == [] and .program == false' \
  "${word_file:-/dev/null}" >/dev/null || fail "the record does not say another session: $(cat "${word_file:-/dev/null}")"
grep -q 4e3c05c8-51c4-4449-8577-4f7038e394bf "${word_file:-/dev/null}" && fail "the record names the resumed session"

# A session flume did not start, begun again in herdr's pane w1-p2 on a
# server nothing listens on, which herdr's environment alone names: its
# SessionStart runs `flume inbox` as that pane, never as the environment's
# recipient, and gives the agent, as the session's added context, the place
# waiting on it with its stop-short's words, its key and the three ways on;
# nothing where nothing waits on the session or flume cannot be reached;
# and it always exits 0
# (each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up).
# It runs on a state of its own, so the places above are not settled under
# herdr.
export XDG_STATE_HOME=$scratch/state-pane XDG_CONFIG_HOME=$scratch/config-pane \
  XDG_DATA_HOME=$scratch/data-pane
mkdir -p "$XDG_STATE_HOME" "$XDG_CONFIG_HOME/flume" "$XDG_DATA_HOME"
socket=$scratch/no-herdr.sock
session="herdr:w1-p2@$socket"
resident
(cd "$repo" && "$flume" launch --kind fix --name five --brief "fix the reader" \
  --kinds "$fixtures/kinds.toml" --recipient "$session" --json >/dev/null) || fail "the launch for the pane"
place=$(located fix--five)
printed=$(status | jq -r '.agent.printed')
envfile=$(printf '%s\n' "$printed" | tr ' ' '\n' | tr -d "'" | grep '\.env$' | head -n 1)
plugin=$(printf '%s\n' "$printed" | tr ' ' '\n' | sed -n '/^--plugin-dir$/{n;p;}')
given
five=("${given[@]}" CLAUDE_PLUGIN_ROOT="$plugin" PATH="$hookpath")
hook session-start session-start.json "${five[@]}" >/dev/null || fail "session-start exited non-zero"
prompt=$(cd "$repo" && "$flume" prompt "$place" code --json | jq -r .prompt.text)
jq -c --arg prompt "$prompt" --arg transcript "$scratch/transcript.jsonl" --arg cwd "$place" \
  '.prompt = $prompt | .transcript_path = $transcript | .cwd = $cwd' \
  "$fixtures/user-prompt-submit.json" | env "${five[@]}" "$flume" hook user-prompt-submit
(cd "$repo" && env "${five[@]}" "$flume" needs "Which file holds the log?" --json >/dev/null) ||
  fail "the stop-short"
(cd "$repo" && "$flume" settle "$place" >/dev/null) || fail "the settle of the stop-short"
(cd "$repo" && "$flume" inbox --recipient "$session" --json >/dev/null) || fail "the pane's inbox"
printf '[host]\nmultiplexer = "herdr"\n' >"$XDG_CONFIG_HOME/flume/config.toml"
out=$(hook session-start session-start-another-session.json HERDR_PANE_ID=w1-p2 HERDR_SOCKET_PATH="$socket")
code=$?
[ "$code" -eq 0 ] || fail "SessionStart in the restarted pane exited $code"
words=$(printf '%s' "$out" | jq -r '.hookSpecificOutput.additionalContext // empty')
for said in "fix--five (fix the reader)" "waits on a retry of code" "Which file holds the log?" \
  "flume retry fix--five --stage code --answers stage/code/1/ended-short" \
  "leave it"; do
  case $words in
  *"$said"*) ;;
  *) fail "SessionStart in the restarted pane does not give '$said': $out" ;;
  esac
done
# Another pane, though the environment names the place's recipient: nothing.
out=$(hook session-start session-start-another-session.json HERDR_PANE_ID=w9-p9 \
  HERDR_SOCKET_PATH="$socket" FLUME_RECIPIENT="$session")
code=$?
[ "$code" -eq 0 ] || fail "SessionStart in another pane exited $code"
[ -z "$out" ] || fail "SessionStart in another pane gave: $out"
# flume cannot be reached: a configuration that cannot be read.
printf '[host\n' >"$XDG_CONFIG_HOME/flume/config.toml"
out=$(hook session-start session-start-another-session.json HERDR_PANE_ID=w1-p2 HERDR_SOCKET_PATH="$socket")
code=$?
[ "$code" -eq 0 ] || fail "SessionStart with flume unreachable exited $code"
[ -z "$out" ] || fail "SessionStart with flume unreachable gave: $out"

if [ "$failures" -gt 0 ]; then
  echo "$failures of the plugin's hook checks failed" >&2
  exit 1
fi
echo "the plugin's hooks pass"
