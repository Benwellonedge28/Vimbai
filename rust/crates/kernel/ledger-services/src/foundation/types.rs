//! The service's figure: an exact amount, its currency and the scope it belongs to, held together so none is lost in transit.
//! Amounts are Common's `Money` and the kernel's `Figure`; there is no second decimal here.

use vimbai_common::Money;
use vimbai_ledger_core::foundation::types::Figure;

use crate::foundation::errors::ServiceError;
use crate::foundation::scope::ServiceScope;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopedAmount {
    pub figure: Figure,
    pub currency: String,
    pub scope: ServiceScope,
}

impl ScopedAmount {
    pub fn known(amount: Money, currency: &str, scope: ServiceScope) -> Self {
        Self {
            figure: Figure::Known(amount),
            currency: currency.to_owned(),
            scope,
        }
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "figure": self.figure.written(), "currency": self.currency,
            "tenant": self.scope.tenant, "book": self.scope.book.as_str(),
        })
    }

    pub fn from_json(value: &serde_json::Value) -> Result<Self, ServiceError> {
        let text = |key: &str| {
            value
                .get(key)
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
        };
        let figure = Figure::read(text("figure"))
            .ok_or_else(|| ServiceError::Refused(format!("{} is not a figure", text("figure"))))?;
        Ok(Self {
            figure,
            currency: text("currency").to_owned(),
            scope: ServiceScope::book(text("tenant"), text("book"))?,
        })
    }

    /// Two amounts added, only when both are known and in one currency and one scope.
    pub fn plus(&self, other: &ScopedAmount) -> Result<ScopedAmount, ServiceError> {
        if self.currency != other.currency {
            return Err(ServiceError::Refused(format!(
                "{} and {} are different currencies and are not added",
                self.currency, other.currency
            )));
        }
        self.scope.require(&other.scope)?;
        match (self.figure.known(), other.figure.known()) {
            (Some(one), Some(two)) => Ok(Self::known(
                one.plus(two),
                &self.currency,
                self.scope.clone(),
            )),
            _ => Err(ServiceError::Refused(
                "a figure that is not known cannot be added".into(),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_exact_amount_its_currency_and_its_scope_all_round_trip() {
        let scope = ServiceScope::book("tenant", "B").unwrap();
        let amount = ScopedAmount::known(Money::parse("123.456").unwrap(), "C", scope);
        let back = ScopedAmount::from_json(&amount.to_json()).unwrap();
        assert_eq!(back, amount);
        let other = ScopedAmount::known(Money::parse("1").unwrap(), "D", amount.scope.clone());
        assert!(amount.plus(&other).is_err(), "two currencies are not added");
    }
}
