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

## What was added

`tests/mutation_kills.rs` in `-credence`, `-argument`, `-defeat` and `-evidence`: `len` and `is_empty`, ordinal levels at and past the end
of a scale, the skipped-unknown reason and its count, two attackers of one target in the stable extension, the "unattacked" versus
"defended" explanation, credulous acceptance of an argument in no extension, the `no-reasons` rule, and the dead-reason explanation
naming the live rebutter. Those mutants were missed, so there was no red state first; run 2 is the evidence they are now caught.

## The 9 remaining misses

Equivalent (no input can change any output):

- `-argument` 270:38, `|` to `^` in `defends`: the folded values are single distinct bits, and `|` and `^` agree on distinct bits.
- `-argument` 159:28, `>` to `==` and `>=` in `compile`: `compile` is only reached after the 20-argument limit, so the guard against 32-bit masks never sees more than 20.
- `-credence` 152:13, delete the `Unknown` arm of `to_level`: the fall-through arm returns the same `UnknownValue`.
- `-credence` 162:70, `b > 0` to `b >= 0`: the branch needs `hi * n == b` with `hi > lo >= 0`, so `b` is never 0 there.
- `-evidence` 354:33, guard `l == h` to `false`: a degenerate `Interval { lo: l, hi: l }` is turned back into `Point(l)` by `combine_independent`.

Argued, not proven, equivalent:

- `-defeat` 272:79 and 343:72, `>` to `>=` on rank: a live rebutter of equal rank would have to be unblocked by the reason it rebuts, which
  the same rule forbids; no case found. A proof or a counterexample is open.

Open (message text only, no test written):

- `-defeat` 371:55, `&&` to `||` in `why_open`: changes which open rebutter the explanation names, not any standing.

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
