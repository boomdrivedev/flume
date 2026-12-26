//! The records of a terminal over the fakes: each reads back from the
//! events of the computer's own store, in the process that wrote it and in
//! one that starts after it.

use super::*;
use flume_fakes::{FakeDriveStores, FakeStore};

struct World {
    drives: Arc<FakeDriveStores>,
    files: Arc<FakeStore>,
    terminals: Terminals,
}

impl World {
    fn new() -> World {
        let (drives, files) = (Arc::new(FakeDriveStores::default()), Arc::default());
        let terminals = started(&drives, &files);
        World {
            drives,
            files,
            terminals,
        }
    }

    /// The records of the terminal `named` as a process that starts now
    /// reads them.
    fn after_a_restart(&self, named: &str) -> Arc<dyn TerminalRecords> {
        started(&self.drives, &self.files).of(named)
    }

    fn events(&self) -> Vec<&'static str> {
        let events = self.drives.host().records();
        events.iter().map(Event::name).collect()
    }

    /// How many texts the computer's own folder holds.
    fn texts(&self) -> usize {
        self.files.every_text().len()
    }
}

fn started(drives: &Arc<FakeDriveStores>, files: &Arc<FakeStore>) -> Terminals {
    let clock = || (1_796_641_200, "test".to_string(), None);
    Terminals::new(drives.clone(), files.clone(), Arc::new(clock))
}

fn text(of: &str) -> Option<String> {
    Some(of.to_string())
}

#[test]
fn a_record_reads_back_here_and_after_a_restart() {
    let world = World::new();
    let first = world.terminals.of("first");
    assert_eq!(first.get("agent/one"), Ok(None));
    first.put("agent/one", r#"{"pane":"1"}"#).expect("kept");
    first
        .put("agent/one", r#"{"pane":"2"}"#)
        .expect("kept again");
    for records in [first, world.after_a_restart("first")] {
        assert_eq!(records.get("agent/one"), Ok(text(r#"{"pane":"2"}"#)));
        assert_eq!(records.get("agent"), Ok(None), "a prefix is no key");
    }
    let second = world.terminals.of("second");
    assert_eq!(second.get("agent/one"), Ok(None), "another terminal's");
    assert_eq!(second.every(""), Ok(vec![]));
}

#[test]
fn a_text_that_stands_is_written_no_second_time() {
    let world = World::new();
    let first = world.terminals.of("first");
    first.put("tab/one", "{}").expect("kept");
    let (events, texts) = (world.events(), world.texts());
    first.put("tab/one", "{}").expect("the same");
    let after = world.after_a_restart("first");
    after
        .put("tab/one", "{}")
        .expect("the same after a restart");
    assert_eq!((world.events(), world.texts()), (events, texts));
}

#[test]
fn the_records_come_in_the_order_they_were_last_written() {
    let world = World::new();
    let first = world.terminals.of("first");
    for (key, text) in [
        ("tab/z", "1"),
        ("tab/a", "2"),
        ("base/a", "3"),
        ("tab/m", "4"),
        ("tab/z", "5"),
        ("tab/a", "2"),
    ] {
        first.put(key, text).expect("kept");
    }
    let pair = |key: &str, text: &str| (key.to_string(), text.to_string());
    let tabs = vec![pair("tab/a", "2"), pair("tab/m", "4"), pair("tab/z", "5")];
    assert_eq!(first.every("tab/"), Ok(tabs.clone()));
    assert_eq!(world.after_a_restart("first").every("tab/"), Ok(tabs));
}

#[test]
fn a_removed_record_is_gone_and_none_is_removed_twice() {
    let world = World::new();
    let first = world.terminals.of("first");
    first.remove("tab/one").expect("none stands");
    assert_eq!(world.events(), Vec::<&str>::new());
    first.put("tab/one", "{}").expect("kept");
    first.remove("tab/one").expect("removed");
    first.remove("tab/one").expect("removed already");
    let changed = ["v1.TerminalRecordChanged", "v1.TerminalRecordRemoved"];
    assert_eq!(world.events(), changed);
    for records in [first.clone(), world.after_a_restart("first")] {
        assert_eq!(records.get("tab/one"), Ok(None));
        assert_eq!(records.every("tab/"), Ok(vec![]));
    }
    first.put("tab/one", "{}").expect("kept anew");
    assert_eq!(first.get("tab/one"), Ok(text("{}")));
}

#[test]
fn a_store_that_cannot_be_read_is_said_and_never_no_record() {
    let world = World::new();
    let first = world.terminals.of("first");
    first.put("tab/one", "{}").expect("kept");
    world.drives.host().unreadable(Some("the store is shut"));
    let said = Err("the store is shut".to_string());
    for records in [first.clone(), world.after_a_restart("first")] {
        assert_eq!(records.get("tab/one").map(|_| ()), said);
        assert_eq!(records.every("tab/").map(|_| ()), said);
        assert_eq!(records.put("tab/one", "{ }"), said);
        assert_eq!(records.remove("tab/one"), said);
    }
    world.drives.host().unreadable(None);
    assert_eq!(first.get("tab/one"), Ok(text("{}")));
}

#[test]
fn a_record_whose_file_is_missing_is_said_until_it_is_written() {
    let world = World::new();
    world
        .terminals
        .of("first")
        .put("tab/one", "{}")
        .expect("kept");
    world.files.remove(&folder());
    let after = world.after_a_restart("first");
    for said in [
        after.get("tab/one").map(|_| ()),
        after.every("tab/").map(|_| ()),
    ] {
        let said = said.expect_err("its file is missing");
        assert!(
            said.contains("tab/one") && said.contains("missing"),
            "{said}"
        );
    }
    after.put("tab/one", "{}").expect("its file written");
    assert_eq!(after.get("tab/one"), Ok(text("{}")));
    assert_eq!(world.events().len(), 1, "no event of a text that stands");
}

#[test]
fn a_write_that_the_store_refuses_leaves_the_record_as_it_was() {
    let world = World::new();
    let first = world.terminals.of("first");
    first.put("tab/one", "1").expect("kept");
    let host = world.drives.host();
    host.refuse_next_record("the disk is full");
    assert_eq!(first.put("tab/one", "2"), Err("the disk is full".into()));
    host.refuse_next_record("the disk is full");
    assert_eq!(first.remove("tab/one"), Err("the disk is full".into()));
    assert_eq!(first.get("tab/one"), Ok(text("1")));
}

#[test]
fn a_key_no_event_can_hold_is_refused_with_nothing_written() {
    let world = World::new();
    let texts = world.texts();
    let long = "k".repeat(201);
    let refused = world.terminals.of("first").put(&long, "{}");
    assert!(refused.is_err(), "a key of 201 characters was kept");
    assert_eq!((world.events(), world.texts()), (vec![], texts));
}
