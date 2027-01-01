//! A scratch store of the pinned boom and its first owner ada, whose acts
//! a test signs: the claim store's scenarios over the profile
//! (claims_boom.rs), and the live walkthrough of a send back
//! (live/send_back.rs).
//!
//! boom registers a security key alone, and signs a person's act with the
//! `ssh-keygen` on its `PATH`, which reaches the key's authenticator. No
//! authenticator is at hand in a test, so the test holds an ed25519 key in
//! software as a security key's, `sk-ssh-ed25519@openssh.com` for the
//! application `ssh:`, and a stand-in `ssh-keygen` first on the `PATH` of
//! the test's own calls hands each message to the test, which signs it
//! as the authenticator would, its user-presence flag set. boom checks
//! every signature as it checks a person's.

use base64::Engine as _;
use ed25519_dalek::{Signer as _, SigningKey};
use flume::profiles::claims::boom::CORRELATION_VARIABLE;
use serde_json::Value;
use sha2::{Digest, Sha256, Sha512};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The application a security key is made for by `ssh-keygen`.
const APPLICATION: &str = "ssh:";

/// The type of the key boom registers.
const SK_ED25519: &str = "sk-ssh-ed25519@openssh.com";

/// `bytes` as an SSH string: its length, then itself.
fn string(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend(
        u32::try_from(bytes.len())
            .expect("a short string")
            .to_be_bytes(),
    );
    out.extend(bytes);
}

/// The key held in software as a security key's, and the counter its
/// signatures carry.
struct SoftKey {
    key: SigningKey,
    counter: Cell<u32>,
}

impl SoftKey {
    fn new() -> SoftKey {
        SoftKey {
            key: SigningKey::from_bytes(&[7; 32]),
            counter: Cell::new(0),
        }
    }

    /// The public key's blob, as an `sk-ssh-ed25519` key's.
    fn public(&self) -> Vec<u8> {
        let mut blob = vec![];
        string(&mut blob, SK_ED25519.as_bytes());
        string(&mut blob, self.key.verifying_key().as_bytes());
        string(&mut blob, APPLICATION.as_bytes());
        blob
    }

    /// The line of its `.pub` file.
    fn public_line(&self) -> String {
        format!(
            "{SK_ED25519} {} ada@scratch\n",
            base64::engine::general_purpose::STANDARD.encode(self.public())
        )
    }

    /// The armored SSH signature of `message` in the namespace `boom`,
    /// hashed with SHA-512, as `ssh-keygen -Y sign` gives it through a
    /// security key that saw its person present (OpenSSH's PROTOCOL.sshsig
    /// and PROTOCOL.u2f).
    fn sign(&self, message: &[u8]) -> String {
        let mut signed = b"SSHSIG".to_vec();
        string(&mut signed, b"boom");
        string(&mut signed, b"");
        string(&mut signed, b"sha512");
        string(&mut signed, &Sha512::digest(message));
        let flags = 0x01u8;
        let counter = self.counter.get() + 1;
        self.counter.set(counter);
        let mut touched = Sha256::digest(APPLICATION.as_bytes()).to_vec();
        touched.push(flags);
        touched.extend(counter.to_be_bytes());
        touched.extend(Sha256::digest(&signed));
        let signature = self.key.sign(&touched).to_bytes();
        let mut blob = vec![];
        string(&mut blob, SK_ED25519.as_bytes());
        string(&mut blob, &signature);
        blob.push(flags);
        blob.extend(counter.to_be_bytes());
        let mut sshsig = b"SSHSIG".to_vec();
        sshsig.extend(1u32.to_be_bytes());
        string(&mut sshsig, &self.public());
        string(&mut sshsig, b"boom");
        string(&mut sshsig, b"");
        string(&mut sshsig, b"sha512");
        string(&mut sshsig, &blob);
        let encoded = base64::engine::general_purpose::STANDARD.encode(sshsig);
        let lines: Vec<&str> = encoded
            .as_bytes()
            .chunks(70)
            .map(|line| std::str::from_utf8(line).expect("base64"))
            .collect();
        format!(
            "-----BEGIN SSH SIGNATURE-----\n{}\n-----END SSH SIGNATURE-----\n",
            lines.join("\n")
        )
    }
}

/// The scratch store of one drive, made by the pinned boom with ada its
/// first owner, and ada's key.
pub struct Store {
    /// The folder every call of boom's runs in, the repository's.
    dir: PathBuf,
    drive: String,
    /// The variables every call of boom's runs with: a scratch home and its
    /// XDG folders.
    env: Vec<(String, String)>,
    /// The `PATH` of the test's own calls, the stand-in `ssh-keygen` first.
    path: String,
    /// The folder the stand-in hands messages to the test through.
    asks: PathBuf,
    /// ada's key, as `--key` names it.
    key: PathBuf,
    soft: SoftKey,
}

