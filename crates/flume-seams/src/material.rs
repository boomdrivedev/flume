//! A place's materials: content of a place that flume's store does not
//! hold, such as a path on the host, a kind's text, a prompt or an
//! agent's settings. Each is a file in the place's own folder, named by
//! the SHA-256 of its bytes, written whole before the event that names it
//! is committed, and never changed; an event names it by its digest alone
//! (a-tools-store-holds-no-repository-content,
//! a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).

use crate::{Binding, FixKind, Kind, KindFrom, KindSettings, Settings};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

/// The SHA-256 of `bytes`, in hex: a material's digest.
pub fn digest_of(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Whether `digest` names a material: 64 hexadecimal digits.
pub fn is_digest(digest: &str) -> bool {
    digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// A material of a place: its digest, which events and the place's state
/// as its events give it hold, and its value once read from the place's
/// folder. It is written as its digest alone, and two are the same where
/// their digests are. Read from its digest, its value is `T`'s default
/// until the core reads the material by its digest
/// ([`Material::fill`]).
#[derive(Clone)]
pub struct Material<T> {
    digest: String,
    value: Arc<T>,
    read: bool,
}

impl<T: Serialize> Material<T> {
    /// The material of `value`: its bytes its JSON, its digest theirs.
    pub fn new(value: T) -> Material<T> {
        let bytes = serde_json::to_vec(&value).expect("a material writes its JSON");
        Material {
            digest: digest_of(&bytes),
            value: Arc::new(value),
            read: true,
        }
    }

    /// The material of its value as `edit` changes it: another material,
    /// by another digest, since a material is never changed.
    pub fn edit(&mut self, edit: impl FnOnce(&mut T))
    where
        T: Clone,
    {
        let mut value = (*self.value).clone();
        edit(&mut value);
        *self = Material::new(value);
    }

    /// Its bytes, as the place's folder holds them: its value's JSON.
    pub fn bytes(&self) -> Vec<u8> {
        serde_json::to_vec(&*self.value).expect("a material writes its JSON")
    }
}

impl<T> Material<T> {
    /// Its digest, the SHA-256 of its bytes in hex.
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// Whether its value was read: made here, or filled from its bytes.
    pub fn is_read(&self) -> bool {
        self.read
    }

    /// Its value.
    pub fn value(&self) -> &T {
        &self.value
    }
}

impl<T: DeserializeOwned> Material<T> {
    /// Fills its value from `bytes`, the material its digest names; or
    /// why not, where they are not the bytes of its digest or not its
    /// JSON.
    pub fn fill(&mut self, bytes: &[u8]) -> Result<(), String> {
        if digest_of(bytes) != self.digest {
            return Err(format!(
                "the material {} holds bytes of another digest",
                self.digest
            ));
        }
        let value: T = serde_json::from_slice(bytes)
            .map_err(|error| format!("the material {} cannot be read: {error}", self.digest))?;
        self.value = Arc::new(value);
        self.read = true;
        Ok(())
    }
}

impl<T: Default> Material<T> {
    /// The material named by `digest`, not yet read.
    pub fn named(digest: impl Into<String>) -> Material<T> {
        Material {
            digest: digest.into(),
            value: Arc::new(T::default()),
            read: false,
        }
    }
}

impl<T: Serialize> From<T> for Material<T> {
    fn from(value: T) -> Material<T> {
        Material::new(value)
    }
}

impl From<&str> for Material<String> {
    fn from(value: &str) -> Material<String> {
        Material::new(value.to_string())
    }
}

impl<T: Serialize + Default> Default for Material<T> {
    fn default() -> Material<T> {
        Material::new(T::default())
    }
}

impl<T> std::ops::Deref for Material<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> PartialEq for Material<T> {
    fn eq(&self, other: &Material<T>) -> bool {
        self.digest == other.digest
    }
}

impl<T> Eq for Material<T> {}

/// A material is its value where it is compared with one.
impl<T: PartialEq> PartialEq<T> for Material<T> {
    fn eq(&self, other: &T) -> bool {
        *self.value == *other
    }
}

/// A material is written as its value is.
impl<T: fmt::Display> fmt::Display for Material<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.value.fmt(f)
    }
}

impl<T: fmt::Debug> fmt::Debug for Material<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.read {
            write!(f, "Material({}, {:?})", self.digest, self.value)
        } else {
            write!(f, "Material({})", self.digest)
        }
    }
}

