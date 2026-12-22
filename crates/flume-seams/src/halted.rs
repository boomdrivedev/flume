//! How a call of a seam that waits on another tool ends once its
//! process's halt is set: with no answer, by an unwinding that ends the
//! core's whole call, so nothing after the halted call runs and no answer
//! that the tool did not give is written
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds). To the held
//! state it is the end that the process's own end makes at that wait.

/// What a halted call unwinds with: the words saying what was asked and
/// that the process stops. flume host takes them as the call's refusal,
/// and names no panic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Halted {
    pub words: String,
}

impl Halted {
    /// Ends the call here with `words`, and its callers' calls up to the
    /// one that takes the payload. It calls no panic hook, since a halt is
    /// no fault.
    pub fn end(words: impl Into<String>) -> ! {
        std::panic::resume_unwind(Box::new(Halted {
            words: words.into(),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_halted_call_unwinds_with_its_words() {
        let halt = || -> () { Halted::end("sluice submit: the process stops") };
        let read = |payload: Box<dyn std::any::Any + Send>| {
            payload
                .downcast::<Halted>()
                .expect("the payload is a Halted")
                .words
        };
        let own = std::panic::catch_unwind(halt).expect_err("the call ended");
        assert_eq!(read(own), "sluice submit: the process stops");
        let joined = std::thread::spawn(halt)
            .join()
            .expect_err("the thread's call ended");
        assert_eq!(read(joined), "sluice submit: the process stops");
    }
}