impl Store {
    /// The store of `drive` under the scratch home that `env` names, with
    /// ada its first owner and `repository`, whose remote is `remote`,
    /// registered; its calls run in `dir`, and ada's key and the stand-in
    /// `ssh-keygen` lie in `folder`.
    pub fn made(
        folder: &Path,
        dir: &Path,
        drive: &str,
        env: Vec<(String, String)>,
        (repository, remote): (&str, &str),
    ) -> Store {
        let (asks, bin) = (folder.join("asks"), folder.join("bin"));
        for dir in [&asks, &bin] {
            fs::create_dir_all(dir).expect("the store's folders");
        }
        let stand_in = bin.join("ssh-keygen");
        fs::write(
            &stand_in,
            format!(
                r#"#!/bin/sh
d='{asks}'
n=$$
cat >"$d/ask.$n.part" && mv "$d/ask.$n.part" "$d/ask.$n"
i=0
until [ -f "$d/sig.$n" ]; do
  i=$((i + 1))
  [ "$i" -le 3000 ] || {{ echo "the test signed nothing" >&2; exit 1; }}
  sleep 0.01
done
cat "$d/sig.$n"
"#,
                asks = asks.display()
            ),
        )
        .expect("the stand-in ssh-keygen");
        fs::set_permissions(&stand_in, fs::Permissions::from_mode(0o755)).expect("it runs");
        let path = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        )))
        .expect("a PATH")
        .to_string_lossy()
        .into_owned();
        let soft = SoftKey::new();
        let key = folder.join("ada");
        fs::write(&key, "held by the test\n").expect("the key's private half");
        fs::write(folder.join("ada.pub"), soft.public_line()).expect("the key's public half");
        let store = Store {
            dir: dir.to_path_buf(),
            drive: drive.to_string(),
            env,
            path,
            asks,
            key,
            soft,
        };
        let key = store.key();
        store.boom(&["init", "--person", "ada", "--key", &key]);
        store.boom(&["repo", "add", repository, "--remote", remote, "--key", &key]);
        store
    }

    /// ada's key, as `--key` names it.
    pub fn key(&self) -> String {
        self.key.to_string_lossy().into_owned()
    }

    /// The pinned boom run with `args` on the store's drive, answering as
    /// JSON, each message its stand-in `ssh-keygen` is asked to sign signed
    /// by ada's key: its answer, once it exited 0.
    pub fn boom(&self, args: &[&str]) -> Value {
        self.boom_with(&BTreeMap::new(), args)
    }

    /// [`Store::boom`] with the variables `given` beside the store's.
    pub fn boom_with(&self, given: &BTreeMap<String, String>, args: &[&str]) -> Value {
        let (answer, done) = self.ran(given, args);
        assert!(done, "boom {args:?} refused: {answer}");
        answer
    }

    /// boom's answer to `args` with the variables `given` beside the
    /// store's, and whether it exited 0.
    pub fn ran(&self, given: &BTreeMap<String, String>, args: &[&str]) -> (Value, bool) {
        let mut command = Command::new("boom");
        command
            .args(["--drive", &self.drive, "--json"])
            .args(args)
            .current_dir(&self.dir)
            .env("PATH", &self.path)
            .env_remove("BOOM_REPOSITORY")
            .env_remove("BOOM_DRIVE")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (name, value) in &self.env {
            command.env(name, value);
        }
        command.env_remove(CORRELATION_VARIABLE);
        command.envs(given);
        let mut child = command.spawn().expect("the pinned boom runs");
        let reader = |mut pipe: Box<dyn Read + Send>| {
            std::thread::spawn(move || {
                let mut text = String::new();
                let _ = pipe.read_to_string(&mut text);
                text
            })
        };
        let stdout = reader(Box::new(child.stdout.take().expect("its output")));
        let stderr = reader(Box::new(child.stderr.take().expect("its errors")));
        let began = Instant::now();
        let status = loop {
            self.sign_asks();
            if let Some(status) = child.try_wait().expect("boom's exit") {
                break status;
            }
            assert!(
                began.elapsed() < Duration::from_secs(60),
                "boom {args:?} ran past a minute"
            );
            std::thread::sleep(Duration::from_millis(5));
        };
        let (stdout, stderr) = (
            stdout.join().expect("its output"),
            stderr.join().expect("its errors"),
        );
        let answer = serde_json::from_str(stdout.trim()).unwrap_or_else(|error| {
            panic!("boom {args:?} answered no JSON: {error}: {stdout}{stderr}")
        });
        (answer, status.success())
    }

    /// Signs each message the stand-in handed over, writing its signature
    /// where the stand-in reads it.
    fn sign_asks(&self) {
        for entry in fs::read_dir(&self.asks).expect("the asks").flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(pid) = name
                .strip_prefix("ask.")
                .filter(|pid| !pid.ends_with(".part"))
            else {
                continue;
            };
            let message = fs::read(entry.path()).expect("the message");
            let part = self.asks.join(format!("sig.{pid}.part"));
            fs::write(&part, self.soft.sign(&message)).expect("the signature");
            fs::rename(&part, self.asks.join(format!("sig.{pid}"))).expect("the signature handed");
            fs::remove_file(entry.path()).expect("the ask answered");
        }
    }
}
