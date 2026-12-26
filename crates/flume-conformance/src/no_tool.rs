//! No module outside a profile names a worktree tool, a change tool, an
//! agent program, a terminal, a window program, a merge queue, or the
//! host's inbox's tool or the reader of the source it writes
//! (code-outside-a-profile-names-no-tool).
//!
//! The Rust that weir's generator writes from the pinned copy of the
//! published schemas, `flume-events/src/generated/`,
//! `flume-events/src/generated-host/` and
//! `flume-host-socket/src/generated/`, is read by no search: its words are
//! the published schemas', which the cloud defines and flume neither writes
//! nor edits
//! (a-tool-builds-each-schema-only-from-its-pinned-set).
//!
//! A comment that names a claim in Boom by its name does not break the
//! rule, though the claim's name holds a tool's name. The scanner cannot
//! ask Boom which names are claims', so it reads a claim's name by its
//! shape: kebab case, as Boom names a claim, of four words or more, in a
//! comment. A name of two or three words is as often a tool's own name
//! joined to a word, as the agent program's is, and one word is the
//! bare name, so a tool's name in either still fails, as it does in code
//! or in a string.

use std::ops::Range;
use std::path::{Path, PathBuf};

/// The fewest words of a name that the scanner reads as a claim's.
pub const CLAIM_WORDS: usize = 4;

/// The tools' names, spelled in pieces so this file names none of them:
/// the inbox's tool and the reader of the source it writes among them,
/// the last two.
pub fn words() -> [String; 10] {
    [
        ["w", "t"].concat(),
        ["work", "trunk"].concat(),
        ["open", "spec"].concat(),
        ["cla", "ude"].concat(),
        ["her", "dr"].concat(),
        ["slu", "ice"].concat(),
        ["ghost", "ty"].concat(),
        ["osa", "script"].concat(),
        ["mill", "pond"].concat(),
        ["head", "water"].concat(),
    ]
}

/// Whether `path` lies in a profile's part of the tree: under a
/// `profiles` directory, or its `profiles.rs` module file.
pub fn in_profiles(path: &Path) -> bool {
    path.components()
        .any(|component| component.as_os_str() == "profiles")
        || path.file_stem().is_some_and(|stem| stem == "profiles")
}

/// The folders, under `crates/`, of the Rust that weir's generator writes
/// from the pinned copy of the published schemas.
pub const PUBLISHED: [&str; 3] = [
    "flume-events/src/generated",
    "flume-events/src/generated-host",
    "flume-host-socket/src/generated",
];

/// Whether `path`, under `crates/`, lies in the Rust that weir writes from
/// the pinned copy of the published schemas, whose words are the cloud's.
pub fn published(path: &Path) -> bool {
    PUBLISHED.iter().any(|folder| path.starts_with(folder))
}

