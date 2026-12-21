//! The drives whose repositories flume host keeps a main checkout of: each
//! drive of the accounts' `host.toml` files, with the repositories its
//! file registers to it, and the ask for their VS Code workspaces in the
//! host's own `host.toml`
//! (flume-host-keeps-a-main-checkout-of-each-repository,
//! flume-host-keeps-each-drives-registered-repositories-in-host-toml,
//! flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked).
//!
//! The accounts' files are read through the attachment's own reading,
//! [`attach::account_files`] and weir's `read_attachment`, and each
//! drive's repositories through the socket's, [`socket::registered_names`],
//! so flume holds one reading of the file. The accounts are read in the
//! order of their ids, each file's drives in its order, and a drive is
//! listed once, at its first file, as weir lists a host's drives. A drive
//! `host` is left out, as [`attach::attached_drives`] leaves it out. A
//! file that does not read gives no drive and is named, since it may name
//! a drive or its repositories
//! (a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over).

use crate::host::{attach, socket};
use std::fmt;
use std::path::{Path, PathBuf};

/// The format of the host's own `host.toml`, beside the accounts' folder,
/// which weir writes and whose `[workspaces] vscode` asks for the drives'
/// workspaces.
pub const HOST_DRIVES_FORMAT: &str = "weir-host-drives/1";

/// A repository's address, `<owner>/<name>`, as a file writes it,
/// compared without case as GitHub compares one.
#[derive(Clone, Debug, Eq)]
pub struct Address {
    owner: String,
    name: String,
}

impl Address {
    /// The address `text` writes: one owner and one name, each not empty,
    /// not `.` or `..`, and holding no `/`, so that no address reaches
    /// outside a root; none for any other text.
    pub fn parse(text: &str) -> Option<Address> {
        let (owner, name) = text.split_once('/')?;
        let part = |part: &str| {
            !part.is_empty()
                && part != "."
                && part != ".."
                && !part.contains('/')
                && !part.chars().any(char::is_whitespace)
        };
        (part(owner) && part(name)).then(|| Address {
            owner: owner.to_string(),
            name: name.to_string(),
        })
    }

    /// The owner, as written.
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// The name, as written.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl PartialEq for Address {
    fn eq(&self, other: &Address) -> bool {
        self.owner.eq_ignore_ascii_case(&other.owner) && self.name.eq_ignore_ascii_case(&other.name)
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.owner, self.name)
    }
}

/// A drive of the accounts' files, with the repositories it keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drive {
    /// The drive's id.
    pub id: String,
    /// The drive's name, where its file gives one.
    pub name: Option<String>,
    /// Each repository its file registers to it, as written, in the
    /// file's order, each once.
    pub repositories: Vec<Address>,
}

/// The drives of one reading of the accounts' files.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Drives {
    /// Each drive, in the order of the accounts' ids then of each file.
    pub drives: Vec<Drive>,
    /// Each file that does not read, or the accounts' folder where it
    /// cannot be read, with why, in the order of the files.
    pub unread: Vec<(PathBuf, String)>,
}

impl Drives {
    /// Each drive of the `host.toml` files under `accounts`, read now.
    pub fn read(accounts: &Path) -> Drives {
        let mut read = Drives::default();
        let files = match attach::account_files(accounts) {
            Ok(files) => files,
            Err(error) => {
                read.unread
                    .push((accounts.to_path_buf(), error.to_string()));
                return read;
            }
        };
        for file in files {
            match drives_of(&file) {
                Ok(drives) => {
                    for drive in drives {
                        if !read.drives.iter().any(|listed| listed.id == drive.id) {
                            read.drives.push(drive);
                        }
                    }
                }
                Err(why) => read.unread.push((file, why)),
            }
        }
        read
    }

    /// Each repository a drive keeps, once, with the first drive that
    /// keeps it, in the drives' order.
    pub fn repositories(&self) -> Vec<(&Drive, &Address)> {
        let mut kept: Vec<(&Drive, &Address)> = vec![];
        for drive in &self.drives {
            for address in &drive.repositories {
                if !kept.iter().any(|(_, listed)| *listed == address) {
                    kept.push((drive, address));
                }
            }
        }
        kept
    }

    /// Whether every file read, so that a repository no drive keeps is
    /// one that no file names.
    pub fn all_read(&self) -> bool {
        self.unread.is_empty()
    }
}

