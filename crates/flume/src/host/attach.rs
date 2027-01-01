//! The host's attachments to the cloud: `flume host attach` checks the
//! host, attaches it to an account by an attach code with a key of the
//! host's own, writes that account's `host.toml` and exits, starting
//! nothing (a-host-has-no-runner; flume-host-attach-writes-only-host-toml).
//! A host serves several accounts at once
//! (each-account-takes-its-work-from-the-control-plane-it-names), each
//! through a `host.toml` and a key of its own: the cloud refuses a key that
//! another account holds, and weir names a key by the path of its file
//! (a-hosts-key-is-kept-under-the-path-of-its-host-toml). So each account's
//! file lies in a folder of its own, named by the account's id, under
//! flume's configuration folder
//! (a-hosts-attachment-lies-in-flumes-configuration-folder).
//!
//! This module is flume's one caller of the cloud, through the one
//! interface [`Cloud`]
//! (a-tool-reaches-the-cloud-only-through-its-store-and-the-workers-calls),
//! and its call dials out (every-connection-of-a-host-dials-out). The
//! attachment crate keeps the file's form and the host's key; this module
//! gives it the calls' labels, the path and the machine's name
//! (weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller).
//! The core holds the answer's form alone, and the cloud is no seam.

use super::config;
use flume_core::{Answer, AttachedDrive};
use std::fmt::Display;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use weir_attach::{
    can_write_attachment, key_of, read_attachment, write_attachment, Attachment, CallError,
    CallLabels, Failure, HostKey, KeyError, KeyName, KeyStore, Origin,
};
use weir_bounded::Halt;
use weir_resident::children::Children;

/// The prefix of each statement of host calls version 1, as the cloud's
/// calls name it; in no help and no output.
pub const STATEMENT_PREFIX: &str = "boomdrive";

/// The scheme of the `Authorization` header of host calls version 1, as
/// the cloud's calls name it; in no help and no output.
pub const AUTH_SCHEME: &str = "BoomdriveHost";

/// The file that holds one account's attachment, in that account's folder.
const FILE: &str = "host.toml";

/// flume's top-level key in each `host.toml` that holds the computer's
/// name, the one that its first attach gave the cloud. weir reads no such
/// key: it gives back each key that is not its own as it stands, and writes
/// it again (a-host-is-named-once-at-its-first-attach).
pub const HOST_NAME: &str = "host_name";

/// The most characters of a computer's name, weir's own bound.
const MOST_NAME: usize = 255;

/// The first part of an attach code of the cloud's form,
/// `bda1.<account id>.<code id>.<secret>`.
const CODE_PREFIX: &str = "bda1";

/// The folder of the host's attachments, `$XDG_CONFIG_HOME/flume/accounts`,
/// beside the host's configuration file and found as it is: one folder in
/// it for each account that the host is attached to, by the account's id,
/// which holds that account's `host.toml`
/// (a-hosts-attachment-lies-in-flumes-configuration-folder).
pub fn accounts() -> Result<PathBuf, String> {
    config::config_file().map(|file| file.with_file_name("accounts"))
}

/// The `host.toml` of the account `account` under `accounts`. An id that
/// is not one name of letters, digits, `-` and `_` names no folder, and is
/// refused.
pub fn account_file(accounts: &Path, account: &str) -> Result<PathBuf, String> {
    let named = !account.is_empty()
        && account
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
    if named {
        Ok(accounts.join(account).join(FILE))
    } else {
        Err(format!("the account's id {account:?} names no folder"))
    }
}

/// The account's id that the attach code `code` names, read with the
/// cloud's own shape of a code, `bda1.<account id>.<code id>.<secret>`:
/// four parts split at `.`, the first `bda1`, the account and the code's id
/// each non-empty with no whitespace, and the secret non-empty of ASCII
/// letters, digits, `-` and `_`
/// (flume-host-attach-makes-a-new-key-only-on-the-persons-ask). A code of
/// any other form is refused, in words that hold no part of it.
fn account_of_code(code: &str) -> Result<&str, String> {
    let named = |part: &str| !part.is_empty() && !part.chars().any(char::is_whitespace);
    let secret = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    };
    match code.split('.').collect::<Vec<_>>()[..] {
        [CODE_PREFIX, account, id, last] if named(account) && named(id) && secret(last) => {
            Ok(account)
        }
        _ => Err(format!(
            "the attach code is not of the form {CODE_PREFIX}.<account>.<code>.<secret>, and nothing was sent"
        )),
    }
}

/// The labels of host calls version 1, the statement's prefix and the
/// header's scheme.
pub fn labels() -> Result<CallLabels, String> {
    CallLabels::new(STATEMENT_PREFIX, AUTH_SCHEME).map_err(|error| error.to_string())
}

/// The cloud as the attach calls it: one try of the attach, signed by a
/// key of the host's, under the calls' labels and with the machine's name,
/// whose answer is the attachment to write.
pub trait Cloud {
    /// The attach. Nothing halts it, since the command runs in the
    /// foreground.
    fn attach(
        &self,
        labels: &CallLabels,
        address: &str,
        code: &str,
        key: &HostKey,
        machine: &str,
    ) -> impl Future<Output = Result<Attachment, CallError>>;
}

/// The cloud itself, reached by weir's attach, one try to the family's
/// limit: its code works once, and a person runs the command again
/// (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy).
pub struct TheCloud;

impl Cloud for TheCloud {
    async fn attach(
        &self,
        labels: &CallLabels,
        address: &str,
        code: &str,
        key: &HostKey,
        machine: &str,
    ) -> Result<Attachment, CallError> {
        weir_attach::attach(labels, address, code, key, machine, &Halt::default()).await
    }
}

/// The names that an attach has to choose the computer's from.
#[derive(Clone, Copy, Debug)]
pub struct Names<'a> {
    /// The name that the person gave with `--name`, if any.
    pub given: Option<&'a str>,
    /// The operating system's name for the computer.
    pub system: &'a str,
}

/// Attaches the host to the account of the attach code `code` at the cloud
/// at `address`, under the name that `names` gives it, through `cloud`: each
/// account's attachment under `accounts`, its key in `store`, or the
/// store's refusal.
///
/// The computer has one name, which its first attach gives and each
/// account's `host.toml` holds under [`HOST_NAME`]
/// (a-host-is-named-once-at-its-first-attach). An attach that would give it
/// a second one is refused before anything is sent ([`Attach::name`]).
///
/// It checks the host and the code's form first, so a refusal before the
/// call spends no code
/// (an-enrollment-checks-the-host-before-it-sends-the-token). It then
/// sends the code once, with one key chosen by the account that the code
/// names (flume-host-attach-makes-a-new-key-only-on-the-persons-ask): the
/// key kept for that account's `host.toml`, whatever cloud the file names,
/// so an attach again stays the same host; and a key made new where the
/// host holds no file of that account or keeps no key for it, or with
/// `new_key`. It sends no key of another account, and no second key where
/// the cloud refuses the first, so no account's key is replaced without
/// `new_key`. A key made new is kept only once the cloud takes it, in place
/// of any key kept for that account, so a refused attach leaves every key
/// as it was. The account's `host.toml` is then written
/// whole, keeping each tool's own keys of the file it replaces, and no
/// other file; each other account's file is left as it is. The answer is
/// `attached`, or `refused` with what failed; neither holds the code nor a
/// byte of a key.
pub async fn attach(
    address: &str,
    code: &str,
    new_key: bool,
    accounts: &Path,
    names: Names<'_>,
    cloud: &impl Cloud,
    store: Result<&dyn KeyStore, KeyError>,
) -> Answer {
    let attach = Attach {
        address,
        code,
        new_key,
        accounts,
        names,
    };
    attach
        .run(cloud, store)
        .await
        .unwrap_or_else(Answer::refused)
}

/// What a person gave an attach, and where the attachments lie.
struct Attach<'a> {
    address: &'a str,
    code: &'a str,
    new_key: bool,
    accounts: &'a Path,
    names: Names<'a>,
}

/// One account's attachment that the host holds: its file, and what the
/// file holds.
struct Held {
    path: PathBuf,
    attachment: Attachment,
}

fn said(error: &dyn Display) -> String {
    error.to_string()
}

