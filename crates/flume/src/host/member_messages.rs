//! How this computer knows that a member sent the message that flume's store
//! holds, `v10.MemberMessageSent`, whose agent works from it: by the whole
//! statement that the member signed, made again from the event, and by a key
//! that stands for them in the computer's own copy of the account's ledger,
//! read by the reader that a relay uses ([`super::relays::member`]). It
//! believes no message that the cloud alone gives.
//!
//! A plain key signs where the account's setting takes one
//! (every-tool-takes-a-passkey-and-both-security-key-types,
//! an-accounts-ledger-forbids-a-persons-plain-ssh-key-until-an-owner-allows-it).

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use flume_core::Signature;
use flume_seams::MemberMessageFacts;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use weir_ledger::StandingKey;

/// The namespace of the signature.
const NAMESPACE: &str = "timber-claim";

/// The payload type of an in-toto statement.
const PAYLOAD: &str = "application/vnd.in-toto+json";

/// How many characters a line of an armored SSH signature holds.
const LINE: usize = 70;

/// `value` as RFC 8785 writes it. serde_json writes strings as the RFC does,
/// and each object here gives its keys in the RFC's order and holds no number.
fn canonical(value: &impl serde::Serialize) -> Vec<u8> {
    serde_json::to_vec(value).expect("a statement of strings is JSON")
}

#[derive(serde::Serialize)]
struct Said<'a> {
    signal: &'a str,
    words: &'a str,
}

#[derive(serde::Serialize)]
struct Content<'a> {
    said: Vec<Said<'a>>,
    words: &'a str,
}

#[derive(serde::Serialize)]
struct Statement<'a> {
    _type: &'a str,
    predicate: Predicate<'a>,
    #[serde(rename = "predicateType")]
    predicate_type: &'a str,
    subject: [Subject<'a>; 1],
}

#[derive(serde::Serialize)]
struct Predicate<'a> {
    body: Body<'a>,
}

#[derive(serde::Serialize)]
struct Body<'a> {
    drive: &'a str,
    launch: &'a str,
    message: &'a str,
}

#[derive(serde::Serialize)]
struct Subject<'a> {
    digest: Digests,
    name: &'a str,
}

#[derive(serde::Serialize)]
struct Digests {
    sha256: String,
}

/// The bytes of the statement that a member signs for `sent` on the drive
/// `drive`: its one subject the message, by its id and the digest of its
/// words, its body the drive, the launch and the message.
fn statement(drive: &str, sent: &MemberMessageFacts) -> Vec<u8> {
    let said = sent.said.iter().map(|said| Said {
        signal: &said.signal,
        words: &said.words,
    });
    let content = canonical(&Content {
        said: said.collect(),
        words: &sent.words,
    });
    let digest = Sha256::digest(&content);
    canonical(&Statement {
        _type: "https://in-toto.io/Statement/v1",
        predicate: Predicate {
            body: Body {
                drive,
                launch: &sent.launch,
                message: &sent.id,
            },
        },
        predicate_type: "https://boomdrive.dev/claim/message/v1",
        subject: [Subject {
            digest: Digests {
                sha256: digest.iter().map(|byte| format!("{byte:02x}")).collect(),
            },
            name: &sent.id,
        }],
    })
}

/// DSSE's encoding of `statement`, the bytes that the key signs.
fn encoded(statement: &[u8]) -> Vec<u8> {
    let head = format!("DSSEv1 {} {PAYLOAD} {} ", PAYLOAD.len(), statement.len());
    [head.as_bytes(), statement].concat()
}

/// The signature `blob`, in standard base64, in the armor that weir reads.
fn armored(blob: &str) -> String {
    let lines: Vec<&str> = blob
        .as_bytes()
        .chunks(LINE)
        .filter_map(|line| std::str::from_utf8(line).ok())
        .collect();
    format!(
        "-----BEGIN SSH SIGNATURE-----\n{}\n-----END SSH SIGNATURE-----\n",
        lines.join("\n")
    )
}

