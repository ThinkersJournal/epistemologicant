//! README sentences of this crate that had no test of their own.

use epistemologicant_justify::*;

fn prem(s: &str) -> Ground<&'static str> {
    Ground::Premise { label: s.into() }
}

#[test]
fn lost_is_in_claim_order_not_in_the_order_the_claims_were_derived() {
    let mut j = Justifications::new();
    let root = j.assert("m", prem("root"));
    j.assert(
        "z",
        Ground::Inference {
            antecedents: vec!["m"],
        },
    );
    j.assert(
        "a",
        Ground::Inference {
            antecedents: vec!["z"],
        },
    );
    // derivation order is m, z, a; claim order is a, m, z
    assert_eq!(j.retract(root).unwrap().lost, vec!["a", "m", "z"]);
}

#[test]
fn a_contradiction_declared_before_either_claim_exists_still_marks_both() {
    let mut j = Justifications::new();
    j.contradict("x", "not-x");
    j.assert("x", prem("one"));
    assert_eq!(j.status(&"x").value, Status::Held);
    let g = j.assert("not-x", prem("two"));
    assert_eq!(j.status(&"x").value, Status::Contradicted);
    assert_eq!(j.status(&"not-x").value, Status::Contradicted);
    assert_eq!(j.status(&"x").reasons[0].rule, "justify.contradicted");
    j.retract(g).unwrap();
    assert_eq!(j.status(&"x").value, Status::Held);
}

#[test]
fn a_claim_derived_from_a_contradicted_claim_is_still_held() {
    let mut j = Justifications::new();
    j.contradict("x", "not-x");
    j.assert("x", prem("one"));
    j.assert("not-x", prem("two"));
    j.assert(
        "y",
        Ground::Inference {
            antecedents: vec!["x"],
        },
    );
    assert_eq!(j.status(&"x").value, Status::Contradicted);
    // contradiction is reported, never resolved: it removes no support
    assert_eq!(j.status(&"y").value, Status::Held);
}

#[test]
fn retracting_one_of_two_grounds_of_a_claim_reports_nothing_lost() {
    let mut j = Justifications::new();
    let first = j.assert("a", prem("first"));
    let second = j.assert("a", prem("second"));
    assert!(j.retract(first).unwrap().lost.is_empty());
    assert_eq!(j.status(&"a").value, Status::Held);
    assert_eq!(j.retract(second).unwrap().lost, vec!["a"]);
    assert_eq!(j.status(&"a").value, Status::Unsupported);
}
