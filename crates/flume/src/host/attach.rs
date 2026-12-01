//! The host's attachment to a cloud: `flume host attach` checks the host,
//! attaches it by an attach code with the host's key, writes `host.toml`
//! and exits, starting nothing (a-host-has-no-runner;
//! flume-host-attach-writes-only-host-toml). This module is flume's one
//! caller of the cloud's Worker, through the one interface [`Worker`]
//! (a-tool-reaches-the-cloud-only-through-its-store-and-the-workers-calls),
//! and its call dials out (every-connection-of-a-host-dials-out). The
//! attachment crate keeps the file's form and the host's key; this module
//! gives it the calls' words, the path and the machine's name
//! (weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller).
//! The core holds the answer's form alone, and the cloud is no seam
//! (design 4 of the change flume-host-attach-attaches-the-host).

use super::config;
use flume_core::{Answer, AttachedDrive};
use std::path::{Path, PathBuf};
use weir_attach::{
    can_write_attachment, key_for_attach, read_attachment, write_attachment, Attachment, CallError,
    Failure, HostKey, KeyError, KeyStore, Origin, Words,
};
use weir_bounded::Halt;

/// The statement's first word of host calls version 1, as the cloud's
/// calls name it; in no help and no output (design 5).
pub const WORD: &str = "boomdrive";

/// The header's scheme of host calls version 1, as the cloud's calls name
/// it; in no help and no output (design 5).
pub const SCHEME: &str = "BoomdriveHost";

/// The check under which the cloud refuses a key that another account's
/// host holds.
const ANOTHER_ACCOUNT: &str = "another-account";

/// The host's attachment, `$XDG_CONFIG_HOME/flume/host.toml`, beside the
/// host's configuration file and found as it is, which every tool of the
/// host reads and names the host's key by (design 2;
/// a-hosts-key-is-kept-under-the-path-of-its-host-toml).
pub fn host_toml() -> Result<PathBuf, String> {
    config::config_file().map(|file| file.with_file_name("host.toml"))
}

/// The words of host calls version 1, the statement's first word and the
/// header's scheme (design 5).
pub fn words() -> Result<Words, String> {
    Words::new(WORD, SCHEME).map_err(|error| error.to_string())
}

/// The cloud's Worker as the attach calls it: one try of the attach,
/// signed by the host's key, under the calls' words and with the machine's
/// name, whose answer is the attachment to write (design 4).
pub trait Worker {
    fn attach(
        &self,
        words: &Words,
        address: &str,
        code: &str,
        key: &HostKey,
        machine: &str,
    ) -> Result<Attachment, CallError>;
}

/// The cloud's own Worker, reached by one try to the family's limit: a
/// person runs the command and reads its answer, so it is not tried again
/// (design 9).
pub struct CloudWorker;

impl Worker for CloudWorker {
    fn attach(
        &self,
        words: &Words,
        address: &str,
        code: &str,
        key: &HostKey,
        machine: &str,
    ) -> Result<Attachment, CallError> {
        // The command runs in the foreground, and nothing halts it.
        weir_attach::attach(words, address, code, key, machine, &Halt::default())
    }
}

/// Attaches the host to the cloud at `address` by the attach code `code`,
/// its attachment at `path` and its key in `store`, or the store's
/// refusal, for the machine named `machine`, through `worker`; with
/// `new_key`, a new key is made and kept in place of the one kept (design
/// 8). It checks the host first, in design 3's order, so a refusal before
/// the call spends no code
/// (an-enrollment-checks-the-host-before-it-sends-the-token); it then
/// makes the one call and writes `host.toml` whole, keeping each tool's
/// own keys of the file it replaces, and no other file (design 6). The
/// answer is `attached`, or `refused` with what failed; neither holds the
/// code nor a byte of the key (design 7).
pub fn attach(
    address: &str,
    code: &str,
    new_key: bool,
    path: &Path,
    machine: &str,
    worker: &dyn Worker,
    store: Result<&dyn KeyStore, KeyError>,
) -> Answer {
    let attach = Attach {
        address,
        code,
        new_key,
        path,
        machine,
    };
    attach.run(worker, store).unwrap_or_else(Answer::refused)
}

/// What a person gave an attach, and where its file lies.
struct Attach<'a> {
    address: &'a str,
    code: &'a str,
    new_key: bool,
    path: &'a Path,
    machine: &'a str,
}

