//! One framework, every semantics. a and b attack each other; a also attacks d; c is attacked by nobody.
//! Run: `cargo run -p epistemologicant-argument --example semantics`.
use epistemologicant_argument::*;

fn main() -> Result<(), EpError> {
    let mut f = ArgumentationFramework::new();
    for a in ["a", "b", "c", "d"] {
        f.add_argument(a);
    }
    f.add_attack("a", "b")?;
    f.add_attack("b", "a")?;
    f.add_attack("a", "d")?;

    println!("grounded labelling:");
    for (a, l) in f.grounded() {
        println!("  {a}: {l:?}");
    }
    for sem in [Semantics::Complete, Semantics::Preferred, Semantics::Stable] {
        println!("{sem:?} extensions:");
        for e in f.extensions(sem)? {
            println!("  {e:?}");
        }
    }
    let v = f.credulously_accepted(Semantics::Preferred, &"b")?;
    println!(
        "b credulously accepted (preferred): {} ({})",
        v.value, v.reasons[0].note
    );
    let v = f.skeptically_accepted(Semantics::Preferred, &"b")?;
    println!(
        "b skeptically accepted (preferred): {} ({})",
        v.value, v.reasons[0].note
    );
    println!("why is c in? {}", f.explain(&"c")?.reasons[0].note);
    println!("why is d undecided? {}", f.explain(&"d")?.reasons[0].note);
    Ok(())
}
