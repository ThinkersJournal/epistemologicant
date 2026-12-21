//! The shared types come from `semanticant-core`; this builds one of them and passes it through
//! this project's `Verdict` and `Reason`, so a change to the shared crate's shape fails here.
use epistemologicant::{Provenance, Reason, Verdict};

fn provenance(licence: &str, credit: &str) -> Provenance {
    Provenance {
        source: "a test fixture".into(),
        licence: licence.into(),
        credit: credit.into(),
        url: None,
        retrieved: Some("2026-12-21".into()),
    }
}

#[test]
fn a_complete_provenance_validates_and_travels_in_a_verdict() {
    let p = provenance("MIT OR Apache-2.0", "the project authors");
    assert!(p.validate().is_ok());
    let v = Verdict::new(p.clone()).because(Reason::new("shared.provenance", "built here"));
    assert_eq!(v.value, p);
    assert_eq!(v.reasons[0].rule, "shared.provenance");
}

#[test]
fn an_incomplete_provenance_is_refused_by_the_shared_crate() {
    assert!(provenance("MIT OR Apache-2.0", "  ").validate().is_err()); // empty credit
    assert!(provenance("not a licence!", "someone").validate().is_err()); // bad licence shape
}
