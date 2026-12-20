//! Tests added to kill mutants that the first `cargo mutants` run (2026-12-17) left alive; see
//! `docs/MUTATION-RECORD.md`. Each names the mutant it kills.
use epistemologicant_defeat::*;

#[test]
fn a_claim_nobody_asserted_is_out_with_the_no_reasons_rule() {
    let mut s = DefeasibleSystem::new();
    s.assert("a", &["ghost"], 1, "needs a ghost");
    let v = s.status(&"ghost");
    assert_eq!(v.value, Standing::Out);
    assert_eq!(v.reasons[0].rule, "defeat.out.no-reasons"); // kills `own.is_empty()` guard -> false
}

#[test]
fn the_explanation_names_the_live_higher_rank_rebutter_not_a_dead_decoy() {
    let mut s = DefeasibleSystem::new();
    let low = s.assert("x", &[], 1, "low");
    // decoy: higher rank, listed first, but dead (its antecedent was never asserted)
    let decoy = s.assert("y", &["ghost"], 9, "decoy");
    let live = s.assert("y", &[], 5, "live");
    s.contradict("x", "y");
    let _ = low;
    let v = s.status(&"x");
    assert_eq!(v.value, Standing::Out);
    let text: String = v
        .reasons
        .iter()
        .map(|r| r.note.clone())
        .collect::<Vec<_>>()
        .join(" | ");
    assert!(
        text.contains(&format!("reason {}", live.0))
            && !text.contains(&format!("reason {}", decoy.0)),
        "{text}" // kills `&&` -> `||` in why_dead
    );
}

fn notes<C: Ord + Clone + std::fmt::Debug>(v: &Verdict<Standing>) -> String {
    let _ = std::marker::PhantomData::<C>;
    v.reasons
        .iter()
        .map(|r| r.note.clone())
        .collect::<Vec<_>>()
        .join(" | ")
}

#[test]
fn a_dead_reason_blames_the_strictly_higher_rebutter_not_an_equal_rank_one_listed_first() {
    let mut s = DefeasibleSystem::new();
    s.assert("x", &[], 1, "victim");
    let equal = s.assert("y", &[], 1, "equal rank, listed first"); // live at the end: x is already dead
    let higher = s.assert("y", &[], 5, "higher rank");
    s.contradict("x", "y");
    let v = s.status(&"x");
    assert_eq!(v.value, Standing::Out);
    let text = notes::<&str>(&v);
    assert!(
        text.contains(&format!("reason {} ", higher.0))
            && !text.contains(&format!("reason {} ", equal.0)),
        "{text}" // kills `>` -> `>=` at defeat 343:72
    );
}

#[test]
fn an_open_reason_names_the_open_rebutter_not_a_dead_higher_decoy() {
    let mut s = DefeasibleSystem::new();
    s.assert("x", &[], 2, "x");
    let decoy = s.assert("y", &["ghost"], 9, "dead decoy, listed first");
    let open = s.assert("y", &[], 2, "equal rank, open");
    s.contradict("x", "y");
    let v = s.status(&"x");
    assert_eq!(v.value, Standing::Undecided);
    let text = notes::<&str>(&v);
    assert!(
        text.contains(&format!("open reason {} ", open.0))
            && !text.contains(&format!("open reason {} ", decoy.0)),
        "{text}" // kills `&&` -> `||` in why_open (defeat 371:55)
    );
}
