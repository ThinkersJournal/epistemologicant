//! Retracting an observation reports exactly which claims lost their support.
//! Run: `cargo run -p epistemologicant-justify --example retract_observation`.
use epistemologicant_justify::*;

fn main() -> Result<(), EpError> {
    let mut j = Justifications::new();
    let obs = j.assert(
        "wet-grass",
        Ground::Premise {
            label: "saw it".into(),
        },
    );
    j.assert(
        "it-rained",
        Ground::Inference {
            antecedents: vec!["wet-grass"],
        },
    );

    let v = j.status(&"it-rained");
    println!("it-rained: {:?}", v.value);
    for r in &v.reasons {
        println!("  [{}] {}", r.rule, r.note);
    }

    let fallout = j.retract(obs)?; // withdraw the observation
    println!("lost support: {:?}", fallout.lost);

    let v = j.status(&"it-rained");
    println!("it-rained: {:?}", v.value);
    for r in &v.reasons {
        println!("  [{}] {}", r.rule, r.note);
    }
    Ok(())
}
