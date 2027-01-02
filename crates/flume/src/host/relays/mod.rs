//! The relays of agents' terminals to members' pages, over version 10 of
//! flume host's socket (a-launchs-terminal-is-relayed-encrypted-end-to-end,
//! a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing). A member's
//! page asks through the cloud; the computer checks the member itself
//! ([`member`]), offers a key of its own signed by the host's, and carries
//! the core's relay of the place's live agent sealed both ways ([`seal`],
//! [`link`]), so nobody between the page and this computer reads it. No
//! screen, no key pressed and no typed word stands in a store, a line of
//! flume host's, a trace or an error.
//!
//! A computer carries [`AT_ONCE`] relays at most, over every account. A
//! relay ends where its page leaves, its connection drops, the agent's
//! terminal goes, the touch's 8 hours pass, the member's key stops standing
//! in the computer's copy of the ledger or that copy can't be read, a line
//! does not open, or flume host stops. A connection that is gone unseen drops at the socket's ping
//! ([`super::socket::PING_EVERY`]), and its relays with it, each within a
//! second of it.

pub mod link;
pub mod member;
pub mod seal;

use super::socket::{line, Attached};
use crate::commands::Build;
use crate::resident::Say;
use flume_core::{Answer, RelayEnded, RelayStands};
use flume_host_socket::v10;
use flume_seams::PlaceId;
use link::{Line, Pace, PageLink};
use livestore_schema::Event as _;
use member::{Members, Unstanding};
use seal::{Offer, Opening, RelayKey, Sealing};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::sync::{mpsc, OwnedSemaphorePermit, Semaphore};
use tokio::time::{sleep, timeout};
use tokio_util::sync::{CancellationToken, DropGuard};
use weir_attach::Origin;
use weir_bounded::{Halt, TRY_FOR};
use weir_resident::tasks::{Clock, Tasks};

/// The most relays that a computer carries at once, over every account.
pub const AT_ONCE: usize = 8;

/// How long a member's touch is good for, in seconds: 8 hours.
pub const GOOD_FOR: i64 = 8 * 60 * 60;

/// How far ahead of this computer's clock a touch can be, in seconds.
pub const AHEAD: i64 = 5 * 60;

/// How often a relay's member is checked again in the ledger while it runs.
const CHECKED_EVERY: Duration = Duration::from_secs(60);

/// How long the check of a member takes at most, the opening of the
/// ledger's copy and the take of its head among it.
pub(crate) const CHECKED_WITHIN: Duration = Duration::from_secs(2 * TRY_FOR.as_secs());

/// The most lines of a page that wait for the terminal to take the ones
/// before. A page that sends more ends its relay.
const LINES: usize = 256;

/// The most frames of the relays of one connection that wait for its
/// socket.
const FRAMES: usize = 16;

/// The computer's clock, in seconds since the epoch. It is the system's own,
/// which goes on while the computer sleeps, so no touch outlives its time.
pub type Now = Arc<dyn Fn() -> i64 + Send + Sync>;

/// What a `v10.RelayAsked` asks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    pub relay: String,
    pub drive: String,
    pub place: String,
    pub member: String,
    pub key: String,
    pub nonce: String,
    pub touched_at: String,
    pub touch: String,
    pub wake: bool,
}

impl Asked {
    /// The ask of the message `asked`.
    pub fn of(asked: v10::RelayAsked) -> Asked {
        Asked {
            relay: asked.relay.0,
            drive: asked.drive,
            place: asked.place,
            member: asked.member,
            key: asked.key.0,
            nonce: asked.nonce,
            touched_at: asked.touched_at.0,
            touch: asked.touch,
            wake: asked.wake,
        }
    }
}

/// An offer signed by the host's Ed25519 key: the bytes that it signed, in
/// the form's order, whose digest salts the relay's keys, and its signature
/// over them.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Signed {
    context: Vec<u8>,
    signature: [u8; 64],
}

