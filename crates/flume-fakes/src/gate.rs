use crate::lock;
use std::sync::{Arc, Condvar, Mutex};

/// A gate a test holds a fake's call at, as another tool that has not yet
/// answered holds its caller: each call that reaches it waits there until
/// the test opens it, and the gate counts the calls waiting at it and those
/// it let through. A clone is the same gate.
#[derive(Clone, Default)]
pub struct Gate(Arc<(Mutex<GateState>, Condvar)>);

#[derive(Default)]
struct GateState {
    open: bool,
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

    /// How many calls wait at the gate now.
    pub fn waiting(&self) -> usize {
        lock(&self.0 .0).waiting
    }

    /// How many calls the gate let through.
    pub fn passed(&self) -> usize {
        lock(&self.0 .0).passed
    }

    /// Waits at the gate until it is open.
    pub(crate) fn pass(&self) {
        let (state, opened) = &*self.0;
        let mut held = lock(state);
        held.waiting += 1;
        while !held.open {
            held = opened
                .wait(held)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        held.waiting -= 1;
        held.passed += 1;
    }
}
