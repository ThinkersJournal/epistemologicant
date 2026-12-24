//! Tests added to kill mutants that the first `cargo mutants` run (2026-12-17) left alive; see
//! `docs/MUTATION-RECORD.md`. Each names the mutant it kills.
use epistemologicant_credence::Credence;
use epistemologicant_evidence::*;

#[test]
fn is_empty_and_len_follow_the_items() {
    let mut g: EvidenceGraph<&str, &str> = EvidenceGraph::new();
    assert!(g.is_empty()); // kills is_empty -> false
    g.add_item("a", "s", &[]).unwrap();
    assert!(!g.is_empty()); // kills is_empty -> true
    assert_eq!(g.len(), 1);
    g.remove_item(&"a").unwrap();
    assert!(g.is_empty());
}

/// Pins that a cluster whose best bound is one number comes out as a point. It does NOT kill the
/// 2026-12-23 `combine_corroborated` mutant "replace match guard `l == h` with false": that mutant is
/// equivalent at the output (see `docs/MUTATION-RECORD.md`).
#[test]
fn a_single_point_item_combines_to_a_point() {
    let mut g: EvidenceGraph<&str, &str> = EvidenceGraph::new();
    g.add_item("a", "s", &[]).unwrap();
    let v = g
        .combine_corroborated(&[("a", Credence::Point(0.7))])
        .unwrap();
    assert!(
        matches!(v.value, Credence::Point(p) if (p - 0.7).abs() < 1e-12),
        "got {:?}",
        v.value
    );
}
