//! README sentences of this crate that had no test of their own.

use epistemologicant_core::*;

#[test]
fn every_error_that_carries_a_value_prints_that_value() {
    let cases: Vec<(EpError, Vec<&str>)> = vec![
        (EpError::OutOfRange(1.5), vec!["1.5"]),
        (
            EpError::BadInterval { lo: 0.9, hi: 0.1 },
            vec!["0.9", "0.1"],
        ),
        (EpError::ScaleTooSmall(1), vec!["1"]),
        (
            EpError::LevelOutOfScale {
                level: 7,
                levels: 4,
            },
            vec!["7", "4"],
        ),
        (EpError::UnknownItem("\"x\"".into()), vec!["\"x\""]),
        (EpError::DuplicateItem("\"y\"".into()), vec!["\"y\""]),
        (EpError::UnknownGround(42), vec!["42"]),
        (EpError::AlreadyRetracted(43), vec!["43"]),
        (EpError::BadParam("half-life".into()), vec!["half-life"]),
        (
            EpError::FutureObservation { at: 900, now: 100 },
            vec!["900", "100"],
        ),
        (EpError::TopicCycle("\"t\"".into()), vec!["\"t\""]),
        (EpError::UnknownReason(44), vec!["44"]),
        (
            EpError::TooLarge {
                arguments: 21,
                limit: 20,
            },
            vec!["21", "20"],
        ),
    ];
    for (e, needles) in cases {
        let s = e.to_string();
        for n in needles {
            assert!(s.contains(n), "{e:?} printed {s:?} without {n}");
        }
    }
}

#[test]
fn the_shared_types_are_the_semanticant_ones_not_copies() {
    use std::any::TypeId;
    assert_eq!(
        TypeId::of::<epistemologicant_core::Reason>(),
        TypeId::of::<semanticant_core::Reason>()
    );
    assert_eq!(
        TypeId::of::<epistemologicant_core::Verdict<u8>>(),
        TypeId::of::<semanticant_core::Verdict<u8>>()
    );
    assert_eq!(
        TypeId::of::<epistemologicant_core::Provenance>(),
        TypeId::of::<semanticant_core::Provenance>()
    );
}

#[test]
fn ep_error_is_a_std_error_with_a_display() {
    fn takes_error(_: &dyn std::error::Error) {}
    takes_error(&EpError::Empty);
    assert_eq!(EpError::Empty.to_string(), "no inputs");
}
