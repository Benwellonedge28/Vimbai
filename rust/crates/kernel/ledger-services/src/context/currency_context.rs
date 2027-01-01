//! The currencies a request allows, and the basis it asks a value to be stated in. A missing rate is its own answer, never a rate
//! of one.

use crate::foundation::ServiceError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurrencyContext {
    /// The currencies an amount may be entered in; empty means any.
    pub allowed: Vec<String>,
    /// The currency a value is asked in, when it is asked in one.
    pub basis: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Valuation {
    /// Already in the basis.
    AsEntered,
    /// A rate is needed from `from` to the basis and none was given.
    MissingRate { from: String, to: String },
    /// Converted at a rate someone gave, named by its source.
    AtRate {
        from: String,
        to: String,
        source: String,
    },
}

impl CurrencyContext {
    pub fn admit(&self, currency: &str) -> Result<(), ServiceError> {
        if self.allowed.is_empty() || self.allowed.iter().any(|one| one == currency) {
            Ok(())
        } else {
            Err(ServiceError::Refused(format!(
                "{currency} is not one of the currencies this request allows"
            )))
        }
    }

    pub fn value(&self, currency: &str, rate_source: Option<&str>) -> Valuation {
        match &self.basis {
            None => Valuation::AsEntered,
            Some(basis) if basis == currency => Valuation::AsEntered,
            Some(basis) => match rate_source {
                Some(source) => Valuation::AtRate {
                    from: currency.into(),
                    to: basis.clone(),
                    source: source.into(),
                },
                None => Valuation::MissingRate {
                    from: currency.into(),
                    to: basis.clone(),
                },
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_rate_is_its_own_answer() {
        let context = CurrencyContext {
            allowed: vec!["USD".into(), "ZAR".into()],
            basis: Some("USD".into()),
        };
        assert!(context.admit("EUR").is_err());
        assert_eq!(context.value("USD", None), Valuation::AsEntered);
        assert_eq!(
            context.value("ZAR", None),
            Valuation::MissingRate {
                from: "ZAR".into(),
                to: "USD".into()
            }
        );
    }
}
