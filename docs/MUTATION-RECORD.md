# Mutation record, 2026-12-17

Tool: `cargo-mutants` 27.1.0, `cargo mutants --workspace --no-shuffle -j 2 --timeout-multiplier 3`, over every crate at `main` fda7ca6
(0.0.12). 457 mutants per run. The umbrella crate `epistemologicant` has no code of its own, so it has no mutants.

| Run | Code | Caught | Missed | Unviable | Timeout |
|---|---|---|---|---|---|
| 1 | `main` fda7ca6 | 324 | 30 | 95 | 8 |
| 2 | same source plus the four `tests/mutation_kills.rs` files | 345 | 9 | 95 | 8 |

By crate, run 1 then run 2 (caught / missed): core 1/0 then 1/0; credence 102/13 then 113/2; evidence 32/3 then 34/1; justify 14/0 then
14/0; record 44/0 then 44/0; defeat 53/5 then 55/3; argument 78/9 then 84/3. A timeout is a mutant that made the test run hang, which
detects it; the 8 timeouts are loops that stop terminating (`delete !` and `== -> !=` in fixpoint loops, `|| -> &&` in `supported`,
`!= -> ==` in `corroborate::find`, `== -> !=` in `subtree`).

`remove_item` and `remove_item_and_dependents` (the forget path SageAnt 0.5.0 uses) have 3 mutants, all caught in both runs, by the
unit tests and by `case_f_*` in `-evidence/tests/sageant_fixtures.rs`.

