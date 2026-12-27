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

/// Smoke test only: it cannot fail for any deterministic code, so it is not the determinism check (that is
/// `the_held_set_follows_assertion_order_and_repeats`).
#[test]
fn smoke_the_same_log_twice_gives_the_same_held_set() {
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

/// Expectation fixed from the spec before any run. `docs/DESIGN-REVISION.md` line 21: "`revise(base, f)` by the
/// **Levi identity** (contract by the negation of `f`, then expand by `f`)", and line 27 lists Success ("`f`
/// follows after revise"). `held` replays each input through `revise`, so at its own step each input is held and
/// whatever clashes with it in the kernel is the only thing that gives way; the input itself
/// is never contracted. So the later of two clashing inputs is held, whatever the ranks: `p`@1 then `not-p`@3
/// holds `not-p`; `not-p`@3 then `p`@1 holds `p`. A different output is a finding about the code or the note,
/// not a reason to edit this test.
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

/// Dormant items (design note, shape item 2): a dropped item stays in the state with the reason it was dropped.
#[test]
fn a_displaced_item_is_dormant_with_a_dropped_reason() {
    let mut s = State::new();
    s.assert("p", p(), 1).unwrap();
    s.assert("not-p", p().not(), 3).unwrap();
    let d = s.dormant(&PropLogic).unwrap();
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].0, "p");
    assert!(d[0].1.contains("dropped"), "note was {:?}", d[0].1);
}

/// Written for the one mutation miss in the first run on `state.rs` (`&&` to `||` when finding an item's note):
/// with two displaced items, each must carry its own dropped note, not the first one found.
#[test]
fn each_dormant_item_carries_its_own_dropped_note() {
    let mut s = State::new();
    s.assert("a", p(), 1).unwrap();
    s.assert("b", Prop::atom("q"), 1).unwrap();
    s.assert("not-a", p().not(), 3).unwrap();
    s.assert("not-b", Prop::atom("q").not(), 3).unwrap();
    let d = s.dormant(&PropLogic).unwrap();
    assert_eq!(d.len(), 2);
    for (id, note) in &d {
        assert!(
            note.starts_with(&format!("{id:?} dropped")),
            "note for {id:?} was {note:?}"
        );
    }
}

#[test]
fn nothing_is_dormant_when_nothing_clashes() {
    let mut s = State::new();
    s.assert("p", p(), 1).unwrap();
    s.assert("q", Prop::atom("q"), 1).unwrap();
    assert!(s.dormant(&PropLogic).unwrap().is_empty());
}

#[test]
fn held_and_dormant_partition_the_log() {
    let mut s = State::new();
    s.assert("p", p(), 1).unwrap();
    s.assert("q", Prop::atom("q"), 2).unwrap();
    s.assert("not-p", p().not(), 3).unwrap();
    let mut all: Vec<&str> = s.held(&PropLogic).unwrap().value.ids();
    all.extend(s.dormant(&PropLogic).unwrap().into_iter().map(|(i, _)| i));
    all.sort();
    let mut logged: Vec<&str> = s.items().iter().map(|(i, _, _)| **i).collect();
    logged.sort();
    assert_eq!(all, logged);
}

#[test]
fn retracting_the_displacer_leaves_nothing_dormant() {
    let mut s = State::new();
    s.assert("p", p(), 1).unwrap();
    s.assert("not-p", p().not(), 3).unwrap();
    s.retract(&"not-p").unwrap();
    assert!(s.dormant(&PropLogic).unwrap().is_empty());
}
