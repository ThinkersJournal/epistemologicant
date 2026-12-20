# Reading record: belief revision

What the lane read for `epistemologicant-revision`, and what it did not. 2026-12-19.

## Read (full text)
- Sven Ove Hansson, "Logic of Belief Revision", Stanford Encyclopedia of Philosophy (first published 2006, substantive revision 2021; Fall 2025 archive). Used for: the contraction postulates (closure, success, inclusion, vacuity, extensionality, recovery), the revision postulates (closure, success, inclusion, vacuity, consistency, extensionality, superexpansion, subexpansion), the Levi identity `K*p = (K÷¬p)+p`, belief bases, the statement that Recovery does not hold for partial meet contraction of bases, and that kernel contraction removes at least one element of each p-kernel (every base partial meet contraction is a kernel contraction, not the reverse). Read by a delegated reader and relayed; not re-read line by line by the lane.

## Not read
- Alchourrón, Gärdenfors and Makinson (1985), "On the Logic of Theory Change: Partial Meet Contraction and Revision Functions", J. Symbolic Logic 50: 510-530. No free full text found; known here only through the entry above.
- Hansson (1994), "Kernel contraction", J. Symbolic Logic 59(3): 845-859. Abstract and secondary descriptions only. Hansson (1999), "A Textbook of Belief Dynamics", Kluwer: not read.
- Darwiche and Pearl (1997), "On the logic of iterated belief revision", Artificial Intelligence 89: 1-29. Not read; iterated revision is out of scope for slice one.

## What the code claims, and where it rests
- Recovery fails on bases: the entry says so for partial meet contraction of bases; for this crate's kernel contraction it is shown by a test (`recovery_fails_on_bases`), not by a source.
- The entry does not state which postulates kernel contraction satisfies; the property tests (success, inclusion, vacuity, consistency, extensionality) are this crate's own checks, not a proof of them. The Harper identity is not used.
- The "give back what was not needed" pass in `contract` is this lane's design, not taken from a source.

## Searched for open copies (2026-12-20)
Web searches for an openly offered full text of each of the four found only publisher and library listings (Cambridge Core, Springer, ScienceDirect) and later papers that discuss them; no author page, repository, arXiv or licensed copy. Per the portfolio rule, nothing was fetched around a paywall. All four stay unread, and this crate makes no claim about their content.
