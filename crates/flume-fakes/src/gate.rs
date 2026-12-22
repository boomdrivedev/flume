use crate::lock;
use flume_seams::Halted;
use std::sync::{Arc, Condvar, Mutex};

/// A gate a test holds a fake's call at, as another tool that has not yet
/// answered holds its caller: each call that reaches it waits there until
/// the test opens it, and the gate counts the calls waiting at it and those
/// it let through; or until the test halts it, as a resident's stop ends
/// each call that waits on another tool
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds). A clone is
/// the same gate.
#[derive(Clone, Default)]
pub struct Gate(Arc<(Mutex<GateState>, Condvar)>);

#[derive(Default)]
struct GateState {
    open: bool,
    /// The words each call at the gate ends halted with, once it is
    /// halted.
    halted: Option<String>,
    waiting: usize,
    passed: usize,
}

impl Gate {
    /// Opens the gate: each call waiting at it goes on, and each call that
    /// reaches it after goes through.
    pub fn open(&self) {
        let (state, opened) = &*self.0;
        lock(state).open = true;
        opened.notify_all();
    }

    /// Halts the gate: each call waiting at it, and each that reaches it
    /// after, ends with `words` through [`Halted::end`], as a seam's
    /// halted call does.
    pub fn halt(&self, words: &str) {
        let (state, opened) = &*self.0;
        lock(state).halted = Some(words.into());
        opened.notify_all();
    }

    /// How many calls wait at the gate now.
    pub fn waiting(&self) -> usize {
        lock(&self.0 .0).waiting
    }

    /// How many calls the gate let through.
    pub fn passed(&self) -> usize {
        lock(&self.0 .0).passed
    }

    /// Waits at the gate until it is open; a call halted at it ends
    /// there.
    pub(crate) fn pass(&self) {
        if let Err(words) = self.wait() {
            Halted::end(words);
        }
    }

    /// Waits at the gate until it is open, or gives the words it is
    /// halted with, so its caller does first what a test chose and then
    /// ends halted with them.
    pub(crate) fn wait(&self) -> Result<(), String> {
        let (state, opened) = &*self.0;
        let mut held = lock(state);
        held.waiting += 1;
        while !held.open && held.halted.is_none() {
            held = opened
                .wait(held)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        held.waiting -= 1;
        if let Some(words) = &held.halted {
            return Err(words.clone());
        }
        held.passed += 1;
        Ok(())
    }
}
