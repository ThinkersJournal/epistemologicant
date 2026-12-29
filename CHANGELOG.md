# Changelog

One version number for the whole project. Pre-1.0, the second number is the breaking-change number.

## 0.0.25 - 2026-12-28

CI checkouts use `actions/checkout` v7.0.1, pinned by commit. `Cargo.lock` takes `proc-macro2` 1.0.113 and `syn` 3.0.12. A fresh
reader tried the published 0.0.22 crates from their READMEs alone (`docs/README-TRIALS-2026-12-20.md`). The `TieBreak` argument in
`docs/DESIGN-REVISION-ITERATED.md` is dropped: `Policy` covers the choice it was for.

## 0.0.24 - 2026-12-28

`epistemologicant_revision::State` gains `held_with(&logic, Policy)` and `dormant_with(&logic, Policy)`. `Policy::Replay` is what `held` and `dormant` already do, unchanged. `Policy::RankFirst` considers the whole log at once, highest rank first (equal ranks: the later assertion first), and keeps an item only if it does not clash with what is already kept, so with distinct ranks the held set does not depend on assertion order; it is new and claims no iterated-revision postulate. `crates/epistemologicant-revision/tests/policy.rs` holds nine named properties, written before the code, and `tests/policy_measure.rs` records the Darwiche-Pearl C1-C4 counts on a small sample as data, and `docs/DESIGN-REVISION-ITERATED.md` gives the options and the reasoning. `-evidence` and `-revision` gain more tests for README sentences that had none (`crates/epistemologicant-evidence/tests/readme_untested.rs`, `crates/epistemologicant-revision/tests/readme_untested.rs`), `-argument` gains a two-cycle test, and the `-core` doc comment on `EpError` now says which variants carry no value. `docs/MUTATION-RECORD.md` records runs 8 and 9 on the revision source; `docs/READING-REVISION.md` records Ribeiro (2022) read in full and what the two kernel-contraction papers do and do not stand in for; `ROADMAP.md` brings the iterated-revision and shared-types rows current. In 0.0.22 the crate page and the README said 'a Reason for every item kept or dropped' (the README in lower case); that was incorrect for expand and for a contraction that changes nothing, and the page and the README now say what each returns.

## 0.0.23 - 2026-12-26

`epistemologicant_revision::State`: a log of asserted items in assertion order with `assert`, `retract`, `held` (the log replayed through `revise`, the later clashing input wins) and `dormant` (each displaced item with its dropped reason). It is new and claims no iterated-revision postulate. `tests/iterated_measure.rs` records, as data, how many cases of a small sample (7 formulas, bases up to 2 items, this operator) fail each of the four Darwiche-Pearl conditions as coded; it does not say any condition holds or fails for the operator. `tests/state_measure.rs` repeats it with the base and inputs asserted into a `State`. The design note records which pages of the sources were read.

README and doc-comment statements corrected to what the crates do: the example sources ship in the crates.io package of core, credence, evidence, justify and revision (the READMEs say how to run them from a checkout), `-revision` says which `EpError` variants carry a message string and which reading its doc comment reports, `-argument` states the `Ord + Clone + Debug` bound on arguments, the `-core` example comment names the value 1.5, and the root README states all nine crates are published at 0.0.22. `docs/README-CLAIMS-CENSUS-2026-12-26.md` lists, for each of the nine crates, every checkable README claim with the test, hand check or gap that covers it. Five new `-revision` tests (`tests/readme_untested.rs`) pin README sentences that had no test. The `-revision` README now describes `State` (unreleased). Four new `-defeat` tests (`tests/readme_untested.rs`) pin README sentences that had no test. `-record` and `-evidence` gain `tests/readme_untested.rs` (five tests) for README sentences that had no test. `-argument`, `-credence`, `-justify` and `-core` each gain `tests/readme_untested.rs` for README sentences that had no test, and the umbrella gains a `revision` feature test that CI now runs.

