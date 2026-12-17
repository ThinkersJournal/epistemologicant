//! Tests added to kill mutants that the first `cargo mutants` run (2026-12-17) left alive; see
//! `docs/MUTATION-RECORD.md`. Each names the mutant it kills.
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
