//! A mutation run (cargo-mutants, `Prop::eval`, `x == a` to `x != a` in the atom lookup) was missed by every
//! test: with two atoms the mutant only swaps which bit stands for which atom, and a swap applied to every
//! formula changes no entailment. With three atoms, the second and third atoms to appear share a bit, so this test puts three atoms in play in a fixed order of appearance.
use epistemologicant_revision::*;

#[test]
fn three_distinct_atoms_stay_independent() {
    let (a, b, c) = (Prop::atom("a"), Prop::atom("b"), Prop::atom("c"));
    let all = [a.clone(), b.clone(), c.clone()];
    for z in &all {
        for x in &all {
            for y in &all {
                if x == y || x == z || y == z {
                    continue;
                }
                // Atoms are numbered in order of appearance: z, then x, then y.
                let base = [z.clone().or(z.clone().not()), x.clone()];
                assert!(
                    !PropLogic.entails(&base, y),
                    "{x:?} must not entail {y:?} when {z:?} is also present"
                );
            }
        }
    }
    // control: with the same three atoms present, the premise does entail itself
    let base = [a.clone().or(a.clone().not()), b.clone()];
    assert!(PropLogic.entails(&base, &b.clone().or(c.clone().and(c.not()))));
}
