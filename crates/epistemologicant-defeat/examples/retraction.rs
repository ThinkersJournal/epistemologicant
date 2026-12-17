//! A claim held by one reason, cut by an undercutter, then restored by retracting the undercutter.
//! Run: `cargo run -p epistemologicant-defeat --example retraction`.
use epistemologicant_defeat::*;

fn show(s: &DefeasibleSystem<&'static str>, claim: &'static str) {
    let v = s.status(&claim);
    println!("{claim:>12}: {:?}", v.value);
    for r in &v.reasons {
        println!("{:>14}[{}] {}", "", r.rule, r.note);
    }
}

fn main() -> Result<(), EpError> {
    let mut s = DefeasibleSystem::new();
    s.assert("looks-red", &[], 1, "perception");
    let red = s.assert("red", &["looks-red"], 1, "it looks red");
    show(&s, "red");

    // A lighting report does not say "not red"; it cuts the reason for "red".
    let light = s.assert("red-light", &[], 1, "lighting report");
    s.undercut(red, "red-light")?;
    show(&s, "red");

    // Retracting the lighting report reports exactly which standings changed.
    for c in s.retract(light)? {
        println!("changed: {:?} {:?} -> {:?}", c.claim, c.before, c.after);
    }
    show(&s, "red");

    // A better-ranked rebuttal wins; an equal-rank one would leave both undecided.
    s.assert("not-red", &[], 5, "spectrometer");
    s.contradict("red", "not-red");
    show(&s, "not-red");
    show(&s, "red");
    Ok(())
}