impl Attach<'_> {
    /// Checks the host, then sends the code once with one key: the key kept
    /// for the `host.toml` of the code's account, wherever the file names
    /// the cloud, or a key made new where the host keeps none for it or with
    /// `new_key`. The cloud's refusal of that key is the answer, and no
    /// other key is sent.
    async fn run(
        &self,
        cloud: &impl Cloud,
        store: Result<&dyn KeyStore, KeyError>,
    ) -> Result<Answer, String> {
        // 1. The address: nothing is sent for an attach that cannot go.
        Origin::of_address(self.address).map_err(|error| said(&error))?;
        // 2. The code: the account it names, whose folder holds the file.
        let account = account_of_code(self.code)?;
        let path = account_file(self.accounts, account)?;
        // 3. The files: each account's host.toml. One a person wrote is
        //    left as it is, and one of the attach's that does not read
        //    would lose a tool's own keys.
        let held = held(self.accounts)?;
        // 4. The folder of the attachments, made where it is missing.
        std::fs::create_dir_all(self.accounts).map_err(|error| {
            format!(
                "{} cannot be made to hold the host's attachments: {error}, and nothing was sent",
                self.accounts.display()
            )
        })?;
        // 5. The store, and the key it keeps for the code's account.
        let store = store.map_err(|error| said(&error))?;
        let kept = if self.new_key {
            None
        } else {
            kept_key(&held, &path, store).await?
        };
        // 6. The computer's name, which the cloud records the host by.
        let machine = self.name(&held, &path, kept.is_some())?;
        let labels = labels()?;
        let key = match kept {
            Some(key) => key,
            None => HostKey::make().map_err(|error| said(&error))?,
        };
        let attachment = cloud
            .attach(&labels, self.address, self.code, &key, &machine)
            .await
            .map_err(|error| call_words(&error))?;
        self.keep(account, &path, attachment, &key, &machine, &held, store)
            .await
    }

    /// The computer's name for this attach: the one given, else the one that
    /// a `host.toml` keeps, the code's account's first, else the operating
    /// system's.
    ///
    /// A name given is refused where the computer goes by another already.
    /// It goes by the name that another account's file keeps, or by the
    /// system's where that file keeps none. It goes by the name of the file
    /// at `path` too, where `kept` says that the key of that file is sent:
    /// the cloud keeps the name of that key's first attach, so the file would
    /// hold a name that the cloud does not
    /// (a-host-is-named-once-at-its-first-attach).
    fn name(&self, held: &[Held], path: &Path, kept: bool) -> Result<String, String> {
        let system = self.names.system;
        let of = |held: &Held| name_in(&held.attachment).unwrap_or_else(|| system.to_string());
        let own = held.iter().find(|held| held.path == path);
        let Some(given) = self.names.given else {
            let name = own
                .into_iter()
                .chain(held)
                .find_map(|held| name_in(&held.attachment))
                .unwrap_or_else(|| system.to_string());
            if name.is_empty() {
                return Err(
                    "the machine has no name to give the cloud, and nothing was sent: give it one with --name"
                        .into(),
                );
            }
            return Ok(name);
        };
        let characters = given.chars().count();
        if given.trim() != given
            || given.chars().any(char::is_control)
            || !(1..=MOST_NAME).contains(&characters)
        {
            return Err(format!(
                "--name {given:?} is no name for a computer, and nothing was sent: a name is 1 to {MOST_NAME} characters of one line, with no space at either end"
            ));
        }
        let others = held.iter().filter(|held| held.path != path);
        if let Some((other, name)) = others
            .map(|held| (held, of(held)))
            .find(|(_, name)| name != given)
        {
            return Err(format!(
                "this computer is attached to the account {} as {name}, and it has one name for every account, so nothing was sent: leave --name out to attach as {name}",
                other.attachment.account_id
            ));
        }
        if let Some((own, name)) = own
            .filter(|_| kept)
            .map(|own| (own, of(own)))
            .filter(|(_, name)| name != given)
        {
            return Err(format!(
                "this computer is attached to the account {} as {name}, and the cloud keeps that name for it, so nothing was sent: add --new-key to attach it as a new computer named {given}, and then remove {} on the account's page",
                own.attachment.account_id, own.attachment.host_id
            ));
        }
        Ok(given.to_string())
    }

    /// Keeps what the cloud attached to the code's account `account`, whose
    /// `host.toml` is at `path`: nothing where the cloud attached the host
    /// to another account, since `key` was chosen for the code's; else `key`
    /// under the name of the file, where it is not the key kept there, and
    /// then the file, with the cloud's origin of the address given and the
    /// tools' own keys of that account's earlier file, whatever origin that
    /// file named, so the host follows its cloud to a new address, and with
    /// the name `machine` that the cloud was given. Where
    /// the file cannot be written, the key that the file names is put back.
    #[allow(clippy::too_many_arguments)]
    async fn keep(
        &self,
        account: &str,
        path: &Path,
        mut attachment: Attachment,
        key: &HostKey,
        machine: &str,
        held: &[Held],
        store: &dyn KeyStore,
    ) -> Result<Answer, String> {
        if attachment.account_id != account {
            return Err(format!(
                "the host {} is attached to the account {} at {}, and the code named the account {account}: its key was not kept and no host.toml was written",
                attachment.host_id, attachment.account_id, attachment.cloud_origin
            ));
        }
        let earlier = held.iter().find(|held| held.path == path);
        let name = KeyName::of(path).map_err(|error| self.unkept(&attachment, &error))?;
        let halt = Halt::default();
        let before = store
            .read(&name, &halt)
            .await
            .map_err(|error| self.unkept(&attachment, &error))?;
        if before.as_ref() != Some(key) {
            store
                .keep(&name, key)
                .map_err(|error| self.unkept(&attachment, &error))?;
            match store.read(&name, &halt).await {
                Ok(Some(read)) if &read == key => {}
                Ok(_) => {
                    let error = KeyError::NotGivenBack(path.to_path_buf());
                    return Err(self.unkept(&attachment, &error));
                }
                Err(error) => return Err(self.unkept(&attachment, &error)),
            }
        }
        attachment.tools = earlier
            .map(|earlier| earlier.attachment.tools.clone())
            .unwrap_or_default();
        attachment.tools.insert(HOST_NAME.into(), machine.into());
        // The one other holder of the name that flume can know: the host
        // that this computer was in the account until this attach. No store
        // that a host syncs holds another host's name.
        let same_name = earlier
            .map(|earlier| &earlier.attachment)
            .filter(|earlier| earlier.host_id != attachment.host_id)
            .filter(|earlier| name_in(earlier).as_deref().unwrap_or(self.names.system) == machine)
            .map(|earlier| earlier.host_id.clone());
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .map_err(|error| said(&error))
            .and_then(|()| write_attachment(path, &attachment).map_err(|error| said(&error)));
        if let Err(error) = written {
            let mut why = error;
            if let Some(before) = before.filter(|before| before != key) {
                if let Err(error) = store.keep(&name, &before) {
                    why = format!("{why}, and the key it names could not be put back: {error}");
                }
            }
            return Err(self.unwritten(&attachment, &path.display(), &why));
        }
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
            file: path.display().to_string(),
            name: Some(machine.to_string()),
            same_name,
        })
    }

    /// The words of a host that the cloud attached whose `host.toml` was
    /// not written at `at`: the code is spent, so a new one is taken.
    fn unwritten(&self, attachment: &Attachment, at: &dyn Display, why: &dyn Display) -> String {
        format!(
            "the host {} is attached to the account {} at {}, and its host.toml was not written at {at}: {why}; take a new code and attach again once {} takes the file",
            attachment.host_id,
            attachment.account_id,
            attachment.cloud_origin,
            self.accounts.display()
        )
    }

    /// The words of a host that the cloud attached whose key the
    /// credential store did not keep: no file is written, since no tool
    /// could sign for it.
    fn unkept(&self, attachment: &Attachment, error: &dyn Display) -> String {
        format!(
            "the host {} is attached to the account {} at {}, and its key was not kept: {error}; no host.toml was written, so take a new code and attach again once the credential store keeps the key",
            attachment.host_id, attachment.account_id, attachment.cloud_origin
        )
    }
}

/// The computer's name that `attachment` keeps under [`HOST_NAME`]; none
/// where it keeps none, as a file that an earlier flume wrote.
fn name_in(attachment: &Attachment) -> Option<String> {
    let name = attachment.tools.get(HOST_NAME)?.as_str()?;
    (!name.is_empty()).then(|| name.to_string())
}

/// The computer's name that its attachments under `accounts` keep: the
/// first, in the order of the accounts' ids, of the files that read; none
/// where none keeps one (a-host-is-named-once-at-its-first-attach).
pub fn kept_name(accounts: &Path) -> Option<String> {
    let files = account_files(accounts).unwrap_or_default();
    files
        .iter()
        .filter_map(|path| read_attachment(path).ok().flatten())
        .find_map(|attachment| name_in(&attachment))
}

/// The host's own id for the drive `drive`, as the `host.toml` of the
/// account that holds the drive names it; none where no attachment holds
/// the drive, as on a host that is not attached and for its own drive,
/// `local`, or where the attachments cannot be read
/// (flume-host-does-a-members-move-once-while-its-question-takes-it).
pub fn host_of_drive(drive: &str) -> Option<String> {
    host_of_drive_in(&accounts().ok()?, drive)
}

/// The host's id for the drive `drive`, of the attachments under
/// `accounts`: the host the file that attaches the drive's store names
/// ([`Accounts::attached`]).
fn host_of_drive_in(accounts: &Path, drive: &str) -> Option<String> {
    attaching(accounts, drive)
        .ok()
        .flatten()
        .map(|(_, attachment)| attachment.host_id)
}

/// The host's credential store, reached through
/// `weir_attach::credential_store` at each read and at no other time: only
/// a store's sync that asks for a token reads it, so no opening, and no
/// store with no backend, does. Each program that the read runs is a child
/// of flume host's (each-process-a-tool-starts-goes-through-weir-residents-child-call).
pub struct HostCredentials(Children);

impl KeyStore for HostCredentials {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        let _ = (name, key);
        Err(KeyError::Store {
            run: "a keep of the host's key".into(),
            why: "flume host only reads the key, and `flume host attach` alone keeps one".into(),
        })
    }

    fn read<'a>(&'a self, name: &'a KeyName, halt: &'a Halt) -> KeyRead<'a> {
        Box::pin(async move {
            let store = weir_attach::credential_store(Arc::new(self.0.clone()), halt).await?;
            store.read(name, halt).await
        })
    }
}

/// A read of a host's key, as a store of keys gives it.
pub(crate) type KeyRead<'a> =
    Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>>;

/// Where the host's attachments lie, and what signs a store's sync tokens:
/// flume's accounts folder, each account's `host.toml` in a folder of its
/// own, the store that keeps each host's key, and the calls' labels
/// (a-hosts-attachment-lies-in-flumes-configuration-folder,
/// a-hosts-key-is-kept-under-the-path-of-its-host-toml).
#[derive(Clone)]
pub struct Accounts {
    pub folder: PathBuf,
    pub keys: Arc<dyn KeyStore + Send + Sync>,
    pub labels: CallLabels,
}

