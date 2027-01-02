# services.flume, the options both modules share, as Boomdrive's
# nix/modules/options.nix shares its own, given the flake's own `packages`:
# flume's package, the flake's own for the host's system, and `settings`,
# flume's managed file, each key under the name the file gives it
# (each-tools-module-writes-its-own-file-from-one-option-per-key).
# `settings` is free-form TOML (RFC 42). It declares the tables and keys
# of flume's file that have one type and that flume reads at the module's
# revision. A stream's `points` and `pace` and `host.terminal` are not
# declared, and pass as written. A label's `reserve` and `keep_free`, the
# words its table gave before `owed` and `reserved`, and a `stream` or a
# `label` in a kind's, a repository's or a repository's kind's table,
# which the host's selectors give, pass undeclared for flume to refuse. Each number's option says what it counts, its range and
# what holds when it is unset. Each declared key and table is null unless
# set and left out of the file, so flume's own default holds; a key the
# module does not declare passes to the file, and flume judges it. Each
# table of named entries merges across modules, and `selectors` holds
# every module's selectors. `sources` is the host's
# sources of kinds, each the file `sources/<source>.toml` beside
# config.toml, each key under the name that file gives it
# (a-hosts-sources-declare-where-its-packages-lie-and-holding-one-runs-nothing):
# `kinds_dir`, required, and `roles`, each an absolute path or one under
# `~`, and any other key free-form, for flume to judge. A string shaped as
# a credential by flume's own shapes, in `settings` or in a source, fails
# evaluation, since the files are in the store, which every user reads. A
# source's name that flume would refuse or pass over fails evaluation too,
# since it is the file's name.
{ packages }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  inherit (lib) mkOption types;
  cfg = config.services.flume;
  toml = (pkgs.formats.toml { }).type;
  credential = import ./credential.nix { inherit lib; };

  inherit (pkgs.stdenv.hostPlatform) system;
  set =
    packages.${system}
      or (throw "the flume flake gives no package for ${system}: it gives ${lib.concatStringsSep ", " (builtins.attrNames packages)}");

  unset =
    type: description:
    mkOption {
      type = types.nullOr type;
      default = null;
      inherit description;
    };
  # A table of the file: its declared keys, and any other key free-form.
  table =
    options:
    types.submodule {
      freeformType = toml;
      inherit options;
    };
  # A table of named tables, `[streams.<stream>]` and the like.
  tables = options: types.attrsOf (table options);

  unsigned = types.ints.unsigned;
  positive = types.ints.positive;
  # A length of time as flume reads `ends_expire`: `<n>s`, `<n>m`, `<n>h`,
  # `<n>d` or `<n>w`, `<n>` from 1.
  span = types.strMatching "0*[1-9][0-9]*[smhdw]";
  # A path on the host as a source's file, `host.clones` and
  # `host.main_checkouts` name one, and
  # as flume reads it: absolute, or under `~`.
  located = types.strMatching "/.*|~|~/.*";
  # Kinds as `host.kinds` lists them, one at least: each its source and its
  # name, as `flume/fix`, or its version too, as `flume/fix@3`.
  kindsListed = types.nonEmptyListOf (
    types.strMatching "[A-Za-z0-9_-]+/[A-Za-z0-9_-]+(@[1-9][0-9]*)?"
  );
  view = types.enum [
    "terminal"
    "app"
  ];
  # A length of time as flume reads `keep_open` and `hibernate_after`: a
  # whole number and one unit.
  time = types.strMatching "[0-9]+[smhdw]";
  # An agents table: its two times, `memories` and `more`, the keys of that
  # table alone, and every other key free-form, a stage's own table and a
  # stream's among them.
  agentsTable =
    more:
    unset
      (table (
        {
          keep_open = unset time "How long an agent that stops short is kept open for an answer, as `90s`, `30m`, `2h`, `1d` or `1w`, `0s` keeping none; the next layer's where unset, flume's one hour last.";
          hibernate_after = unset time "How long a conversation that its kind hibernates may idle first, as `90s`, `30m`, `2h`, `1d` or `1w`, `0s` never hibernating it on its idling; the next layer's where unset, flume's one hour last.";
          memories =
            unset
              (types.enum [
                "off"
                "program"
              ])
              "Whether the agents read and save the notes their program keeps between sessions: `off`, neither, or `program`, as the program does by itself; the next layer's where unset, flume's `off` last.";
        }
        // more
      ))
      "An agents table, free-form whole: flume reads and judges its keys at each start (32, 195 to 198). Its `keep_open` is how long an agent that stops short is kept open for an answer, `<n>s` seconds, `<n>m` minutes, `<n>h` hours, `<n>d` days or `<n>w` weeks, `0s` keeping none; flume's one hour where every layer leaves it unset (198).";
  agents = agentsTable { };
  # A collector on the host's loopback, as flume reads one: `http://`,
  # `localhost`, an address of 127.0.0.0/8 or `[::1]`, a port, and at most
  # a path.
  collector = types.strMatching "http://(localhost|127[.][0-9]{1,3}[.][0-9]{1,3}[.][0-9]{1,3}|[[]::1[]]):[0-9]{1,5}(/[^?#@ ]*)?";
  # A version as flume reads one in `[set]`, version 5's form of flume
  # host's socket: 1 to 64 characters, a digit first, then letters,
  # digits, `.`, `+`, `_` and `-`.
  version = types.strMatching "[0-9][0-9A-Za-z.+_-]{0,63}";

  stream = {
    max_agents = unset positive "The stream's agents running at once, within the host's bound, a whole number from 1; the host's bound alone where unset (70, 143).";
    priority = unset types.int "The stream's priority among streams, a whole number, negative allowed, a stream of higher priority starting first; flume's 0 where unset (143).";
    pool = unset types.str "The pool the stream's agents start under; the host's where unset.";
    threshold = unset (types.ints.between 1 100) "A whole percent, from 1 to 100, of any of the usage windows of an account of the stream's pool, past which the account takes no new start of the stream's agents until that window resets; the pool's threshold alone holds where unset (185).";
    session = unset types.str "The terminal session the stream's agents open in; the stream's name where unset.";
    multiplexer = unset types.str "The terminal profile the stream binds; the host's where unset.";
    terminal_app = unset types.str "The window profile the stream binds; the host's where unset.";
    title = unset types.str "The title of the stream's window; the stream's name where unset.";
    view = unset view "How the stream's agents are shown, `terminal` or `app`; the host's where unset.";
    labels = unset (tables {
      owed = unset unsigned "The stream's agents the label's places are first in line for, lent while it has nothing waiting, a whole number of agents from 0; flume's 0 where unset (181).";
      reserved = unset unsigned "Of the agents the label is owed, those held for it alone, never lent, a whole number of agents from 0 and no more than `owed`; flume's 0 where unset (181).";
    }) "Each label's share of the stream's agents, `[streams.<stream>.labels.<label>]` (180, 181).";
    kinds = unset (tables {
      session = unset types.str "The session the kind's agents open in.";
      stages = unset (tables {
        session = unset types.str "The session the stage's agents open in.";
      }) "The session each stage of the kind opens in.";
    }) "The session the stream names for a kind, `[streams.<stream>.kinds.<kind>]` (199).";
  };

  account = {
    name = unset types.str "The account's name, one of its pool's.";
    program = unset types.str "The agent program the account runs.";
    env = unset (types.attrsOf types.str) "The account's environment, each value as written, a variable of the host user's login environment named by `$NAME` (29). It holds no credential.";
    max_agents = unset positive "The agents running under the account at once, a whole number from 1; no bound of its own where unset (144).";
    usage = unset types.str "The path of the host's own reading of the account, `{read_at, windows}`, each window `{name, used, resets_at}`; `~` and `$NAME` read against the host user's login environment. flume reads it at each choice and in status, and takes it where it is newer than a session's report; no host's reading where unset (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).";
  };

  pool = {
    strategy = unset (types.enum [
      "fill-first"
      "least-busy"
      "most-left"
    ]) "How the pool chooses an account for a start.";
    threshold = unset (types.ints.between 1 100) "A whole percent, from 1 to 100, of any of an account's usage windows, past which the account takes no new start until that window resets; flume's 100 where unset (an-account-past-its-threshold-takes-no-new-start).";
    accounts = unset (types.listOf (table account)) "The pool's accounts, in order.";
  };

  kind = {
    inherit agents;
  };

  # A selector of `[[selectors]]`: its match and what it gives
  # (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
  selector = {
    match =
      unset
        (table {
          repository = unset types.str "The repository the selector matches: its address, `<owner>/<name>` as its clone's origin gives it on its forge, matched exactly where any selector names that address, else its folder, a leading `~` the home.";
          kind = unset types.str "The kind the selector matches, by its name.";
        })
        "The places the selector gives to, `[selectors.match]`: those of `repository`, of `kind`, or of `kind` in `repository`; flume refuses a match that names neither, and two selectors of one match.";
    stream = unset types.str "The stream a place the selector matches runs in, where its launch names none (143).";
    label = unset types.str "The label a place the selector matches carries, read at each start, one word of letters, digits, `-` and `_` (180).";
  };

  # Each string of `value`, at `named`, read with the name of the key whose
  # value it is, a list's items with the list's, by its path where flume's
  # shapes read it as a credential.
  key = name: if builtins.match "[A-Za-z0-9_-]+" name != null then name else builtins.toJSON name;
  credentials =
    named: name: value:
    if builtins.isString value then
      lib.optional (credential.shaped name value) named
    else if builtins.isAttrs value && !(value ? outPath) then
      lib.concatLists (lib.mapAttrsToList (inner: credentials "${named}.${key inner}" inner) value)
    else if builtins.isList value then
      lib.concatLists (lib.imap0 (i: credentials "${named}[${toString i}]" name) value)
    else
      [ ];
  found =
    credentials "services.flume.settings" "" cfg.settings
    ++ lib.concatLists (
      lib.mapAttrsToList (name: credentials "services.flume.sources.${key name}" "") cfg.sources
    );

  # Why flume takes no source of the name `name`, or null when it takes
  # it: a source's name is a name as weir reads one
  # (`weir_kinds::check_name`), and none of the sources of flume's own
  # kinds, the repository's and a launch's (`source_fault`).
  reserved = {
    flume = "flume's own kinds";
    repo = "the repository's kinds";
    launch = "a launch's kinds";
  };
  nameFault =
    name:
    if builtins.match "[A-Za-z0-9_-]+" name == null then
      "is no source's name: a source's name is one or more ASCII letters, digits, `_` and `-` (weir C.4), since it is the name of its file in ~/.config/flume/sources/, which flume reads and the activation links"
    else if reserved ? ${name} then
      "is the source of ${reserved.${name}}, which no host declares (154, 191): name the source otherwise"
    else
      null;