/// Whether `name` has the shape of a claim's name: kebab case, as Boom
/// names a claim, lowercase letters and digits in words joined by single
/// hyphens, of [`CLAIM_WORDS`] words or more.
pub fn claim_name(name: &str) -> bool {
    let words: Vec<&str> = name.split('-').collect();
    words.len() >= CLAIM_WORDS
        && words.iter().all(|word| {
            !word.is_empty()
                && word
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

/// Which bytes of `text` lie in a comment: a line comment to its line's
/// end, or a block comment, nested as Rust nests them. A `//` in a
/// string, a raw string or a character is no comment.
fn comments(text: &str) -> Vec<bool> {
    let bytes = text.as_bytes();
    let mut comment = vec![false; bytes.len()];
    // Whether the byte at `at` starts a word, with no letter, digit or
    // `_` before it.
    let starts_word =
        |at: usize| at == 0 || !(bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b'_');
    let mut at = 0;
    while at < bytes.len() {
        let next = bytes.get(at + 1).copied();
        match (bytes[at], next) {
            (b'/', Some(b'/')) => {
                while at < bytes.len() && bytes[at] != b'\n' {
                    comment[at] = true;
                    at += 1;
                }
            }
            (b'/', Some(b'*')) => {
                let mut depth = 0;
                while at < bytes.len() {
                    let width = match (bytes[at], bytes.get(at + 1).copied()) {
                        (b'/', Some(b'*')) => {
                            depth += 1;
                            2
                        }
                        (b'*', Some(b'/')) => {
                            depth -= 1;
                            2
                        }
                        _ => 1,
                    };
                    comment[at..at + width].fill(true);
                    at += width;
                    if depth == 0 {
                        break;
                    }
                }
            }
            (b'"', _) => {
                at += 1;
                while at < bytes.len() && bytes[at] != b'"' {
                    at += if bytes[at] == b'\\' { 2 } else { 1 };
                }
                at += 1;
            }
            (b'r', _)
                if starts_word(at) || (at > 0 && bytes[at - 1] == b'b' && starts_word(at - 1)) =>
            {
                let hashes = bytes[at + 1..].iter().take_while(|&&b| b == b'#').count();
                if bytes.get(at + 1 + hashes) != Some(&b'"') {
                    at += 1;
                    continue;
                }
                let mut close = vec![b'"'];
                close.resize(1 + hashes, b'#');
                at += 2 + hashes;
                while at < bytes.len() && !bytes[at..].starts_with(&close) {
                    at += 1;
                }
                at += close.len();
            }
            (b'\'', _) => {
                // A character, or a lifetime, which has no closing quote.
                let mut chars = text[at + 1..].chars();
                at += match (chars.next(), chars.next()) {
                    (Some('\\'), _) => {
                        let close = bytes
                            .get(at + 3..)
                            .and_then(|rest| rest.iter().position(|&b| b == b'\''));
                        close.map_or(bytes.len() - at, |close| close + 4)
                    }
                    (Some(c), Some('\'')) => c.len_utf8() + 2,
                    _ => 1,
                };
            }
            _ => at += 1,
        }
    }
    comment
}

/// The byte ranges of the longest runs of `line`'s characters that each
/// hold to `keep`.
fn runs(line: &str, keep: impl Fn(char) -> bool) -> Vec<Range<usize>> {
    let mut found = vec![];
    let mut start = None;
    for (at, c) in line.char_indices().chain([(line.len(), ' ')]) {
        match (keep(c) && at < line.len(), start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                found.push(from..at);
                start = None;
            }
            _ => {}
        }
    }
    found
}

/// Each tool's name `text` holds as a word, with its line: a word of a
/// claim's name in a comment aside.
pub fn hits(text: &str) -> Vec<(usize, String)> {
    let words = words();
    let comment = comments(text);
    let mut found = vec![];
    let mut offset = 0;
    for (number, line) in text.split('\n').enumerate() {
        let claims: Vec<Range<usize>> =
            runs(line, |c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                .into_iter()
                .filter(|run| comment[offset + run.start] && claim_name(&line[run.clone()]))
                .collect();
        for token in runs(line, |c| c.is_ascii_alphanumeric() || c == '_') {
            let word = line[token.clone()].to_lowercase();
            let in_claim = claims
                .iter()
                .any(|claim| claim.start <= token.start && token.end <= claim.end);
            if words.contains(&word) && !in_claim {
                found.push((number + 1, word));
            }
        }
        offset += line.len() + 1;
    }
    found
}

/// Every Rust source under `root`, `target` aside.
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
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// Each hit in the sources under `root` outside a profile, and outside
/// the Rust that weir writes from the published schemas, as
/// `path:line: word`.
pub fn outside_profiles(root: &Path) -> Vec<String> {
    sources(root)
        .into_iter()
        .filter(|path| {
            let under = path.strip_prefix(root).unwrap_or(path);
            !in_profiles(under) && !published(under)
        })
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
        assert!(hits(&format!("{name}_queue and x{name}")).is_empty());
        let short = words()[0].clone();
        assert_eq!(hits(&format!("a\n{short}-switch")), vec![(2, short)]);
    }

    #[test]
    fn a_profile_may_name_its_tool() {
        assert!(in_profiles(Path::new("flume/src/profiles/queue.rs")));
        assert!(in_profiles(Path::new("flume/src/profiles.rs")));
        assert!(!in_profiles(Path::new("flume-core/src/settle.rs")));
    }

    #[test]
    fn the_published_schemas_rust_is_read_by_no_search() {
        assert!(published(Path::new(
            "flume-host-socket/src/generated/v7.rs"
        )));
        assert!(!published(Path::new("flume-host-socket/src/lib.rs")));
        assert!(published(Path::new("flume-events/src/generated/v6.rs")));
        assert!(published(Path::new(
            "flume-events/src/generated-host/v1.rs"
        )));
        assert!(!published(Path::new("flume-events/src/lib.rs")));
        assert!(!published(Path::new("flume/src/host/socket.rs")));
    }

    /// A claim's name that holds a tool's name, as a comment cites it.
    fn claim(tool: &str) -> String {
        format!("an-agent-in-a-place-calls-no-git-remote-where-{tool}-runs")
    }

    #[test]
    fn a_comment_that_names_a_claim_passes() {
        let name = words()[5].clone();
        let claim = claim(&name);
        for comment in [
            format!("/// names the refresh\n/// ({claim}).\nfn refresh() {{}}"),
            format!("//! the guard ({claim}, a-second-claim-of-four)"),
            format!("let x = 1; // `{claim}`"),
            format!("/* the guard, {claim}: */ let x = 1;"),
            format!("/* outer /* ({claim}) */ still a comment, {claim} */"),
            format!("let quote = '\"'; // ({claim})"),
            format!("let quote = '\\''; let s = \"a \\\" b\"; // ({claim})"),
            format!("let s = r#\"a \" b\"#; // ({claim})"),
            format!("fn f<'a>(x: &'a str) {{}} // ({claim})"),
        ] {
            assert!(
                hits(&comment).is_empty(),
                "{comment:?}: {:?}",
                hits(&comment)
            );
        }
    }

    #[test]
    fn a_bare_name_in_a_comment_still_fails() {
        let name = words()[5].clone();
        assert_eq!(
            hits(&format!("// run {name} submit, as ({}) says", claim(&name))),
            vec![(1, name.clone())],
            "the bare word beside a claim's name"
        );
        let agent = words()[3].clone();
        for compound in [
            format!("// the {agent}-code profile"),
            format!("// the {agent}-code-plugin's hooks"),
            format!("// the {name}"),
        ] {
            assert_eq!(hits(&compound).len(), 1, "{compound:?}");
        }
    }

    #[test]
    fn a_claims_name_outside_a_comment_still_fails() {
        let name = words()[5].clone();
        let claim = claim(&name);
        for code in [
            format!("let rule = \"{claim}\";"),
            format!("let rule = \"// {claim}\";"),
            format!("let rule = r#\"// {claim}\"#;"),
            format!("let rule = \"a\n// {claim}\n\";"),
            format!("/* a note */ let rule = \"{claim}\";"),
            format!("fn f<'a>(x: &'a str) {{ let rule = \"{claim}\"; }} // a note"),
            format!("let rule = {claim};"),
        ] {
            assert_eq!(hits(&code).len(), 1, "{code:?}");
        }
    }

    #[test]
    fn a_claims_name_is_kebab_case_of_four_words_or_more() {
        assert!(claim_name("one-two-three-four"));
        assert!(claim_name("a-place-lands-on-2-bases"));
        assert!(!claim_name("one-two-three"));
        assert!(!claim_name("one-two--three-four"));
        assert!(!claim_name("one-two-three-four-"));
        assert!(!claim_name("One-two-three-four"));
        assert!(!claim_name("one_two-three-four"));
    }
}
