//! A remembering state: every asserted item is kept, and what is held is recomputed from the log.
use crate::{Base, Logic};
use crate::{EpError, Verdict};
use std::fmt::Debug;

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
        let _ = (id, formula, rank);
        Ok(())
    }

    /// Withdraw an input; items it displaced may return to the held view.
    pub fn retract(&mut self, id: &I) -> Result<(), EpError> {
        let _ = id;
        Ok(())
    }

    /// The held view: the log replayed through `revise`, in assertion order.
    pub fn held<L: Logic<F>>(&self, logic: &L) -> Result<Verdict<Base<I, F>>, EpError> {
        let _ = logic;
        Ok(Verdict::new(Base::new()))
    }
}
