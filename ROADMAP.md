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

| belief revision (AGM) | **first slice done, merged in 0.0.17 (not yet on crates.io)**: design note `docs/DESIGN-REVISION.md` (#17), crate `epistemologicant-revision` (#18: expand, kernel contract, Levi revise, reasons, propositional reference logic, mutation-tested). Not built: iterated revision (design note `docs/DESIGN-REVISION-ITERATED.md`, nothing claimed to hold); AGM 1985 (pp. 511-530) and Darwiche-Pearl 1997 (pp. 1-29) read in the original, Hansson 1994 unread (see `docs/READING-REVISION.md`) |
| shared types with OntologicAnt and SemanticAnt (stable ids, provenance, reason trace) | board 690 answered "B" (2026-12-17, PM relay): a tiny `ant-trace` crate will hold stable ids, provenance and the reason trace, and the field libraries depend on it. **Waits for the ontologicant design note to merge (comments routed via pm-ants); no shared-type code before then** |
| SageAnt X3 fixtures | **done 2026-12-17** against the merged design note (sageant `origin/main` b972c6b) and published sageant 0.5.0; cases (a)-(d), (f) here, (e)/(g)/(h) are SageAnt's mapper (split agreed 2026-11-19); fixtures only, never API shape |
