//! Data, not a claim. In this sample (7 formulas over two atoms, bases of up to two items, ranks 0-2, both
//! inputs at rank 3, this operator) the counts below are how many cases fail each check *as coded here*.
//! The checks encode the statements C1-C4 of Darwiche and Pearl (1997), p. 11 of the original, with `psi`
//! the base, `mu` the first input and `alpha` the second, and "equivalent" read as equal belief sets (the
//! conjunction of the base items). "None found in this sample" is not "holds", and a failing count is not
//! "the operator violates it": the base-as-state reading is this crate's, and the sample is small.
use epistemologicant_revision::*;

fn a() -> Prop {
    Prop::atom("a")
}
fn b() -> Prop {
    Prop::atom("b")
}

/// Inputs and base items are drawn from this pool over two atoms.
fn pool() -> Vec<Prop> {
    vec![
        a(),
        b(),
        a().not(),
        b().not(),
        a().and(b()),
        a().or(b()),
        a().imp(b()),
    ]
}

fn bases() -> Vec<Base<usize, Prop>> {
    let pool = pool();
    let mut out = vec![Base::new()];
    for (i, f) in pool.iter().enumerate() {
        for r in 0..3u32 {
            let mut x = Base::new();
            x.insert(0, f.clone(), r).unwrap();
            out.push(x);
            for g in pool.iter().skip(i + 1) {
                for s in 0..3u32 {
                    let mut y = Base::new();
                    y.insert(0, f.clone(), r).unwrap();
                    y.insert(1, g.clone(), s).unwrap();
                    out.push(y);
                }
            }
        }
    }
    out
}

fn conj(base: &Base<usize, Prop>) -> Prop {
    base.ids()
        .iter()
        .map(|i| base.get(i).unwrap().0.clone())
        .fold(a().or(a().not()), |x, y| x.and(y))
}

fn entails(base: &Base<usize, Prop>, f: &Prop) -> bool {
    PropLogic.entails(&[conj(base)], f)
}

fn same_beliefs(x: &Base<usize, Prop>, y: &Base<usize, Prop>) -> bool {
    entails(x, &conj(y)) && entails(y, &conj(x))
}

fn rev(base: &Base<usize, Prop>, input: &Prop, id: usize) -> Option<Base<usize, Prop>> {
    revise(&PropLogic, base, id, input.clone(), 3)
        .ok()
        .map(|v| v.value)
}

/// Count (checked, violated) for each of C1..C4.
fn measure() -> [(usize, usize); 4] {
    let mut c = [(0, 0); 4];
    let pool = pool();
    for base in bases() {
        for mu in &pool {
            for alpha in &pool {
                let (Some(once), Some(m)) = (rev(&base, alpha, 10), rev(&base, mu, 11)) else {
                    continue;
                };
                let Some(twice) = rev(&m, alpha, 12) else {
                    continue;
                };
                let (al_ent_mu, al_ent_nmu) = (
                    PropLogic.entails(std::slice::from_ref(alpha), mu),
                    PropLogic.entails(std::slice::from_ref(alpha), &mu.clone().not()),
                );
                if al_ent_mu {
                    c[0].0 += 1;
                    c[0].1 += usize::from(!same_beliefs(&twice, &once));
                }
                if al_ent_nmu {
                    c[1].0 += 1;
                    c[1].1 += usize::from(!same_beliefs(&twice, &once));
                }
                if entails(&once, mu) {
                    c[2].0 += 1;
                    c[2].1 += usize::from(!entails(&twice, mu));
                }
                if !entails(&once, &mu.clone().not()) {
                    c[3].0 += 1;
                    c[3].1 += usize::from(entails(&twice, &mu.clone().not()));
                }
            }
        }
    }
    c
}

#[test]
fn the_family_is_nonempty_for_every_condition() {
    let c = measure();
    for (i, (checked, _)) in c.iter().enumerate() {
        assert!(*checked > 0, "C{} was never applicable", i + 1);
    }
}

/// The recorded measurement over this family (7 formulas, bases of up to two items, ranks 0-2, inputs at rank 3,
/// belief sets compared). It pins the data so a change in `revise` shows; it is not a claim that C3 or C4 hold
/// in general, nor that C1 or C2 fail beyond this family.
#[test]
fn recorded_counts() {
    assert_eq!(measure(), [(3165, 33), (1688, 204), (5595, 0), (6716, 0)]);
}