/// `offer` signed by weir with the key that the store of `attached` keeps
/// for its `host.toml`, or the store's words of why not. weir forms the
/// signed bytes from the offer's fields itself and gives the key's public
/// half, by which flume forms the same bytes for the salt
/// (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
/// The key is read anew for each offer, so a store that opens after it was
/// locked serves the next ask.
async fn signed(attached: &Attached, offer: &Offer) -> Result<Signed, String> {
    let given = weir_attach::relay_offer(
        &attached.labels,
        &attached.host_toml,
        attached.keys.as_ref(),
        &weir_attach::RelayOffer {
            origin: &offer.origin,
            relay: &offer.relay,
            drive: &offer.drive,
            place: &offer.place,
            member: &offer.member,
            browser_key: &offer.key,
            nonce: &offer.nonce,
            relay_key: &offer.computers,
            ends_at: &offer.ends_at,
        },
        &Halt::default(),
    )
    .await
    .map_err(|why| why.to_string())?;
    Ok(Signed {
        context: offer.context(given.key()),
        signature: *given.signature(),
    })
}

/// The computer's relays, shared by the sockets of every account.
#[derive(Clone)]
pub struct Relays {
    cores: Build,
    members: Arc<dyn Members>,
    now: Now,
    room: Arc<Semaphore>,
}

impl Relays {
    /// The relays of the places of the cores that `cores` builds, each
    /// member checked by `members`.
    pub fn new(cores: Build, members: Arc<dyn Members>) -> Relays {
        Relays {
            cores,
            members,
            now: Arc::new(|| {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |since| {
                        i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
                    })
            }),
            room: Arc::new(Semaphore::new(AT_ONCE)),
        }
    }

    /// The same relays by the clock `now`.
    pub fn with_now(self, now: Now) -> Relays {
        Relays { now, ..self }
    }
}

/// The frame of the computer's `v10.Terminals` on a connection that is open.
/// It says that the computer relays terminals, since the key that signs an
/// offer was read to sign that connection's own upgrade: a computer whose
/// key cannot be read holds no socket to say anything on.
pub(super) fn terminals_frame() -> String {
    relay_frame(v10::Terminals::NAME, &v10::Terminals { relays: true })
}

/// The frame of the message `args` of version 10, `name`, under a new id, as
/// its JSON.
pub(super) fn relay_frame<T: serde::Serialize>(name: &str, args: &T) -> String {
    serde_json::json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "name": name,
        "args": args,
    })
    .to_string()
}

/// Why the computer refuses an ask, each by its word in `v10.RelayRefused`,
/// whose list can grow. `permission` joins them once the role is checked
/// here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refused {
    Touch,
    Ledger,
    Place,
    Asleep,
    Wake,
    Ended,
    Terminal,
    Busy,
}

impl Refused {
    fn word(self) -> &'static str {
        match self {
            Refused::Touch => "touch",
            Refused::Ledger => "ledger",
            Refused::Place => "place",
            Refused::Asleep => "asleep",
            Refused::Wake => "wake",
            Refused::Ended => "ended",
            Refused::Terminal => "terminal",
            Refused::Busy => "busy",
        }
    }
}

impl From<Unstanding> for Refused {
    fn from(why: Unstanding) -> Refused {
        match why {
            Unstanding::Touch => Refused::Touch,
            Unstanding::Ledger(_) => Refused::Ledger,
        }
    }
}

/// Why the computer ends a relay, each by its word in `v10.RelayEnded`,
/// whose list can grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    Gone,
    Time,
    Permission,
    Ledger,
    Seal,
    Stopped,
}

impl End {
    fn word(self) -> &'static str {
        match self {
            End::Gone => "gone",
            End::Time => "time",
            End::Permission => "permission",
            End::Ledger => "ledger",
            End::Seal => "seal",
            End::Stopped => "stopped",
        }
    }
}

/// Why a relay ends whose member stood at its ask: their key stands no
/// more, or the computer can't tell, which says nothing of the key.
impl From<Unstanding> for End {
    fn from(why: Unstanding) -> End {
        match why {
            Unstanding::Touch => End::Permission,
            Unstanding::Ledger(_) => End::Ledger,
        }
    }
}

fn refused_frame(relay: &str, reason: Refused) -> String {
    relay_frame(
        v10::RelayRefused::NAME,
        &v10::RelayRefused {
            relay: v10::Relay(relay.into()),
            reason: reason.word().into(),
        },
    )
}

fn ended_frame(relay: &str, reason: End) -> String {
    relay_frame(
        v10::RelayEnded::NAME,
        &v10::RelayEnded {
            relay: v10::Relay(relay.into()),
            reason: reason.word().into(),
        },
    )
}

/// Why a relay is to end, given once, by whichever of the relay, its check
/// of its member and its connection finds it first.
#[derive(Clone, Default)]
pub(super) struct Verdict(Arc<OnceLock<End>>);

