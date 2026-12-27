# epistemologicant-justify

Justification tracking: claims with grounds, retraction that reports exactly what lost support, and a status with reasons.

Part of [EpistemologicAnt](https://github.com/ThinkersJournal/epistemologicant), the epistemology tool libraries. **Status: early (0.0.x); pre-1.0 the second version number is the breaking-change number.**

```toml
epistemologicant-justify = "0.0"
```

```rust
use epistemologicant_justify::*;

let mut j = Justifications::new();
let obs = j.assert("wet-grass", Ground::Premise { label: "saw it".into() });
j.assert("it-rained", Ground::Inference { antecedents: vec!["wet-grass"] });
assert_eq!(j.status(&"it-rained").value, Status::Held);
let fallout = j.retract(obs)?; // withdraw the observation
assert_eq!(fallout.lost, vec!["it-rained", "wet-grass"]);
assert_eq!(j.status(&"it-rained").value, Status::Unsupported);
# Ok::<(), EpError>(())
```

A longer runnable example, with the reasons printed: `cargo run -p epistemologicant-justify --example retract_observation` (run it from a checkout of the repository; the crates.io package also contains `examples/retract_observation.rs`).

`status(&claim)` returns a `Verdict<Status>` (`Held`, `Unsupported` or `Contradicted`, all `Debug`); its `.reasons` is a `Vec<Reason>`. `retract` returns a `Fallout` whose `.lost` lists the claims that lost support in claim order (the order of the claim type, not the order they were derived). `Justifications<C>` is generic over the claim type (`&str` works); `assert` returns the `GroundId` that `retract` takes, and `retract` returns `Result<Fallout<C>, EpError>`; asserting the same claim again adds a second, independent ground, and the claim stays `Held` until every ground is retracted. A claim whose only antecedent loses support becomes `Unsupported` and appears in `.lost` too. `contradict(a, b)` declares two claims contradictory (symmetric) and returns nothing; while both are supported, both report `Contradicted` and neither is picked, and when one loses its support the other is `Held` again. A `Reason` has public `rule` and `note` fields, and both print with `{}`. `EpError` comes with the glob import.

Grounds are monotone (no "out" antecedents). Contradiction is reported, never resolved by picking a side; same-source contradiction is not distinguished.

Deterministic: ordered collections, no clock, no RNG. Rust 1.88 or newer. Yank policy: a release with a wrong result is yanked and replaced by a patch version; a release that merely lacks something is not.

Licence: MIT OR Apache-2.0.
