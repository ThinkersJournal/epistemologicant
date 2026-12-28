//! Belief revision over finite ranked belief bases.
//!
//! A [`Base`] holds formulas under caller-chosen ids, each with a `u32` rank: when items conflict, the
//! one with the higher rank is kept (the same convention as `epistemologicant-defeat`). What *follows* from a base is the caller's choice: implement [`Logic`].
//! [`PropLogic`] is a small propositional reference logic (truth table, at most 16 atoms) for tests and examples.
//!
//! Each operation returns a [`Verdict`]: the new base in `.value`, and in `.reasons` a list of [`Reason`]s, each with a
//! `rule` name and a `note` in words. [`expand`] gives one reason, for the item it added; [`contract`] (and so [`revise`])
//! gives one for every item of the base it was given, kept or dropped, except when it changes nothing (the formula does
//! not follow from the base, or is true whatever the base says), which gives a single reason saying so.
//! [`expand`] adds; [`contract`] is **kernel contraction** (remove the lowest-ranked item of each minimal
//! subset that entails the formula, then give back whatever was not needed); [`revise`] is the **Levi
//! identity** (contract by the negation, then expand): to take in A, first give up whatever would let you conclude
//! not-A, then add A.
//!
//! A [`State`] keeps a log of asserted items instead of one base; [`State::held_with`] turns the log into a base under a
//! [`Policy`]: `Replay` (later input wins whatever the ranks) or `RankFirst` (highest rank first; equal ranks: the
//! later assertion first, unlike the smaller-id tie rule of [`contract`]).
//!
//! # Honest limits
//! The postulates and definitions come from the Stanford Encyclopedia entry "Logic of Belief Revision" (Hansson).
//! Alchourrón, Gärdenfors and Makinson (1985) was read in the original (pp. 511-530) and kernel contraction through two
//! later papers; Hansson (1994) was **not read**. The Recovery postulate (contract by A, add A back, and you get
//! everything you started with) does not hold for bases, and this crate does not claim it: contracting `{p, q}` by
//! `p ∨ q` removes both, so adding `p ∨ q` back does not bring `p` back (see [`contract`]). Kernels are enumerated
//! exhaustively: more than 16 items are refused. Equal ranks are a tie: removal then follows the smaller id and the verdict says so.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod state;
pub use state::{Policy, State};
use std::collections::BTreeMap;
use std::fmt::Debug;

pub use epistemologicant_core::{EpError, Reason, Verdict};

/// The most items a base may hold when kernels are enumerated.
pub const MAX_ITEMS: usize = 16;

/// What follows from a set of formulas: the caller's logic.
pub trait Logic<F> {
    /// Whether `f` follows from `base`.
    fn entails(&self, base: &[F], f: &F) -> bool;
    /// The negation of `f`.
    fn negate(&self, f: &F) -> F;
}

/// A finite belief base: formulas under ids, each with a rank.
#[derive(Debug, Clone, PartialEq)]
pub struct Base<I: Ord + Clone + Debug, F: Clone> {
    items: BTreeMap<I, (F, u32)>,
}

impl<I: Ord + Clone + Debug, F: Clone> Default for Base<I, F> {
    fn default() -> Self {
        Self {
            items: BTreeMap::new(),
        }
    }
}

impl<I: Ord + Clone + Debug, F: Clone> Base<I, F> {
    /// An empty base.
    /// ```
    /// use epistemologicant_revision::*;
    ///
    /// let b: Base<&str, Prop> = Base::new();
    /// assert!(b.is_empty());
    /// assert_eq!(b.len(), 0);
    /// ```
    pub fn new() -> Self {
        Self::default()
    }
    /// Number of items.
    pub fn len(&self) -> usize {
        self.items.len()
    }
    /// Whether the base holds nothing.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    /// Whether `id` is held.
    /// ```
    /// use epistemologicant_revision::*;
    ///
    /// let mut b = Base::new();
    /// b.insert("p", Prop::atom("p"), 1)?;
    /// assert!(b.contains(&"p"));
    /// assert!(!b.contains(&"q"));
    /// # Ok::<(), EpError>(())
    /// ```
    pub fn contains(&self, id: &I) -> bool {
        self.items.contains_key(id)
    }
    /// The formula and rank held under `id`.
    pub fn get(&self, id: &I) -> Option<(&F, u32)> {
        self.items.get(id).map(|(f, r)| (f, *r))
    }
    /// The ids held, in order.
    pub fn ids(&self) -> Vec<I> {
        self.items.keys().cloned().collect()
    }
    /// Add an item. Errors if `id` is already held.
    /// ```
    /// use epistemologicant_revision::*;
    ///
    /// let mut b = Base::new();
    /// b.insert("p", Prop::atom("p"), 1)?;
    /// assert_eq!(b.len(), 1);
    /// assert!(b.insert("p", Prop::atom("q"), 2).is_err()); // id already held
    /// # Ok::<(), EpError>(())
    /// ```
    pub fn insert(&mut self, id: I, formula: F, rank: u32) -> Result<(), EpError> {
        if self.items.contains_key(&id) {
            return Err(EpError::DuplicateItem(format!("{id:?}")));
        }
        self.items.insert(id, (formula, rank));
        Ok(())
    }
    fn formulas_of(&self, ids: &[I]) -> Vec<F> {
        ids.iter().map(|i| self.items[i].0.clone()).collect()
    }
}

