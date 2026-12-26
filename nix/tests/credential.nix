# The module's one table of cases for both implementations of flume's
# shapes of a credential: every case of
# crates/flume-core/tests/credential-shapes.json, which flume-core's own
# tests read too, through the module's port, each shaped or passing as the
# table says. Each of the port's prefixes opens a shaped case of the table, so
# flume-core's tests hold weir to it too, and the port's secret names are
# own.rs's, read from its SECRET_NAMES.
t:
let
  inherit (t) lib;
  credential = import ../modules/credential.nix { inherit lib; };
  cases = builtins.fromJSON (builtins.readFile ../../crates/flume-core/tests/credential-shapes.json);

  readAs = shaped: if shaped then "shaped as a credential" else "passing";
  holds =
    case:
    let
      read = credential.shaped case.name case.text;
    in
    t.expect (read == case.shaped)
      "the port reads ${case.test}'s ${case.name} = ${builtins.toJSON case.text} as ${readAs read}, where the table says ${readAs case.shaped}";

  # The strings of own.rs's array `name`, one to a line.
  lines = lib.splitString "\n" (builtins.readFile ../../crates/flume-core/src/own.rs);
  arrayOf =
    name:
    let
      from = lib.lists.findFirstIndex (lib.hasPrefix "const ${name}:") null lines;
      rest = if from == null then [ ] else lib.drop (from + 1) lines;
      end = lib.lists.findFirstIndex (line: line == "];") (builtins.length rest) rest;
    in
    map (line: builtins.fromJSON (lib.removeSuffix "," (lib.trim line))) (lib.take end rest);
  sameAs =
    name: given:
    t.expect (
      arrayOf name == given
    ) "the port's ${name} are ${builtins.toJSON given}, not own.rs's ${builtins.toJSON (arrayOf name)}";
  opensACase =
    prefix:
    t.expect (lib.any (
      case: case.shaped && lib.hasPrefix prefix case.text
    ) cases) "credential-shapes.json holds no shaped case of the port's prefix ${prefix}";
in
{
  "One table of cases for both" =
    t.expect (cases != [ ]) "credential-shapes.json holds no case"
    ++ lib.concatMap holds cases
    ++ lib.concatMap opensACase credential.prefixes
    ++ sameAs "SECRET_NAMES" credential.secretNames;
}
