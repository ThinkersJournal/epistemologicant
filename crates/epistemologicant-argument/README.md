# epistemologicant-argument

Abstract argumentation in the style of Dung: arguments and an attack relation, grounded, complete, preferred and stable semantics, and reasons for the grounded verdict.

Part of [EpistemologicAnt](https://github.com/ThinkersJournal/epistemologicant), the epistemology tool libraries. **Status: early (0.0.x); pre-1.0 the second version number is the breaking-change number.**

```toml
epistemologicant-argument = "0.0"
```

```rust
use epistemologicant_argument::*;

let mut f = ArgumentationFramework::new();
for a in ["a", "b", "c"] {
    f.add_argument(a);
}
f.add_attack("b", "a")?; // b attacks a
f.add_attack("c", "b")?; // c attacks b, so c defends a
assert_eq!(f.grounded()["a"], Label::In); // reinstated
assert_eq!(f.explain(&"b")?.reasons[0].rule, "argument.out");
assert_eq!(f.extensions(Semantics::Preferred)?.len(), 1);
# Ok::<(), EpError>(())
```

A longer runnable example, with the reasons printed: `cargo run -p epistemologicant-argument --example semantics`.

`add_argument` returns a `bool` (true when the argument was new). `extensions(Semantics::Grounded)` returns one set (the `In` arguments) and has no size limit. `grounded()` returns a map from argument to `Label` (`In`, `Out` or `Undecided`); `extensions(Semantics::...)` returns `Result<Vec<BTreeSet<A>>, EpError>`, a list of sets (`Preferred` and `Stable` both exist; two arguments attacking each other give two preferred extensions and leave both `Undecided` in the grounded labelling). `Semantics` has the variants `Grounded`, `Complete`, `Preferred` and `Stable`. `add_attack(a, b)` returns `Err(EpError::UnknownItem(..))` if either argument was not added first, and the framework is unchanged. On an odd attack cycle alone (a attacks b, b attacks c, c attacks a) nothing is decided: every argument is `Undecided` in the grounded labelling, the only `Complete` and `Preferred` extension is the empty set, and there is no `Stable` extension (the list is empty). An unattacked argument is `In` (its `explain` note says so), and an argument attacked by an `In` argument is `Out`. `explain(&arg)` returns `Result<Verdict<Label>, EpError>` (the `.value` is the argument's `Label`, `.reasons` says why). Arguments are any type that is `Ord + Clone + Debug` (`&str` works), and `{:?}` prints both results as a map and as a list of sets. `EpError` comes with the glob import and implements `Display`. Above 20 arguments (`ENUMERATION_LIMIT`) `extensions` returns `Err(EpError::TooLarge { arguments, limit })` at once, before any work, for the `Complete`, `Preferred` and `Stable` semantics (`arguments` is how many you have, `limit` is 20); `Semantics::Grounded`, `grounded()` and `explain` have no such limit.

**Honest limits.** Dung (1995) was not read; the definitions were read second hand. Complete, preferred and stable extensions are exhaustive and refused above 20 arguments.

Deterministic: ordered collections, no clock, no RNG. Rust 1.88 or newer. Yank policy: a release with a wrong result is yanked and replaced by a patch version; a release that merely lacks something is not.

Licence: MIT OR Apache-2.0.
