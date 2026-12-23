# epistemologicant-record

Per-source, per-topic reliability from observed outcomes, shrunk toward a baseline while evidence is thin and recency-weighted so a source can recover.

Part of [EpistemologicAnt](https://github.com/ThinkersJournal/epistemologicant), the epistemology tool libraries. **Status: early (0.0.x); pre-1.0 the second version number is the breaking-change number.**

```toml
epistemologicant-record = "0.0"
```

```rust
use epistemologicant_record::*;

// Baseline 50%, worth 4 observations; observations halve in weight every 100 time units.
let mut r = SourceRecord::new(Params::new(0.5, 4.0, 100)?);
assert_eq!(r.reliability(&"wire", &"physics", 0)?.reasons[0].rule, "record.baseline-only");
for t in 0..8 {
    r.observe("wire", "physics", true, t); // a good outcome at time t
}
let v = r.reliability(&"wire", &"physics", 8)?;
assert_eq!(v.reasons[0].rule, "record.shrunk");
# Ok::<(), EpError>(())
```

A longer runnable example, with the reasons printed: `cargo run -p epistemologicant-record --example recovery`.

`Params::new(baseline, prior_strength, half_life)`: the half-life is a whole number of your own time units. `observe(source, topic, good, time)` takes the time as that same integer. `reliability(&source, &topic, now)` returns a `Verdict` whose `.value` is a `Credence`. `EpError` comes with the glob import (the other epistemologicant crates re-export the same `EpError`, so several globs can be used together). The value is `(prior_strength * baseline + weighted good) / (prior_strength + weighted total)`, where each observation is weighted by age (halving every half-life); a `Point(x)` reads as the estimated probability that the source's next outcome is good. A source or topic never mentioned is not an error: it gives `Ok` with the baseline and `record.baseline-only`. `observe` returns nothing. `set_parent(child, parent)` puts a topic under a broader one (a link that would make a cycle is refused with `TopicCycle` and leaves the existing links unchanged); `reliability` on a topic pools its own observations with those of every topic below it, so a broad topic reflects its sub-topics and a narrow one only itself (a narrow topic with no observations of its own gives `record.baseline-only`, even if its parent has data). A topic has at most one parent; a second `set_parent` for the same child replaces the first. `set_parent` returns a `Result` (it does not panic); a topic under itself is a cycle, and linking the same pair again is allowed. "Below" is transitive (grandchildren count), pooled observations are weighted by age exactly like a topic's own, and a topic with no observations anywhere in its subtree gives `record.baseline-only`. `TopicCycle` is a variant of `EpError`, as is `FutureObservation { at, now }`, which `reliability` returns when an observation is dated after `now`.

What counts as a good outcome, the baseline, the prior strength and the half-life are your data. No clock is read: you pass `now`.

Deterministic: ordered collections, no clock, no RNG. Rust 1.88 or newer. Yank policy: a release with a wrong result is yanked and replaced by a patch version; a release that merely lacks something is not.

Licence: MIT OR Apache-2.0.
