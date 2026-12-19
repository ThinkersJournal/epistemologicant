//! A weather base learns that it is NOT wet. What gives way? Run: `cargo run -p epistemologicant-revision --example revise`.
use epistemologicant_revision::*;

fn main() -> Result<(), EpError> {
    let p = Prop::atom;
    let mut b = Base::new();
    b.insert("rain", p("rain"), 3)?; // an observation, held firmly
    b.insert("rule", p("rain").imp(p("wet")), 1)?; // a rule of thumb, held loosely
    b.insert("sun", p("sun"), 2)?;

    let v = revise(&PropLogic, &b, "dry", p("wet").not(), 5)?;
    println!("after learning not-wet, held: {:?}", v.value.ids());
    for r in &v.reasons {
        println!("  {}: {}", r.rule, r.note);
    }
    Ok(())
}
