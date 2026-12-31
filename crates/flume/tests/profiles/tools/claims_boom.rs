//! The claims profile over the pinned boom: the claim store's scenarios
//! against it, each over a scratch store of a scratch drive under the
//! test's own `XDG_DATA_HOME`, made by `boom init` with ada its first
//! owner, and a scratch repository whose remote `boom repo add` registers
//! (tools-at-their-pinned-versions,
//! a-stage-that-proposes-waits-on-the-persons-round-in-boom,
//! a-reader-keeps-its-own-position,
//! an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
//! An agent proposes under an origin;
//! ada proposes, notes, sends back and accepts; the agent withdraws; ada notes an
//! accepted version and sends her notes by `boom send --person ada`,
//! which signs nothing; each as its scenario asks, by boom's own commands.
//!
//! boom registers a security key alone, and signs a person's act with the
//! `ssh-keygen` on its `PATH`, which reaches the key's authenticator. No
//! authenticator is at hand in a test, so the test holds an ed25519 key in
//! software as a security key's, `sk-ssh-ed25519@openssh.com` for the
//! application `ssh:`, and a stand-in `ssh-keygen` first on the `PATH` of
//! the harness's own calls hands each message to the test, which signs it
//! as the authenticator would, its user-presence flag set. boom checks
//! every signature as it checks a person's; the profile's own calls sign
//! nothing and run the pinned boom as `PATH` finds it.

use crate::common::*;
use base64::Engine as _;
use ed25519_dalek::{Signer as _, SigningKey};
use flume::profiles::claims::boom::{Boom, CORRELATION_VARIABLE, KINDS};
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::claim_store::{
    self, ClaimStoreHarness, IntentMade, Made, SendMade, Served,
};
use flume_seams::*;
use serde_json::Value;
use sha2::{Digest, Sha256, Sha512};
use std::cell::{Cell, RefCell};
use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The scratch drive each store is made on.
const DRIVE: &str = "scratch";

/// The name Boom registers the scratch repository by.
const REPOSITORY: &str = "claims-scratch";

/// The scratch repository's remote, as git and Boom name it.
const REMOTE: &str = "https://example.invalid/acme/claims-scratch.git";

/// The application a security key is made for by `ssh-keygen`.
const APPLICATION: &str = "ssh:";

/// The type of the key boom registers.
const SK_ED25519: &str = "sk-ssh-ed25519@openssh.com";

/// The narrative proposed under an origin: its last three paragraphs
/// hold "a drive", its paragraph 3 among them, however its heading counts.
const BODY: &str = "# The cache\n\nThe cache is read once.\n\nA place names a drive at its launch.\n\nEach place names a drive when it is made.\n\nThe host names a drive for each store.\n";

/// The words of the note on paragraph 3.
const NOTE: &str = "say what a drive is";

fn now() -> Seconds {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("after the epoch")
        .as_secs()
}

/// `bytes` as an SSH string: its length, then itself.
fn string(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend(
        u32::try_from(bytes.len())
            .expect("a short string")
            .to_be_bytes(),
    );
    out.extend(bytes);
}

/// The key held in software as a security key's, and the counter its
/// signatures carry.
struct SoftKey {
    key: SigningKey,
    counter: Cell<u32>,
}

impl SoftKey {
    fn new() -> SoftKey {
        SoftKey {
            key: SigningKey::from_bytes(&[7; 32]),
            counter: Cell::new(0),
        }
    }

    /// The public key's blob, as an `sk-ssh-ed25519` key's.
    fn public(&self) -> Vec<u8> {
        let mut blob = vec![];
        string(&mut blob, SK_ED25519.as_bytes());
        string(&mut blob, self.key.verifying_key().as_bytes());
        string(&mut blob, APPLICATION.as_bytes());
        blob
    }

    /// The line of its `.pub` file.
    fn public_line(&self) -> String {
        format!(
            "{SK_ED25519} {} ada@scratch\n",
            base64::engine::general_purpose::STANDARD.encode(self.public())
        )
    }