impl Accounts {
    /// The host's own: [`accounts`], the host's credential store reached
    /// only when a sync asks a token ([`HostCredentials`]), each program of
    /// it run through `children`, and [`labels`].
    pub fn of_host(children: Children) -> Result<Accounts, String> {
        Ok(Accounts {
            folder: accounts()?,
            keys: Arc::new(HostCredentials(children)),
            labels: labels()?,
        })
    }

    /// What attaches the store of `drive`: the first `host.toml` of the
    /// accounts folder, in the order of the accounts' ids, that reads and
    /// names the drive, with the sync tokens that the host's key for that
    /// file signs; none for `local`, or where no file names it and every
    /// file reads. Where none that reads names it and a file does not
    /// read, it is refused, naming each such file and why
    /// (a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it,
    /// a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    pub fn attached(&self, drive: &str) -> Result<Option<weir_resident::sync::Attached>, String> {
        Ok(self.attaching(drive)?.attached)
    }

    /// What attaches the store of `drive` as the files stand now, as
    /// [`Accounts::attached`] gives it, read once with the backend that
    /// weir-resident gives the store through that file: the cloud's object
    /// at the file's origin, synced as the host that the file attaches,
    /// where the file lists flume's store among the drive's stores, as
    /// weir's [`Attachment::syncs`] answers; none where it does not, or
    /// where no file names the drive. flume host's lead holds each open
    /// store's backend against it at each run
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    pub fn attaching(&self, drive: &str) -> Result<Attaching, String> {
        Ok(match attaching(&self.folder, drive)? {
            Some((path, attachment)) => {
                let backend = if attachment.syncs(flume_core::drive::STORE, drive) {
                    weir_resident::sync::Backend::Cloud {
                        origin: attachment.cloud_origin,
                        host: attachment.host_id,
                    }
                } else {
                    weir_resident::sync::Backend::None
                };
                let tokens = weir_resident::sync::AttachedTokens::new(
                    &path,
                    self.keys.clone(),
                    self.labels.clone(),
                );
                Attaching {
                    attached: Some(weir_resident::sync::Attached {
                        host_toml: path,
                        tokens: Arc::new(tokens),
                    }),
                    backend,
                }
            }
            None => Attaching::default(),
        })
    }

    /// The attachment whose account holds the drive `drive`, none where no
    /// file names it; or the words naming each file that does not read.
    pub fn account_of(&self, drive: &str) -> Result<Option<super::socket::Attached>, String> {
        let found = attaching(&self.folder, drive)?;
        Ok(found.map(|(path, _)| super::socket::Attached::of(self, &path)))
    }

    /// The host's own id for the drive `drive`, as the file that attaches
    /// its store names it; none where no file attaches it.
    pub fn host_of(&self, drive: &str) -> Option<String> {
        host_of_drive_in(&self.folder, drive)
    }

    /// Each drive that a `host.toml` of the accounts folder that reads
    /// names, by its id, in order of the id ([`attached_drives`]); never a
    /// drive `host`, whose store id, `flume_host`, names flume's store of
    /// the host (a-store-of-a-drive-is-named-by-its-store-and-its-drive,
    /// no-drives-id-is-host).
    pub fn drives(&self) -> Vec<String> {
        attached_drives(&self.folder)
            .into_iter()
            .map(|drive| drive.id)
            .collect()
    }
}

/// What attaches the store of a drive at one reading of the accounts
/// folder: the `host.toml` that names the drive and the source of its sync
/// tokens, none where no file names it, and the backend that it gives the
/// store, none with no file.
pub struct Attaching {
    pub attached: Option<weir_resident::sync::Attached>,
    pub backend: weir_resident::sync::Backend,
}

impl Default for Attaching {
    fn default() -> Attaching {
        Attaching {
            attached: None,
            backend: weir_resident::sync::Backend::None,
        }
    }
}

impl Attaching {
    /// Whether a store opened with the `host.toml` at `host_toml`, or
    /// none, whose backend is `backend`, syncs as this reading says it
    /// does.
    pub fn holds(&self, host_toml: Option<&Path>, backend: &weir_resident::sync::Backend) -> bool {
        self.attached
            .as_ref()
            .map(|attached| attached.host_toml.as_path())
            == host_toml
            && self.backend == *backend
    }
}

/// The first `host.toml` under `accounts`, in the order of the accounts'
/// ids, that reads and names `drive`, with its attachment; none for
/// `local`, or where none names it and every file reads; or the words
/// naming each file that does not read, where none that reads names it.
fn attaching(accounts: &Path, drive: &str) -> Result<Option<(PathBuf, Attachment)>, String> {
    if drive == flume_core::drive::LOCAL_DRIVE {
        return Ok(None);
    }
    let paths = account_files(accounts).map_err(|error| {
        format!(
            "the accounts folder {} cannot be read: {error}",
            accounts.display()
        )
    })?;
    let mut unread = vec![];
    for path in paths {
        match read_attachment(&path) {
            Ok(Some(attachment)) if attachment.drives.iter().any(|named| named.id == drive) => {
                return Ok(Some((path, attachment)));
            }
            Ok(_) => {}
            Err(error) => unread.push(error.to_string()),
        }
    }
    if unread.is_empty() {
        Ok(None)
    } else {
        Err(format!(
            "no host.toml that reads names the drive {drive}, so its store {} stays closed: {}",
            flume_core::drive::store_id_of(drive),
            unread.join("; ")
        ))
    }
}

/// Each drive that a `host.toml` under `accounts` that reads names, by
/// its id with the name the first file to name it gives, in the order of
/// the accounts' ids, each once, in order of the id; none where the folder
/// does not exist or cannot be read. A file that does not read names no
/// drive (a-places-drive-is-the-one-its-launch-names). A drive `host` is
/// left out.
pub fn attached_drives(accounts: &Path) -> Vec<AttachedDrive> {
    let mut drives: std::collections::BTreeMap<String, Option<String>> =
        std::collections::BTreeMap::new();
    for attachment in account_files(accounts)
        .unwrap_or_default()
        .iter()
        .filter_map(|path| read_attachment(path).ok().flatten())
    {
        // A drive `host` would have the store id `flume_host`, which names
        // flume's store of the host, so the host serves no such drive
        // (a-store-of-a-drive-is-named-by-its-store-and-its-drive,
        // no-drives-id-is-host).
        for drive in attachment
            .drives
            .into_iter()
            .filter(|drive| drive.id != flume_seams::HOST_STORE)
        {
            drives.entry(drive.id).or_insert(drive.name);
        }
    }
    drives
        .into_iter()
        .map(|(id, name)| AttachedDrive { id, name })
        .collect()
}

/// The path of each account's `host.toml` under `accounts` that stands,
/// in the order of the accounts' ids; none where the folder does not
/// exist, or the words saying why it cannot be read.
pub(crate) fn account_files(accounts: &Path) -> Result<Vec<PathBuf>, std::io::Error> {
    let entries = match std::fs::read_dir(accounts) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(error) => return Err(error),
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path().join(FILE))
        .filter(|path| path.exists())
        .collect();
    paths.sort();
    Ok(paths)
}

/// Each account's attachment under `accounts`, in the order of the
/// accounts' ids. A `host.toml` that a person wrote, or one of the
/// attach's that does not read, is refused, naming it.
fn held(accounts: &Path) -> Result<Vec<Held>, String> {
    let paths = account_files(accounts).map_err(|error| {
        format!(
            "{} cannot be read: {error}, and nothing was sent",
            accounts.display()
        )
    })?;
    let mut held = vec![];
    for path in paths {
        can_write_attachment(&path).map_err(|error| said(&error))?;
        if let Some(attachment) = read_attachment(&path).map_err(|error| said(&error))? {
            held.push(Held { path, attachment });
        }
    }
    Ok(held)
}

/// The key that `store` keeps for the account's `host.toml` at `path`,
/// whatever cloud the file names. Where the host holds no file there, or
/// the store gives back none or another host's key for it, there is no
/// key to send: the cloud takes a key made new for the account.
async fn kept_key(
    held: &[Held],
    path: &Path,
    store: &dyn KeyStore,
) -> Result<Option<HostKey>, String> {
    let Some(held) = held.iter().find(|held| held.path == path) else {
        return Ok(None);
    };
    match key_of(&held.path, &held.attachment, store, &Halt::default()).await {
        Ok(key) => Ok(Some(key)),
        Err(KeyError::NoneKept(_) | KeyError::AnotherHost { .. }) => Ok(None),
        Err(error) => Err(said(&error)),
    }
}

