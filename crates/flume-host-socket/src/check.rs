//! Each message held to its version's JSON Schema, as each end checks each
//! message against its version before it reads it
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version). The
//! files are embedded in the crate, each version's `shared.schema.json`
//! retrieved from them, and nothing is fetched. weir's generated Rust holds
//! a message's fields but not their lengths or patterns, so it is no check
//! by itself.

use jsonschema::{Retrieve, Uri, Validator};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

/// Each message's full name, its JSON Schema and its version's shared
/// definitions, as the crate's files hold them.
const MESSAGES: [(&str, &str, &str); 3] = [
    (
        "v1.Capacity",
        include_str!("../schema/v1/Capacity.schema.json"),
        include_str!("../schema/v1/shared.schema.json"),
    ),
    (
        "v2.Drives",
        include_str!("../schema/v2/Drives.schema.json"),
        include_str!("../schema/v2/shared.schema.json"),
    ),
    (
        "v2.Repositories",
        include_str!("../schema/v2/Repositories.schema.json"),
        include_str!("../schema/v2/shared.schema.json"),
    ),
];

/// One way a message's args fail its JSON Schema: where in the args, as a
/// JSON Pointer, and the keyword of the check that failed. It holds none of
/// the args' own text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    /// The JSON Pointer of the place in the args, empty for the whole of
    /// them.
    pub at: String,
    /// The keyword of the check, such as `minLength` or `pattern`.
    pub check: String,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.at.is_empty() {
            write!(f, "the args fail {}", self.check)
        } else {
            write!(f, "{} fails {}", self.at, self.check)
        }
    }
}

/// Why [`check`] refused a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The schema holds no message of the name, which it gives.
    Unknown(String),
    /// The args fail the message's JSON Schema, in each of these ways.
    Failed(Vec<Failure>),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refused::Unknown(name) => {
                write!(f, "the socket's schema holds no message {name}")
            }
            Refused::Failed(failures) => {
                let words: Vec<String> = failures.iter().map(ToString::to_string).collect();
                f.write_str(&words.join("; "))
            }
        }
    }
}

/// Gives a version's `shared.schema.json` for the references to it, and
/// fetches nothing.
struct Shared(Value);

impl Retrieve for Shared {
    fn retrieve(
        &self,
        uri: &Uri<String>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        if uri.path().as_str().ends_with("/shared.schema.json") {
            Ok(self.0.clone())
        } else {
            Err(format!("{uri} is no file of the version").into())
        }
    }
}

/// The validator of each message, by its full name, built once.
fn validators() -> &'static BTreeMap<&'static str, Validator> {
    static VALIDATORS: OnceLock<BTreeMap<&'static str, Validator>> = OnceLock::new();
    VALIDATORS.get_or_init(|| {
        MESSAGES
            .iter()
            .map(|(name, schema, shared)| {
                let read = |file: &str| -> Value {
                    serde_json::from_str(file)
                        .unwrap_or_else(|error| panic!("{name}'s files are JSON: {error}"))
                };
                let validator = jsonschema::options()
                    .with_draft(jsonschema::Draft::Draft202012)
                    .with_retriever(Shared(read(shared)))
                    .build(&read(schema))
                    .unwrap_or_else(|error| panic!("{name}'s schema builds: {error}"));
                (*name, validator)
            })
            .collect()
    })
}

/// Holds `args` to the JSON Schema of the message whose full name is
/// `name`, `v<N>.<Name>`: nothing where it passes, else each way it fails,
/// or the name where the schema holds no such message.
pub fn check(name: &str, args: &Value) -> Result<(), Refused> {
    let validator = validators()
        .get(name)
        .ok_or_else(|| Refused::Unknown(name.to_string()))?;
    let failures: Vec<Failure> = validator
        .iter_errors(args)
        .map(|error| Failure {
            at: error.instance_path().as_str().to_string(),
            check: error.kind().keyword().to_string(),
        })
        .collect();
    if failures.is_empty() {
        Ok(())
    } else {
        Err(Refused::Failed(failures))
    }
}
