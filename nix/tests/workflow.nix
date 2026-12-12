# CI's build of the flake's package, its conventional check's convco, the
# one the commit hooks run, its steps that download from GitHub run
# through try-again.sh, and no job of its own that makes a version, a tag
# or a release, which timber's publish makes, held by the workflow's text:
# .github/workflows/ci.yml read line by line, as yamlfmt lays it out.
# GitHub runs it; the gate holds what it says.
t:
let
  inherit (t) lib;
  inherit (lib.lists) findFirstIndex;

  lines = lib.splitString "\n" (builtins.readFile ../../.github/workflows/ci.yml);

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

  on = blockAfter "" "on:" lines;
  jobs = blockAfter "" "jobs:" lines;
  fast = blockAfter "  " "fast:" jobs;
  flake = blockAfter "  " "flake:" jobs;
  conventional = blockAfter "  " "conventional:" jobs;
  # The names of the workflow's jobs, each at two spaces under `jobs:`.
  names = map (l: lib.removeSuffix ":" (lib.removePrefix "  " l)) (
    builtins.filter (l: builtins.match "  [a-z-]+:" l != null) jobs
  );
  has = line: from: builtins.elem line from;
  hasInfix = part: lib.any (lib.hasInfix part);
in
{
  "The workflow's build job" =
    t.expect (flake != [ ]) "the workflow holds no job flake"
    ++ t.expect (has "        os: [ubuntu-latest, macos-latest]" flake) "the job flake runs on no ubuntu-latest and macos-latest"
    ++ t.expect (has "    runs-on: \${{ matrix.os }}" flake) "the job flake runs on no matrix.os"
    ++ t.expect (has "      fail-fast: false" flake) "the job flake's strategy names no fail-fast: false"
    ++ t.expect (has "      - run: sh try-again.sh devenv shell -- moon run nix:build" flake) "the job flake runs no devenv shell -- moon run nix:build through try-again.sh"
    ++ t.expect (
      has "  push:" on && has "    branches: [main]" on && has "  pull_request:" on
    ) "the workflow runs on no push to main and pull request: ${builtins.toJSON on}"
    ++ t.expect (!lib.any (lib.hasPrefix "    if:") flake) "the job flake runs on a condition";

  "The workflow's conventional check" =
    t.expect (conventional != [ ]) "the workflow holds no job conventional"
    ++ t.expect (
      hasInfix "jq -r '.nodes.nixpkgs.locked | " conventional && hasInfix "' devenv.lock)" conventional
    ) "the job conventional reads no nixpkgs devenv.lock pins"
    ++ t.expect (hasInfix "nix shell \"$nixpkgs#convco\" -c convco check --ignore-reverts " conventional) "the job conventional runs no convco check --ignore-reverts of the nixpkgs devenv.lock pins"
    ++ t.expect (
      !hasInfix " nixpkgs#convco" conventional
    ) "the job conventional runs the flake registry's convco";

  "The workflow's downloads from GitHub" =
    t.expect (has "      - run: sh try-again.sh devenv shell -- moon run ':#check-fast'" fast) "the job fast runs no devenv shell -- moon run ':#check-fast' through try-again.sh"
    ++ t.expect (lib.all
      (l: !lib.hasInfix "devenv shell --" l || lib.hasInfix "sh try-again.sh devenv shell --" l)
      (fast ++ flake)
    ) "a step of the job fast or flake enters the devenv shell other than through try-again.sh"
    ++ t.expect (hasInfix "sh try-again.sh nix shell \"$nixpkgs#convco\" -c convco check " conventional) "the job conventional runs no nix shell of convco through try-again.sh"
    ++ t.expect (
      names == [
        "fast"
        "flake"
        "conventional"
      ]
    ) "the workflow's jobs are ${builtins.toJSON names}, not fast, flake and conventional alone"
    ++ t.expect (
      !lib.any (l: lib.hasPrefix "concurrency:" l || lib.hasPrefix "    concurrency:" l) lines
    ) "the workflow names a concurrency group";
}