Documentation statements in 0.0.22, checked against the published 0.0.22 packages (the `.crate` files read from crates.io) and corrected above:
- In 0.0.22 the READMEs of `epistemologicant-core`, `epistemologicant-credence`, `epistemologicant-evidence`, `epistemologicant-justify` and `epistemologicant-revision` said the longer example is "in the repository, not the crates.io download"; that was incorrect, each package contains its `examples/*.rs` file, and each README now says to run it from a checkout and that the package also contains the example source.
- In 0.0.22 the `epistemologicant-revision` README said the `EpError` variants "carry a message string"; that was incorrect, only some variants carry a string (others carry a number or nothing), and it now says `DuplicateItem` and `BadParam`, the two it returns there, each carry one.
- In 0.0.22 the `epistemologicant-argument` README said arguments are "any ordered, cloneable type"; that was incorrect, the code also requires `Debug`, and it now says `Ord + Clone + Debug`.
- In 0.0.22 the `epistemologicant-core` README example comment said "every error names the offending value"; that was incorrect, five variants (`OrdinalNeedsScale`, `StraddlesLevels`, `UnknownValue`, `ScoringNeedsPoint` and `Empty`) carry no value, and the comment now says this error names the offending value (1.5).

## 0.0.22 - 2026-12-25

The `-revision` README is rewritten into short labelled parts after four cold-reader trials (`docs/FRESH-EYES-TRIAL-REVISION-2026-12-25.md`): it now says `check` is a method (`PropLogic.check(...)`, the old two-argument form did not compile), that `EpError` implements `Display` and `Error`, the text of each reason note and error, the tie note, and that `expand` gives one reason. The trial used a path dependency, not a published version.

## 0.0.21 - 2026-12-25

`docs/DESIGN-REVISION-ITERATED.md` is a design note for iterated belief revision (nothing built; it claims no postulate holds). `docs/MUTATION-RECORD.md` has a revision run on the current source: 91 mutants, 70 caught, 1 missed, 20 unviable. The `-revision` README states the signatures, where each error fires, the reason rules and note formats and what a custom `Logic` needs; `tests/readme_claims.rs` has a test for each of those sentences. The umbrella README names the main types in each module, the features and what is always available; `tests/features.rs` and a CI step check that `evidence` and `record` each bring `credence` with them and that the shared types need no feature. `docs/READING-REVISION.md` is rewritten after reading Darwiche-Pearl 1997 (pp. 1-29) and AGM 1985 (pp. 511-530) in the original and two later kernel-contraction papers in part; the notes are reconciled against the originals.

## 0.0.20 - 2026-12-23

`docs/MUTATION-RECORD.md` records a full `cargo mutants` rerun of every crate with code: counts, baselines and limits, the eight timeouts labelled unconfirmed, and the eight missed mutants each with its reasoning (none proven). A `-evidence` test pins that a one-number cluster combines to a point. A `-argument` test pins that an odd cycle alone has only the empty extension and no stable one. Crate READMEs gained answers found by cold readers, and the front README now says which crates are on crates.io (eight at 0.0.8; `-revision` is not yet). A `-credence` test pins the errors `log_score` returns for an `Unknown`, an interval and an empty list (`brier` already had one). The `-credence` README says the scores return `UnknownValue` for an `Unknown`, `ScoringNeedsPoint` for an interval and `Empty` for an empty list.

## 0.0.19 - 2026-12-22

The test job's toolchain action is pinned to a commit, as the doc job's is. The `-record` README explains topic pooling (`set_parent`, `TopicCycle`) and the `-argument` README names the error returned above 20 arguments (`EpError::TooLarge`). `Cargo.lock` takes the newest compatible versions of 13 transitive packages (every direct dependency was already the newest on crates.io). `docs/MUTATION-RECORD.md` gains a coverage table, one row per crate. CI runs the nine examples (a step in the test job). The ROADMAP belief-revision row says the first slice is merged. A test asserts the revision contradiction error text. Tests: variant-checking assertions for `BadParam` (`-record`, `-revision`) and `DuplicateItem` (`-revision`); property tests for `-credence` `log_score` and for `-justify` (grounds monotone, contradictions reported never resolved); an umbrella test that builds a `semanticant-core` `Provenance` and passes it through a `Verdict`. Every library crate warns on missing docs, and every public function the READMEs name has a doctest. The `-justify`, `-defeat` and `-record` READMEs state what the calls return, from four cold-reader trials. The `-record` shrinkage properties include one that pins the estimate formula.

## 0.0.18 - 2026-12-20

