//! README sentences the 2026-12-26 claims census found no test for. Expectations were written from the README
//! text (and the formula it gives) before the first run.
use epistemologicant_credence::Credence;
use epistemologicant_record::*;

fn point(v: &Verdict<Credence>) -> f64 {
    match v.value {
        Credence::Point(x) => x,
        ref other => panic!("expected a point, got {other:?}"),
    }
}

fn system() -> SourceRecord<&'static str, &'static str> {
    let mut r = SourceRecord::new(Params::new(0.5, 4.0, 100).unwrap());
    r.observe("w", "q", true, 0); // one good outcome on the narrow topic
    r.observe("w", "p", false, 0); // one bad outcome on the broad topic
    r
}

// README: a link that would make a cycle is refused and leaves the existing links unchanged.
#[test]
fn a_refused_cycle_leaves_the_links_as_they_were() {
    let mut r = system();
    r.set_parent("q", "p").unwrap();
    let broad = point(&r.reliability(&"w", &"p", 0).unwrap());
    let narrow = point(&r.reliability(&"w", &"q", 0).unwrap());
    assert!(
        (broad - 0.5).abs() < 1e-9,
        "p pools q: (4*0.5 + 1) / (4 + 2), got {broad}"
    );
    assert!(
        (narrow - 0.6).abs() < 1e-9,
        "q only itself: (4*0.5 + 1) / (4 + 1), got {narrow}"
    );
    assert!(matches!(
        r.set_parent("p", "q"),
        Err(EpError::TopicCycle(_))
    ));
    assert!(matches!(
        r.set_parent("q", "q"),
        Err(EpError::TopicCycle(_))
    ));
    assert_eq!(point(&r.reliability(&"w", &"p", 0).unwrap()), broad);
    assert_eq!(point(&r.reliability(&"w", &"q", 0).unwrap()), narrow);
}

// README: a topic has at most one parent; a second set_parent for the same child replaces the first.
#[test]
fn a_second_set_parent_replaces_the_first() {
    let mut r = system();
    r.set_parent("q", "old").unwrap();
    r.set_parent("q", "new").unwrap();
    let old = r.reliability(&"w", &"old", 0).unwrap();
    let new = r.reliability(&"w", &"new", 0).unwrap();
    assert_eq!(
        old.reasons[0].rule, "record.baseline-only",
        "q is no longer under old"
    );
    assert_eq!(new.reasons[0].rule, "record.shrunk", "q is under new");
}

// README: linking the same pair again is allowed.
#[test]
fn linking_the_same_pair_twice_is_allowed_and_changes_nothing() {
    let mut r = system();
    r.set_parent("q", "p").unwrap();
    let before = point(&r.reliability(&"w", &"p", 0).unwrap());
    assert!(r.set_parent("q", "p").is_ok());
    assert_eq!(point(&r.reliability(&"w", &"p", 0).unwrap()), before);
}
