//! Each drive's VS Code workspace at the root of the main checkouts,
//! `<main_checkouts>/<word>.code-workspace`, whose `folders` are exactly
//! the drive's kept repositories and whose other members are kept as they
//! were (flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked).
//! A drive's word is its name where the name is of the form a workspace's
//! file takes and no other drive has it, else its id. A file flume host
//! cannot read as a JSON object, a link or a folder at its path is left as
//! it is and named, never with the file's text.

use super::drives::{Drive, Drives};
use serde::Serialize;
use serde_json::ser::PrettyFormatter;
use serde_json::{json, Map, Serializer, Value};
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

/// A drive's workspace as the drives want it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wanted {
    /// The drive's word: its name, else its id.
    pub drive: String,
    /// The workspace's file, `<main_checkouts>/<word>.code-workspace`.
    pub file: PathBuf,
    /// The path of each of the drive's kept repositories' view from the
    /// root, `<owner>/<name>` as `host.toml` writes it, in the file's
    /// order.
    pub folders: Vec<String>,
}

/// What stands at a workspace's path, read without following a link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stands {
    /// Nothing.
    Missing,
    /// A regular file, holding these bytes.
    File(Vec<u8>),
    /// A symbolic link, wherever it points.
    Link,
    /// A folder, or anything else that is not a regular file.
    Other,
}

/// What becomes of a workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// Nothing is done or said: its folders are the wanted ones.
    Leave,
    /// The file is written to hold this text.
    Write(String),
    /// What stands is left as it is, and named with what is wrong.
    Name(String),
}

/// Each drive of `drives`, in their order, with its workspace's file at
/// `root`, the root of the main checkouts, and its folders: each
/// repository it keeps, by the path of its view from the root,
/// `<owner>/<name>` as `host.toml` writes it. A drive keeping none has no
/// folders.
pub fn wanted(drives: &Drives, root: &Path) -> Vec<Wanted> {
    drives
        .drives
        .iter()
        .map(|drive| {
            let word = word(drives, drive);
            Wanted {
                file: file(root, &word),
                folders: drive
                    .repositories
                    .iter()
                    .map(|address| format!("{}/{}", address.owner(), address.name()))
                    .collect(),
                drive: word,
            }
        })
        .collect()
}

/// The word that names `drive`'s workspace, among `drives`: its name
/// where it is [`in_form`] and no other drive has it, else its id.
pub fn word(drives: &Drives, drive: &Drive) -> String {
    match &drive.name {
        Some(name)
            if in_form(name)
                && drives
                    .drives
                    .iter()
                    .filter(|other| other.name.as_deref() == Some(name.as_str()))
                    .count()
                    == 1 =>
        {
            name.clone()
        }
        _ => drive.id.clone(),
    }
}

/// Whether `name` is of the form a drive's workspace takes its name in:
/// 1 to 32 lower-case letters, digits and `-`, starting with a letter.
pub fn in_form(name: &str) -> bool {
    name.len() <= 32
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The workspace of the drive whose word is `drive` at `root`,
/// `<root>/<drive>.code-workspace`.
pub fn file(root: &Path, drive: &str) -> PathBuf {
    root.join(file_name(drive))
}

/// The workspace file's name for `name`, `<name>.code-workspace`.
pub fn file_name(name: &str) -> String {
    format!("{name}.code-workspace")
}

/// What stands at `path`, read with `symlink_metadata`, so a link is seen
/// as a link.
pub fn stands(path: &Path) -> io::Result<Stands> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Stands::Missing),
        Err(error) => return Err(error),
    };
    let kind = metadata.file_type();
    if kind.is_symlink() {
        Ok(Stands::Link)
    } else if kind.is_file() {
        fs::read(path).map(Stands::File)
    } else {
        Ok(Stands::Other)
    }
}

/// What becomes of what `stands` at a workspace's path, with the
/// `folders` wanted there. Nothing there is made, `folders` and an
/// empty `settings`. A JSON object whose `folders` equal the wanted ones,
/// as JSON values, is left; any other has its `folders` set where they
/// stand, or added first where it has none, and every other member kept
/// in its order. Anything else is named with what is wrong.
pub fn decide(stands: &Stands, folders: &[String]) -> Act {
    let wanted = Value::Array(
        folders
            .iter()
            .map(|folder| json!({ "path": folder }))
            .collect(),
    );
    match object(stands) {
        Ok(None) => Act::Write(text(&json!({ "folders": wanted, "settings": {} }))),
        Ok(Some(mut members)) => {
            match members.get_mut("folders") {
                Some(folders) if *folders == wanted => return Act::Leave,
                Some(folders) => *folders = wanted,
                None => {
                    members.shift_insert(0, "folders".to_string(), wanted);
                }
            }
            Act::Write(text(&Value::Object(members)))
        }
        Err(wrong) => Act::Name(wrong),
    }
}

