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

What follows from a base is your logic: implement `Logic<F>`, which has two methods, `entails(&self, base: &[F], f: &F) -> bool` and `negate(&self, f: &F) -> F`. `PropLogic` (truth table, at most 16 atoms) is the reference for tests and examples. The three operations all return `Result<Verdict<Base<I, F>>, EpError>`: `expand(&base, id, formula, rank)` (no logic, no consistency check), `contract(&logic, &base, &formula)` (takes the formula by reference; a formula that does not follow leaves the base unchanged) and `revise(&logic, &base, id, formula, rank)`; `rank` is a `u32`, `Prop::atom` takes a `&str`, and a `Base` offers `insert` (returns `Result<(), EpError>`), `contains(&id)`, `get(&id)` (an `Option<(&F, u32)>`: the formula and its rank), `ids()` (a `Vec` of the ids in order), `len` and `is_empty`. `Prop` has `atom`, `not`, `and`, `or` and `imp`, and is `Clone`. `revise` returns a `Verdict`: `.value` is the new `Base` and `.reasons` lists one `Reason` per item (`.rule` is `revision.kept`, `revision.dropped` or `revision.expand`, plus `revision.contract.vacuous` when the negation of the new sentence does not follow from the base, so nothing is removed; `.note` says why). Ids can be any type that is `Ord + Clone + Debug` (the example uses `&str`, so `contains` takes `&&str`). Reasons come in id order, kept and dropped items first, then one `revision.expand` reason for the new sentence; a dropped item's note reads `lowest rank N in kernel [ids]`: the kernel is the smallest set of items that together entail what is being given up (for `revise`, the negation of the new sentence; the note does not print that formula), and N is the lowest rank in it, which is the item that gives way (so contracting `b` from `a` (rank 4) and `a -> b` (rank 3) drops `a -> b`). A new sentence is always added: it wins over any existing item that contradicts it, whatever the ranks. Errors are `EpError`, and the variants carry a message string: using an id twice (in `insert`, `expand` or `revise`) gives `DuplicateItem`; `revise` (not `insert` or `expand`) refuses a sentence that contradicts itself on its own, such as `p and not p`, with `BadParam`; more than 16 items give `BadParam` from `contract` and `revise` (`insert` and `expand` have no cap), and `PropLogic::check(&base, &formula)` returns it for a base and formula that together use more than 16 atoms (the operations do not call it for you: `PropLogic`'s `entails` panics above 16 atoms, so call `check` first). For your own `Logic<F>`: the formula type needs `Clone + Debug`; `contract` calls only `entails` (`negate` is used by `revise` alone); `entails(base, f)` should say yes to any `f` when the formulas in `base` are inconsistent (the kernel search relies on it); `contract` gives a `revision.kept` or `revision.dropped` reason per item (notes `"id" kept` and `"id" dropped: lowest rank N in kernel [ids]`), or one `revision.contract.vacuous` (note `<formula> does not follow from the base; nothing removed`, no kept reasons, the base returned unchanged) when there is nothing to remove, or one `revision.contract.tautology` (the base unchanged) when the formula follows from nothing at all. `revise` calls `contract` first, so its vacuous reason is that same rule; it has no id and comes before the other reasons, the `revision.expand` reason last. `Reason` has the public fields `.rule` and `.note`, both printable with `{}`. After an error nothing is changed. Equal ranks are a tie: the smaller id goes, and a tie between several items is named as `TIE` in the reason.

**Honest limits.** The postulates and definitions were read in the Stanford Encyclopedia entry "Logic of Belief Revision" (Hansson) and, in Alchourrón, Gärdenfors and Makinson (1985, pp. 511-530 of the original, all but the first page); kernel contraction was read through two later papers (Fermé, Sáez and Sanz 2003; Ribeiro 2022), and Hansson's 1994 paper itself was not read. See `docs/READING-REVISION.md` in the repository. The Recovery postulate does not hold for bases, and a test shows it failing. Kernels are enumerated exhaustively: more than 16 items are refused. No iterated-revision postulates: you may chain `revise` calls, but each one looks only at the base it is given, not at how it was reached, and a later revision can drop an item an earlier one added.

A first, unreleased `State` type (on a branch, not in any published version) keeps every asserted item and replays them through `revise` to give the held set, so a retracted input lets items it displaced return; it has no reasons for dormant items and no tie rule yet.

Deterministic: ordered collections, no clock, no RNG. Rust 1.88 or newer. Yank policy: a release with a wrong result is yanked and replaced by a patch version; a release that merely lacks something is not.

Licence: MIT OR Apache-2.0.
