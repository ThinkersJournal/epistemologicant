# epistemologicant-credence

An uncertainty value with an honest `Unknown`, combination rules and scoring rules.

Part of [EpistemologicAnt](https://github.com/ThinkersJournal/epistemologicant), the epistemology tool libraries. **Status: early (0.0.x); pre-1.0 the second version number is the breaking-change number.**

```toml
epistemologicant-credence = "0.0"
```

```rust
use epistemologicant_credence::*;

let v = combine_independent(&[Credence::point(0.5)?, Credence::point(0.5)?])?;
assert_eq!(v.value, Credence::Point(0.75)); // noisy-OR
assert_eq!(v.reasons[0].rule, "credence.independent.noisy-or");
// "No evidence" is not "evidence it is false".
assert_ne!(Credence::Unknown, Credence::point(0.0)?);
let scale = LevelScale::new(vec!["low".into(), "medium".into(), "high".into()])?;
assert_eq!(scale.to_level(&Credence::point(0.9)?)?, 2);
# Ok::<(), EpError>(())
```

A longer runnable example, with the reasons printed: `cargo run -p epistemologicant-credence --example combine` (run it from a checkout of the repository; the crates.io package also contains `examples/combine.rs`).

Constructors and signatures: `Credence::point(p)?` and `Credence::interval(lo, hi)?` return `Result<Credence, EpError>`; `LevelScale::new(Vec<String>)?` builds a scale. `Credence::Ordinal(usize)` is the ordinal variant; levels split `[0, 1]` into equal-width parts; `to_level` returns `Result<usize, EpError>`, and an ordinal outside the scale returns `Err(EpError::LevelOutOfScale { level, levels })`. `to_level` puts a point on a level boundary in the higher level (the top level includes 1.0); an interval inside one level gives that level, and an interval spanning two returns `Err(EpError::StraddlesLevels)`. `combine_independent` skips `Unknown` inputs (a reason says how many) and combines the rest by noisy-OR. `brier(&[(Credence, bool)])` and `log_score(&[(Credence, bool)])` return `Result<f64, EpError>`, both lower-is-better (0 is perfect): Brier is the mean of `(p - outcome)^2` and the log score is the mean of minus the natural log of the probability given to what actually happened, so a forecast of 0.2 for something that did not happen is scored as 0.8 given to it. A probability of 0 given to what happened scores infinity (not an error). If every input to `combine_independent` is `Unknown` the result is `Unknown`, not zero (reason `credence.independent.all-unknown`). An interval is refused by the scores with `Err(EpError::ScoringNeedsPoint)`, an `Unknown` with `Err(EpError::UnknownValue)`, and an empty list with `Err(EpError::Empty)`. `combine_independent` of independent points is noisy-OR, `1 - (1-p1)(1-p2)...` (three points of 0.5 give 0.875). `Credence::Ordinal(n)` maps straight to level `n` of the scale. Independence is the caller's claim in `combine_independent`; `epistemologicant-evidence` checks it. `log_score` uses `ln` and is not bit-stable across platforms.

Deterministic: ordered collections, no clock, no RNG. Rust 1.88 or newer. Yank policy: a release with a wrong result is yanked and replaced by a patch version; a release that merely lacks something is not.

Licence: MIT OR Apache-2.0.
