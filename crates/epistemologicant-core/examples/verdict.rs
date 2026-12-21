//! The shared error and verdict types: every tool answers with a value and the reasons for it.
//! Run: `cargo run -p epistemologicant-core --example verdict`.
use epistemologicant_core::{EpError, Reason, Verdict};

fn check(x: f64) -> Result<Verdict<bool>, EpError> {
    if !(0.0..=1.0).contains(&x) {
        return Err(EpError::OutOfRange(x)); // the error names the offending value
    }
    Ok(
        Verdict::new(x >= 0.5)
            .because(Reason::new("example.threshold", format!("{x} against 0.5"))),
    )
}

fn main() {
    for x in [0.7, 0.2, 1.5] {
        match check(x) {
            Ok(v) => {
                println!("{x}: {}", v.value);
                for r in &v.reasons {
                    println!("  [{}] {}", r.rule, r.note);
                }
            }
            Err(e) => println!("{x}: refused: {e}"),
        }
    }
}
