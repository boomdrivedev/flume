//! The seal of one relay of an agent's terminal between a member's browser
//! and this computer, as version 10 of the socket of flume host names it,
//! and no scheme of flume's own
//! (a-launchs-terminal-is-relayed-encrypted-end-to-end). The two agree on a
//! secret by ECDH on P-256; HKDF-SHA-256 takes it, with the SHA-256 of the
//! offer's signed context as its salt, and gives a key for each way; and
//! AES-256-GCM seals each line, its nonce the line's number. The primitives
//! are RustCrypto's `p256`, whose key agreement holds the HKDF, `sha2` and
//! `aes-gcm`, each MIT OR Apache-2.0.
//!
//! Nothing here writes a key, a secret or a line anywhere, and no type that
//! holds one has a `Debug`.

use aes_gcm::aead::{Aead as _, KeyInit as _};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use p256::elliptic_curve::sec1::ToEncodedPoint as _;
use p256::{PublicKey, SecretKey};
use sha2::{Digest as _, Sha256};
use zeroize::Zeroizing;

/// The first words of an offer's signed context.
#[cfg(test)]
const CONTEXT: &str = "boomdrive.v1 terminal relay";

/// What HKDF expands the key of the computer's lines with.
const SCREEN: &[u8] = b"boomdrive.v1 terminal relay screen";

/// What HKDF expands the key of the page's lines with.
const KEYS: &[u8] = b"boomdrive.v1 terminal relay keys";

/// The bytes of a P-256 point as the form carries it, uncompressed.
pub type Point = [u8; 65];

/// `bytes` in base64url with no padding, as the form writes bytes.
pub fn written(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

/// The `N` bytes that `text` writes in base64url with no padding, none
/// where it writes others.
pub fn read<const N: usize>(text: &str) -> Option<[u8; N]> {
    URL_SAFE_NO_PAD.decode(text).ok()?.try_into().ok()
}

/// What an offer of a relay says, which the computer's key signs: what the
/// page asked, the computer's key of this relay, and when the relay ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub origin: String,
    pub relay: String,
    pub drive: String,
    pub place: String,
    pub member: String,
    /// The browser's public key.
    pub key: Point,
    /// The page's 16 random bytes.
    pub nonce: [u8; 16],
    /// The computer's public key of this relay.
    pub computers: Point,
    /// When the relay ends at the latest, as the form writes a time.
    pub ends_at: String,
}

/// The signed bytes as a browser forms them, for a test that stands in for
/// one. The computer's own come of what signs the offer
/// ([`super::SignsOffers`]).
#[cfg(test)]
impl Offer {
    /// The bytes that the computer whose Ed25519 public key is `host` signs
    /// for this offer: each part after a NUL, in the form's order.
    pub fn context(&self, host: &[u8; 32]) -> Vec<u8> {
        let mut context = CONTEXT.as_bytes().to_vec();
        let parts: [&[u8]; 10] = [
            self.origin.as_bytes(),
            self.relay.as_bytes(),
            self.drive.as_bytes(),
            self.place.as_bytes(),
            self.member.as_bytes(),
            &self.key,
            &self.nonce,
            host,
            &self.computers,
            self.ends_at.as_bytes(),
        ];
        for part in parts {
            context.push(0);
            context.extend_from_slice(part);
        }
        context
    }
}

/// The computer's key of one relay, made for it and dropped with it.
pub struct RelayKey(SecretKey);

impl RelayKey {
    /// A key of the system's random bytes.
    pub fn make() -> Result<RelayKey, String> {
        let mut bytes = Zeroizing::new([0u8; 32]);
        loop {
            getrandom::fill(bytes.as_mut())
                .map_err(|error| format!("the system gave no random bytes: {error}"))?;
            // Bytes that are no scalar of the curve, one in some 2^32, are
            // drawn again.
            if let Ok(key) = RelayKey::of(&bytes) {
                return Ok(key);
            }
        }
    }

    /// The key whose scalar is `bytes`.
    fn of(bytes: &[u8; 32]) -> Result<RelayKey, String> {
        SecretKey::from_slice(bytes)
            .map(RelayKey)
            .map_err(|_| "the bytes are no scalar of P-256".into())
    }

