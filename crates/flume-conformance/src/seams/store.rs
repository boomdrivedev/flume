//! The store seam's scenarios: a place's held state read with its
//! version and written at it, all or nothing, held outside every
//! repository's content and reached by every flume process on the host
//! (flume-keeps-its-held-state-on-its-host-outside-every-repository).

use crate::scenario::sample_held;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::machine::{materials, words::Known};
use flume_seams::*;
use std::sync::Arc;

pub trait StoreHarness {
    type Seam: Store + ?Sized;

    fn seam(&self) -> &Self::Seam;

    /// The same store as another flume process on the host reaches it.
    fn another(&self) -> Arc<dyn Store>;

    /// A repository on the host whose content the store must not touch.
    fn repository(&self) -> String;

    /// A line appended to `made.jsonl` in the place's own folder, as a
    /// stage's run records what it made.
    fn record_made(&self, place: &PlaceId, line: &str);
}

fn place<H: StoreHarness>(harness: &H, name: &str) -> (PlaceId, HeldState) {
    let repository = harness.repository();
    let id = PlaceId::new(format!("{repository}/places/fix--{name}"));
    let held = sample_held(&id, &repository);
    (id, held)
}

fn written(answer: Written) -> Result<u64, String> {
    match answer {
        Written::Written { version } => Ok(version),
        Written::Moved => Err("a write was refused".into()),
    }
}

// ---- the store seam: a profile unit appends its own scenarios at the list's end ----

pub fn scenarios<H: StoreHarness>() -> Vec<Scenario<H>> {
    vec![
        Scenario {
            name: "store: a first write, then reads of one place and of every place",
            cites: &["102", "103"],
            run: write_then_read::<H>,
        },
        Scenario {
            name: "store: a write at a version that has moved is refused",
            cites: &["103", "75"],
            run: a_moved_version_is_refused::<H>,
        },
        Scenario {
            name: "store: a first write for a place with held state is refused",
            cites: &["103", "3", "75"],
            run: a_second_first_write_is_refused::<H>,
        },
        Scenario {
            name: "store: writing nothing removes the held state",
            cites: &["103", "62"],
            run: removal::<H>,
        },
        Scenario {
            name: "store: the lines of made.jsonl in a place's folder are read in order as written, and go with the place",
            cites: &["128", "129", "62"],
            run: made_lines::<H>,
        },
        Scenario {
            name: "store: every flume process reaches the same store, outside every repository",
            cites: &["104", "73", "123"],
            run: one_store_outside_the_repository::<H>,
        },
        Scenario {
            name: "store: the host's own documents are read and written by key, an account's holding its spent time and its reading and a kept branch's record, a document's version read alone as a read gives it, a write at a moved version refused, and every flume process reaches them",
            cites: &["102", "103", "104", "153"],
            run: the_hosts_own_documents::<H>,
        },
        Scenario {
            name: "store: two settles with a bound writing the host's watch from the same version, one write takes, the other is refused, and the one that read again writes over it",
            cites: &["73", "103", "153", "208"],
            run: two_watches_at_once::<H>,
        },
        Scenario {
            name: "store: a file of a place's folder is read back as written, and a path the folder does not hold or one outside it reads none",
            cites: &["62", "223"],
            run: a_file_read_back::<H>,
        },
        Scenario {
            name: "store: a file of a place's folder is written once: a second write gives the first text and writes nothing, and a path outside the folder is refused",
            cites: &["62", "223"],
            run: a_file_written_once::<H>,
        },
        Scenario {
            name: "store: a place's material stands once under its fingerprint, one with a secret under another at each write, and one that does not give its name is refused and left",
            cites: &["62", "223"],
            run: a_material_written_once::<H>,
        },
        Scenario {
            name: "store: a kept branch's record is read and written by its repository and branch",
            cites: &["102", "103"],
            run: a_kept_branchs_record::<H>,
        },
        Scenario {
            name: "store: the times of a recipient's notices are read and written by recipient",
            cites: &["75", "43"],
            run: the_times_of_a_recipients_notices::<H>,
        },
    ]
}

