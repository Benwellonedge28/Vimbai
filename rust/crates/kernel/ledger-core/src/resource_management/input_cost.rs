//! What reading an input costs, charged before it is decoded: its encoded bytes and its member count, measured separately.

use vimbai_common::validation::{WorkBudget, WorkCost};

use crate::foundation::errors::LedgerError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputCost {
    pub encoded_bytes: u64,
    pub members: u64,
}

impl InputCost {
    pub fn of_json(value: &serde_json::Value) -> Self {
        fn members(value: &serde_json::Value) -> u64 {
            match value {
                serde_json::Value::Array(all) => {
                    all.len() as u64 + all.iter().map(members).sum::<u64>()
                }
                serde_json::Value::Object(all) => {
                    all.len() as u64 + all.values().map(members).sum::<u64>()
                }
                _ => 0,
            }
        }
        Self {
            encoded_bytes: value.to_string().len() as u64,
            members: members(value),
        }
    }

    /// Charges the budget before decoding: one work unit per member and the encoded bytes held.
    pub fn charge(&self, budget: &mut WorkBudget) -> Result<(), LedgerError> {
        budget
            .charge_passing(WorkCost {
                work: self.members + 1,
                bytes: self.encoded_bytes,
            })
            .map_err(|_| LedgerError::BudgetExhausted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn two_inputs_with_the_same_members_and_different_lengths_are_measured_apart() {
        let short = InputCost::of_json(&json!({"a": "1", "b": "2"}));
        let long = InputCost::of_json(&json!({"a": "1111111111", "b": "2222222222"}));
        assert_eq!(short.members, long.members);
        assert!(short.encoded_bytes < long.encoded_bytes);
        let mut tight = WorkBudget::new(WorkCost {
            work: 100,
            bytes: short.encoded_bytes,
        });
        assert!(short.charge(&mut tight).is_ok());
        assert!(long.charge(&mut tight).is_err());
    }
}
