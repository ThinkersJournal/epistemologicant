//! A remembering state: every asserted item is kept, and what is held is recomputed from the log.
use crate::{Base, Logic, Reason, expand, revise};
use crate::{EpError, Verdict};
use std::fmt::Debug;

/// How the log is turned into the held view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    /// The log replayed through `revise`, in assertion order: a later clashing input wins, whatever the ranks.
    Replay,
    /// The whole log at once, highest rank first (equal ranks: the later assertion first); an item is kept
    /// only if it does not clash with what is already kept.
    RankFirst,
}

/// The log of asserted items, in assertion order. `held` is a view, never stored.
///
/// Terms used here. The *log* is every item ever asserted and not retracted, held or not. An item is *held* if it is
/// in the base the chosen [`Policy`] builds from the log, and *dormant* if it is in the log but not held. Two items
/// *clash* when the logic says one entails the negation of the other (taken together with the other kept items); a
/// clash is settled by dropping one of them, and the one dropped is *displaced* by the one kept. `Verdict` and
/// `Reason` are re-exported from `epistemologicant-core`: a `Verdict` has `.value` and `.reasons`, a `Reason` has a
/// `rule` name and a `note`.
///
/// # Example
/// ```
/// use epistemologicant_revision::*;
/// let mut s: State<&str, Prop> = State::new();
/// s.assert("p", Prop::atom("p"), 5).unwrap();
/// s.assert("not-p", Prop::atom("p").not(), 2).unwrap(); // a later input at a lower rank
/// // the replay lets the later input win; RankFirst keeps the higher rank
/// assert_eq!(s.held(&PropLogic).unwrap().value.ids(), vec!["not-p"]);
/// let v = s.held_with(&PropLogic, Policy::RankFirst).unwrap();
/// assert_eq!(v.value.ids(), vec!["p"]);
/// assert_eq!(s.dormant_with(&PropLogic, Policy::RankFirst).unwrap()[0].0, "not-p");
/// s.retract(&"p").unwrap(); // withdrawing the displacer brings the other back
/// assert_eq!(s.held_with(&PropLogic, Policy::RankFirst).unwrap().value.ids(), vec!["not-p"]);
/// ```
#[derive(Debug, Clone)]
pub struct State<I: Ord + Clone + Debug, F: Clone> {
    log: Vec<(I, F, u32)>,
}

impl<I: Ord + Clone + Debug, F: Clone + Debug> Default for State<I, F> {
    fn default() -> Self {
        Self::new()
    }
}

impl<I: Ord + Clone + Debug, F: Clone + Debug> State<I, F> {
    /// An empty state.
    pub fn new() -> Self {
        State { log: Vec::new() }
    }

    /// Every asserted item, in assertion order, held or not. Never fails.
    /// ```
    /// use epistemologicant_revision::*;
    /// let mut s: State<&str, Prop> = State::new();
    /// s.assert("p", Prop::atom("p"), 5).unwrap();
    /// s.assert("q", Prop::atom("q"), 1).unwrap();
    /// let ids: Vec<&str> = s.items().iter().map(|(id, _, _)| **id).collect();
    /// assert_eq!(ids, vec!["p", "q"]);
    /// ```
    pub fn items(&self) -> Vec<(&I, &F, u32)> {
        self.log.iter().map(|(i, f, r)| (i, f, *r)).collect()
    }

    /// Add an input. Errors: `EpError::DuplicateItem` if the id is already in the log (the log is left unchanged).
    /// The formula is not checked here; a self-contradicting one is refused when a held view is asked for.
    pub fn assert(&mut self, id: I, formula: F, rank: u32) -> Result<(), EpError> {
        if self.log.iter().any(|(i, _, _)| *i == id) {
            return Err(EpError::DuplicateItem(format!("{id:?}")));
        }
        self.log.push((id, formula, rank));
        Ok(())
    }

    /// Withdraw an input; items it displaced may return to the held view. Errors: `EpError::UnknownItem` if the id is
    /// not in the log (including one already retracted).
    /// ```
    /// use epistemologicant_revision::*;
    /// let mut s: State<&str, Prop> = State::new();
    /// s.assert("p", Prop::atom("p"), 5).unwrap();
    /// s.retract(&"p").unwrap();
    /// assert!(s.items().is_empty());
    /// assert!(matches!(s.retract(&"p"), Err(EpError::UnknownItem(_))));
    /// ```
    pub fn retract(&mut self, id: &I) -> Result<(), EpError> {
        match self.log.iter().position(|(i, _, _)| i == id) {
            Some(at) => {
                self.log.remove(at);
                Ok(())
            }
            None => Err(EpError::UnknownItem(format!("{id:?}"))),
        }
    }

