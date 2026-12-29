//! The skills, commands and sub-agents that a folder holds, a repository's
//! `.claude` or a plugin's own, each by the name that the program lists it
//! under: a skill by its folder, a command by its file, led by the folders
//! it lies in, as `opsx:apply` is `commands/opsx/apply.md`, and a sub-agent
//! by the `name` its file gives, else by its file.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// How many folders deep a command or a sub-agent is looked for.
const DEEP: usize = 6;

/// What one folder holds: each thing's file or folder, relative to it, by
/// its name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub skills: BTreeMap<String, PathBuf>,
    pub commands: BTreeMap<String, PathBuf>,
    pub agents: BTreeMap<String, PathBuf>,
}

impl Found {
    /// What `folder` holds as it stands.
    pub fn under(folder: &Path) -> Found {
        let mut found = Found::default();
        for (name, path) in children(&folder.join("skills")) {
            if path.join("SKILL.md").is_file() {
                found
                    .skills
                    .insert(name.clone(), Path::new("skills").join(name));
            }
        }
        for file in markdown(folder, "commands") {
            let name = named_by_path(&file, "commands");
            found.commands.insert(name, file);
        }
        for file in markdown(folder, "agents") {
            let name = fs::read_to_string(folder.join(&file))
                .ok()
                .and_then(|text| name_given(&text))
                .or_else(|| Some(file.file_stem()?.to_string_lossy().into_owned()))
                .unwrap_or_default();
            found.agents.insert(name, file);
        }
        found
    }

    /// Whether a skill or a command is named `name`; the program lists both
    /// as skills.
    pub fn skill(&self, name: &str) -> bool {
        self.skills.contains_key(name) || self.commands.contains_key(name)
    }

    /// The files of the skill and of the command named `name`.
    pub fn skill_files<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a PathBuf> + 'a {
        [&self.skills, &self.commands]
            .into_iter()
            .filter_map(move |things| things.get(name))
    }
}

/// Each entry of `folder` by its name, none that a dot hides.
fn children(folder: &Path) -> Vec<(String, PathBuf)> {
    let mut entries: Vec<(String, PathBuf)> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                entry.path(),
            )
        })
        .filter(|(name, _)| !name.starts_with('.'))
        .collect();
    entries.sort();
    entries
}

/// Each `.md` file under `folder`'s `part`, relative to `folder`.
fn markdown(folder: &Path, part: &str) -> Vec<PathBuf> {
    let mut files = vec![];
    let mut left = vec![(PathBuf::from(part), DEEP)];
    while let Some((at, deep)) = left.pop() {
        for (name, path) in children(&folder.join(&at)) {
            if path.is_dir() {
                if deep > 0 {
                    left.push((at.join(name), deep - 1));
                }
            } else if name.ends_with(".md") {
                files.push(at.join(name));
            }
        }
    }
    files.sort();
    files
}

/// The name of a command's `file`: its folders under `part` and its stem,
/// joined by colons.
fn named_by_path(file: &Path, part: &str) -> String {
    let under = file.strip_prefix(part).unwrap_or(file).with_extension("");
    under
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join(":")
}

/// The `name` that the front matter of `text` gives.
fn name_given(text: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    lines
        .take_while(|line| line.trim_end() != "---")
        .find_map(|line| line.strip_prefix("name:"))
        .map(|name| name.trim().trim_matches(['"', '\'']).to_string())
        .filter(|name| !name.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_thing_is_found_by_the_name_the_program_lists_it_under() {
        let folder = std::env::temp_dir().join(format!("flume-found-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let write = |file: &str, text: &str| {
            let file = folder.join(file);
            fs::create_dir_all(file.parent().expect("a folder")).expect("the folder");
            fs::write(file, text).expect("the file");
        };
        write("skills/one/SKILL.md", "one");
        write("skills/none/README.md", "no skill");
        write("commands/go.md", "go");
        write("commands/opsx/apply.md", "apply");
        write(
            "agents/a.md",
            "---\nname: \"reader\"\nmodel: opus\n---\nname: no\n",
        );
        write("agents/plain.md", "no front matter");
        let found = Found::under(&folder);
        let names = |things: &BTreeMap<String, PathBuf>| -> Vec<String> {
            things.keys().cloned().collect()
        };
        assert_eq!(names(&found.skills), ["one"]);
        assert_eq!(names(&found.commands), ["go", "opsx:apply"]);
        assert_eq!(names(&found.agents), ["plain", "reader"]);
        let _ = fs::remove_dir_all(folder);
    }
}
