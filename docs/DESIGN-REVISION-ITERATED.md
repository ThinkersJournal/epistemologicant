# Iterated belief revision: design note

Status: draft 2026-12-24 by the epistemologicant lane (row from pm-ants, audit of 2026-12-24). At that date nothing was built (see "Built so far" for what is built now). Reading is partial and
stated below (the original of Darwiche-Pearl and of AGM 1985 were read in part on 2026-12-24); every claim about a postulate names the source and page it came from, and no claim is made about a source that was not read.

## The problem
`revise` takes a `Base` and returns a new `Base`. Applied twice, it works, but the second call sees only the result of the first: an item the first
call dropped is gone, and so is the information that it was dropped for something. Two bases with the same held items, reached by different
histories, then behave the same. The literature's point (Darwiche and Pearl 1997, pp. 2-3, 6-7)
is that an agent's state carries more than its belief set (an ordering over possible worlds, or for us a ranked base), and that the one-step
AGM postulates say nothing about how that state changes from one revision to the next. Iterated revision is the study of that change.

## What was read
Full record, with pages: `docs/READING-REVISION.md`. In one line each:
- Darwiche and Pearl (1997): **read in the original, pp. 1-29, all of it** (supplied by CireSnave).
- Alchourron, Gardenfors and Makinson (1985): **read in the original, pp. 511-530** (p. 510, the title page and abstract, not read).
- Fermé, Sáez and Sanz (2003) pp. 183-188 of 183-195 and Ribeiro (2022) pp. 299-308 (all): **SECONDARY** (later papers on kernel contraction that cite Hansson 1994).
- SEP (Hansson; free to read, no reuse licence named, cited only) and Wikipedia (CC BY-SA 4.0, nothing reproduced): secondary, by delegated readers.
- **Hansson (1994) is unread** (no copy could be found).
Nothing is copied from any of them; the wording below is this lane's own.

## The postulates, as the original states them (own wording; Darwiche and Pearl 1997, pp. 6-7, 11, 14-16)
`psi` is the current epistemic state, `mu` the first input, `alpha` the second. The paper revises *epistemic states*, not belief sets, and weakens AGM's "equivalent belief sets give equivalent results" to "identical states give equivalent results" (pp. 6-7).
- **C1**: if `alpha` entails `mu`, revising by `mu` then `alpha` is the same as revising by `alpha` alone (p. 11).
- **C2**: if `alpha` contradicts `mu`, the same (p. 11).
- **C3**: if revising `psi` by `alpha` alone would make you believe `mu`, you still believe `mu` after `mu` then `alpha` (p. 11).
- **C4**: if revising `psi` by `alpha` alone would not rule out `mu`, `mu` is still not ruled out after `mu` then `alpha` (p. 11).
In the order-over-worlds form (Theorem 13, p. 14): the first two keep the comparisons among worlds that satisfy `mu`, and among worlds that do not; the third and fourth keep comparisons between a `mu`-world and a non-`mu`-world, one direction each. A Spohn-style ranking operator satisfies the AGM-style postulates for states and C1-C4 (Theorem 14, p. 15); the paper gives AGM-compatible operators that violate each of C1 to C4 (Appendix A, pp. 19-21), and shows that on belief sets AGM plus C1 gives C3 and C4 while on epistemic states they are independent of C1 (pp. 16, 26-27). It also states that C2 cannot be had together with AGM's requirement that revision depend only on the belief set (p. 7).
Not claimed anywhere: that any operator in this crate satisfies any of them. A postulate is claimed only after a test passes, with a known-bad run.

## Shape (recommended)
1. **The state is a ranked base that remembers.** A new type `State<I, F>` holds *every* item ever asserted, each with its rank and an `asserted`
   sequence number, plus the current held set derived from them. `held(&logic, &state) -> Base<I, F>` is the view: the same thing `revise`
   returns today. This is a prioritised-base reading of "state carries more than belief set", not the world-ordering of the sources; the link is
   a claim to **test**, not to assume.
2. **`assert(&logic, &state, id, formula, rank) -> Verdict<State>`** adds an item and recomputes the held set by the rule `revise` already uses
   (kernels, lowest rank gives way first, a reason per item). A dropped item stays in the state as *dormant*, with the reason it was dropped.
3. **`retract(state, id) -> Verdict<State>`**: the caller withdraws an input; items it displaced may return to held. This is the operation
   a consumer cannot get from today's `revise`, and it makes the history visible rather than lossy.
4. **Equal rank** is broken by assertion order (later input wins) *only if the caller picks it via a `TieBreak` argument*; the default keeps
   the existing behaviour, a tie the verdict reports (the one-step rule in `DESIGN-REVISION.md`). Choosing "later wins" gives a recency-ordered
   operator; choosing "earlier wins" gives an entrenchment of old beliefs. Neither is claimed to be a named operator from the sources.
5. **Deterministic**, ordered collections, caller ids, no clock: the same conventions as the first slice. Depends on `-core` only.