/// The seam-contracts spec's scenario "Two recipients' times": each
/// recipient's are its own, a write at a moved version is refused, and
/// removing one leaves the other
/// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
fn the_times_of_a_recipients_notices<H: StoreHarness>(harness: &H) -> Outcome {
    let key = |recipient: &str| HostKey::Notices {
        recipient: recipient.into(),
    };
    let (ops, fix) = (key("east/ops"), key("place/fix--one/0a1b2c3d"));
    let times = |at, again, turn_ended| {
        HostDocument::Notices(NoticeTimes {
            at,
            again,
            turn_ended,
        })
    };
    let read = |key: &HostKey| harness.seam().read_host(key).map(|read| read.document);
    ensure_eq!(read(&ops), None, "the times on a host that holds none");
    let first = written(
        harness
            .seam()
            .write_host(&ops, None, Some(&times(600, 0, None))),
    )?;
    written(
        harness
            .seam()
            .write_host(&fix, None, Some(&times(700, 3, Some(720)))),
    )?;
    let second = written(harness.another().write_host(
        &ops,
        Some(first),
        Some(&times(1200, 1, None)),
    ))?;
    ensure_eq!(
        harness
            .seam()
            .write_host(&ops, Some(first), Some(&times(1201, 1, None))),
        Written::Moved,
        "the write at a version that moved"
    );
    ensure_eq!(
        (read(&ops), read(&fix)),
        (Some(times(1200, 1, None)), Some(times(700, 3, Some(720)))),
        "each recipient's times"
    );
    written(harness.seam().write_host(&ops, Some(second), None))?;
    ensure_eq!(
        (read(&ops), read(&fix)),
        (None, Some(times(700, 3, Some(720)))),
        "each recipient's times once the first's are removed"
    );
    Ok(())
}

/// The seam-contracts spec's scenario "A kept branch's record by its
/// repository and branch": one branch name in two repositories is two
/// records, and removing one leaves the other
/// (one-live-place-for-each-repository-kind-and-name).
fn a_kept_branchs_record<H: StoreHarness>(harness: &H) -> Outcome {
    let first_repository = harness.repository();
    let second_repository = format!("{first_repository}-second");
    let key = |repository: &str| HostKey::Kept {
        repository: repository.to_string(),
        branch: "fix/one".into(),
    };
    let record = |repository: &str, head: &str| {
        HostDocument::Kept(KeptBranch {
            kind: "fix".into(),
            name: "one".into(),
            place: PlaceId::new(format!("{repository}/places/fix--one")),
            head: Revision::new(head),
            kept_at: 47_400,
        })
    };
    let first = record(&first_repository, "c1");
    let second = record(&second_repository, "c2");
    let at = written(
        harness
            .seam()
            .write_host(&key(&first_repository), None, Some(&first)),
    )?;
    written(
        harness
            .seam()
            .write_host(&key(&second_repository), None, Some(&second)),
    )?;
    let document = |repository: &str| {
        harness
            .seam()
            .read_host(&key(repository))
            .map(|read| read.document)
    };
    ensure_eq!(
        document(&first_repository),
        Some(first.clone()),
        "the first repository's record"
    );
    ensure_eq!(
        document(&second_repository),
        Some(second.clone()),
        "the second repository's record"
    );
    written(
        harness
            .seam()
            .write_host(&key(&first_repository), Some(at), None),
    )?;
    ensure_eq!(
        document(&first_repository),
        None,
        "the first repository's record once removed"
    );
    ensure_eq!(
        document(&second_repository),
        Some(second),
        "the second repository's record once the first is removed"
    );
    Ok(())
}