/// The words of a call that failed, in flume's own words: what the cloud
/// said, or why the call did not reach it or could not be read.
fn call_words(error: &CallError) -> String {
    match error {
        CallError::Failed {
            call,
            origin,
            failure: Failure::Unreached(why),
            ..
        } => format!(
            "{} with {origin} did not reach the cloud: {why}",
            call.words()
        ),
        CallError::Failed {
            call,
            origin,
            failure: Failure::Unreadable(why),
            ..
        } => format!(
            "{} with {origin} gave an answer flume does not read: {why}",
            call.words()
        ),
        other => other.to_string(),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use futures::executor::block_on;
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;
    use std::sync::Mutex;
    use weir_attach::{credential_store_for, Call, Drive, Runs, StoreEnd, StoreRun, ATTACH_LINE};

    const CLOUD: &str = "https://cloud.example/console/";
    const ORIGIN: &str = "https://cloud.example";
    /// An attach code of the cloud's form, for `acct-1`.
    const CODE: &str = "bda1.acct-1.code-7f3a.c2VjcmV0";
    /// A host's id, as the cloud names a host.
    pub(crate) const HOST_ID: &str = "hst-0123456789abcdef0123456789abcdef";

    /// A store in memory, each key kept under its name's account; one that
    /// forgets keeps without error and gives back none. weir's store is
    /// `Send` and `Sync`, so its keys lie behind a mutex.
    #[derive(Default)]
    struct Memory {
        keys: Mutex<BTreeMap<String, HostKey>>,
        forgets: bool,
    }

    impl KeyStore for Memory {
        fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
            if !self.forgets {
                self.keys
                    .lock()
                    .unwrap()
                    .insert(name.account().to_string(), key.clone());
            }
            Ok(())
        }

        fn read<'a>(&'a self, name: &'a KeyName, _: &'a Halt) -> KeyRead<'a> {
            let key = self.keys.lock().unwrap().get(name.account()).cloned();
            Box::pin(std::future::ready(Ok(key)))
        }
    }

    impl Memory {
        fn kept(&self) -> Vec<HostKey> {
            self.keys.lock().unwrap().values().cloned().collect()
        }

        /// The key kept under the name of the `host.toml` at `path`.
        fn kept_at(&self, path: &Path) -> Option<HostKey> {
            let name = KeyName::of(path).expect("an absolute path");
            self.keys.lock().unwrap().get(name.account()).cloned()
        }
    }

    /// The child call of a store that runs nothing.
    struct NoRuns;

    impl Runs for NoRuns {
        fn run<'a>(
            &'a self,
            run: StoreRun,
            _: &'a Halt,
        ) -> Pin<Box<dyn Future<Output = std::io::Result<StoreEnd>> + Send + 'a>> {
            panic!("a store that is refused ran {run:?}")
        }
    }

    /// A computer that its system names `studio`, with no name given.
    const STUDIO: Names<'static> = Names {
        given: None,
        system: "studio",
    };

    /// `name` given to a computer that its system names `studio`.
    fn given(name: &str) -> Names<'_> {
        Names {
            given: Some(name),
            ..STUDIO
        }
    }

    /// One call the fake took.
    #[derive(Debug)]
    struct Called {
        statement_prefix: String,
        auth_scheme: String,
        address: String,
        code: String,
        key: HostKey,
        machine: String,
    }

    /// How the fake answers.
    #[derive(Clone, Copy)]
    enum Told {
        /// Attaches the host to the account with the drive `atlas`, whose
        /// stores are [`ATLAS_STORES`], and the drive `bare`, which holds
        /// none, and refuses as `another-account` a key that another
        /// account holds.
        Attach(&'static str),
        /// Refuses under the check, with its words.
        Refuse(&'static str, &'static str),
        /// Reaches no cloud.
        Unreached,
    }

    /// A cloud that records each call and answers as told, running `then`
    /// first where it is given. Like the cloud, it holds each key it
    /// attached under its account.
    struct Fake {
        told: Cell<Told>,
        calls: RefCell<Vec<Called>>,
        holds: RefCell<BTreeMap<String, String>>,
        then: Option<Box<dyn Fn()>>,
    }

    fn fake(told: Told) -> Fake {
        Fake {
            told: Cell::new(told),
            calls: RefCell::default(),
            holds: RefCell::default(),
            then: None,
        }
    }

    impl Cloud for Fake {
        async fn attach(
            &self,
            labels: &CallLabels,
            address: &str,
            code: &str,
            key: &HostKey,
            machine: &str,
        ) -> Result<Attachment, CallError> {
            self.calls.borrow_mut().push(Called {
                statement_prefix: labels.statement_prefix().to_string(),
                auth_scheme: labels.auth_scheme().to_string(),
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
                tries: 1,
            };
            let refused = |refused: &str, words: &str| {
                failed(Failure::Refused {
                    status: 403,
                    refused: refused.into(),
                    words: words.into(),
                })
            };
            match self.told.get() {
                Told::Attach(account) => {
                    let mut holds = self.holds.borrow_mut();
                    let held = holds.entry(key.id()).or_insert_with(|| account.to_string());
                    if held != account {
                        return Err(refused(
                            "another-account",
                            "This host's key is another account's host's: attach with a new key.",
                        ));
                    }
                    Ok(Attachment {
                        host_id: key.id(),
                        account_id: account.into(),
                        cloud_origin: origin.clone(),
                        drives: vec![
                            Drive {
                                id: "drv-0d4f".into(),
                                name: Some("atlas".into()),
                                stores: ATLAS_STORES.iter().map(|&store| store.into()).collect(),
                            },
                            Drive {
                                id: "drv-7a21".into(),
                                name: Some("bare".into()),
                                stores: vec![],
                            },
                        ],
                        tools: toml::Table::new(),
                    })
                }
                Told::Refuse(check, words) => Err(refused(check, words)),
                Told::Unreached => Err(failed(Failure::Unreached("no connection was made".into()))),
            }
        }
    }

    /// A scratch host: its configuration, state and data folders, each
    /// empty, and the folder of its attachments.
    struct Host {
        root: PathBuf,
        accounts: PathBuf,
    }

    /// An attach code of the cloud's form, for the account `account`.
    fn code_of(account: &str) -> String {
        format!("bda1.{account}.code-7f3a.c2VjcmV0")
    }

    fn host(test: &str) -> Host {
        let root = std::env::temp_dir().join(format!("flume-attach-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for folder in ["config", "state", "data"] {
            std::fs::create_dir_all(root.join(folder)).expect("the scratch host's folders");
        }
        let accounts = root.join("config").join("flume").join("accounts");
        Host { root, accounts }
    }

    impl Host {
        /// An attach with the code of the account that `cloud` is told to
        /// attach, `acct-1`'s where it refuses or reaches no cloud.
        fn attach(&self, cloud: &Fake, store: &Memory) -> Answer {
            let code = match cloud.told.get() {
                Told::Attach(account) => code_of(account),
                Told::Refuse(..) | Told::Unreached => CODE.to_string(),
            };
            self.attach_as(&code, STUDIO, false, cloud, store)
        }

        fn attach_as(
            &self,
            code: &str,
            names: Names<'_>,
            new_key: bool,
            cloud: &Fake,
            store: &Memory,
        ) -> Answer {
            block_on(attach(
                CLOUD,
                code,
                new_key,
                &self.accounts,
                names,
                cloud,
                Ok(store),
            ))
        }

        /// The `host.toml` of the account.
        fn file(&self, account: &str) -> PathBuf {
            account_file(&self.accounts, account).expect("an account's file")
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

        fn text(&self, account: &str) -> String {
            std::fs::read_to_string(self.file(account)).expect("host.toml")
        }

        /// Writes `text` as the account's `host.toml`.
        fn write(&self, account: &str, text: &str) {
            let file = self.file(account);
            std::fs::create_dir_all(file.parent().expect("a folder")).expect("the folder");
            std::fs::write(&file, text).expect("host.toml");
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
        let cloud = fake(told);
        let store = Memory::default();
        let answer = host.attach(&cloud, &store);
        (host, answer, cloud, store)
    }

    const ACCT_1: Told = Told::Attach("acct-1");
    const ACCT_2: Told = Told::Attach("acct-2");

    /// The stores that the fake's cloud keeps for the drive `atlas`.
    const ATLAS_STORES: [&str; 3] = ["flume", "notes", "timber"];

    /// An attachment of the account `account` at the fake's cloud, of the
    /// host `host`, naming each of `drives`, each with flume's store among
    /// its stores, as the attach writes it.
    fn attachment_of(host: &str, account: &str, drives: &[&str]) -> Attachment {
        Attachment {
            host_id: host.into(),
            account_id: account.into(),
            cloud_origin: Origin::of_address(CLOUD).expect("the fake's origin"),
            drives: drives
                .iter()
                .map(|id| Drive {
                    id: (*id).into(),
                    name: None,
                    stores: vec![flume_core::drive::STORE.into()],
                })
                .collect(),
            tools: toml::Table::new(),
        }
    }

    /// A key store in memory that a store's sync can hold: each key kept
    /// under its name's account, a count of its reads, and the account of
    /// each name read.
    #[derive(Default)]
    pub(crate) struct MemoryKeys {
        keys: std::sync::Mutex<BTreeMap<String, HostKey>>,
        pub(crate) reads: std::sync::atomic::AtomicUsize,
        pub(crate) named: std::sync::Mutex<Vec<String>>,
    }

    impl KeyStore for MemoryKeys {
        fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
            self.keys
                .lock()
                .expect("the keys")
                .insert(name.account().to_string(), key.clone());
            Ok(())
        }

        fn read<'a>(&'a self, name: &'a KeyName, _: &'a Halt) -> KeyRead<'a> {
            self.reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.named
                .lock()
                .expect("the names")
                .push(name.account().to_string());
            let key = self
                .keys
                .lock()
                .expect("the keys")
                .get(name.account())
                .cloned();
            Box::pin(std::future::ready(Ok(key)))
        }
    }

    /// Writes the attachment of `account` naming `drives`, as the attach
    /// writes it, under `accounts`.
    pub(crate) fn write_account(accounts: &Path, account: &str, drives: &[&str]) -> PathBuf {
        write_account_at(accounts, account, CLOUD, drives)
    }

    /// Writes the attachment of `account` to the cloud at `cloud`, of the
    /// host [`HOST_ID`], naming `drives`, as the attach writes it, under
    /// `accounts`.
    pub(crate) fn write_account_at(
        accounts: &Path,
        account: &str,
        cloud: &str,
        drives: &[&str],
    ) -> PathBuf {
        let file = account_file(accounts, account).expect("an account's file");
        std::fs::create_dir_all(file.parent().expect("a folder")).expect("the folder");
        let attachment = Attachment {
            cloud_origin: Origin::of_address(cloud).expect("the cloud's origin"),
            ..attachment_of(HOST_ID, account, drives)
        };
        write_attachment(&file, &attachment).expect("host.toml");
        file
    }

    /// A drive's store has the cloud's object as its backend only where
    /// the file that names the drive lists flume's store among its stores,
    /// as weir-resident gives it, so flume host's lead holds an open store
    /// to the backend it has: a drive that lists none, or other stores
    /// alone, has no backend through the file
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    #[test]
    fn a_drives_store_syncs_only_where_its_drive_lists_flumes_store() {
        let host = host("drives-stores");
        let accounts = Accounts {
            folder: host.accounts.clone(),
            keys: Arc::new(MemoryKeys::default()),
            labels: labels().expect("the calls' labels"),
        };
        let file = account_file(&host.accounts, "acct-1").expect("an account's file");
        std::fs::create_dir_all(file.parent().expect("a folder")).expect("the folder");
        let drive = |id: &str, stores: &[&str]| Drive {
            id: id.into(),
            name: None,
            stores: stores.iter().map(|&store| store.into()).collect(),
        };
        let attachment = Attachment {
            drives: vec![
                drive("drv-a", &["flume", "timber"]),
                drive("drv-b", &["timber"]),
                drive("drv-c", &[]),
            ],
            ..attachment_of(HOST_ID, "acct-1", &[])
        };
        write_attachment(&file, &attachment).expect("host.toml");
        let cloud = weir_resident::sync::Backend::Cloud {
            origin: Origin::of_address(CLOUD).expect("the fake's origin"),
            host: HOST_ID.into(),
        };
        for (id, backend) in [
            ("drv-a", cloud),
            ("drv-b", weir_resident::sync::Backend::None),
            ("drv-c", weir_resident::sync::Backend::None),
        ] {
            let attaching = accounts.attaching(id).expect("the file reads");
            assert!(
                attaching.holds(Some(&file), &backend),
                "{id} attached by {} with {backend:?}",
                file.display()
            );
        }
    }

    /// drive-stores' "The store of a drive syncs through its account's
    /// host.toml": two accounts' files, the second in order naming the
    /// drive, its opening taking the second's, and `local`'s none; then a
    /// file that does not read beside one that names another drive,
    /// refusing a drive neither names, naming the file.
    #[test]
    fn a_drives_store_takes_the_first_accounts_host_toml_that_names_it() {
        let host = host("drives-store");
        let keys = Arc::new(MemoryKeys::default());
        let accounts = Accounts {
            folder: host.accounts.clone(),
            keys: keys.clone(),
            labels: labels().expect("the calls' labels"),
        };
        write_account(&host.accounts, "acct-1", &["drv-b"]);
        let second = write_account(&host.accounts, "acct-2", &["drv-a", "drv-c"]);
        let attached = accounts
            .attached("drv-a")
            .expect("the files read")
            .expect("a file names drv-a");
        assert_eq!(attached.host_toml, second);
        assert!(accounts.attached("local").expect("no file").is_none());
        assert!(accounts
            .attached("drv-z")
            .expect("every file reads")
            .is_none());
        assert_eq!(accounts.host_of("drv-a").as_deref(), Some(HOST_ID));
        assert_eq!(accounts.host_of("local"), None);
        assert_eq!(accounts.drives(), vec!["drv-a", "drv-b", "drv-c"]);
        assert_eq!(
            keys.reads.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "no key read before a sync asks a token"
        );

        host.write("acct-0", "not an attachment");
        let unread = host.file("acct-0");
        let words = accounts
            .attached("drv-z")
            .expect_err("a file that does not read could name drv-z");
        assert!(words.contains(&unread.display().to_string()), "{words}");
        assert!(words.contains("drv-z"), "{words}");
        assert_eq!(
            accounts
                .attached("drv-b")
                .expect("a file that reads names drv-b")
                .map(|attached| attached.host_toml),
            Some(host.file("acct-1"))
        );
    }

    // The checks, in their order, each sending nothing.

    /// seam-contracts' "The host's attachments": the drives of two
    /// accounts' files, each once in order of its id with the name its
    /// file gives it; a drive that a later account's file names again
    /// keeps the first file's name; a file that does not read names none;
    /// and an accounts folder that does not exist, none.
    #[test]
    fn the_attached_drives_are_each_drive_an_accounts_host_toml_names() {
        let host = host("attached-drives");
        let written = |account: &str, drives: &[&str], named: &[(&str, &str)]| {
            let file = host.file(account);
            std::fs::create_dir_all(file.parent().expect("a folder")).expect("the folder");
            let mut attachment = attachment_of(HOST_ID, account, drives);
            for drive in &mut attachment.drives {
                drive.name = named
                    .iter()
                    .find(|(id, _)| *id == drive.id)
                    .map(|(_, name)| name.to_string());
            }
            write_attachment(&file, &attachment).expect("host.toml");
        };
        written("acct-1", &["drv-b"], &[]);
        written("acct-2", &["drv-c", "drv-a"], &[("drv-a", "vpp")]);
        let drive = |id: &str, name: Option<&str>| AttachedDrive {
            id: id.to_string(),
            name: name.map(str::to_string),
        };
        let read = vec![
            drive("drv-a", Some("vpp")),
            drive("drv-b", None),
            drive("drv-c", None),
        ];
        assert_eq!(attached_drives(&host.accounts), read);
        written(
            "acct-3",
            &["drv-a", "drv-b"],
            &[("drv-a", "atlas"), ("drv-b", "atlas")],
        );
        assert_eq!(
            attached_drives(&host.accounts),
            read,
            "a later account's file names no drive anew"
        );
        host.write("acct-0", "not an attachment");
        assert_eq!(
            attached_drives(&host.accounts),
            read,
            "a file that does not read names no drive"
        );
        assert!(attached_drives(&host.root.join("none")).is_empty());
    }

    #[test]
    fn the_hosts_id_for_a_drive_is_the_one_its_accounts_attachment_names() {
        let host = host("drive-host");
        let cloud = fake(ACCT_1);
        let Answer::Attached { host: id, .. } = host.attach(&cloud, &Memory::default()) else {
            panic!("the host was not attached");
        };
        assert_eq!(host_of_drive_in(&host.accounts, "drv-0d4f"), Some(id));
        // No attachment holds the host's own drive, nor a drive of none.
        assert_eq!(host_of_drive_in(&host.accounts, "local"), None);
        assert_eq!(host_of_drive_in(&host.accounts, "drv-ffff"), None);
        assert_eq!(host_of_drive_in(&host.root.join("none"), "drv-0d4f"), None);
    }

    #[test]
    fn checked_a_host_toml_a_person_wrote() {
        let host = host("person");
        let written = "# my own notes\nhost_id = \"mine\"\n";
        host.write("acct-1", written);
        let cloud = fake(ACCT_1);
        let answer = host.attach(&cloud, &Memory::default());
        assert!(
            refusal(&answer).contains(&host.file("acct-1").display().to_string()),
            "{answer:?}"
        );
        assert!(cloud.calls.borrow().is_empty());
        assert_eq!(host.text("acct-1"), written);
    }

    #[test]
    fn checked_a_host_toml_that_does_not_read() {
        let host = host("unread");
        let written = format!(
            "{ATTACH_LINE}\nformat = \"weir-attachment/1\"\naccount_id = \"acct-1\"\ncloud_origin = \"{ORIGIN}\"\ndrives = []\n"
        );
        host.write("acct-1", &written);
        let cloud = fake(ACCT_1);
        let answer = host.attach(&cloud, &Memory::default());
        let words = refusal(&answer);
        assert!(
            words.contains(&host.file("acct-1").display().to_string()),
            "{words}"
        );
        assert!(words.contains("host_id"), "{words}");
        assert!(cloud.calls.borrow().is_empty());
        assert_eq!(host.text("acct-1"), written);
    }

    #[test]
    fn checked_an_address_that_is_no_origin() {
        let host = host("origin");
        let cloud = fake(ACCT_1);
        let store = Memory::default();
        let answer = block_on(attach(
            "not-an-origin",
            CODE,
            false,
            &host.accounts,
            STUDIO,
            &cloud,
            Ok(&store),
        ));
        assert!(refusal(&answer).contains("not-an-origin"), "{answer:?}");
        assert!(cloud.calls.borrow().is_empty());
        assert!(store.kept().is_empty());
    }

    /// host-attachment's "A code of another form": each refused before
    /// anything is sent, its words holding no part of the code.
    #[test]
    fn checked_a_code_of_another_form() {
        let host = host("code-form");
        let cloud = fake(ACCT_1);
        let store = Memory::default();
        for code in [
            "ac-7f3a9c41d2e8b605",
            "bda1.acct-1.code-7f3a",
            "bda1.acct-1.code-7f3a.c2VjcmV0.bW9yZQ",
            "bda1..code-7f3a.c2VjcmV0",
        ] {
            let answer = host.attach_as(code, STUDIO, false, &cloud, &store);
            let words = refusal(&answer);
            assert!(
                words.contains("the attach code is not of the form bda1.<account>.<code>.<secret>"),
                "{words}"
            );
            for text in [answer.to_json(), crate::commands::print::person(&answer)] {
                for part in ["7f3a9c41d2e8b605", "code-7f3a", "c2VjcmV0", "bW9yZQ"] {
                    assert!(!text.contains(part), "{part} in {text}");
                }
            }
        }
        assert!(cloud.calls.borrow().is_empty());
        assert!(store.kept().is_empty());
        assert!(host.files().is_empty());
    }

    /// host-attachment's "A code whose account names no folder".
    #[test]
    fn checked_a_code_whose_account_names_no_folder() {
        let host = host("code-account");
        let cloud = fake(ACCT_1);
        let store = Memory::default();
        let answer = host.attach_as(
            "bda1.acct_7~Z.code-7f3a.c2VjcmV0",
            STUDIO,
            false,
            &cloud,
            &store,
        );
        let words = refusal(&answer);
        assert!(words.contains("names no folder"), "{words}");
        assert!(words.contains("acct_7~Z"), "{words}");
        assert!(cloud.calls.borrow().is_empty());
        assert!(store.kept().is_empty());
        assert!(host.files().is_empty());
    }

    /// host-attachment's "The address before the code".
    #[test]
    fn checked_the_address_before_the_code() {
        let host = host("address-code");
        let cloud = fake(ACCT_1);
        let store = Memory::default();
        let answer = block_on(attach(
            "not-an-origin",
            "ac-7f3a9c41d2e8b605",
            false,
            &host.accounts,
            STUDIO,
            &cloud,
            Ok(&store),
        ));
        assert!(refusal(&answer).contains("not-an-origin"), "{answer:?}");
        assert!(cloud.calls.borrow().is_empty());
        assert!(store.kept().is_empty());
        assert!(host.files().is_empty());
    }

    #[test]
    fn checked_no_credential_store() {
        let host = host("no-store");
        let cloud = fake(ACCT_1);
        let runs = Arc::new(NoRuns);
        let store = block_on(credential_store_for("freebsd", runs, &Halt::default()));
        let answer = block_on(attach(
            CLOUD,
            CODE,
            false,
            &host.accounts,
            STUDIO,
            &cloud,
            store.as_deref().map_err(Clone::clone),
        ));
        assert!(refusal(&answer).contains("freebsd"), "{answer:?}");
        assert!(cloud.calls.borrow().is_empty());
    }

    #[test]
    fn checked_a_machine_with_no_name() {
        let host = host("no-name");
        let cloud = fake(ACCT_1);
        let store = Memory::default();
        let answer = host.attach_as(
            CODE,
            Names {
                given: None,
                system: "",
            },
            false,
            &cloud,
            &store,
        );
        assert!(
            refusal(&answer).contains("the machine has no name"),
            "{answer:?}"
        );
        assert!(cloud.calls.borrow().is_empty());
        assert!(store.kept().is_empty());
    }

    // The write.

    #[test]
    fn writes_a_first_attach() {
        let (host, answer, cloud, store) = attach_told("first", ACCT_1);
        let (id, account) = attached(&answer);
        assert_eq!(account, "acct-1");
        let text = host.text("acct-1");
        assert!(text.starts_with(ATTACH_LINE), "{text}");
        for part in [id, "acct-1", ORIGIN, "atlas"] {
            assert!(text.contains(part), "{part} in {text}");
        }
        assert_eq!(cloud.calls.borrow().len(), 1);
        assert_eq!(host.files(), vec![host.file("acct-1")]);
        assert_eq!(
            store.kept_at(&host.file("acct-1")),
            Some(cloud.calls.borrow()[0].key.clone())
        );
    }

    /// The attach writes each drive's stores into host.toml as the cloud's
    /// answer gives them, and `stores = []` for a drive that holds none, so
    /// each tool's weir syncs the stores the cloud keeps
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    #[test]
    fn writes_each_drives_stores() {
        let (host, answer, _, _) = attach_told("stores", ACCT_1);
        attached(&answer);
        let written = read_attachment(&host.file("acct-1"))
            .expect("host.toml reads")
            .expect("host.toml");
        let stores = |id: &str| {
            written
                .drives
                .iter()
                .find(|drive| drive.id == id)
                .map(|drive| drive.stores.clone())
        };
        assert_eq!(
            stores("drv-0d4f"),
            Some(ATLAS_STORES.map(String::from).to_vec())
        );
        assert_eq!(stores("drv-7a21"), Some(vec![]));
        let text = host.text("acct-1");
        assert!(
            text.contains(r#"stores = ["flume", "notes", "timber"]"#),
            "{text}"
        );
        assert!(text.contains("stores = []"), "{text}");
        for store in ATLAS_STORES {
            assert!(written.syncs(store, "drv-0d4f"), "{store} of atlas syncs");
            assert!(!written.syncs(store, "drv-7a21"), "{store} of bare syncs");
        }
    }

    #[test]
    fn writes_again_keeping_a_tools_key() {
        let host = host("again");
        let store = Memory::default();
        host.attach(&fake(ACCT_1), &store);
        let kept = format!("{}\n[mill]\nrevision = 7\n", host.text("acct-1"));
        host.write("acct-1", &kept);
        let answer = host.attach(&fake(ACCT_1), &store);
        attached(&answer);
        let table: toml::Table = toml::from_str(&host.text("acct-1")).expect("host.toml reads");
        assert_eq!(
            table.get("mill").and_then(|mill| mill.get("revision")),
            Some(&toml::Value::Integer(7))
        );
        assert_eq!(host.files(), vec![host.file("acct-1")]);
    }

    /// host-attachment's "An attach again at the cloud's new address": the
    /// key kept for the account is sent, and its file takes the new origin
    /// and keeps the tool's key.
    #[test]
    fn key_kept_for_an_attach_at_the_clouds_new_address() {
        let host = host("new-address");
        let store = Memory::default();
        let cloud = fake(ACCT_1);
        let once = block_on(attach(
            "https://old.example",
            CODE,
            false,
            &host.accounts,
            STUDIO,
            &cloud,
            Ok(&store),
        ));
        let first = attached(&once).0.to_string();
        let tooled = format!("{}\n[mill]\nrevision = 7\n", host.text("acct-1"));
        host.write("acct-1", &tooled);

        let answer = host.attach(&cloud, &store);
        let Answer::Attached {
            host: id,
            account,
            cloud: origin,
            ..
        } = &answer
        else {
            panic!("an attach, not {answer:?}");
        };
        assert_eq!((id.as_str(), account.as_str()), (first.as_str(), "acct-1"));
        assert_eq!(origin, ORIGIN);
        let calls = cloud.calls.borrow();
        assert_eq!(calls.len(), 2, "one call for each attach: {calls:?}");
        assert_eq!(calls[1].address, CLOUD);
        assert_eq!(calls[1].code, code_of("acct-1"));
        assert_eq!(calls[1].key, calls[0].key);

        let written = read_attachment(&host.file("acct-1"))
            .expect("host.toml reads")
            .expect("host.toml stands");
        assert_eq!(written.cloud_origin.as_str(), ORIGIN);
        assert_eq!(written.host_id, first);
        let table: toml::Table = toml::from_str(&host.text("acct-1")).expect("host.toml reads");
        assert_eq!(
            table.get("mill").and_then(|mill| mill.get("revision")),
            Some(&toml::Value::Integer(7))
        );
        assert_eq!(store.kept(), vec![calls[0].key.clone()]);
        assert_eq!(host.files(), vec![host.file("acct-1")]);
    }

    #[test]
    fn writes_a_second_account_beside_the_first() {
        // host-attachment's "A second account": the code of an account the
        // host holds no file of is sent once, with a key made new and never
        // the first account's; the first stays as it was.
        let host = host("second");
        let store = Memory::default();
        let cloud = fake(ACCT_1);
        let once = host.attach(&cloud, &store);
        let first = attached(&once).0.to_string();
        let tooled = format!("{}\n[mill]\nrevision = 7\n", host.text("acct-1"));
        host.write("acct-1", &tooled);
        let first_key = store.kept_at(&host.file("acct-1"));

        cloud.told.set(ACCT_2);
        let answer = host.attach(&cloud, &store);
        let (second, account) = attached(&answer);
        assert_eq!(account, "acct-2");
        assert_ne!(second, first);
        let Answer::Attached { file, .. } = &answer else {
            unreachable!()
        };
        assert_eq!(*file, host.file("acct-2").display().to_string());
        let calls = cloud.calls.borrow();
        assert_eq!(calls.len(), 2, "one call for each attach: {calls:?}");
        assert_eq!(calls[1].code, code_of("acct-2"));
        assert_ne!(Some(calls[1].key.clone()), first_key);

        assert_eq!(host.text("acct-1"), tooled);
        assert_eq!(store.kept_at(&host.file("acct-1")), first_key);
        assert_eq!(
            store.kept_at(&host.file("acct-2")),
            Some(calls[1].key.clone())
        );
        let table: toml::Table = toml::from_str(&host.text("acct-2")).expect("host.toml reads");
        assert!(!table.contains_key("mill"), "{table}");
        assert_eq!(host.files(), vec![host.file("acct-1"), host.file("acct-2")]);
    }

    #[test]
    fn sends_no_key_of_another_account() {
        // host-attachment's "A key of another account": the key kept for
        // `acct-9`, of another cloud, is not sent with a code of `acct-1`.
        let host = host("other-account");
        let store = Memory::default();
        block_on(attach(
            "https://elsewhere.example",
            &code_of("acct-9"),
            false,
            &host.accounts,
            STUDIO,
            &fake(Told::Attach("acct-9")),
            Ok(&store),
        ));
        let elsewhere = store.kept_at(&host.file("acct-9")).expect("a key kept");
        let cloud = fake(ACCT_1);
        attached(&host.attach(&cloud, &store));
        let calls = cloud.calls.borrow();
        assert_eq!(calls.len(), 1, "{calls:?}");
        assert_eq!(calls[0].code, code_of("acct-1"));
        assert_ne!(calls[0].key, elsewhere);
    }

    // The words of host calls version 1, its labels, and the machine.

    #[test]
    fn calls_with_the_words_of_host_calls_version_1() {
        let (_, answer, cloud, _) = attach_told("words", ACCT_1);
        attached(&answer);
        let calls = cloud.calls.borrow();
        let [called] = &calls[..] else {
            panic!("one call, not {calls:?}");
        };
        assert_eq!(called.statement_prefix, "boomdrive");
        assert_eq!(called.auth_scheme, "BoomdriveHost");
        assert_eq!(called.machine, "studio");
        assert_eq!(called.address, CLOUD);
        assert_eq!(called.code, CODE);
    }

    // The key.

    #[test]
    fn key_kept_for_an_attach_again() {
        let host = host("key-kept");
        let store = Memory::default();
        let first = fake(ACCT_1);
        let once = host.attach(&first, &store);
        let again = fake(ACCT_1);
        let twice = host.attach(&again, &store);
        assert_eq!(again.calls.borrow().len(), 1);
        assert_eq!(first.calls.borrow()[0].key, again.calls.borrow()[0].key);
        assert_eq!(attached(&once).0, attached(&twice).0);
    }

    /// host-attachment's "The code chooses the key": of the two accounts'
    /// keys, the code's account's alone is sent.
    #[test]
    fn key_chosen_by_the_code() {
        let host = host("key-chosen");
        let store = Memory::default();
        host.attach(&fake(ACCT_1), &store);
        let second = host.attach(&fake(ACCT_2), &store);
        let second = attached(&second).0.to_string();
        let kept = store.kept_at(&host.file("acct-2"));
        assert_ne!(kept, store.kept_at(&host.file("acct-1")));
        let cloud = fake(ACCT_2);
        let answer = host.attach(&cloud, &store);
        let calls = cloud.calls.borrow();
        let [called] = &calls[..] else {
            panic!("one call, not {calls:?}");
        };
        assert_eq!(called.code, code_of("acct-2"));
        assert_eq!(Some(called.key.clone()), kept);
        assert_eq!(attached(&answer), (second.as_str(), "acct-2"));
    }

    #[test]
    fn key_made_new_on_the_ask() {
        let host = host("key-new");
        let store = Memory::default();
        let first = fake(ACCT_1);
        let once = host.attach(&first, &store);
        let again = fake(ACCT_1);
        let twice = host.attach_as(CODE, STUDIO, true, &again, &store);
        assert_eq!(again.calls.borrow().len(), 1);
        assert_ne!(first.calls.borrow()[0].key, again.calls.borrow()[0].key);
        assert_ne!(attached(&once).0, attached(&twice).0);
        assert_eq!(store.kept(), vec![again.calls.borrow()[0].key.clone()]);
        assert!(host.text("acct-1").contains(attached(&twice).0));
    }

    #[test]
    fn key_kept_where_a_new_key_is_refused() {
        // "A refused attach writes nothing": the key made on the ask is
        // kept only once the cloud takes it, so a lapsed code leaves the
        // kept key, and the host.toml that names its host, as they were.
        let host = host("key-refused");
        let store = Memory::default();
        host.attach(&fake(ACCT_1), &store);
        let key = store.kept_at(&host.file("acct-1"));
        let text = host.text("acct-1");
        let answer = host.attach_as(CODE, STUDIO, true, &fake(LAPSED), &store);
        assert!(refusal(&answer).contains("lapsed"), "{answer:?}");
        assert_eq!(store.kept_at(&host.file("acct-1")), key);
        assert_eq!(store.kept().len(), 1);
        assert_eq!(host.text("acct-1"), text);
    }

    /// host-attachment's "A host.toml whose key is not kept": a key made
    /// new is sent, kept under the file's path once the cloud takes it.
    #[test]
    fn key_made_new_where_none_is_kept() {
        let host = host("key-none-kept");
        let store = Memory::default();
        let file = write_account(&host.accounts, "acct-1", &[]);
        let cloud = fake(ACCT_1);
        let answer = host.attach(&cloud, &store);
        let (id, account) = attached(&answer);
        assert_eq!(account, "acct-1");
        assert_ne!(id, HOST_ID);
        let calls = cloud.calls.borrow();
        let [called] = &calls[..] else {
            panic!("one call, not {calls:?}");
        };
        assert_eq!(called.code, code_of("acct-1"));
        assert_eq!(store.kept_at(&file), Some(called.key.clone()));
        let written = read_attachment(&file)
            .expect("host.toml reads")
            .expect("host.toml stands");
        assert_eq!(written.host_id, id);
    }

    /// host-attachment's "The kept key refused": the cloud's refusal is the
    /// answer, and no key made new takes the kept key's place.
    #[test]
    fn key_kept_where_the_cloud_refuses_it() {
        let host = host("key-kept-refused");
        let store = Memory::default();
        host.attach(&fake(ACCT_1), &store);
        let key = store.kept_at(&host.file("acct-1"));
        let text = host.text("acct-1");
        let cloud = fake(ANOTHER_ACCOUNT);
        let answer = host.attach(&cloud, &store);
        let words = refusal(&answer);
        assert!(
            words.contains("This host's key is another account's host's"),
            "{words}"
        );
        let calls = cloud.calls.borrow();
        let [called] = &calls[..] else {
            panic!("one call, not {calls:?}");
        };
        assert_eq!(called.code, code_of("acct-1"));
        assert_eq!(Some(called.key.clone()), key);
        assert_eq!(store.kept_at(&host.file("acct-1")), key);
        assert_eq!(store.kept().len(), 1);
        assert_eq!(host.text("acct-1"), text);
    }

    // The refusals.

    const ANOTHER_ACCOUNT: Told = Told::Refuse(
        "another-account",
        "This host's key is another account's host's: attach with a new key.",
    );

    const LAPSED: Told = Told::Refuse("lapsed", "The attach code has lapsed: take a new one.");

    #[test]
    fn refused_a_lapsed_code() {
        let (host, answer, _, store) = attach_told("lapsed", LAPSED);
        let words = refusal(&answer);
        assert!(words.contains("The attach code has lapsed"), "{words}");
        assert_eq!(answer.exit(), 1);
        assert!(host.files().is_empty());
        assert!(store.kept().is_empty());
    }

    #[test]
    fn refused_no_cloud_at_the_address() {
        let (host, answer, _, store) = attach_told("unreached", Told::Unreached);
        let words = refusal(&answer);
        assert!(words.contains(ORIGIN), "{words}");
        assert!(words.contains("did not reach the cloud"), "{words}");
        assert!(!words.contains("Worker"), "{words}");
        assert_eq!(answer.exit(), 1);
        assert!(host.files().is_empty());
        assert!(store.kept().is_empty());
    }

    #[test]
    fn refused_attached_and_the_key_not_kept() {
        // A store that keeps without error and gives back none: the host
        // is attached, and no file names it, since no tool could sign.
        let host = host("forgets");
        let cloud = fake(ACCT_1);
        let store = Memory {
            forgets: true,
            ..Memory::default()
        };
        let answer = host.attach(&cloud, &store);
        let words = refusal(&answer);
        assert!(
            words.contains("is attached to the account acct-1"),
            "{words}"
        );
        assert!(words.contains("its key was not kept"), "{words}");
        assert_eq!(answer.exit(), 1);
        assert!(host.files().is_empty());
    }

    /// host-attachment's "An answer of another account": nothing is kept
    /// of an attach the cloud gave another account than the code's.
    #[test]
    fn refused_an_answer_of_another_account() {
        let host = host("answer-account");
        let store = Memory::default();
        let cloud = fake(ACCT_2);
        let answer = host.attach_as(&code_of("acct-1"), STUDIO, false, &cloud, &store);
        let words = refusal(&answer);
        assert!(
            words.contains("is attached to the account acct-2"),
            "{words}"
        );
        assert!(
            words.contains("the code named the account acct-1"),
            "{words}"
        );
        assert!(words.contains("no host.toml was written"), "{words}");
        assert_eq!(answer.exit(), 1);
        assert_eq!(cloud.calls.borrow().len(), 1);
        assert!(store.kept().is_empty());
        assert!(host.files().is_empty());
    }

    /// A cloud that attaches the account, after which the account's folder
    /// takes no file: a file stands where it would be.
    fn unwritable(host: &Host, account: &'static str) -> Fake {
        let mut cloud = fake(Told::Attach(account));
        let gone = host.file(account).parent().expect("a folder").to_path_buf();
        cloud.then = Some(Box::new(move || {
            let _ = std::fs::remove_dir_all(&gone);
            std::fs::write(&gone, "").expect("a file in its place");
        }));
        cloud
    }

    #[test]
    fn refused_attached_and_the_file_not_written() {
        let host = host("unwritten");
        let answer = host.attach(&unwritable(&host, "acct-1"), &Memory::default());
        let words = refusal(&answer);
        assert!(
            words.contains("is attached to the account acct-1"),
            "{words}"
        );
        assert!(
            words.contains(&format!(
                "its host.toml was not written at {}",
                host.file("acct-1").display()
            )),
            "{words}"
        );
        assert_eq!(answer.exit(), 1);
        assert!(!host.file("acct-1").exists());
    }

    #[test]
    fn key_put_back_where_the_file_is_not_written() {
        // A new key on the ask that the cloud took, whose file could not
        // be written: the key of the host that the earlier file names
        // goes back.
        let host = host("unwritten-key");
        let store = Memory::default();
        host.attach(&fake(ACCT_1), &store);
        let key = store.kept_at(&host.file("acct-1"));
        let mut cloud = fake(ACCT_1);
        let file = host.file("acct-1");
        cloud.then = Some(Box::new(move || {
            // The folder takes no new file: the file itself is a folder.
            std::fs::remove_file(&file).expect("the file goes");
            std::fs::create_dir(&file).expect("a folder in its place");
        }));
        let answer = host.attach_as(CODE, STUDIO, true, &cloud, &store);
        assert!(refusal(&answer).contains("was not written"), "{answer:?}");
        assert_eq!(store.kept_at(&host.file("acct-1")), key);
    }

    // No answer holds the code.

    #[test]
    fn answers_with_no_part_of_the_code() {
        let secret = CODE.rsplit('.').next().expect("the code's secret");
        let mut answers = vec![attach_told("code-attached", ACCT_1).1];
        for (test, told) in [("code-lapsed", LAPSED), ("code-unreached", Told::Unreached)] {
            answers.push(attach_told(test, told).1);
        }
        let host = host("code-unwritten");
        answers.push(host.attach(&unwritable(&host, "acct-1"), &Memory::default()));
        assert!(matches!(answers[0], Answer::Attached { .. }));
        for answer in &answers {
            for text in [answer.to_json(), crate::commands::print::person(answer)] {
                assert!(!text.contains(secret), "{text}");
            }
        }
    }

    // The account's folder.

    #[test]
    fn an_account_names_one_folder() {
        let accounts = Path::new("/home/me/.config/flume/accounts");
        assert_eq!(
            account_file(accounts, "acct_7-Z").expect("a folder's name"),
            accounts.join("acct_7-Z").join("host.toml")
        );
        // An id of any length names its folder, as weir-attach's does.
        let long = "a".repeat(129);
        assert_eq!(
            account_file(accounts, &long).expect("a folder's name"),
            accounts.join(&long).join("host.toml")
        );
        for id in ["", "..", "a/b", "a.b", "a b"] {
            assert!(account_file(accounts, id).is_err(), "{id:?}");
        }
    }

    // The computer's name (a-host-is-named-once-at-its-first-attach).

    /// The name that `account`'s `host.toml` keeps.
    fn kept_in(host: &Host, account: &str) -> Option<String> {
        let read = read_attachment(&host.file(account)).expect("host.toml reads");
        name_in(&read.expect("host.toml"))
    }

    fn names_of(answer: &Answer) -> (Option<&str>, Option<&str>) {
        match answer {
            Answer::Attached {
                name, same_name, ..
            } => (name.as_deref(), same_name.as_deref()),
            other => panic!("an attach, not {other:?}"),
        }
    }

    /// host-attachment's "Two users of one computer": each gives the name it
    /// is attached by, the cloud and its own `host.toml` hold it, and with
    /// none given both hold the system's.
    #[test]
    fn named_by_the_name_given_else_the_systems() {
        let cloud = fake(ACCT_1);
        for (test, names, name) in [
            ("named-agents", given("studio-agents"), "studio-agents"),
            ("named-deploys", given("Studio deploys"), "Studio deploys"),
            ("named-system", STUDIO, "studio"),
        ] {
            let host = host(test);
            let answer = host.attach_as(CODE, names, false, &cloud, &Memory::default());
            assert_eq!(names_of(&answer), (Some(name), None), "{answer:?}");
            assert_eq!(cloud.calls.borrow().last().expect("a call").machine, name);
            assert_eq!(kept_in(&host, "acct-1").as_deref(), Some(name));
            assert_eq!(kept_name(&host.accounts).as_deref(), Some(name));
        }
    }

    /// host-attachment's "The name is kept": the system's new name changes
    /// nothing, at an attach again nor at one of a second account, and
    /// neither does a new key.
    #[test]
    fn named_once_whatever_the_system_is_named_since() {
        let host = host("named-once");
        let store = Memory::default();
        let cloud = fake(ACCT_1);
        host.attach_as(CODE, given("studio-agents"), false, &cloud, &store);
        let renamed = Names {
            given: None,
            system: "garage",
        };
        for (told, new_key) in [(ACCT_1, false), (ACCT_2, false), (ACCT_1, true)] {
            cloud.told.set(told);
            let Told::Attach(account) = told else {
                unreachable!()
            };
            let answer = host.attach_as(&code_of(account), renamed, new_key, &cloud, &store);
            assert_eq!(names_of(&answer).0, Some("studio-agents"), "{answer:?}");
            assert_eq!(kept_in(&host, account).as_deref(), Some("studio-agents"));
        }
        let calls = cloud.calls.borrow();
        assert!(calls.iter().all(|call| call.machine == "studio-agents"));
    }

    /// host-attachment's "Another name for a computer that has one": refused
    /// before anything is sent, with what to do; the same for a file that
    /// keeps no name, whose computer goes by the system's. With a new key it
    /// is a new computer, which takes the name.
    #[test]
    fn named_anew_only_as_a_new_computer() {
        for keeps in [true, false] {
            let host = host(&format!("named-anew-{keeps}"));
            let store = Memory::default();
            let cloud = fake(ACCT_1);
            let first = host.attach(&cloud, &store);
            let first = attached(&first).0.to_string();
            if !keeps {
                let text = host.text("acct-1");
                let without = text.replace("host_name = \"studio\"\n", "");
                assert_ne!(without, text, "the file keeps no name: {text}");
                host.write("acct-1", &without);
                assert_eq!(kept_name(&host.accounts), None);
            }
            let before = host.text("acct-1");
            let other = given("studio-deploys");
            let refused = host.attach_as(CODE, other, false, &cloud, &store);
            let words = refusal(&refused);
            for part in ["acct-1 as studio,", "--new-key", &first] {
                assert!(words.contains(part), "{part} in {words}");
            }
            assert!(!words.contains('\n'), "{words}");
            assert_eq!(cloud.calls.borrow().len(), 1, "nothing was sent");
            assert_eq!(host.text("acct-1"), before);

            let same = host.attach_as(CODE, given("studio"), false, &cloud, &store);
            assert_eq!(attached(&same).0, first, "its own name is no other name");
            assert_eq!(kept_in(&host, "acct-1").as_deref(), Some("studio"));

            let anew = host.attach_as(CODE, other, true, &cloud, &store);
            assert_ne!(attached(&anew).0, first);
            assert_eq!(names_of(&anew), (Some("studio-deploys"), None));
            assert_eq!(kept_in(&host, "acct-1").as_deref(), Some("studio-deploys"));
        }
    }

    /// host-attachment's "One name for every account".
    #[test]
    fn named_alike_for_every_account() {
        let host = host("named-alike");
        let store = Memory::default();
        let cloud = fake(ACCT_1);
        host.attach(&cloud, &store);
        cloud.told.set(ACCT_2);
        for new_key in [false, true] {
            let refused = host.attach_as(
                &code_of("acct-2"),
                given("studio-agents"),
                new_key,
                &cloud,
                &store,
            );
            let words = refusal(&refused);
            assert!(
                words.contains("the account acct-1 as studio,") && words.contains("leave --name"),
                "{words}"
            );
        }
        assert_eq!(cloud.calls.borrow().len(), 1, "nothing was sent");
        let answer = host.attach_as(&code_of("acct-2"), given("studio"), false, &cloud, &store);
        assert_eq!(names_of(&answer), (Some("studio"), None));
    }

    /// host-attachment's "The name of the host that this computer was": a new
    /// key under the same name leaves the account two hosts of that name.
    #[test]
    fn named_as_the_host_that_it_was() {
        let host = host("named-twice");
        let store = Memory::default();
        let cloud = fake(ACCT_1);
        let first = host.attach(&cloud, &store);
        let first = attached(&first).0.to_string();
        let again = host.attach(&cloud, &store);
        assert_eq!(names_of(&again), (Some("studio"), None), "the same host");
        let anew = host.attach_as(CODE, STUDIO, true, &cloud, &store);
        assert_eq!(names_of(&anew), (Some("studio"), Some(first.as_str())));
    }

    /// host-attachment's "A name that the cloud refuses": flume cannot see
    /// another computer's name, so the cloud's words are what is said.
    #[test]
    fn named_as_another_computer_the_clouds_words_are_given() {
        const HELD: &str = "Another computer of the account is named studio.";
        let host = host("named-held");
        let store = Memory::default();
        let cloud = fake(Told::Refuse("name", HELD));
        let answer = host.attach_as(CODE, given("studio"), false, &cloud, &store);
        assert!(refusal(&answer).contains(HELD), "{answer:?}");
        assert!(!host.file("acct-1").exists(), "a file is kept");
        assert_eq!(kept_name(&host.accounts), None);
    }

    /// host-attachment's "A name that is none".
    #[test]
    fn named_by_no_word_that_is_no_name() {
        let host = host("named-badly");
        let cloud = fake(ACCT_1);
        let long = "a".repeat(256);
        for name in ["", " ", "studio ", "stu\ndio", long.as_str()] {
            let refused = host.attach_as(CODE, given(name), false, &cloud, &Memory::default());
            let words = refusal(&refused);
            assert!(words.contains("no name for a computer"), "{words}");
        }
        assert!(cloud.calls.borrow().is_empty());
        let longest = &long[1..];
        let answer = host.attach_as(CODE, given(longest), false, &cloud, &Memory::default());
        assert_eq!(names_of(&answer).0, Some(longest));
    }
}
