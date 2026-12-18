# The workflow release: on a push to main alone, one job publish granted
# the forge's identity token, of one step, timber's own action at a
# released tag of timber-action or at a full commit hash, the form a
# stuck release's fix build takes
# (a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build),
# given the registry and the drive, and no step that runs a command of
# its own (mains-ci-job-runs-timber-follow-after-its-publish,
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
  steps = stepsOf lines;
  # The names of the workflow's jobs, each at two spaces under `jobs:`.
  names = map (l: lib.removeSuffix ":" (lib.removePrefix "  " l)) (
    builtins.filter (l: builtins.match "  [a-z-]+:" l != null) jobs
  );

  # The steps of the job publish in the workflow's lines `from`.
  stepsOf =
    from: blockAfter "    " "steps:" (blockAfter "  " "publish:" (blockAfter "" "jobs:" from));

  # Whether `given` is one step, timber's action given the registry and
  # the drive, at a released tag of timber-action, its major version or
  # its whole version, or at the full hash of a commit, 40 hex digits.
  oneStep =
    given:
    builtins.length given == 4
    &&
      builtins.match "      - uses: boomdrivedev/timber-action@(v[0-9]+(\\.[0-9]+\\.[0-9]+)?|[0-9a-f]{40})" (
        builtins.head given
      ) != null
    &&
      lib.drop 1 given == [
        "        with:"
        "          registry: \${{ vars.TIMBER_REGISTRY }}"
        "          drive: \${{ vars.TIMBER_DRIVE }}"
      ];

  # The workflow's lines with its step of timber's action planted at the
  # ref `ref`, in place of the ref the tree names.
  uses = ref: "      - uses: boomdrivedev/timber-action@${ref}";
  plantedAt =
    ref:
    map (l: if lib.hasPrefix "      - uses: boomdrivedev/timber-action@" l then uses ref else l) lines;

  # The step at each ref of `refs`, planted: a failure where the planted
  # copy holds no such step, and one where oneStep's answer is not
  # `taken`, saying `what` of the ref.
  plantedCases =
    taken: what: refs:
    lib.concatMap (
      ref:
      let
        planted = stepsOf (plantedAt ref);
      in
      t.expect (builtins.elem (uses ref) planted) "the step at timber-action@${ref} was not planted: the workflow holds no step of timber-action"
      ++ t.expect (oneStep planted == taken) "the job publish's step at timber-action@${ref}, ${what}"
    ) refs;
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
    ++ t.expect (oneStep steps) "the job publish's steps are ${builtins.toJSON steps}, not timber-action alone at a released tag or a full commit hash, given the registry and the drive"
    ++ t.expect (
      !lib.any (lib.hasInfix "run:") lines
    ) "a line of the workflow runs a command of its own";

  "A publish step at a released tag of timber-action" =
    plantedCases true "a released tag, is refused"
      [
        "v1"
        "v1.0.2"
      ];

  "A publish step at a full commit hash of timber-action" =
    plantedCases true "a full commit hash, is refused"
      [ "ac1f56638787cfcb935fb41984584ae95ca201f5" ];

  "A publish step at a short hash or a branch of timber-action" =
    plantedCases false "neither a released tag nor a full commit hash, is taken"
      [
        "ac1f566"
        "main"
      ];
}
