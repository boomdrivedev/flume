# CI's fast job, which installs no Nix and runs the fast layer less the
# tasks tagged devenv, the targets fast-targets.sh picks by moon query
# tasks and never by moon run's --query, which picks projects; its flake
# job, which alone installs Nix, builds the flake's package and runs
# nix:test
# (nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages);
# its conventional check, convco's own release at the hook's version
# checked by its digest; its steps that download from GitHub run through
# try-again.sh; its Node.js, OpenSpec and convco, held to devenv.nix's
# nodeVersion, openspecVersion and convcoVersion, and the proto its fast
# job's action takes from .moon/toolchains.yml, held to the proto
# devenv.nix builds (tools-at-their-pinned-versions); and no job of its
# own that makes a version, a tag or a release, which timber's publish
# makes, held by the workflow's text: .github/workflows/ci.yml read line
# by line, as yamlfmt lays it out. GitHub runs it; the gate holds what it
# says, and CI's flake job runs these cases with nix:build.
t:
let
  inherit (t) lib;
  inherit (lib.lists) findFirstIndex;

  workflow = builtins.readFile ../../.github/workflows/ci.yml;
  devenv = builtins.readFile ../../devenv.nix;
  toolchains = builtins.readFile ../../.moon/toolchains.yml;
  lines = lib.splitString "\n" workflow;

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

  # A workflow's jobs, by name, each the lines of its block under `jobs:`.
  jobsOf =
    text:
    let
      jobLines = blockAfter "" "jobs:" (lib.splitString "\n" text);
      jobNames = map (l: lib.removeSuffix ":" (lib.removePrefix "  " l)) (
        builtins.filter (l: builtins.match "  [a-z-]+:" l != null) jobLines
      );
    in
    lib.genAttrs jobNames (name: blockAfter "  " "${name}:" jobLines);

  # Lines with their comments left out: a line that is a comment, and the
  # end of a line from ` #`.
  uncommented =
    from:
    map (l: builtins.head (builtins.split " #" l)) (
      builtins.filter (l: builtins.match " *#.*" l == null) from
    );

  indentOf = l: builtins.stringLength (builtins.head (builtins.match "( *).*" l));

  # The shell a job's lines run: each single-line `run:` value, and each
  # line of a `run: |` block.
  shellOf =
    from:
    (builtins.foldl'
      (
        s: l:
        let
          run = builtins.match " *(- )?run: (.*)" l;
          value = builtins.elemAt run 1;
        in
        if s.block != null && indentOf l > s.block then
          s // { shell = s.shell ++ [ l ]; }
        else if run == null then
          s // { block = null; }
        else if builtins.match "[|>].*" value != null then
          s // { block = indentOf l; }
        else
          {
            block = null;
            shell = s.shell ++ [ value ];
          }
      )
      {
        block = null;
        shell = [ ];
      }
      from
    ).shell;

  # The commands a line of shell runs: the first word of the line, and the
  # word after each `;`, `&&`, `||`, `|`, `(` and `sh try-again.sh`.
  commandsOf =
    line:
    lib.concatMap (
      segment:
      let
        word = builtins.match "[[:space:]]*([^[:space:]]+).*" segment;
      in
      if word == null then [ ] else word
    ) (builtins.filter builtins.isString (builtins.split ";|&&|\\|\\||\\||\\(|sh try-again\\.sh" line));

  # Each job but flake that installs Nix, takes a Nix cache, or runs nix
  # or devenv: a line, its comments left out, that names `cachix/` or
  # `install-nix`, or a command of its shell that is `nix` or `devenv`.
  installingNix =
    text:
    let
      jobs = jobsOf text;
      installs =
        from:
        let
          own = uncommented from;
        in
        lib.any (l: lib.hasInfix "cachix/" l || lib.hasInfix "install-nix" l) own
        || lib.any (c: c == "nix" || c == "devenv") (lib.concatMap commandsOf (shellOf own));
    in
    builtins.filter (name: name != "flake" && installs jobs.${name}) (builtins.attrNames jobs);

  # The lines of a workflow's job fast that run moon run with --query,
  # each a line of its shell, its comments left out. moon run's --query
  # picks projects, not tasks: a project that holds a task the query
  # names runs each of its tasks the target names, a task tagged devenv
  # among them.
  runQueries =
    text:
    builtins.filter (l: builtins.match ".*moon[[:space:]]+run[[:space:]].*--query.*" l != null) (
      shellOf (uncommented ((jobsOf text).fast or [ ]))
    );

  # The versions the workflow names and devenv.nix pins, tool by tool: the
  # workflow's by the pattern of the line that names it, its comments left
  # out, and devenv.nix's by its top-level binding.
  pins = [
    {
      tool = "Node.js";
      binding = "nodeVersion";
      pattern = " *node-version: ([^ ]+)";
    }
    {
      tool = "OpenSpec";
      binding = "openspecVersion";
      pattern = ".*@fission-ai/openspec@([^ ]+).*";
    }
    {
      tool = "convco";
      binding = "convcoVersion";
      pattern = " *CONVCO_VERSION: ([^ ]+)";
    }
  ];
  matching =
    pattern: from:
    map builtins.head (builtins.filter (m: m != null) (map (builtins.match pattern) from));
  pinOf = binding: text: matching "  ${binding} = \"([^\"]*)\";" (lib.splitString "\n" text);

  # proto's version in each of the two files that name it, each read in its
  # own block, so no other tool's version is taken for it: the `version:`
  # under `proto:` of .moon/toolchains.yml, which moon and the fast job's
  # action read, and the `version =` of devenv.nix's binding `proto`, which
  # the devenv shell builds.
  protoOfToolchains =
    text:
    matching "  version: ['\"]?([^'\" ]+)['\"]? *" (
      uncommented (blockAfter "" "proto:" (lib.splitString "\n" text))
    );
  protoOfDevenv =
    text:
    matching "      version = \"([^\"]*)\";" (blockAfter "  " "proto =" (lib.splitString "\n" text));

  # One line for each of Node.js, OpenSpec and convco whose version in the
  # workflow is not devenv.nix's, and one where proto's version in
  # .moon/toolchains.yml is not devenv.nix's, naming the tool and the two
  # versions.
  versionsOff =
    workflowText: toolchainsText: devenvText:
    let
      ours = protoOfDevenv devenvText;
      named = protoOfToolchains toolchainsText;
    in
    (
      if ours == [ ] then
        [ "devenv.nix's proto names no version" ]
      else if named == [ ] then
        [ ".moon/toolchains.yml names no version of proto" ]
      else
        map (v: ".moon/toolchains.yml names proto ${v}, devenv.nix's proto ${builtins.head ours}") (
          builtins.filter (v: v != builtins.head ours) named
        )
    )
    ++ lib.concatMap (
      p:
      let
        ours = pinOf p.binding devenvText;
        named = matching p.pattern (uncommented (lib.splitString "\n" workflowText));
      in
      if ours == [ ] then
        [ "devenv.nix names no ${p.binding}" ]
      else if named == [ ] then
        [ "the workflow names no version of ${p.tool}" ]
      else
        map (v: "the workflow names ${p.tool} ${v}, devenv.nix's ${p.binding} ${builtins.head ours}") (
          builtins.filter (v: v != builtins.head ours) named
        )
    ) pins;

  on = blockAfter "" "on:" lines;
  jobs = jobsOf workflow;
  fast = jobs.fast or [ ];
  flake = jobs.flake or [ ];
  conventional = jobs.conventional or [ ];
  names = builtins.attrNames jobs;
  has = line: from: builtins.elem line from;
  hasInfix = part: lib.any (lib.hasInfix part);
  at = from: holds: findFirstIndex holds null from;
  # Whether each index is found and each comes after the one before it.
  inOrder =
    indices:
    lib.all (i: i != null) indices
    && lib.all (n: builtins.elemAt indices n < builtins.elemAt indices (n + 1)) (
      lib.range 0 (builtins.length indices - 2)
    );
  # The line `n` after the one at `i`, or null.
  lineAfter =
    from: i: n:
    if i == null || i + n >= builtins.length from then null else builtins.elemAt from (i + n);

  rustup = at fast (l: l == "      - run: rustup toolchain install");
  setupToolchain = at fast (lib.hasPrefix "      - uses: moonrepo/setup-toolchain@");
  setupNode = at fast (lib.hasPrefix "      - uses: actions/setup-node@");
  npmOpenspec = at fast (lib.hasPrefix "      - run: npm install --global @fission-ai/openspec@");
  pick = at fast (l: l == pickStep);
  moonRun = at fast (l: l == runStep);

  download = at conventional (lib.hasInfix "convco-ubuntu.zip\"");
  checksum = at conventional (lib.hasInfix "sha256sum --check --strict");
  unpack = at conventional (lib.hasInfix "unzip ");
  check = at conventional (lib.hasInfix "/convco\" check --ignore-reverts ");

  # The job fast's steps that pick its targets and run them.
  pickStep = "      - run: sh try-again.sh sh fast-targets.sh \"$RUNNER_TEMP/fast-targets\"";
  runStep = "      - run: xargs sh try-again.sh moon run <\"$RUNNER_TEMP/fast-targets\"";
  fastSteps = "${pickStep}\n${runStep}\n";

  # The workflow with its job fast planted to install Nix and run the fast
  # layer in the devenv shell, as it did before; with its job fast planted
  # to pick its tasks with moon run's --query; and with its job
  # conventional planted to run the nixpkgs' convco through try-again.sh.
  plantedFast =
    builtins.replaceStrings
      [ fastSteps ]
      [
        "      - uses: cachix/install-nix-action@v31\n      - run: sh try-again.sh devenv shell -- moon run ':#check-fast'\n"
      ]
      workflow;
  queried = "sh try-again.sh moon run ':#check-fast' --query 'taskTag!=devenv'";
  plantedQuery = builtins.replaceStrings [ fastSteps ] [ "      - run: ${queried}\n" ] workflow;
  plantedConventional =
    builtins.replaceStrings
      [ "      - run: sh try-again.sh curl " ]
      [ "      - run: sh try-again.sh nix shell nixpkgs#convco -c true && curl " ]
      workflow;

  # One tool's version changed, each in a copy of its own of the file CI
  # takes it from, with the one line versionsOff is to give for it and what
  # the file lacked where the copy is the file.
  changed = "0.0.1";
  pinned = binding: builtins.head (pinOf binding devenv ++ [ "" ]);
  inWorkflow = tool: binding: before: {
    workflow =
      builtins.replaceStrings [ "${before}${pinned binding}\n" ] [ "${before}${changed}\n" ]
        workflow;
    inherit toolchains;
    line = "the workflow names ${tool} ${changed}, devenv.nix's ${binding} ${pinned binding}";
    lacked = "the workflow names no ${tool} ${pinned binding}";
  };
  proto = builtins.head (protoOfDevenv devenv ++ [ "" ]);
  copies = {
    "Node.js" = inWorkflow "Node.js" "nodeVersion" "node-version: ";
    OpenSpec = inWorkflow "OpenSpec" "openspecVersion" "@fission-ai/openspec@";
    convco = inWorkflow "convco" "convcoVersion" "CONVCO_VERSION: ";
    proto = {
      inherit workflow;
      toolchains =
        builtins.replaceStrings
          [ "proto:\n  version: '${proto}'\n" ]
          [ "proto:\n  version: '${changed}'\n" ]
          toolchains;
      line = ".moon/toolchains.yml names proto ${changed}, devenv.nix's proto ${proto}";
      lacked = ".moon/toolchains.yml names no proto '${proto}' on the line after proto:";
    };
  };