/// The JSON object a workspace's path holds, as `stands` there reads,
/// none where nothing is there; or what is wrong with what stands, never
/// with the file's text: a link, no file, a file flume host does not read
/// as JSON, or JSON that is not an object.
pub fn object(stands: &Stands) -> Result<Option<Map<String, Value>>, String> {
    match stands {
        Stands::Missing => Ok(None),
        Stands::Link => Err("it is a link".to_string()),
        Stands::Other => Err("it is not a file".to_string()),
        Stands::File(bytes) => match serde_json::from_slice::<Value>(bytes) {
            Err(error) => Err(format!("it is not JSON flume host reads: {error}")),
            Ok(Value::Object(members)) => Ok(Some(members)),
            Ok(_) => Err("it is not a JSON object".to_string()),
        },
    }
}

/// `value` as VS Code writes a workspace: indented with tabs, with a
/// newline at the end.
fn text(value: &Value) -> String {
    let mut text = Vec::new();
    let mut serializer = Serializer::with_formatter(&mut text, PrettyFormatter::with_indent(b"\t"));
    // A JSON value's keys are strings and it is written to memory, so
    // neither its writing nor its UTF-8 can fail.
    value
        .serialize(&mut serializer)
        .expect("a JSON value is written to memory");
    text.push(b'\n');
    String::from_utf8(text).expect("serde_json writes UTF-8")
}

/// The partial file a workspace at `path` is written to before it is
/// renamed over it, `.<file name>.partial` beside it.
pub fn partial(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    path.with_file_name(format!(".{name}.partial"))
}

/// Writes `text` as the workspace at `path`, whole, to its partial file,
/// then renames that over it, so VS Code never reads half a file. The
/// folder is made where it is missing, a partial file an earlier write
/// left is written over, and an old file's permissions are set on the
/// new one. Where it fails, the partial file is removed.
pub fn write(path: &Path, text: &str) -> io::Result<()> {
    let partial = partial(path);
    let written = put(path, &partial, text);
    if written.is_err() {
        let _ = fs::remove_file(&partial);
    }
    written
}

