kind: docs and tests, not breaking
---
`docs/DESIGN-REVISION-ITERATED.md` is a design note for iterated belief revision (nothing built; the original papers are unread and it claims no postulate holds). `docs/MUTATION-RECORD.md` has a revision run on the current source: 91 mutants, 70 caught, 1 missed, 20 unviable. The `-revision` README states the signatures, where each error fires, the reason rules and note formats and what a custom `Logic` needs; `tests/readme_claims.rs` has a test for each of those sentences.
