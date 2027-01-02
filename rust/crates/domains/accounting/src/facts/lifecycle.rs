//! A decision's lifecycle: draft, reviewed, recognised, submitted, confirmed. Each version is kept, and hearing that an
//! event was delivered never moves a posting's status on.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Draft,
    Reviewed,
    Recognised,
    Submitted,
    Confirmed,
}

#[derive(Default)]
pub struct History(pub Vec<Stage>);

impl History {
    /// Move one stage on. Only the ledger's receipt confirms; a delivery notice cannot.
    pub fn advance(&mut self, to: Stage, from_ledger_receipt: bool) -> Result<(), String> {
        let current = self.0.last().copied();
        let next_expected = match current {
            None => Stage::Draft,
            Some(Stage::Draft) => Stage::Reviewed,
            Some(Stage::Reviewed) => Stage::Recognised,
            Some(Stage::Recognised) => Stage::Submitted,
            Some(Stage::Submitted) => Stage::Confirmed,
            Some(Stage::Confirmed) => return Err("A confirmed decision does not move on.".into()),
        };
        if to != next_expected {
            return Err(format!("{to:?} cannot follow {current:?}."));
        }
        if to == Stage::Confirmed && !from_ledger_receipt {
            return Err("Only the ledger's receipt confirms a posting.".into());
        }
        self.0.push(to);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_delivery_notice_does_not_confirm() {
        let mut history = History::default();
        for stage in [
            Stage::Draft,
            Stage::Reviewed,
            Stage::Recognised,
            Stage::Submitted,
        ] {
            history.advance(stage, false).unwrap();
        }
        assert!(history.advance(Stage::Confirmed, false).is_err());
        history.advance(Stage::Confirmed, true).unwrap();
        assert_eq!(history.0.len(), 5);
        assert!(History::default().advance(Stage::Reviewed, false).is_err());
    }
}
