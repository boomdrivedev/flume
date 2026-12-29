//! What a session starts with: flume's own words for tools, the names that
//! its kind and its repository give, each with its layer, and what its
//! agent's profile found of them
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
//! A name here is a skill's, a sub-agent's, a tool's, a plugin's or a
//! server's, and never a variable's value.

use crate::Layer;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A tool by flume's own word, which each agent's profile maps to its
/// program's tools, since a pool may choose the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    Shell,
    Wait,
    Skill,
    Read,
    Edit,
    Write,
    Search,
    Fetch,
}

impl Tool {
    /// The eight, in their order.
    pub const ALL: [Tool; 8] = [
        Tool::Shell,
        Tool::Wait,
        Tool::Skill,
        Tool::Read,
        Tool::Edit,
        Tool::Write,
        Tool::Search,
        Tool::Fetch,
    ];

    /// The six that every stage has, named or not.
    pub const EVERY_STAGE: [Tool; 6] = [
        Tool::Shell,
        Tool::Wait,
        Tool::Skill,
        Tool::Read,
        Tool::Edit,
        Tool::Write,
    ];

    /// The tool as a table writes it.
    pub fn word(self) -> &'static str {
        match self {
            Tool::Shell => "shell",
            Tool::Wait => "wait",
            Tool::Skill => "skill",
            Tool::Read => "read",
            Tool::Edit => "edit",
            Tool::Write => "write",
            Tool::Search => "search",
            Tool::Fetch => "fetch",
        }
    }

    /// The tool that `word` names. Any other word is refused in words that
    /// name it and flume's own.
    pub fn from_word(word: &str) -> Result<Tool, String> {
        Tool::ALL
            .into_iter()
            .find(|tool| tool.word() == word)
            .ok_or_else(|| {
                let words = Tool::ALL
                    .map(|tool| format!("`{}`", tool.word()))
                    .join(", ");
                format!("`{word}` is no tool of flume's, which are {words}")
            })
    }
}

/// A name with the layer that gave it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Named {
    pub name: String,
    pub from: Layer,
}

impl Named {
    pub fn new(name: impl Into<String>, from: Layer) -> Named {
        Named {
            name: name.into(),
            from,
        }
    }

    /// Adds each of `names`, given by `from`, to `held`, in order and each
    /// once: a name that a layer before gave keeps that layer.
    pub fn join(held: &mut Vec<Named>, names: &[String], from: Layer) {
        for name in names {
            if !held.iter().any(|named| named.name == *name) {
                held.push(Named::new(name, from));
            }
        }
    }
}

/// Whose skills, sub-agents, tools, servers and hooks a session starts
/// with: those that its list names, or its person's own setup
/// (agents-that-run-as-their-person-may-keep-that-persons-claude-setup).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Servers {
    #[default]
    Listed,
    Account,
}

impl Servers {
    /// The word as the host's configuration writes it.
    pub fn word(self) -> &'static str {
        match self {
            Servers::Listed => "listed",
            Servers::Account => "account",
        }
    }
}

/// What an agent's session remembers of earlier ones, in the notes that some
/// agent programs save by themselves
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Memories {
    /// Nothing: its program neither reads nor saves its notes, and those on
    /// disk stay. flume's own default.
    #[default]
    Off,
    /// Its program's own notes, read and saved as the program does it.
    Program,
}

impl Memories {
    /// The word as a layer writes it.
    pub fn word(self) -> &'static str {
        match self {
            Memories::Off => "off",
            Memories::Program => "program",
        }
    }

    /// What `word` says, any other word refused naming it and the two.
    pub fn from_word(word: &str) -> Result<Memories, String> {
        [Memories::Off, Memories::Program]
            .into_iter()
            .find(|memories| memories.word() == word)
            .ok_or_else(|| {
                format!("`{word}` is not what a session remembers, which is \"off\" or \"program\"")
            })
    }
}

