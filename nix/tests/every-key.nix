# A `settings` setting every table and key the module declares, rendered
# to nix/tests/files/every-key.toml and read whole by flume's own reader of
# the host's configuration. It sets
# host.multiplexer and neither host.terminal nor a stream's points or
# pace, which the module does not declare, and one key no declaration
# names that flume's reader passes over. Each place's stream and label
# are given by `selectors`, a repository by its address and by its
# folder under `~`, and no kind's or repository's table gives either. Every value is one flume reads
# without a fault: `printed` where a multiplexer or a terminal app is
# named, a settings file, `people-settings.json`, the reader's test makes
# beside the file, `[telemetry]` sending to the host's loopback with
# one attribute, and `[set]` with its version and two tools.
{
  host = {
    agents = 8;
    ends_expire = "48h";
    max_settles = 4;
    multiplexer = "printed";
    pool = "work";
    terminal_app = "printed";
    view = "terminal";
    pin = [ "streams.work.agents" ];
    clones = "~/.local/share/boomdrive/repositories";
    main_checkouts = "~/Code";
    fetcher = "sluice";
    inbox = "millpond";
    sources = [ "drv-a" ];
    kinds.only = [
      "flume/fix"
      "timber/apply"
    ];
  };

  streams = {
    work = {
      agents = 5;
      priority = 10;
      pool = "work";
      threshold = 60;
      session = "work";
      multiplexer = "printed";
      terminal_app = "printed";
      title = "Work";
      view = "app";
      labels = {
        operation = {
          owed = 2;
          reserved = 1;
        };
        construction.owed = 2;
      };
      kinds.research = {
        session = "work-design";
        stages.review.session = "work-review";
      };
    };
    # A stream declared empty, written as its header.
    personal = { };
  };

  pools.work = {
    strategy = "most-left";
    threshold = 90;
    accounts = [
      {
        name = "work-1";
        program = "scribe";
        env.SCRIBE_HOME = "$HOME/.scribe-work-1";
        agents = 4;
      }
      {
        name = "work-2";
        program = "scribe";
        env.SCRIBE_HOME = "~/.scribe-work-2";
      }
    ];
  };

  selectors = [
    {
      match.kind = "change";
      stream = "work";
      label = "construction";
    }
    {
      match.kind = "research";
      label = "inception";
    }
    {
      match.repository = "acme/acme";
      stream = "work";
    }
    {
      match = {
        repository = "acme/acme";
        kind = "fix";
      };
      stream = "personal";
      label = "operation";
    }
    {
      match.repository = "~/Code/upstream-fork";
      stream = "personal";
    }
  ];

  kinds = {
    change = {
      agents = {
        model = "opus";
        effort = "high";
        mode = "edits";
        keep_open = "30m";
        memories = "program";
        instructions = "Say \"done\" when the tasks are ticked.";
        programs.scribe = {
          file = "people-settings.json";
          settings = {
            cleanupPeriodDays = 30;
            includeCoAuthoredBy = false;
            sampleRate = 0.5;
            permissions.allow = [
              "Bash(git status)"
              "Read"
            ];
            hooks.Stop = [
              {
                matcher = "";
                hooks = [
                  {
                    type = "command";
                    command = "true";
                  }
                ];
              }
            ];
            mixed = [
              "a"
              { b = 1; }
              [ 2 ]
            ];
          };
        };
        stages.code = {
          model = "sonnet";
          mode.scribe = "ask-first";
        };
      };
      # No declaration names it, and flume's reader passes over it.
      undeclared = "passes as written";
    };
  };

  repos = {
    "acme/acme" = {
      agents.effort = "medium";
      kinds.fix.agents = {
        effort = "low";
        stages.code.model = "sonnet";
      };
    };
  };

  agents = {
    model = "opus";
    keep_open = "1h";
    memories = "off";
    servers = "account";
    programs.scribe.settings.theme = "dark";
    streams.work.effort = "high";
  };

  plugins.review = "/opt/agent-plugins/review";

  context.claims = {
    run = [
      "claims"
      "print"
    ];
    plugin = "review";
  };

  telemetry = {
    send = true;
    collector = "http://localhost:4318";
    service = "flume";
    traces = true;
    metrics = true;
    logs = false;
    attributes."deployment.environment" = "lab";
  };

  set = {
    version = "0.55.4";
    tools = {
      sluice = "0.125.0";
      boom = "0.38.0";
    };
  };
}