    /// The armored SSH signature of `message` in the namespace `boom`,
    /// hashed with SHA-512, as `ssh-keygen -Y sign` gives it through a
    /// security key that saw its person present (OpenSSH's PROTOCOL.sshsig
    /// and PROTOCOL.u2f).
    fn sign(&self, message: &[u8]) -> String {
        let mut signed = b"SSHSIG".to_vec();
        string(&mut signed, b"boom");
        string(&mut signed, b"");
        string(&mut signed, b"sha512");
        string(&mut signed, &Sha512::digest(message));
        let flags = 0x01u8;
        let counter = self.counter.get() + 1;
        self.counter.set(counter);
        let mut touched = Sha256::digest(APPLICATION.as_bytes()).to_vec();
        touched.push(flags);
        touched.extend(counter.to_be_bytes());
        touched.extend(Sha256::digest(&signed));
        let signature = self.key.sign(&touched).to_bytes();
        let mut blob = vec![];
        string(&mut blob, SK_ED25519.as_bytes());
        string(&mut blob, &signature);
        blob.push(flags);
        blob.extend(counter.to_be_bytes());
        let mut sshsig = b"SSHSIG".to_vec();
        sshsig.extend(1u32.to_be_bytes());
        string(&mut sshsig, &self.public());
        string(&mut sshsig, b"boom");
        string(&mut sshsig, b"");
        string(&mut sshsig, b"sha512");
        string(&mut sshsig, &blob);
        let encoded = base64::engine::general_purpose::STANDARD.encode(sshsig);
        let lines: Vec<&str> = encoded
            .as_bytes()
            .chunks(70)
            .map(|line| std::str::from_utf8(line).expect("base64"))
            .collect();
        format!(
            "-----BEGIN SSH SIGNATURE-----\n{}\n-----END SSH SIGNATURE-----\n",
            lines.join("\n")
        )
    }
}

/// A scratch store made by the pinned boom with ada its first owner, the
/// scratch repository Boom registers, and the profile over them.
struct Harness {
    repository: Repository,
    /// The folder the harness's other scratch lies in.
    folder: PathBuf,
    /// The variables every call of boom's runs with: the scratch's home
    /// and XDG folders.
    env: Vec<(String, String)>,
    /// The `PATH` of the harness's own calls, the stand-in `ssh-keygen`
    /// first.
    path: String,
    /// The folder the stand-in hands messages to the test through.
    asks: PathBuf,
    /// ada's key, as `--key` names it.
    key: PathBuf,
    soft: SoftKey,
    seam: Boom,
    /// Repositories a scenario made beside the scratch one, kept until
    /// the harness goes.
    others: RefCell<Vec<Repository>>,
}