    /// Its public half.
    pub fn public(&self) -> Point {
        let mut point = [0u8; 65];
        point.copy_from_slice(self.0.public_key().to_encoded_point(false).as_bytes());
        point
    }

    /// The two ways of the relay with the browser whose public key is
    /// `browser`, under the offer whose signed bytes are `context`; none
    /// where `browser` is no point of the curve. The key is spent.
    pub fn agree(self, browser: &Point, context: &[u8]) -> Option<(Sealing, Opening)> {
        let browser = PublicKey::from_sec1_bytes(browser).ok()?;
        let shared = p256::ecdh::diffie_hellman(self.0.to_nonzero_scalar(), browser.as_affine());
        let salt = Sha256::digest(context);
        let derived = shared.extract::<Sha256>(Some(salt.as_slice()));
        let cipher = |info: &[u8]| -> Option<Aes256Gcm> {
            let mut key = Zeroizing::new([0u8; 32]);
            derived.expand(info, key.as_mut()).ok()?;
            Aes256Gcm::new_from_slice(key.as_ref()).ok()
        };
        Some((
            Sealing(Way::of(cipher(SCREEN)?)),
            Opening(Way::of(cipher(KEYS)?)),
        ))
    }
}

/// One way of a relay: its cipher and the number of its next line. No
/// number serves twice, so no nonce does.
struct Way {
    cipher: Aes256Gcm,
    next: u64,
}

impl Way {
    fn of(cipher: Aes256Gcm) -> Way {
        Way { cipher, next: 0 }
    }

    /// The nonce of the line `number`: 4 zero bytes, then the number as 8
    /// bytes, its highest first.
    fn nonce(number: u64) -> [u8; 12] {
        let mut nonce = [0u8; 12];
        nonce[4..].copy_from_slice(&number.to_be_bytes());
        nonce
    }
}

/// The computer's lines to the page, sealed in order.
pub struct Sealing(Way);

impl Sealing {
    /// `line` sealed under the next number: the number and the sealed line
    /// as the form writes it; none where it is not sealed, which no line of
    /// a relay's length meets.
    pub fn seal(&mut self, line: &[u8]) -> Option<(u64, String)> {
        let number = self.0.next;
        let sealed = self
            .0
            .cipher
            .encrypt(Nonce::from_slice(&Way::nonce(number)), line)
            .ok()?;
        self.0.next += 1;
        Some((number, written(&sealed)))
    }

    /// The number of the next line.
    pub fn next(&self) -> u64 {
        self.0.next
    }
}

/// The page's lines to the computer, opened in order.
pub struct Opening(Way);

impl Opening {
    /// The line that `sealed` holds under `number`; none where the number is
    /// not the next or the seal does not hold, after which nothing of the
    /// relay goes on.
    pub fn open(&mut self, number: i64, sealed: &str) -> Option<Zeroizing<Vec<u8>>> {
        let number = u64::try_from(number)
            .ok()
            .filter(|number| *number == self.0.next)?;
        let sealed = URL_SAFE_NO_PAD.decode(sealed).ok()?;
        let line = self
            .0
            .cipher
            .decrypt(Nonce::from_slice(&Way::nonce(number)), sealed.as_slice())
            .ok()?;
        self.0.next += 1;
        Some(Zeroizing::new(line))
    }
}

/// The page's halves, for a test that stands in for it: what the computer
/// seals the page opens, and the other way about.
#[cfg(test)]
impl Sealing {
    pub(super) fn turned(self) -> Opening {
        Opening(self.0)
    }
}

