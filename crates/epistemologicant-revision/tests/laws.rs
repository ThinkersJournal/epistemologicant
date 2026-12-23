//! The AGM-style postulates as property tests against the propositional reference logic, plus the fixed
//! cases, including the one where Recovery fails (it must, on bases).
use epistemologicant_revision::*;
use proptest::prelude::*;

fn p(s: &str) -> Prop {
    Prop::atom(s)
}

fn prop() -> impl Strategy<Value = Prop> {
    let leaf = prop_oneof![Just(p("a")), Just(p("b")), Just(p("c"))];
    leaf.prop_recursive(3, 12, 2, |inner| {
        prop_oneof![
            inner.clone().prop_map(|x| x.not()),
            (inner.clone(), inner.clone()).prop_map(|(x, y)| x.and(y)),
            (inner.clone(), inner.clone()).prop_map(|(x, y)| x.or(y)),
            (inner.clone(), inner).prop_map(|(x, y)| x.imp(y)),
        ]
    })
}

fn base() -> impl Strategy<Value = Base<usize, Prop>> {
    proptest::collection::vec((prop(), 0u32..4), 0..6).prop_map(|items| {
        let mut b = Base::new();
        for (i, (f, r)) in items.into_iter().enumerate() {
            b.insert(i, f, r).unwrap();
        }
        b
    })
}

fn formulas<I: Ord + Clone + std::fmt::Debug>(b: &Base<I, Prop>) -> Vec<Prop> {
    b.ids()
        .iter()
        .map(|i| b.get(i).unwrap().0.clone())
        .collect()
}

fn bottom() -> Prop {
    p("a").and(p("a").not())
}

proptest! {
    #[test]
    fn contract_success_inclusion_vacuity(b in base(), f in prop()) {
        let l = PropLogic;
        let v = contract(&l, &b, &f).unwrap();
        // Inclusion: nothing new appears.
        prop_assert!(v.value.ids().iter().all(|i| b.contains(i)));
        let tautology = l.entails(&[], &f);
        let followed = l.entails(&formulas(&b), &f);
        if !tautology {
            // Success: the formula no longer follows.
            prop_assert!(!l.entails(&formulas(&v.value), &f));
        }
        if !followed {
            // Vacuity: nothing was removed.
            prop_assert_eq!(&v.value, &b);
        }
    }

    #[test]
    fn contract_drops_only_what_was_needed(b in base(), f in prop()) {
        let l = PropLogic;
        let v = contract(&l, &b, &f).unwrap();
        if l.entails(&[], &f) { return Ok(()); }
        for id in b.ids() {
            if !v.value.contains(&id) {
                // Giving any dropped item back makes the formula follow again.
                let mut with = v.value.clone();
                let (g, r) = b.get(&id).unwrap();
                with.insert(id, g.clone(), r).unwrap();
                prop_assert!(l.entails(&formulas(&with), &f), "dropped {id} was not needed");
            }
        }
    }

    #[test]
    fn revise_success_and_consistency(b in base(), f in prop()) {
        let l = PropLogic;
        if l.entails(&[], &f.clone().not()) { return Ok(()); } // f is a contradiction: refused, tested below
        let v = revise(&l, &b, 100, f.clone(), 9).unwrap();
        let fs = formulas(&v.value);
        prop_assert!(l.entails(&fs, &f), "success: revised base entails f");
        prop_assert!(!l.entails(&fs, &bottom()), "consistency: f is consistent, so the result is");
    }

    #[test]
    fn extensionality(b in base(), f in prop()) {
        // Logically equivalent formulas contract alike.
        let l = PropLogic;
        let g = f.clone().not().not();
        prop_assert_eq!(contract(&l, &b, &f).unwrap().value, contract(&l, &b, &g).unwrap().value);
    }
}

#[test]
fn recovery_fails_on_bases() {
    // Base {p, q}. Contract by p-or-q: both items are kernels on their own, so both go.
    let l = PropLogic;
    let mut b = Base::new();
    b.insert("p", p("p"), 1).unwrap();
    b.insert("q", p("q"), 1).unwrap();
    let pq = p("p").or(p("q"));
    let c = contract(&l, &b, &pq).unwrap().value;
    assert!(c.is_empty());
    // Recovery would say: expanding by the contracted formula gives back everything held. It does not.
    let back = expand(&c, "pq", pq, 1).unwrap().value;
    assert!(!l.entails(&formulas(&back), &p("p")));
}