impl Harness {
    fn new() -> Harness {
        let repository = Repository::new("boom-claims");
        repository.git(&["remote", "add", "origin", REMOTE]);
        let folder = repository.scratch.path("boom");
        let (home, asks, bin) = (folder.join("home"), folder.join("asks"), folder.join("bin"));
        for dir in [&home, &asks, &bin] {
            fs::create_dir_all(dir).expect("the harness's folders");
        }
        let env: Vec<(String, String)> = [
            ("HOME", home.clone()),
            ("XDG_DATA_HOME", home.join("data")),
            ("XDG_CONFIG_HOME", home.join("config")),
            ("XDG_STATE_HOME", home.join("state")),
        ]
        .into_iter()
        .map(|(name, dir)| (name.to_string(), dir.to_string_lossy().into_owned()))
        .collect();
        let stand_in = bin.join("ssh-keygen");
        fs::write(
            &stand_in,
            format!(
                r#"#!/bin/sh
d='{asks}'
n=$$
cat >"$d/ask.$n.part" && mv "$d/ask.$n.part" "$d/ask.$n"
i=0
until [ -f "$d/sig.$n" ]; do
  i=$((i + 1))
  [ "$i" -le 3000 ] || {{ echo "the test signed nothing" >&2; exit 1; }}
  sleep 0.01
done
cat "$d/sig.$n"
"#,
                asks = asks.display()
            ),
        )
        .expect("the stand-in ssh-keygen");
        fs::set_permissions(&stand_in, fs::Permissions::from_mode(0o755)).expect("it runs");
        let path = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        )))
        .expect("a PATH")
        .to_string_lossy()
        .into_owned();
        let soft = SoftKey::new();
        let key = folder.join("ada");
        fs::write(&key, "held by the test\n").expect("the key's private half");
        fs::write(folder.join("ada.pub"), soft.public_line()).expect("the key's public half");
        let mut seam = Boom::new();
        for (name, value) in &env {
            seam = seam.with_env(name, Some(value));
        }
        let harness = Harness {
            repository,
            folder,
            env,
            path,
            asks,
            key,
            soft,
            seam,
            others: RefCell::default(),
        };
        let key = harness.key.to_string_lossy().into_owned();
        harness.boom(&["init", "--person", "ada", "--key", &key]);
        harness.boom(&["repo", "add", REPOSITORY, "--remote", REMOTE, "--key", &key]);
        harness
    }

    /// The pinned boom run with `args` on the scratch drive in the scratch
    /// repository, answering as JSON, each message its stand-in
    /// `ssh-keygen` is asked to sign signed by the soft key: its answer,
    /// once it exited 0.
    fn boom(&self, args: &[&str]) -> Value {
        self.boom_under(None, args)
    }

    /// The origin that an older boom names what `id` proposed by.
    fn origin(&self, id: &str) -> String {
        format!("elaboration:{REPOSITORY}/{id}")
    }

    /// [`Harness::boom`] of `args` that propose, as an agent of `id` runs it,
    /// where one is given: with the variables that the profile gives it, or
    /// with the origin where the pinned boom takes no id.
    fn boom_under(&self, id: Option<&str>, args: &[&str]) -> Value {
        let given = id.map(|id| self.seam.variables(id)).unwrap_or_default();
        let origin = id
            .filter(|_| given.is_empty())
            .map(|id| ["--origin".to_string(), self.origin(id)]);
        let mut command = Command::new("boom");
        command
            .args(["--drive", DRIVE, "--json"])
            .args(args)
            .current_dir(&self.repository.dir)
            .env("PATH", &self.path)
            .env_remove("BOOM_REPOSITORY")
            .env_remove("BOOM_DRIVE")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (name, value) in &self.env {
            command.env(name, value);
        }
        command.env_remove(CORRELATION_VARIABLE);
        command.args(origin.iter().flatten()).envs(given);
        let mut child = command.spawn().expect("the pinned boom runs");
        let reader = |mut pipe: Box<dyn Read + Send>| {
            std::thread::spawn(move || {
                let mut text = String::new();
                let _ = pipe.read_to_string(&mut text);
                text
            })
        };
        let stdout = reader(Box::new(child.stdout.take().expect("its output")));
        let stderr = reader(Box::new(child.stderr.take().expect("its errors")));
        let began = Instant::now();
        let status = loop {
            self.sign_asks();
            if let Some(status) = child.try_wait().expect("boom's exit") {
                break status;
            }
            assert!(
                began.elapsed() < Duration::from_secs(60),
                "boom {args:?} ran past a minute"
            );
            std::thread::sleep(Duration::from_millis(5));
        };
        let (stdout, stderr) = (
            stdout.join().expect("its output"),
            stderr.join().expect("its errors"),
        );
        assert!(status.success(), "boom {args:?} {status}: {stdout}{stderr}");
        serde_json::from_str(stdout.trim())
            .unwrap_or_else(|error| panic!("boom {args:?} answered no JSON: {error}: {stdout}"))
    }

    /// Signs each message the stand-in handed over, writing its signature
    /// where the stand-in reads it.
    fn sign_asks(&self) {
        for entry in fs::read_dir(&self.asks).expect("the asks").flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(pid) = name
                .strip_prefix("ask.")
                .filter(|pid| !pid.ends_with(".part"))
            else {
                continue;
            };
            let message = fs::read(entry.path()).expect("the message");
            let part = self.asks.join(format!("sig.{pid}.part"));
            fs::write(&part, self.soft.sign(&message)).expect("the signature");
            fs::rename(&part, self.asks.join(format!("sig.{pid}"))).expect("the signature handed");
            fs::remove_file(entry.path()).expect("the ask answered");
        }
    }

    /// The narrative `the-cache` proposed by an agent under `origin`:
    /// its version, `the-cache@<version>`.
    fn proposed(&self, origin: &str) -> (String, String) {
        self.proposed_by(origin, ["--provenance", "run-1"])
    }

    /// The same, proposed as `by` names its author.
    fn proposed_by(&self, origin: &str, by: [&str; 2]) -> (String, String) {
        let body = self.folder.join("the-cache.md");
        fs::write(&body, BODY).expect("the narrative's body");
        let args = [
            "propose",
            "narrative",
            "the-cache",
            "The cache",
            "--body",
            &body.to_string_lossy(),
            by[0],
            by[1],
        ];
        let answer = self.boom_under(Some(origin), &args);
        let version = answer["version"]
            .as_str()
            .unwrap_or_else(|| panic!("a proposal with no version: {answer}"))
            .to_string();
        (version.clone(), format!("the-cache@{version}"))
    }

    /// The intent `name` proposed by an agent with `subject` and, where
    /// given, `body`: its version.
    fn intent_proposed(&self, name: &str, subject: &str, body: Option<&str>) -> String {
        let file = self.folder.join("intent.md");
        let file_arg = file.to_string_lossy().into_owned();
        let mut args = vec!["intent", "propose", name, subject, "--provenance", "run-1"];
        if let Some(body) = body {
            fs::write(&file, body).expect("the intent's body");
            args.extend(["--body", &file_arg]);
        }
        Harness::version_of(&self.boom(&args))
    }

    /// The narrative `claim` proposed by an agent under the intent `name`:
    /// its version, `<claim>@<version>`.
    fn claim_under(&self, name: &str, claim: &str) -> String {
        self.narrative(claim, None, &["--intent", name])
    }

    /// The narrative `claim` proposed by an agent under `origin`, where one
    /// is given, with the further flags `with`: its version,
    /// `<claim>@<version>`.
    fn narrative(&self, claim: &str, origin: Option<&str>, with: &[&str]) -> String {
        let body = self.folder.join("under.md");
        fs::write(&body, BODY).expect("the narrative's body");
        let body = body.to_string_lossy();
        let args = ["propose", "narrative", claim, claim, "--body", &body];
        let by = ["--provenance", "run-1"];
        let answer = self.boom_under(origin, &[&args, with, &by].concat());
        format!("{claim}@{}", Harness::version_of(&answer))
    }

    /// The version that a proposal's answer names.
    fn version_of(answer: &Value) -> String {
        answer["version"]
            .as_str()
            .unwrap_or_else(|| panic!("a proposal with no version: {answer}"))
            .to_string()
    }

    fn key_arg(&self) -> String {
        self.key.to_string_lossy().into_owned()
    }

    /// The entry an answer names it was written in.
    fn entry(answer: &Value) -> u64 {
        ["entry", "seq", "number"]
            .iter()
            .find_map(|key| answer[*key].as_u64())
            .unwrap_or_else(|| panic!("an answer naming no entry: {answer}"))
    }

    /// ada's note on paragraph `paragraph` of `target`, the version
    /// `version` of `the-cache`, with `words` and, where given, the
    /// selected words: the note as a send of it should give it, of the
    /// origin `origin`.
    fn noted(
        &self,
        target: &str,
        version: &str,
        paragraph: u64,
        words: &str,
        selected: Option<&str>,
        origin: &str,
    ) -> SentNote {
        let paragraph_arg = paragraph.to_string();
        let key = self.key_arg();
        let mut args = vec!["note", target, "--paragraph", &paragraph_arg];
        if let Some(selected) = selected {
            args.extend(["--selected", selected]);
        }
        args.extend([words, "--key", &key]);
        let noted = self.boom(&args);
        let selected = selected.map(|_| {
            let selected = &noted["selected"];
            SelectedWords {
                words: selected["words"]
                    .as_str()
                    .expect("the selected words")
                    .into(),
                before: selected["before"]
                    .as_str()
                    .expect("the words before")
                    .into(),
                after: selected["after"].as_str().expect("the words after").into(),
            }
        });
        SentNote {
            name: noted["note"].as_str().expect("the note's name").into(),
            claim: "the-cache".into(),
            version: version.into(),
            paragraph,
            words: words.into(),
            person: "ada".into(),
            selected,
            origin: Some(origin.into()),
        }
    }

    /// ada's notes not yet sent, sent by `boom send --person ada`: the
    /// entry it wrote.
    fn send(&self) -> u64 {
        let answer = self.boom(&["send", "--person", "ada"]);
        answer["sent"]
            .as_u64()
            .unwrap_or_else(|| panic!("a send naming no entry: {answer}"))
    }

    /// The round on `origin`, ended `end` by its one act
    /// `act`, made between `from` and now.
    fn ended(origin: &str, end: RoundEnd, act: RoundAct, from: Seconds) -> Made {
        Made {
            origin: origin.into(),
            drive: DRIVE.into(),
            round: RoundRead::Ended {
                end,
                acts: vec![act],
            },
            between: (from, now()),
        }
    }
}

