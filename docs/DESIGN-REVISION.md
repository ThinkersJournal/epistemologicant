# Belief revision (AGM): design note

Status: draft 2026-12-17 by the epistemologicant lane. **Nothing is built.** Comments to pm-ants. Literature named below was **not read** by this
lane (definitions known second hand); each source must be read and credited before code ships.

## What and why
Revision answers "I learned X, which conflicts with what I hold: what do I give up?" The other tools here answer different questions:
`-justify` tracks what loses support when a ground is retracted (dependency, not choice); `-defeat` and `-argument` decide which of conflicting
reasons stands (a verdict, not a change of belief). Revision is the change of a held set under a priority. First consumer: none today; it is
the missing operation of the field (expansion, contraction, revision are in the seed spec).

## Shape (recommended)
1. **Belief bases, not logically closed sets.** AGM's original objects are closed theories, which are infinite. A finite, ranked base with a
   consequence relation is computable and is what a consumer can hold. Known cost: the Recovery postulate does not hold for bases; the note and
   the docs say so.
2. **The logic is the caller's.** A trait `Logic<F>` with `entails(&self, base: &[F], f: &F) -> bool` (and a `negate`), because "what follows" is
   domain policy (spec section 1). The crate ships one small reference logic for tests and examples: propositional formulas over named atoms by
   truth table, at most 16 atoms, refused above that (the same pattern as `-argument`'s 20-argument limit).
3. **Operations**, each returning `Verdict<Base>` with a `Reason` per item kept or dropped and why:
   `expand(base, f)`; `contract(base, f)` by **kernel contraction** (find the minimal subsets that entail `f`, remove one item from each, the
   lowest-ranked first); `revise(base, f)` by the **Levi identity** (contract by the negation of `f`, then expand by `f`).
4. **Priority is a rank** (`u32`, higher is kept), the same convention as `-defeat`, so equal ranks are a tie the caller must break and the
   verdict says so (it removes by a fixed order of ids and reports the tie, never silently).
5. **Deterministic**, no RNG, ordered collections, caller-chosen ids (`Ord + Clone + Debug`), as everywhere else.

## Postulates as tests
Success (`f` follows after revise), Inclusion, Vacuity, Consistency (when `f` is consistent), and Extensionality for the operations, as
property tests against the reference logic; Recovery is tested **to fail** on bases, with the counterexample named in the docs. Mutation run
before release (as `docs/MUTATION-RECORD.md`).

## What it shares, and what it must not pull into `ant-trace`
- Uses `Reason` and `Verdict` only (already in every crate; moves with them if `ant-trace` takes them).
- Items are the caller's own ids and formulas. **No new type goes to `ant-trace`**: ids stay caller-generic, `Rank` is a plain `u32`, `Logic`
  is this field's own. Under the PM's stop rule (a type enters `ant-trace` only if two field libraries need it), revision adds none.
- It depends on `-core` only; not on `-justify`, `-defeat` or `-record`. A bridge (retract the lost beliefs' grounds in `-justify`) is a
  consumer's job and a later example, not a dependency.

## First slice
New crate `epistemologicant-revision` (feature `revision` on the umbrella): `Base<I, F>`, `Logic`, the reference propositional logic, `expand`,
`contract`, `revise`, golden file, properties, README with a runnable example. One PR, version at the gate.

## Open questions
1. A distinct crate or part of `-justify`? Recommend distinct: different question, different dependency.
2. Kernel contraction vs partial-meet: kernel is simpler and fits bases; partial-meet needs remainder sets (exponential). Recommend kernel.
3. Ranks as plain integers vs an entrenchment order over formulas: ranks per item first; entrenchment can be derived later.
4. Does any consumer need iterated revision (Darwiche-Pearl)? Not in slice one.

## Sources (as of 2026-12-17: not read; see `docs/READING-REVISION.md` for what was read since, with pages)
Alchourrón, Gärdenfors and Makinson (1985), the AGM postulates and the Levi identity; Hansson's work on belief bases and kernel
contraction; Darwiche and Pearl (1997) for iterated revision.
