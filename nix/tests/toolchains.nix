# The proto that installs and runs the toolchains, held to one version:
# the `version:` under `proto:` of .moon/toolchains.yml, which moon reads,
# is the `version =` of devenv.nix's binding `proto`, which the devenv
# shell builds, so a shell and moon agree on it
# (tools-at-their-pinned-versions). Each file is read in its own block, so
# no other tool's version is taken for proto's.
t:
let
  inherit (t) lib;
  inherit (lib.lists) findFirstIndex;

  devenv = builtins.readFile ../../devenv.nix;
  toolchains = builtins.readFile ../../.moon/toolchains.yml;

  # The lines after the line `head`, up to the next at its own indent or
  # less, less the empty ones.
  blockAfter =
    indent: head: from:
    let
      at = findFirstIndex (l: l == "${indent}${head}") null from;
      after = lib.drop (at + 1) from;
      end = findFirstIndex (
        l: l != "" && builtins.match "${indent} .*" l == null
      ) (builtins.length after) after;
    in
    if at == null then [ ] else builtins.filter (l: l != "") (lib.take end after);

  # Lines with their comments left out: a line that is a comment, and the
  # end of a line from ` #`.
  uncommented =
    from:
    map (l: builtins.head (builtins.split " #" l)) (
      builtins.filter (l: builtins.match " *#.*" l == null) from
    );

  matching =
    pattern: from:
    map builtins.head (builtins.filter (m: m != null) (map (builtins.match pattern) from));

  protoOfToolchains =
    text:
    matching "  version: ['\"]?([^'\" ]+)['\"]? *" (
      uncommented (blockAfter "" "proto:" (lib.splitString "\n" text))
    );
  protoOfDevenv =
    text:
    matching "      version = \"([^\"]*)\";" (blockAfter "  " "proto =" (lib.splitString "\n" text));

  # One line where proto's version in .moon/toolchains.yml is not
  # devenv.nix's, naming the tool and the two versions.
  versionsOff =
    toolchainsText: devenvText:
    let
      ours = protoOfDevenv devenvText;
      named = protoOfToolchains toolchainsText;
    in
    if ours == [ ] then
      [ "devenv.nix's proto names no version" ]
    else if named == [ ] then
      [ ".moon/toolchains.yml names no version of proto" ]
    else
      map (v: ".moon/toolchains.yml names proto ${v}, devenv.nix's proto ${builtins.head ours}") (
        builtins.filter (v: v != builtins.head ours) named
      );

  changed = "0.0.1";
  proto = builtins.head (protoOfDevenv devenv ++ [ "" ]);
  moved =
    builtins.replaceStrings
      [ "proto:\n  version: '${proto}'\n" ]
      [ "proto:\n  version: '${changed}'\n" ]
      toolchains;
in
{
  "proto is devenv.nix's" =
    let
      off = versionsOff toolchains devenv;
    in
    t.expect (off == [ ]) (lib.concatStringsSep "; " off);

  "A proto that is not devenv.nix's" =
    t.expect (
      moved != toolchains
    ) ".moon/toolchains.yml names no proto '${proto}' on the line after proto:"
    ++
      t.expect
        (
          versionsOff moved devenv
          == [ ".moon/toolchains.yml names proto ${changed}, devenv.nix's proto ${proto}" ]
        )
        "a .moon/toolchains.yml naming proto ${changed} gives ${builtins.toJSON (versionsOff moved devenv)}";
}
