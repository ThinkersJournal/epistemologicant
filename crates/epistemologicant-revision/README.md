# epistemologicant-revision

Belief revision over finite ranked belief bases: expansion, kernel contraction, and revision by the Levi identity, with a reason for every item kept or dropped.

Part of [EpistemologicAnt](https://github.com/ThinkersJournal/epistemologicant), the epistemology tool libraries. **Status: early (0.0.x); pre-1.0 the second version number is the breaking-change number.**

```toml
epistemologicant-revision = "0.0"
```

```rust
use epistemologicant_revision::*;

let p = Prop::atom;
let mut b = Base::new();
b.insert("rain", p("rain"), 3)?;                       // rank: higher is kept
b.insert("rule", p("rain").imp(p("wet")), 1)?;
let v = revise(&PropLogic, &b, "dry", p("wet").not(), 5)?;
assert!(v.value.contains(&"rain") && !v.value.contains(&"rule")); // the loosely held rule gave way
# Ok::<(), EpError>(())
```

A longer runnable example, with the reasons printed: `cargo run -p epistemologicant-revision --example revise` (in the repository, not the crates.io download).

What follows from a base is your logic: implement `Logic`. `PropLogic` (truth table, at most 16 atoms) is the reference for tests and examples. Equal ranks are a tie: the smaller id goes and the reason says so.

**Honest limits.** The postulates and definitions were read in the Stanford Encyclopedia entry "Logic of Belief Revision" (Hansson); the original papers (Alchourrón, Gärdenfors and Makinson 1985; Hansson 1994 on kernel contraction) were not read. See `docs/READING-REVISION.md` in the repository. The Recovery postulate does not hold for bases, and a test shows it failing. Kernels are enumerated exhaustively: more than 16 items are refused. No iterated revision.

Deterministic: ordered collections, no clock, no RNG. Rust 1.88 or newer. Yank policy: a release with a wrong result is yanked and replaced by a patch version; a release that merely lacks something is not.

Licence: MIT OR Apache-2.0.
