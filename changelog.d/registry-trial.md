kind: CI, lockfile, docs
---
CI checkouts use `actions/checkout` v7.0.1, pinned by commit. `Cargo.lock` takes `proc-macro2` 1.0.113 and `syn` 3.0.12. A fresh
reader tried the published 0.0.22 crates from their READMEs alone (`docs/README-TRIALS-2026-12-20.md`). The `TieBreak` argument in
`docs/DESIGN-REVISION-ITERATED.md` is dropped: `Policy` covers the choice it was for.
