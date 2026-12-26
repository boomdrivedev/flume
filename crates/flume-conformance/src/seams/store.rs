//! The store seam's scenarios: each place's folder and its files, written
//! whole, held outside every
//! repository's content and reached by every flume process on the host
//! (flume-keeps-its-held-state-on-its-host-outside-every-repository).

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

fn place<H: StoreHarness>(harness: &H, name: &str) -> PlaceId {
    PlaceId::new(format!("{}/places/fix--{name}", harness.repository()))
}

// ---- the store seam: a profile unit appends its own scenarios at the list's end ----

pub fn scenarios<H: StoreHarness>() -> Vec<Scenario<H>> {
    vec![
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
    ]
}

/// A place's material through the seam: one text written two times stands
/// once under its fingerprint, and one with a secret under another each time.
fn a_material_written_once<H: StoreHarness>(harness: &H) -> Outcome {
    let id = place(harness, "material");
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
        materials::write_hidden(harness.seam(), &id, "s3cret", &Secret(random.repeat(32)))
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
        let text = materials::text(harness.seam(), &id, said, &known, || {
            Secret("cc".repeat(32))
        })?;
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
    let id = place(harness, "once");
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
    let id = place(harness, "ran");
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

fn made_lines<H: StoreHarness>(harness: &H) -> Outcome {
    let id = place(harness, "made");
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
    harness.seam().remove(&id);
    ensure_eq!(
        harness.seam().made(&id),
        Vec::<String>::new(),
        "the lines after the place is removed"
    );
    Ok(())
}

fn one_store_outside_the_repository<H: StoreHarness>(harness: &H) -> Outcome {
    let id = place(harness, "shared");
    let folder = harness.seam().folder(&id);
    let file = format!("{folder}/said.txt");
    harness.seam().write_file(&id, &file, "one")?;
    ensure_eq!(
        harness.another().read_file(&id, &file),
        Some("one".to_string()),
        "another process's read"
    );
    harness.seam().remove(&id);
    ensure!(
        !harness.another().file_stands(&id, &file),
        "a file stands in the folder of a place that was removed"
    );
    ensure!(
        !folder.starts_with(&harness.repository()),
        "the place's folder {folder} is in the repository"
    );
    Ok(())
}
