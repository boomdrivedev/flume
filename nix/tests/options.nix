# The module's settings, over options.nix evaluated alone beside a
# system's `assertions`: every key renders its file, and only the keys
# flume reads are declared, an account's `usage` among them
# (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
# An undeclared key passes as written, a kind's `stream` among them for
# flume to refuse, two modules' tables merge into one file and their
# selectors into one list, a selector renders as its `[[selectors]]`
# section, and a string shaped as a credential fails, naming its path and
# never its value. `host.clones`, the root of the host's clones, is
# written under `[host]` where set and left out where unset, and a root
# flume refuses fails. `host.main_checkouts`, the root of the main
# checkouts, is written under `[host]` where set and left out where unset.
# `host.inbox` and `host.sources` are written under
# `[host]` where set and left out where unset. A source of `sources` passes an undeclared key to its
# file as written, and a token in it fails the same way, and a source's
# name flume would refuse fails, naming its option and why. A mistyped
# key's failure is read by its words in nix/tests/scripts.sh.
t:
let
  inherit (t) lib;
  toml = import ../modules/toml.nix { inherit lib; };
  pkgs = t.inputs.nixpkgs.legacyPackages.x86_64-linux;
  every = import ./every-key.nix;

  # options.nix enabled with each of `given`'s modules beside a system's
  # `assertions`, and each of `modules`.
  evaluate =
    modules:
    lib.evalModules {
      modules = [
        (import ../modules/options.nix { inherit (t.outputs) packages; })
        {
          options.assertions = lib.mkOption {
            type = lib.types.listOf lib.types.unspecified;
            default = [ ];
          };
        }
        {
          _module.args = { inherit pkgs; };
          services.flume.enable = true;
        }
      ]
      ++ modules;
    };
  evaluated = given: evaluate (map (settings: { services.flume = { inherit settings; }; }) given);
  failures =
    given: map (a: a.message) (lib.filter (a: !a.assertion) (evaluated given).config.assertions);

  # The same with `sources` set, and the text of its source `name`.
  sourced = sources: evaluate [ { services.flume = { inherit sources; }; } ];
  sourceFailures =
    sources: map (a: a.message) (lib.filter (a: !a.assertion) (sourced sources).config.assertions);
  sourceText =
    sources: name:
    toml.render "services.flume.sources.${name}"
      (sourced sources).config.services.flume.sources.${name};
  text = given: toml.text (evaluated given).config.services.flume.settings;

  # The options `settings` declares, and those a table of it declares.
  declared = (evaluated [ ]).options.services.flume.settings.type.getSubOptions [ ];
  within = option: option.type.getSubOptions [ ];
  hostKeys = within declared.host;
  streamKeys = within declared.streams;
  labelKeys = within streamKeys.labels;
  poolKeys = within declared.pools;
  accountKeys = within poolKeys.accounts;
  selectorKeys = within declared.selectors;
  matchKeys = within selectorKeys.match;
  kindKeys = within declared.kinds;
  repoKeys = within declared.repositories;
  repoKindKeys = within repoKeys.kinds;
  # Whether `keys`, a table's options, declare neither `stream` nor
  # `label`, which the host's selectors give.
  givesNoStreamOrLabel = keys: !(keys ? stream) && !(keys ? label);

  # Each number's option, by its name, with the words of its range and
  # `unset`, which its description holds: each number's description says
  # its unit, its range and what holds when it is unset.
  time = [
    "seconds"
    "minutes"
    "hours"
    "days"
    "weeks"
  ];
  numbers = [
    {
      name = "host.max_agents";
      option = hostKeys.max_agents;
      words = [ "from 1" ];
    }
    {
      name = "host.ends_expire";
      option = hostKeys.ends_expire;
      words = time;
    }
    {
      name = "host.max_settles";
      option = hostKeys.max_settles;
      words = [ "from 1" ];
    }
    {
      name = "a stream's max_agents";
      option = streamKeys.max_agents;
      words = [ "from 1" ];
    }
    {
      name = "a stream's priority";
      option = streamKeys.priority;
      words = [
        "whole number"
        "higher"
      ];
    }
    {
      name = "a label's owed";
      option = labelKeys.owed;
      words = [ "from 0" ];
    }
    {
      name = "a label's reserved";
      option = labelKeys.reserved;
      words = [ "from 0" ];
    }
    {
      name = "a stream's threshold";
      option = streamKeys.threshold;
      words = [ "1 to 100" ];
    }
    {
      name = "a pool's threshold";
      option = poolKeys.threshold;
      words = [ "1 to 100" ];
    }
    {
      name = "an account's max_agents";
      option = accountKeys.max_agents;
      words = [ "from 1" ];
    }
    {
      name = "the agents table";
      option = declared.agents;
      words = time;
    }
  ];
  says =
    number:
    lib.concatMap (
      word:
      t.expect (lib.hasInfix word number.option.description) "${number.name}'s description says not ${word}: ${number.option.description}"
    ) (number.words ++ [ "unset" ]);

  undeclared = [
    {
      host.terminal = "printed";
      streams.work.points = 8;
    }
  ];
  merged = [
    {
      selectors = [
        {
          match.repository = "acme/acme";
          stream = "work";
        }
      ];
      streams.work.max_agents = 5;
    }
    {
      selectors = [
        {
          match.kind = "fix";
          label = "operation";
        }
      ];
    }
  ];
  mergedRead = builtins.fromTOML (text merged);

  # host-module's "A selector rendered" and "A kind's stream passes
  # undeclared".
  oneSelector = [
    {
      selectors = [
        {
          match = {
            repository = "acme/acme";
            kind = "fix";
          };
          stream = "work";
        }
      ];
    }
  ];
  kindsStream = [ { kinds.fix.stream = "work"; } ];

  # The root of the host's clones, named under the home and absolute, and
  # a `[host]` that names none.
  homed = t.rooted.settings.host.clones;
  rooted = given: text [ { host.clones = given; } ];
  unrooted = builtins.fromTOML (text [ { host.max_agents = 4; } ]);
  # A host that runs the sources of one drive, through the millpond inbox.
  followed = {
    host.inbox = "millpond";
    host.sources = [ "drv-a" ];
  };
  # Each root flume refuses, as nix/tests/fails.nix's clonesUnderNoHome
  # reads one's failure by its words.
  unrootable = [
    "repositories"
    "~other/repositories"
    3
  ];

  token = "sk-ant-oat01-a1B2c3D4e5F6g7H8i9J0a1B2c3D4e5F6g7H8i9J0";
  withEnv = value: [ { pools.work.accounts = [ { env.CLAUDE_CODE_OAUTH_TOKEN = value; } ]; } ];
  tokenAt = "services.flume.settings.pools.work.accounts[0].env.CLAUDE_CODE_OAUTH_TOKEN";
  refused = toString (failures (withEnv token));

  shelved.acme = {
    kinds_dir = "/opt/kinds/acme";
    shelf = "upper";
  };
  tokened.acme = {
    kinds_dir = "/opt/kinds/acme";
    inherit token;
  };
  tokenRefused = toString (sourceFailures tokened);

  # Each name flume refuses, by its option as the failure names it, and
  # why.
  refusedNames = {
    flume = {
      option = "services.flume.sources.flume";
      why = "flume's own kinds";
    };
    repo = {
      option = "services.flume.sources.repo";
      why = "the repository's kinds";
    };
    launch = {
      option = "services.flume.sources.launch";
      why = "a launch's kinds";
    };
    ".acme" = {
      option = ''services.flume.sources.".acme"'';
      why = "ASCII letters, digits, `_` and `-`";
    };
    "ac.me" = {
      option = ''services.flume.sources."ac.me"'';
      why = "ASCII letters, digits, `_` and `-`";
    };
    "a/b" = {
      option = ''services.flume.sources."a/b"'';
      why = "ASCII letters, digits, `_` and `-`";
    };
  };
  named = name: { ${name}.kinds_dir = "/opt/kinds"; };
  nameRefused =
    name:
    let
      inherit (refusedNames.${name}) option why;
      said = sourceFailures (named name);
    in
    t.expect (builtins.length said == 1)
      "the source ${builtins.toJSON name} fails ${toString (builtins.length said)} assertions: ${toString said}"
    ++ t.expect (lib.any (lib.hasInfix option) said) "the source ${builtins.toJSON name}'s failure names no ${option}: ${toString said}"
    ++ t.expect (lib.any (lib.hasInfix why) said) "the source ${builtins.toJSON name}'s failure says not why, ${why}: ${toString said}";