impl Verdict {
    /// Ends the relay for `reason`, where nothing has.
    fn give(&self, reason: End) {
        let _ = self.0.set(reason);
    }

    fn given(&self) -> bool {
        self.0.get().is_some()
    }

    fn reason(&self) -> Option<End> {
        self.0.get().copied()
    }
}

/// One relay as its connection holds it.
struct Held {
    lines: SyncSender<Line>,
    verdict: Verdict,
    task: tokio::task::JoinHandle<()>,
}

/// The relays of one connection of an account's socket, which all end where
/// it is dropped.
pub struct Desk {
    relays: Relays,
    attached: Attached,
    tasks: Tasks,
    say: Say,
    clock: Clock,
    /// The words about the ledger said on this connection.
    said: Arc<Mutex<BTreeSet<String>>>,
    frames: mpsc::Sender<String>,
    due: mpsc::Receiver<String>,
    held: BTreeMap<String, Held>,
    gone: CancellationToken,
    _ends: DropGuard,
}

impl Desk {
    /// The desk of a connection of the account `attached`, holding none.
    pub fn new(
        relays: &Relays,
        attached: &Attached,
        tasks: &Tasks,
        say: &Say,
        clock: &Clock,
    ) -> Desk {
        let (frames, due) = mpsc::channel(FRAMES);
        let gone = CancellationToken::new();
        Desk {
            relays: relays.clone(),
            attached: attached.clone(),
            tasks: tasks.clone(),
            say: say.clone(),
            clock: *clock,
            said: Arc::default(),
            frames,
            due,
            held: BTreeMap::new(),
            _ends: gone.clone().drop_guard(),
            gone,
        }
    }

    /// The next frame that a relay of the connection sends. A call that is
    /// dropped while it waits loses none.
    pub async fn next(&mut self) -> String {
        match self.due.recv().await {
            Some(frame) => frame,
            // The desk keeps a sender of its own, so the channel never ends.
            None => std::future::pending().await,
        }
    }

    /// Answers `asked` in a task of its own: an offer or a refusal, then
    /// the relay itself. An ask under the id of a relay that the connection
    /// holds is left, since the id was answered.
    pub fn asked(&mut self, asked: Asked) {
        self.held.retain(|_, held| !held.task.is_finished());
        if self.held.contains_key(&asked.relay) {
            return;
        }
        let relay = asked.relay.clone();
        let (lines, given) = sync_channel(LINES);
        let verdict = Verdict::default();
        let asking = Asking {
            relays: self.relays.clone(),
            attached: self.attached.clone(),
            tasks: self.tasks.clone(),
            say: self.say.clone(),
            clock: self.clock,
            said: self.said.clone(),
            frames: self.frames.clone(),
            verdict: verdict.clone(),
            asked,
        };
        let gone = self.gone.clone();
        let task = self.tasks.spawn(move |_| async move {
            tokio::select! {
                biased;
                () = gone.cancelled() => {}
                () = asking.answer(given) => {}
            }
        });
        self.held.insert(
            relay,
            Held {
                lines,
                verdict,
                task,
            },
        );
    }

    /// Hands the relay `relay` the page's line; a relay that the connection
    /// does not hold gets none. A page that sends lines faster than its
    /// terminal takes them ends its relay, so nothing it typed is dropped
    /// from between two lines.
    pub fn keys(&mut self, relay: &str, number: i64, sealed: String) {
        let Some(held) = self.held.get(relay) else {
            return;
        };
        if let Err(std::sync::mpsc::TrySendError::Full(_)) =
            held.lines.try_send(Line { number, sealed })
        {
            held.verdict.give(End::Gone);
        }
    }

    /// The page left the relay `relay`, which ends with nothing answered.
    pub fn left(&mut self, relay: &str) {
        if let Some(held) = self.held.remove(relay) {
            // The core's relay, where it runs, hears that its lines ended.
            held.task.abort();
        }
    }

    /// The frame of each relay's end, as flume host stops.
    pub fn stop(self) -> Vec<String> {
        self.held
            .iter()
            .filter(|(_, held)| !held.task.is_finished())
            .map(|(relay, _)| ended_frame(relay, End::Stopped))
            .collect()
    }
}