/// The drives of the account's `host.toml` at `file`, the `host` drive
/// left out, each with its registered repositories; why where the file, or
/// its `registered_repositories`, does not read.
fn drives_of(file: &Path) -> Result<Vec<Drive>, String> {
    let attachment = match weir_attach::read_attachment(file) {
        Ok(Some(attachment)) => attachment,
        Ok(None) => return Ok(vec![]),
        Err(error) => return Err(error.to_string()),
    };
    if let Some(registered) = attachment.tools.get(socket::REGISTERED_REPOSITORIES) {
        if !registered.as_table().is_some_and(socket::holds_names) {
            return Err(format!(
                "its {} is not a table of each drive's arrays of repositories",
                socket::REGISTERED_REPOSITORIES
            ));
        }
    }
    Ok(attachment
        .drives
        .into_iter()
        .filter(|drive| drive.id != flume_seams::HOST_STORE)
        .map(|drive| {
            let mut repositories: Vec<Address> = vec![];
            let names = socket::registered_names(&attachment.tools, &drive.id).unwrap_or_default();
            // An entry that is no address names no checkout's path.
            for address in names.iter().filter_map(|name| Address::parse(name)) {
                if !repositories.contains(&address) {
                    repositories.push(address);
                }
            }
            Drive {
                id: drive.id,
                name: drive.name,
                repositories,
            }
        })
        .collect())
}

/// The host's own `host.toml`, beside the accounts' folder `accounts`.
pub fn host_file(accounts: &Path) -> PathBuf {
    accounts.parent().unwrap_or(accounts).join("host.toml")
}

