//! README sentences the 2026-12-26 claims census found no test for. Expectations were written from the README
//! text before the first run.
use epistemologicant_credence::Credence;
use epistemologicant_evidence::*;

fn graph() -> EvidenceGraph<&'static str, &'static str> {
    let mut g = EvidenceGraph::new();
    g.add_item("agency-report", "agency", &[]).unwrap();
    g.add_item("paper-a", "paper-1", &["agency-report"])
        .unwrap();
    g.add_item("paper-b", "paper-2", &["agency-report"])
        .unwrap();
    g
}

// README: "An empty list gives `Err(EpError::Empty)`, an id you never added gives `Err(EpError::UnknownItem(..))`".
#[test]
fn combine_corroborated_refuses_an_empty_list_and_an_unknown_id() {
    let g = graph();
    assert_eq!(g.combine_corroborated(&[]), Err(EpError::Empty));
    let err = g.combine_corroborated(&[("ghost", Credence::Point(0.5))]);
    assert!(matches!(err, Err(EpError::UnknownItem(_))), "{err:?}");
}

// README: "inside a cluster of dependent items only the strongest counts (the maximum of the bounds)".
#[test]
fn inside_a_cluster_each_bound_takes_the_maximum() {
    let g = graph();
    let v = g
        .combine_corroborated(&[
            ("paper-a", Credence::Interval { lo: 0.2, hi: 0.6 }),
            ("paper-b", Credence::Interval { lo: 0.4, hi: 0.5 }),
        ])
        .unwrap();
    match v.value {
        Credence::Interval { lo, hi } => {
            assert!((lo - 0.4).abs() < 1e-9, "lo is the larger lo, got {lo}");
            assert!((hi - 0.6).abs() < 1e-9, "hi is the larger hi, got {hi}");
        }
        other => panic!("expected an interval, got {other:?}"),
    }
}