CI gains a `doc` job (`cargo doc --workspace --no-deps` with `RUSTDOCFLAGS=-D warnings`). Runnable examples for `epistemologicant-core` (`verdict`), `-credence` (`combine`), `-evidence` (`corroboration`) and `-justify` (`retract_observation`), linked from each crate README. Two new kill tests in `crates/epistemologicant-defeat/tests/mutation_kills.rs` for the `why_dead` and `why_open` explanations, and `docs/MUTATION-RECORD.md` updated with the `-defeat` rerun and the proof that the `rank` `>` to `>=` mutant at the label step is equivalent. The `-defeat`, `-argument` and `-record` READMEs say how to read results (types, argument order, value sets). `docs/README-TRIALS-2026-12-20.md` records the cold-agent README trials. Two outdated lines removed from `ROADMAP.md` and `CHANGELOG.md`.

## 0.0.17 - 2026-12-20

New crate `epistemologicant-revision`: belief revision over finite ranked belief bases (`expand`, kernel `contract`, `revise` by the Levi identity) over a caller-supplied `Logic`, with a propositional reference logic, a reason per item kept or dropped, postulates as property tests, a golden file and a runnable example (`crates/epistemologicant-revision/examples/revise.rs`). Umbrella feature `revision` (opt-in). Literature not read beyond one encyclopedia entry (`docs/READING-REVISION.md`); Recovery fails on bases by design. Mutation results in `docs/MUTATION-RECORD.md`.

## 0.0.16 - 2026-12-18 (allocated by pm-assist; docs only, not breaking)

Root README: the closing paragraph about the project family no longer quotes a standing rule. New `docs/DESIGN-REVISION.md`: design note for belief revision (nothing built). Docs only.

## 0.0.15 - 2026-12-17 (allocated by pm-assist; README, one test and docs, not breaking)

Root README: the umbrella row names its six features (all on by default), says where `docs/USAGE.md` and the examples live (the repository, not crates.io), and gains a second program using `defeat` and `record`. `docs/MUTATION-RECORD.md` records the jobs and target-directory layout of the runs. Docs only.

## 0.0.14 - 2026-12-17 (allocated by pm-assist; examples and docs only, not breaking)

Runnable examples: `-defeat` `retraction`, `-argument` `semantics`, `-record` `recovery` (each prints its reasons), linked from the crate READMEs. Examples and docs only.

## 0.0.13 - 2026-12-17 (allocated by pm-assist; tests and docs only, not breaking)

`docs/MUTATION-RECORD.md` (cargo-mutants over all crates: 30 missed before, 9 after), with `tests/mutation_kills.rs` in `-credence`, `-argument`, `-defeat` and `-evidence`. ROADMAP statuses brought up to date (all rows published) and the shared-types row set to wait for the ontologicant design note (board 690 answered "B"). Tests and docs only.

## 0.0.12 - 2026-12-17 (allocated by pm-assist; not breaking)

README status line corrected (all eight crates are on crates.io). `semanticant-core` dependency raised to 0.1.2 (manifest and lock). docs.rs builds the umbrella crate with all features. The portfolio workflow is repinned to coderipper v0.52.4; its job log prints 0.52.3 by design.

## 0.0.11 - 2026-12-17 (allocated by pm-assist; not breaking)

`serde` updated to 1.0.230 (1.0.229 was yanked). `HANDOFF.md` is no longer tracked (working note, now in `.gitignore`). A file under `docs/` was removed; SageAnt fixtures re-anchored to the merged design note and sageant 0.5.0, with two new `-evidence` cases for forget-at-forget-time (f); tests only.

## 0.0.10 - 2026-12-17

The `deny` job's cargo-deny action is repinned to the fix that restores the Docker action's `--all-features` default (coderipper 0.52.7); the job name, the checks and `deny.toml` are unchanged.

## 0.0.9 - 2026-12-16

The `deny` job runs cargo-deny from the checksummed release binary of CodeRipper's composite action (cargo-deny 0.20.2, SHA-256 checked, no Docker Hub pull, which throttles) instead of the EmbarkStudios Docker image. The job name, the checks and `deny.toml` are unchanged.

— lane: coderipper

## 0.0.8 - 2026-11-27

