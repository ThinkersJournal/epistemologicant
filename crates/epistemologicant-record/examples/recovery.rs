//! A source that goes wrong and then recovers, with a topic that pools its sub-topics.
//! Run: `cargo run -p epistemologicant-record --example recovery`.
use epistemologicant_record::*;

fn show(
    r: &SourceRecord<&'static str, &'static str>,
    topic: &'static str,
    now: i64,
) -> Result<(), EpError> {
    let v = r.reliability(&"wire", &topic, now)?;
    println!(
        "t={now:>4} {topic:>8}: {:?}  [{}] {}",
        v.value, v.reasons[0].rule, v.reasons[0].note
    );
    Ok(())
}

fn main() -> Result<(), EpError> {
    // Baseline 50%, worth 4 observations; observations halve in weight every 50 time units.
    let mut r = SourceRecord::new(Params::new(0.5, 4.0, 50)?);
    r.set_parent("physics", "science")?;
    show(&r, "physics", 0)?; // nothing observed yet: the baseline alone
    for t in 0..8 {
        r.observe("wire", "physics", false, t); // eight bad outcomes
    }
    show(&r, "physics", 8)?;
    for t in 200..208 {
        r.observe("wire", "physics", true, t); // eight good ones, much later
    }
    show(&r, "physics", 208)?; // the old failures have faded: the source recovers
    show(&r, "science", 208)?; // the parent topic pools its sub-topics
    Ok(())
}
