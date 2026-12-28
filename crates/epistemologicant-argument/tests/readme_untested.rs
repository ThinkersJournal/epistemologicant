//! README sentences of this crate that had no test of their own.

use epistemologicant_argument::*;

fn chain(n: usize) -> ArgumentationFramework<usize> {
    // 0 attacks 1 attacks 2 ... : a long chain, grounded labelling alternates
    let mut f = ArgumentationFramework::new();
    for i in 0..n {
        f.add_argument(i);
    }
    for i in 1..n {
        f.add_attack(i - 1, i).unwrap();
    }
    f
}

#[test]
fn twenty_one_arguments_are_refused_by_the_three_enumerating_semantics_at_once() {
    let f = chain(21);
    for s in [Semantics::Complete, Semantics::Preferred, Semantics::Stable] {
        assert_eq!(
            f.extensions(s),
            Err(EpError::TooLarge {
                arguments: 21,
                limit: 20
            }),
            "{s:?}"
        );
    }
}

#[test]
fn twenty_arguments_are_still_enumerated() {
    let f = chain(20);
    assert!(f.extensions(Semantics::Preferred).is_ok());
    assert!(f.extensions(Semantics::Complete).is_ok());
    assert!(f.extensions(Semantics::Stable).is_ok());
}

#[test]
fn grounded_extensions_explain_and_grounded_have_no_size_limit() {
    let f = chain(40);
    let ex = f.extensions(Semantics::Grounded).unwrap();
    assert_eq!(ex.len(), 1);
    // 0 is unattacked and In, so 1 is Out, 2 is In, ...
    assert!(ex[0].contains(&0) && !ex[0].contains(&1) && ex[0].contains(&2));
    assert_eq!(ex[0].len(), 20);
    let g = f.grounded();
    assert_eq!(g.len(), 40);
    assert_eq!(g[&39], Label::Out);
    assert_eq!(f.explain(&39).unwrap().value, Label::Out);
}

#[test]
fn a_refused_attack_leaves_the_framework_unchanged() {
    let mut f = ArgumentationFramework::new();
    f.add_argument("a");
    f.add_argument("b");
    f.add_attack("b", "a").unwrap();
    let before = (
        f.len(),
        f.grounded(),
        f.extensions(Semantics::Complete).unwrap(),
    );
    assert!(matches!(
        f.add_attack("a", "zzz"),
        Err(EpError::UnknownItem(_))
    ));
    assert!(matches!(
        f.add_attack("zzz", "a"),
        Err(EpError::UnknownItem(_))
    ));
    let after = (
        f.len(),
        f.grounded(),
        f.extensions(Semantics::Complete).unwrap(),
    );
    assert_eq!(before, after);
    // the unknown name was not added as an argument either
    assert!(f.add_argument("zzz"));
}

#[test]
fn add_argument_says_whether_the_argument_was_new() {
    let mut f = ArgumentationFramework::new();
    assert!(f.add_argument("a"));
    assert!(!f.add_argument("a"));
    assert_eq!(f.len(), 1);
}

#[test]
fn the_odd_cycle_decides_nothing_and_has_no_stable_extension() {
    let mut f = ArgumentationFramework::new();
    for a in ["a", "b", "c"] {
        f.add_argument(a);
    }
    f.add_attack("a", "b").unwrap();
    f.add_attack("b", "c").unwrap();
    f.add_attack("c", "a").unwrap();
    assert!(f.grounded().values().all(|l| *l == Label::Undecided));
    assert_eq!(
        f.extensions(Semantics::Complete).unwrap(),
        vec![std::collections::BTreeSet::new()]
    );
    assert_eq!(
        f.extensions(Semantics::Preferred).unwrap(),
        vec![std::collections::BTreeSet::new()]
    );
    assert!(f.extensions(Semantics::Stable).unwrap().is_empty());
}

// Weak-test list: in a two-cycle both arguments are Undecided, and each one's explanation names the other.
#[test]
fn in_a_two_cycle_each_argument_is_undecided_and_names_the_other() {
    let mut f = ArgumentationFramework::new();
    f.add_argument("a");
    f.add_argument("b");
    f.add_attack("a", "b").unwrap();
    f.add_attack("b", "a").unwrap();
    for (me, other) in [("a", "b"), ("b", "a")] {
        let v = f.explain(&me).unwrap();
        assert_eq!(v.value, Label::Undecided, "{me}");
        assert_eq!(v.reasons[0].rule, "argument.undecided", "{me}");
        assert!(
            v.reasons[0].note.contains(&format!("\"{other}\"")),
            "{me}: {}",
            v.reasons[0].note
        );
    }
    assert_eq!(f.extensions(Semantics::Preferred).unwrap().len(), 2);
}
