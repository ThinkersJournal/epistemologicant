# EpistemologicAnt ROADMAP

Spec: `docs/SPEC-STEP1.md`. Order of work is one PR per UTC day.

| Row | Status |
|---|---|
| core + credence | done, 0.0.1 (#2) |
| evidence | done, 0.0.2 (#3) |
| justify + record | done, published (0.0.8 on crates.io; 0.0.12 on `main`) |
| umbrella crate `epistemologicant` | done, published (taken 2026-11-19 under CireSnave's "we don't avoid work because of a lack of [demand]") |
| fifth tool: defeaters (`-defeat`) | done, published (0.0.8 on crates.io). The hold was lifted by pm-ants 2026-11-21 (a PM sequencing ruling; board 479 withdrawn) |
| argument structure (`-argument`, Dung-style) | done, published (0.0.8 on crates.io) |

| belief revision (AGM) | **first slice done, merged in 0.0.17; published in 0.0.22**: design note `docs/DESIGN-REVISION.md`, crate `epistemologicant-revision` (expand, kernel contract, Levi revise, reasons, propositional reference logic, mutation-tested). **Iterated revision, first slice built (in the repository, in no published version yet)**: `State` keeps every asserted item, `held` replays the log through `revise`, `retract` lets displaced items return, `dormant` lists what was dropped and why (design note `docs/DESIGN-REVISION-ITERATED.md`). The four Darwiche-Pearl checks are measured as data on a small sample (counts in the design note); **nothing is claimed to hold**. Not built: numeric ranking transmutations, world-ordering states, merging and update. Read in the original: AGM 1985 (pp. 511-530) and Darwiche-Pearl 1997 (pp. 1-29); Hansson 1994 unread: no full text found (searched 2026-12-27, the publisher page is paywalled), so kernel contraction rests on two secondary papers (see `docs/READING-REVISION.md`) |
| shared types with OntologicAnt and SemanticAnt (stable ids, provenance, reason trace) | decided 2026-12-17: a tiny `ant-trace` crate holds what at least two field libraries use. **The wait is over**: its design note is merged and `ant-trace` 0.1.1 is on crates.io (read 2026-12-27; the same read returns `semanticant-core` 0.1.2). It holds `Reason`, `Verdict` and `ByteRange` only (no ids, no provenance: no second user yet). SemanticAnt's `main` depends on it, but the published `semanticant-core` is still 0.1.2 without it. This crate takes `Reason`, `Verdict` and `Provenance` through `semanticant-core` and uses no span (0 hits for `.span`, `Span`, `.at(`; `Reason::new` is found in the same search), so **no code change now**: when `semanticant-core` publishes the version built on `ant-trace`, `epistemologicant-core` takes that version. A direct `ant-trace` dependency is not taken: it would make `Reason` here a different type from the one `semanticant-core` exports |
| SageAnt X3 fixtures | **done 2026-12-17** against the merged design note (sageant `origin/main` b972c6b) and published sageant 0.5.0; cases (a)-(d), (f) here, (e)/(g)/(h) are SageAnt's mapper (split agreed 2026-11-19); fixtures only, never API shape |
