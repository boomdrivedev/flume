# The module's `sources`, rendered to
# nix/tests/files/sources/<source>.toml and read whole by flume's own
# reader of the host's sources: `acme`, its kinds folder and its roles
# file under `~`, and `tools`, an absolute kinds folder and no roles.
{
  acme = {
    kinds_dir = "~/.local/share/flume/kinds/acme";
    roles = "~/.local/state/acme/flume/roles.toml";
  };
  tools.kinds_dir = "/opt/kinds/tools";
}
