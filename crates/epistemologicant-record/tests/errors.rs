//! Which error each bad `Params` value gives: the variant, not just "an error".
use epistemologicant_record::*;

fn is_bad_param<T: std::fmt::Debug>(r: Result<T, EpError>, needle: &str) {
    match r {
        Err(EpError::BadParam(m)) => assert!(m.contains(needle), "{m}"),
        other => panic!("expected BadParam naming {needle}, got {other:?}"),
    }
}

#[test]
fn a_baseline_outside_zero_one_is_a_bad_param() {
    is_bad_param(Params::new(1.5, 1.0, 1), "baseline");
    is_bad_param(Params::new(f64::NAN, 1.0, 1), "baseline");
}

#[test]
fn a_prior_strength_that_is_not_positive_and_finite_is_a_bad_param() {
    is_bad_param(Params::new(0.5, 0.0, 1), "prior_strength");
    is_bad_param(Params::new(0.5, f64::INFINITY, 1), "prior_strength");
    is_bad_param(Params::new(0.5, f64::NAN, 1), "prior_strength");
}

#[test]
fn a_half_life_that_is_not_positive_is_a_bad_param() {
    is_bad_param(Params::new(0.5, 1.0, 0), "half_life");
    is_bad_param(Params::new(0.5, 1.0, -3), "half_life");
}
