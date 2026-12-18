//! The umbrella re-exports the real tools, and the shared types are one type across all of them.
#![cfg(all(
    feature = "argument",
    feature = "credence",
    feature = "defeat",
    feature = "evidence",
    feature = "justify",
    feature = "record"
))]
use epistemologicant::{EpError, Verdict, argument, credence, defeat, evidence, justify, record};

#[test]
fn every_tool_is_reachable_and_shares_one_verdict_type() {
    let c = credence::Credence::point(0.4).unwrap();
    let combined: Verdict<credence::Credence> = credence::combine_independent(&[c, c]).unwrap();

    let mut g = evidence::EvidenceGraph::new();
    g.add_item("a", "s", &[]).unwrap();
    let ind: Verdict<bool> = g.independent(&"a", &"a").unwrap();

    let mut j = justify::Justifications::new();
    j.assert(
        "x",
        justify::Ground::Premise {
            label: "obs".into(),
        },
    );
    let st: Verdict<justify::Status> = j.status(&"x");

    let r = record::SourceRecord::<&str, &str>::new(record::Params::new(0.5, 2.0, 10).unwrap());
    let rel: Verdict<credence::Credence> = r.reliability(&"s", &"t", 0).unwrap();

    let mut d = defeat::DefeasibleSystem::new();
    d.assert("x", &[], 1, "obs");
    let standing: Verdict<defeat::Standing> = d.status(&"x");
    assert!(!standing.reasons.is_empty());

    let mut af = argument::ArgumentationFramework::new();
    af.add_argument("a");
    let lab: Verdict<argument::Label> = af.explain(&"a").unwrap();
    assert!(!lab.reasons.is_empty());

    assert!(!combined.reasons.is_empty() && !ind.reasons.is_empty());
    assert!(!st.reasons.is_empty() && !rel.reasons.is_empty());
    let e: EpError = credence::Credence::point(2.0).unwrap_err();
    assert!(matches!(e, EpError::OutOfRange(_)));
}

/// The "second program" in the root README, kept compiling here so the README cannot drift.
#[test]
fn root_readme_second_program() -> Result<(), epistemologicant::EpError> {
    use epistemologicant::{defeat::*, record::*};
    let mut s = DefeasibleSystem::new();
    s.assert("looks-red", &[], 1, "perception");
    let red = s.assert("red", &["looks-red"], 1, "it looks red");
    assert_eq!(s.status(&"red").value, Standing::In);
    s.assert("red-light", &[], 1, "lighting report");
    s.undercut(red, "red-light")?;
    assert_eq!(s.status(&"red").value, Standing::Out);
    let mut r = SourceRecord::new(Params::new(0.5, 4.0, 100)?);
    r.observe("wire", "physics", true, 0);
    let v = r.reliability(&"wire", &"physics", 1)?;
    println!("{:?}", v.value);
    Ok(())
}
