use super::*;
use crate::{ChartAgents, ChartStage, KindSettings, KindStatechart};

fn long(length: usize) -> String {
    "n".repeat(length)
}

fn simple(name: &str) -> Kind {
    Kind {
        name: name.into(),
        version: 1,
        branch_prefix: "fix".into(),
        starts_unready: false,
        lands: true,
        agents: KindSettings::default(),
        stages: vec![],
        label: None,
        fix: None,
        fix_limit: None,
        lands_as: None,
        statechart: None,
    }
}

/// A kind whose name, label or state's path no event could hold is refused by
/// the field and the limit.
#[test]
fn a_kind_that_no_event_could_hold_is_refused_where_it_is_read() {
    assert_eq!(kind(&simple("fix")), Ok(()));
    let named = kind(&simple(&long(201))).expect_err("its name");
    assert!(
        named.contains("name") && named.contains("at most 200"),
        "{named}"
    );
    let labelled = Kind {
        label: Some(long(201)),
        ..simple("fix")
    };
    let why = kind(&labelled).expect_err("its label");
    assert!(why.starts_with("kinds.fix.label "), "{why}");
    let stage = ChartStage {
        work_rules: false,
        repository_rules: false,
        agents: ChartAgents::Entries(vec![]),
        join: Default::default(),
        deliverables: vec![],
        prompt: None,
        on_fail: None,
        send_back_limit: None,
        command: None,
        standing: None,
        without_goals: false,
        without_intent: false,
        repository_rules: false,
        work_rules: false,
    };
    for (length, fits) in [(300, true), (301, false), (400, false)] {
        let of = Kind {
            lands_as: None,
            statechart: Some(KindStatechart {
                title: "t".into(),
                text: String::new(),
                stages: BTreeMap::from([(long(length), stage.clone())]),
            }),
            ..simple("fix")
        };
        let read = kind(&of);
        assert_eq!(read.is_ok(), fits, "{length}: {read:?}");
        assert!(fits || read.is_err_and(|why| why.contains("at most 300")));
    }
}

#[test]
fn usage_that_no_event_could_hold_is_dropped_and_its_windows_are_named() {
    let window = |name: String| UsageWindow {
        name,
        used: 1,
        resets_at: None,
    };
    let read = |windows: Vec<UsageWindow>, session: Option<String>| {
        usage(Windows::Reported {
            taken_at: 1,
            windows,
            session,
        })
    };
    let Windows::Reported { windows, .. } = read(vec![window(long(201))], Some("s".into())) else {
        panic!("one long name drops nothing")
    };
    assert_eq!(windows[0].name.chars().count(), 200);
    assert_eq!(read(vec![], Some(long(201))), Windows::Unknown);
    let many = (0..501).map(|n| window(format!("w{n}"))).collect();
    assert_eq!(read(many, None), Windows::Unknown);
}