/// One ask as its task answers it.
struct Asking {
    relays: Relays,
    attached: Attached,
    tasks: Tasks,
    say: Say,
    clock: Clock,
    said: Arc<Mutex<BTreeSet<String>>>,
    frames: mpsc::Sender<String>,
    verdict: Verdict,
    asked: Asked,
}

/// A relay that every check let through.
struct Ready {
    place: PlaceId,
    /// Whether an agent of the place lives, whose terminal is relayed. Else
    /// what its starts were given is read alone.
    live: bool,
    ends_at: i64,
    offer: String,
    ways: (Sealing, Opening),
}

impl Asking {
    /// Says `words` once on the connection, with the time.
    fn once(&self, words: &str) {
        let mut said = self
            .said
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if said.insert(words.to_string()) {
            (self.say)(&line(&self.clock, words));
        }
    }

    /// Answers the ask and carries its relay to its end, its page's lines
    /// `lines`.
    async fn answer(self, lines: Receiver<Line>) {
        let relay = self.asked.relay.clone();
        let end = match self.relays.room.clone().try_acquire_owned() {
            Err(_) => Some(refused_frame(&relay, Refused::Busy)),
            Ok(room) => match self.ready().await {
                Err(reason) => Some(refused_frame(&relay, reason)),
                Ok(ready) => self.carry(ready, lines, room).await,
            },
        };
        if let Some(end) = end {
            let _ = self.frames.send(end).await;
        }
    }

    /// Whether the member of the ask stands now, by the computer's own copy
    /// of the ledger; else why not, a ledger that is not read said once.
    async fn stands(&self) -> Result<(), Unstanding> {
        let stands = timeout(
            CHECKED_WITHIN,
            self.relays.members.stand(&self.attached, &self.asked),
        )
        .await
        .unwrap_or_else(|_| {
            Err(Unstanding::Ledger(format!(
                "it did not answer within {} seconds",
                CHECKED_WITHIN.as_secs()
            )))
        });
        // The role is checked here, `owner` or `operator` on the ask's
        // drive, once weir-ledger reads roles, and anything else is refused
        // as `permission`. Until then the cloud's own check of the role
        // stands alone (a-launchs-terminal-opens-only-by-its-own-permission).
        if let Err(Unstanding::Ledger(why)) = &stands {
            self.once(&format!(
                "the ledger of the account {} is not read, so no terminal is relayed: {why}",
                self.attached.account
            ));
        }
        stands
    }

    /// How the ask's place stands, read by a core.
    async fn place(&self) -> Result<RelayStands, Refused> {
        let cores = self.relays.cores.clone();
        let (drive, place) = (self.asked.drive.clone(), self.asked.place.clone());
        crate::resident::core(&self.tasks, move || {
            cores().map(|core| core.relay_stands(&drive, &place))
        })
        .await
        .and_then(|stands| stands)
        .map_err(|_| Refused::Place)
    }

    /// The place, and whether an agent of it lives, woken first where it
    /// sleeps and the ask says so, with none of the member's words. A
    /// question that it waits on stays open
    /// (a-resume-goes-on-with-the-hibernating-stages-own-session,
    /// words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
    async fn live(&self) -> Result<(PlaceId, bool), Refused> {
        let asleep = match self.place().await? {
            RelayStands::Live(place) => return Ok((place, true)),
            RelayStands::NoPlace => return Err(Refused::Place),
            RelayStands::Ended(place) => return Ok((place, false)),
            RelayStands::Asleep(_) if !self.asked.wake => return Err(Refused::Asleep),
            RelayStands::Asleep(place) => place,
        };
        let cores = self.relays.cores.clone();
        let woken = crate::resident::core(&self.tasks, move || {
            cores().map(|core| core.resume(&asleep))
        })
        .await
        .and_then(|woken| woken);
        if !matches!(woken, Ok(ref answer) if answer.exit() == 0) {
            return Err(Refused::Wake);
        }
        // A session that waits for room has not woken yet.
        match self.place().await? {
            RelayStands::Live(place) => Ok((place, true)),
            _ => Err(Refused::Wake),
        }
    }

    /// The cloud's origin, where the account's `host.toml` names the ask's
    /// drive.
    async fn origin(&self) -> Result<Origin, Refused> {
        let path = self.attached.host_toml.clone();
        let drive = self.asked.drive.clone();
        crate::resident::core(&self.tasks, move || {
            weir_attach::read_attachment(&path)
                .ok()
                .flatten()
                .filter(|attachment| attachment.drives.iter().any(|named| named.id == drive))
                .map(|attachment| attachment.cloud_origin)
        })
        .await
        .ok()
        .flatten()
        .ok_or(Refused::Place)
    }

