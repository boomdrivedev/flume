//! The programs flume runs: one entry for each kind herdr's pinned
//! release starts, in [`KINDS`]' order, each its program's name and
//! herdr's kind for it, and each way its release takes a model, an effort,
//! a mode and `memories`, none where no way is checked against the release
//! the tree pins (tools-at-their-pinned-versions). The tree pins two agent
//! programs: Claude Code, whose ways are its own profile's, and Codex, whose
//! entry gives its way for `memories` alone. Every other entry holds its
//! name and kind and nothing more. The resolver binds `claude`
//! to Claude Code's profile and every other entry to the common profile
//! over it (flume-runs-every-program-its-terminal-can-start-under-a-profile).
//!
//! [`KINDS`]: crate::profiles::terminal::herdr::KINDS

use flume_seams::Mode;
use std::path::Path;

/// A program flume runs: its name, the terminal's kind for it, and each
/// way its release takes a setting, none where no way is checked against
/// the release the tree pins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Program {
    pub name: &'static str,
    pub kind: &'static str,
    /// The flag its release takes a model by, passed as written.
    pub model: Option<&'static str>,
    /// The flag its release takes an effort by, and the words it takes.
    pub effort: Option<Effort>,
    /// The setting each of flume's four maps to on its release.
    pub modes: Option<[(Mode, &'static str); 4]>,
    /// How its release turns the notes that it saves by itself on and off.
    pub memories: Option<Switch>,
}

/// The arguments that turn a thing on, and those that turn it off, over
/// what the account's configuration says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Switch {
    pub on: &'static [&'static str],
    pub off: &'static [&'static str],
}

/// The way a release takes an effort: its flag and the words it takes,
/// each passed as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Effort {
    pub flag: &'static str,
    pub words: &'static [&'static str],
}

/// An entry of its name and kind alone, no way checked against a release
/// the tree pins.
const fn named(name: &'static str) -> Program {
    Program {
        name,
        kind: name,
        model: None,
        effort: None,
        modes: None,
        memories: None,
    }
}

/// Codex's entry. Its notes are a feature that is off by default, and two
/// keys that say whether it reads and saves them, which alone turn nothing
/// on, so all three go together. The Codex that `devenv.nix` pins takes them
/// (a test of the check-tools layer).
const CODEX: Program = Program {
    memories: Some(Switch {
        on: &[
            "--enable",
            "memories",
            "-c",
            "memories.use_memories=true",
            "-c",
            "memories.generate_memories=true",
        ],
        off: &[
            "--disable",
            "memories",
            "-c",
            "memories.use_memories=false",
            "-c",
            "memories.generate_memories=false",
        ],
    }),
    ..named("codex")
};

/// One entry per kind herdr 0.9.5 starts, in its order, each its
/// program's canonical name and herdr's kind for it; Claude Code's ways
/// are its own profile's, so its entry holds its name and kind alone.
pub const PROGRAMS: [Program; 24] = [
    named("pi"),
    named("claude"),
    CODEX,
    named("gemini"),
    named("cursor"),
    named("devin"),
    named("agy"),
    named("cline"),
    named("omp"),
    named("mastracode"),
    named("opencode"),
    named("copilot"),
    named("kimi"),
    named("kiro"),
    named("droid"),
    named("amp"),
    named("grok"),
    named("hermes"),
    named("kilo"),
    named("qodercli"),
    named("qwen"),
    named("letta"),
    named("maki"),
    named("muse"),
];

/// The entry `program` names, by its name or by a path whose file name is
/// its name; none for a program no entry names.
pub fn entry(program: &str) -> Option<&'static Program> {
    let name = Path::new(program)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(program);
    PROGRAMS.iter().find(|entry| entry.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::terminal::herdr::KINDS;

    /// The agent-programs spec's scenario "herdr's kinds, each with its
    /// entry".
    #[test]
    fn every_kind_herdr_starts_has_its_entry() {
        assert_eq!(PROGRAMS.len(), KINDS.len());
        for (entry, kind) in PROGRAMS.iter().zip(KINDS) {
            assert_eq!(entry.kind, kind, "an entry in herdr's order");
            assert_eq!(entry.name, kind, "an entry named as its kind");
            // No program's release but Claude Code's is pinned, and
            // Claude Code's ways are its own profile's.
            assert_eq!(
                (entry.model, entry.effort, entry.modes),
                (None, None, None),
                "{} names a way no pinned release was checked against",
                entry.name
            );
        }
        for kind in KINDS {
            assert_eq!(entry(kind).map(|entry| entry.kind), Some(kind));
        }
        assert_eq!(
            entry("/opt/amp/bin/amp").map(|entry| entry.name),
            Some("amp")
        );
        for other in ["nonesuch", "agent", "/usr/bin/nonesuch", ""] {
            assert_eq!(entry(other), None, "{other}");
        }
    }
}
