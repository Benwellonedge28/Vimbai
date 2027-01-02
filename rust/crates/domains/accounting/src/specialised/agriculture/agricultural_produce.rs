//! Agricultural produce: the approved harvest cutoff and measurement, with the accepted quantities handed to Inventory.
//! Handing over does not recognise the same yield again.

use std::collections::BTreeSet;

use vimbai_common::Money;

#[derive(Default)]
pub struct Harvests(BTreeSet<String>);

impl Harvests {
    /// Recognise a harvest once; the inventory handoff of the same harvest recognises nothing.
    pub fn recognise(&mut self, harvest: &str, measured: &Money) -> Option<Money> {
        self.0.insert(harvest.to_owned()).then(|| measured.clone())
    }

    pub fn hand_to_inventory(&self, harvest: &str) -> Result<(), String> {
        if self.0.contains(harvest) {
            Ok(())
        } else {
            Err(format!(
                "{harvest} has not been recognised, so there is nothing to hand over."
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_harvest_is_recognised_once() {
        let mut harvests = Harvests::default();
        assert!(harvests
            .recognise("h1", &Money::parse("400").unwrap())
            .is_some());
        assert!(harvests.hand_to_inventory("h1").is_ok());
        assert!(harvests
            .recognise("h1", &Money::parse("400").unwrap())
            .is_none());
        assert!(harvests.hand_to_inventory("h2").is_err());
    }
}
