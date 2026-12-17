//! Tests added to kill mutants that the first `cargo mutants` run (2026-12-17) left alive; see
//! `docs/MUTATION-RECORD.md`. Each names the mutant it kills.
use epistemologicant_credence::*;

fn scale3() -> LevelScale {
    LevelScale::new(vec!["low".into(), "mid".into(), "high".into()]).unwrap()
}

#[test]
fn scale_len_and_is_empty() {
    let s = scale3();
    assert_eq!(s.len(), 3); // kills len -> 0 and len -> 1
    assert!(!s.is_empty()); // kills is_empty -> true
}

#[test]
fn ordinal_inside_the_scale_maps_to_itself_and_past_the_end_is_refused() {
    let s = scale3();
    for l in 0..3 {
        assert_eq!(s.to_level(&Credence::Ordinal(l)), Ok(l)); // kills guard -> false, `<` -> `==`/`>`, arm deletion
    }
    for l in [3usize, 4, 100] {
        assert_eq!(
            s.to_level(&Credence::Ordinal(l)),
            Err(EpError::LevelOutOfScale {
                level: l,
                levels: 3
            }) // kills guard -> true, `<` -> `<=`
        );
    }
    assert_eq!(s.to_level(&Credence::Unknown), Err(EpError::UnknownValue));
}

#[test]
fn skipped_unknown_reason_appears_only_with_an_unknown_input_and_counts_it() {
    let one = Credence::point(0.5).unwrap();
    let none = combine_independent(&[one, one]).unwrap();
    assert!(
        !none
            .reasons
            .iter()
            .any(|r| r.rule == "credence.independent.skipped-unknown"),
        "no unknown input, no skipped-unknown reason" // kills `unknowns > 0` -> `>= 0`
    );
    let some = combine_independent(&[one, Credence::Unknown, Credence::Unknown]).unwrap();
    let r = some
        .reasons
        .iter()
        .find(|r| r.rule == "credence.independent.skipped-unknown")
        .expect("skipped-unknown reason");
    assert!(r.note.contains("2 unknown"), "{}", r.note); // kills `inputs.len() - used` -> `+`
}
