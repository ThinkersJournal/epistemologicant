//! README sentences of this crate that had no test of their own.

use epistemologicant_credence::*;

fn pt(p: f64) -> Credence {
    Credence::point(p).unwrap()
}

#[test]
fn all_unknown_gives_unknown_with_the_named_reason() {
    let v = combine_independent(&[Credence::Unknown, Credence::Unknown]).unwrap();
    assert_eq!(v.value, Credence::Unknown);
    assert_eq!(v.reasons.len(), 1);
    assert_eq!(v.reasons[0].rule, "credence.independent.all-unknown");
}

#[test]
fn three_half_points_give_noisy_or_0_875_and_unknowns_are_skipped_with_a_reason() {
    let v = combine_independent(&[pt(0.5), pt(0.5), pt(0.5)]).unwrap();
    assert_eq!(v.value, Credence::Point(0.875));
    assert_eq!(v.reasons[0].rule, "credence.independent.noisy-or");
    let w = combine_independent(&[pt(0.5), Credence::Unknown, pt(0.5)]).unwrap();
    assert_eq!(w.value, Credence::Point(0.75));
    assert!(
        w.reasons
            .iter()
            .any(|r| r.rule == "credence.independent.skipped-unknown"),
        "{:?}",
        w.reasons
    );
}

#[test]
fn log_score_reads_as_minus_ln_of_what_happened_and_lower_is_better() {
    // 0.2 given to something that did not happen is scored as 0.8 given to it.
    let s = log_score(&[(pt(0.2), false)]).unwrap();
    assert!((s - -(0.8_f64).ln()).abs() < 1e-12, "{s}");
    // a forecast that leaned the right way scores lower than one that leaned the wrong way
    let good = log_score(&[(pt(0.9), true)]).unwrap();
    let bad = log_score(&[(pt(0.1), true)]).unwrap();
    assert!(good < bad, "{good} {bad}");
    // the mean over two pairs
    let both = log_score(&[(pt(0.9), true), (pt(0.1), true)]).unwrap();
    assert!((both - (good + bad) / 2.0).abs() < 1e-12);
}

#[test]
fn a_level_is_an_equal_width_part_of_zero_to_one() {
    let s = LevelScale::new(vec!["low".into(), "medium".into(), "high".into()]).unwrap();
    for l in 0..3 {
        let Credence::Interval { lo, hi } = s.from_level(l).unwrap() else {
            panic!("not an interval")
        };
        assert!((lo - l as f64 / 3.0).abs() < 1e-12, "lo of level {l}: {lo}");
        assert!(
            (hi - (l as f64 + 1.0) / 3.0).abs() < 1e-12,
            "hi of level {l}: {hi}"
        );
    }
}

#[test]
fn an_interval_ending_on_a_boundary_stays_in_the_lower_level() {
    let s = LevelScale::new(vec!["a".into(), "b".into(), "c".into(), "d".into()]).unwrap();
    assert_eq!(s.to_level(&Credence::interval(0.0, 0.25).unwrap()), Ok(0));
    assert_eq!(s.to_level(&Credence::interval(0.25, 0.5).unwrap()), Ok(1));
    assert_eq!(
        s.to_level(&Credence::interval(0.0, 0.26).unwrap()),
        Err(EpError::StraddlesLevels)
    );
}
