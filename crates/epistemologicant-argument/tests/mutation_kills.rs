//! Tests added to kill mutants that the first `cargo mutants` run (2026-12-17) left alive; see
//! `docs/MUTATION-RECORD.md`. Each names the mutant it kills.
use epistemologicant_argument::*;
use std::collections::BTreeSet;

fn set(xs: &[&'static str]) -> BTreeSet<&'static str> {
    xs.iter().copied().collect()
}

#[test]
fn len_and_is_empty_follow_the_arguments() {
    let mut f = ArgumentationFramework::new();
    assert!(f.is_empty()); // kills is_empty -> false
    assert_eq!(f.len(), 0); // kills len -> 1
    f.add_argument("a");
    f.add_argument("b");
    assert!(!f.is_empty()); // kills is_empty -> true
    assert_eq!(f.len(), 2); // kills len -> 0 and len -> 1
}

#[test]
fn two_attackers_of_one_target_make_the_stable_extension() {
    // a and b both attack c. {a, b} is the only stable set. Combining target masks with xor instead
    // of or would cancel c out of "attacked by {a, b}" and lose it.
    let mut f = ArgumentationFramework::new();
    for x in ["a", "b", "c"] {
        f.add_argument(x);
    }
    f.add_attack("a", "c").unwrap();
    f.add_attack("b", "c").unwrap();
    let stable = f.extensions(Semantics::Stable).unwrap();
    assert_eq!(stable, vec![set(&["a", "b"])]); // kills `|` -> `^` in the attacked fold
}

#[test]
fn explain_distinguishes_unattacked_from_defended() {
    let mut f = ArgumentationFramework::new();
    for x in ["a", "b", "c"] {
        f.add_argument(x);
    }
    f.add_attack("a", "b").unwrap();
    f.add_attack("b", "c").unwrap();
    // c is attacked by b, but b is out, so c is in and is NOT "unattacked".
    let v = f.explain(&"c").unwrap();
    assert_eq!(v.value, Label::In);
    let note = &v.reasons[0].note;
    assert!(note.contains("every attacker is out"), "{note}"); // kills guard -> true
    assert!(!note.contains("unattacked"), "{note}");
    let a = f.explain(&"a").unwrap();
    assert!(a.reasons[0].note.contains("unattacked"));
}

#[test]
fn credulous_acceptance_is_false_for_an_argument_in_no_extension() {
    let mut f = ArgumentationFramework::new();
    f.add_argument("a");
    f.add_attack("a", "a").unwrap(); // self-attacker: in no complete/preferred/stable set
    let v = f.credulously_accepted(Semantics::Preferred, &"a").unwrap();
    assert!(!v.value); // kills `n > 0` -> `n >= 0`
}
