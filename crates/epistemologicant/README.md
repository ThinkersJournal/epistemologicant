# epistemologicant

One dependency for the EpistemologicAnt tool libraries: credence, evidence, justify, record, defeat and argument, each re-exported under its own module behind a feature of the same name (all on by default).

Part of [EpistemologicAnt](https://github.com/ThinkersJournal/epistemologicant). **Status: early (0.0.x); pre-1.0 the second version number is the breaking-change number.**

```toml
epistemologicant = "0.0"   # or default-features = false, features = ["record"]
```

```rust
use epistemologicant::{credence::*, evidence::EvidenceGraph, EpError};

let mut g = EvidenceGraph::new();
g.add_item("agency-report", "agency", &[])?;
g.add_item("paper-a", "paper-1", &["agency-report"])?; // repeats the report
g.add_item("survey", "survey-1", &[])?;
// Two items, but are they independent? paper-a derives from the report, the survey does not.
let c = g.corroborate(&["agency-report", "paper-a", "survey"])?.value;
assert_eq!(c.independent_count(), 2); // the report and paper-a count once
let both = combine_independent(&[Credence::point(0.5)?, Credence::point(0.5)?])?;
assert_eq!(both.value, Credence::Point(0.75));
# Ok::<(), EpError>(())
```

What each module holds (the same names as in the crate's own README, linked from its page on crates.io): `credence` has `Credence`, `LevelScale`, `combine_independent`, `brier` and `log_score`; `evidence` has `EvidenceGraph`; `justify` has `Justifications`; `record` has `SourceRecord` and `Params`; `defeat` has `DefeasibleSystem`; `argument` has `ArgumentationFramework` (`new`, `add_argument`, `add_attack`, `grounded`, `extensions`), `Semantics` (`Grounded` among its variants) and `Label`; `revision` (opt-in: `features = ["revision"]`; not in the 0.0.8 release) has `Base`, `Prop`, `PropLogic`, `expand`, `contract` and `revise`. Features are named as the modules are; `evidence` and `record` turn `credence` on too. `EpError`, `Reason`, `Verdict` and `Provenance` are always available at the top level, whatever features you pick. The example above is the body of a function that returns `Result<(), EpError>`, because it uses `?`. `"0.0"` in the dependency line means any 0.0.x release.

In `add_item(id, source, derived_from)` the last argument lists the items this one repeats or comes from. `corroborate(..).value.clusters` is a `Vec<Vec<I>>` of dependent items. To combine credences without counting a cluster twice, call `combine_corroborated(&[(id, credence)])` on the graph (details in the `-evidence` README).

The umbrella has no code of its own. Everything is generic over your ids, deterministic, and carries `reasons` (a stable rule id and a note) on every verdict. A usage page is `docs/USAGE.md` in the repository.

**Honest limits.** Independence is a structural test on the derivation you record. The defeat crate's rank rule is this project's own design choice, not Pollock's; Pollock (1987) and Dung (1995) were not read, their definitions were read second hand.

Rust 1.88 or newer. Yank policy: a release with a wrong result is yanked and replaced by a patch version; a release that merely lacks something is not.

Licence: MIT OR Apache-2.0.