/// `write`'s steps, `partial` its partial file.
fn put(path: &Path, partial: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    match fs::remove_file(partial) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(partial)?;
    file.write_all(text.as_bytes())?;
    drop(file);
    if let Ok(old) = fs::symlink_metadata(path) {
        if old.is_file() {
            fs::set_permissions(partial, old.permissions())?;
        }
    }
    fs::rename(partial, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::checkouts::drives::tests::{account, Accounts};
    use std::os::unix::fs::PermissionsExt;

    /// The drives of the accounts' files `files`, each an account's
    /// `host.toml` text, in order.
    fn drives(label: &str, files: &[String]) -> Drives {
        let accounts = Accounts::new(label);
        for (at, text) in files.iter().enumerate() {
            accounts.write(&format!("acct-{at}"), text);
        }
        Drives::read(&accounts.0)
    }

    fn folders(paths: &[&str]) -> Vec<String> {
        paths.iter().map(|path| path.to_string()).collect()
    }

    /// The file `text` holds, as `decide` reads it.
    fn file(text: &str) -> Stands {
        Stands::File(text.as_bytes().to_vec())
    }

    /// The JSON `decide` wrote, read back.
    fn written(act: Act) -> Value {
        match act {
            Act::Write(text) => serde_json::from_str(&text).unwrap(),
            other => panic!("not written: {other:?}"),
        }
    }

    /// The names of `value`'s members, in its order.
    fn members(value: &Value) -> Vec<&str> {
        value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect()
    }

    /// Two drives sharing the owner `agentplot`: each lists its own
    /// repositories, in the file's order, by their paths from the root.
    #[test]
    fn two_drives_sharing_an_owner() {
        let drives = drives(
            "two-drives",
            &[account(
                &[("drv-a", Some("home")), ("drv-b", Some("work"))],
                &[
                    ("drv-a", &["agentplot/flume", "example/crew"]),
                    ("drv-b", &["agentplot/eddy"]),
                ],
            )],
        );
        assert_eq!(
            wanted(&drives, Path::new("/h/Code")),
            [
                Wanted {
                    drive: "home".to_string(),
                    file: PathBuf::from("/h/Code/home.code-workspace"),
                    folders: folders(&["agentplot/flume", "example/crew"]),
                },
                Wanted {
                    drive: "work".to_string(),
                    file: PathBuf::from("/h/Code/work.code-workspace"),
                    folders: folders(&["agentplot/eddy"]),
                },
            ]
        );
    }

    /// A second account's drive has its workspace after the first's.
    #[test]
    fn a_second_accounts_drive_follows_the_firsts() {
        let drives = drives(
            "second-account",
            &[
                account(
                    &[("drv-a", Some("home"))],
                    &[("drv-a", &["example/crew", "agentplot/flume"])],
                ),
                account(
                    &[("drv-b", Some("fubar"))],
                    &[("drv-b", &["example/openmob"])],
                ),
            ],
        );
        assert_eq!(
            wanted(&drives, Path::new("/h/Code")),
            [
                Wanted {
                    drive: "home".to_string(),
                    file: PathBuf::from("/h/Code/home.code-workspace"),
                    folders: folders(&["example/crew", "agentplot/flume"]),
                },
                Wanted {
                    drive: "fubar".to_string(),
                    file: PathBuf::from("/h/Code/fubar.code-workspace"),
                    folders: folders(&["example/openmob"]),
                },
            ]
        );
    }

    /// An owner written in two cases: each folder is its view's path as
    /// the file writes its address.
    #[test]
    fn an_owner_written_in_two_cases() {
        let drives = drives(
            "two-cases",
            &[account(
                &[("drv-a", Some("home"))],
                &[("drv-a", &["AgentPlot/flume", "agentplot/eddy"])],
            )],
        );
        assert_eq!(
            wanted(&drives, Path::new("/h/Code")),
            [Wanted {
                drive: "home".to_string(),
                file: PathBuf::from("/h/Code/home.code-workspace"),
                folders: folders(&["AgentPlot/flume", "agentplot/eddy"]),
            }]
        );
    }

    /// A drive keeping none has its workspace, with no folders; a host
    /// with no drive has none.
    #[test]
    fn a_drive_keeping_none() {
        let drives = drives(
            "keeping-none",
            &[account(&[("drv-g", Some("garden"))], &[])],
        );
        assert_eq!(
            wanted(&drives, Path::new("/h/Code")),
            [Wanted {
                drive: "garden".to_string(),
                file: PathBuf::from("/h/Code/garden.code-workspace"),
                folders: vec![],
            }]
        );
        assert_eq!(wanted(&Drives::default(), Path::new("/h/Code")), []);
    }

    /// drive-workspaces' "A name out of form": a drive named out of the
    /// form, one with no name, and two drives with one name each take
    /// their ids, and a drive whose name is in form and its own takes its
    /// name.
    #[test]
    fn a_drive_named_out_of_form_takes_its_id() {
        let drives = drives(
            "out-of-form",
            &[account(
                &[
                    ("drv-a", Some("Home Work")),
                    ("drv-b", None),
                    ("drv-c", Some("work")),
                    ("drv-d", Some("work")),
                    ("drv-e", Some("garden")),
                ],
                &[],
            )],
        );
        let words: Vec<String> = wanted(&drives, Path::new("/h/Code"))
            .into_iter()
            .map(|wanted| wanted.drive)
            .collect();
        assert_eq!(words, ["drv-a", "drv-b", "drv-c", "drv-d", "garden"]);
        assert!(in_form("a"));
        assert!(in_form(&format!("a{}", "b".repeat(31))));
        assert!(!in_form(&format!("a{}", "b".repeat(32))));
        assert!(!in_form("1home"));
        assert!(!in_form(""));
    }

    #[test]
    fn nothing_there_is_made() {
        assert_eq!(
            decide(&Stands::Missing, &folders(&["flume", "eddy"])),
            Act::Write(
                "{\n\
                 \t\"folders\": [\n\
                 \t\t{\n\
                 \t\t\t\"path\": \"flume\"\n\
                 \t\t},\n\
                 \t\t{\n\
                 \t\t\t\"path\": \"eddy\"\n\
                 \t\t}\n\
                 \t],\n\
                 \t\"settings\": {}\n\
                 }\n"
                .to_string()
            )
        );
    }

    #[test]
    fn folders_already_wanted_are_left() {
        let stands = file("{\"folders\": [{\"path\": \"flume\"}], \"settings\": {}}");
        assert_eq!(decide(&stands, &folders(&["flume"])), Act::Leave);
    }

    #[test]
    fn folders_already_wanted_in_another_layout_are_left() {
        let stands = file(
            "{\n  \"settings\": {\"editor.tabSize\": 2},\n  \"folders\": [\n    { \"path\" : \"flume\" }\n  ]\n}\n",
        );
        assert_eq!(decide(&stands, &folders(&["flume"])), Act::Leave);
    }

    #[test]
    fn other_folders_are_set_and_the_rest_kept() {
        let stands = file(
            "{\"folders\": [{\"path\": \"flume\"}], \"settings\": {\"editor.tabSize\": 2}, \
             \"extensions\": {\"recommendations\": [\"a.b\"]}}",
        );
        let value = written(decide(&stands, &folders(&["flume", "eddy"])));
        assert_eq!(members(&value), ["folders", "settings", "extensions"]);
        assert_eq!(
            value,
            json!({
                "folders": [{"path": "flume"}, {"path": "eddy"}],
                "settings": {"editor.tabSize": 2},
                "extensions": {"recommendations": ["a.b"]},
            })
        );
    }

    #[test]
    fn folders_are_set_where_they_stand() {
        let stands = file("{\"settings\": {}, \"folders\": [], \"launch\": {}}");
        let value = written(decide(&stands, &folders(&["flume"])));
        assert_eq!(members(&value), ["settings", "folders", "launch"]);
        assert_eq!(value["folders"], json!([{"path": "flume"}]));
    }

    #[test]
    fn a_file_without_folders_gains_them_first() {
        let stands = file("{\"settings\": {\"editor.tabSize\": 2}}");
        let value = written(decide(&stands, &folders(&["flume"])));
        assert_eq!(members(&value), ["folders", "settings"]);
        assert_eq!(
            value,
            json!({"folders": [{"path": "flume"}], "settings": {"editor.tabSize": 2}})
        );
    }

    #[test]
    fn a_comment_is_named_and_never_quoted() {
        let stands = file("{\n\t// mine\n\t\"folders\": []\n}\n");
        let Act::Name(wrong) = decide(&stands, &folders(&["flume"])) else {
            panic!("a file with a comment is not named");
        };
        assert!(
            wrong.starts_with("it is not JSON flume host reads: "),
            "{wrong}"
        );
        assert!(wrong.contains("line 2 column"), "{wrong}");
        assert!(!wrong.contains("mine"), "{wrong}");
    }

    #[test]
    fn a_trailing_comma_is_named() {
        let stands = file("{\"folders\": [],}");
        let Act::Name(wrong) = decide(&stands, &folders(&["flume"])) else {
            panic!("a file with a trailing comma is not named");
        };
        assert!(
            wrong.starts_with("it is not JSON flume host reads: "),
            "{wrong}"
        );
    }

    #[test]
    fn json_that_is_not_an_object_is_named() {
        for text in ["[{\"path\": \"flume\"}]", "\"flume\"", "null"] {
            assert_eq!(
                decide(&file(text), &folders(&["flume"])),
                Act::Name("it is not a JSON object".to_string()),
                "{text}"
            );
        }
    }

    #[test]
    fn a_link_is_named() {
        assert_eq!(
            decide(&Stands::Link, &folders(&["flume"])),
            Act::Name("it is a link".to_string())
        );
    }

    #[test]
    fn a_folder_is_named() {
        assert_eq!(
            decide(&Stands::Other, &folders(&["flume"])),
            Act::Name("it is not a file".to_string())
        );
    }

    #[test]
    fn what_stands_is_read_without_following_a_link() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("o.code-workspace");
        assert_eq!(stands(&path).unwrap(), Stands::Missing);
        fs::create_dir(&path).unwrap();
        assert_eq!(stands(&path).unwrap(), Stands::Other);
        fs::remove_dir(&path).unwrap();
        let elsewhere = dir.path().join("elsewhere.json");
        fs::write(&elsewhere, "{}").unwrap();
        std::os::unix::fs::symlink(&elsewhere, &path).unwrap();
        assert_eq!(stands(&path).unwrap(), Stands::Link);
        fs::remove_file(&path).unwrap();
        fs::write(&path, "{}").unwrap();
        assert_eq!(stands(&path).unwrap(), file("{}"));
    }

    #[test]
    fn a_write_keeps_the_old_files_permissions_and_leaves_no_partial_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("o.code-workspace");
        fs::write(&path, "{}").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
        fs::write(partial(&path), "half a fi").unwrap();

        write(&path, "{\"folders\": []}\n").unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "{\"folders\": []}\n");
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o640
        );
        assert!(!partial(&path).exists());
        let mut left: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        left.sort();
        assert_eq!(left, ["o.code-workspace"]);
    }

    #[test]
    fn a_write_makes_the_repository_root() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Code/home.code-workspace");

        write(&path, "{}\n").unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "{}\n");
        assert_eq!(
            partial(&path),
            dir.path().join("Code/.home.code-workspace.partial")
        );
        assert!(!partial(&path).exists());
    }
}
