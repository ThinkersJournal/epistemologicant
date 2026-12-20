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

What follows from a base is your logic: implement `Logic`. `PropLogic` (truth table, at most 16 atoms) is the reference for tests and examples. `revise(&logic, &base, id, formula, rank)` returns a `Verdict`: `.value` is the new `Base` and `.reasons` lists one `Reason` per item (`.rule` is `revision.kept`, `revision.dropped` or `revision.expand`; `.note` says why). Ids can be any type that is `Ord + Clone + Debug` (the example uses `&str`, so `contains` takes `&&str`). Reasons come in id order, kept and dropped items first, then one `revision.expand` reason for the new sentence; a dropped item's note names the kernel, the smallest set of items that together entail what is being given up (for `revise`, the negation of the new sentence), and the lowest rank in it. A new sentence is always added: it wins over any existing item that contradicts it, whatever the ranks. Errors are `EpError`: inserting an id twice gives `DuplicateItem`, and a sentence that contradicts itself on its own (build one with `Prop::and`, `or`, `not`, `imp`) gives `BadParam`; either way nothing is changed. Equal ranks are a tie: the smaller id goes, and a tie between several items is named as `TIE` in the reason.

**Honest limits.** The postulates and definitions were read in the Stanford Encyclopedia entry "Logic of Belief Revision" (Hansson); the original papers (Alchourrón, Gärdenfors and Makinson 1985; Hansson 1994 on kernel contraction) were not read. See `docs/READING-REVISION.md` in the repository. The Recovery postulate does not hold for bases, and a test shows it failing. Kernels are enumerated exhaustively: more than 16 items are refused. No iterated-revision postulates: you may chain `revise` calls, but each one looks only at the base it is given, not at how it was reached, and a later revision can drop an item an earlier one added.

Deterministic: ordered collections, no clock, no RNG. Rust 1.88 or newer. Yank policy: a release with a wrong result is yanked and replaced by a patch version; a release that merely lacks something is not.

Licence: MIT OR Apache-2.0.
