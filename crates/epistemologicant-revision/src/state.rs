//! A remembering state: every asserted item is kept, and what is held is recomputed from the log.
use crate::{Base, Logic, revise};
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

    /// Items in the log that are not held, each with the note of the reason it was dropped.
    pub fn dormant<L: Logic<F>>(&self, logic: &L) -> Result<Vec<(I, String)>, EpError> {
        let held = self.held(logic)?;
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