/// A place's material through the seam: one text written two times stands
/// once under its fingerprint, and one with a secret under another each time.
fn a_material_written_once<H: StoreHarness>(harness: &H) -> Outcome {
    let (id, held) = place(harness, "material");
    written(harness.seam().write(&id, None, Some(&held)))?;
    let words = "the whole text\n";
    let first = materials::write(harness.seam(), &id, words)?;
    ensure_eq!(first, materials::fingerprint(words), "the fingerprint");
    ensure_eq!(
        materials::write(&*harness.another(), &id, words),
        Ok(first.clone()),
        "a second write, by another process"
    );
    ensure_eq!(
        materials::read(&*harness.another(), &id, &first),
        Ok(Some(words.to_string())),
        "the material read back"
    );
    let hidden = |random: &str| {
        materials::write_hidden(harness.seam(), &id, "s3cret", &Secret(random.into()))
    };
    let (one, two) = (hidden("aa")?, hidden("bb")?);
    ensure!(one != two, "one fingerprint for a secret written two times");
    ensure!(
        one != materials::fingerprint("s3cret"),
        "a secret's fingerprint is its own"
    );
    ensure_eq!(
        materials::read(harness.seam(), &id, &one),
        Ok(Some("s3cret".to_string())),
        "the secret read back"
    );
    let known = Known {
        secrets: vec!["s3cret".into()],
        ..Known::default()
    };
    for (said, words, kept) in [
        ("all is well", "all is well", false),
        ("read /etc/hosts", "read <path>", true),
        ("it is s3cret", "it is <secret>", true),
    ] {
        let text = materials::text(harness.seam(), &id, said, &known, || Secret("cc".into()))?;
        ensure_eq!(text.words, words, "the cleaned words");
        ensure_eq!(text.file.is_some(), kept, "whether the whole text is kept");
        if let Some(file) = &text.file {
            ensure_eq!(
                materials::read(harness.seam(), &id, file),
                Ok(Some(said.to_string())),
                "the whole text"
            );
        }
    }
    let unwritten = materials::fingerprint("never written");
    ensure_eq!(
        materials::read(harness.seam(), &id, &unwritten),
        Ok(None),
        "a material this host has not"
    );
    let path = materials::path_of(harness.seam(), &id, &unwritten);
    harness.seam().write_file(&id, &path, "another text")?;
    for refused in [
        materials::read(harness.seam(), &id, &unwritten).err(),
        materials::write(harness.seam(), &id, "never written").err(),
    ] {
        let refused = refused.ok_or("a damaged material was taken")?;
        ensure!(
            refused.contains(&path),
            "the refusal names not {path}: {refused}"
        );
    }
    ensure_eq!(
        harness.seam().read_file(&id, &path),
        Some("another text".to_string()),
        "the damaged material, left as it is"
    );
    Ok(())
}

/// The seam-contracts spec's scenario "A file written once".
fn a_file_written_once<H: StoreHarness>(harness: &H) -> Outcome {
    let (id, held) = place(harness, "once");
    written(harness.seam().write(&id, None, Some(&held)))?;
    let folder = harness.seam().folder(&id);
    let word = format!("{folder}/ran/one/launched.json");
    let first = "{\"pid\": 41}\n";
    ensure_eq!(
        harness.seam().create_file(&id, &word, first),
        Ok(None),
        "the first write"
    );
    ensure_eq!(
        harness.another().create_file(&id, &word, "{\"pid\": 42}\n"),
        Ok(Some(first.to_string())),
        "a second write, by another process"
    );
    ensure_eq!(
        harness.seam().read_file(&id, &word),
        Some(first.to_string()),
        "the file read back"
    );
    ensure!(
        harness.seam().file_stands(&id, &word),
        "the file does not stand"
    );
    ensure!(
        !harness.seam().file_stands(&id, &format!("{word}.other")),
        "a file never written stands"
    );
    let outside = format!("{}/outside.json", harness.repository());
    ensure!(
        harness.seam().create_file(&id, &outside, first).is_err(),
        "a path outside the folder written"
    );
    ensure!(
        harness
            .seam()
            .create_file(&id, &format!("{folder}/ran/../../outside.json"), first)
            .is_err(),
        "a path through .. out of the folder written"
    );
    Ok(())
}

fn a_file_read_back<H: StoreHarness>(harness: &H) -> Outcome {
    let (id, held) = place(harness, "ran");
    written(harness.seam().write(&id, None, Some(&held)))?;
    let folder = harness.seam().folder(&id);
    let exit = format!("{folder}/ran/one/exit.json");
    let text = "{\"exit\": 2}\n";
    harness.seam().write_file(&id, &exit, text)?;
    ensure_eq!(
        harness.seam().read_file(&id, &exit),
        Some(text.to_string()),
        "the file read back"
    );
    ensure_eq!(
        harness.another().read_file(&id, &exit),
        Some(text.to_string()),
        "another process's read"
    );
    ensure_eq!(
        harness
            .seam()
            .read_file(&id, &format!("{folder}/ran/one/launched.json")),
        None,
        "a path the folder does not hold"
    );
    let outside = format!("{}/outside.json", harness.repository());
    ensure_eq!(
        harness.seam().read_file(&id, &outside),
        None,
        "a path outside the folder"
    );
    ensure_eq!(
        harness
            .seam()
            .read_file(&id, &format!("{folder}/ran/../../outside.json")),
        None,
        "a path through .. out of the folder"
    );
    Ok(())
}

