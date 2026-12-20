//! Combining credences, with the rule that fired, and why `Unknown` is not `0.0`.
//! Run: `cargo run -p epistemologicant-credence --example combine`.
use epistemologicant_credence::*;

fn main() -> Result<(), EpError> {
    let v = combine_independent(&[Credence::point(0.5)?, Credence::point(0.5)?])?;
    println!("two independent 0.5s: {:?}", v.value);
    for r in &v.reasons {
        println!("  [{}] {}", r.rule, r.note);
    }

    // "No evidence" is not "evidence it is false".
    println!(
        "Unknown == Point(0.0)? {}",
        Credence::Unknown == Credence::point(0.0)?
    );

    let scale = LevelScale::new(vec!["low".into(), "medium".into(), "high".into()])?;
    println!(
        "0.9 on the scale low/medium/high is level {}",
        scale.to_level(&Credence::point(0.9)?)?
    );

    // Out-of-range input is refused, and the error names the value.
    match Credence::point(1.5) {
        Err(e) => println!("refused: {e}"),
        Ok(c) => println!("unexpected: {c:?}"),
    }
    Ok(())
}