#[test]
fn lowest_rank_goes_and_ties_are_reported() {
    let l = PropLogic;
    let mut b = Base::new();
    b.insert("rain", p("rain"), 3).unwrap();
    b.insert("rule", p("rain").imp(p("wet")), 1).unwrap();
    // Contract "wet": kernel {rain, rule}; the rule is lower, so it goes.
    let v = contract(&l, &b, &p("wet")).unwrap();
    assert!(v.value.contains(&"rain") && !v.value.contains(&"rule"));
    assert!(
        v.reasons
            .iter()
            .any(|r| r.rule == "revision.dropped" && r.note.contains("\"rule\""))
    );
    // Equal ranks: the smaller id goes and the reason names the tie.
    let mut t = Base::new();
    t.insert("x", p("rain"), 2).unwrap();
    t.insert("y", p("rain").imp(p("wet")), 2).unwrap();
    let v = contract(&l, &t, &p("wet")).unwrap();
    assert!(!v.value.contains(&"x") && v.value.contains(&"y"));
    assert!(v.reasons.iter().any(|r| r.note.contains("TIE")));
}

#[test]
fn contradiction_and_duplicates_are_refused() {
    let l = PropLogic;
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("p", p("p"), 1).unwrap();
    assert!(revise(&l, &b, "x", bottom(), 1).is_err());
    assert!(revise(&l, &b, "p", p("q"), 1).is_err());
    assert!(expand(&b, "p", p("q"), 1).is_err());
}

#[test]
fn the_contradiction_error_says_what_is_wrong() {
    let l = PropLogic;
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("p", p("p"), 1).unwrap();
    let text = revise(&l, &b, "x", bottom(), 1).unwrap_err().to_string();
    assert!(text.starts_with("bad parameter: "), "{text}");
    assert!(
        text.ends_with("contradicts itself, so revision cannot add it"),
        "{text}"
    );
}

#[test]
fn tautology_cannot_be_contracted() {
    let l = PropLogic;
    let mut b = Base::new();
    b.insert(1, p("p"), 1).unwrap();
    let taut = p("p").or(p("p").not());
    let v = contract(&l, &b, &taut).unwrap();
    assert_eq!(v.value, b);
    assert_eq!(v.reasons[0].rule, "revision.contract.tautology");
}

#[test]
fn too_many_items_or_atoms_are_refused() {
    let l = PropLogic;
    let mut b = Base::new();
    for i in 0..(MAX_ITEMS + 1) {
        b.insert(i, p("a"), 1).unwrap();
    }
    assert!(contract(&l, &b, &p("a")).is_err());
    let mut big = Base::new();
    for i in 0..(MAX_ATOMS + 1) {
        big.insert(i, p(&format!("x{i}")), 1).unwrap();
    }
    assert!(l.check(&big, &p("x0")).is_err());
}

#[test]
fn a_duplicate_id_is_a_duplicate_item_error() {
    let l = PropLogic;
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("p", p("p"), 1).unwrap();
    assert!(matches!(
        b.insert("p", p("q"), 1),
        Err(EpError::DuplicateItem(_))
    ));
    assert!(matches!(
        expand(&b, "p", p("q"), 1),
        Err(EpError::DuplicateItem(_))
    ));
    assert!(matches!(
        revise(&l, &b, "p", p("q"), 1),
        Err(EpError::DuplicateItem(_))
    ));
}

#[test]
fn a_contradiction_and_too_many_items_or_atoms_are_bad_params() {
    let l = PropLogic;
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("p", p("p"), 1).unwrap();
    assert!(matches!(
        revise(&l, &b, "x", bottom(), 1),
        Err(EpError::BadParam(_))
    ));
    let mut many = Base::new();
    for i in 0..(MAX_ITEMS + 1) {
        many.insert(i, p("a"), 1).unwrap();
    }
    assert!(matches!(
        contract(&l, &many, &p("a")),
        Err(EpError::BadParam(_))
    ));
    let mut big = Base::new();
    for i in 0..(MAX_ATOMS + 1) {
        big.insert(i, p(&format!("x{i}")), 1).unwrap();
    }
    assert!(matches!(l.check(&big, &p("x0")), Err(EpError::BadParam(_))));
}
