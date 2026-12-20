//! Two papers that repeat one report are not two pieces of evidence.
//! Run: `cargo run -p epistemologicant-evidence --example corroboration`.
use epistemologicant_evidence::*;

fn main() -> Result<(), EpError> {
    let mut g = EvidenceGraph::new();
    g.add_item("agency-report", "agency", &[])?;
    g.add_item("paper-a", "paper-1", &["agency-report"])?; // both papers repeat the report
    g.add_item("paper-b", "paper-2", &["agency-report"])?;
    g.add_item("survey", "survey-1", &[])?;

    let v = g.independent(&"paper-a", &"paper-b")?;
    println!("paper-a and paper-b independent? {}", v.value);
    for r in &v.reasons {
        println!("  [{}] {}", r.rule, r.note);
    }

    let w = g.independent(&"paper-a", &"survey")?;
    println!("paper-a and survey independent? {}", w.value);

    let c = g.corroborate(&["paper-a", "paper-b", "survey"])?;
    println!(
        "independent pieces of evidence among the three: {}",
        c.value.independent_count()
    );
    for r in &c.reasons {
        println!("  [{}] {}", r.rule, r.note);
    }
    Ok(())
}
