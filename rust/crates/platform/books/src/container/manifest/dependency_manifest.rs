//! Which components need which others, so a reader can tell before extracting whether it has what a component needs.

use serde_json::{json, Value};

use crate::errors::BookError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    pub component: String,
    pub needs: String,
}

impl Dependency {
    pub fn to_json(&self) -> Value {
        json!({"component": self.component, "needs": self.needs})
    }

    pub fn from_json(value: &Value) -> Result<Self, BookError> {
        let text = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| BookError::InvalidDescriptor(format!("A dependency has no {key}.")))
        };
        Ok(Dependency {
            component: text("component")?,
            needs: text("needs")?,
        })
    }
}

/// Needs that the container does not carry.
pub fn unmet<'a>(dependencies: &'a [Dependency], carried: &[&str]) -> Vec<&'a Dependency> {
    dependencies
        .iter()
        .filter(|dependency| !carried.contains(&dependency.needs.as_str()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unmet_need_is_found() {
        let needs = [Dependency {
            component: "payroll".into(),
            needs: "ledger".into(),
        }];
        assert!(unmet(&needs, &["ledger"]).is_empty());
        assert_eq!(unmet(&needs, &[]).len(), 1);
        assert_eq!(
            Dependency::from_json(&needs[0].to_json()).unwrap(),
            needs[0]
        );
    }
}