## Out of scope (stated, not built)
- Numeric ranking transmutations (Spohn-style kappa) and world-ordering epistemic states with arbitrary `Logic`: they need models, which a
  caller-supplied `Logic` does not give; only `PropLogic` could.
- Any claim that `State` satisfies the Darwiche-Pearl postulates *in general*. The plan is to measure them on `PropLogic` and report which hold.
- Multiple simultaneous inputs, merging, update (as opposed to revision).
- Anything resting on Hansson (1994), which is unread (see the last section).

## Tests to write first
1. Today's behaviour pinned: `held(assert(...))` on a fresh `State` equals `revise` on the same base, for the existing fixtures.
2. First-postulate shape: for `PropLogic` and small atom sets, `assert mu` then `assert alpha` (with `alpha` entailing `mu`) holds the same items
   as `assert alpha` alone, over all pairs from a fixed formula list. Run, count, and record which pairs fail and why; **a failure is
   data, not a bug to hide**, and is written into the docs with its counterexample, as `recovery_fails_on_bases` is.
3. The same for the second, third and fourth postulates, stated as "belief held after" checks on the held set.
4. Retract undoes assert: `retract(assert(s, x), x)` holds what `s` held (a property that today's `revise` cannot have).
5. Dormant items are never lost: every id ever asserted is in the state, and every drop has a reason.
6. Determinism: shuffled insertion order of the same asserts gives the same held set when ranks are distinct.
7. Known-bad for each test, as elsewhere, then a mutation run with the record updated.

## Built so far
- `State` exists in a first form: a log of asserted items in assertion order, `assert` (refuses a duplicate id), `retract` (an unknown or already-retracted id is an error), `items` (everything asserted, held or not), `held`, which replays the log through `revise` (the later clashing input wins, whatever the ranks), and `dormant`, which lists each asserted item that is not held with its `revision.dropped` note. `tests/state.rs` has 13 tests, written first except the last, which was written for a mutation miss (see `docs/MUTATION-RECORD.md`); against stubs the held tests failed by name and 2 of the 4 first dormant tests failed (the other 2 passed against the stub, so they were checked only by breaking the code). Each break of `state.rs` that was tried made at least one test fail by name; the one test that cannot fail for deterministic code is labelled a smoke test.
- `TieBreak` (item 4 of the shape above): **dropped** (2026-12-28). `Policy` covers the choice it was for: `RankFirst` gives equal ranks to the later assertion, and `revise` on a base keeps reporting a tie as before. The other direction (the earlier assertion wins) has no known consumer; if one appears it can be a new `Policy` variant.
- Not built: any claim about how `held` relates to the world-ordering states of the sources. Replay is the simplest reading of "the state remembers"; whether it matches the prioritised-base reading above is still to test.
- `tests/iterated_measure.rs` records, as data only, how many cases of a small sample (7 formulas, bases of up to two items, this operator) fail each of C1-C4 as coded there, after Darwiche and Pearl p. 11 with equal belief sets read as "equivalent". It claims neither that any condition holds nor that the operator violates it. `tests/state_measure.rs` runs the same four checks with the base and the inputs asserted into a `State` and `State::held` as the belief set.

  Recorded counts, as data (sample: 7 formulas over two atoms, bases of up to two items, ranks 0-2, both inputs at rank 3; `revise` applied twice; belief sets compared): C1 fails as coded in 33 of 3165 applicable cases, C2 in 204 of 1688, and none were found failing for C3 in 5595 or C4 in 6716. "None found in this sample" is not "holds", and a failing count is not "the operator violates it": the reading of a base as the whole state is this crate's, and the sample is small. With the contraction step removed from `revise` the counts change (C1 0/3165, C2 791/1688, C3 0/7806, C4 0/3923), which shows the test reads the operator.

  On `State::held`, in this sample (7 formulas, bases up to 2 items, this operator, ranks 0-2, both inputs at rank 3), the checks as coded fail in 18 of 3165 applicable cases for C1, 186 of 1688 for C2, and none were found failing for C3 (5586 cases) or C4 (6740). These counts were read from a first run and then pinned; none was predicted. They differ from the `revise`-on-bases counts above because the replay lets a later clashing assertion win whatever the ranks, so an inconsistent two-item base is resolved by the replay. Three breaks of the replay (sorted by rank, reversed, first entry skipped) each fail `recorded_counts` by name. The same limits apply: "none found" is not "holds", and a failing count is not "the operator violates it".


## Next slice: what the rank of an input means (options, then a recommendation; 2026-12-27)
Today `State::held` replays the log through `revise`, and `revise` never compares the *new* input's rank with anything: the later clashing input always wins, and the ranks only decide which *old* items give way. So an input asserted at rank 1 beats a held item at rank 9, and the result depends on assertion order. That is one reading of "the state remembers" (recency), and it is a choice, not a consequence of the sources. Options:
1. **Keep replay only.** Nothing to build; the rank of an input stays decorative. Cost: callers who mean "rank is how much I trust it" get the opposite answer when a low-ranked input arrives late.
2. **A second view over the same log, chosen by the caller (`Policy`)**: `Policy::Replay` is today's behaviour, unchanged; `Policy::RankFirst` considers the whole log at once, highest rank first (equal ranks: the later assertion first), and keeps an item only if it does not clash with what is already kept. Greedy, deterministic, and it uses only `Logic::entails` and `Logic::negate`. Items it leaves out are dormant with a reason, as now. It is the simplest *non-prioritized* reading, and the only one of these with a property the replay cannot have: the held set does not depend on assertion order when ranks are distinct.
3. **Numeric ranking transmutations (Spohn-style).** The literature's own route for iterated revision (Darwiche and Pearl 1997, pp. 14-15), but it needs a model-level state, which a caller-supplied `Logic` does not give (see "Out of scope"). Not for this slice.

**Recommendation: option 2**, as an addition (`held_with`, `dormant_with`; `held` and `dormant` keep their meaning). It is small, it can be tested by named property before it is written, and the four Darwiche-Pearl checks can later be run on it as data next to the replay's. **No claim is made that either policy satisfies any postulate.** Properties to hold it to (each a test, each shown red first against a stub and again against a hand break): the higher rank wins whatever the assertion order; with distinct ranks every ordering of the same inputs holds the same items; with equal ranks the later assertion wins; the held items never entail the negation of one of themselves; retracting the item that displaced another brings it back; every logged item is held or dormant, and a dormant one has a non-empty reason; an input that contradicts itself is refused as `revise` refuses it; more than 16 items is refused as `contract` refuses it.

**Built (option 2).** `State::held_with(&logic, Policy)` and `dormant_with`; `Policy::Replay` is `held` unchanged, `Policy::RankFirst` is the greedy view above, its drop note starts `"<id>" dropped` with the rule `revision.dropped` (so `dormant_with` reads it as `dormant` does) and its kept items carry `revision.policy.kept`. `tests/policy.rs` has nine properties, written before the code. Red first: against a stub that made both policies the replay, four failed by name (the higher rank wins whatever the order; order independence with distinct ranks; every item held or dormant with a reason; the 17-item cap) and five passed on the stub (equal ranks, no held item contradicted by the held set, retract, self-contradicting input, replay equals `held`): those five are checked by hand breaks instead. Seven hand breaks of the implementation (lowest rank first, equal ranks to the earlier assertion, nothing dropped, the self-contradiction check removed, the cap check removed, the drop rule renamed, `RankFirst` dispatching to the replay) each fail one or more tests by name and the source was restored; hand breaks, not a mutation run. Mutation run on `state.rs` at the pushed head: 30 mutants (list control 30), 13 caught, 0 missed, 17 unviable, 0 timeouts (`docs/MUTATION-RECORD.md`, run 9). Data, not a claim: `tests/policy_measure.rs` runs the same sample and checks as `tests/state_measure.rs` (7 formulas, bases of up to two items, ranks 0-2, every input at rank 3, C1-C4 of Darwiche and Pearl (1997) p. 11 with "equivalent" read as equal belief sets) on `held_with(.., RankFirst)`. Read from the first run and then pinned: C1 0 of 3165 fail, C2 0 of 1688, C3 0 of 5595, C4 0 of 6716 (the replay: 18, 186, 0, 0 of 3165, 1688, 5586, 6740). The checked counts differ from the replay's because the two policies resolve a clash inside the starting base differently. Why the totals differ: C1 and C2 depend only on the two inputs, so their totals are equal in all three measure files. C3 and C4 are checked only where the belief set after one input has a property, so their totals depend on that belief set. Here they are 5595 and 6716, the same totals as `iterated_measure.rs` (the operator on bases), and not the 5586 and 6740 of `state_measure.rs`, whose replay resolves a clash inside the starting base by recency (by design, stated there). That `RankFirst` matches the operator's totals is read from the pinned files; it is not explained here. None found in this sample is not "holds": the sample is small, and no postulate is claimed for either policy.

## Open questions
1. Is a remembering state the right object, or should iteration be left to callers (call `revise` repeatedly and keep their own history)?
   Recommend the state: today `revise` keeps no history, so an item that an earlier call dropped cannot come back when the sentence that displaced it is later removed.
2. Which tie rule is the default? Settled by `Policy` (see "Built so far": `TieBreak` is dropped).
3. Does anyone consume this? No consumer is known today (as for slice one); whether the SageAnt X3 cases need iteration was not checked for this note.

## Still unread
Hansson (1994) on kernel contraction, and Hansson (1999): no copy found. Kernel contraction is described here only through the two secondary papers (Fermé et al. 2003, Ribeiro 2022), which cite it; Ribeiro 2022 is now read in full (pp. 299-308), Fermé et al. pp. 189-195 are unread, as is AGM p. 510.
