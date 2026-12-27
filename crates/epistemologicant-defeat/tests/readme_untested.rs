//! README sentences the 2026-12-26 claims census found no test for. Each expectation was written from the
//! README text and the `why_dead` order of checks (antecedent, undercut, rebut) before the test was first run.
use epistemologicant_defeat::*;

fn standings(a: (&'static str, u32), b: (&'static str, u32), flip: bool) -> (Standing, Standing) {
    let mut s = DefeasibleSystem::new();
    s.assert(a.0, &[], a.1, "a");
    s.assert(b.0, &[], b.1, "b");
    if flip {
        s.contradict(b.0, a.0);
    } else {
        s.contradict(a.0, b.0);
    }
    (s.status(&a.0).value, s.status(&b.0).value)
}

// README: "`contradict(a, b)` is symmetric".
#[test]
fn contradict_gives_the_same_standings_whichever_way_round_it_is_called() {
    assert_eq!(
        standings(("x", 1), ("y", 5), false),
        (Standing::Out, Standing::In)
    );
    assert_eq!(
        standings(("x", 1), ("y", 5), true),
        (Standing::Out, Standing::In)
    );
    assert_eq!(
        standings(("x", 3), ("y", 3), false),
        (Standing::Undecided, Standing::Undecided)
    );
    assert_eq!(
        standings(("x", 3), ("y", 3), true),
        (Standing::Undecided, Standing::Undecided)
    );
}

// README: a higher rank wins a rebuttal; equal ranks leave both Undecided. Retracting the winner returns the loser.
#[test]
fn retracting_the_stronger_rebutter_returns_the_loser_to_in() {
    let mut s = DefeasibleSystem::new();
    s.assert("x", &[], 1, "weak");
    let strong = s.assert("y", &[], 5, "strong");
    s.contradict("x", "y");
    assert_eq!(s.status(&"x").value, Standing::Out);
    let changes = s.retract(strong).unwrap();
    assert_eq!(s.status(&"x").value, Standing::In);
    assert_eq!(s.status(&"y").value, Standing::Out);
    let seen: Vec<(&str, Standing, Standing)> = changes
        .iter()
        .map(|c| (c.claim, c.before, c.after))
        .collect();
    assert_eq!(
        seen,
        vec![
            ("x", Standing::Out, Standing::In),
            ("y", Standing::In, Standing::Out)
        ]
    );
}

#[test]
fn retracting_one_of_two_equal_rank_rebutters_returns_the_other_to_in() {
    let mut s = DefeasibleSystem::new();
    s.assert("x", &[], 3, "one");
    let other = s.assert("y", &[], 3, "two");
    s.contradict("x", "y");
    assert_eq!(s.status(&"x").value, Standing::Undecided);
    s.retract(other).unwrap();
    assert_eq!(s.status(&"x").value, Standing::In);
}

// README: an undercut reason is cut; a stronger rebuttal of the same claim does not change that, and the
// explanation names the undercutter, not the rebutter.
#[test]
fn an_undercut_reason_stays_dead_when_a_stronger_reason_also_rebuts_its_claim() {
    let mut s = DefeasibleSystem::new();
    let r = s.assert("c", &[], 1, "the reason");
    s.assert("u", &[], 1, "the undercutter");
    let z = s.assert("z", &[], 9, "the rebutter");
    s.undercut(r, "u").unwrap();
    s.contradict("c", "z");
    let v = s.status(&"c");
    assert_eq!(v.value, Standing::Out);
    let text: Vec<String> = v.reasons.iter().map(|x| x.note.clone()).collect();
    assert_eq!(
        text,
        vec!["reason 0 (the reason) is undercut by \"u\", which is in".to_string()]
    );
    s.retract(z).unwrap();
    let v = s.status(&"c");
    assert_eq!(
        v.value,
        Standing::Out,
        "still undercut once the rebutter is gone"
    );
    assert_eq!(
        v.reasons[0].note,
        "reason 0 (the reason) is undercut by \"u\", which is in"
    );
}