    /// The held view: the log replayed through `revise`, in assertion order. Same as `held_with(.., Policy::Replay)`.
    /// Errors: `EpError::BadParam` if an input contradicts itself, or if the base being revised holds more than 16 items
    /// (both from `revise`); `PropLogic` panics past 16 atoms, so check with `PropLogic::check` first.
    /// ```
    /// use epistemologicant_revision::*;
    /// let mut s: State<&str, Prop> = State::new();
    /// s.assert("p", Prop::atom("p"), 1).unwrap();
    /// s.assert("q", Prop::atom("q"), 1).unwrap();
    /// let v = s.held(&PropLogic).unwrap();
    /// assert_eq!(v.value.ids(), vec!["p", "q"]);
    /// assert!(s.dormant(&PropLogic).unwrap().is_empty()); // nothing clashes, so nothing is dormant
    /// ```
    pub fn held<L: Logic<F>>(&self, logic: &L) -> Result<Verdict<Base<I, F>>, EpError> {
        let mut held = Base::new();
        let mut reasons = Vec::new();
        for (id, f, r) in &self.log {
            let v = revise(logic, &held, id.clone(), f.clone(), *r)?;
            held = v.value;
            reasons.extend(v.reasons);
        }
        let mut out = Verdict::new(held);
        for r in reasons {
            out = out.because(r);
        }
        Ok(out)
    }

    /// The held view under `policy`. Errors: `EpError::BadParam` if a logged formula contradicts itself or if the log
    /// holds more than 16 items (`RankFirst` checks the whole log, so 17 logged items are refused even if few clash).
    pub fn held_with<L: Logic<F>>(
        &self,
        logic: &L,
        policy: Policy,
    ) -> Result<Verdict<Base<I, F>>, EpError> {
        match policy {
            Policy::Replay => self.held(logic),
            Policy::RankFirst => self.held_rank_first(logic),
        }
    }

    fn held_rank_first<L: Logic<F>>(&self, logic: &L) -> Result<Verdict<Base<I, F>>, EpError> {
        let mut all = Base::new();
        for (i, f, r) in &self.log {
            all.insert(i.clone(), f.clone(), *r)?;
        }
        crate::check_size(&all)?;
        let mut order: Vec<usize> = (0..self.log.len()).collect();
        // highest rank first; equal ranks: the later assertion first
        order.sort_by(|&a, &b| self.log[b].2.cmp(&self.log[a].2).then(b.cmp(&a)));
        let mut held: Base<I, F> = Base::new();
        let mut reasons = Vec::new();
        for ix in order {
            let (id, f, r) = &self.log[ix];
            let neg = logic.negate(f);
            if logic.entails(&[], &neg) {
                return Err(EpError::BadParam(format!(
                    "{f:?} contradicts itself, so revision cannot add it"
                )));
            }
            let kept: Vec<F> = held
                .ids()
                .iter()
                .map(|k| held.get(k).expect("listed id").0.clone())
                .collect();
            if logic.entails(&kept, &neg) {
                reasons.push(Reason::new(
                    "revision.dropped",
                    format!(
                        "{id:?} dropped: it clashes with the kept items {:?}, which rank at least as high",
                        held.ids()
                    ),
                ));
            } else {
                held = expand(&held, id.clone(), f.clone(), *r)?.value;
                reasons.push(Reason::new(
                    "revision.policy.kept",
                    format!("{id:?} kept at rank {r}"),
                ));
            }
        }
        let mut out = Verdict::new(held);
        for r in reasons {
            out = out.because(r);
        }
        Ok(out)
    }

    /// Items in the log that are not held under `policy`, each with the note of the reason it was dropped (an empty
    /// string if no drop note names the item). Same errors as `held_with`.
    ///
    /// The held view's own reasons are on the `Verdict` from `held_with`: a rule name and a note for each item.
    /// ```
    /// use epistemologicant_revision::*;
    /// let mut s: State<&str, Prop> = State::new();
    /// s.assert("p", Prop::atom("p"), 5).unwrap();
    /// s.assert("not-p", Prop::atom("p").not(), 2).unwrap();
    /// let v = s.held_with(&PropLogic, Policy::RankFirst).unwrap();
    /// let rules: Vec<&str> = v.reasons.iter().map(|r| &*r.rule).collect();
    /// assert!(rules.contains(&"revision.dropped") && rules.contains(&"revision.policy.kept"));
    /// let dormant = s.dormant_with(&PropLogic, Policy::RankFirst).unwrap();
    /// assert_eq!(dormant[0].0, "not-p");
    /// assert!(dormant[0].1.starts_with("\"not-p\" dropped"));
    /// ```
    pub fn dormant_with<L: Logic<F>>(
        &self,
        logic: &L,
        policy: Policy,
    ) -> Result<Vec<(I, String)>, EpError> {
        let held = self.held_with(logic, policy)?;
        self.dormant_from(&held)
    }

    /// Items in the log that are not held, each with the note of the reason it was dropped (an empty string if no drop
    /// note names the item). Same errors as `held`.
    pub fn dormant<L: Logic<F>>(&self, logic: &L) -> Result<Vec<(I, String)>, EpError> {
        let held = self.held(logic)?;
        self.dormant_from(&held)
    }

    fn dormant_from(&self, held: &Verdict<Base<I, F>>) -> Result<Vec<(I, String)>, EpError> {
        let mut out = Vec::new();
        for (id, _, _) in &self.log {
            if held.value.contains(id) {
                continue;
            }
            let prefix = format!("{id:?} dropped");
            let note = held
                .reasons
                .iter()
                .find(|r| r.rule == "revision.dropped" && r.note.starts_with(&prefix))
                .map(|r| r.note.to_string())
                .unwrap_or_default();
            out.push((id.clone(), note));
        }
        Ok(out)
    }
}