fn write_then_read<H: StoreHarness>(harness: &H) -> Outcome {
    let (id, held) = place(harness, "read");
    let version = written(harness.seam().write(&id, None, Some(&held)))?;
    let read = harness.seam().read(&id).ok_or("no held state read")?;
    ensure_eq!(read.version, version, "the version read");
    ensure_eq!(
        read.document,
        HeldDocument::of(&held),
        "the held state's document read"
    );
    ensure!(
        harness
            .seam()
            .read_every()
            .iter()
            .any(|every| every.document == HeldDocument::of(&held)),
        "every place's read lacks the place"
    );
    Ok(())
}

fn a_moved_version_is_refused<H: StoreHarness>(harness: &H) -> Outcome {
    let (id, mut held) = place(harness, "moved");
    let first = written(harness.seam().write(&id, None, Some(&held)))?;
    held.place.mark = Some("one".into());
    written(harness.seam().write(&id, Some(first), Some(&held)))?;
    let one = HeldDocument::of(&held);
    held.place.mark = Some("two".into());
    ensure_eq!(
        harness.seam().write(&id, Some(first), Some(&held)),
        Written::Moved,
        "a write at the old version"
    );
    let read = harness.seam().read(&id).ok_or("no held state read")?;
    ensure_eq!(read.document, one, "the document with the held mark");
    Ok(())
}

fn a_second_first_write_is_refused<H: StoreHarness>(harness: &H) -> Outcome {
    let (id, held) = place(harness, "twice");
    written(harness.seam().write(&id, None, Some(&held)))?;
    ensure_eq!(
        harness.seam().write(&id, None, Some(&held)),
        Written::Moved,
        "a second first write"
    );
    Ok(())
}

fn removal<H: StoreHarness>(harness: &H) -> Outcome {
    let (id, held) = place(harness, "removed");
    let version = written(harness.seam().write(&id, None, Some(&held)))?;
    written(harness.seam().write(&id, Some(version), None))?;
    ensure!(
        harness.seam().read(&id).is_none(),
        "removed held state is read"
    );
    Ok(())
}

fn made_lines<H: StoreHarness>(harness: &H) -> Outcome {
    let (id, held) = place(harness, "made");
    let version = written(harness.seam().write(&id, None, Some(&held)))?;
    ensure_eq!(
        harness.seam().made(&id),
        Vec::<String>::new(),
        "lines before any"
    );
    let lines = [
        r#"{"name":"spike","what":"spike","address":"https://forge.example/o/r/tree/spike/x?ref=a%2Fb"}"#,
        r#"{"name":"preview","what":"preview","branch":"fix/made","revision":"c3"}"#,
        "not one object",
    ];
    for line in lines {
        harness.record_made(&id, line);
    }
    ensure_eq!(harness.seam().made(&id), lines.to_vec(), "the lines read");
    ensure_eq!(
        harness.another().made(&id),
        lines.to_vec(),
        "another process's read"
    );
    written(harness.seam().write(&id, Some(version), None))?;
    ensure_eq!(
        harness.seam().made(&id),
        Vec::<String>::new(),
        "the lines after the place is removed"
    );
    Ok(())
}

fn one_store_outside_the_repository<H: StoreHarness>(harness: &H) -> Outcome {
    let (id, held) = place(harness, "shared");
    written(harness.seam().write(&id, None, Some(&held)))?;
    ensure_eq!(
        harness.another().read(&id).map(|read| read.document),
        Some(HeldDocument::of(&held)),
        "another process's read"
    );
    let folder = harness.seam().folder(&id);
    ensure!(
        !folder.starts_with(&harness.repository()),
        "the place's folder {folder} is in the repository"
    );
    Ok(())
}

