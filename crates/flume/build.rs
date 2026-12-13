//! What the binary says of itself, in place of any version: the revision
//! it was built from and the build that made it, in the form of timber's
//! own binary (`timbers-binary-names-its-revision-and-its-build`,
//! `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).
//! The flake gives the revision as FLUME_REVISION, since a nix build has
//! no `.git`; a cargo build in a checkout reads git's HEAD, and runs again
//! whenever HEAD or the branch it names moves, so no two builds of one
//! commit stamp two revisions. A flume's version is its package's, read
//! when it runs (`a-tool-reads-its-version-from-the-package-that-installed-it`).

use std::path::Path;
use std::process::Command;

#[path = "build/revision.rs"]
mod revision;

/// git as the checkout's own user runs it.
fn git() -> Command {
    Command::new("git")
}

fn main() {
    let checkout = Path::new(".");
    let given = std::env::var("FLUME_REVISION").ok();
    let revision = revision::chosen(given.as_deref(), git, checkout);
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compiler = Command::new(&rustc)
        .arg("-V")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "rustc".to_string());
    let target = std::env::var("TARGET").unwrap_or_default();
    println!("cargo:rustc-env=FLUME_REVISION={revision}");
    println!("cargo:rustc-env=FLUME_BUILD={compiler} for {target}");
    println!("cargo:rerun-if-env-changed=FLUME_REVISION");
    for path in revision::watched(git, checkout) {
        println!("cargo:rerun-if-changed={}", path.display());
    }
}
