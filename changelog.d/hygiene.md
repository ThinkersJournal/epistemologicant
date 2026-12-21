kind: CI pin, README notes and lockfile only, not breaking
---
The test job's toolchain action is pinned to a commit, as the doc job's is. The `-record` README explains topic pooling (`set_parent`, `TopicCycle`) and the `-argument` README names the error returned above 20 arguments (`EpError::TooLarge`). `Cargo.lock` takes the newest compatible versions of 13 transitive packages (every direct dependency was already the newest on crates.io). `docs/MUTATION-RECORD.md` gains a coverage table, one row per crate.
