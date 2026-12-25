//! The count of the calls to a remote under load over the fakes, run alone
//! so the gate runs it (a-host-fetches-only-for-an-act-even-under-load).

use flume_conformance::engine;
use flume_conformance::scenario::pass_all;

#[test]
fn reads_under_load_call_no_remote() {
    pass_all("calls", &engine::calls::scenarios(), || ());
}
