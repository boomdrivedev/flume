//! What the host's configuration says of the sessions that flume starts:
//! where each plugin stands, and whose setup its agents start with; and that
//! neither it nor a launch names what a session holds
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name,
//! agents-that-run-as-their-person-may-keep-that-persons-claude-setup).

use flume::commands::launch::agent;
use flume::host::config::HostConfig;
use flume_seams::{ConfigLayer, LocalLayer, Memories, Servers, Settings};
use std::collections::BTreeMap;
use std::path::Path;

/// Why the managed layer `text` is refused, naming each of `words`.
#[track_caller]
fn refused(text: &str, words: &[&str]) {
    let reason = HostConfig::layers(text, None).expect_err(text);
    for word in words {
        assert!(reason.contains(word), "{text} names not {word}: {reason}");
    }
}

/// The host-configuration spec's "A table read" and "A relative path", and
/// session-contents' "Another value": the local layer's folder stands over
/// the managed layer's, name by name; and `servers` is one of two words, in
/// `[agents]` alone.
#[test]
fn the_host_says_where_plugins_stand() {
    let config = HostConfig::layers(
        "[plugins]\nqueue = \"/opt/queue\"\nclaims = \"/opt/claims\"\n",
        Some("[plugins]\nqueue = \"/home/a/queue\"\n"),
    )
    .expect("both layers read");
    assert_eq!(config.configuration.local, LocalLayer::Taken);
    assert_eq!(
        config.plugins,
        BTreeMap::from([
            ("claims".to_string(), "/opt/claims".to_string()),
            ("queue".to_string(), "/home/a/queue".to_string()),
        ])
    );
    let layer = |key: &str| {
        config
            .configuration
            .values
            .iter()
            .find(|value| value.key == key)
            .map(|value| value.layer)
    };
    assert_eq!(layer("plugins.queue"), Some(ConfigLayer::Local));
    assert_eq!(layer("plugins.claims"), Some(ConfigLayer::Managed));

    refused("[plugins]\nqueue = \"queue\"\n", &["plugins.queue"]);
    refused("[plugins]\nqueue = 1\n", &["plugins.queue"]);
    refused("[plugins]\n\"../queue\" = \"/opt/queue\"\n", &["../queue"]);
    let config = HostConfig::layers("", Some("[plugins]\nqueue = \"queue\"\n"))
        .expect("the managed layer reads");
    let LocalLayer::NotTaken { fault, .. } = &config.configuration.local else {
        panic!("a relative path was taken");
    };
    assert!(
        fault
            .as_deref()
            .unwrap_or_default()
            .contains("plugins.queue"),
        "{fault:?}"
    );

    let servers = |text: &str| HostConfig::layers(text, None).expect(text).servers;
    assert_eq!(servers(""), Servers::Listed);
    assert_eq!(servers("[agents]\nservers = \"listed\"\n"), Servers::Listed);
    assert_eq!(
        servers("[agents]\nservers = \"account\"\n"),
        Servers::Account
    );
    refused(
        "[agents]\nservers = \"mine\"\n",
        &["agents.servers", "mine", "listed", "account"],
    );
    for (text, table) in [
        (
            "[kinds.fix.agents]\nservers = \"account\"\n",
            "kinds.fix.agents",
        ),
        (
            "[streams.work]\n[agents.streams.work]\nservers = \"account\"\n",
            "agents.streams.work",
        ),
        (
            "[repositories.\"/r\".agents]\nservers = \"account\"\n",
            "repositories.\"/r\".agents",
        ),
    ] {
        refused(text, &[table, "servers", "[agents]"]);
    }
}

