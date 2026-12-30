{ pkgs, ... }:
let
  # treefmt's rustfmt: rustup's proxy, which runs the toolchain
  # rust-toolchain.toml names, the version .prototools pins, and installs
  # its rustfmt where a host's toolchain lacks it, so treefmt and the
  # crates' format tasks run one rustfmt (tools-at-their-pinned-versions).
  rustfmt = pkgs.writeShellApplication {
    name = "rustfmt";
    runtimeInputs = [ pkgs.rustup ];
    text = ''exec rustfmt "$@"'';
  };
in
{
  # A tracked file no formatter claims and no exclude names fails the check
  # (each-tracked-file-has-a-formatter): a new file type is decided in the
  # change that adds it.
  settings.on-unmatched = "fatal";

  # What no formatter owns, each with its reason
  # (each-tracked-file-has-a-formatter).
  settings.excludes = [
    # Markdown: the pages, the READMEs, the records and the specs are kept
    # by their writers, and no task reads one for its words or its form
    # (flumes-tasks-read-no-markdown-and-its-writers-keep-what-a-page-says).
    "*.md"
    "*.mdx"
    # Written by cargo, devenv and bun in their own layouts.
    "*.lock"
    # Claude Code's project files, as devenv writes them from devenv.nix.
    ".mcp.json"
    ".claude/settings.json"
    # Drawn images and rendered diagrams; no formatter keeps them stable.
    "*.svg"
    # Vale's own configuration and word list, which no formatter reads.
    ".vale.ini"
    "styles/config/vocabularies/**"
    # git's own configuration syntax, which no formatter here reads: the
    # fence of each test's git.
    "tests/git-fence.gitconfig"
    # Lists in gitignore syntax.
    ".gitignore"
    ".worktreeinclude"
    # flume's two licences, each licence's text as its steward gives it,
    # with MadSwan LLC's copyright line in LICENSE-MIT
    # (each-tool-is-licensed-mit-or-apache-2-0;
    # each-tools-copyright-line-names-madswan-llc).
    "LICENSE-MIT"
    "LICENSE-APACHE"
    # The site's components: Biome formats only an .astro file's
    # frontmatter, and only experimentally.
    "site/**/*.astro"
    # Claude Code's transcripts and screens, kept as the pinned release
    # wrote them for the agent profile's and the plugin's tests; a
    # formatter would rewrite what the readings are checked against.
    "crates/flume/tests/profiles/fixtures/**"
    "plugins/claude/tests/fixtures/**"
    # The engine's own declarations, as the pinned Claude Code writes them,
    # compared byte for byte (plugins/claude/tests/engine-types.sh).
    "plugins/claude/engine-types/**"
    # The Rust that weir's generator writes from the schemas of flume's two
    # stores, held byte for byte to what it writes by flume-events' test
    # (each-stores-events-have-one-schema-and-one-generator).
    "crates/flume-events/src/generated/*"
    "crates/flume-events/src/generated-host/*"
    # The Rust that weir's generator writes from the schema of flume host's
    # socket, held byte for byte to what it writes by flume-host-socket's
    # test (each-stores-events-have-one-schema-and-one-generator).
    "crates/flume-host-socket/src/generated/*"
    # The table of cases that every judge of a question shares, a copy byte
    # for byte of the one beside the form's own schema
    # (a-question-has-one-form-in-each-store-and-on-each-page).
    "crates/flume-events/tests/events/question-cases.json"
    # What a local settings file at fault is answered with, compared byte for
    # byte by the table of cases in crates/flume/src/host/config.rs.
    "crates/flume/src/host/left_out.txt"
    # The files the flake's module renders, compared byte for byte by
    # nix:test (nix/tests/file.nix) and read whole by flume:test.
    "nix/tests/files/**"
    # Build outputs and caches.
    "target/**"
    ".devenv/**"
    ".moon/cache/**"
    "site/node_modules/**"
    "site/dist/**"
    "site/.astro/**"
    # The design models, in Allium: Allium has no formatter; models:typecheck
    # runs its checker over each model.
    "*.allium"
    # The drawing of the structure: root:lint-structure checks its format with
    # LikeC4's own formatter.
    "*.c4"
  ];

  programs.rustfmt.enable = true;
  programs.rustfmt.edition = "2021";
  programs.rustfmt.package = rustfmt;

  programs.deadnix.enable = true;
  programs.nixfmt.enable = true;
  settings.formatter.deadnix.pipeline = "nix";
  settings.formatter.deadnix.priority = 1;
  settings.formatter.nixfmt.pipeline = "nix";
  settings.formatter.nixfmt.priority = 2;

  # shellcheck lints the shell scripts, then shfmt lays them out.
  programs.shellcheck.enable = true;
  programs.shfmt.enable = true;
  programs.shfmt.indent_size = 2;
  settings.formatter.shellcheck.pipeline = "shell";
  settings.formatter.shellcheck.priority = 1;
  settings.formatter.shfmt.pipeline = "shell";
  settings.formatter.shfmt.priority = 2;
  # The herdr plugin's stand-ins: #!/bin/sh scripts with no extension.
  settings.formatter.shellcheck.includes = [ "plugins/herdr/tests/fake/*" ];
  settings.formatter.shfmt.includes = [ "plugins/herdr/tests/fake/*" ];

  # .prototools is TOML, under a name with no extension.
  programs.taplo.enable = true;
  settings.formatter.taplo.includes = [ ".prototools" ];
  programs.yamlfmt.enable = true;
  programs.yamlfmt.settings.formatter = {
    type = "basic";
    retain_line_breaks_single = true;
  };
  # The pool's two workflows stay as `sluice init actions` writes them:
  # yamlfmt moves the comments that open and close the room for the
  # repository's own steps, and sluice then reads the workflow as one it
  # does not write. actionlint still reads both.
  settings.formatter.yamlfmt.excludes = [
    ".github/workflows/sluice.yml"
    ".github/workflows/sluice-pr.yml"
  ];

  # Biome formats and lints the TypeScript, JavaScript, CSS and JSON in
  # one pass (`biome check`), its recommended rules and nothing more; a
  # lint error fails `treefmt --ci`. Its settings are here, not in a
  # biome.json, since treefmt-nix hands Biome a generated one.
  programs.biome.enable = true;
  programs.biome.formatCommand = "check";
  programs.biome.settings = {
    formatter = {
      indentStyle = "space";
      indentWidth = 2;
      lineWidth = 100;
    };
    javascript.formatter = {
      quoteStyle = "double";
      trailingCommas = "all";
      semicolons = "always";
    };
    json.formatter.trailingCommas = "none";
    linter.rules.recommended = true;
  };
  # actionlint reads the workflows' keys and expressions, which yamlfmt
  # only lays out.
  programs.actionlint.enable = true;
}
