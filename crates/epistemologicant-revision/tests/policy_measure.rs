//! Data, not a claim, and no count here was predicted: the numbers were read from a first run and then pinned.
//! Same sample and the same checks as `state_measure.rs` (7 formulas over two atoms, bases of up to two items,
//! ranks 0-2, every input at rank 3, statements C1-C4 of Darwiche and Pearl (1997), p. 11 of the original, with
//! "equivalent" read as equal belief sets), but the belief set is `State::held_with(.., Policy::RankFirst)`: the
//! whole log at once, highest rank first, the later assertion first among equal ranks. Because the inputs have
//! the highest rank, this policy and the replay differ only where the base itself holds a clash. "None found in
//! this sample" is not "holds", and a failing count is not "the policy violates it": reading the log under this
//! policy as the epistemic state is this crate's choice, and the sample is small.
//! Why the totals differ: C1 and C2 depend only on the two inputs, so their totals are equal in all three measure files.
//! C3 and C4 are checked only where the belief set after one input has a property, so their totals depend on that belief set.
//! Here they are 5595 and 6716, the same totals as `iterated_measure.rs` (the operator on bases), and not the 5586 and 6740 of `state_measure.rs`, whose replay resolves a clash inside the starting base by recency (by design, stated there).
//! That `RankFirst` matches the operator's totals is read from the pinned files; it is not explained here.
use epistemologicant_revision::*;

fn a() -> Prop {
    Prop::atom("a")
}
fn b() -> Prop {
    Prop::atom("b")
}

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

/// Each base is a list of (formula, rank) items, asserted in order with ids 0 and 1.
fn bases() -> Vec<Vec<(Prop, u32)>> {
    let pool = pool();
    let mut out = vec![vec![]];
    for (i, f) in pool.iter().enumerate() {
        for r in 0..3u32 {
            out.push(vec![(f.clone(), r)]);
            for g in pool.iter().skip(i + 1) {
                for s in 0..3u32 {
                    out.push(vec![(f.clone(), r), (g.clone(), s)]);
                }
            }
        }
    }
    out
}

fn state_of(items: &[(Prop, u32)]) -> State<usize, Prop> {
    let mut s = State::new();
    for (i, (f, r)) in items.iter().enumerate() {
        s.assert(i, f.clone(), *r).unwrap();
    }
    s
}

fn conj(base: &Base<usize, Prop>) -> Prop {
    base.ids()
        .iter()
        .map(|i| base.get(i).unwrap().0.clone())
        .fold(a().or(a().not()), |x, y| x.and(y))
}

fn held(s: &State<usize, Prop>) -> Base<usize, Prop> {
    s.held_with(&PropLogic, Policy::RankFirst).unwrap().value
}

fn entails(base: &Base<usize, Prop>, f: &Prop) -> bool {
    PropLogic.entails(&[conj(base)], f)
}

fn same_beliefs(x: &Base<usize, Prop>, y: &Base<usize, Prop>) -> bool {
    entails(x, &conj(y)) && entails(y, &conj(x))
}

/// Count (checked, failed) for each of C1..C4.
fn measure() -> [(usize, usize); 4] {
    let mut c = [(0, 0); 4];
    let pool = pool();
    for items in bases() {
        let start = state_of(&items);
        for mu in &pool {
            for alpha in &pool {
                let mut s_once = start.clone();
                s_once.assert(10, alpha.clone(), 3).unwrap();
                let mut s_mu = start.clone();
                s_mu.assert(11, mu.clone(), 3).unwrap();
                let mut s_twice = s_mu.clone();
                s_twice.assert(12, alpha.clone(), 3).unwrap();
                let (once, twice) = (held(&s_once), held(&s_twice));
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
    for (i, (checked, _)) in measure().iter().enumerate() {
        assert!(*checked > 0, "C{} was never applicable", i + 1);
    }
}

/// The recorded measurement over this family, `State::held_with(.., RankFirst)` as the belief set. It pins the data so
/// a change in the policy shows; it is not a claim about any condition in general.
#[test]
fn recorded_counts() {
    assert_eq!(measure(), [(3165, 0), (1688, 0), (5595, 0), (6716, 0)]);
}