/// The act `act` by `person` in the entry `answer` names, closing
/// `target`, with no reason and no note, its time read apart.
fn act(act: &str, person: Option<&str>, answer: &Value, target: &str) -> RoundAct {
    RoundAct {
        act: act.into(),
        entry: Harness::entry(answer),
        person: person.map(Into::into),
        at: 0,
        reason: None,
        versions: vec![target.into()],
        notes: vec![],
    }
}

impl ClaimStoreHarness for Harness {
    type Seam = Boom;

    fn seam(&self) -> &Boom {
        &self.seam
    }

    fn served(&self) -> Served {
        Served {
            repository: self.repository.name(),
            drive: DRIVE.into(),
        }
    }

    fn unserved(&self) -> Served {
        let elsewhere = Repository::new("boom-elsewhere");
        let served = Served {
            repository: elsewhere.name(),
            drive: DRIVE.into(),
        };
        self.others.borrow_mut().push(elsewhere);
        served
    }

    fn waiting(&self) -> Made {
        let (_, target) = self.proposed("elb-waits");
        Made {
            origin: "elb-waits".into(),
            drive: DRIVE.into(),
            round: RoundRead::Waiting {
                versions: vec![target],
            },
            between: (0, 0),
        }
    }

    fn persons(&self) -> Made {
        let (_, target) = self.proposed_by("elb-persons", ["--key", &self.key_arg()]);
        Made {
            origin: "elb-persons".into(),
            drive: DRIVE.into(),
            round: RoundRead::Waiting {
                versions: vec![target],
            },
            between: (0, 0),
        }
    }

