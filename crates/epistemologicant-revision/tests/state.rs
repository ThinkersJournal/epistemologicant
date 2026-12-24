//! The remembering `State`: tests written first. Data and design reading: `docs/DESIGN-REVISION-ITERATED.md`.
use epistemologicant_revision::*;

fn p() -> Prop {
    Prop::atom("p")
}

#[test]
fn an_asserted_item_is_held() {
    let mut s = State::new();
    s.assert("p", p(), 2).unwrap();
    assert_eq!(s.held(&PropLogic).unwrap().value.ids(), vec!["p"]);
}

#[test]
fn a_higher_ranked_contradiction_displaces_and_retracting_it_brings_the_item_back() {
    let mut s = State::new();
    s.assert("p", p(), 1).unwrap();
    s.assert("not-p", p().not(), 3).unwrap();
    assert_eq!(s.held(&PropLogic).unwrap().value.ids(), vec!["not-p"]);
    s.retract(&"not-p").unwrap();
    assert_eq!(s.held(&PropLogic).unwrap().value.ids(), vec!["p"]);
}

#[test]
fn a_displaced_item_stays_in_the_log() {
    let mut s = State::new();
    s.assert("p", p(), 1).unwrap();
    s.assert("not-p", p().not(), 3).unwrap();
    let ids: Vec<_> = s.items().iter().map(|(i, _, _)| **i).collect();
    assert_eq!(ids, vec!["p", "not-p"]);
}

#[test]
fn a_duplicate_id_is_refused_and_leaves_the_log_unchanged() {
    let mut s = State::new();
    s.assert("p", p(), 1).unwrap();
    assert!(s.assert("p", p().not(), 2).is_err());
    assert_eq!(s.items().len(), 1);
}

#[test]
fn retracting_an_unknown_id_is_an_error() {
    let mut s: State<&str, Prop> = State::new();
    assert!(s.retract(&"nope").is_err());
}

#[test]
fn the_same_log_gives_the_same_held_set() {
    let build = || {
        let mut s = State::new();
        s.assert("p", p(), 1).unwrap();
        s.assert("q", Prop::atom("q"), 1).unwrap();
        s.assert("not-p", p().not(), 2).unwrap();
        s
    };
    let (x, y) = (build(), build());
    assert_eq!(
        x.held(&PropLogic).unwrap().value.ids(),
        y.held(&PropLogic).unwrap().value.ids()
    );
}

#[test]
fn retracting_an_already_retracted_id_is_an_error() {
    let mut s = State::new();
    s.assert("p", p(), 1).unwrap();
    s.retract(&"p").unwrap();
    assert!(s.retract(&"p").is_err());
    assert!(s.items().is_empty());
}

/// The held set follows assertion order, not rank alone: the same two items asserted in the other order
/// give the other answer (the later input wins the clash here), and each order always gives the same one.
/// Written before it was run: if the first run disagrees, the expectation below is wrong and is corrected
/// from the output, with the reason.
#[test]
fn the_held_set_follows_assertion_order_and_repeats() {
    let held = |first_is_p: bool| {
        let mut s = State::new();
        if first_is_p {
            s.assert("p", p(), 1).unwrap();
            s.assert("not-p", p().not(), 3).unwrap();
        } else {
            s.assert("not-p", p().not(), 3).unwrap();
            s.assert("p", p(), 1).unwrap();
        }
        s.held(&PropLogic).unwrap().value.ids()
    };
    for _ in 0..20 {
        assert_eq!(held(true), vec!["not-p"]);
        assert_eq!(held(false), vec!["p"]);
    }
}