/// Add `formula` under `id` (expansion). No consistency is checked.
/// ```
/// use epistemologicant_revision::*;
///
/// let base: Base<&str, Prop> = Base::new();
/// let v = expand(&base, "p", Prop::atom("p"), 1)?;
/// assert!(v.value.contains(&"p"));
/// assert_eq!(v.reasons[0].rule, "revision.expand");
/// # Ok::<(), EpError>(())
/// ```
pub fn expand<I: Ord + Clone + Debug, F: Clone + Debug>(
    base: &Base<I, F>,
    id: I,
    formula: F,
    rank: u32,
) -> Result<Verdict<Base<I, F>>, EpError> {
    let mut b = base.clone();
    let text = format!("{id:?} added at rank {rank}: {formula:?}");
    b.insert(id, formula, rank)?;
    Ok(Verdict::new(b).because(Reason::new("revision.expand", text)))
}

fn check_size<I: Ord + Clone + Debug, F: Clone>(base: &Base<I, F>) -> Result<(), EpError> {
    if base.len() > MAX_ITEMS {
        return Err(EpError::BadParam(format!(
            "{} items; kernels are enumerated exhaustively, at most {MAX_ITEMS}",
            base.len()
        )));
    }
    Ok(())
}

/// Minimal subsets of the base (as sorted id lists) that entail `f`, in a fixed order (by size, then by ids).
pub fn kernels<I: Ord + Clone + Debug, F: Clone, L: Logic<F>>(
    logic: &L,
    base: &Base<I, F>,
    f: &F,
) -> Result<Vec<Vec<I>>, EpError> {
    check_size(base)?;
    let ids = base.ids();
    let n = ids.len();
    let mut masks: Vec<u32> = (1u32..(1u32 << n)).collect();
    masks.sort_by_key(|m| {
        (
            m.count_ones(),
            (0..n).filter(|i| m >> i & 1 == 1).collect::<Vec<_>>(),
        )
    });
    let mut found: Vec<u32> = Vec::new();
    for m in masks {
        if found.iter().any(|k| k & m == *k) {
            continue; // a superset of a kernel is not minimal
        }
        let subset: Vec<I> = (0..n)
            .filter(|i| m >> i & 1 == 1)
            .map(|i| ids[i].clone())
            .collect();
        if logic.entails(&base.formulas_of(&subset), f) {
            found.push(m);
        }
    }
    Ok(found
        .into_iter()
        .map(|m| {
            (0..n)
                .filter(|i| m >> i & 1 == 1)
                .map(|i| ids[i].clone())
                .collect()
        })
        .collect())
}

