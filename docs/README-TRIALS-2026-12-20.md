# README trials, 2026-12-20

Cold-agent trials: a Sonnet subagent that read only the READMEs (no source, tests, examples or docs), in a scratch crate with local path dependencies to `main` at 1a98b2b, building and running through the build slot. A trial shows what a first reader could do; it does not test the published crates (crates.io has 0.0.8).

| Snippet | Compiled | Ran | Output against the README |
|---|---|---|---|
| umbrella "Quick start" | yes, as printed | yes | matches: "independent pieces of evidence: 2", `Point(0.75)` |
| umbrella "second program" | yes, as printed | yes | no value claimed beyond `Point(0.5995995995995996)` already recorded |
| `-defeat`, `-argument`, `-record` quick-starts | first trial: not tested (its wrapper put `use` inside `main`); rerun with `use` at file scope: yes, as printed | yes, exit 0 each | the READMEs claim asserts only; the asserts held |

The trial then wrote its own program per crate from the README alone: `-defeat` (equal-rank rebuttal, both `Undecided`), `-argument` (mutual attack, grounded `Undecided`, two preferred extensions), `-record` (5 bad then 5 good outcomes, recovery shown, rule `record.shrunk`) all compiled and ran. Gaps it named, fixed in the three crate READMEs: argument order and return type of `assert`/`undercut`, the `Standing` and `Label` values, what `extensions` returns, the integer time unit and the `Credence` in a record verdict, and that `EpError` arrives with the glob import. Not fixed: the record "topic pools its sub-topics" feature is not explained in the crate README, and the error returned above 20 arguments is not named.

Earlier: `docs/FRESH-EYES-TRIAL-2026-11-28.md` (umbrella at 0.0.7).

Rerun result (same day, one slot batch): the three quick-starts compiled and ran with exit 0. The renamed `-justify` example (`retract_observation`) built and ran with exit 0 and printed the same reasons as before the rename.

## Registry trial of the published crate (2026-12-18, recorded here 2026-12-21)

A scratch crate with `epistemologicant = "0.0"` (resolved to 0.0.8, the newest on crates.io) ran the root README's two programs, built and run through the build slot. The quick start printed "independent pieces of evidence: 2" and `Point(0.75)`; the second program printed `Point(0.5995995995995996)`. It shows the README worked for 0.0.8 only; main is later and `epistemologicant-revision` is not on crates.io, so a rerun at the published 0.0.18 waits for the publish.
