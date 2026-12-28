//! README sentences the 2026-12-26 claims census found no test for. Each expectation was written from the
//! README text (and the cold readers' recorded outputs) before the test was first run.
use epistemologicant_revision::*;

fn p(s: &str) -> Prop {
    Prop::atom(s)
}

fn ids(b: &Base<&'static str, Prop>) -> Vec<&'static str> {
    b.ids().into_iter().collect()
}

// README: a new sentence always wins, whatever the ranks.
#[test]
fn a_new_sentence_wins_even_at_a_lower_rank_than_everything_it_displaces() {
    let l = PropLogic;
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("rain", p("rain"), 9).unwrap();
    b.insert("rule", p("rain").imp(p("wet")), 9).unwrap();
    let v = revise(&l, &b, "dry", p("wet").not(), 1).unwrap();
    assert!(v.value.contains(&"dry"));
    assert_eq!(
        v.value.len(),
        2,
        "one old item was given up, not the new one"
    );
}

// README: each revise looks only at the base it is given; a later revision can drop an earlier one's item.
#[test]
fn a_later_revision_can_drop_an_item_an_earlier_one_added() {
    let l = PropLogic;
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("m", p("p").imp(p("q")), 6).unwrap();
    let v1 = revise(&l, &b, "n", p("q").not(), 1).unwrap();
    assert_eq!(ids(&v1.value), vec!["m", "n"]);
    let v2 = revise(&l, &v1.value, "o", p("q"), 1).unwrap();
    assert_eq!(ids(&v2.value), vec!["m", "o"], "n (rank 1) gives way to o");
    assert!(
        v2.reasons
            .iter()
            .any(|r| r.note == "\"n\" dropped: lowest rank 1 in kernel [\"n\"]")
    );
}

// README: ties among three or more items take the smallest id.
#[test]
fn a_three_way_tie_takes_the_smallest_id() {
    let l = PropLogic;
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("a1", p("p"), 2).unwrap();
    b.insert("a2", p("q"), 2).unwrap();
    b.insert("a3", p("p").and(p("q")).imp(p("r")), 2).unwrap();
    let v = contract(&l, &b, &p("r")).unwrap();
    assert_eq!(ids(&v.value), vec!["a2", "a3"]);
    assert!(v.reasons.iter().any(|r| r.note
        == "\"a1\" dropped: lowest rank 2 in kernel [\"a1\", \"a2\", \"a3\"]; TIE at rank 2 among [\"a1\", \"a2\", \"a3\"], took the smallest id"));
}

// README: the two rules that leave the base unchanged, with their notes.
#[test]
fn contracting_a_tautology_or_an_absent_formula_changes_nothing_and_says_so() {
    let l = PropLogic;
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("k", p("p"), 1).unwrap();
    let t = p("p").or(p("p").not());
    let v = contract(&l, &b, &t).unwrap();
    assert_eq!(v.value, b);
    assert_eq!(v.reasons.len(), 1);
    assert_eq!(v.reasons[0].rule.to_string(), "revision.contract.tautology");
    assert_eq!(
        v.reasons[0].note,
        format!("{t:?} follows from nothing at all; it cannot be contracted, base unchanged")
    );
    let v = contract(&l, &b, &p("q")).unwrap();
    assert_eq!(v.value, b);
    assert_eq!(v.reasons.len(), 1);
    assert_eq!(v.reasons[0].rule.to_string(), "revision.contract.vacuous");
    assert_eq!(
        v.reasons[0].note,
        format!(
            "{:?} does not follow from the base; nothing removed",
            p("q")
        )
    );
}

// README: the error messages.
#[test]
fn the_error_messages_read_as_the_readme_gives_them() {
    let l = PropLogic;
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("x", p("x"), 1).unwrap();
    let dup = b.insert("x", p("y"), 1).unwrap_err();
    assert_eq!(dup.to_string(), "evidence item added twice: \"x\"");
    let c = p("p").and(p("p").not());
    let e = revise(&l, &b, "bad", c.clone(), 1).unwrap_err();
    assert_eq!(
        e.to_string(),
        format!("bad parameter: {c:?} contradicts itself, so revision cannot add it")
    );
    let mut big: Base<usize, Prop> = Base::new();
    for i in 0..17 {
        big.insert(i, p("a"), 1).unwrap();
    }
    let e = contract(&l, &big, &p("a")).unwrap_err();
    assert_eq!(
        e.to_string(),
        "bad parameter: 17 items; kernels are enumerated exhaustively, at most 16"
    );
    let mut wide: Base<&str, Prop> = Base::new();
    let mut f = p("a0");
    for i in 1..18 {
        f = f.and(p(&format!("a{i}")));
    }
    wide.insert("w", f.clone(), 1).unwrap();
    let e = l.check(&wide, &f).unwrap_err();
    assert_eq!(
        e.to_string(),
        "bad parameter: 18 atoms; truth tables are limited to 16"
    );
}

// README (State paragraph): retract removes the item from the log, so `items()` no longer lists it; the two
// retract failures and the duplicate failure have the messages the README gives.
#[test]
fn state_items_and_errors_read_as_the_readme_gives_them() {
    let mut s: State<&str, Prop> = State::new();
    s.assert("a", p("a"), 1).unwrap();
    s.assert("b", p("b"), 2).unwrap();
    let dup = s.assert("a", p("x"), 1).unwrap_err();
    assert_eq!(dup.to_string(), "evidence item added twice: \"a\"");
    s.retract(&"a").unwrap();
    let listed: Vec<(&str, u32)> = s.items().into_iter().map(|(i, _, r)| (*i, r)).collect();
    assert_eq!(listed, vec![("b", 2)]);
    let again = s.retract(&"a").unwrap_err();
    assert_eq!(again.to_string(), "no such evidence item: \"a\"");
    let unknown = s.retract(&"zz").unwrap_err();
    assert_eq!(unknown.to_string(), "no such evidence item: \"zz\"");
    let v = s.held(&PropLogic).unwrap();
    assert_eq!(v.value.ids(), vec!["b"]);
    let dormant: Vec<(&str, String)> = s.dormant(&PropLogic).unwrap();
    assert!(dormant.is_empty());
}

// README (State paragraph): `held(..).reasons` is the concatenation of every replay step's reasons.
#[test]
fn held_reasons_are_every_replay_steps_reasons_in_order() {
    let mut s: State<&str, Prop> = State::new();
    s.assert("a", p("a"), 5).unwrap();
    s.assert("ab", p("a").imp(p("b")), 4).unwrap();
    let rules: Vec<String> = s
        .held(&PropLogic)
        .unwrap()
        .reasons
        .iter()
        .map(|r| r.rule.to_string())
        .collect();
    assert_eq!(
        rules,
        vec![
            "revision.contract.vacuous",
            "revision.expand",
            "revision.contract.vacuous",
            "revision.expand"
        ]
    );
}

// README (State paragraph): `assert` accepts a self-contradicting formula; `held` and `dormant` then give
// `BadParam` until it is retracted.
#[test]
fn a_self_contradicting_assertion_is_accepted_then_held_and_dormant_refuse_until_retracted() {
    let mut s: State<&str, Prop> = State::new();
    s.assert("ok", p("a"), 1).unwrap();
    let c = p("a").and(p("a").not());
    s.assert("bad", c.clone(), 1).unwrap();
    let expected = format!("bad parameter: {c:?} contradicts itself, so revision cannot add it");
    assert_eq!(s.held(&PropLogic).unwrap_err().to_string(), expected);
    assert_eq!(s.dormant(&PropLogic).unwrap_err().to_string(), expected);
    s.retract(&"bad").unwrap();
    assert_eq!(s.held(&PropLogic).unwrap().value.ids(), vec!["ok"]);
}

fn base_of_sixteen_atoms() -> Base<String, Prop> {
    let mut b = Base::new();
    for i in 0..16 {
        b.insert(format!("i{i}"), p(&format!("a{i}")), 1).unwrap();
    }
    b
}

// README: "`PropLogic.check(&base, &formula)` ... returns `BadParam` for a base and formula that together use more than 16 atoms".
#[test]
fn check_counts_the_atoms_of_the_base_and_the_formula_together() {
    let b = base_of_sixteen_atoms();
    // sixteen atoms in the base, and a formula over atoms already there: exactly the limit, fine
    assert_eq!(PropLogic.check(&b, &p("a0").and(p("a15"))), Ok(()));
    // one new atom in the formula makes seventeen
    assert_eq!(
        PropLogic.check(&b, &p("a0").and(p("new"))),
        Err(EpError::BadParam(
            "17 atoms; truth tables are limited to 16".into()
        ))
    );
    // the same formula against an empty base is fine
    assert_eq!(
        PropLogic.check(&Base::<String, Prop>::new(), &p("a0").and(p("new"))),
        Ok(())
    );
}

// README: "After an error nothing is changed."
#[test]
fn after_an_error_the_base_is_as_it_was() {
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("x", p("x"), 2).unwrap();
    let before = b.clone();
    assert!(matches!(
        b.insert("x", p("y"), 9),
        Err(EpError::DuplicateItem(_))
    ));
    assert_eq!(b, before);
    assert_eq!(b.get(&"x"), Some((&p("x"), 2)));
    assert!(matches!(
        revise(&PropLogic, &b, "x", p("z"), 1),
        Err(EpError::DuplicateItem(_))
    ));
    assert!(matches!(
        revise(&PropLogic, &b, "w", p("q").and(p("q").not()), 1),
        Err(EpError::BadParam(_))
    ));
    assert_eq!(b, before);
}
