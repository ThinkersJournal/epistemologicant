//! The umbrella README's feature sentences: the shared types need no feature, and `evidence` and `record`
//! each turn `credence` on. Run with `cargo test -p epistemologicant --no-default-features [--features evidence|record] --test features`
//! (CI does all three); under the default features it runs the same tests with everything on.
use epistemologicant::{EpError, Provenance, Reason, Verdict};

#[test]
fn the_shared_types_need_no_feature() {
    let v = Verdict::new(1u8).because(Reason::new("features.test", "no feature needed"));
    assert_eq!(v.value, 1);
    assert_eq!(v.reasons[0].rule, "features.test");
    assert!(matches!(EpError::Empty, EpError::Empty));
    let none: Option<Provenance> = None;
    assert!(none.is_none());
}

#[cfg(feature = "evidence")]
#[test]
fn the_evidence_feature_brings_credence_with_it() {
    use epistemologicant::credence::Credence;
    let mut g = epistemologicant::evidence::EvidenceGraph::new();
    g.add_item("a", "source", &[]).unwrap();
    assert_eq!(Credence::Unknown, Credence::Unknown);
}

#[cfg(feature = "record")]
#[test]
fn the_record_feature_brings_credence_with_it() {
    use epistemologicant::credence::Credence;
    let params = epistemologicant::record::Params::new(0.5, 4.0, 100).unwrap();
    let mut r: epistemologicant::record::SourceRecord<&str, &str> =
        epistemologicant::record::SourceRecord::new(params);
    r.observe("wire", "topic", true, 1);
    let v = r.reliability(&"wire", &"topic", 2).unwrap();
    assert!(matches!(v.value, Credence::Point(_)));
}
