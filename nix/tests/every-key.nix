# A `settings` setting every table and key the module declares, rendered
# to nix/tests/files/every-key.toml and read whole by flume's own reader of
# the host's configuration. It sets
# host.multiplexer and neither host.terminal nor a stream's points or
# pace, which the module does not declare, and one key no declaration
# names that flume's reader passes over. Every value is one flume reads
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

  kinds = {
    change = {
      stream = "work";
      label = "construction";
      agents = {
        model = "opus";
        effort = "high";
        mode = "edits";
        keep_open = "30m";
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
    research.label = "inception";
  };

  repos = {
    "acme/acme" = {
      stream = "work";
      agents.effort = "medium";
      kinds.fix = {
        stream = "personal";
        label = "operation";
        agents = {
          effort = "low";
          stages.code.model = "sonnet";
        };
      };
    };
    "~/Code/upstream-fork".stream = "personal";
  };

  agents = {
    model = "opus";
    keep_open = "1h";
    programs.scribe.settings.theme = "dark";
    streams.work.effort = "high";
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
