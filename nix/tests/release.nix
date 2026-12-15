# The workflow release: on a push to main alone, one job publish granted
# the forge's identity token, of one step, timber's own action, given the
# registry and the drive, and no step that runs a command of its own
# (mains-ci-job-runs-timber-follow-after-its-publish,
# timber-action-publishes-and-follows-a-push-of-the-default-branch),
# held by the workflow's text: .github/workflows/release.yml read line by
# line, as yamlfmt lays it out. GitHub runs it; the gate holds what it
# says.
t:
let
  inherit (t) lib;
  inherit (lib.lists) findFirstIndex;

  lines = lib.splitString "\n" (builtins.readFile ../../.github/workflows/release.yml);

  # The lines after the line `head`, up to the next at its own indent or
  # less, less the empty ones and the comments.
  blockAfter =
    indent: head: from:
    let
      at = findFirstIndex (l: l == "${indent}${head}") null from;
      after = lib.drop (at + 1) from;
      end = findFirstIndex (
        l: l != "" && builtins.match "${indent} .*" l == null
      ) (builtins.length after) after;
    in
    if at == null then
      [ ]
    else
      builtins.filter (l: l != "" && builtins.match " *#.*" l == null) (lib.take end after);

  on = blockAfter "" "on:" lines;
  permissions = blockAfter "" "permissions:" lines;
  jobs = blockAfter "" "jobs:" lines;
  publish = blockAfter "  " "publish:" jobs;
  granted = blockAfter "    " "permissions:" publish;
  concurrency = blockAfter "    " "concurrency:" publish;
  steps = blockAfter "    " "steps:" publish;
  # The names of the workflow's jobs, each at two spaces under `jobs:`.
  names = map (l: lib.removeSuffix ":" (lib.removePrefix "  " l)) (
    builtins.filter (l: builtins.match "  [a-z-]+:" l != null) jobs
  );
in
{
  "The workflow release as it lands" =
    t.expect (
      on == [
        "  push:"
        "    branches: [main]"
      ]
    ) "the workflow runs on ${builtins.toJSON on}, not a push to main alone"
    ++ t.expect (
      permissions == [ "  contents: read" ]
    ) "the workflow's own permissions are ${builtins.toJSON permissions}, not contents: read alone"
    ++ t.expect (
      names == [ "publish" ]
    ) "the workflow's jobs are ${builtins.toJSON names}, not publish alone"
    ++
      t.expect
        (
          granted == [
            "      contents: write"
            "      id-token: write"
            "      packages: write"
          ]
        )
        "the job publish is granted ${builtins.toJSON granted}, not contents, id-token and packages: write"
    ++
      t.expect
        (
          concurrency == [
            "      group: timber-publish"
            "      cancel-in-progress: false"
          ]
        )
        "the job publish's concurrency is ${builtins.toJSON concurrency}, not the group timber-publish with none cancelled"
    ++
      t.expect
        (
          steps == [
            "      - uses: boomdrivedev/timber-action@v1"
            "        with:"
            "          registry: \${{ vars.TIMBER_REGISTRY }}"
            "          drive: \${{ vars.TIMBER_DRIVE }}"
          ]
        )
        "the job publish's steps are ${builtins.toJSON steps}, not timber-action@v1 alone given the registry and the drive"
    ++ t.expect (
      !lib.any (lib.hasInfix "run:") lines
    ) "a line of the workflow runs a command of its own";
}
