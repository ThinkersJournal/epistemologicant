# Iterated belief revision: design note

Status: draft 2026-12-24 by the epistemologicant lane (row from pm-ants, audit of 2026-12-24). **Nothing is built.** Reading is partial and
stated below; every claim about a postulate names the source it came from, and no claim is made about a source that was not read.

## The problem
`revise` takes a `Base` and returns a new `Base`. Applied twice, it works, but the second call sees only the result of the first: an item the first
call dropped is gone, and so is the information that it was dropped for something. Two bases with the same held items, reached by different
histories, then behave the same. The literature's point (Wikipedia "Belief revision", iterated revision section; SEP "Logic of Belief Revision")
is that an agent's state carries more than its belief set (an ordering over possible worlds, or for us a ranked base), and that the one-step
AGM postulates say nothing about how that state changes from one revision to the next. Iterated revision is the study of that change.

## What was read
- SEP, Hansson, "Logic of Belief Revision": the first ~40k of 108k characters read verbatim (by a delegated reader); the section on iterated
  change (called section 8 in the reader's report) known only from a summary the reader's tool produced, so **second hand**. Free to read; the
  page gives copyright to its author and to the Metaphysics Research Lab and names no reuse licence.
- Wikipedia, "Belief revision", the iterated-revision section, verbatim. Free to read; stated licence CC BY-SA 4.0, additional terms may apply.
- **Not read:** Darwiche and Pearl (1997, Artificial Intelligence 89: 1-29; earlier TARK 1994); Alchourron, Gardenfors and Makinson (1985);
  Hansson (1994, 1999). A web search on 2026-12-24 found bibliographic records and later papers that build on the framework (for example
  arXiv 2202.08856, section 3, and an IJCAI 2019 paper), but no free copy of the original; whether the authors or the publisher offer one is
  **unknown** (not checked). Nothing was fetched around a paywall.

## The postulates, as the two read sources state them (own wording)
Written in this lane's own words; nothing is copied from either source. SEP: cited only (no reuse licence named). Wikipedia: CC BY-SA 4.0, nothing reproduced.
**Not read in the original:** all four postulates below (Darwiche and Pearl 1997); they are known only through the two sources named here.

`psi` is the current state, `mu` the first input, `alpha` the second; `*` is revision. Wikipedia numbers four; SEP's summary calls them DP1-DP4.
- **First** (C1): if `alpha` entails `mu`, revising by `mu` then `alpha` equals revising by `alpha` alone: the weaker earlier input is absorbed.
- **Second** (C2): if `alpha` contradicts `mu`, the same: the earlier input is irrelevant.
- **Third** (C3): if revising `psi` by `alpha` alone would make you believe `mu`, you still believe `mu` after revising by `mu` then `alpha`.
- **Fourth** (C4): if revising `psi` by `alpha` alone would not rule out `mu`, `mu` is still not ruled out after `mu` then `alpha`.
The shared idea in SEP's summary: revising by `mu` should not change the relative order among the `mu`-worlds, nor among the not-`mu`-worlds.
Operators the sources name: *natural* revision (only the best `alpha`-worlds move up, the rest of the order stays), the "Spohn rejected" operator
(every `alpha`-world above every non-`alpha`-world, order kept inside each group; Wikipedia says it was rejected because the original order
cannot be restored), Williams's transmutations on numeric rankings, and *ranked* revision (the ranking stays fixed, some sequences collapse
to full meet revision). **Not found in what was read:** any objection to the second postulate, which operator satisfies which postulate, and
anything on "restrained" revision. This note therefore claims none of them.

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
- Anything resting on the original papers until they are read (see the ask below).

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

## Open questions
1. Is a remembering state the right object, or should iteration be left to callers (call `revise` repeatedly and keep their own history)?
   Recommend the state: the loss of dropped items is the real defect of iterating today.
2. Which tie rule is the default? Recommend the existing "report the tie".
3. Does anyone consume this? No consumer is known today (as for slice one); whether the SageAnt X3 cases need iteration was not checked for this note.

## Ask (sent to pm-ants as `[ASK]`)
The original papers stay unread. What would be needed: Darwiche and Pearl 1997 (and TARK 1994), AGM 1985, Hansson 1994. The access facts so far:
no free copy found; the sources are paywalled at the publishers; nothing is copied into this repository. If the PM obtains a licensed copy,
this lane reads it and records what it used in `docs/READING-REVISION.md`.