/// Whether the host's own `host.toml` at `file` asks for the drives'
/// workspaces, `[workspaces] vscode = true` in a file of
/// [`HOST_DRIVES_FORMAT`]: no where the file, the table or the key is not
/// there; the words naming the file and the key where the file stands and
/// does not read, is of another format, or its key is not true or false
/// (flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked).
pub fn workspaces_asked(file: &Path) -> Result<bool, String> {
    let unread = |why: &str| {
        format!(
            "{} asks for no workspace: its workspaces.vscode is not read: {why}",
            file.display()
        )
    };
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(unread(&error.to_string())),
    };
    let table: toml::Table = toml::from_str(&text)
        .map_err(|error| unread(&format!("it is not TOML: {}", error.message())))?;
    match table.get("format") {
        Some(toml::Value::String(format)) if format == HOST_DRIVES_FORMAT => {}
        Some(toml::Value::String(format)) => {
            return Err(unread(&format!(
                "its format is `{format}`, and flume host reads `{HOST_DRIVES_FORMAT}`"
            )))
        }
        _ => {
            return Err(unread(&format!(
                "it gives no format, and flume host reads `{HOST_DRIVES_FORMAT}`"
            )))
        }
    }
    let Some(workspaces) = table.get("workspaces") else {
        return Ok(false);
    };
    let Some(workspaces) = workspaces.as_table() else {
        return Err(unread("its workspaces is not a table"));
    };
    match workspaces.get("vscode") {
        None => Ok(false),
        Some(toml::Value::Boolean(asked)) => Ok(*asked),
        Some(_) => Err(unread("it is not true or false")),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// An account's `host.toml` naming `drives`, each by its id and name,
    /// and registering to each of `registered` its repositories.
    pub(crate) fn account(
        drives: &[(&str, Option<&str>)],
        registered: &[(&str, &[&str])],
    ) -> String {
        let drives: Vec<String> = drives
            .iter()
            .map(|(id, name)| match name {
                Some(name) => format!("{{ id = {id:?}, name = {name:?} }}"),
                None => format!("{{ id = {id:?} }}"),
            })
            .collect();
        let mut text = format!(
            "format = \"weir-attachment/1\"\n\
             host_id = \"hst-0123456789abcdef0123456789abcdef\"\n\
             account_id = \"acct\"\n\
             cloud_origin = \"https://cloud.example\"\n\
             drives = [{}]\n",
            drives.join(", ")
        );
        if !registered.is_empty() {
            text.push_str("\n[registered_repositories]\n");
            for (drive, names) in registered {
                let names: Vec<String> = names.iter().map(|name| format!("{name:?}")).collect();
                text.push_str(&format!("{drive} = [{}]\n", names.join(", ")));
            }
        }
        text
    }

    /// A scratch accounts folder, removed when dropped.
    pub(crate) struct Accounts(pub(crate) PathBuf);

    impl Accounts {
        pub(crate) fn new(label: &str) -> Accounts {
            let root = std::env::temp_dir()
                .join(format!("flume-checkouts-{label}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(root.join("accounts")).expect("the accounts' folder");
            Accounts(root.join("accounts"))
        }

        /// Writes `text` as the `host.toml` of `account`.
        pub(crate) fn write(&self, account: &str, text: &str) {
            let file = self.0.join(account).join("host.toml");
            std::fs::create_dir_all(file.parent().expect("its folder")).expect("its folder");
            std::fs::write(file, text).expect("host.toml written");
        }
    }

    impl Drop for Accounts {
        fn drop(&mut self) {
            if let Some(root) = self.0.parent() {
                let _ = std::fs::remove_dir_all(root);
            }
        }
    }

    fn addresses(written: &[&str]) -> Vec<Address> {
        written
            .iter()
            .map(|written| Address::parse(written).expect("an address"))
            .collect()
    }

    /// main-checkouts' "A main checkout of each kept repository": the
    /// drives in the order of the accounts' ids, then of each file; a
    /// drive once, at its first file; the `host` drive left out; each
    /// drive's registered repositories in its file's order, each once
    /// without case and an entry that is no address passed over; and a
    /// file that does not read, or whose registered repositories do not,
    /// giving no drive and named.
    #[test]
    fn each_drive_with_its_registered_repositories() {
        let accounts = Accounts::new("drives");
        accounts.write(
            "acct-1",
            &account(
                &[
                    ("drv-b", Some("work")),
                    ("host", Some("host")),
                    ("drv-a", Some("home")),
                ],
                &[
                    ("drv-b", &["agentplot/eddy"]),
                    (
                        "drv-a",
                        &[
                            "example/crew",
                            "agentplot/flume",
                            "AgentPlot/Flume",
                            "flume",
                        ],
                    ),
                    ("host", &["agentplot/host"]),
                ],
            ),
        );
        accounts.write(
            "acct-2",
            &account(
                &[("drv-a", Some("other")), ("drv-c", None)],
                &[("drv-a", &["example/other"])],
            ),
        );
        accounts.write("acct-3", "format = \n");
        accounts.write(
            "acct-4",
            &format!(
                "{}\n[registered_repositories]\ndrv-d = \"agentplot/flume\"\n",
                account(&[("drv-d", None)], &[])
            ),
        );

        let read = Drives::read(&accounts.0);

        assert_eq!(
            read.drives,
            [
                Drive {
                    id: "drv-b".into(),
                    name: Some("work".into()),
                    repositories: addresses(&["agentplot/eddy"]),
                },
                Drive {
                    id: "drv-a".into(),
                    name: Some("home".into()),
                    repositories: addresses(&["example/crew", "agentplot/flume"]),
                },
                Drive {
                    id: "drv-c".into(),
                    name: None,
                    repositories: vec![],
                },
            ]
        );
        let unread: Vec<&Path> = read.unread.iter().map(|(file, _)| file.as_path()).collect();
        assert_eq!(
            unread,
            [
                accounts.0.join("acct-3/host.toml"),
                accounts.0.join("acct-4/host.toml"),
            ]
        );
        assert!(!read.all_read());
        let kept: Vec<String> = read
            .repositories()
            .iter()
            .map(|(drive, address)| format!("{}: {address}", drive.id))
            .collect();
        assert_eq!(
            kept,
            [
                "drv-b: agentplot/eddy",
                "drv-a: example/crew",
                "drv-a: agentplot/flume"
            ]
        );
        assert_eq!(
            Address::parse("AgentPlot/Flume")
                .expect("an address")
                .to_string(),
            "AgentPlot/Flume",
            "an address is written as given"
        );

        let none = Drives::read(&accounts.0.join("none"));
        assert_eq!(none, Drives::default(), "no folder is no drive");
        assert!(none.all_read());
    }

    /// drive-workspaces' "The ask read": the host's own `host.toml` asks
    /// for the workspaces with `vscode = true` alone; `vscode = false`, no
    /// `[workspaces]` and no file ask nothing; a file that is not TOML, a
    /// `vscode` that is not true or false, and a file of another format ask
    /// nothing and give the words naming the file and the key.
    #[test]
    fn the_workspaces_are_asked_by_the_hosts_own_host_toml() {
        let accounts = Accounts::new("asked");
        let file = host_file(&accounts.0);
        assert_eq!(
            file,
            accounts.0.parent().expect("its folder").join("host.toml")
        );
        let format = format!("format = \"{HOST_DRIVES_FORMAT}\"\n");
        let cases: [(&str, Option<String>, Result<bool, ()>); 7] = [
            (
                "vscode = true",
                Some(format!("{format}[workspaces]\nvscode = true\n")),
                Ok(true),
            ),
            (
                "vscode = false",
                Some(format!("{format}[workspaces]\nvscode = false\n")),
                Ok(false),
            ),
            ("no [workspaces]", Some(format.clone()), Ok(false)),
            ("no file", None, Ok(false)),
            ("not TOML", Some("format = \n".into()), Err(())),
            (
                "vscode = \"yes\"",
                Some(format!("{format}[workspaces]\nvscode = \"yes\"\n")),
                Err(()),
            ),
            (
                "another format",
                Some("format = \"weir-attachment/1\"\n[workspaces]\nvscode = true\n".into()),
                Err(()),
            ),
        ];
        for (case, text, expected) in cases {
            let _ = std::fs::remove_file(&file);
            if let Some(text) = text {
                std::fs::write(&file, text).expect("the host's host.toml");
            }
            let asked = workspaces_asked(&file);
            match (expected, &asked) {
                (Ok(expected), Ok(asked)) => assert_eq!(*asked, expected, "{case}"),
                (Err(()), Err(words)) => {
                    assert!(
                        words.contains(&file.display().to_string()),
                        "{case}: {words}"
                    );
                    assert!(words.contains("workspaces.vscode"), "{case}: {words}");
                }
                _ => panic!("{case}: {asked:?}"),
            }
        }
    }
}
