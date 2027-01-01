//! How this computer knows the member who asks a relay: by a touch of their
//! key, which it checks itself, by a key that stands for them in its own
//! copy of the account's ledger, read by weir's one reader
//! (weir-reads-the-hosts-copy-of-the-ledger-for-every-tool). It believes no
//! key that the cloud alone names, so the cloud can't type into a terminal,
//! whoever it says is asking.
//!
//! One limit is the ledger's own: the cloud writes the entry of a member's
//! first key at their first sign-in, and no other member signs it. So a
//! cloud that lies can add a member of its own with a key of its own. Only
//! the check of the role, once weir's reader answers one, holds that off.
//!
//! The ledger has one form, its newest. A copy that holds an entry of an
//! older one is not read
//! (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).

use super::{Asked, AHEAD, GOOD_FOR};
use crate::host::socket::Attached;
use futures::future::BoxFuture;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;
use weir_attach::HeadWords;
use weir_ledger::{At, Ledger, Principal, StandingKey, Words};
use weir_resident::health::SyncHealth;
use weir_resident::ledger_head::HeadError;
use weir_resident::store::{Build, Folders, OpenStore, Opening};
use weir_resident::sync::AttachedTokens;
use weir_resident::tasks::Tasks;
use weir_sign::Touch;

/// The domain and the word of the cloud's heads, by which weir finds the
/// key that signs them.
const HEADS: (&str, &str) = ("boomdrive.dev", "boomdrive");

/// The namespace of the touch's signature.
pub(super) const NAMESPACE: &str = "boomdrive";

/// How long a take of the ledger's newest head waits for the copy to hold
/// it.
const WITHIN: Duration = Duration::from_secs(10);

/// Why a member's ask does not stand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unstanding {
    /// No key that stands for the member made the touch.
    Touch,
    /// The computer cannot read its copy of the ledger, with why.
    Ledger(String),
}

/// Whether the member of an ask stands: the computer's copy of the ledger,
/// or a test's stand-in.
pub trait Members: Send + Sync {
    /// Whether the touch of `asked` is by a key that stands now for its
    /// member in the ledger of the account `attached`.
    fn stand<'a>(
        &'a self,
        attached: &'a Attached,
        asked: &'a Asked,
    ) -> BoxFuture<'a, Result<(), Unstanding>>;
}

/// The bytes that a member's key signs for `asked` in the account whose
/// ledger's domain is `domain`.
pub(super) fn message(domain: &str, asked: &Asked) -> String {
    [
        "boomdrive/1",
        "terminal-opened",
        domain,
        &asked.drive,
        &asked.member,
        &asked.key,
        &asked.touched_at,
    ]
    .map(|line| format!("{line}\n"))
    .concat()
}

/// Whether one of `keys` made the touch of `asked`, with its person
/// present, in the account whose ledger's domain is `domain`.
pub(super) fn touched(domain: &str, keys: &[StandingKey], asked: &Asked) -> bool {
    let message = message(domain, asked);
    keys.iter().any(|standing| {
        matches!(
            weir_sign::verify(NAMESPACE, &standing.key, message.as_bytes(), &asked.touch),
            Ok(Touch::Yes)
        )
    })
}

/// When the touch made at `touched_at` ends, in seconds since the epoch;
/// none where it is no time, is more than [`AHEAD`] ahead of `now`, or has
/// ended.
pub(super) fn good_until(touched_at: &str, now: i64) -> Option<i64> {
    let touched = chrono::DateTime::parse_from_rfc3339(touched_at)
        .ok()?
        .timestamp();
    let ends = touched + GOOD_FOR;
    (touched <= now + AHEAD && now < ends).then_some(ends)
}

/// The computer's own copies of its accounts' ledgers, each opened at the
/// account's first ask and kept, in flume's state folder.
pub struct Ledgers {
    folders: Folders,
    tasks: Tasks,
    copies: tokio::sync::Mutex<BTreeMap<String, Arc<Copy>>>,
}

/// The open copy of one account's ledger. One take and its read run at a
/// time.
pub(super) struct Copy {
    store: OpenStore,
    words: Words,
    taking: tokio::sync::Mutex<()>,
}