/// What an agent's profile answers of the notes that its program saves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoriesWay {
    /// flume starts the program as `memories` says.
    Switched,
    /// The program saves no such notes.
    SavesNone,
    /// flume knows no way to turn them on and off, so `memories` is not
    /// passed.
    NotPassed,
}

/// What the layers name for one start, each name once with the layer that
/// gave it first, a kind's before a repository's. The tools hold the six
/// that every stage has, by flume's own words. Where the host gives the
/// session its person's own setup, no list is given. Beside them stands what
/// the profile needs to find them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contents {
    /// The program that the start's settings name.
    pub program: String,
    /// The value that its profile passes for its mode.
    pub mode: Option<String>,
    pub servers: Servers,
    pub skills: Vec<Named>,
    pub tools: Vec<Named>,
    pub subagents: Vec<Named>,
    pub plugins: Vec<Named>,
    /// The folder of each plugin that the host's configuration gives, by the
    /// plugin's name.
    pub folders: BTreeMap<String, String>,
    /// The command that the program runs at its session's start to tell the
    /// terminal its state, none where the terminal needs none.
    pub session_hook: Option<String>,
}

/// What a name that a start did not get was to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    Skill,
    Tool,
    Subagent,
    Plugin,
    Server,
    /// A file that the person's own instruction file imports.
    Import,
}

impl What {
    /// What it is as a person reads it.
    pub fn word(self) -> &'static str {
        match self {
            What::Skill => "skill",
            What::Tool => "tool",
            What::Subagent => "sub-agent",
            What::Plugin => "plugin",
            What::Server => "server",
            What::Import => "import",
        }
    }
}

/// Why a start did not get a thing that a layer named.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// It is in none of the places that were looked in, each as a person
    /// reads it.
    NotFound { looked_in: Vec<String> },
    /// The agent's profile gives its program no list.
    NotPassed,
    /// Another of its name stands before it.
    Dropped,
    /// The start gives the file that imports it as it is written.
    NotTakenIn,
}

/// A plugin of a start, with the folder that it was found at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginHeld {
    #[serde(flatten)]
    pub named: Named,
    pub folder: String,
}

/// A thing that a layer named and that its start did not get.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Missing {
    pub what: What,
    #[serde(flatten)]
    pub named: Named,
    pub why: Why,
}

/// What a start holds, as its agent's profile found it before anything
/// opened: each thing with the layer that named it, and what was named and
/// not got. The start keeps it, and status reads it from there. It holds no
/// value of a variable.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Held {
    pub from: Servers,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<Named>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<Named>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subagents: Vec<Named>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plugins: Vec<PluginHeld>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub servers: Vec<Named>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<Missing>,
    /// The terminal's command that its session runs at its start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_hook: Option<String>,
    /// What its profile answers of its program's own notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memories: Option<MemoriesWay>,
}

impl Held {
    /// What a start holds whose profile gives its program no list: each
    /// thing that a layer named, not passed. The tools that every stage has
    /// are flume's, so no layer named them.
    pub fn not_passed(contents: &Contents) -> Held {
        let each = [
            (What::Skill, &contents.skills),
            (What::Tool, &contents.tools),
            (What::Subagent, &contents.subagents),
            (What::Plugin, &contents.plugins),
        ];
        Held {
            from: contents.servers,
            missing: each
                .into_iter()
                .flat_map(|(what, names)| names.iter().map(move |named| (what, named)))
                .filter(|(_, named)| named.from != Layer::Default)
                .map(|(what, named)| Missing {
                    what,
                    named: named.clone(),
                    why: Why::NotPassed,
                })
                .collect(),
            ..Held::default()
        }
    }
}

/// Why a start is refused whose plugin `name` neither the host nor the
/// account gives a folder.
pub fn no_plugin(name: &str) -> String {
    format!(
        "it uses the plugin `{name}`, whose folder neither the host's `[plugins]` nor its account gives: name the folder in the host's configuration, as `[plugins] {name} = \"<folder>\"`"
    )
}