/// Kernel contraction: stop `f` following from the base by removing the lowest-ranked item of each kernel.
///
/// Recovery does not hold: contracting `{p, q}` by `p or q` removes both items (each is a kernel by itself), so adding
/// `p or q` back does not bring `p` back.
/// ```
/// use epistemologicant_revision::*;
///
/// let mut base: Base<&str, Prop> = Base::new();
/// base.insert("p", Prop::atom("p"), 1)?;
/// base.insert("q", Prop::atom("q"), 1)?;
/// let p_or_q = Prop::atom("p").or(Prop::atom("q"));
/// let contracted = contract(&PropLogic, &base, &p_or_q)?;
/// assert!(contracted.value.ids().is_empty());
/// let back = expand(&contracted.value, "pq", p_or_q, 1)?.value;
/// let formulas: Vec<Prop> = back.ids().iter().map(|i| back.get(i).unwrap().0.clone()).collect();
/// assert!(!PropLogic.entails(&formulas, &Prop::atom("p")));
/// # Ok::<(), EpError>(())
/// ```
/// Items removed that were not needed are given back. If `f` does not follow, the base is returned unchanged.
pub fn contract<I: Ord + Clone + Debug, F: Clone + Debug, L: Logic<F>>(
    logic: &L,
    base: &Base<I, F>,
    f: &F,
) -> Result<Verdict<Base<I, F>>, EpError> {
    check_size(base)?;
    let all = base.formulas_of(&base.ids());
    if !logic.entails(&all, f) {
        return Ok(Verdict::new(base.clone()).because(Reason::new(
            "revision.contract.vacuous",
            format!("{f:?} does not follow from the base; nothing removed"),
        )));
    }
    if logic.entails(&[], f) {
        return Ok(Verdict::new(base.clone()).because(Reason::new(
            "revision.contract.tautology",
            format!("{f:?} follows from nothing at all; it cannot be contracted, base unchanged"),
        )));
    }
    let ks = kernels(logic, base, f)?;
    let mut removed: Vec<I> = Vec::new();
    let mut notes: Vec<(I, String)> = Vec::new();
    for k in &ks {
        if k.iter().any(|i| removed.contains(i)) {
            continue;
        }
        let lowest = k
            .iter()
            .map(|i| base.items[i].1)
            .min()
            .expect("a kernel is not empty");
        let tied: Vec<&I> = k.iter().filter(|i| base.items[*i].1 == lowest).collect();
        let pick = tied[0].clone(); // smallest id: k is in id order
        let tie = if tied.len() > 1 {
            format!("; TIE at rank {lowest} among {tied:?}, took the smallest id")
        } else {
            String::new()
        };
        notes.push((
            pick.clone(),
            format!("lowest rank {lowest} in kernel {k:?}{tie}"),
        ));
        removed.push(pick);
    }
    // Give back what was not needed, highest rank first.
    let mut order = removed.clone();
    order.sort_by(|a, b| base.items[b].1.cmp(&base.items[a].1).then(a.cmp(b)));
    let mut kept_back: Vec<I> = Vec::new();
    for x in order {
        let trial: Vec<I> = base
            .ids()
            .into_iter()
            .filter(|i| !removed.contains(i) || kept_back.contains(i) || *i == x)
            .collect();
        // `trial` is what is present if `x` is given back.
        if !logic.entails(&base.formulas_of(&trial), f) {
            kept_back.push(x);
        }
    }
    let mut out = Base::new();
    let mut v_reasons: Vec<Reason> = Vec::new();
    for id in base.ids() {
        let (formula, rank) = base.items[&id].clone();
        if removed.contains(&id) && !kept_back.contains(&id) {
            let why = notes
                .iter()
                .find(|(i, _)| *i == id)
                .map(|(_, t)| t.clone())
                .unwrap_or_default();
            v_reasons.push(Reason::new(
                "revision.dropped",
                format!("{id:?} dropped: {why}"),
            ));
        } else {
            let tail = if kept_back.contains(&id) {
                " (chosen for removal, but not needed, so kept)"
            } else {
                ""
            };
            v_reasons.push(Reason::new("revision.kept", format!("{id:?} kept{tail}")));
            out.items.insert(id, (formula, rank));
        }
    }
    let mut v = Verdict::new(out);
    for r in v_reasons {
        v = v.because(r);
    }
    Ok(v)
}

/// Revision by the Levi identity: contract by the negation of `formula`, then add it under `id` at `rank`.
/// Refuses a `formula` whose negation follows from nothing (a contradiction), and an `id` already held.
/// ```
/// use epistemologicant_revision::*;
///
/// let (p, q) = (Prop::atom("p"), Prop::atom("q"));
/// let mut base = Base::new();
/// base.insert("p", p.clone(), 2)?;
/// base.insert("p->q", p.imp(q.clone()), 1)?;
/// // Learning "not q" forces out the weaker of the two items that entail q.
/// let v = revise(&PropLogic, &base, "not-q", q.not(), 3)?;
/// assert_eq!(v.value.ids(), vec!["not-q", "p"]);
/// assert!(!v.value.contains(&"p->q"));
/// # Ok::<(), EpError>(())
/// ```
pub fn revise<I: Ord + Clone + Debug, F: Clone + Debug, L: Logic<F>>(
    logic: &L,
    base: &Base<I, F>,
    id: I,
    formula: F,
    rank: u32,
) -> Result<Verdict<Base<I, F>>, EpError> {
    if base.contains(&id) {
        return Err(EpError::DuplicateItem(format!("{id:?}")));
    }
    let neg = logic.negate(&formula);
    if logic.entails(&[], &neg) {
        return Err(EpError::BadParam(format!(
            "{formula:?} contradicts itself, so revision cannot add it"
        )));
    }
    let c = contract(logic, base, &neg)?;
    let e = expand(&c.value, id, formula, rank)?;
    let mut v = Verdict::new(e.value);
    for r in c.reasons.into_iter().chain(e.reasons) {
        v = v.because(r);
    }
    Ok(v)
}

/// A propositional formula over named atoms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Prop {
    /// An atom.
    Atom(String),
    /// Negation.
    Not(Box<Prop>),
    /// Conjunction.
    And(Box<Prop>, Box<Prop>),
    /// Disjunction.
    Or(Box<Prop>, Box<Prop>),
    /// Material implication.
    Imp(Box<Prop>, Box<Prop>),
}