/// Whether one of `keys`, the member's that stand, signed `sent` whole, as it
/// stands on the drive `drive`; else why not.
fn signed(drive: &str, keys: &[StandingKey], sent: &MemberMessageFacts) -> Result<(), String> {
    let statement = statement(drive, sent);
    let given = sent
        .signed
        .as_ref()
        .filter(|given| given.payload_type == PAYLOAD)
        .filter(|given| STANDARD.decode(&given.payload).ok().as_ref() == Some(&statement));
    let Some(given) = given else {
        return Err("what the member signed is not this message, so no agent gets it".into());
    };
    let (bytes, signature) = (encoded(&statement), armored(&given.signature));
    let holds = keys
        .iter()
        .filter(|standing| !standing.forbidden)
        .any(|standing| weir_sign::verify(NAMESPACE, &standing.key, &bytes, &signature).is_ok());
    if holds {
        Ok(())
    } else {
        Err(format!(
            "no key that stands for the member {} signed the message, so no agent gets it",
            sent.by
        ))
    }
}

/// What the signature of each of `sent`, by its id, is worth on the drive
/// `drive`, by `keys`: those that stand for each member, or why the ledger
/// could not be read.
pub(crate) fn checked(
    drive: &str,
    keys: &Result<BTreeMap<String, Vec<StandingKey>>, String>,
    sent: &[MemberMessageFacts],
) -> BTreeMap<String, Signature> {
    let found = |sent: &MemberMessageFacts| match keys {
        Err(why) => Signature::Unread(why.clone()),
        Ok(keys) => {
            let of = keys.get(&sent.by).map_or(&[][..], Vec::as_slice);
            match signed(drive, of, sent) {
                Ok(()) => Signature::Holds,
                Err(why) => Signature::Fails(why),
            }
        }
    };
    sent.iter()
        .map(|sent| (sent.id.clone(), found(sent)))
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use flume_seams::{SaidFacts, SignedFacts};
    use weir_sign::soft::{Made, SoftKey};

    pub(crate) const DRIVE: &str = "4dda2963-77fa-86c9-a057-0333f0587791";

    fn standing(key: &SoftKey) -> StandingKey {
        StandingKey {
            key: key.public_key(),
            registered: 1,
            credential: None,
            forbidden: false,
        }
    }

    /// The first example of the event's own form.
    pub(crate) fn example() -> MemberMessageFacts {
        let said = |signal: &str, words: &str| SaidFacts {
            signal: signal.into(),
            words: words.into(),
        };
        MemberMessageFacts {
            id: "019b6a10-0010-7c44-a155-6e7f8091a2b3".into(),
            launch: "lch-d042409958877c573c55b4790a7bee29".into(),
            said: vec![
                said(
                    "palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1",
                    "A refund above 300 euros waits for the lead.",
                ),
                said(
                    "palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1",
                    "The shop closes at noon on a Saturday.",
                ),
            ],
            words: String::new(),
            by: "member-7f3a".into(),
            signed: None,
            at: "2026-12-29T14:00:00Z".into(),
            answer: None,
        }
    }

    /// `sent` signed by `key` on the drive [`DRIVE`], as a page signs it.
    pub(crate) fn sent_by(key: &SoftKey, sent: MemberMessageFacts) -> MemberMessageFacts {
        signed_by(key, NAMESPACE, sent)
    }

    /// `sent` signed by `key` in `namespace`.
    fn signed_by(
        key: &SoftKey,
        namespace: &str,
        mut sent: MemberMessageFacts,
    ) -> MemberMessageFacts {
        let statement = statement(DRIVE, &sent);
        let armor = key.sign(namespace, &encoded(&statement));
        let blob = armor.lines().filter(|line| !line.starts_with("-----"));
        sent.signed = Some(SignedFacts {
            payload_type: PAYLOAD.into(),
            payload: STANDARD.encode(&statement),
            key: weir_sign::fingerprint(&key.public_key()),
            signature: blob.collect(),
        });
        sent
    }

    /// The statement is the one that the event's form gives as its example,
    /// whose signature holds by the key that made it.
    #[test]
    fn a_members_statement_is_the_published_ones() {
        let payload = "eyJfdHlwZSI6Imh0dHBzOi8vaW4tdG90by5pby9TdGF0ZW1lbnQvdjEiLCJwcmVkaWNhdGUiOnsiYm9keSI6eyJkcml2ZSI6IjRkZGEyOTYzLTc3ZmEtODZjOS1hMDU3LTAzMzNmMDU4Nzc5MSIsImxhdW5jaCI6ImxjaC1kMDQyNDA5OTU4ODc3YzU3M2M1NWI0NzkwYTdiZWUyOSIsIm1lc3NhZ2UiOiIwMTliNmExMC0wMDEwLTdjNDQtYTE1NS02ZTdmODA5MWEyYjMifX0sInByZWRpY2F0ZVR5cGUiOiJodHRwczovL2Jvb21kcml2ZS5kZXYvY2xhaW0vbWVzc2FnZS92MSIsInN1YmplY3QiOlt7ImRpZ2VzdCI6eyJzaGEyNTYiOiI5MTRjOWU0NDVhYjc5MTIyMzBhOGI4MWIzNmE4NzhjODZlZmNhNTQ5M2NhOTE1ZmQxMzE2NTI1ODI5ZTZiMTZmIn0sIm5hbWUiOiIwMTliNmExMC0wMDEwLTdjNDQtYTE1NS02ZTdmODA5MWEyYjMifV19";
        let signature = "U1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAAhuaXN0cDI1NgAAAEEEC2DHOgmoR5YmzTi/wYlFA0c07wKIcejKJsCKVugabLQIkSty8RTFBtrcfF3dgXCwLrLXqPuGO86aS+LA638tDgAAABFhcHAuYm9vbWRyaXZlLmRldgAAAAx0aW1iZXItY2xhaW0AAAAAAAAABnNoYTUxMgAAAHgAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAgV4Mwi9tnbSwZwp/KPrWltp7YHS9HStx34KBDODWbhsUAAAAhAMzsVIDH8VEHN5lNhxBjtpgh3sOvbsSb3G0+aV3j8SF8AQAAAAE=";
        let mut sent = example();
        assert_eq!(STANDARD.encode(statement(DRIVE, &sent)), payload);
        let key = weir_sign::signing_key(&armored(signature)).expect("the example's key");
        sent.signed = Some(SignedFacts {
            payload_type: PAYLOAD.into(),
            payload: payload.into(),
            key: weir_sign::fingerprint(&key),
            signature: signature.into(),
        });
        let standing = StandingKey {
            key,
            registered: 1,
            credential: None,
            forbidden: false,
        };
        assert_eq!(signed(DRIVE, &[standing], &sent), Ok(()));
    }

    /// A message holds as its member signed it, on its own drive, by a key
    /// that stands for them. One whose drive, launch, id, signal, words or
    /// member is another does not, with the signature that it had.
    #[test]
    fn a_members_message_is_checked_whole() {
        for made in [Made::EcdsaSk, Made::Passkey, Made::Plain] {
            let key = SoftKey::new(made, 1);
            let other = SoftKey::new(made, 2);
            let mut sent = example();
            sent.words = "Go on with \"what\" a page shows,\nthen \u{1F6D2}\u{0007}.".into();
            let sent = signed_by(&key, NAMESPACE, sent);
            // The ledger's answer to whose keys stand.
            let keys = |by: &str| match by {
                "member-7f3a" => vec![standing(&other), standing(&key)],
                _ => vec![standing(&other)],
            };
            let holds = |drive: &str, sent: &MemberMessageFacts| {
                signed(drive, &keys(&sent.by), sent).is_ok()
            };
            assert!(holds(DRIVE, &sent), "as it was signed");
            assert!(!holds("4dda2963-77fa-86c9-a057-0333f0587792", &sent));
            for (what, change) in [
                (
                    "launch",
                    (|sent| sent.launch = "lch-0".into()) as fn(&mut MemberMessageFacts),
                ),
                ("id", |sent| {
                    sent.id = "019b6a10-0010-7c44-a155-6e7f8091a2b4".into()
                }),
                ("signal", |sent| sent.said[0].signal.push('0')),
                ("a signal's words", |sent| sent.said[1].words.push('!')),
                ("a signal less", |sent| drop(sent.said.pop())),
                ("words", |sent| sent.words.push('!')),
                ("member", |sent| sent.by = "member-0000".into()),
                ("signature", |sent| sent.signed = None),
            ] {
                let mut changed = sent.clone();
                change(&mut changed);
                assert!(!holds(DRIVE, &changed), "another {what}");
            }
            let elsewhere = signed_by(&key, "timber-grant", sent.clone());
            assert!(!holds(DRIVE, &elsewhere), "another namespace");
            // A key that the account's setting forbids counts for nothing.
            let mut forbidden = standing(&key);
            forbidden.forbidden = true;
            assert!(signed(DRIVE, &[forbidden], &sent).is_err());
        }
    }
}