fn the_hosts_own_documents<H: StoreHarness>(harness: &H) -> Outcome {
    let account = HostKey::Account {
        pool: "work".into(),
        account: "work-1".into(),
    };
    let repository = harness.repository();
    let kept = HostKey::Kept {
        repository: repository.clone(),
        branch: "fix/one".into(),
    };
    ensure!(
        harness.seam().read_host(&account).is_none(),
        "a document read before any was written"
    );
    ensure_eq!(
        harness.seam().host_version(&account),
        None,
        "the version of a document before any was written"
    );
    let spent = |until| {
        HostDocument::Account(AccountDocument {
            spent: Some(AccountSpent {
                until,
                words: Some("You've hit your session limit".into()),
                recorded_at: 100,
                unread: false,
                again: false,
                window: None,
            }),
            reading: Some(AccountReading {
                taken_at: 90,
                agent: "flume:r:fix--one:code:1".into(),
                session: Some("s-1".into()),
                windows: vec![
                    UsageWindow {
                        name: "five_hour".into(),
                        used: 4_200,
                        resets_at: Some(until),
                    },
                    UsageWindow {
                        name: "seven_day".into(),
                        used: 2_350,
                        resets_at: None,
                    },
                ],
            }),
        })
    };
    let first = written(harness.seam().write_host(&account, None, Some(&spent(500))))?;
    ensure_eq!(
        harness.seam().write_host(&account, None, Some(&spent(600))),
        Written::Moved,
        "a second first write"
    );
    let read = harness
        .seam()
        .read_host(&account)
        .ok_or("no document read")?;
    ensure_eq!(read.version, first, "the version read");
    ensure_eq!(read.document, spent(500), "the document read");
    let another = harness.another();
    let landed = written(another.write_host(&account, Some(first), Some(&spent(700))))?;
    ensure_eq!(
        harness
            .seam()
            .write_host(&account, Some(first), Some(&spent(800))),
        Written::Moved,
        "the second writer at the version both read"
    );
    ensure_eq!(
        harness.seam().read_host(&account).map(|read| read.document),
        Some(spent(700)),
        "the document after the first writer's write"
    );
    written(
        harness
            .seam()
            .write_host(&account, Some(landed), Some(&spent(800))),
    )?;
    ensure_eq!(
        another.read_host(&account).map(|read| read.document),
        Some(spent(800)),
        "another process's read after the second writer wrote again"
    );
    let record = HostDocument::Kept(KeptBranch {
        kind: "fix".into(),
        name: "one".into(),
        place: PlaceId::new(format!("{repository}/places/fix--one")),
        head: Revision::new("c1"),
        kept_at: 47_400,
    });
    let version = written(harness.seam().write_host(&kept, None, Some(&record)))?;
    ensure_eq!(
        another.read_host(&kept).map(|read| read.document),
        Some(record),
        "another process's read of the kept branch's record"
    );
    ensure_eq!(
        another.host_version(&kept),
        Some(version),
        "another process's read of the kept branch's record's version alone"
    );
    written(harness.seam().write_host(&kept, Some(version), None))?;
    ensure!(
        harness.seam().read_host(&kept).is_none(),
        "a removed document is read"
    );
    ensure_eq!(
        harness.seam().host_version(&kept),
        None,
        "the version of a removed document"
    );
    ensure!(
        harness.seam().read_host(&account).is_some(),
        "the removal took another document"
    );
    Ok(())
}

/// Two watches at once: the host's watch is one document for the host,
/// written by compare-and-set as every host document is, none read on a
/// host that holds none.
fn two_watches_at_once<H: StoreHarness>(harness: &H) -> Outcome {
    ensure!(
        harness.seam().read_host(&HostKey::Watch).is_none(),
        "a watch read on a host that holds none"
    );
    let watch = |began| {
        HostDocument::Watch(Watched {
            began,
            bound: 120,
            by: None,
            ended: None,
        })
    };
    let at = written(
        harness
            .seam()
            .write_host(&HostKey::Watch, None, Some(&watch(100))),
    )?;
    let another = harness.another();
    let taken = written(another.write_host(&HostKey::Watch, Some(at), Some(&watch(160))))?;
    ensure_eq!(
        harness
            .seam()
            .write_host(&HostKey::Watch, Some(at), Some(&watch(170))),
        Written::Moved,
        "the second settle's write at the version both read"
    );
    let read = harness
        .seam()
        .read_host(&HostKey::Watch)
        .ok_or("no watch read")?;
    ensure_eq!(
        (read.version, read.document),
        (taken, watch(160)),
        "the watch after the first write took"
    );
    written(
        harness
            .seam()
            .write_host(&HostKey::Watch, Some(taken), Some(&watch(170))),
    )?;
    ensure_eq!(
        another.read_host(&HostKey::Watch).map(|read| read.document),
        Some(watch(170)),
        "the watch once the second read again and wrote"
    );
    Ok(())
}
