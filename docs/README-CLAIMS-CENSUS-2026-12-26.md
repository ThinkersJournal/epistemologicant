# README claims census, 2026-12-26

For each of the nine published crates, every checkable claim in its README was listed and matched to a named test, a named hand check, or UNTESTED with a reason. Source: `main` at `cde7e78` (0.0.22). Method: one Sonnet reader per crate, read-only, no build; each row names a file and line it opened. This is a census by readers, not by running the tests, and each reader's counts are its own tally (several corrected their own first tally). "Weak" means a test could pass while the claim is false. I checked the findings below myself where marked "checked".

| Crate | Claims | Test | Hand | UNTESTED | Weak |
|---|---|---|---|---|---|
| `epistemologicant-core` | 26 | 6 | 13 | 7 | 2 |
| `-credence` | 46 | 30 | 10 | 6 | 2 |
| `-evidence` | 36 | 21 | 9 | 6 | 5 |
| `-justify` | 43 | 27 | 11 | 5 | 2 |
| `-record` | 45 | 21 | 18 | 6 | 5 |
| `-argument` | 60 | 40 | 14 | 6 | 6 |
| `-defeat` | 49 | 20 | 20 | 9 | 4 |
| `-revision` | 98 | 56 | 29 | 13 | 10 |
| `epistemologicant` (umbrella) | 44 | 19 | 19 | 6 | 9 |

Most UNTESTED rows are policy sentences (the version-number rule, the yank policy, "part of EpistemologicAnt") that no code can check. The rest are listed below.

## Wrong as written

- **"(in the repository, not the crates.io download)"** is in the READMEs of core, credence, evidence, justify and revision. Checked: `cargo package --list` for all eight library crates and the umbrella lists each crate's `examples/` file (the listing works: it also shows `LICENSE-*` and `README.md`). So the example is in the download. The sentence is false for those five.
- **`-revision` README: "its variants carry a message string"** is not true of `EpError` as a whole (`OutOfRange(f64)`, `BadInterval { lo, hi }` and `OrdinalNeedsScale` carry no message string). It holds for `DuplicateItem` and `BadParam`. Checked against `crates/epistemologicant-core/src/lib.rs`.
- **`-revision` source doc comment (`src/lib.rs`, "Honest limits")** says the AGM 1985 paper was "not read"; the README and `docs/READING-REVISION.md` say pages 511-530 were read. Checked: the lines are in `lib.rs`. The two statements disagree and the `lib.rs` one is shown on docs.rs.
- **`-argument` README: "any ordered, cloneable type"** for arguments; the bound is `Ord + Clone + Debug` (`lib.rs:119`, checked).
- **core README: "every error names the offending value"** is tested for two variants only, and several variants (`OrdinalNeedsScale`, `StraddlesLevels`, `UnknownValue`, `ScoringNeedsPoint`, `Empty`) carry no value, so the sentence is not true as written.

## Behaviour claims with no test (UNTESTED)

