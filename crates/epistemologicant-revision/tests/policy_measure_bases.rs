//! Why the C3 and C4 totals differ between the replay (`state_measure.rs`) and `RankFirst` (`policy_measure.rs`):
//! data from a first run, then pinned. Over the same sample, the number of (input, mu) cases where C3 and C4 apply
//! is read for both policies, and the starting bases where the two policies give different counts are checked.
//! All of them turned out to be two-item bases whose items clash with each other. In such a base the replay keeps
//! the later item whatever the ranks, and `RankFirst` keeps the higher-ranked one. That `RankFirst`'s totals equal
//! those of `iterated_measure.rs` is read from the pinned files and is not explained here.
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

type Items = Vec<(Prop, u32)>;

/// The same bases as `state_measure.rs`: none, one item, or two items, ranks 0-2.
fn bases() -> Vec<Items> {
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

fn entails(base: &Base<usize, Prop>, f: &Prop) -> bool {
    PropLogic.entails(&[conj(base)], f)
}

fn held(s: &State<usize, Prop>, p: Policy) -> Base<usize, Prop> {
    s.held_with(&PropLogic, p).unwrap().value
}

#[test]
fn the_bases_that_change_the_c3_and_c4_totals_are_clashing_pairs() {
    let pool = pool();
    let (mut tot_replay, mut tot_rank) = ([0usize; 2], [0usize; 2]);
    let mut differing: Vec<Items> = Vec::new();
    for items in bases() {
        let start = state_of(&items);
        let (mut cr, mut ck) = ([0usize; 2], [0usize; 2]);
        for alpha in &pool {
            let mut s = start.clone();
            s.assert(10, alpha.clone(), 3).unwrap();
            let (r, k) = (held(&s, Policy::Replay), held(&s, Policy::RankFirst));
            for mu in &pool {
                cr[0] += usize::from(entails(&r, mu));
                cr[1] += usize::from(!entails(&r, &mu.clone().not()));
                ck[0] += usize::from(entails(&k, mu));
                ck[1] += usize::from(!entails(&k, &mu.clone().not()));
            }
        }
        for j in 0..2 {
            tot_replay[j] += cr[j];
            tot_rank[j] += ck[j];
        }
        if cr != ck {
            differing.push(items);
        }
    }
    assert_eq!((tot_replay, tot_rank), ([5586, 6740], [5595, 6716]));
    assert_eq!(differing.len(), 24);
    for items in &differing {
        assert_eq!(items.len(), 2, "a differing base is a two-item base");
        let formulas: Vec<Prop> = items.iter().map(|(f, _)| f.clone()).collect();
        assert!(
            PropLogic.entails(&formulas, &a().and(a().not())),
            "the two items clash: {items:?}"
        );
    }
}