in
{
  "Every key renders its file through the options" =
    t.expect (failures [ every ] == [ ]) "every-key's settings fail: ${toString (failures [ every ])}"
    ++
      t.expect (text [ every ] == builtins.readFile ./files/every-key.toml)
        "every-key's settings through the options render ${
          builtins.toJSON (text [ every ])
        }, not nix/tests/files/every-key.toml";

  "The default settings" = t.expect (
    text [ ] == builtins.readFile ./files/empty.toml
  ) "the default settings render ${builtins.toJSON (text [ ])}, not nix/tests/files/empty.toml";

  "A mistyped declared key" = t.expect (
    !(builtins.tryEval (text [ { streams.work.max_agents = "five"; } ])).success
  ) "settings.streams.work.max_agents = \"five\" evaluates";

  "A bound of zero" =
    t.expect (
      !(builtins.tryEval (text [ { host.max_agents = 0; } ])).success
    ) "settings.host.max_agents = 0 evaluates"
    ++ t.expect (
      !(builtins.tryEval (text [ { streams.work.max_agents = 0; } ])).success
    ) "settings.streams.work.max_agents = 0 evaluates";

  # host-module's "A time with no unit", whose failure
  # nix/tests/scripts.sh reads by its words.
  "A time with no unit" =
    t.expect (
      !(builtins.tryEval (text [ { host.ends_expire = "90"; } ])).success
    ) "settings.host.ends_expire = \"90\" evaluates"
    ++
      lib.concatMap
        (
          key:
          t.expect (
            !(builtins.tryEval (text [ { agents.${key} = "0"; } ])).success
          ) "settings.agents.${key} = \"0\" evaluates"
          ++ t.expect (
            !(builtins.tryEval (text [ { repositories."acme/acme".agents.${key} = "90"; } ])).success
          ) "settings.repositories.\"acme/acme\".agents.${key} = \"90\" evaluates"
          ++ t.expect (lib.hasInfix "${key} = \"0s\"\n" (text [
            { agents.${key} = "0s"; }
          ])) "settings.agents.${key} = \"0s\" is not rendered"
        )
        [
          "keep_open"
          "hibernate_after"
        ]
    ++
      lib.concatMap
        (
          given:
          t.expect (lib.hasInfix "ends_expire = \"${given}\"\n" (text [
            { host.ends_expire = given; }
          ])) "settings.host.ends_expire = \"${given}\" is not rendered"
        )
        [
          "90s"
          "5m"
          "48h"
          "7d"
          "2w"
        ];

  "A stream's threshold out of range" =
    t.expect (
      !(builtins.tryEval (text [ { streams.vpp.threshold = 0; } ])).success
    ) "settings.streams.vpp.threshold = 0 evaluates"
    ++ t.expect (
      !(builtins.tryEval (text [ { streams.vpp.threshold = 101; } ])).success
    ) "settings.streams.vpp.threshold = 101 evaluates"
    ++
      t.expect (lib.hasInfix "[streams.vpp]\nthreshold = 60\n" (text [ { streams.vpp.threshold = 60; } ]))
        "settings.streams.vpp.threshold = 60 renders ${
          builtins.toJSON (text [ { streams.vpp.threshold = 60; } ])
        }";

  "Each number says its unit, range and default" = lib.concatMap says numbers;

  "Only the keys flume reads are declared" =
    t.expect (hostKeys ? multiplexer) "host declares no multiplexer"
    ++ t.expect (hostKeys ? ends_expire) "host declares no ends_expire"
    ++ t.expect (hostKeys ? max_settles) "host declares no max_settles"
    ++ t.expect (hostKeys ? clones) "host declares no clones"
    ++ t.expect (hostKeys ? main_checkouts) "host declares no main_checkouts"
    ++ t.expect (hostKeys ? fetcher) "host declares no fetcher"
    ++ t.expect (hostKeys ? kinds) "host declares no kinds"
    ++ t.expect (hostKeys ? inbox) "host declares no inbox"
    ++ t.expect (hostKeys ? sources) "host declares no sources"
    ++ t.expect (!(hostKeys ? terminal)) "host declares terminal, the word written before multiplexer"
    ++ t.expect (labelKeys ? owed) "a label declares no owed"
    ++ t.expect (labelKeys ? reserved) "a label declares no reserved"
    ++ t.expect (!(labelKeys ? reserve)) "a label declares reserve, the word written before owed"
    ++ t.expect (
      !(labelKeys ? keep_free)
    ) "a label declares keep_free, the word written before reserved"
    ++ t.expect (
      !(hostKeys ? agents) && !(streamKeys ? agents) && !(accountKeys ? agents)
    ) "a count of agents is declared agents, the word written before max_agents"
    ++ t.expect (!(declared ? repos)) "the settings declare repos, the word written before repositories"
    ++ t.expect (!(streamKeys ? points)) "a stream declares points, which flume does not read"
    ++ t.expect (!(streamKeys ? pace)) "a stream declares pace, which flume does not read"
    ++ t.expect (
      selectorKeys ? match && selectorKeys ? stream && selectorKeys ? label
    ) "a selector declares not match, stream and label"
    ++ t.expect (
      matchKeys ? repository && matchKeys ? kind
    ) "a selector's match declares not repository and kind"
    ++ t.expect (givesNoStreamOrLabel kindKeys) "a kind declares a stream or a label, which the host's selectors give"
    ++ t.expect (givesNoStreamOrLabel repoKeys) "a repository declares a stream or a label, which the host's selectors give"
    ++ t.expect (givesNoStreamOrLabel repoKindKeys) "a repository's kind declares a stream or a label, which the host's selectors give"
    ++
      t.expect
        (
          lib.hasInfix "agents' settings" declared.kinds.description
          && !(lib.hasInfix "stream" declared.kinds.description)
          && lib.hasInfix "agents' settings" declared.repositories.description
          && !(lib.hasInfix "stream" declared.repositories.description)
        )
        "kinds' and repositories' descriptions name more than the agents' settings: ${declared.kinds.description} ${declared.repositories.description}"
    ++ t.expect (lib.hasInfix "the one for its repository and kind, then the one for its kind, then the one for its repository" declared.selectors.description) "selectors' description names not the one order: ${declared.selectors.description}"
    ++
      t.expect
        (
          lib.attrNames (
            removeAttrs accountKeys [
              "_module"
              "_freeformOptions"
            ]
          ) == [
            "env"
            "max_agents"
            "name"
            "program"
            "usage"
          ]
        )
        "an account declares ${toString (lib.attrNames accountKeys)}, where flume reads name, program, env, max_agents and usage";

  "The root of the host's clones" =
    t.expect (failures [ { host.clones = homed; } ] == [ ])
      "settings.host.clones = ${builtins.toJSON homed} fails: ${
        toString (failures [ { host.clones = homed; } ])
      }"
    ++ t.expect (
      rooted homed == t.rooted.text
    ) "settings.host.clones = ${builtins.toJSON homed} renders ${builtins.toJSON (rooted homed)}"
    ++
      t.expect ((builtins.fromTOML (rooted "/srv/repositories")).host.clones == "/srv/repositories")
        "settings.host.clones = \"/srv/repositories\" renders ${builtins.toJSON (rooted "/srv/repositories")}"
    ++ t.expect (
      !(unrooted.host ? clones)
    ) "a [host] that sets no clones renders one: ${builtins.toJSON unrooted}"
    ++ lib.concatMap (
      given:
      t.expect (
        !(builtins.tryEval (rooted given)).success
      ) "settings.host.clones = ${builtins.toJSON given} evaluates"
    ) unrootable;

  # host-module's "The root rendered": `host.main_checkouts` set renders
  # under `[host]`, and left unset renders no `main_checkouts`.
  "The root of the host's main checkouts" =
    t.expect (failures [ { host.main_checkouts = "~/Code"; } ] == [ ])
      "settings.host.main_checkouts = \"~/Code\" fails: ${
        toString (failures [ { host.main_checkouts = "~/Code"; } ])
      }"
    ++
      t.expect
        (lib.hasInfix "[host]\nmain_checkouts = \"~/Code\"\n" (text [
          { host.main_checkouts = "~/Code"; }
        ]))
        "settings.host.main_checkouts = \"~/Code\" renders ${
          builtins.toJSON (text [ { host.main_checkouts = "~/Code"; } ])
        }"
    ++ t.expect (
      !(unrooted.host ? main_checkouts)
    ) "a [host] that sets no main_checkouts renders one: ${builtins.toJSON unrooted}";

  # host-module's "The kinds rendered" and "A kind out of its form":
  # `host.kinds` in each of its two forms renders under `[host.kinds]`, left
  # unset it renders nothing, and a list of no kind, a bare name, a version
  # that is no whole number from 1 and a star fail.
  "The kinds the host takes" =
    lib.concatMap
      (
        form:
        let
          rendered = text [
            {
              host.kinds.${form} = [
                "timber/apply"
                "timber/apply@1"
              ];
            }
          ];
        in
        t.expect (lib.hasInfix "[host.kinds]\n${form} = [\"timber/apply\", \"timber/apply@1\"]\n" rendered) "settings.host.kinds.${form} = [ \"timber/apply\" \"timber/apply@1\" ] renders ${builtins.toJSON rendered}"
      )
      [
        "only"
        "except"
      ]
    ++ t.expect (
      !(unrooted.host ? kinds)
    ) "a [host] that sets no kinds renders them: ${builtins.toJSON unrooted}"
    ++
      lib.concatMap
        (
          given:
          t.expect (
            !(builtins.tryEval (text [ { host.kinds.only = given; } ])).success
          ) "settings.host.kinds.only = ${builtins.toJSON given} evaluates"
        )
        [
          [ ]
          [ "fix" ]
          [ "fix@3" ]
          [ "flume/fix@0" ]
          [ "flume/*" ]
        ];

  # host-module's "The fetcher rendered": `host.fetcher` set renders
  # under `[host]`, and left unset renders no `fetcher`.
  "The host's fetcher" =
    t.expect (failures [ { host.fetcher = "sluice"; } ] == [ ])
      "settings.host.fetcher = \"sluice\" fails: ${toString (failures [ { host.fetcher = "sluice"; } ])}"
    ++
      t.expect (lib.hasInfix "[host]\nfetcher = \"sluice\"\n" (text [ { host.fetcher = "sluice"; } ]))
        "settings.host.fetcher = \"sluice\" renders ${
          builtins.toJSON (text [ { host.fetcher = "sluice"; } ])
        }"
    ++ t.expect (
      !(unrooted.host ? fetcher)
    ) "a [host] that sets no fetcher renders one: ${builtins.toJSON unrooted}"
    ++
      t.expect
        (
          lib.hasInfix "flume fetches for itself at a launch alone where unset" hostKeys.fetcher.description
          && lib.hasInfix "sluice" hostKeys.fetcher.description
        )
        "host.fetcher's description says not what holds unset and the sluice profile: ${hostKeys.fetcher.description}";

  # host-module's "The inbox and the sources rendered": `host.inbox` and
  # `host.sources` set render under `[host]`, and left unset render
  # neither.
  "The host's inbox and the drives whose sources it runs" =
    t.expect (failures [ followed ] == [ ])
      "settings.host.inbox and settings.host.sources fail: ${toString (failures [ followed ])}"
    ++ t.expect (lib.hasInfix "[host]\ninbox = \"millpond\"\nsources = [\"drv-a\"]\n" (text [
      followed
    ])) "settings.host.inbox and settings.host.sources render ${builtins.toJSON (text [ followed ])}"
    ++ t.expect (
      !(unrooted.host ? inbox) && !(unrooted.host ? sources)
    ) "a [host] that sets neither inbox nor sources renders one: ${builtins.toJSON unrooted}"
    ++
      t.expect
        (
          lib.hasInfix "becomes a source of the drive's settings on this host" hostKeys.sources.description
          && lib.hasInfix "names each drive on one host" hostKeys.sources.description
          && lib.hasInfix "managed layer alone gives it" hostKeys.sources.description
          && lib.hasInfix "managed layer alone gives it" hostKeys.inbox.description
        )
        "host.inbox's and host.sources' descriptions say not what each does and whose it is: ${hostKeys.inbox.description} ${hostKeys.sources.description}";

  "A key the module does not declare" =
    t.expect (failures undeclared == [ ]) "the undeclared keys fail: ${toString (failures undeclared)}"
    ++
      t.expect (builtins.fromTOML (text undeclared) == lib.head undeclared)
        "host.terminal and a stream's points render ${builtins.toJSON (text undeclared)}, not as written alone";

  "Two modules' settings merge" =
    t.expect (failures merged == [ ]) "two modules' settings fail: ${toString (failures merged)}"
    ++ t.expect (
      builtins.length mergedRead.selectors == 2
      && lib.elem {
        match.repository = "acme/acme";
        stream = "work";
      } mergedRead.selectors
      && lib.elem {
        match.kind = "fix";
        label = "operation";
      } mergedRead.selectors
      && mergedRead.streams.work == { max_agents = 5; }
    ) "two modules' selectors and streams render ${builtins.toJSON (text merged)}";

  "A selector rendered" =
    t.expect (failures oneSelector == [ ]) "a selector fails: ${toString (failures oneSelector)}"
    ++ t.expect (lib.hasInfix "[[selectors]]\nstream = \"work\"\n\n[selectors.match]\nkind = \"fix\"\nrepository = \"acme/acme\"\n" (text oneSelector)) "a selector renders ${builtins.toJSON (text oneSelector)}";

  "A kind's stream passes undeclared" =
    t.expect (failures kindsStream == [ ]) "a kind's stream fails: ${toString (failures kindsStream)}"
    ++ t.expect (lib.hasInfix "[kinds.fix]\nstream = \"work\"\n" (text kindsStream)) "a kind's stream renders ${builtins.toJSON (text kindsStream)}, not as written for flume to refuse";

  "A token in an account's env" =
    t.expect (refused != "") "a token in an account's env evaluates"
    ++ t.expect (lib.hasInfix tokenAt refused) "the failure names no ${tokenAt}: ${refused}"
    ++ t.expect (!lib.hasInfix "a1B2c3D4" refused) "the failure holds the token's text"
    ++ t.expect (lib.hasInfix "`$NAME`" refused) "the failure does not say to name a variable as `$NAME`";

  "A variable named instead" =
    t.expect (
      failures (withEnv "$AGENT_TOKEN") == [ ]
    ) "$AGENT_TOKEN fails: ${toString (failures (withEnv "$AGENT_TOKEN"))}"
    ++ t.expect (lib.hasInfix ''CLAUDE_CODE_OAUTH_TOKEN = "$AGENT_TOKEN"'' (text (withEnv "$AGENT_TOKEN"))) "the file does not hold $AGENT_TOKEN: ${text (withEnv "$AGENT_TOKEN")}";

  "A key the module does not declare in a source" =
    t.expect (
      sourceFailures shelved == [ ]
    ) "the source's undeclared key fails: ${toString (sourceFailures shelved)}"
    ++
      t.expect (builtins.fromTOML (sourceText shelved "acme") == shelved.acme)
        "the source acme's kinds_dir and shelf render ${builtins.toJSON (sourceText shelved "acme")}, not as written alone"
    ++ t.expect (lib.hasPrefix "# Written by flume's module from services.flume.sources.acme; a change goes there.\n" (sourceText shelved "acme")) "the source acme's file does not name its option first: ${builtins.toJSON (sourceText shelved "acme")}";

  "A token in a source's file" =
    t.expect (tokenRefused != "") "a token in a source's file evaluates"
    ++ t.expect (lib.hasInfix "services.flume.sources.acme.token" tokenRefused) "the failure names no services.flume.sources.acme.token: ${tokenRefused}"
    ++ t.expect (!lib.hasInfix "a1B2c3D4" tokenRefused) "the failure holds the token's text";

  "Names flume refuses" =
    lib.concatMap nameRefused (builtins.attrNames refusedNames)
    ++ t.expect (
      sourceFailures (named "acme-2_b") == [ ]
    ) "the source acme-2_b fails: ${toString (sourceFailures (named "acme-2_b"))}";
}