in
{
  "The workflow's build job" =
    t.expect (flake != [ ]) "the workflow holds no job flake"
    ++ t.expect (has "        os: [ubuntu-latest, macos-latest]" flake) "the job flake runs on no ubuntu-latest and macos-latest"
    ++ t.expect (has "    runs-on: \${{ matrix.os }}" flake) "the job flake runs on no matrix.os"
    ++ t.expect (has "      fail-fast: false" flake) "the job flake's strategy names no fail-fast: false"
    ++ t.expect (has "      - run: sh try-again.sh devenv shell -- moon run nix:build nix:test" flake) "the job flake runs no devenv shell -- moon run nix:build nix:test through try-again.sh"
    ++ t.expect (
      has "  push:" on && has "    branches: [main]" on && has "  pull_request:" on
    ) "the workflow runs on no push to main and pull request: ${builtins.toJSON on}"
    ++ t.expect (!lib.any (lib.hasPrefix "    if:") flake) "the job flake runs on a condition";

  "The workflow's fast job" =
    t.expect (fast != [ ]) "the workflow holds no job fast"
    ++ t.expect (has "        os: [ubuntu-latest, macos-latest]" fast) "the job fast runs on no ubuntu-latest and macos-latest"
    ++ t.expect (has "    runs-on: \${{ matrix.os }}" fast) "the job fast runs on no matrix.os"
    ++ t.expect (has "      fail-fast: false" fast) "the job fast's strategy names no fail-fast: false"
    ++
      t.expect
        (inOrder [
          rustup
          setupToolchain
          setupNode
          npmOpenspec
          pick
          moonRun
        ])
        "the job fast runs no rustup toolchain install, moonrepo/setup-toolchain, actions/setup-node, npm install of OpenSpec, sh fast-targets.sh into $RUNNER_TEMP/fast-targets and moon run over those targets, in that order"
    ++
      t.expect (runQueries workflow == [ ])
        "the job fast picks its tasks with moon run's --query, which picks projects, not tasks: ${builtins.toJSON (runQueries workflow)}"
    ++ t.expect (
      setupToolchain != null
      &&
        builtins.match "      - uses: moonrepo/setup-toolchain@[0-9a-f]{40} # v.*" (
          builtins.elemAt fast setupToolchain
        ) != null
    ) "the job fast takes moonrepo/setup-toolchain pinned by no commit"
    ++ t.expect (
      lineAfter fast setupToolchain 1 == "        with:"
      && lineAfter fast setupToolchain 2 == "          auto-install: true"
    ) "the job fast takes moonrepo/setup-toolchain with no auto-install: true"
    ++ t.expect (
      setupNode != null
      &&
        builtins.match "      - uses: actions/setup-node@[0-9a-f]{40} # v.*" (
          builtins.elemAt fast setupNode
        ) != null
    ) "the job fast takes actions/setup-node pinned by no commit"
    ++ t.expect (
      lineAfter fast setupNode 1 == "        with:"
      && builtins.match "          node-version: [0-9.]+" (toString (lineAfter fast setupNode 2)) != null
    ) "the job fast takes actions/setup-node with no node-version"
    ++ t.expect (
      has "      - uses: actions/cache@v4" fast
      && has "            target" fast
      && has "            ~/.cargo/registry" fast
    ) "the job fast keeps no cache of target and cargo's registry";

  "The workflow's conventional check" =
    t.expect (conventional != [ ]) "the workflow holds no job conventional"
    ++ t.expect (lib.any (
      l: builtins.match "      CONVCO_VERSION: [0-9.]+" l != null
    ) conventional) "the job conventional names no CONVCO_VERSION"
    ++ t.expect (lib.any (
      l: builtins.match "      CONVCO_SHA256: [0-9a-f]{64}" l != null
    ) conventional) "the job conventional names no SHA-256 digest of 64 hex digits as CONVCO_SHA256"
    ++ t.expect (hasInfix "https://github.com/convco/convco/releases/download/v$CONVCO_VERSION/convco-ubuntu.zip\"" conventional) "the job conventional downloads no convco-ubuntu.zip of convco's release at CONVCO_VERSION"
    ++ t.expect (hasInfix "echo \"$CONVCO_SHA256  $RUNNER_TEMP/convco-ubuntu.zip\" | sha256sum --check --strict" conventional) "the job conventional checks the archive against no CONVCO_SHA256 by sha256sum --check --strict"
    ++
      t.expect
        (inOrder [
          download
          checksum
          unpack
          check
        ])
        "the job conventional does not download the archive, check its digest, unpack it and run its convco, in that order"
    ++ t.expect (hasInfix "last=\"$(git tag --list 'v*' --sort=-v:refname | head -n 1)\"" conventional) "the job conventional reads no newest v* tag"
    ++ t.expect (hasInfix "/convco\" check --ignore-reverts \${last:+\"$last..HEAD\"}" conventional) "the job conventional runs no convco check --ignore-reverts from the newest v* tag"
    ++ t.expect (
      !builtins.elem "conventional" (installingNix workflow)
    ) "the job conventional runs nix or names cachix";

  "The workflow's downloads from GitHub" =
    t.expect (
      pick != null
    ) "the job fast runs no sh fast-targets.sh into $RUNNER_TEMP/fast-targets through try-again.sh"
    ++ t.expect (
      moonRun != null
    ) "the job fast runs no moon run over $RUNNER_TEMP/fast-targets through try-again.sh"
    ++ t.expect (lib.all
      (l: !lib.hasInfix "devenv shell --" l || lib.hasInfix "sh try-again.sh devenv shell --" l)
      (fast ++ flake)
    ) "a step of the job fast or flake enters the devenv shell other than through try-again.sh"
    ++ t.expect (hasInfix "      - run: sh try-again.sh curl --fail --silent --show-error --location " conventional) "the job conventional downloads convco other than by curl through try-again.sh"
    ++ t.expect (
      names == [
        "conventional"
        "fast"
        "flake"
      ]
    ) "the workflow's jobs are ${builtins.toJSON names}, not fast, flake and conventional alone"
    ++ t.expect (
      !lib.any (l: lib.hasPrefix "concurrency:" l || lib.hasPrefix "    concurrency:" l) lines
    ) "the workflow names a concurrency group";

  "Only the workflow's flake job installs Nix" =
    let
      found = installingNix workflow;
    in
    t.expect (
      found == [ ]
    ) "the jobs ${builtins.toJSON found} install Nix, take a Nix cache, or run nix or devenv";

  "A workflow job that installs Nix" =
    let
      fastFound = installingNix plantedFast;
      conventionalFound = installingNix plantedConventional;
    in
    t.expect (
      plantedFast != workflow
    ) "the planted job fast was not planted: the workflow holds no lines ${fastSteps}"
    ++
      t.expect (fastFound == [ "fast" ])
        "a job fast that takes cachix/install-nix-action and runs devenv shell is found as ${builtins.toJSON fastFound}, not fast"
    ++
      t.expect (plantedConventional != workflow)
        "the planted job conventional was not planted: the workflow downloads nothing by sh try-again.sh curl"
    ++
      t.expect (conventionalFound == [ "conventional" ])
        "a job conventional that runs nix through try-again.sh is found as ${builtins.toJSON conventionalFound}, not conventional";

  "A fast job that picks its tasks with moon run's --query" =
    let
      found = runQueries plantedQuery;
    in
    t.expect (
      plantedQuery != workflow
    ) "the planted job fast was not planted: the workflow holds no lines ${fastSteps}"
    ++
      t.expect (found == [ queried ])
        "a job fast that runs ${queried} is found as ${builtins.toJSON found}, not as picking its tasks with moon run's --query";

  "The workflow's versions are devenv.nix's" =
    let
      off = versionsOff workflow toolchains devenv;
    in
    t.expect (off == [ ]) (lib.concatStringsSep "; " off);

  "A workflow version that is not devenv.nix's" = lib.concatLists (
    lib.mapAttrsToList (
      tool: copy:
      let
        off = versionsOff copy.workflow copy.toolchains devenv;
      in
      t.expect (
        copy.workflow != workflow || copy.toolchains != toolchains
      ) "the copy with ${tool}'s version changed was not changed: ${copy.lacked}"
      ++ t.expect (
        off == [ copy.line ]
      ) "the copy with ${tool} ${changed} is found as ${builtins.toJSON off}, not ${copy.line}"
    ) copies
  );
}