- `-revision`: a new sentence wins "whatever the ranks" (every test gives the new item the higher rank); the text of the `tautology` note, of the 17-item error and of the 18-atom error, and of `DuplicateItem`'s display; chained `revise` calls ("each looks only at the base it is given", "a later revision can drop an item an earlier one added"); `entails` of an inconsistent base saying yes for a custom `Logic`; `Reason.span` and `Debug` for `Verdict`/`Reason` (defined outside this repo).
- `-evidence`: `combine_corroborated(&[])` gives `Empty`; `combine_corroborated` with an unknown id gives `UnknownItem`; the per-bound maximum for intervals in a cluster (only a golden file pins it).
- `-argument`: `extensions(Grounded)` has no size limit and `explain` has none (only `grounded()` is tested above 20 arguments); the framework is unchanged after a refused `add_attack`.
- `-defeat`: `contradict` is symmetric; retracting a stronger rebutter returns the loser to its earlier standing (and the equal-rank case); an undercut reason is dead even when a stronger reason rebuts it (no test combines the two); the explanation names the undercutter first.
- `-record`: a refused cycle leaves the links unchanged; a second `set_parent` replaces the first; linking the same pair twice is allowed.
- `-credence`: the rule name `credence.independent.all-unknown`; three 0.5 points give 0.875.
- umbrella: the `revision` feature is built by no umbrella test or CI step (checked: `grep revision` over `crates/epistemologicant/tests` finds nothing; `ci.yml` only runs the revision crate's own example).
- Not checkable here: whether an example or behaviour holds for the published crates.io copy (this census read `main`).

## Weak tests worth strengthening

`-record` narrow-versus-broad topics (the parent never has observations of its own, so leakage down would pass); `-revision` ties among three or more (only a two-way tie is tested), `PropLogic.check` over a base plus a formula with a new atom, the "nothing is changed after an error" claim for `insert`; `-evidence` `reasons[0]` only; `-credence` `from_level` bounds and a `log_score` ordering test; `-argument` the `Undecided` of `b` in the two-cycle; the umbrella feature-implication tests prove something only under the CI invocations with `--no-default-features`.

## Limits

One reader per crate; a reader's tally can be wrong (three corrected their own). I opened the rows marked "checked"; the rest are the readers' readings. `-justify`'s row on `.reasons` being a `Vec` rests on a copy of the dependency outside this repository, not the pinned version.

## Since the census

`crates/epistemologicant-revision/tests/readme_untested.rs` (five tests) now covers these `-revision` rows: a new sentence winning at a lower rank, a later revision dropping an earlier one's item, a three-way tie, the tautology and vacuous contraction notes, and the exact text of the duplicate, self-contradiction, 17-item and 18-atom errors. Each test fails by name under a deliberate break (eight breaks in `lib.rs`: tie order, contracting by the sentence instead of its negation, ignoring a low-ranked new sentence, and five message wordings), and passes on the source. These are hand breaks, not a mutation run. The other crates' UNTESTED rows are still open.

## The `State` paragraph of the `-revision` README

Each claim, with what covers it (`tests/state.rs` unless noted): in the repository but in no published version (hand check: the crates.io 0.0.22 download has no `State`); the log keeps the items asserted and not retracted, in assertion order, and `items()` omits retracted ones (`a_displaced_item_stays_in_the_log`, `the_held_set_follows_assertion_order_and_repeats`, `readme_untested.rs::state_items_and_errors_read_as_the_readme_gives_them`, which fails by name when `retract` leaves the item in, when it reports the wrong error, and when `assert` allows a repeated id); a repeated id is an error (`a_duplicate_id_is_refused_and_leaves_the_log_unchanged`); an unknown id and an already-retracted id are errors on `retract` (`retracting_an_unknown_id_is_an_error`, `retracting_an_already_retracted_id_is_an_error`, message `no such evidence item: "x"` in `readme_untested.rs`); `held` replays through `revise`, a later clashing input wins whatever the ranks (`the_held_set_follows_assertion_order_and_repeats`: `not-p`@3 then `p`@1 holds `p`; `tests/state_measure.rs` pins the counts); retracting lets displaced items return (`a_higher_ranked_contradiction_displaces_and_retracting_it_brings_the_item_back`, `retracting_the_displacer_leaves_nothing_dormant`); `dormant` lists each non-held item with its own dropped note (`a_displaced_item_is_dormant_with_a_dropped_reason`, `each_dormant_item_carries_its_own_dropped_note`, `held_and_dormant_partition_the_log`); no postulate claimed (hand check: no test asserts one; `iterated_measure.rs` and `state_measure.rs` record counts as data). The paragraph says what `dormant` returns and makes no tie claim for `State` (a tie among replayed items is settled by `revise`'s rule, untested through `State`).

A seventh cold reader read the paragraph and found it said "every asserted item" and "the whole log" although `retract` removes an item and gave no return types or retract error text; the paragraph now states each, and the return types it names are those the reader printed.

An eighth reader found the paragraph's reasons sentence read as one reason per logged item although `held(..).reasons` concatenates every replay step (a two-item log gives four); the paragraph now says so and `held_reasons_are_every_replay_steps_reasons_in_order` pins it (it fails by name when only the last step's reasons are kept). The paragraph also now says `State<I, F>` is generic over the id and formula types.

A ninth reader matched every prediction and read one gap: `assert` accepts a self-contradicting formula and `held` and `dormant` then return `BadParam`. The paragraph now says so and `a_self_contradicting_assertion_is_accepted_then_held_and_dormant_refuse_until_retracted` pins it (it fails by name when `held` skips a failing replay step). Two smaller notes were left as read: `UnknownItem` is named only in the State paragraph, and no example shows `State`.

`crates/epistemologicant-defeat/tests/readme_untested.rs` (four tests) now covers these `-defeat` rows: `contradict` giving the same standings either way round (unequal and equal ranks); retracting the stronger rebutter, and one of two equal-rank rebutters, returning the other claim to `In` (with the change list in claim order); an undercut reason staying dead when a stronger reason also rebuts its claim, with the explanation naming the undercutter. Hand breaks in `lib.rs`: `contradict` recording one direction fails the symmetry test; `retract` not deactivating fails both retract tests; the undercut note wording fails the undercut test. A fourth break (`>` to `>=` in the rule that lets a live stronger rebutter kill a reason) is not caught by these tests and, from reading the label rule, cannot be caught by any: a live equal-rank rebutter can only exist once the reason is already dead, so the change alters no output (argued from the rule, not shown by an exhaustive run). A replacement break on the same README claim, equal ranks block each other (`<` to `<=` in the unblocked rule), fails `contradict_gives_the_same_standings_whichever_way_round_it_is_called` and `retracting_one_of_two_equal_rank_rebutters_returns_the_other_to_in`. These are hand breaks, not a mutation run.

`-record` and `-evidence` each have a `tests/readme_untested.rs` now. `-record` (3 tests): a refused cycle (and a topic under itself) leaves the links as they were; a second `set_parent` replaces the first; linking the same pair twice is allowed. Hand breaks in `lib.rs`, each failing one test by name: a refused cycle dropping the parent link; `set_parent` keeping the first parent; refusing a repeated pair. `-evidence` (2 tests): `combine_corroborated` gives `Empty` for an empty list and `UnknownItem` for an id never added; inside a cluster each interval bound takes the maximum (`[0.2, 0.6]` and `[0.4, 0.5]` give `[0.4, 0.6]`). Hand breaks: an empty list reporting `UnknownItem`; the minimum lo; the minimum hi, each failing by name. Hand breaks, not a mutation run. The other UNTESTED rows of the census (`-argument`, `-credence`, `-justify`, `-core`, the umbrella, and the remaining `-evidence`, `-defeat` and `-revision` rows) are still open.
