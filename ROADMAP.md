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

**Patent watch list (condition of 522 A; re-run the sweep before building any):** no sensor/RFID ingestion; no text-to-argument front end; no document or fact extraction; no corpus management that removes evidence on a threshold; no learned evidence-graph weights; no entity matching with thresholds.
| belief revision (AGM) | design note `docs/DESIGN-REVISION.md` first (pm-ants 2026-12-17: consumer demand sets order, not whether work exists), then the smallest tested slice |
| shared types with OntologicAnt and SemanticAnt (stable ids, provenance, reason trace) | board 690 answered "B" (2026-12-17, PM relay): a tiny `ant-trace` crate will hold stable ids, provenance and the reason trace, and the field libraries depend on it. **Waits for the ontologicant design note to merge (comments routed via pm-ants); no shared-type code before then** |
| SageAnt X3 fixtures | **done 2026-12-17** against the merged design note (sageant `origin/main` b972c6b) and published sageant 0.5.0; cases (a)-(d), (f) here, (e)/(g)/(h) are SageAnt's mapper (split agreed 2026-11-19); fixtures only, never API shape |
