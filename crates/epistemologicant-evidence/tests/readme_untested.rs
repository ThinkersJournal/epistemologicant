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

fn graph_with_survey() -> EvidenceGraph<&'static str, &'static str> {
    let mut g = graph();
    g.add_item("survey", "survey-1", &[]).unwrap();
    g
}

// README: "the clusters then combine as independent evidence (noisy-OR), so repeated evidence is not counted twice".
#[test]
fn clusters_combine_by_noisy_or_of_their_strongest_item() {
    let g = graph_with_survey();
    let v = g
        .combine_corroborated(&[
            ("paper-a", Credence::Point(0.6)),
            ("paper-b", Credence::Point(0.3)),
            ("survey", Credence::Point(0.5)),
        ])
        .unwrap();
    // the two papers are one cluster whose strength is 0.6; with the survey: 1 - 0.4 * 0.5
    match v.value {
        Credence::Point(p) => assert!((p - 0.8).abs() < 1e-9, "got {p}"),
        other => panic!("expected a point, got {other:?}"),
    }
}

// README example: the clusters value and the count.
#[test]
fn corroborate_gives_clusters_in_input_order_and_refuses_an_unknown_id() {
    let g = graph_with_survey();
    let c = g
        .corroborate(&["paper-a", "paper-b", "survey"])
        .unwrap()
        .value;
    assert_eq!(c.clusters, vec![vec!["paper-a", "paper-b"], vec!["survey"]]);
    assert_eq!(c.independent_count(), 2);
    assert!(matches!(
        g.corroborate(&["paper-a", "ghost"]),
        Err(EpError::UnknownItem(_))
    ));
}

// README: "`Unknown` items add nothing".
#[test]
fn unknown_items_add_nothing_and_an_all_unknown_list_is_unknown() {
    let g = graph_with_survey();
    let v = g
        .combine_corroborated(&[
            ("paper-a", Credence::Unknown),
            ("paper-b", Credence::Point(0.3)),
            ("survey", Credence::Unknown),
        ])
        .unwrap();
    // 0.3 up to the rounding of the final 1 - (1 - p)
    match v.value {
        Credence::Point(p) => assert!((p - 0.3).abs() < 1e-9, "got {p}"),
        other => panic!("expected a point, got {other:?}"),
    }
    let all = g
        .combine_corroborated(&[
            ("paper-a", Credence::Unknown),
            ("paper-b", Credence::Unknown),
            ("survey", Credence::Unknown),
        ])
        .unwrap();
    assert_eq!(all.value, Credence::Unknown);
}

// Weak-test list: the reasons beyond `reasons[0]`: why items were merged, the count, then the combination.
#[test]
fn combine_corroborated_reasons_run_merge_then_count_then_noisy_or() {
    let g = graph_with_survey();
    let v = g
        .combine_corroborated(&[
            ("paper-a", Credence::Point(0.6)),
            ("paper-b", Credence::Point(0.3)),
            ("survey", Credence::Point(0.5)),
        ])
        .unwrap();
    let rules: Vec<&str> = v.reasons.iter().map(|r| r.rule).collect();
    assert_eq!(
        rules.first(),
        Some(&"evidence.corroborate.merged"),
        "{rules:?}"
    );
    assert_eq!(
        rules.last(),
        Some(&"credence.independent.noisy-or"),
        "{rules:?}"
    );
    let count_at = rules
        .iter()
        .position(|r| *r == "evidence.corroborate.count")
        .expect("a count reason");
    assert_eq!(count_at, rules.len() - 2, "{rules:?}");
    assert!(
        v.reasons[count_at]
            .note
            .contains("3 item(s) form 2 independent cluster(s)"),
        "{}",
        v.reasons[count_at].note
    );
}

// Item doc of `independent`: the reasons come in a fixed order, `ancestor`, `shared-ancestor`, `shared-source`.
#[test]
fn independent_reasons_come_in_the_documented_order() {
    let mut g = EvidenceGraph::new();
    g.add_item("r", "src", &[]).unwrap();
    g.add_item("b", "src2", &["r"]).unwrap();
    g.add_item("a", "src3", &["b"]).unwrap();
    let v = g.independent(&"a", &"b").unwrap();
    assert!(!v.value);
    let rules: Vec<&str> = v.reasons.iter().map(|r| &*r.rule).collect();
    let order = [
        "evidence.dependent.ancestor",
        "evidence.dependent.shared-ancestor",
        "evidence.dependent.shared-source",
    ];
    let positions: Vec<usize> = rules
        .iter()
        .map(|r| {
            order
                .iter()
                .position(|o| o == r)
                .expect("a documented rule")
        })
        .collect();
    assert!(rules.len() >= 2, "{rules:?}");
    assert!(
        rules.contains(&order[0]) && rules.contains(&order[1]),
        "{rules:?}"
    );
    assert!(positions.windows(2).all(|w| w[0] < w[1]), "{rules:?}");
}
