//! `Policy::RankFirst`: the properties it is held to, written before the code. Design: `docs/DESIGN-REVISION-ITERATED.md`
//! ("Next slice"). No claim is made that any policy satisfies a Darwiche-Pearl postulate.
use epistemologicant_revision::*;

fn p() -> Prop {
    Prop::atom("p")
}
fn q() -> Prop {
    Prop::atom("q")
}

fn held_ids(s: &State<&'static str, Prop>) -> Vec<&'static str> {
    s.held_with(&PropLogic, Policy::RankFirst)
        .unwrap()
        .value
        .ids()
}

#[test]
fn the_higher_rank_wins_whatever_the_assertion_order() {
    let mut a = State::new();
    a.assert("p", p(), 5).unwrap();
    a.assert("not-p", p().not(), 2).unwrap();
    let mut b = State::new();
    b.assert("not-p", p().not(), 2).unwrap();
    b.assert("p", p(), 5).unwrap();
    assert_eq!(held_ids(&a), vec!["p"]);
    assert_eq!(held_ids(&b), vec!["p"]);
    // the replay, by contrast, lets the later input win
    assert_eq!(a.held(&PropLogic).unwrap().value.ids(), vec!["not-p"]);
}

fn permutations(items: Vec<(&'static str, Prop, u32)>) -> Vec<Vec<(&'static str, Prop, u32)>> {
    if items.len() <= 1 {
        return vec![items];
    }
    let mut out = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.clone();
        let one = rest.remove(i);
        for mut tail in permutations(rest) {
            tail.insert(0, one.clone());
            out.push(tail);
        }
    }
    out
}

#[test]
fn with_distinct_ranks_every_ordering_of_the_same_inputs_holds_the_same_items() {
    let inputs = vec![
        ("a", p(), 4),
        ("b", p().not(), 1),
        ("c", p().imp(q()), 3),
        ("d", q().not(), 2),
    ];
    let mut seen = std::collections::BTreeSet::new();
    let orders = permutations(inputs);
    assert_eq!(orders.len(), 24);
    for order in orders {
        let mut s = State::new();
        for (id, f, r) in order {
            s.assert(id, f, r).unwrap();
        }
        seen.insert(held_ids(&s));
    }
    // p and p -> q are kept; not-q clashes with them and not-p clashes with p
    assert_eq!(seen, [vec!["a", "c"]].into_iter().collect());
}

#[test]
fn with_equal_ranks_the_later_assertion_wins() {
    let mut a = State::new();
    a.assert("p", p(), 3).unwrap();
    a.assert("not-p", p().not(), 3).unwrap();
    assert_eq!(held_ids(&a), vec!["not-p"]);
    let mut b = State::new();
    b.assert("not-p", p().not(), 3).unwrap();
    b.assert("p", p(), 3).unwrap();
    assert_eq!(held_ids(&b), vec!["p"]);
}

#[test]
fn the_held_items_never_entail_the_negation_of_one_of_themselves() {
    let mut s = State::new();
    s.assert("a", p(), 5).unwrap();
    s.assert("b", p().not(), 4).unwrap();
    s.assert("c", p().imp(q()), 3).unwrap();
    s.assert("d", q().not(), 3).unwrap();
    s.assert("e", q().or(p().not()), 1).unwrap();
    let held = s.held_with(&PropLogic, Policy::RankFirst).unwrap().value;
    let formulas: Vec<Prop> = held
        .ids()
        .iter()
        .map(|i| held.get(i).unwrap().0.clone())
        .collect();
    assert!(!formulas.is_empty());
    for f in &formulas {
        assert!(
            !PropLogic.entails(&formulas, &PropLogic.negate(f)),
            "{f:?} is contradicted by the held set"
        );
    }
}

#[test]
fn retracting_the_displacer_brings_the_item_back() {
    let mut s = State::new();
    s.assert("p", p(), 2).unwrap();
    s.assert("not-p", p().not(), 6).unwrap();
    assert_eq!(held_ids(&s), vec!["not-p"]);
    s.retract(&"not-p").unwrap();
    assert_eq!(held_ids(&s), vec!["p"]);
}

#[test]
fn every_logged_item_is_held_or_dormant_and_a_dormant_one_has_a_reason() {
    let mut s = State::new();
    s.assert("a", p(), 5).unwrap();
    s.assert("b", p().not(), 4).unwrap();
    s.assert("c", q(), 3).unwrap();
    let held = held_ids(&s);
    let dormant = s.dormant_with(&PropLogic, Policy::RankFirst).unwrap();
    let mut all: Vec<&str> = held.clone();
    all.extend(dormant.iter().map(|(i, _)| *i));
    all.sort();
    assert_eq!(all, vec!["a", "b", "c"]);
    assert_eq!(dormant.len(), 1);
    assert_eq!(dormant[0].0, "b");
    assert!(!dormant[0].1.is_empty(), "a dormant item names why");
    assert!(dormant[0].1.contains("\"b\""), "{}", dormant[0].1);
}

#[test]
fn a_self_contradicting_input_is_refused_as_revise_refuses_it() {
    let mut s = State::new();
    s.assert("x", p().and(p().not()), 3).unwrap();
    assert!(matches!(
        s.held_with(&PropLogic, Policy::RankFirst),
        Err(EpError::BadParam(_))
    ));
}

#[test]
fn more_than_sixteen_items_are_refused_as_contract_refuses_them() {
    let mut s: State<String, Prop> = State::new();
    for i in 0..17 {
        s.assert(format!("i{i}"), Prop::atom(&format!("a{i}")), 1)
            .unwrap();
    }
    assert!(matches!(
        s.held_with(&PropLogic, Policy::RankFirst),
        Err(EpError::BadParam(_))
    ));
}

#[test]
fn the_replay_policy_is_exactly_held() {
    let mut s = State::new();
    s.assert("a", p(), 5).unwrap();
    s.assert("b", p().not(), 4).unwrap();
    assert_eq!(
        s.held_with(&PropLogic, Policy::Replay).unwrap().value,
        s.held(&PropLogic).unwrap().value
    );
}