/// session-contents' "The host gives skills", for each of the four in each
/// of the host's agents tables, and for a launch, for every stage and one;
/// and `memories`, which each of them gives, one of two words.
#[test]
fn the_host_names_nothing_a_session_holds() {
    let given = |words: &str| {
        let (mut every, mut stages) = (Settings::default(), BTreeMap::new());
        agent(words, Path::new("/"), &mut every, &mut stages).map(|()| (every, stages))
    };
    for key in ["skills", "tools", "subagents", "plugins"] {
        for table in [
            "agents",
            "kinds.fix.agents",
            "kinds.fix.agents.stages.code",
            "repositories.\"/r\".agents",
            "repositories.\"/r\".kinds.fix.agents",
            "agents.streams.default",
        ] {
            refused(
                &format!("[{table}]\n{key} = [\"one\"]\n"),
                &[table, key, "a stage and its repository"],
            );
        }
        for words in [format!("{key}=one"), format!("code.{key}=one")] {
            let reason = given(&words).expect_err(&words);
            assert!(
                reason.contains(key) && reason.contains("a stage and its repository"),
                "{reason}"
            );
        }
    }

    let config = HostConfig::layers("[agents]\nmemories = \"program\"\n", None).expect("read");
    assert_eq!(config.every_agent.memories, Some(Memories::Program));
    for (value, named) in [("\"some\"", "`some`"), ("false", "`false`")] {
        refused(
            &format!("[agents]\nmemories = {value}\n"),
            &["agents.memories", named, "\"off\"", "\"program\""],
        );
    }
    let (every, stages) = given("code.memories=program").expect("a launch gives it");
    assert_eq!(every.memories, None);
    assert_eq!(stages["code"].memories, Some(Memories::Program));
    let reason = given("memories=some").expect_err("another word");
    assert!(reason.contains("`some`"), "{reason}");
}

#[test]
fn a_session_that_herdr_cannot_name_refuses_the_file_at_its_line() {
    // A stream's own session, one for a kind and one for a stage, each
    // under the host's herdr or the stream's own: the key, the line and
    // the letters that may stand there, before any start.
    let long = "w".repeat(65);
    for (text, key, line) in [
        (
            "[host]\nmultiplexer = \"herdr\"\n[streams.work]\nsession = \"Test bakery\"\n".to_string(),
            "streams.work.session",
            4,
        ),
        (
            "[streams.\"Test bakery\"]\nmultiplexer = \"herdr\"\nsession = \"\"\n".into(),
            "streams.\"Test bakery\".session",
            3,
        ),
        (
            "[streams.work]\nmultiplexer = \"herdr\"\n\n[streams.work.kinds.research]\nsession = \"a/b\"\n".into(),
            "streams.work.kinds.research.session",
            5,
        ),
        (
            format!("[streams.work]\nmultiplexer = \"herdr\"\n[streams.work.kinds.release.stages.review]\nsession = \"{long}\"\n"),
            "streams.work.kinds.release.stages.review.session",
            4,
        ),
    ] {
        let refused = HostConfig::layers(&text, None).unwrap_err();
        assert!(refused.starts_with(&format!("{key}: ")), "{refused}");
        assert!(refused.ends_with(&format!(", at line {line}")), "{refused}");
        assert!(
            refused.contains("ASCII letters, numbers, ., _ and -"),
            "{refused}"
        );
        assert_eq!(HostConfig::parse(&text).unwrap_err(), refused);
    }
    // A name that herdr takes is read, and so is any other under a
    // terminal that takes it.
    for text in [
        "[host]\nmultiplexer = \"herdr\"\n[streams.work]\nsession = \"Test-bakery_1.0\"\n",
        "[host]\nmultiplexer = \"herdr\"\n[streams.\"Test bakery\"]\nmax_agents = 1\n",
        "[host]\nmultiplexer = \"herdr\"\n[streams.work]\nmultiplexer = \"rex\"\nsession = \"Test bakery\"\n",
    ] {
        HostConfig::layers(text, None).expect(text);
    }
}

#[test]
fn a_local_session_that_herdr_cannot_name_leaves_the_local_layer_out() {
    let config = HostConfig::layers(
        "[host]\nmultiplexer = \"herdr\"\n[streams.work]\nsession = \"office\"\n",
        Some("[streams.work]\nmax_agents = 2\nsession = \"Test bakery\"\n"),
    )
    .expect("the managed layer");
    assert_eq!(config.streams["work"].session.as_deref(), Some("office"));
    assert_eq!(config.streams["work"].agents, None);
    let left_out = config.configuration.left_out.expect("what is left out");
    let [fault] = left_out.faults.as_slice() else {
        panic!("{left_out:?}");
    };
    assert_eq!(fault.line, Some(3));
    assert_eq!(fault.key.as_deref(), Some("streams.work.session"));
    assert!(
        fault.words.contains("ASCII letters, numbers, ., _ and -"),
        "{fault:?}"
    );
}
