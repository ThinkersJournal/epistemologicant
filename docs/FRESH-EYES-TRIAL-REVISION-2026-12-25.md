# Fresh-eyes README trial: `epistemologicant-revision`, 2026-12-25 (EXPECTATIONS 6.24)

Method, as in `docs/FRESH-EYES-TRIAL-2026-11-28.md`: a Sonnet subagent (`model: sonnet`) was given only the crate README (a copy of `crates/epistemologicant-revision/README.md`, in its own folder) and told not to read any other file of the crate or repository and not to search the web. It built in an empty `cargo new` project outside the repo, edition 2024, with its own `CARGO_TARGET_DIR`, through the build slot (one build per round).

**Version used: a path dependency on the working tree (`epistemologicant-revision` 0.0.20 as cargo printed it compiling), NOT a published version.** Nothing is on crates.io for this crate; the README's `epistemologicant-revision = "0.0"` was not exercised. A reader of the published crate must be a later check.

Each round had new tasks (so a reader could not just repeat the last one) and wrote its prediction from the README before each run.

| Round | README state | Compiled | Predictions matched | Gaps that needed a README fix |
|---|---|---|---|---|
| 1 | `850a2d8` | yes, first build | all six tasks | the hidden `# ` doctest line, `EpError` Display/Error, `Base` Clone, `.reasons` a `Vec`, the `revision.expand` note format, one dense paragraph |
| 2 | after round 1 fixes | yes | all but one claim | the README said a duplicate id "shows doubled quotes"; `{}` prints `evidence item added twice: "x"` (fixed), the TIE note text, the tautology and error message texts, `Verdict` export |
| 3 | after round 2 fixes | no: the README's `PropLogic::check(&base, &formula)` does not compile (it is a method; needs `PropLogic.check(...)`) | the rest | the `check` call form and its `Ok(())` return, that `expand` gives only the `expand` reason |
| 4 | after round 3 fixes | yes, first build, no compile errors | every prediction | none that broke a prediction; three open questions (is `contract.tautology` reachable through `revise`, what is `Reason.span`, how several kernels are resolved) |

Round 4's cargo output compiled `semanticant-core 0.1.2`, `epistemologicant-core 0.0.20`, `epistemologicant-revision 0.0.20` and the demo; all six binaries exited 0. It exercised the README example, a chain of three revisions (a later revision dropped an earlier addition, as the README says), the tautology case, `check`, `{:?}` of `Verdict` and `Base`, and two ties.

After round 4 the README gained three sentences answering its open questions (tautology only through `contract`; `Reason.span`; one lowest-ranked item per kernel, the rest given back). **Those sentences, and nothing else after round 4's text, have not been read by a further reader.** Slot waits per round were between 490 s and 2377 s; the builds took 2 to 5 s.

Limits: four readers, one agent each, one crate README; they exercised `PropLogic` and one toy `Logic<i32>`/`Logic<Lit>`; no reader used `State` (unmerged), `TieBreak` or a real second logic. Only the first compile was timed per round.