Added `README.md` to all eight crates, each with its own short example compiled as a doctest by `cargo test --workspace`; added `readme`, `keywords` and `categories` to every manifest; added a CI job `msrv (1.88)`; added a Quick start with an example to the root `README.md`; recorded the fresh-eyes trial in `docs/FRESH-EYES-TRIAL-2026-11-28.md` and the checklist in `docs/RELEASE-READINESS.md`. No code change. Verified: `cargo test --workspace` on stable and on 1.88.

## 0.0.7 - 2026-11-27

- Added `epistemologicant-argument` (the fifth tool's second half, in pm-ants' order): Dung-style `ArgumentationFramework` with a grounded labelling
  (least fixpoint, reasons `argument.in|out|undecided`), complete / preferred / stable extensions by exhaustive enumeration (refused above 20
  arguments with `EpError::TooLarge`), credulous and skeptical acceptance (skeptical under a semantics with no extension is vacuously true and says
  so). Tested against an independent set-based oracle, against the published four-argument example, and against `-defeat` (an attack as an undercut
  gives the same grounded verdict). Golden `golden/argument.txt`, doctest. Dung 1995 was NOT read; definitions are second hand (see crate docs).
  Mutation runs: all 7 caught by named tests; the size-limit tests run the call on a worker thread with a 5 s bound, so removing or shifting the limit FAILS the test (in under 10 s) instead of stalling CI. Over the limit the call returns `EpError::TooLarge` at once (tested for 21, 31, 32 and 100 arguments: never a panic); the exponential cost (2^n subsets) is documented, and 20 arguments measured 1.9 s in a debug build.
- `epistemologicant` umbrella gained the `argument` feature (default on). `EpError::TooLarge`.

## 0.0.6 - 2026-11-27

- Added `epistemologicant-defeat` (the fifth tool, defeaters first; hold lifted by pm-ants 2026-11-21): `DefeasibleSystem`
  with ranked reasons, rebutting defeaters (`contradict`) and undercutting defeaters (`undercut`), and a skeptical grounded
  verdict `In`/`Out`/`Undecided` (least fixpoint, independent of insertion order) whose reasons are `defeat.in|out|out.no-reasons|undecided`.
  Equal-rank conflict and cycles of defeat stay undecided; a cycle that only supports itself is out; `retract` reports the claims
  whose standing changed. Rank-decides-rebuttal is this crate's own design choice, not Pollock's (the SEP entry gives no such rule).
  Credit: Pollock 1987 via the SEP entry (paper not read), Dung 1995 via second-hand definitions. Golden `golden/defeat.txt`, property tests
  (never both of a contradictory pair `In`; order independence; In/Out forced by the reasons; equals `-justify` when no defeater exists;
  retraction diff; rank), SageAnt-proposal-shaped fixtures (SageAnt states no defeater requirement). The property test caught a real
  bug (a self-supporting cycle stayed undecided); mutation runs: eight rule mutations; five caught directly, the retired-reason and unreachable-claim rules shield each other (only the combined mutation is caught), and `>` vs `>=` on live rebutters is an equivalent mutant (two equal-rank rebutters are never both live).
