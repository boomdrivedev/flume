#!/bin/sh
# The proof of flume host attach against the cloud's Worker, run locally
# (design 11 of the change flume-host-attach-attaches-the-host). It serves
# the Worker in its local stage from a checkout of the cloud by the cloud's
# own preview task, which needs no credential and makes nothing in a cloud,
# runs the ignored tests of crates/flume/tests/cloud.rs against it, and on
# exit, whether they passed or not, ends the Worker by the stop script the
# preview wrote and removes its scratch folder.
#
#   FLUME_CLOUD_TREE=<checkout of the cloud> sh crates/flume/cloud.sh
#
# `flume:cloud` runs it from the workspace's root.
set -eu

say() {
  echo "cloud: $*" >&2
}

if [ -z "${FLUME_CLOUD_TREE:-}" ]; then
  say "FLUME_CLOUD_TREE is not set: the script takes a checkout of the cloud"
  exit 2
fi
tree=$(cd "$FLUME_CLOUD_TREE" && pwd -P)
root=$(cd "$(dirname "$0")/../.." && pwd -P)

# A port free on this machine, which the preview holds strictly.
port=$(bun -e '
const server = require("node:net").createServer();
server.listen(0, "127.0.0.1", () => {
  console.log(server.address().port);
  server.close();
});
')

scratch=$(mktemp -d)
stop() {
  if [ -f "$scratch/preview/stop" ]; then
    sh "$scratch/preview/stop" || true
  fi
  rm -rf "$scratch"
}
trap stop EXIT
trap 'exit 130' INT TERM

say "serving the Worker of $tree at http://localhost:$port"
(
  cd "$tree"
  # The task that runs this script sets moon's variables of flume's
  # workspace, which the checkout's own moon would read as its own.
  for name in $(env | sed -n 's/^\(MOON_[A-Za-z0-9_]*\)=.*/\1/p'); do
    unset "$name"
  done
  SLUICE_TMP=$scratch SLUICE_PORT_CONTROL_PLANE=$port ALCHEMY_TELEMETRY_DISABLED=1 \
    devenv shell -- moon run control-plane:preview
)

cd "$root"
mkdir -p "$scratch/tmp"
TMPDIR=$scratch/tmp FLUME_CLOUD_ORIGIN=http://localhost:$port \
  cargo test -p flume --test cloud -- --ignored --nocapture