impl Ledgers {
    /// The copies in `folders`, whose ends run on `tasks`.
    pub fn of(folders: Folders, tasks: Tasks) -> Ledgers {
        Ledgers {
            folders,
            tasks,
            copies: tokio::sync::Mutex::default(),
        }
    }

    /// The keys that stand now for each of `members` in the ledger of the
    /// account `attached`, read anew once for all of them; or why it cannot
    /// be read.
    pub(crate) async fn standing(
        &self,
        attached: &Attached,
        members: BTreeSet<String>,
    ) -> Result<BTreeMap<String, Vec<StandingKey>>, String> {
        self.copy(attached).await?.standing(members).await
    }

    /// The copy of the ledger of the account `attached`, opened where it is
    /// not open yet.
    async fn copy(&self, attached: &Attached) -> Result<Arc<Copy>, String> {
        let mut copies = self.copies.lock().await;
        if let Some(copy) = copies.get(&attached.account) {
            return Ok(copy.clone());
        }
        let heads = HeadWords::new(HEADS.0, HEADS.1).map_err(|error| error.to_string())?;
        let mut opening = weir_ledger::opening(
            &self.folders,
            &attached.account,
            Build::new(crate::version::REVISION, crate::version::BUILD),
        );
        opening.attached = Some(weir_resident::sync::Attached {
            host_toml: attached.host_toml.clone(),
            tokens: Arc::new(AttachedTokens::new(
                &attached.host_toml,
                attached.keys.clone(),
                attached.labels.clone(),
            )),
        });
        let words = Words::new(heads, attached.labels.clone());
        let copy = Arc::new(Copy::open(opening, words, &self.tasks).await?);
        copies.insert(attached.account.clone(), copy.clone());
        Ok(copy)
    }
}

impl Copy {
    /// The copy that `opening` opens, its heads and calls in `words`, whose
    /// end runs on `tasks`.
    pub(super) async fn open(
        opening: Opening,
        words: Words,
        tasks: &Tasks,
    ) -> Result<Copy, String> {
        let store =
            weir_resident::store::open(opening, tasks.tracker(), tasks.token().child_token())
                .await
                .map_err(|error| error.to_string())?;
        Ok(Copy {
            store,
            words,
            taking: tokio::sync::Mutex::default(),
        })
    }

    /// Whether the touch of `asked` is by a key that stands for its member
    /// in the ledger, read anew.
    pub(super) async fn stand(&self, asked: &Asked) -> Result<(), Unstanding> {
        let ledger = self.read().await.map_err(Unstanding::Ledger)?;
        stands_in(&ledger, asked)
    }

    /// The keys that stand for each of `members` in the ledger, read anew.
    pub(super) async fn standing(
        &self,
        members: BTreeSet<String>,
    ) -> Result<BTreeMap<String, Vec<StandingKey>>, String> {
        let ledger = self.read().await?;
        members
            .into_iter()
            .map(|member| Ok((member.clone(), standing_in(&ledger, &member)?)))
            .collect()
    }

    /// The ledger under the newest head that the copy took. A take that
    /// does not reach the cloud leaves the last head in use; a head that
    /// weir refused, now or before, leaves the ledger unread.
    async fn read(&self) -> Result<Ledger, String> {
        let _one = self.taking.lock().await;
        match self.store.take_ledger_head(self.words.head(), WITHIN).await {
            Ok(_)
            | Err(HeadError::Call(_) | HeadError::AtLimit { .. } | HeadError::Behind { .. }) => {}
            Err(refused) => return Err(refused.to_string()),
        }
        if let SyncHealth::Cloud(cloud) = self.store.health() {
            if let Some(refusal) = cloud.head_refusal {
                return Err(refusal.to_string());
            }
        }
        Ledger::read(&self.store, &self.words).map_err(|unread| unread.to_string())
    }
}

/// Whether the touch of `asked` is by a key that stands for its member at
/// the head of `ledger`.
fn stands_in(ledger: &Ledger, asked: &Asked) -> Result<(), Unstanding> {
    let Some(domain) = ledger.domain() else {
        return Err(Unstanding::Ledger("the ledger holds no entry".into()));
    };
    let keys = standing_in(ledger, &asked.member).map_err(Unstanding::Ledger)?;
    if touched(domain, &keys, asked) {
        Ok(())
    } else {
        Err(Unstanding::Touch)
    }
}