- Stated plainly in README too: higher-rank-wins is this project's design choice, and Pollock 1987 / Dung 1995 were read second hand only.
- `epistemologicant` umbrella gained the `defeat` feature (default on). `EpError::UnknownReason`, `EpError::TooLarge`.
- Docs only; no library code changed. Runnable doctests on the front page of every tool crate (run by `cargo test --doc`), a runnable
  example `epistemologicant --example sageant_shape` (SageAnt-proposal-shaped flow, cited to its branch ref), and `docs/USAGE.md`
  (one-page guide: which function answers which question, and which decisions are the caller's).
- ROADMAP/HANDOFF: the fifth-tool hold is a PM ruling relayed in HANDOFF, not CireSnave's words (earlier text mis-attributed it).

## 0.0.5 - 2026-11-26
- CI only: portfolio workflow pinned to coderipper 467fd259 (0.48.1). No code change; not breaking. Allocated by pm-assist.

## 0.0.4 - 2026-11-21
- Property tests (`proptest`, dev-dependency only; no library code changed) for the laws each tool promises, in `tests/laws.rs` of
  `-credence` (noisy-OR bounded, never lowers an input, order-free, unknown adds nothing bit for bit, certainty absorbs; hull exactly
  commutative and idempotent; mean exact; Brier is the mean of squared errors, bounded, zero only when perfect; level round trip),
  `-justify` (fallout is exactly the support difference, retraction never adds support, retracting equals never asserting, order of
  retractions irrelevant, support is well-founded), `-record` (estimate in [0,1], monotone in good/bad outcomes, bad history recovers,
  sources do not leak) and `-evidence` (independence symmetric and irreflexive, same-source items never independent, corroboration
  partitions its input, removal consistent). Ten rule mutations were each caught by a property; four of them were first missed (Brier divisor, mean upper bound,
  retired grounds counted, shared source ignored) and the properties were strengthened until they were caught.
- `LICENSE-APACHE` (the root file and the six crate copies) replaced with the canonical Apache-2.0 text (blob d645695, as in PersistAnt); ours had altered section 6 ("reasonable and customary use" dropped), a reworded section 9 and a filled-in appendix line. Task from pm-ants.
- Noted by the properties: `Credence::interval(x, x)` stays an `Interval`, while the combinators return a `Point`; bounds are equal.

## 0.0.3 - 2026-11-20
- Added `epistemologicant-justify`: `Justifications` (premise and inference grounds, `assert`, `contradict`, `retract` returning the
  exact `Fallout`, `status` with reasons `justify.held.premise|held.inference|contradicted|unsupported`). Support is a least
  fixpoint from the premises, so cycles cannot hold themselves up and a claim with a second ground survives losing one.
- Added `epistemologicant-record` (same PR, one version): `SourceRecord` / `Params` (baseline, prior strength, half-life, all caller data),
  `observe`, `set_parent` (topic hierarchy; cycles refused), `reliability(source, topic, now)` returning a `Credence::Point` with
  reasons `record.baseline-only|record.shrunk`. Shrunk toward the baseline while evidence is thin; recency weight halves at each
  half-life using only `+ - * /` (no `exp`), so failures fade and a source can recover; a topic pools its sub-topics; a future-dated
  observation is an error. Golden `golden/record.txt`; six rule mutations each fail tests.
- Fixtures shaped by SageAnt's proposed inputs (SageAnt branch `work/phase1-design` @ f2ff0d6, design note 4.5; a proposal): corroboration cases (a)-(d) plus a control in `-evidence` tests, a shrinkage/long-record case in `-record`; (e)-(h) listed as NOT COVERED in the test file.
- `-evidence`: `remove_item` (forget one item; dependents stay and the id becomes an opaque origin, so shared-ancestor dependence is never lost but the forgotten source stops counting), `remove_item_and_dependents` (cycle-safe cascade), `dependents_of`. Decided with pm-ants for SageAnt's forget/purge.
- Added the `epistemologicant` umbrella crate: re-exports `credence`, `evidence`, `justify`, `record` behind same-named features (all default; `evidence` and `record` imply `credence`) and the shared types at the top level. A test checks every tool is reachable and uses one `Verdict`; the no-default-features build is checked, and un-gating a re-export breaks it.
- Added `ROADMAP.md` (rows incl. the held fifth tool).
- CI: advisory `portfolio` job calling CodeRipper's portfolio workflow (same SHA pin as AlarmAnt).
- `EpError` gained `UnknownGround` and `AlreadyRetracted`.
- Golden test `golden/justify.txt`; four rule mutations (any-for-all, retired grounds counted, contradiction ignored, fallout
  narrowed to the retracted claim) each fail tests.

## 0.0.2 - 2026-11-19
- Added `epistemologicant-evidence`: `EvidenceGraph` (items, sources, derivation chains, cycles allowed), `independent`
  (same item, mutual citation, ancestor, shared ancestor, shared source; every verdict carries rule-id reasons),
  `corroborate` (clusters of dependent items, transitive and cautious), `combine_corroborated` (strongest per cluster,
  noisy-OR across clusters, so the same evidence is never counted twice).
- `EpError` gained `UnknownItem` and `DuplicateItem`.
- Golden test `golden/evidence.txt`, compared byte for byte on ubuntu, windows and macos.

## 0.0.1 - 2026-11-18
- Added `epistemologicant-core` (`EpError`; re-exports `Reason`, `Verdict`, `Provenance` from `semanticant-core` 0.1.0) and
  `epistemologicant-credence` (`Credence`, `LevelScale`, `combine_independent`, `combine_conflicting`, `brier`, `log_score`).
- CI (fmt, clippy, tests on three OSs, cargo-deny).
