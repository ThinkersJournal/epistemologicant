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

    /// Every asserted item, in assertion order, held or not.
    pub fn items(&self) -> Vec<(&I, &F, u32)> {
        self.log.iter().map(|(i, f, r)| (i, f, *r)).collect()
    }

    /// Add an input. Refused if the id is already in the log.
    pub fn assert(&mut self, id: I, formula: F, rank: u32) -> Result<(), EpError> {
        if self.log.iter().any(|(i, _, _)| *i == id) {
            return Err(EpError::DuplicateItem(format!("{id:?}")));
        }
        self.log.push((id, formula, rank));
        Ok(())
    }

    /// Withdraw an input; items it displaced may return to the held view.
    pub fn retract(&mut self, id: &I) -> Result<(), EpError> {
        match self.log.iter().position(|(i, _, _)| i == id) {
            Some(at) => {
                self.log.remove(at);
                Ok(())
            }
            None => Err(EpError::UnknownItem(format!("{id:?}"))),
        }
    }

    /// The held view: the log replayed through `revise`, in assertion order.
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

    /// The held view under `policy`.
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

    /// Items in the log that are not held under `policy`, each with the note of the reason it was dropped.
    pub fn dormant_with<L: Logic<F>>(
        &self,
        logic: &L,
        policy: Policy,
    ) -> Result<Vec<(I, String)>, EpError> {
        let held = self.held_with(logic, policy)?;
        self.dormant_from(&held)
    }

    /// Items in the log that are not held, each with the note of the reason it was dropped.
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