/// The keys that stand for `member` at the head of `ledger`, or why it cannot
/// say.
fn standing_in(ledger: &Ledger, member: &str) -> Result<Vec<StandingKey>, String> {
    let answer = ledger
        .keys(&Principal::Member(member.to_string()), At::Head)
        .map_err(|behind| behind.to_string())?;
    // An event that this reader does not know can be the end of the key.
    match answer.stale {
        Some(stop) => Err(stop.to_string()),
        None => Ok(answer.value),
    }
}

impl Members for Ledgers {
    fn stand<'a>(
        &'a self,
        attached: &'a Attached,
        asked: &'a Asked,
    ) -> BoxFuture<'a, Result<(), Unstanding>> {
        Box::pin(async move {
            let copy = self.copy(attached).await.map_err(Unstanding::Ledger)?;
            copy.stand(asked).await
        })
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::seal::tests::vector;
    use super::*;
    use weir_sign::soft::{Made, SoftKey};

    const DOMAIN: &str = "sha256:a92e142112e5e189df790658e9a7094512b766a041e65d465a47225b52b6c42b";

    /// The ask of the vector.
    pub(in crate::host::relays) fn asked() -> Asked {
        let read = serde_json::from_value(vector()["asked"].clone()).expect("the vector's ask");
        Asked::of(read)
    }

    fn standing(key: &SoftKey) -> StandingKey {
        StandingKey {
            key: key.public_key(),
            registered: 1,
            credential: None,
            forbidden: false,
        }
    }

    /// `asked` touched by `key` in `namespace`.
    fn touched_by(key: &SoftKey, namespace: &str) -> Asked {
        let mut asked = asked();
        asked.touch = key.sign(namespace, message(DOMAIN, &asked).as_bytes());
        asked
    }

    /// The bytes that a member signs are the vector's.
    #[test]
    fn a_touchs_message_is_the_vectors() {
        let vector = vector();
        assert_eq!(vector["domain"], DOMAIN);
        assert_eq!(message(DOMAIN, &asked()), vector["touchMessage"]);
    }

    /// A touch by a key that stands for the member serves, a passkey's
    /// among them; a plain key's, which shows no person present, another
    /// key's, another namespace's and one for another ask do not.
    #[test]
    fn a_touch_serves_only_by_a_standing_key_for_its_own_ask() {
        for made in [Made::EcdsaSk, Made::Passkey] {
            let key = SoftKey::new(made, 1);
            let other = SoftKey::new(made, 2);
            let asked = touched_by(&key, NAMESPACE);
            assert!(touched(DOMAIN, &[standing(&other), standing(&key)], &asked));
            assert!(!touched(DOMAIN, &[standing(&other)], &asked));
            assert!(!touched(DOMAIN, &[], &asked), "no key stands");
            assert!(!touched("sha256:00", &[standing(&key)], &asked));
            for change in [
                |asked: &mut Asked| asked.drive.push('0'),
                |asked: &mut Asked| asked.member.push('0'),
                |asked: &mut Asked| asked.key.push('0'),
                |asked: &mut Asked| asked.touched_at = "2026-12-28T20:15:01Z".into(),
            ] {
                let mut changed = asked.clone();
                change(&mut changed);
                assert!(!touched(DOMAIN, &[standing(&key)], &changed));
            }
            let elsewhere = touched_by(&key, "timber-key");
            assert!(!touched(DOMAIN, &[standing(&key)], &elsewhere));
        }
        let plain = SoftKey::new(Made::Plain, 1);
        let asked = touched_by(&plain, NAMESPACE);
        assert!(!touched(DOMAIN, &[standing(&plain)], &asked));
    }

    /// A touch is good for 8 hours, and for a clock 5 minutes behind the
    /// browser's.
    #[test]
    fn a_touch_is_good_for_eight_hours() {
        let at = "2026-12-28T20:15:00Z";
        let touched = chrono::DateTime::parse_from_rfc3339(at)
            .unwrap()
            .timestamp();
        let ends = touched + 8 * 60 * 60;
        for (now, good) in [
            (touched - 301, false),
            (touched - 300, true),
            (touched, true),
            (ends - 1, true),
            (ends, false),
        ] {
            assert_eq!(good_until(at, now), good.then_some(ends), "at {now}");
        }
        assert_eq!(good_until("2026-02-30T20:15:00Z", touched), None);
    }
}