#[cfg(test)]
impl Opening {
    pub(super) fn turned(self) -> Sealing {
        Sealing(self.0)
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use ed25519_dalek::{Signature, VerifyingKey};
    use serde_json::Value;

    /// One whole relay of version 10, made once by the cloud's own tests
    /// with WebCrypto. Every private key in it was made for that file and
    /// signs nothing else.
    pub(in crate::host::relays) fn vector() -> Value {
        serde_json::from_str(include_str!("relay-vector.json")).expect("the vector's JSON")
    }

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("hex"))
            .collect()
    }

    fn text<'a>(value: &'a Value, at: &str) -> &'a str {
        value
            .pointer(at)
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("no text at {at}"))
    }

    pub(in crate::host::relays) fn offer(vector: &Value) -> Offer {
        let asked = |part: &str| text(vector, &format!("/asked/{part}")).to_string();
        Offer {
            origin: text(vector, "/origin").into(),
            relay: asked("relay"),
            drive: asked("drive"),
            place: asked("place"),
            member: asked("member"),
            key: read(&asked("key")).expect("the browser's key"),
            nonce: read(&asked("nonce")).expect("the nonce"),
            computers: read(text(vector, "/offered/key")).expect("the relay's key"),
            ends_at: text(vector, "/offered/ends_at").into(),
        }
    }

    /// The vector's two ways as the computer holds them.
    fn computers(vector: &Value) -> (Sealing, Opening) {
        let key = RelayKey::of(&read(text(vector, "/private/relay")).unwrap()).unwrap();
        let offer = offer(vector);
        assert_eq!(key.public(), offer.computers);
        let host = read(text(vector, "/hostKey")).unwrap();
        key.agree(&offer.key, &offer.context(&host))
            .expect("the browser's key is a point")
    }

    /// The offer's signed bytes are the vector's, and its signature is by
    /// the computer's key over them.
    #[test]
    fn an_offers_context_is_the_vectors() {
        let vector = vector();
        let host: [u8; 32] = read(text(&vector, "/hostKey")).unwrap();
        let context = offer(&vector).context(&host);
        assert_eq!(context, hex(text(&vector, "/offerContext")));
        let signature: [u8; 64] = read(text(&vector, "/offered/signature")).unwrap();
        VerifyingKey::from_bytes(&host)
            .unwrap()
            .verify_strict(&context, &Signature::from_bytes(&signature))
            .expect("the vector's signature");
    }

    /// Each line of the vector's screens seals to the vector's bytes, and
    /// each of its keys opens to the vector's line.
    #[test]
    fn each_line_of_the_vector_seals_and_opens() {
        let vector = vector();
        let (mut sealing, mut opening) = computers(&vector);
        for (at, screen) in vector["screens"].as_array().unwrap().iter().enumerate() {
            let (number, sealed) = sealing.seal(text(screen, "/line").as_bytes()).unwrap();
            assert_eq!(number, at as u64);
            assert_eq!(sealed, text(screen, "/sealed"));
        }
        for keys in vector["keys"].as_array().unwrap() {
            let line = opening
                .open(keys["number"].as_i64().unwrap(), text(keys, "/sealed"))
                .expect("the line opens");
            assert_eq!(line.as_slice(), text(keys, "/line").as_bytes());
        }
    }

    /// A line opens only under the next number, once, and unchanged; and
    /// the computer's own lines do not open as the page's.
    #[test]
    fn a_line_out_of_its_turn_or_changed_does_not_open() {
        let vector = vector();
        let first = text(&vector, "/keys/0/sealed");
        let second = text(&vector, "/keys/1/sealed");
        for (case, number, sealed) in [
            ("a number past the next", 1, second.to_string()),
            (
                "the first number with the second line",
                0,
                second.to_string(),
            ),
            ("a number below 0", -1, first.to_string()),
            ("a changed line", 0, format!("A{}", &first[1..])),
            ("no line", 0, String::new()),
            (
                "a line of the computer's",
                0,
                text(&vector, "/screens/0/sealed").into(),
            ),
        ] {
            let (_, mut opening) = computers(&vector);
            assert!(opening.open(number, &sealed).is_none(), "{case} opened");
        }
        let (_, mut opening) = computers(&vector);
        assert!(opening.open(0, first).is_some());
        assert!(opening.open(0, first).is_none(), "a line opened twice");
    }

    /// Two keys made apart agree on nothing alike, and bytes that are no
    /// point of the curve agree on nothing.
    #[test]
    fn each_relay_has_a_key_of_its_own() {
        let (one, two) = (RelayKey::make().unwrap(), RelayKey::make().unwrap());
        assert_ne!(one.public(), two.public());
        let browser = offer(&vector()).key;
        let (mut one, _) = one.agree(&browser, b"context").unwrap();
        let (mut two, _) = two.agree(&browser, b"context").unwrap();
        assert_ne!(one.seal(b"line"), two.seal(b"line"));
        let mut none = [0u8; 65];
        none[0] = 4;
        none[64] = 9;
        assert!(RelayKey::make().unwrap().agree(&none, b"context").is_none());
    }
}
