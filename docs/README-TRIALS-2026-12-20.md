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

## A task trial: a justify chain plus a defeat case (2026-12-21)

A fresh Sonnet reader had only the `-justify`, `-defeat` and umbrella READMEs (local path dependencies at `main` c302b22) and was asked to build a three-step justification chain, retract the observation and print what was lost, then build two contradictory reasons at different ranks plus an undercutter and print each standing with its reasons. Its first program compiled and ran (one slot batch, exit 0 for build and run) and it read every verdict correctly from the README text. Guesses it still had to make, all now answered in the READMEs: that `Status` and `Standing` implement `Debug`; that `.reasons` is a `Vec`; whether `contradict` returns a `Result` (it returns nothing); the order of `.lost` (claim order); and that an undercut reason is dead even when a stronger reason also rebuts it. The trial's own program included an equal-rank pair, which gave `Undecided` for both claims as the `-defeat` README says. The fixed text was not read by a second reader.

Two further fresh readers on the fixed text (same day): the second (a contradiction in justify; a claim both rebutted and undercut in defeat) and the third (a claim with two grounds retracted one at a time; equal-rank rebuttal, then a stronger reason, then its retraction with the returned `Change` list). Both programs compiled and ran in their first batch, and every verdict was read correctly. Residual guesses, each now answered in the READMEs from the code: `assert` returning the id that `retract`/`undercut` takes; claim types generic (`&str` works); a repeated `assert` adding a second ground; `retract` in defeat returning `Result<Vec<Change<C>>, EpError>` with public `claim`, `before`, `after`; both sides of a justify contradiction reporting `Contradicted` and the other going back to `Held` when one loses support. A fourth reader on the final text has not been run.

## Task trial: `-argument` and `-record` (2026-12-23)

A fresh Sonnet reader with the `-argument`, `-record` and umbrella READMEs only (local path dependencies at 0.0.19) wrote a five-argument framework (a two-cycle, a chain, an unattacked argument) and a two-topic record. Its program compiled in the first batch and printed the grounded labelling, the two preferred and stable extensions, two explanations, `TooLarge { arguments: 21, limit: 20 }`, two pooled reliability estimates and `FutureObservation { at: 4, now: 3 }`; every plain-words reading was backed by README text. Guesses left: that `explain` returns a `Verdict<Label>`, that `EpError` implements `Display`, what type arguments can be, how `{:?}` prints the results; the first three are now in the `-argument` README. The numeric formula behind the estimates was not derived by the reader. A second reader on that text has not been run.

## Task trial: `-credence` and `-evidence` (2026-12-23)

A fresh Sonnet reader with the `-credence`, `-evidence` and umbrella READMEs only wrote a five-level scale conversion (a boundary point, a straddling interval), a three-way independent combination with an `Unknown`, log and Brier scores, a corroboration and a `combine_corroborated`. Round 1 failed to compile on its own guess that `log_score` and `brier` take plain floats (they take `(Credence, bool)` pairs); round 2 compiled and ran with no new guesses. Plain-words readings that the READMEs did not support, now answered from the code: boundary points go to the higher level, why an interval spanning two levels errors, that `Unknown` is skipped, the direction and formula of both scores, and how `combine_corroborated` treats a cluster (the strongest bound counts). A second reader on that text has not been run.

A second `-credence`/`-evidence` reader (a new task: a boundary point, an `Ordinal(7)`, an all-`Unknown` combination, a `Point(0.0)` forecast scored as true, two dependent pairs) compiled in its first batch and every numeric reading matched the README formulas (value `Interval { lo: 0.92, hi: 0.95 }` from the strongest bound per cluster and noisy-OR). Its leftover guesses, now in the READMEs: the `Ordinal(usize)` variant and its out-of-scale error, equal-width levels, the all-`Unknown` result, a zero probability scoring infinity, and the `combine_corroborated` method form. A third reader on that text has not been run; the `-argument`/`-record` second reader is still out.
