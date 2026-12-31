//! flume's one reader of the sources of context, `[context.<name>]`, in a
//! repository's declaration and in the host's configuration alike
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).

use crate::own::Reader;
use flume_seams::{ContextGives, ContextSource};
use std::collections::BTreeMap;
use toml::Value;

/// The keys of a source, any other refused
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
const SOURCE_KEYS: [&str; 3] = ["run", "file", "plugin"];

/// The sources that `context`, the table `[context]`, names, none where it is
/// not there, each file read by `file`.
pub fn sources_of(
    context: Option<&Value>,
    file: Reader,
) -> Result<BTreeMap<String, ContextSource>, String> {
    let Some(context) = context else {
        return Ok(BTreeMap::new());
    };
    let Some(context) = context.as_table() else {
        return Err("context: must be a table of sources, each [context.<name>]".into());
    };
    context
        .iter()
        .map(|(name, source)| {
            source_of(source, file)
                .map(|source| (name.clone(), source))
                .map_err(|reason| format!("context.{name}{reason}"))
        })
        .collect()
}

/// One source of `[context]`, or what is wrong with it, from its key on.
fn source_of(source: &Value, file: Reader) -> Result<ContextSource, String> {
    let Some(source) = source.as_table() else {
        return Err(": must be a table that gives run or file".into());
    };
    if let Some(key) = source
        .keys()
        .find(|key| !SOURCE_KEYS.contains(&key.as_str()))
    {
        return Err(format!(
            ".{key}: is no key of a source, which takes run or file, and plugin"
        ));
    }
    let gives = match (source.get("run"), source.get("file")) {
        (Some(run), None) => ContextGives::Command {
            run: words_of(run).map_err(|reason| format!(".run: {reason}"))?,
        },
        (None, Some(Value::String(path))) => {
            let (path, text) = file(path).map_err(|reason| format!(".file: {reason}"))?;
            ContextGives::File { path, text }
        }
        (None, Some(_)) => return Err(".file: must be a file's path, a string".into()),
        _ => return Err(": must give one of run and file".into()),
    };
    let plugin = match source.get("plugin") {
        None => None,
        Some(Value::String(name)) => {
            crate::names::plugin(name).map_err(|reason| format!(".plugin: {reason}"))?;
            Some(name.clone())
        }
        Some(_) => return Err(".plugin: must be a plugin's name, a string".into()),
    };
    Ok(ContextSource {
        gives,
        plugin,
        set_in: None,
    })
}

/// The words of a source's command. Its program is one of the host's, by its
/// name or its whole path: a path within the place would run what the work
/// there wrote.
fn words_of(run: &Value) -> Result<Vec<String>, String> {
    let words: Option<Vec<String>> = run.as_array().and_then(|words| {
        words
            .iter()
            .map(|word| word.as_str().filter(|word| !word.is_empty()))
            .map(|word| word.map(str::to_string))
            .collect()
    });
    let words = words
        .filter(|words| !words.is_empty())
        .ok_or("must be a list of the command's words, one at least and none empty")?;
    match words[0].contains('/') && !words[0].starts_with('/') {
        true => Err(format!(
            "names {} within the place, where the work could change it: name a program of the host's by its name or its whole path",
            words[0]
        )),
        false => Ok(words),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Result<BTreeMap<String, ContextSource>, String> {
        let table: toml::Table = toml::from_str(text).expect("a table");
        sources_of(table.get("context"), &|path| match path {
            "GOALS.md" => Ok(("/r/GOALS.md".into(), "Each page is quick.\n".into())),
            _ => Err(format!("{path} is not there")),
        })
    }

    #[test]
    fn a_source_is_a_command_or_a_file_with_the_plugin_that_it_comes_with() {
        assert_eq!(read(""), Ok(BTreeMap::new()), "no [context]");
        let sources = read(
            "[context.boom]\nrun = [\"boom\", \"rules\"]\nplugin = \"boom\"\n\n[context.goals]\nfile = \"GOALS.md\"\n",
        );
        let boom = ContextSource {
            gives: ContextGives::Command {
                run: vec!["boom".into(), "rules".into()],
            },
            plugin: Some("boom".into()),
            set_in: None,
        };
        let goals = ContextSource {
            gives: ContextGives::File {
                path: "/r/GOALS.md".into(),
                text: "Each page is quick.\n".into(),
            },
            plugin: None,
            set_in: None,
        };
        let both = BTreeMap::from([("boom".into(), boom), ("goals".into(), goals)]);
        assert_eq!(sources, Ok(both));
    }

    #[test]
    fn a_source_that_says_no_one_thing_is_refused_by_its_key() {
        for (text, says) in [
            ("context = \"boom\"", "context: "),
            ("[context]\nboom = \"boom rules\"", "context.boom: "),
            ("[context.boom]", "context.boom: must give one of"),
            (
                "[context.boom]\nrun = [\"boom\"]\nfile = \"GOALS.md\"",
                "context.boom: must give one of",
            ),
            ("[context.boom]\nrun = \"boom rules\"", "context.boom.run: "),
            ("[context.boom]\nrun = []", "context.boom.run: "),
            (
                "[context.boom]\nrun = [\"boom\", \"\"]",
                "context.boom.run: ",
            ),
            (
                "[context.boom]\nrun = [\"./rules.sh\"]",
                "context.boom.run: names ./rules.sh within the place",
            ),
            ("[context.boom]\nfile = 3", "context.boom.file: "),
            (
                "[context.boom]\nfile = \"NONE.md\"",
                "context.boom.file: NONE.md is not there",
            ),
            (
                "[context.boom]\nrun = [\"boom\"]\nplugin = \"../boom\"",
                "context.boom.plugin: ",
            ),
            (
                "[context.boom]\ncommand = [\"boom\"]",
                "context.boom.command: ",
            ),
        ] {
            let refused = read(text).expect_err(text);
            assert!(refused.contains(says), "{text}: {refused}");
        }
    }
}