    /// Each check of the ask, the member's before any word of the place,
    /// and the offer signed. It is signed before the place is read, so a
    /// store that gives no key wakes no agent.
    async fn ready(&self) -> Result<Ready, Refused> {
        let asked = &self.asked;
        let ends_at =
            member::good_until(&asked.touched_at, (self.relays.now)()).ok_or(Refused::Touch)?;
        let origin = self.origin().await?;
        self.stands().await?;
        let unmade = |why: String| {
            self.once(&format!(
                "the relay of a terminal of the account {} is not offered: {why}",
                self.attached.account
            ));
            Refused::Terminal
        };
        let key = RelayKey::make().map_err(unmade)?;
        let offer = Offer {
            origin,
            relay: asked.relay.clone(),
            drive: asked.drive.clone(),
            place: asked.place.clone(),
            member: asked.member.clone(),
            key: seal::read(&asked.key).ok_or(Refused::Touch)?,
            nonce: seal::read(&asked.nonce).ok_or(Refused::Touch)?,
            computers: key.public(),
            ends_at: written_time(ends_at),
        };
        let signed = signed(&self.attached, &offer).await.map_err(unmade)?;
        let ways = key
            .agree(&offer.key, &signed.context)
            .ok_or(Refused::Touch)?;
        let (place, live) = self.live().await?;
        Ok(Ready {
            place,
            live,
            ends_at,
            offer: relay_frame(
                v10::RelayOffered::NAME,
                &v10::RelayOffered {
                    relay: v10::Relay(offer.relay.clone()),
                    key: v10::AgreementKey(seal::written(&offer.computers)),
                    ends_at: v10::Time(offer.ends_at.clone()),
                    signature: seal::written(&signed.signature),
                },
            ),
            ways,
        })
    }

    /// Carries the relay through the core until it ends, its member checked
    /// again every [`CHECKED_EVERY`]; the frame that says its end, none
    /// where its page left. Its `room` is kept until the core's relay ends,
    /// whether or not anything still waits for it.
    async fn carry(
        &self,
        ready: Ready,
        lines: Receiver<Line>,
        room: OwnedSemaphorePermit,
    ) -> Option<String> {
        let relay = &self.asked.relay;
        let (sealing, opening) = ready.ways;
        let mut link = PageLink {
            relay: relay.clone(),
            offer: Some(ready.offer),
            frames: self.frames.clone(),
            lines,
            sealing,
            opening,
            now: self.relays.now.clone(),
            ends_at: ready.ends_at,
            verdict: self.verdict.clone(),
            pace: Pace::default(),
        };
        let cores = self.relays.cores.clone();
        let relaying = crate::resident::core(&self.tasks, move || {
            let _room = room;
            // What ended it, none where the core refused it.
            let ended = cores().map(|core| {
                if !ready.live {
                    core.relay_ended(&ready.place, &mut link);
                    return Some(RelayEnded::Caller);
                }
                match core.relay(&ready.place, &mut link) {
                    Answer::Relayed { ended, .. } => Some(ended),
                    _ => None,
                }
            });
            (ended.ok().flatten(), link.offer.is_none())
        });
        let standing = async {
            loop {
                sleep(CHECKED_EVERY).await;
                if let Err(why) = self.stands().await {
                    self.verdict.give(why.into());
                    return std::future::pending().await;
                }
            }
        };
        let ran = tokio::select! {
            ran = relaying => ran,
            () = standing => return None,
        };
        let (ended, offered) = ran.unwrap_or((None, true));
        if !offered {
            // A terminal that went before its first read has ended.
            let reason = match ended {
                Some(_) => Refused::Ended,
                None => Refused::Terminal,
            };
            return Some(refused_frame(relay, reason));
        }
        let reason = match (self.verdict.reason(), ended) {
            (Some(reason), _) => reason,
            (None, Some(RelayEnded::Caller)) => return None,
            (None, _) => End::Gone,
        };
        Some(ended_frame(relay, reason))
    }
}

/// The time `at`, in seconds since the epoch, as the form writes one.
fn written_time(at: i64) -> String {
    chrono::DateTime::from_timestamp(at, 0)
        .map(|at| at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
