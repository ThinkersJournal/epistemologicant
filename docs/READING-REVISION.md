# Reading record: belief revision

What the lane has read for `epistemologicant-revision`, as of 2026-12-24 (the originals were supplied). Page numbers are the printed journal or proceedings pages. Nothing is copied into this repository: this is the lane's own wording, with page pointers, and every statement below is scoped to the pages named.

## Read in the original
- **Darwiche and Pearl (1997), "On the logic of iterated belief revision", Artificial Intelligence 89: 1-29.** Read pp. 1-29, all of it (introduction, the postulates, the examples, the representation theorems, the appendices with the proofs).
- **Alchourrón, Gärdenfors and Makinson (1985), "On the Logic of Theory Change: Partial Meet Contraction and Revision Functions", J. Symbolic Logic 50(2): 510-530.** Read pp. 511-530. Not read: p. 510 (the title page and abstract).

## Read, labelled SECONDARY (later papers that cite and build on Hansson 1994)
- Fermé, Sáez and Sanz (2003), "Multiple Kernel Contraction", Studia Logica 73: 183-195. Read pp. 183-188 of 183-195.
- Ribeiro (2022), "Kernel Contraction and the Order of Relevance", Proceedings of KR 2022: 299-308. Read pp. 299-303 of 299-308.
- Hansson, "Logic of Belief Revision", Stanford Encyclopedia of Philosophy (revision 2021; Fall 2025 archive), and the Wikipedia article "Belief revision" (iterated-revision section): read by delegated readers and relayed. SEP names no reuse licence (cited only); Wikipedia is CC BY-SA 4.0 (nothing reproduced).

## Not read
- **Hansson (1994), "Kernel contraction", J. Symbolic Logic 59(3): 845-859**: no copy found (CireSnave could not find one; searched again 2026-12-27: the publisher's page is the only full-text route and it is paywalled, and no author-hosted or open copy turned up); kernel contraction is known here only through the two secondary papers. Hansson (1999), "A Textbook of Belief Dynamics": not read.

## What the originals state (own wording, scoped to the pages)
**AGM 1985.** The Levi identity defines revision by contraction (p. 511). For a theory, the contraction postulates are six: closure, inclusion, vacuity, success, preservation (the condition later texts call extensionality) and recovery (p. 513); the revision postulates are six, numbered (+1) to (+6), with the sixth tying revision to contraction by the negation (p. 513); two supplementary postulates for each are given on p. 515. A contraction function is a partial meet contraction exactly when it satisfies the six contraction postulates (Observations 2.3 and 2.5, pp. 513-514); recovery already holds for full meet contraction of theories (Lemma 2.1, p. 513). Adding the supplementary pair characterises the transitively relational partial meet contractions (Corollary 4.5, p. 520); full meet and maxichoice contraction have their own characterisations (Observations 6.1 and 6.4, pp. 524-526). Everything in the paper is about theories, that is, sets closed under consequence.

**Darwiche and Pearl 1997.** Revision is applied to epistemic states rather than belief sets: AGM's requirement that equivalent belief sets give equivalent results is weakened to identical states giving equivalent results (pp. 6-7), because requiring it clashes with the second postulate below (p. 7). With `psi` the state, `mu` the first input and `alpha` the second, the four postulates (p. 11) are:
- C1: if `alpha` entails `mu`, revising by `mu` then `alpha` equals revising by `alpha` alone.
- C2: if `alpha` contradicts `mu`, the same.
- C3: if revising by `alpha` alone would make `mu` believed, it is still believed after `mu` then `alpha`.
- C4: if revising by `alpha` alone would not rule out `mu`, it is still not ruled out after `mu` then `alpha`.
In terms of the order over worlds that a state carries (Theorem 13, p. 14): the first two keep the comparisons among worlds that satisfy `mu`, and among worlds that do not; the third and fourth keep comparisons between a world that satisfies `mu` and one that does not, in one direction each. A ranking operator in Spohn's style satisfies the AGM-style postulates for states and C1-C4 (Theorem 14, p. 15, proof pp. 26-27); AGM-compatible operators that violate each of C1 to C4 are given in Appendix A (Examples A.1-A.4, pp. 19-21); Boutilier's natural revision satisfies a stronger condition (CB) that the paper argues is too strong (pp. 8-10). On belief sets, AGM plus C1 yields C3 and C4; on epistemic states C3 and C4 are independent of C1 (Theorem 15, p. 16, proof pp. 26-27). Two further postulates, C5 and C6, are discussed and argued against as general requirements (pp. 16-17).

**Kernel contraction (SECONDARY: Fermé et al. pp. 185-186; Ribeiro pp. 300-301).** A kernel of a base for a formula is a minimal subset that entails it; an incision function takes at least one item from each kernel, from the union of the kernels only; the contraction is the base minus the incision. On a base, kernel contraction is characterised by success, inclusion, uniformity and core-retainment (Fermé et al. p. 186; Ribeiro p. 301, Theorem 6); every partial meet contraction on a base is a kernel contraction (Fermé et al. p. 186); relevance implies core-retainment (Ribeiro p. 300); smoothness of the incision function corresponds to relative closure (Ribeiro p. 301, Theorem 7).

## What the code claims, and where it rests
- Recovery fails on bases: shown by a test in this crate (`recovery_fails_on_bases`), not by a source; AGM 1985 treats theories.
- Whether `contract` is a kernel contraction in the sense above (its incision takes the lowest-ranked item of each kernel and then gives back items that were not needed) is **a claim to test**, not made here. The same holds for every postulate above: a claim that one holds is made only after a test passes with a known-bad run.
- The "give back what was not needed" pass in `contract` is this lane's design, not taken from a source.
- The property tests (success, inclusion, vacuity, consistency, extensionality) are this crate's own checks, not a proof of any postulate.