    fn accepted(&self) -> Made {
        let (_, target) = self.proposed("elb-accepted");
        let from = now();
        let answer = self.boom(&["accept", &target, "--key", &self.key_arg()]);
        let act = act("accepted", Some("ada"), &answer, &target);
        Harness::ended("elb-accepted", RoundEnd::Accepted, act, from)
    }

    fn sent_back(&self) -> Made {
        let (version, target) = self.proposed("elb-sent-back");
        let from = now();
        let noted = self.boom(&[
            "note",
            &target,
            "--paragraph",
            "3",
            "--selected",
            "a drive",
            NOTE,
            "--key",
            &self.key_arg(),
        ]);
        let selected = &noted["selected"];
        let note = RoundNote {
            name: noted["note"].as_str().expect("the note's name").into(),
            claim: "the-cache".into(),
            version,
            paragraph: 3,
            words: NOTE.into(),
            selected: Some(SelectedWords {
                words: selected["words"]
                    .as_str()
                    .expect("the selected words")
                    .into(),
                before: selected["before"]
                    .as_str()
                    .expect("the words before")
                    .into(),
                after: selected["after"].as_str().expect("the words after").into(),
            }),
        };
        let answer = self.boom(&["reject", &target, "--send-back", "--key", &self.key_arg()]);
        let mut act = act("sent_back", Some("ada"), &answer, &target);
        act.notes = vec![note];
        Harness::ended("elb-sent-back", RoundEnd::SentBack, act, from)
    }

    fn sent_back_behind(&self) -> (String, Made, String) {
        let (_, target) = self.proposed("elb-behind");
        let from = now();
        let words = "say it in one page";
        let answer = self.boom(&[
            "reject",
            &target,
            "--send-back",
            "--reason",
            words,
            "--key",
            &self.key_arg(),
        ]);
        let mut act = act("sent_back", Some("ada"), &answer, &target);
        act.reason = Some(words.into());
        let made = Harness::ended("elb-behind", RoundEnd::SentBack, act, from);
        let waits = self.narrative("another", Some("elb-behind"), &[]);
        (target, made, waits)
    }

