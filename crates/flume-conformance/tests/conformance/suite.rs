//! The suite's own scenarios, which hold the suite to the statement.

use flume_conformance::scenario::pass_all;
use flume_conformance::{clauses, coverage, suite};

#[test]
fn the_suites_own_scenarios() {
    pass_all("suite", &suite::scenarios(), || ());
}

/// Every clause, invariant and scenario of the statement is cited but those
/// no change has built yet, which none cites, and every citation names one
/// (one-conformance-suite-holds-every-profile-to-flumes-contracts).
#[test]
fn every_clause_is_cited() {
    let problems = coverage::check(&clauses::all(), &clauses::unbuilt(), &suite::every());
    let said: Vec<String> = problems.iter().map(ToString::to_string).collect();
    assert!(
        said.is_empty(),
        "the suite's citations of the statement at {}:\n{}",
        clauses::REVISION,
        said.join("\n")
    );
}