impl Attach<'_> {
    fn run(
        &self,
        worker: &dyn Worker,
        store: Result<&dyn KeyStore, KeyError>,
    ) -> Result<Answer, String> {
        let said = |error: &dyn std::fmt::Display| error.to_string();
        // 1. The address: no key is kept for an attach that cannot go.
        Origin::of_address(self.address).map_err(|error| said(&error))?;
        // 2. The file: one a person wrote is left as it is, and one of the
        //    attach's that does not read would lose a tool's own keys.
        can_write_attachment(self.path).map_err(|error| said(&error))?;
        let earlier = read_attachment(self.path).map_err(|error| said(&error))?;
        // 3. The folder, made where it is missing.
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder).map_err(|error| {
                format!(
                    "{} cannot be made to hold host.toml: {error}, and nothing was sent",
                    folder.display()
                )
            })?;
        }
        // 4. The store, and the key kept or made, read back from it.
        let store = store.map_err(|error| said(&error))?;
        let key = key_for_attach(self.path, store, self.new_key).map_err(|error| said(&error))?;
        // 5. The machine's name, which the cloud records the host by.
        if self.machine.is_empty() {
            return Err("the machine has no name to give the cloud, and nothing was sent".into());
        }
        let words = words()?;
        let mut attachment = worker
            .attach(&words, self.address, self.code, &key, self.machine)
            .map_err(|error| self.call_refused(&error, earlier.as_ref()))?;
        attachment.tools = earlier.map(|earlier| earlier.tools).unwrap_or_default();
        write_attachment(self.path, &attachment)
            .map_err(|error| self.unwritten(&attachment, &error))?;
        Ok(Answer::Attached {
            host: attachment.host_id,
            account: attachment.account_id,
            cloud: attachment.cloud_origin.as_str().to_string(),
            drives: attachment
                .drives
                .into_iter()
                .map(|drive| AttachedDrive {
                    id: drive.id,
                    name: drive.name,
                })
                .collect(),
            file: self.path.display().to_string(),
        })
    }

    /// The words of a call the cloud refused or that did not reach it; for
    /// a key another account's host holds, how to attach with a new one,
    /// and the account the host then leaves where `earlier` names one
    /// (design 7, 8).
    fn call_refused(&self, error: &CallError, earlier: Option<&Attachment>) -> String {
        let words = error.to_string();
        match error.failure() {
            Some(Failure::Refused { refused, .. }) if refused == ANOTHER_ACCOUNT => {
                let leaves = earlier
                    .map(|earlier| {
                        format!(
                            ", and the host then leaves the account {} that {} names",
                            earlier.account_id,
                            self.path.display()
                        )
                    })
                    .unwrap_or_default();
                format!("{words}; attach again with --new-key to make the host a new key{leaves}")
            }
            _ => words,
        }
    }

    /// The words of a host the cloud attached whose `host.toml` was not
    /// written: the code is spent, so a new one is taken (design 6).
    fn unwritten(&self, attachment: &Attachment, error: &dyn std::fmt::Display) -> String {
        let folder = self.path.parent().map_or_else(
            || self.path.display().to_string(),
            |folder| folder.display().to_string(),
        );
        format!(
            "the host {} is attached to the account {} at {}, and {} was not written: {error}; take a new code and attach again once {folder} takes the file",
            attachment.host_id,
            attachment.account_id,
            attachment.cloud_origin,
            self.path.display()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use weir_attach::{credential_store_for, Call, Drive, KeyName, ATTACH_LINE};

    const CLOUD: &str = "https://cloud.example/console/";
    const ORIGIN: &str = "https://cloud.example";
    const CODE: &str = "ac-7f3a9c41d2e8b605";

    /// A store in memory, each key kept under its name's account; one that
    /// forgets keeps without error and gives back none.
    #[derive(Default)]
    struct Memory {
        keys: RefCell<BTreeMap<String, HostKey>>,
        forgets: bool,
    }

    impl KeyStore for Memory {
        fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
            if !self.forgets {
                self.keys
                    .borrow_mut()
                    .insert(name.account().to_string(), key.clone());
            }
            Ok(())
        }

        fn read(&self, name: &KeyName) -> Result<Option<HostKey>, KeyError> {
            Ok(self.keys.borrow().get(name.account()).cloned())
        }
    }

    impl Memory {
        fn kept(&self) -> Vec<HostKey> {
            self.keys.borrow().values().cloned().collect()
        }
    }

    /// One call the fake took.
    #[derive(Debug)]
    struct Called {
        word: String,
        scheme: String,
        address: String,
        code: String,
        key: HostKey,
        machine: String,
    }

    /// How the fake answers.
    enum Told {
        /// Attaches the host to `acct-1` with the drive `atlas`.
        Attach,
        /// Refuses under the check, with its words.
        Refuse(&'static str, &'static str),
        /// Reaches no Worker.
        Unreached,
    }

    /// A Worker that records each call and answers as told, running
    /// `then` first where it is given.
    struct Fake {
        told: Told,
        calls: RefCell<Vec<Called>>,
        then: Option<Box<dyn Fn()>>,
    }

    fn fake(told: Told) -> Fake {
        Fake {
            told,
            calls: RefCell::default(),
            then: None,
        }
    }

    impl Worker for Fake {
        fn attach(
            &self,
            words: &Words,
            address: &str,
            code: &str,
            key: &HostKey,
            machine: &str,
        ) -> Result<Attachment, CallError> {
            self.calls.borrow_mut().push(Called {
                word: words.word().to_string(),
                scheme: words.scheme().to_string(),
                address: address.to_string(),
                code: code.to_string(),
                key: key.clone(),
                machine: machine.to_string(),
            });
            if let Some(then) = &self.then {
                then();
            }
            let origin = Origin::of_address(address).expect("the fake's address");
            let failed = |failure| CallError::Failed {
                call: Call::Attach,
                origin: origin.as_str().to_string(),
                failure,
            };
            match self.told {
                Told::Attach => Ok(Attachment {
                    host_id: key.id(),
                    account_id: "acct-1".into(),
                    cloud_origin: origin.clone(),
                    drives: vec![Drive {
                        id: "drv-0d4f".into(),
                        name: Some("atlas".into()),
                    }],
                    tools: toml::Table::new(),
                }),
                Told::Refuse(refused, words) => Err(failed(Failure::Refused {
                    status: 409,
                    refused: refused.into(),
                    words: words.into(),
                })),
                Told::Unreached => Err(failed(Failure::Unreached("no connection was made".into()))),
            }
        }
    }

    /// A scratch host: its configuration, state and data folders, each
    /// empty, and the path of its `host.toml`.
    struct Host {
        root: PathBuf,
        file: PathBuf,
    }

    fn host(test: &str) -> Host {
        let root = std::env::temp_dir().join(format!("flume-attach-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for folder in ["config", "state", "data"] {
            std::fs::create_dir_all(root.join(folder)).expect("the scratch host's folders");
        }
        let file = root.join("config").join("flume").join("host.toml");
        Host { root, file }
    }

    impl Host {
        fn attach(&self, worker: &Fake, store: &Memory) -> Answer {
            self.attach_as("studio", false, worker, store)
        }

        fn attach_as(&self, machine: &str, new_key: bool, worker: &Fake, store: &Memory) -> Answer {
            attach(CLOUD, CODE, new_key, &self.file, machine, worker, Ok(store))
        }

        /// Every file under the scratch host's folders.
        fn files(&self) -> Vec<PathBuf> {
            let mut found = vec![];
            let mut todo = vec![self.root.clone()];
            while let Some(folder) = todo.pop() {
                for entry in std::fs::read_dir(&folder)
                    .expect("a scratch folder")
                    .flatten()
                {
                    let path = entry.path();
                    if path.is_dir() {
                        todo.push(path);
                    } else {
                        found.push(path);
                    }
                }
            }
            found.sort();
            found
        }

        fn text(&self) -> String {
            std::fs::read_to_string(&self.file).expect("host.toml")
        }
    }

    fn refusal(answer: &Answer) -> &str {
        answer
            .refusal()
            .unwrap_or_else(|| panic!("a refusal, not {answer:?}"))
    }

    fn attached(answer: &Answer) -> (&str, &str) {
        match answer {
            Answer::Attached { host, account, .. } => (host, account),
            other => panic!("an attach, not {other:?}"),
        }
    }

    /// An attach of the scratch host by the fake, answering as told, with
    /// a store in memory: the answer, the fake and the store.
    fn attach_told(test: &str, told: Told) -> (Host, Answer, Fake, Memory) {
        let host = host(test);
        let worker = fake(told);
        let store = Memory::default();
        let answer = host.attach(&worker, &store);
        (host, answer, worker, store)
    }

    // The checks, in design 3's order, each sending nothing.

    #[test]
    fn checked_a_host_toml_a_person_wrote() {
        let host = host("person");
        std::fs::create_dir_all(host.file.parent().expect("a folder")).expect("the folder");
        let written = "# my own notes\nhost_id = \"mine\"\n";
        std::fs::write(&host.file, written).expect("a person's file");
        let worker = fake(Told::Attach);
        let answer = host.attach(&worker, &Memory::default());
        assert!(
            refusal(&answer).contains(&host.file.display().to_string()),
            "{answer:?}"
        );
        assert!(worker.calls.borrow().is_empty());
        assert_eq!(host.text(), written);
    }

    #[test]
    fn checked_a_host_toml_that_does_not_read() {
        let host = host("unread");
        std::fs::create_dir_all(host.file.parent().expect("a folder")).expect("the folder");
        let written = format!(
            "{ATTACH_LINE}\nformat = \"weir-attachment/1\"\naccount_id = \"acct-1\"\ncloud_origin = \"{ORIGIN}\"\ndrives = []\n"
        );
        std::fs::write(&host.file, &written).expect("an attach's file");
        let worker = fake(Told::Attach);
        let answer = host.attach(&worker, &Memory::default());
        let words = refusal(&answer);
        assert!(words.contains(&host.file.display().to_string()), "{words}");
        assert!(words.contains("host_id"), "{words}");
        assert!(worker.calls.borrow().is_empty());
        assert_eq!(host.text(), written);
    }

    #[test]
    fn checked_an_address_that_is_no_origin() {
        let host = host("origin");
        let worker = fake(Told::Attach);
        let store = Memory::default();
        let answer = attach(
            "not-an-origin",
            CODE,
            false,
            &host.file,
            "studio",
            &worker,
            Ok(&store),
        );
        assert!(refusal(&answer).contains("not-an-origin"), "{answer:?}");
        assert!(worker.calls.borrow().is_empty());
        assert!(store.kept().is_empty());
    }

    #[test]
    fn checked_a_store_that_gives_back_no_key() {
        let host = host("forgets");
        let worker = fake(Told::Attach);
        let store = Memory {
            forgets: true,
            ..Memory::default()
        };
        let answer = host.attach(&worker, &store);
        assert!(
            refusal(&answer).contains("the credential store"),
            "{answer:?}"
        );
        assert!(worker.calls.borrow().is_empty());
    }

    #[test]
    fn checked_no_credential_store() {
        let host = host("no-store");
        let worker = fake(Told::Attach);
        let store = credential_store_for("linux");
        let answer = attach(
            CLOUD,
            CODE,
            false,
            &host.file,
            "studio",
            &worker,
            store.as_deref().map_err(Clone::clone),
        );
        assert!(refusal(&answer).contains("linux"), "{answer:?}");
        assert!(worker.calls.borrow().is_empty());
    }

    #[test]
    fn checked_a_machine_with_no_name() {
        let host = host("no-name");
        let worker = fake(Told::Attach);
        let answer = host.attach_as("", false, &worker, &Memory::default());
        assert!(
            refusal(&answer).contains("the machine has no name"),
            "{answer:?}"
        );
        assert!(worker.calls.borrow().is_empty());
    }

    // The write.

    #[test]
    fn writes_a_first_attach() {
        let (host, answer, worker, _) = attach_told("first", Told::Attach);
        let (id, account) = attached(&answer);
        assert_eq!(account, "acct-1");
        let text = host.text();
        assert!(text.starts_with(ATTACH_LINE), "{text}");
        for part in [id, "acct-1", ORIGIN, "atlas"] {
            assert!(text.contains(part), "{part} in {text}");
        }
        assert_eq!(worker.calls.borrow().len(), 1);
        assert_eq!(host.files(), vec![host.file.clone()]);
    }

    #[test]
    fn writes_again_keeping_a_tools_key() {
        let host = host("again");
        let store = Memory::default();
        host.attach(&fake(Told::Attach), &store);
        let kept = format!("{}\n[mill]\nrevision = 7\n", host.text());
        std::fs::write(&host.file, kept).expect("a tool's key");
        let answer = host.attach(&fake(Told::Attach), &store);
        attached(&answer);
        let table: toml::Table = toml::from_str(&host.text()).expect("host.toml reads");
        assert_eq!(
            table.get("mill").and_then(|mill| mill.get("revision")),
            Some(&toml::Value::Integer(7))
        );
        assert_eq!(host.files(), vec![host.file.clone()]);
    }

    // The words and the machine.

    #[test]
    fn calls_with_the_words_of_host_calls_version_1() {
        let (_, answer, worker, _) = attach_told("words", Told::Attach);
        attached(&answer);
        let calls = worker.calls.borrow();
        let [called] = &calls[..] else {
            panic!("one call, not {calls:?}");
        };
        assert_eq!(called.word, "boomdrive");
        assert_eq!(called.scheme, "BoomdriveHost");
        assert_eq!(called.machine, "studio");
        assert_eq!(called.address, CLOUD);
        assert_eq!(called.code, CODE);
    }

    // The key.

    #[test]
    fn key_kept_for_an_attach_again() {
        let host = host("key-kept");
        let store = Memory::default();
        let first = fake(Told::Attach);
        let once = host.attach(&first, &store);
        let again = fake(Told::Attach);
        let twice = host.attach(&again, &store);
        assert_eq!(first.calls.borrow()[0].key, again.calls.borrow()[0].key);
        assert_eq!(attached(&once).0, attached(&twice).0);
    }

    #[test]
    fn key_made_new_on_the_ask() {
        let host = host("key-new");
        let store = Memory::default();
        let first = fake(Told::Attach);
        let once = host.attach(&first, &store);
        let again = fake(Told::Attach);
        let twice = host.attach_as("studio", true, &again, &store);
        assert_ne!(first.calls.borrow()[0].key, again.calls.borrow()[0].key);
        assert_ne!(attached(&once).0, attached(&twice).0);
        assert_eq!(store.kept(), vec![again.calls.borrow()[0].key.clone()]);
    }

    // The refusals.

    const LAPSED: Told = Told::Refuse("lapsed", "The attach code has lapsed: take a new one.");
    const ANOTHER: Told = Told::Refuse(
        "another-account",
        "This host's key is another account's host's: attach with a new key.",
    );

    #[test]
    fn refused_a_lapsed_code() {
        let (host, answer, _, _) = attach_told("lapsed", LAPSED);
        let words = refusal(&answer);
        assert!(words.contains("The attach code has lapsed"), "{words}");
        assert_eq!(answer.exit(), 1);
        assert!(host.files().is_empty());
    }

    #[test]
    fn refused_another_accounts_key() {
        let host = host("another");
        let store = Memory::default();
        host.attach(&fake(Told::Attach), &store);
        let before = store.kept();
        let worker = fake(ANOTHER);
        let attached_text = host.text();
        let answer = host.attach(&worker, &store);
        let words = refusal(&answer);
        assert!(words.contains("another account's host's"), "{words}");
        assert!(words.contains("--new-key"), "{words}");
        assert!(words.contains("acct-1"), "{words}");
        assert_eq!(answer.exit(), 1);
        assert_eq!(store.kept(), before);
        assert_eq!(host.text(), attached_text);

        let (fresh, answer, _, _) = attach_told("another-first", ANOTHER);
        let words = refusal(&answer);
        assert!(words.contains("--new-key"), "{words}");
        assert!(!words.contains("leaves"), "{words}");
        assert!(fresh.files().is_empty());
    }

    #[test]
    fn refused_no_cloud_at_the_address() {
        let (host, answer, _, _) = attach_told("unreached", Told::Unreached);
        assert!(refusal(&answer).contains(ORIGIN), "{answer:?}");
        assert_eq!(answer.exit(), 1);
        assert!(host.files().is_empty());
    }

    #[test]
    fn refused_attached_and_the_file_not_written() {
        let host = host("unwritten");
        let folder = host.file.parent().expect("a folder").to_path_buf();
        let mut worker = fake(Told::Attach);
        // The folder stops taking a file once the checks passed: a file
        // stands where it was.
        let gone = folder.clone();
        worker.then = Some(Box::new(move || {
            std::fs::remove_dir_all(&gone).expect("the folder goes");
            std::fs::write(&gone, "").expect("a file in its place");
        }));
        let answer = host.attach(&worker, &Memory::default());
        let words = refusal(&answer);
        assert!(
            words.contains("is attached to the account acct-1"),
            "{words}"
        );
        assert!(
            words.contains(&format!("{} was not written", host.file.display())),
            "{words}"
        );
        assert_eq!(answer.exit(), 1);
        assert!(!host.file.exists());
    }

    // No answer holds the code.

    #[test]
    fn answers_with_no_part_of_the_code() {
        let secret = &CODE[3..];
        let mut answers = vec![attach_told("code-attached", Told::Attach).1];
        for (test, told) in [
            ("code-lapsed", LAPSED),
            ("code-another", ANOTHER),
            ("code-unreached", Told::Unreached),
        ] {
            answers.push(attach_told(test, told).1);
        }
        let host = host("code-unwritten");
        let mut worker = fake(Told::Attach);
        let gone = host.file.parent().expect("a folder").to_path_buf();
        worker.then = Some(Box::new(move || {
            std::fs::remove_dir_all(&gone).expect("the folder goes");
            std::fs::write(&gone, "").expect("a file in its place");
        }));
        answers.push(host.attach(&worker, &Memory::default()));
        assert!(matches!(answers[0], Answer::Attached { .. }));
        for answer in &answers {
            for text in [answer.to_json(), crate::commands::print::person(answer)] {
                assert!(!text.contains(secret), "{text}");
            }
        }
    }
}
