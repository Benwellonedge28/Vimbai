//! Pending work: the evidence still needed and the original operation, kept until they arrive. A value that has not
//! arrived is missing, not zero.

use std::collections::BTreeMap;

pub struct Pending {
    pub operation: String,
    pub values: BTreeMap<String, Option<String>>,
}

impl Pending {
    pub fn missing(&self) -> Vec<&str> {
        self.values
            .iter()
            .filter(|(_, value)| value.is_none())
            .map(|(name, _)| name.as_str())
            .collect()
    }

    pub fn supply(&mut self, name: &str, value: &str) {
        if let Some(slot) = self.values.get_mut(name) {
            *slot = Some(value.to_owned());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_absent_value_stays_missing() {
        let mut pending = Pending {
            operation: "op-1".into(),
            values: BTreeMap::from([("rate".into(), None), ("quantity".into(), Some("2".into()))]),
        };
        assert_eq!(pending.missing(), vec!["rate"]);
        pending.supply("rate", "1.1");
        assert!(pending.missing().is_empty());
        assert_eq!(pending.operation, "op-1");
    }
}