impl Prop {
    /// An atom named `s`.
    /// ```
    /// use epistemologicant_revision::*;
    ///
    /// assert_eq!(Prop::atom("p"), Prop::Atom("p".to_string()));
    /// ```
    pub fn atom(s: &str) -> Prop {
        Prop::Atom(s.to_string())
    }
    /// `!self`.
    /// ```
    /// use epistemologicant_revision::*;
    ///
    /// let p = Prop::atom("p");
    /// assert_eq!(p.clone().not(), Prop::Not(Box::new(p)));
    /// ```
    #[allow(clippy::should_implement_trait)]
    pub fn not(self) -> Prop {
        Prop::Not(Box::new(self))
    }
    /// `self && o`.
    /// ```
    /// use epistemologicant_revision::*;
    ///
    /// let (p, q) = (Prop::atom("p"), Prop::atom("q"));
    /// assert!(PropLogic.entails(&[p.clone().and(q.clone())], &q));
    /// assert!(!PropLogic.entails(&[p.clone()], &p.and(q)));
    /// ```
    pub fn and(self, o: Prop) -> Prop {
        Prop::And(Box::new(self), Box::new(o))
    }
    /// `self || o`.
    /// ```
    /// use epistemologicant_revision::*;
    ///
    /// let (p, q) = (Prop::atom("p"), Prop::atom("q"));
    /// assert!(PropLogic.entails(&[p.clone()], &p.clone().or(q.clone())));
    /// assert!(!PropLogic.entails(&[p.or(q.clone())], &q));
    /// ```
    pub fn or(self, o: Prop) -> Prop {
        Prop::Or(Box::new(self), Box::new(o))
    }
    /// `self -> o`.
    /// ```
    /// use epistemologicant_revision::*;
    ///
    /// let (p, q) = (Prop::atom("p"), Prop::atom("q"));
    /// // Modus ponens: p and p -> q entail q.
    /// assert!(PropLogic.entails(&[p.clone(), p.imp(q.clone())], &q));
    /// ```
    pub fn imp(self, o: Prop) -> Prop {
        Prop::Imp(Box::new(self), Box::new(o))
    }
    fn atoms(&self, out: &mut Vec<String>) {
        match self {
            Prop::Atom(a) => {
                if !out.contains(a) {
                    out.push(a.clone());
                }
            }
            Prop::Not(a) => a.atoms(out),
            Prop::And(a, b) | Prop::Or(a, b) | Prop::Imp(a, b) => {
                a.atoms(out);
                b.atoms(out);
            }
        }
    }
    fn eval(&self, atoms: &[String], bits: u32) -> bool {
        match self {
            Prop::Atom(a) => {
                let i = atoms.iter().position(|x| x == a).expect("atom collected");
                bits >> i & 1 == 1
            }
            Prop::Not(a) => !a.eval(atoms, bits),
            Prop::And(a, b) => a.eval(atoms, bits) && b.eval(atoms, bits),
            Prop::Or(a, b) => a.eval(atoms, bits) || b.eval(atoms, bits),
            Prop::Imp(a, b) => !a.eval(atoms, bits) || b.eval(atoms, bits),
        }
    }
}

/// The most atoms [`PropLogic`] will enumerate. [`Logic::entails`] cannot return an error, so an input
/// past this limit panics; check with [`PropLogic::check`] first.
pub const MAX_ATOMS: usize = 16;

/// Propositional logic by truth table: the reference [`Logic`].
#[derive(Debug, Clone, Copy, Default)]
pub struct PropLogic;

impl PropLogic {
    /// Refuse a base and formula that together use more than [`MAX_ATOMS`] atoms.
    pub fn check<I: Ord + Clone + Debug>(
        &self,
        base: &Base<I, Prop>,
        f: &Prop,
    ) -> Result<(), EpError> {
        let mut atoms = Vec::new();
        for id in base.ids() {
            base.items[&id].0.atoms(&mut atoms);
        }
        f.atoms(&mut atoms);
        if atoms.len() > MAX_ATOMS {
            return Err(EpError::BadParam(format!(
                "{} atoms; truth tables are limited to {MAX_ATOMS}",
                atoms.len()
            )));
        }
        Ok(())
    }
}

impl Logic<Prop> for PropLogic {
    fn entails(&self, base: &[Prop], f: &Prop) -> bool {
        let mut atoms = Vec::new();
        for b in base {
            b.atoms(&mut atoms);
        }
        f.atoms(&mut atoms);
        assert!(
            atoms.len() <= MAX_ATOMS,
            "more than {MAX_ATOMS} atoms; call PropLogic::check first"
        );
        (0..(1u32 << atoms.len()))
            .all(|bits| !base.iter().all(|b| b.eval(&atoms, bits)) || f.eval(&atoms, bits))
    }
    fn negate(&self, f: &Prop) -> Prop {
        f.clone().not()
    }
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
