//! Tests written to kill specific mutants (candidates, before the cargo-mutants run reports): accessors,
//! size boundaries, each connective, kernel order and minimality, and the "give back what was not needed" pass.
use epistemologicant_revision::*;

fn p(s: &str) -> Prop {
    Prop::atom(s)
}

#[test]
fn base_accessors_report_what_is_held() {
    let mut b: Base<&str, Prop> = Base::new();
    assert!(b.is_empty());
    assert_eq!(b.len(), 0);
    b.insert("x", p("a"), 7).unwrap();
    b.insert("y", p("b"), 2).unwrap();
    assert!(!b.is_empty());
    assert_eq!(b.len(), 2);
    assert!(b.contains(&"x") && !b.contains(&"z"));
    assert_eq!(b.get(&"x"), Some((&p("a"), 7)));
    assert_eq!(b.get(&"z"), None);
    assert_eq!(b.ids(), vec!["x", "y"]);
}

#[test]
fn exactly_the_limit_is_allowed() {
    let l = PropLogic;
    let mut b = Base::new();
    for i in 0..MAX_ITEMS {
        b.insert(i, p("a"), 1).unwrap();
    }
    // every item alone entails "a": 16 kernels of one, all removed
    let v = contract(&l, &b, &p("a")).unwrap();
    assert!(v.value.is_empty());
    let mut atoms = Base::new();
    for i in 0..MAX_ATOMS {
        atoms.insert(i, p(&format!("x{i}")), 1).unwrap();
    }
    assert!(l.check(&atoms, &p("x0")).is_ok());
    assert!(l.entails(&[p("x0")], &p("x0")));
}

#[test]
fn each_connective_means_what_it_says() {
    let l = PropLogic;
    let (a, b) = (p("a"), p("b"));
    assert!(l.entails(&[a.clone().and(b.clone())], &a));
    assert!(!l.entails(std::slice::from_ref(&a), &a.clone().and(b.clone())));
    assert!(l.entails(std::slice::from_ref(&a), &a.clone().or(b.clone())));
    assert!(!l.entails(&[a.clone().or(b.clone())], &a));
    assert!(l.entails(&[a.clone(), a.clone().imp(b.clone())], &b));
    assert!(l.entails(std::slice::from_ref(&b), &a.clone().imp(b.clone())));
    assert!(!l.entails(&[a.clone().imp(b.clone())], &b));
    assert!(!l.entails(&[a.clone().imp(b.clone())], &a));
    assert!(l.entails(&[a.clone().not()], &a.clone().imp(b.clone())));
    assert!(!l.entails(&[a.clone().not()], &a));
    assert!(l.entails(&[], &a.clone().or(a.clone().not())));
    assert!(!l.entails(&[], &a));
    assert_eq!(l.negate(&a), a.not());
}

#[test]
fn kernels_are_minimal_and_in_a_fixed_order() {
    let l = PropLogic;
    let mut b = Base::new();
    b.insert("a", p("p"), 1).unwrap();
    b.insert("b", p("q"), 1).unwrap();
    b.insert("c", p("p").and(p("q")), 1).unwrap();
    let ks = kernels(&l, &b, &p("p").and(p("q"))).unwrap();
    assert_eq!(ks, vec![vec!["c"], vec!["a", "b"]]);
}

#[test]
fn an_item_removed_early_is_given_back_when_a_later_removal_covers_it() {
    // f = q. Kernels: {a,b} and {b,d}. The first removes a (rank 1), the second removes b (rank 2);
    // removing b alone already cuts both, so a is given back.
    let l = PropLogic;
    let mut base = Base::new();
    base.insert("a", p("p"), 1).unwrap();
    base.insert("b", p("p").or(p("r")).imp(p("q")), 2).unwrap();
    base.insert("d", p("r"), 3).unwrap();
    let f = p("q");
    assert_eq!(
        kernels(&l, &base, &f).unwrap(),
        vec![vec!["a", "b"], vec!["b", "d"]]
    );
    let v = contract(&l, &base, &f).unwrap();
    assert_eq!(v.value.ids(), vec!["a", "d"]);
    assert!(
        v.reasons
            .iter()
            .any(|r| r.rule == "revision.kept" && r.note.contains("not needed"))
    );
    assert!(
        v.reasons
            .iter()
            .any(|r| r.rule == "revision.dropped" && r.note.contains("\"b\""))
    );
}

#[test]
fn revise_keeps_both_reason_lists_in_order() {
    let l = PropLogic;
    let mut b = Base::new();
    b.insert("rain", p("rain"), 3).unwrap();
    b.insert("rule", p("rain").imp(p("wet")), 1).unwrap();
    let v = revise(&l, &b, "dry", p("wet").not(), 5).unwrap();
    let rules: Vec<&str> = v.reasons.iter().map(|r| r.rule).collect();
    assert_eq!(
        rules,
        vec!["revision.kept", "revision.dropped", "revision.expand"]
    );
    assert_eq!(v.value.get(&"dry").unwrap().1, 5);
}

#[test]
fn kernels_of_equal_size_come_in_id_order_not_numeric_order() {
    // ids a,b,c,d; f = p and q. Kernels are one p-item with one q-item. By ids: ac, ad, bc, bd.
    let l = PropLogic;
    let mut b = Base::new();
    b.insert("a", p("p"), 1).unwrap();
    b.insert("b", p("p"), 1).unwrap();
    b.insert("c", p("q"), 1).unwrap();
    b.insert("d", p("q"), 1).unwrap();
    let ks = kernels(&l, &b, &p("p").and(p("q"))).unwrap();
    assert_eq!(
        ks,
        vec![
            vec!["a", "c"],
            vec!["a", "d"],
            vec!["b", "c"],
            vec!["b", "d"]
        ]
    );
}