    fn withdrawn(&self) -> Made {
        let (_, target) = self.proposed("elb-withdrawn");
        let from = now();
        let answer = self.boom(&[
            "withdraw",
            &target,
            "--reason",
            "folded into b",
            "--provenance",
            "run-1",
        ]);
        let mut act = act("withdrawn", None, &answer, &target);
        act.reason = Some("folded into b".into());
        Harness::ended("elb-withdrawn", RoundEnd::Dropped, act, from)
    }

    fn unreadable(&self) -> (String, String) {
        (self.origin("elb-cache"), "nowhere".into())
    }

    fn sent(&self) -> SendMade {
        // A note gives what its version carries: the id, or its origin.
        let origin = match self.seam.variables("elb-sent").is_empty() {
            true => self.origin("elb-sent"),
            false => "elb-sent".to_string(),
        };
        let origin = origin.as_str();
        let (version, target) = self.proposed("elb-sent");
        self.boom(&["accept", &target, "--key", &self.key_arg()]);
        self.noted(&target, &version, 1, "say what the cache is", None, origin);
        let first = self.send();
        let notes = vec![
            self.noted(
                &target,
                &version,
                2,
                "say why the cache is read once",
                None,
                origin,
            ),
            self.noted(&target, &version, 3, NOTE, Some("a drive"), origin),
        ];
        let from = now();
        let entry = self.send();
        SendMade {
            drive: DRIVE.into(),
            first,
            sent: NotesSent {
                entry,
                person: "ada".into(),
                at: 0,
                notes,
            },
            between: (from, now()),
        }
    }

    fn unsendable(&self) -> String {
        "nowhere".into()
    }

    fn intent(&self) -> IntentMade {
        let name = "checkout-is-quick";
        let version = self.intent_proposed(name, "Checkout takes under a minute.", Some(BODY));
        self.boom(&["intent", "accept", name, "--key", &self.key_arg()]);
        let accepted = self.claim_under(name, "the-pages");
        self.boom(&["accept", &accepted, "--key", &self.key_arg()]);
        self.claim_under(name, "the-payments");
        IntentMade {
            name: name.into(),
            drive: DRIVE.into(),
            read: IntentRead::Read {
                words: Some(IntentWords {
                    text: format!("Checkout takes under a minute.\n\n{BODY}"),
                    version,
                }),
                claims: vec![accepted],
            },
        }
    }

    fn intent_waiting(&self) -> IntentMade {
        self.intent_proposed("search-is-quick", "Search answers at once.", None);
        IntentMade {
            name: "search-is-quick".into(),
            drive: DRIVE.into(),
            read: IntentRead::Read {
                words: None,
                claims: vec![],
            },
        }
    }

    fn intent_unreadable(&self) -> (String, String) {
        ("checkout-is-quick".into(), "nowhere".into())
    }

    fn kinds(&self) -> Vec<String> {
        KINDS.iter().map(|kind| kind.to_string()).collect()
    }
}

/// The claims-profile spec's "The claim store scenarios against boom", the
/// sends after a position and an intent's read among them.
#[test]
fn the_boom_profile_passes_the_claim_store_scenarios() {
    pass_all("claim store", &claim_store::scenarios(), Harness::new);
}

/// flume host watches the files that the profile names: an entry of the
/// store changes them, and a read of a round does not.
#[test]
fn an_entry_moves_the_files_of_the_store_and_a_read_does_not() {
    let harness = Harness::new();
    let stand = || -> Vec<_> {
        let files = harness.seam().files(DRIVE).into_iter();
        let read = files.map(|file| fs::metadata(file).ok());
        read.map(|read| read.map(|read| (read.len(), read.modified().ok())))
            .collect()
    };
    let before = stand();
    assert!(before[0].is_some(), "the store's log stands");
    harness.proposed("elb-moves");
    let proposed = stand();
    assert_ne!(proposed, before, "an entry changes them");
    let read = harness
        .seam()
        .round(&harness.origin("elb-moves"), Some("elb-moves"), DRIVE);
    assert!(matches!(read, RoundRead::Waiting { .. }), "{read:?}");
    assert_eq!(stand(), proposed, "a read changes none");
}
