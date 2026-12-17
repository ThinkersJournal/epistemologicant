//! Fixtures shaped by SageAnt's inputs: SageAnt repo `origin/main` at b972c6b,
//! `docs/DESIGN-WORTH-AND-TRUST.md` section 4.5 (merged design note) and `docs/UPGRADING.md` "0.4.x to 0.5.0"
//! (sageant 0.5.0 is on crates.io; its X3 trust mapping is `sageant-trust`). These shape test cases
//! only, never this crate's API. Each case in 4.5 item 3 is named by its letter. Cases that are the
//! consumer's business or that this crate cannot express are listed at the bottom as `NOT COVERED`.
use epistemologicant_evidence::*;

fn dependent(
    g: &EvidenceGraph<&'static str, &'static str>,
    a: &'static str,
    b: &'static str,
    rule: &str,
) {
    let v = g.independent(&a, &b).unwrap();
    assert!(!v.value, "{a} vs {b} must be dependent");
    assert!(
        v.reasons.iter().any(|r| r.rule == rule),
        "{a} vs {b}: want {rule}, got {:?}",
        v.reasons
            .iter()
            .map(|r| r.rule.to_string())
            .collect::<Vec<_>>()
    );
}

#[test]
fn case_a_a_source_cannot_corroborate_its_own_claim_even_through_another_claim_it_made() {
    let mut g = EvidenceGraph::new();
    g.add_item("claim", "s1", &[]).unwrap();
    g.add_item("other-claim-by-s1", "s1", &[]).unwrap();
    dependent(
        &g,
        "claim",
        "other-claim-by-s1",
        "evidence.dependent.shared-source",
    );
    let c = g.corroborate(&["claim", "other-claim-by-s1"]).unwrap();
    assert_eq!(c.value.independent_count(), 1);
}

#[test]
fn case_b_two_supporters_sharing_a_source_count_once() {
    let mut g = EvidenceGraph::new();
    g.add_item("origin", "s0", &[]).unwrap();
    g.add_item("sup-1", "s1", &["origin"]).unwrap();
    g.add_item("sup-2", "s2", &["origin"]).unwrap();
    dependent(&g, "sup-1", "sup-2", "evidence.dependent.shared-ancestor");
    assert_eq!(
        g.corroborate(&["sup-1", "sup-2"])
            .unwrap()
            .value
            .independent_count(),
        1
    );
}

#[test]
fn case_c_supporters_citing_each_other_in_a_cycle_count_once() {
    let mut g = EvidenceGraph::new();
    g.add_item("x", "s1", &["y"]).unwrap();
    g.add_item("y", "s2", &["x"]).unwrap();
    dependent(&g, "x", "y", "evidence.dependent.mutual-citation");
    assert_eq!(
        g.corroborate(&["x", "y"])
            .unwrap()
            .value
            .independent_count(),
        1
    );
}

#[test]
fn case_d_a_later_version_of_a_claim_does_not_support_the_earlier_one() {
    // the consumer records the later version as derived from the earlier
    let mut g = EvidenceGraph::new();
    g.add_item("v1", "s1", &[]).unwrap();
    g.add_item("v2", "s2", &["v1"]).unwrap();
    dependent(&g, "v1", "v2", "evidence.dependent.ancestor");
    assert_eq!(
        g.corroborate(&["v1", "v2"])
            .unwrap()
            .value
            .independent_count(),
        1
    );
}

#[test]
fn control_two_truly_independent_sources_do_count_twice() {
    let mut g = EvidenceGraph::new();
    g.add_item("a", "s1", &[]).unwrap();
    g.add_item("b", "s2", &[]).unwrap();
    assert!(g.independent(&"a", &"b").unwrap().value);
    assert_eq!(
        g.corroborate(&["a", "b"])
            .unwrap()
            .value
            .independent_count(),
        2
    );
}

#[test]
fn case_f_a_forgotten_claim_stops_counting_but_its_dependents_stay_dependent() {
    // SageAnt 0.5.0: `forget` removes the claim and the links made to it at the moment it runs.
    let mut g = EvidenceGraph::new();
    g.add_item("origin", "s0", &[]).unwrap();
    g.add_item("sup-1", "s1", &["origin"]).unwrap();
    g.add_item("sup-2", "s2", &["origin"]).unwrap();
    g.remove_item(&"origin").unwrap();
    // The forgotten claim can no longer be offered as evidence.
    assert!(g.corroborate(&["origin", "sup-1"]).is_err());
    // Its dependents were not over-counted before and are not after.
    dependent(&g, "sup-1", "sup-2", "evidence.dependent.shared-ancestor");
    assert_eq!(
        g.corroborate(&["sup-1", "sup-2"])
            .unwrap()
            .value
            .independent_count(),
        1
    );
}

#[test]
fn case_f_control_a_claim_not_yet_forgotten_still_counts() {
    // Chunks forgotten before 0.5.0 keep their links (UPGRADING 0.4.x to 0.5.0): until the consumer
    // calls `remove_item`, the claim is ordinary evidence. Removing it is the consumer's act.
    let mut g = EvidenceGraph::new();
    g.add_item("a", "s1", &[]).unwrap();
    g.add_item("b", "s2", &[]).unwrap();
    assert_eq!(
        g.corroborate(&["a", "b"])
            .unwrap()
            .value
            .independent_count(),
        2
    );
    g.remove_item(&"a").unwrap();
    assert!(g.corroborate(&["a", "b"]).is_err());
    assert_eq!(g.corroborate(&["b"]).unwrap().value.independent_count(), 1);
}

// NOT COVERED (4.5 item 3), stated so nobody assumes they are:
// (e) evidence missing its source or time: `add_item` requires a source, so the type cannot express it; the time is
//     not an input to the graph at all. The consumer must not call `add_item` without them.
// (f) evidence from a claim that "no longer exists": fixtures `case_f_*` above (forget at forget time only; SageAnt 0.5.0).
// (g) an imported rating offered as a level: consumer-side; here a rating can only enter as an item with its own source.
// (h) same-source contradiction: `-justify`'s `contradict` does not distinguish it; the consumer decides (SageAnt confirmed
//     it handles this in its mapper, 2026-11-19).