in
{
  options.services.flume = {
    enable = lib.mkEnableOption "flume, installed with its managed file written from `settings`";

    package = mkOption {
      type = types.nullOr types.package;
      default = set.flume;
      defaultText = lib.literalExpression "flume.packages.\${pkgs.stdenv.hostPlatform.system}.flume";
      description = "flume, put in the system profile; `null` installs none, and the file is still written.";
    };

    settings = mkOption {
      type = table {
        host = unset (table {
          max_agents = unset positive "The agents of flume's places running at once on the host, every caller's and stream's together, a whole number from 1; no bound where unset (70).";
          ends_expire = unset span "How long an end stays pending for a recipient before status shows it expired, `<n>s` seconds, `<n>m` minutes, `<n>h` hours, `<n>d` days or `<n>w` weeks, `<n>` from 1; flume's `168h` where unset (43, C.7).";
          max_settles = unset positive "The places flume host's watch settles at once, each in its own task, a whole number from 1; flume's 8 where unset. A place past it waits for a settle to end, and a place whose settle runs is passed over until it ends. The managed layer alone gives it, so the module writes it and a local layer that sets it is not taken (C.7).";
          multiplexer = unset types.str "The terminal profile the host binds; the printed command where unset (190).";
          pool = unset types.str "The host's own pool (144).";
          terminal_app = unset types.str "The window profile the host binds; the printed window where unset (188).";
          view = unset view "How the host's streams are shown, `terminal` or `app` (186).";
          pin = unset (types.listOf types.str) "The keys the local layer may not set, each a dotted key (C.7).";
          fetcher = unset types.str "The profile of the host's fetcher, through which each act reads its base and a launch records a default branch its copy lacks: `git`, flume fetching for itself at a launch alone, one time in each floor of 10 seconds, or `sluice`, which a host whose sluice host answers the head ask names, sluice host then fetching for every act. flume fetches for itself at a launch alone where unset. The managed layer alone gives it, so the module writes it and a local layer that sets it is not taken (C.7).";
          clones = unset located "The root of the host's one clone of each repository, the bare repository `<clones>/<owner>/<name>/<name>.git`, an absolute path or one beginning `~`, the home; flume host finds the repository of a launch the cloud offers there alone. None where unset, and the host then lacks the repository of every offer. The managed layer alone gives it, so the module writes it and a local layer that sets it is not taken (C.7).";
          main_checkouts = unset located "The root of each drive's main checkouts, the checkout `<main_checkouts>/<owner>/<name>` of each repository a drive keeps, and of each drive's VS Code workspace beside them where the host's own host.toml asks, an absolute path or one beginning `~`, the home. flume host keeps none where unset. The managed layer alone gives it, so the module writes it and a local layer that sets it is not taken (C.7).";
          kinds =
            unset
              (table {
                only = unset kindsListed "The kinds that the host takes, and no other: a kind that is not named is refused, one added later too.";
                except = unset kindsListed "The kinds that the host does not take: a kind that is not named is taken, one added later too.";
              })
              "Which kinds of work the host takes, whatever a repository or the cloud asks for: `only` or `except`, one of the two, each kind its source and its name, as `flume/fix`, for each of its versions, or its version too, as `flume/fix@3`, for that one alone. Every kind is taken where unset. The managed layer alone gives it, so the module writes it and a local layer that sets it is not taken (C.7).";
          inbox = unset types.str "The profile of the host's inbox, which keeps each follow of a drive whose sources the host runs, `sources`, as a source of the drive's settings: `millpond`, which reads and records the drive's settings with `millpond settings`. None where unset, and the host keeps no drive's follows; a `sources` that names a drive while it is unset is refused. The managed layer alone gives it, so the module writes it and a local layer that sets it is not taken (C.7).";
          sources = unset (types.listOf types.str) "The ids of the drives whose sources this host runs: each follow of a drive named here becomes a source of the drive's settings on this host, through the host's inbox, `inbox`, and a follow that ends leaves it. The configurer names each drive on one host of the drive. None where unset, and the host records no drive's follows. The managed layer alone gives it, so the module writes it and a local layer that sets it is not taken (C.7).";
        }) "`[host]`.";
        streams = unset (tables stream) "The host's streams, `[streams.<stream>]` (143).";
        pools = unset (tables pool) "The host's pools, `[pools.<pool>]` (144).";
        selectors = unset (types.listOf (table selector)) "The host's selectors, each a `[[selectors]]` section, which give each place its stream and its label in one order: the first selector that gives each, the one for its repository and kind, then the one for its kind, then the one for its repository, whatever their order here. Every module's selectors are written; a match two of them give is refused by flume (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).";
        kinds = unset (tables kind) "Each kind's agents' settings in every repository, `[kinds.<kind>]`.";
        repositories =
          unset
            (tables {
              inherit agents;
              kinds = unset (tables kind) "Each kind's agents' settings in the repository.";
            })
            "Each repository's agents' settings, `[repositories.\"<repository>\"]`, its key an address, `<owner>/<name>`, or a folder, as written.";
        agents = agentsTable {
          servers =
            unset
              (types.enum [
                "listed"
                "account"
              ])
              "Whose setup each agent of the host starts with: `listed`, what its stage and its repository name, or `account`, its person's own whole; flume's `listed` where unset.";
        };
        plugins = unset (types.attrsOf (types.strMatching "/.*")) "Where each plugin stands on the host, `[plugins]`: the absolute path of its folder by the plugin's name, which a kind or a repository names.";
        context =
          unset
            (tables {
              run = unset (types.nonEmptyListOf types.str) "The command that prints the text, its program by its name or its whole path; it reads the entry that a stage lists and the names of the work's rules as JSON on its standard input. A source gives one of `run` and `file`.";
              file = unset types.str "The file that holds the text: an absolute path, one under `~`, or one relative to the configuration's folder.";
              plugin = unset types.str "The plugin that comes with the source, which goes to a stage that asks the source and to no other.";
            })
            "Each source of context that the host names, `[context.<name>]`, which a stage's `context` asks by its name; a repository's of the same name stands over it.";
        telemetry =
          unset
            (table {
              send = unset types.bool "Whether flume sends telemetry; false where unset (216).";
              collector = unset collector "The collector flume sends to: `http://`, a host of the loopback, a port and at most a path; a table that sends names one (216, C.7).";
              service = unset types.str "The service flume sends as; `flume` where unset.";
              traces = unset types.bool "Whether flume sends traces; true where unset.";
              metrics = unset types.bool "Whether flume sends metrics; true where unset.";
              logs = unset types.bool "Whether flume sends logs; true where unset.";
              attributes = unset (types.attrsOf types.str) "The attributes flume's resource names beside its own, each a string; none shaped as a credential.";
            })
            "`[telemetry]`, the managed layer's alone: whether flume sends a place's trace, its records and its metrics, and to which collector on the host's loopback (216, C.7).";
        set =
          unset
            (table {
              version = mkOption {
                type = version;
                description = "The set's version, as the set names it: 1 to 64 characters, a digit first, then letters, digits, `.`, `+`, `_` and `-`. A `[set]` that gives none is refused (C.7).";
              };
              tools = unset (types.attrsOf version) "Each tool of the set by its name, with its version, each version of the form `version` takes; no tool where unset. flume refuses a name that is not 1 to 64 lowercase letters, digits and `-`, a letter or a digit first, and more than 63 tools other than `flume`; a `flume` named here is passed over, since flume's own version is the one its package names (C.7).";
            })
            "`[set]`, the managed layer's alone: the set of tools that the host runs together with flume, as the configurer that installed them writes it, with the set's version and each tool's, which flume host tells the cloud of each account it is attached to. The set's module writes it; a local layer that sets any key of it is not taken (C.7).";
      };
      default = { };
      description = "flume's managed file, `~/.config/flume/config.toml`, each key named as the file names it (C.7), rendered at evaluation. It holds no credential: name a variable of the host user's login environment by `$NAME` in its place.";
    };

    sources = mkOption {
      type = types.attrsOf (table {
        kinds_dir = mkOption {
          type = located;
          description = "Where the source's packages lie, an absolute path or one under `~` (191).";
        };
        roles = unset located "The source's roles file, an absolute path or one under `~`, which the source's own tool writes (193).";
      });
      default = { };
      example = lib.literalExpression ''{ acme.kinds_dir = "~/.local/share/flume/kinds/acme"; }'';
      description = "The host's sources of kinds, each the file `~/.config/flume/sources/<source>.toml`, each key named as the file names it (191, C.7), rendered at evaluation and linked by the activation. A source's name is ASCII letters, digits, `_` and `-`, and not `flume`, `repo` or `launch`. It holds no credential. The roles file and the packages it names are the source's own tool's, which the module never writes.";
    };
  };

  config = lib.mkIf cfg.enable {
    assertions = [
      {
        assertion = found == [ ];
        message = "${builtins.head found} is shaped as a credential: flume's file is in the store, which every user reads, so it holds none. Name a variable of the host user's login environment in its place, as `$NAME`, which flume reads at each start (29).";
      }
    ]
    ++ lib.mapAttrsToList (name: _: {
      assertion = nameFault name == null;
      message = "services.flume.sources.${key name} ${toString (nameFault name)}.";
    }) cfg.sources;
  };
}
