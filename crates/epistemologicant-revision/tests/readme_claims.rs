//! One test per behaviour sentence in the crate README that is not already pinned by `laws.rs` or the
//! golden file: where each error fires, what a custom `Logic` must provide, the reason rules and their notes.
use epistemologicant_revision::*;

fn p(s: &str) -> Prop {
    Prop::atom(s)
}

fn contradiction() -> Prop {
    p("p").and(p("p").not())
}

// README: "`revise` (not `insert` or `expand`) refuses a sentence that contradicts itself ... with `BadParam`".
#[test]
fn only_revise_refuses_a_self_contradicting_sentence() {
    let l = PropLogic;
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("a", p("a"), 1).unwrap();
    assert!(b.insert("bad", contradiction(), 1).is_ok());
    assert!(expand(&b, "bad2", contradiction(), 1).is_ok());
    let mut fresh: Base<&str, Prop> = Base::new();
    fresh.insert("a", p("a"), 1).unwrap();
    let err = revise(&l, &fresh, "bad", contradiction(), 1).unwrap_err();
    assert!(matches!(err, EpError::BadParam(_)), "{err:?}");
    assert_eq!(fresh.len(), 1, "the base we passed in is unchanged");
}

// README: "more than 16 items give `BadParam` from `contract` and `revise` (`insert` and `expand` have no cap)".
#[test]
fn the_item_cap_applies_to_contract_and_revise_not_to_insert_or_expand() {
    let l = PropLogic;
    let mut b: Base<usize, Prop> = Base::new();
    for i in 0..=MAX_ITEMS {
        b.insert(i, p("a"), 1).unwrap(); // 17 items: insert does not refuse
    }
    assert_eq!(b.len(), MAX_ITEMS + 1);
    assert!(expand(&b, 99, p("z"), 1).is_ok()); // 18th: expand does not refuse
    assert!(matches!(
        contract(&l, &b, &p("a")),
        Err(EpError::BadParam(_))
    ));
    assert!(matches!(
        revise(&l, &b, 99, p("z"), 1),
        Err(EpError::BadParam(_))
    ));
}

// README: "`PropLogic`'s `entails` panics above 16 atoms, so call `check` first".
#[test]
#[should_panic(expected = "call PropLogic::check first")]
fn prop_logic_entails_panics_above_sixteen_atoms() {
    let formulas: Vec<Prop> = (0..=MAX_ATOMS).map(|i| p(&format!("x{i}"))).collect();
    PropLogic.entails(&formulas, &p("x0"));
}

// README: "`contract` calls only `entails` (`negate` is used by `revise` alone)".
struct NoNegate;
impl Logic<u8> for NoNegate {
    fn entails(&self, base: &[u8], f: &u8) -> bool {
        base.contains(f)
    }
    fn negate(&self, _f: &u8) -> u8 {
        panic!("contract must not call negate")
    }
}

#[test]
fn contract_does_not_call_negate() {
    let mut b: Base<&str, u8> = Base::new();
    b.insert("one", 1, 2).unwrap();
    b.insert("two", 2, 1).unwrap();
    let v = contract(&NoNegate, &b, &2).unwrap();
    assert!(v.value.contains(&"one") && !v.value.contains(&"two"));
}

// README: "`contract` gives a `revision.kept` or `revision.dropped` reason per item (notes `"id" kept` and
// `"id" dropped: lowest rank N in kernel [ids]`)".
#[test]
fn contract_reasons_and_their_note_formats() {
    let l = PropLogic;
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("a", p("a"), 4).unwrap();
    b.insert("ab", p("a").imp(p("b")), 3).unwrap();
    b.insert("z", p("z"), 1).unwrap();
    let v = contract(&l, &b, &p("b")).unwrap();
    let rules: Vec<String> = v.reasons.iter().map(|r| r.rule.to_string()).collect();
    assert_eq!(
        rules,
        ["revision.kept", "revision.dropped", "revision.kept"]
    );
    assert_eq!(v.reasons[0].note, "\"a\" kept");
    assert_eq!(
        v.reasons[1].note,
        "\"ab\" dropped: lowest rank 3 in kernel [\"a\", \"ab\"]"
    );
    assert_eq!(v.reasons[2].note, "\"z\" kept");
}

// README: "`revision.contract.vacuous` when the negation of the new sentence does not follow from the base,
// so nothing is removed" and "`revise`'s vacuous reason has no id and comes first".
#[test]
fn revise_with_nothing_to_remove_gives_a_vacuous_reason_first() {
    let l = PropLogic;
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("a", p("a"), 2).unwrap();
    let v = revise(&l, &b, "q", p("q"), 1).unwrap();
    assert_eq!(v.reasons.len(), 2);
    assert_eq!(v.reasons[0].rule, "revision.contract.vacuous");
    assert_eq!(v.reasons[1].rule, "revision.expand");
    assert!(v.value.contains(&"a") && v.value.contains(&"q"));
}

// README: "contracting a tautology changes nothing and gives `revision.contract.tautology`".
#[test]
fn contracting_a_tautology_changes_nothing_and_says_so() {
    let l = PropLogic;
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("a", p("a"), 2).unwrap();
    let v = contract(&l, &b, &p("a").or(p("a").not())).unwrap();
    assert_eq!(v.value, b);
    assert_eq!(v.reasons.len(), 1);
    assert_eq!(v.reasons[0].rule, "revision.contract.tautology");
}

// README: "`get(&id)` (an `Option<(&F, u32)>`) ... `ids()` (a `Vec` of the ids in order)".
#[test]
fn accessor_types_and_order() {
    let mut b: Base<&str, Prop> = Base::new();
    b.insert("b", p("b"), 2).unwrap();
    b.insert("a", p("a"), 5).unwrap();
    let ids: Vec<&str> = b.ids();
    assert_eq!(ids, ["a", "b"]);
    let got: Option<(&Prop, u32)> = b.get(&"a");
    assert_eq!(got, Some((&p("a"), 5)));
    assert_eq!(b.get(&"missing"), None);
}