thread_local! {
    /// Whether materials are written as their values, as an answer shows
    /// them, and not as their digests, as an event names them.
    static SHOWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `write` with each material written as its value, as an answer
/// shows a place to its caller: an event names a material by its digest
/// alone, and an answer gives what it holds (design 2).
/// Whether what is written now is shown, as an answer shows it.
pub fn is_shown() -> bool {
    SHOWN.with(std::cell::Cell::get)
}

pub fn shown<R>(write: impl FnOnce() -> R) -> R {
    let was = SHOWN.with(|shown| shown.replace(true));
    let written = write();
    SHOWN.with(|shown| shown.set(was));
    written
}

/// The digest and the bytes of each material gathered.
pub type Named = Vec<(String, Vec<u8>)>;

thread_local! {
    /// The bytes of each material read that is written by its digest
    /// while [`named_with`] gathers them, by its digest.
    static NAMED: std::cell::RefCell<Option<Named>> =
        const { std::cell::RefCell::new(None) };
}

/// Runs `write`, and gives beside what it gives the digest and the bytes
/// of each material read that it wrote by its digest, so an event's
/// writer writes each material that the event names before it commits
/// the event (design 2).
pub fn named_with<R>(write: impl FnOnce() -> R) -> (R, Named) {
    let was = NAMED.with(|named| named.replace(Some(vec![])));
    let written = write();
    let named = NAMED.with(|named| named.replace(was)).unwrap_or_default();
    (written, named)
}

impl<T: Serialize> Serialize for Material<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Shown, a material read gives its value; one not read gives its
        // digest still, never a value it does not hold.
        if self.read && SHOWN.with(std::cell::Cell::get) {
            self.value.serialize(serializer)
        } else {
            let gathering = self.read
                && NAMED.with(|named| {
                    named.borrow().as_ref().is_some_and(|named| {
                        !named.iter().any(|(digest, _)| *digest == self.digest)
                    })
                });
            if gathering {
                // Its value is written apart from the borrow, since it may
                // name materials of its own.
                if let Ok(bytes) = serde_json::to_vec(&*self.value) {
                    NAMED.with(|named| {
                        if let Some(named) = named.borrow_mut().as_mut() {
                            named.push((self.digest.clone(), bytes));
                        }
                    });
                }
            }
            serializer.serialize_str(&self.digest)
        }
    }
}

/// A material read from its digest, named and not yet read; or, as an
/// answer shows it, from its value.
impl<'de, T: Default + Serialize + DeserializeOwned> Deserialize<'de> for Material<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Material<T>, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        match value {
            serde_json::Value::String(digest) if is_digest(&digest) => Ok(Material::named(digest)),
            value => serde_json::from_value(value)
                .map(Material::new)
                .map_err(serde::de::Error::custom),
        }
    }
}

/// A material as the core reads and writes it, whatever its value's type:
/// its digest, whether it was read, its bytes, and its value filled from
/// bytes (design 2).
pub trait MaterialSlot {
    fn slot_digest(&self) -> &str;
    fn slot_read(&self) -> bool;
    fn slot_bytes(&self) -> Vec<u8>;
    fn slot_fill(&mut self, bytes: &[u8]) -> Result<(), String>;
}

impl<T: Serialize + DeserializeOwned> MaterialSlot for Material<T> {
    fn slot_digest(&self) -> &str {
        self.digest()
    }

    fn slot_read(&self) -> bool {
        self.is_read()
    }

    fn slot_bytes(&self) -> Vec<u8> {
        self.bytes()
    }

    fn slot_fill(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.fill(bytes)
    }
}

/// What a launch fixed of a place that flume's store does not hold, one
/// material named by the place's record: the repository's folder, the
/// place's location, the kind with its stages' prompts and where it came
/// from, the binding, the brief, the launch's settings by stage and for
/// every stage, the repository's settings for the kind and for every
/// kind, and the kind a base place's fixes run as (design 1, 2; 8, 21).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Materials {
    pub repository: String,
    pub location: String,
    pub kind: Kind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind_from: Option<KindFrom>,
    pub binding: Binding,
    pub brief: Option<String>,
    pub settings: BTreeMap<String, Settings>,
    #[serde(default)]
    pub every_stage: Settings,
    #[serde(default)]
    pub repository_settings: KindSettings,
    #[serde(default)]
    pub repository_agents: Settings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixes_as: Option<FixKind>,
}
