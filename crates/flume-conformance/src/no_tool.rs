//! No module outside a profile names a worktree tool, a change tool, an
//! agent program, a terminal, a window program or a merge queue (core.1).

use std::path::{Path, PathBuf};

/// The tools' names, spelled in pieces so this file names none of them.
pub fn words() -> [String; 9] {
    [
        ["w", "t"].concat(),
        ["work", "trunk"].concat(),
        ["open", "spec"].concat(),
        ["cla", "ude"].concat(),
        ["her", "dr"].concat(),
        ["slu", "ice"].concat(),
        ["ghost", "ty"].concat(),
        ["osa", "script"].concat(),
        ["r", "ex"].concat(),
    ]
}

/// Whether `path` lies in a profile's part of the tree: under a
/// `profiles` directory, or its `profiles.rs` module file.
pub fn in_profiles(path: &Path) -> bool {
    path.components()
        .any(|component| component.as_os_str() == "profiles")
        || path.file_stem().is_some_and(|stem| stem == "profiles")
}

/// Each tool's name `text` holds as a word, with its line: a word of
/// letters and digits, so a variable's name joined by `_` names each of
/// its words.
pub fn hits(text: &str) -> Vec<(usize, String)> {
    let words = words();
    let mut found = vec![];
    for (number, line) in text.lines().enumerate() {
        let lower = line.to_lowercase();
        for token in lower.split(|c: char| !c.is_ascii_alphanumeric()) {
            if words.iter().any(|word| word == token) {
                found.push((number + 1, token.to_string()));
            }
        }
    }
    found
}

/// The kinds of file a crate's code and its data are in: its Rust, its
/// JSON and its scripts. A manifest is not read: it names the targets and
/// the crates its build needs, a profile's stand-in among them.
const READ: [&str; 3] = ["rs", "json", "sh"];

/// Every source under `root` of a kind [`READ`] names, `target` aside.
pub fn sources(root: &Path) -> Vec<PathBuf> {
    let mut found = vec![];
    let mut todo = vec![root.to_path_buf()];
    while let Some(directory) = todo.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if path.file_name().is_some_and(|name| name != "target") {
                    todo.push(path);
                }
            } else if path
                .extension()
                .is_some_and(|extension| READ.iter().any(|read| extension == *read))
            {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// Each hit in the sources under `root` outside a profile, as
/// `path:line: word`.
pub fn outside_profiles(root: &Path) -> Vec<String> {
    sources(root)
        .into_iter()
        .filter(|path| !in_profiles(path.strip_prefix(root).unwrap_or(path)))
        .flat_map(|path| {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            hits(&text)
                .into_iter()
                .map(move |(line, word)| format!("{}:{line}: {word}", path.display()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_found_as_a_word_only() {
        let name = words()[5].clone();
        assert_eq!(hits(&format!("run {name} submit")), vec![(1, name.clone())]);
        assert_eq!(
            hits(&format!("// the {}'s", name.to_uppercase())),
            vec![(1, name.clone())]
        );
        assert!(hits(&format!("x{name} and {name}x")).is_empty());
        assert_eq!(
            hits(&format!("{}_PANE_ID", name.to_uppercase())),
            vec![(1, name.clone())],
            "a variable's name joined by `_`"
        );
        let short = words()[0].clone();
        assert_eq!(hits(&format!("a\n{short}-switch")), vec![(2, short)]);
    }

    #[test]
    fn a_profile_may_name_its_tool() {
        assert!(in_profiles(Path::new("flume/src/profiles/queue.rs")));
        assert!(in_profiles(Path::new("flume/src/profiles.rs")));
        assert!(!in_profiles(Path::new("flume-core/src/settle.rs")));
    }
}
