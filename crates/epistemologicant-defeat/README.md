# epistemologicant-defeat

Defeasible reasoning: reasons, rebutting and undercutting defeaters, ranked conflict, and a skeptical verdict with reasons.

Part of [EpistemologicAnt](https://github.com/ThinkersJournal/epistemologicant), the epistemology tool libraries. **Status: early (0.0.x); pre-1.0 the second version number is the breaking-change number.**

```toml
epistemologicant-defeat = "0.0"
```

```rust
use epistemologicant_defeat::*;

let mut s = DefeasibleSystem::new();
s.assert("looks-red", &[], 1, "perception");
let red = s.assert("red", &["looks-red"], 1, "it looks red");
assert_eq!(s.status(&"red").value, Standing::In);
s.assert("red-light", &[], 1, "lighting report");
s.undercut(red, "red-light")?; // cuts the reason, does not say "not red"
assert_eq!(s.status(&"red").value, Standing::Out);
s.assert("not-red", &[], 5, "spectrometer");
s.contradict("red", "not-red"); // a rebuttal: the stronger rank wins
assert_eq!(s.status(&"not-red").value, Standing::In);
# Ok::<(), EpError>(())
```

A longer runnable example, with the reasons printed: `cargo run -p epistemologicant-defeat --example retraction`.

`assert(claim, antecedents, rank, label)` returns a `ReasonId`, which `undercut` takes. `status(&claim)` returns a `Verdict<Standing>` whose value is `In`, `Out` or `Undecided`; a rebuttal between equal ranks leaves both claims `Undecided`. `EpError` comes with the glob import. `Standing` is `Debug`; `status` returns a `Verdict<Standing>` whose `.reasons` is a `Vec<Reason>`, and `contradict(a, b)` is symmetric and returns nothing. `DefeasibleSystem<C>` is generic over the claim type (`&str` works); `assert` returns the `ReasonId` that `undercut` takes, and an undercutter is just a claim asserted as a premise. `retract(reason_id)` returns `Result<Vec<Change<C>>, EpError>`, where each `Change` has public `claim`, `before` and `after` (`Standing`) fields and lists only claims whose standing changed, in claim order; retracting a stronger reason returns the claims it decided to their earlier standing (equal ranks: both `Undecided` again). `undercut(reason_id, by_claim)` returns `Result<(), EpError>` (not the changes: compare `status` before and after, or use `retract`); the undercutting claim is asserted like any other, and `contradict(a, b)` makes the reasons for `a` and `b` rebut each other, so it is declared between claims you assert. Reason ids count from 0 in assertion order. A `Reason` has public `rule` and `note` fields, and both print with `{}`. When the only rebutter of a claim is dead (for example undercut), the claim is `In` again. A reason that is undercut is dead even if a stronger reason also rebuts it: the explanation names the undercutter first.

**Honest limits.** "A higher rank beats a lower one in a rebuttal" is this project's own design choice, not Pollock's. Pollock (1987) was not read; its definitions were read second hand.

Deterministic: ordered collections, no clock, no RNG. Rust 1.88 or newer. Yank policy: a release with a wrong result is yanked and replaced by a patch version; a release that merely lacks something is not.

Licence: MIT OR Apache-2.0.