Run 4 (2026-12-21), `cargo mutants -p epistemologicant-revision -F revise -j 1`, at the `chore/hygiene` head 12f4a79 (the revision source after #18 plus the error-text test): 4 mutants, 1 caught, 3 unviable, 0 missed, 0 timeouts. Baseline 17 s build and 7 s test, automatic timeout 36 s. The filter matches only mutants of `revise`; the function has no operator to mutate, so its mutants are the four whole-body replacements. The error string in `revise` is not itself a mutation target; the test that asserts it was shown to fail against the old wording in a known-bad run (2026-12-21: 9 passed, 1 failed, exit 101, then restored).

Run 5 (2026-12-24), `cargo mutants -p epistemologicant-revision -j 1 --no-shuffle`, at `docs/revision-iterated` head 8a69b61, whose revision source is identical to `main` 5d8b1a1 (0.0.20); `--list` gives 91 mutants, the run tests 91: 70 caught, 1 missed, 20 unviable, 0 timeouts. Baseline 22 s build and 8 s test, automatic timeout 41 s. The one miss is `Prop::eval` 404:31, `==` to `!=` in the atom lookup (line 325:31 in earlier runs; the line moved when the doctests were added): it makes every atom take the opposite value, a bijection on the set of assignments, and `entails` asks about all assignments, so every output is the same. Equivalent, reasoned, not proven; no test can kill it through the public API. The two `kernels` timeouts of run 2 did not recur (no timeouts this run); not investigated.

Run 6 (2026-12-26), `cargo mutants -p epistemologicant-revision --file crates/epistemologicant-revision/src/state.rs -j 1 --no-shuffle`, on `State` (`src/state.rs`, unreleased, branch `feat/revision-state-r2`). `--list` gives 16 mutants (the same listing for `lib.rs` gives 91, so the listing works). First run at `57b0f87` (12 tests in `tests/state.rs`): 16 tested, 8 caught, 1 missed, 7 unviable, 0 timeouts; baseline 21 s build and 10 s test. The miss: `dormant`, `&&` to `||` when finding an item's dropped note (`state.rs:77:56`): with `||` the first dropped note of any item is returned, which differs from the right one only when two items are displaced, and no test displaced two. A test was written for it (`each_dormant_item_carries_its_own_dropped_note`); it passes on the unmutated code (13 passed) and fails by name with that one change (12 passed, 1 failed). Rerun at `4625172` (13 tests): 16 tested, 9 caught, 0 missed, 7 unviable, 0 timeouts; baseline 21 s build and 15 s test. The 7 unviable are return-value replacements that do not compile: 2 for `items`, 3 for `held` and 2 for `dormant` (the ones using `Default::default()` or a `Verdict` constructor that does not exist); read from `unviable.txt`. Separately, and not counted above: three hand breaks of `held`'s replay (sorted by rank, reversed, first entry skipped) each fail `tests/state_measure.rs::recorded_counts` by name, and the four-break script on `state.rs` failed the `dormant` and order tests by name; those are hand breaks, not mutation counts. The C1-C4 counts pinned in `tests/state_measure.rs` are data and say nothing about the mutation result.

Run 7 (2026-12-26), the 8 timeouts of the 2026-12-23 rerun and the evidence 33-versus-34 question, at `main` cde7e78, one ticket in the big slot, `cargo mutants -p <crate> -j 1 --no-shuffle --timeout 60 --re <the mutant>` (the line numbers had moved since the old runs, so each mutant was matched by operator and function: evidence 321:24 and 325:24 `!=` to `==` in `corroborate::find`; justify 186:30 `||` to `&&` and 200:16 `delete !` in `supported`; record 183:26 `==` to `!=` in `subtree`; defeat 291:32 `==` to `!=` and 342:16 `delete !` in `label`; argument 248:16 `delete !` in `grounded`). All 8 timed out again at 60 s against baseline test times of 3 s (evidence), 2 s (justify), 3 s (record), 3 s (defeat) and 5 s (argument), so 12 to 30 times the baseline: **detected by hang**, not proven to run forever. The baseline never hung in these runs.

Evidence in full, same ticket: on `main` cde7e78, 64 mutants, 34 caught, 1 missed, 27 unviable, 2 timeouts; on `fda7ca6` (the 2026-12-17 source) plus the evidence `mutation_kills.rs` from `main`, the same 34, 1, 27 and 2, and the caught, missed, unviable and timeout lists are identical by mutant description in the two trees. Both match the 2026-12-17 run (34 caught, 27 unviable) and differ from the 2026-12-23 row (33 caught, 28 unviable) by one mutant moving from caught to unviable. The 2026-12-23 list was not kept, so the mutant cannot be named and the cause (a build failure under load is one guess) is **unconfirmed**; it did not recur in two reruns.

Run 8 (2026-12-27), the revision crate again, one ticket per file, at `feat/readme-rows` head `6c310ac` (revision source as in 0.0.23 plus the new `tests/readme_untested.rs`, 10 tests): `cargo mutants -p epistemologicant-revision --file crates/epistemologicant-revision/src/<file> -j 1 --no-shuffle --timeout 60`, each in the large-test slot. `--list` controls first: `src/lib.rs` lists 91 mutants and `src/state.rs` lists 16 (both greater than zero, and 91 equals run 5's count). `src/lib.rs`: 91 tested in 10 minutes, 70 caught, 1 missed, 20 unviable, 0 timeouts; baseline 17 s build and 12 s test. The one miss is `Prop::eval` 406:31, `==` to `!=` in `bits >> i & 1 == 1`, the same mutant as run 5's (404:31 then; the line moved): it flips every atom's value, a bijection on the assignments that `entails` ranges over, so every output is the same. Equivalent, reasoned, not proven. `src/state.rs`: 16 tested in 5 minutes, 9 caught, 0 missed, 7 unviable, 0 timeouts; baseline 24 s build and 14 s test. The counts for both files equal runs 5 and 6, so the new README tests did not change what the mutants show; they pin sentences, not new mutants. `Cargo.toml`, `tests/`, examples and doc code are not mutated.

Run 9 (2026-12-27), `State` with `Policy::RankFirst`, at `feat/revision-policy` head `4911e94`: `cargo mutants -p epistemologicant-revision --file crates/epistemologicant-revision/src/state.rs -j 1 --no-shuffle --timeout 60`, large-test slot. `--list` control: 30 mutants (run 6 listed 16 for the same file before `held_with`, `dormant_with` and `held_rank_first` existed). Result: 30 tested in 3 minutes, 13 caught, 0 missed, 17 unviable, 0 timeouts; baseline 13 s build and 10 s test. Nothing was left over to write a test for. The new tests (`tests/policy.rs`, nine properties) were written before the code, so this run was not used to find them. Hand breaks, listed in `docs/DESIGN-REVISION-ITERATED.md`, are not counted here.

## Coverage by crate (2026-12-21)

Last recorded run of `cargo-mutants` for each crate, from the sections of this file. Caught and missed only: the older runs recorded unviable and timeout counts for the whole workspace, not per crate (totals in the table above). "Source" is the code the run covered; later commits that changed `src/` are named.

| Crate | Last run | Caught | Missed | Source of the run | `src/` changed since |
|---|---|---|---|---|---|
| `epistemologicant-core` | run 2, 2026-12-17 | 1 | 0 | `main` fda7ca6 plus kill tests | no |
| `epistemologicant-credence` | run 2, 2026-12-17 | 113 | 2 | same | no |
| `epistemologicant-evidence` | run 2, 2026-12-17 | 34 | 1 | same | no |
| `epistemologicant-justify` | run 2, 2026-12-17 | 14 | 0 | same | no |
| `epistemologicant-record` | run 2, 2026-12-17 | 44 | 0 | same | no |
| `epistemologicant-argument` | run 2, 2026-12-17 | 84 | 3 | same | no |
| `epistemologicant-defeat` | run 3, 2026-12-20 (78 mutants; 18 unviable, 2 timeouts) | 57 | 1 (equivalent, argued) | `main` 1a98b2b plus two kill tests | no |
| `epistemologicant-revision` | run 2 full (91 mutants), run 3 on `kernels` only (19), run 4 on `revise` only (4) | 67, 16, then 1 | 2, 0, then 0 | branch before merge into `main` 68ffee1; run 4 at 12f4a79 | one error-message string and formatting after run 3 (now asserted by a test); no logic |
| `epistemologicant` (umbrella) | none: no code of its own, so no mutants | - | - | - | - |

No crate with code is without a run. Not covered: the `tests/` files, examples and doc code are not mutated; the revision error-message edit is covered by a test shown by a known-bad run, not by a full mutation rerun.


## Every crate rerun (2026-12-23)

`cargo mutants -p <crate> -j 1 --no-shuffle`, one run per crate, from a detached worktree at `main` 727f94b (the head of `chore/hygiene` before its last doc-comment and README commits; no code differs from 0.0.19 `main`), each queued through the build slots. Every `lib.rs` had changed since its previous run (the `missing_docs` lint line; revision also an error string). Each row's counts add up to its mutant total.

| Crate | Mutants | Caught | Missed | Unviable | Timeouts | Baseline test | Timeout limit |
|---|---|---|---|---|---|---|---|
| `-core` | 1 | 1 | 0 | 0 | 0 | 1 s | 20 s |
| `-credence` | 128 | 113 | 2 | 13 | 0 | 3 s | 20 s |
| `-evidence` | 64 | 33 | 1 | 28 | 2 | 3 s | 20 s |
| `-justify` | 27 | 14 | 0 | 11 | 2 | 2 s | 20 s |
| `-record` | 50 | 44 | 0 | 5 | 1 | 5 s | 26 s |
| `-defeat` | 78 | 57 | 1 | 18 | 2 | 3 s | 20 s |
| `-argument` | 109 | 84 | 3 | 21 | 1 | 7 s | 39 s |
| `-revision` | 91 | 70 | 1 | 20 | 0 | 6 s | 32 s |

`-evidence` shows 33 caught and 28 unviable here against 34 and 27 in the 2026-12-17 run; the difference was not investigated.

**Timeouts (8), all "timeout, unconfirmed".** The limit is cargo-mutants' automatic 3 x the baseline test time (20 s at least), against baselines of 1 to 7 s. None was rerun with a longer limit, so none is shown to hang: evidence 266:24 and 270:24 (`corroborate::find`), justify 159:30 and 173:16 (`supported`), record 145:26 (`subtree`), defeat 250:32 and 301:16 (`label`), argument 198:16 (`grounded`). They are loop-condition changes that make a loop run long or forever; they count as detected by the clock, not by a failed assertion.

**Missed mutants (8), each reasoned from the code, none proven:**

- credence 153:13, delete the `Credence::Unknown` arm of `to_level`: without it `Unknown` reaches the `_` arm, where `bounds()` gives `None` and `ok_or(UnknownValue)` returns the same error. Equivalent, reasoned, not proven.
- credence 163:70, `b > 0` to `b >= 0`: reached only when `hi > lo >= 0`, so `hi > 0` and `hi * n == b` with `b == 0` cannot hold. Equivalent, reasoned, not proven.
- argument 160:28 (`>` to `==` and to `>=`, two mutants) in `compile`: `compile` is private, and its only caller, `extensions`, returns `Err(TooLarge)` above 20 arguments before calling it, so the guard at 31 cannot be reached from outside the crate. This is a caller-side guarantee, not a property of the function. Reasoned, not proven.
- argument 271:38, `|` to `^` in a fold that sets bit `1 << i` once per `i`: the bits are distinct, so both give the same mask. Equivalent, reasoned, not proven.
- defeat 273:79 and revision 325:31 (404:31 from 0.0.19 on): equivalence arguments given in their sections above. Reasoned, not proven.
- evidence 355:33, match guard `l == h` replaced by `false` in `combine_corroborated`: a one-number cluster becomes a zero-width `Interval` instead of a `Point`, but `combine_independent` reads only the bounds and rebuilds the result with `from_bounds`, which turns equal bounds back into a `Point`, so the output is the same. A test written to kill it (`a_single_point_item_combines_to_a_point`) passed with the mutation applied (known-bad exit 0, 2 passed), so it does not kill it; the test is kept as a pinned behaviour. Equivalent at the public output, reasoned, not proven.


## What was added

`tests/mutation_kills.rs` in `-credence`, `-argument`, `-defeat` and `-evidence`: `len` and `is_empty`, ordinal levels at and past the end
of a scale, the skipped-unknown reason and its count, two attackers of one target in the stable extension, the "unattacked" versus
"defended" explanation, credulous acceptance of an argument in no extension, the `no-reasons` rule, and the dead-reason explanation
naming the live rebutter. Those mutants were missed, so there was no red state first; run 2 is the evidence they are now caught.

## The remaining misses (9 after run 2; `-defeat` run 3 below takes the three `-defeat` ones to one)

Equivalent (no input can change any output):

- `-argument` 270:38, `|` to `^` in `defends`: the folded values are single distinct bits, and `|` and `^` agree on distinct bits.
- `-argument` 159:28, `>` to `==` and `>=` in `compile`: `compile` is only reached after the 20-argument limit, so the guard against 32-bit masks never sees more than 20.
- `-credence` 152:13, delete the `Unknown` arm of `to_level`: the fall-through arm returns the same `UnknownValue`.
- `-credence` 162:70, `b > 0` to `b >= 0`: the branch needs `hi * n == b` with `hi > lo >= 0`, so `b` is never 0 there.
- `-evidence` 354:33, guard `l == h` to `false`: a degenerate `Interval { lo: l, hi: l }` is turned back into `Point(l)` by `combine_independent`.

Equivalent, argued (2026-12-20, from the source; `-defeat` run 3 below leaves it as the only `-defeat` miss):

- `-defeat` 272:79, `>` to `>=` on rank in the labelling step (`beaten`): `contradict` is symmetric, so reason `i` is among the rebutters of any rebutter `j` of it. A live `j` of equal rank can be marked live only when every rebutter of `j` has lower rank or is dead (`unblocked`), and `i` has equal rank, so `i` must already be dead. But the step only looks at reasons still undecided (`l.live[i].is_some()` skips), so `i` is not undecided at that point. The mutated test never sees a live equal-rank rebutter of an undecided reason. This is an argument from the code, not a machine proof.

Killed in run 3: `-defeat` 343:72 (`>` to `>=` in `why_dead`) is NOT equivalent: after `i` was killed by a strictly higher live rebutter, a live equal-rank rebutter listed earlier exists (it is live because `i` is dead), and the mutant names that one instead. `a_dead_reason_blames_the_strictly_higher_rebutter_not_an_equal_rank_one_listed_first` kills it. 371:55 (`&&` to `||` in `why_open`) is killed by `an_open_reason_names_the_open_rebutter_not_a_dead_higher_decoy`.

### `-defeat` run 3 (2026-12-20)

`cargo mutants -p epistemologicant-defeat -j 2` at `main` 1a98b2b plus the two new tests: 78 mutants, 57 caught, 1 missed (272:79, above), 18 unviable, 2 timeouts. Baseline: 23 s build, 5 s test (no hang); automatic timeout 28 s.
The two timeouts are both in `label`: 249:32, `==` to `!=` in the reachability loop's exit test (`reachable.len() == before`), and 300:16, delete `!` in the fixpoint loop's exit test (`if !changed`). Each changes a loop-exit condition so the loop no longer ends when nothing changes; both ran into the 28 s limit. Detected, by the clock rather than by an assertion; not re-run with a longer limit.

## Jobs and target directory

Both runs used `cargo mutants -j 2` (two mutants tested at once), each inside the build-slot tool (`--big`). cargo-mutants copies the tree once per
worker, and each worker builds into its own target directory: the build logs of run 1 show two distinct output roots (994 and 1020 log
lines under `C:/cb/4a` and `C:/cb/65`) and run 2 two others (1085 and 1233 under `C:/cb/10` and `C:/cb/22`); none is shared between the two workers.
So there was no shared-target-directory race, and no `--jobs 1` rerun was made. Caught and missed verdicts stand as recorded; the 9 remaining
misses are argued from the code (above), not from the run alone. A caught mutant is never moved to missed by this note.

## `epistemologicant-revision` (2026-12-20, branch `feat/revision`)

`cargo mutants -p epistemologicant-revision --no-shuffle -j 2 --timeout-multiplier 3`.

| Run | Code | Mutants | Caught | Missed | Unviable | Timeout |
|---|---|---|---|---|---|---|
| 1 | laws, golden, README doctest | 99 | 62 | 17 | 20 | 0 |
| 2 | plus `tests/mutation_kills.rs` (6 tests) and kernel order by id list | 91 | 67 | 2 | 20 | 2 |
| 3 | `-F kernels` only, plus the equal-size order test (7 kill tests) | 19 | 16 | 0 | 1 | 2 |

Run 1 found that the kernel ordering helper `reverse_bits_n` ordered equal-size kernels backwards from what the docs said (13 of the 17
misses were its mutants); it was replaced by a sort on the id list, so those mutants no longer exist. The other run 1 misses: `is_empty`,
the two size limits (`>` to `>=` at 16 items and at 16 atoms), and one `==` in `Prop::eval`.

Equivalent: `Prop::eval` `==` to `!=` in the atom lookup (`bits >> i & 1 == 1`): it makes every atom take the opposite value, which is a
bijection on the set of assignments, and `entails` asks about all assignments, so every `entails` answer, and so every output, is identical.

Timeouts in run 2: both are `kernels` 121:35, `&` to `|` and `&` to `^` in the superset test `k & m == *k`. Baseline test time 7.03 s (no hang),
timeout 22 s (cargo-mutants' automatic 3 x baseline); the two mutants ran 22.2 s and 22.1 s and were stopped. The mutation turns off the skip of
supersets of a found kernel, so the loop enumerates every subset instead of pruning: slow (the 16-item test goes through all 65535 subsets),
not an infinite loop. It is a loop-pruning change, so it counts as detected, but by the clock and not by a failed assertion; whether the
kernel-list assertions alone would fail it was not run (a `-F kernels` run with a longer timeout would show it).

Run 3 closed the `kernels` sort-key miss (118:69). Its two timeouts are the same two as run 2 (`kernels` 121:35, 22.1 s and 22.3 s against the 22 s limit; baseline 7 s); the whole crate after run 3 has no missed mutant except the equivalent `Prop::eval` one, which `-F kernels` does not cover.
