# epistemologicant-revision

Belief revision over finite ranked belief bases: expansion, kernel contraction, and revision by the Levi identity, with a reason for each item of the base that a contraction kept or dropped.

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

**State (in the repository, in no published version yet).** `State<I, F>` is generic over the id and formula types, as `Base` is; `State::new()` makes an empty state. It keeps a log of the items asserted and not retracted, in assertion order. `assert(id, formula, rank)` returns `Result<(), EpError>` and adds one (a repeated id gives `DuplicateItem`, with the same text as above). `retract(&id)` returns `Result<(), EpError>` and removes the item from the log; an id that is not in the log, never asserted or already retracted, gives `UnknownItem` with the message `no such evidence item: "x"`. `items()` returns the log as `Vec<(&I, &F, u32)>`, in assertion order, without the retracted ones. `held(&logic)` returns `Result<Verdict<Base<I, F>>, EpError>`: it replays the log through `revise`, so `.value` is the held base, `.reasons` are the reasons of every replay step in order (each step is one `revise`, so an input that clashes with nothing adds a `revision.contract.vacuous` reason and a `revision.expand` reason: a log of three items gives more than three reasons), a later input that clashes with an earlier one wins whatever the ranks, and retracting an input lets the items it displaced return. `dormant(&logic)` returns `Result<Vec<(I, String)>, EpError>`: the logged items that are not held, each with the note of the reason it was dropped. `assert` does not check the formula: one that contradicts itself is accepted, and then `held` and `dormant` return `BadParam` (the same message as for `revise`) until it is retracted. No postulate is claimed for it.

A longer runnable example, with the reasons printed: `cargo run -p epistemologicant-revision --example revise` (run it from a checkout of the repository; the crates.io package also contains `examples/revise.rs`).

The code block above is a doctest: the last line, `# Ok::<(), EpError>(())`, starts with `# ` so rustdoc hides it. In your own `main`, return `Result<(), EpError>` and end with `Ok(())`.

What follows from a base is your logic: implement `Logic<F>`, which has two methods, `entails(&self, base: &[F], f: &F) -> bool` and `negate(&self, f: &F) -> F`. `PropLogic` (truth table, at most 16 atoms) is the reference for tests and examples. `Prop` has `atom` (takes a `&str`), `not`, `and`, `or` and `imp`, and is `Clone`. Ids can be any type that is `Ord + Clone + Debug` (the example uses `&str`, so `contains` takes `&&str`); `rank` is a `u32`.

**Operations.** All three return `Result<Verdict<Base<I, F>>, EpError>`:

- `expand(&base, id, formula, rank)`: adds the item; no logic, no consistency check; its verdict has the single `revision.expand` reason (no `kept` reasons for the old items).
- `contract(&logic, &base, &formula)`: takes the formula by reference; a formula that does not follow leaves the base unchanged.
- `revise(&logic, &base, id, formula, rank)`: contracts by the negation of the new sentence, then expands. A new sentence is always added: it wins over any existing item that contradicts it, whatever the ranks.

**The base.** `Base` is `Clone` (and `Debug`, `PartialEq`). It offers `Base::new()`, `insert` (returns `Result<(), EpError>`), `contains(&id)`, `get(&id)` (an `Option<(&F, u32)>`: the formula and its rank), `ids()` (a `Vec` of the ids, sorted), `len` and `is_empty`.

**The verdict.** `.value` is the new `Base`; `.reasons` is a `Vec<Reason>` with one `Reason` per item. A `Reason` has the public fields `.rule` and `.note`, both printable with `{}`. Ids inside notes are printed with `{:?}`, so a `&str` id appears quoted. The rules and notes:

- `revision.kept`: note `"id" kept`.
- `revision.dropped`: note `"id" dropped: lowest rank N in kernel ["id", ...]`. The kernel is the smallest set of items that together entail what is being given up (for `revise`, the negation of the new sentence; the note does not print that formula), and N is the lowest rank in it, which is the item that gives way (so contracting `b` from `a` (rank 4) and `a -> b` (rank 3) drops `a -> b`). Equal ranks are a tie: the smaller id goes, and a tie between several items adds `; TIE at rank N among [ids], took the smallest id` to the end of the dropped note.
- `revision.expand`: note `"id" added at rank N: <Debug form of the formula>`; one, last.
- `revision.contract.vacuous`: the formula does not follow from the base, so nothing is removed (note `<formula> does not follow from the base; nothing removed`, no kept reasons, the base returned unchanged). For `revise` it has no id and comes before the other reasons.
- `revision.contract.tautology`: the formula follows from nothing at all (with `PropLogic` you reach it through `contract`, not `revise`: `revise` contracts the negation of the new sentence, and a sentence that contradicts itself is refused); the base is unchanged (note `<formula> follows from nothing at all; it cannot be contracted, base unchanged`). Formulas in notes print in `Debug` form, for example `Not(Atom("r"))` or `Or(Atom("p"), Not(Atom("p")))`.

Reasons come in id order, kept and dropped items first, then the `revision.expand` reason for the new sentence. When several kernels exist, the lowest-ranked item of each kernel goes (smallest id on a tie), and an item whose removal turns out not to be needed is given back; each dropped note names one kernel the item sits in. `Verdict`, `Reason` and `Base` implement `Debug`; a `Reason` also has a `span` field (`None` here, not used by this crate).

**Errors.** `EpError`, `Verdict` and `Reason` are exported by the glob import. `EpError` implements `Display` and `std::error::Error` (so `?` works into `Box<dyn Error>`); `DuplicateItem` and `BadParam`, the two it returns here, each carry a message string. Using an id twice (in `insert`, `expand` or `revise`) gives `DuplicateItem`; printed with `{}` it reads `evidence item added twice: "x"` (the id in `Debug` form). `revise` (not `insert` or `expand`) refuses a sentence that contradicts itself on its own, such as `p and not p`, with `BadParam` (printed: `bad parameter: <formula> contradicts itself, so revision cannot add it`). More than 16 items give `BadParam` from `contract` and `revise` (printed: `bad parameter: 17 items; kernels are enumerated exhaustively, at most 16`) (`insert` and `expand` have no cap), and `PropLogic.check(&base, &formula)` (a method on `&self`; it returns `Result<(), EpError>`, `Ok(())` when the limit holds) returns `BadParam` for a base and formula that together use more than 16 atoms (printed: `bad parameter: 18 atoms; truth tables are limited to 16`) (the operations do not call it for you: `PropLogic`'s `entails` panics above 16 atoms, so call `check` first). After an error nothing is changed.

**Your own `Logic<F>`.** The formula type needs `Clone + Debug`. `contract` calls only `entails` (`negate` is used by `revise` alone). `entails(base, f)` should say yes to any `f` when the formulas in `base` are inconsistent (the kernel search relies on it).

**Honest limits.** The postulates and definitions were read in the Stanford Encyclopedia entry "Logic of Belief Revision" (Hansson) and, in Alchourrón, Gärdenfors and Makinson (1985, pp. 511-530 of the original, all but the first page); kernel contraction was read through two later papers (Fermé, Sáez and Sanz 2003; Ribeiro 2022), and Hansson's 1994 paper itself was not read. See `docs/READING-REVISION.md` in the repository. The Recovery postulate does not hold for bases, and a test shows it failing. Kernels are enumerated exhaustively: more than 16 items are refused. No iterated-revision postulates: you may chain `revise` calls, but each one looks only at the base it is given, not at how it was reached, and a later revision can drop an item an earlier one added.

Deterministic: ordered collections, no clock, no RNG. Rust 1.88 or newer. Yank policy: a release with a wrong result is yanked and replaced by a patch version; a release that merely lacks something is not.

Licence: MIT OR Apache-2.0.
