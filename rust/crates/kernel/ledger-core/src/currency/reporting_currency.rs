//! The money a report is prepared in. Reporting makes new amounts on the reporting basis; the amounts it reads keep their own money.

use crate::currency::amount_binding::{Basis, BoundAmount};
use crate::currency::rate_reference::RateRef;
use crate::currency::reference::CurrencyRef;
use crate::currency::transaction_currency::{convert, Valued};
use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportingBasis {
    pub currency: CurrencyRef,
    pub edition: u32,
}

/// `amount` as the report states it. An amount already in the reporting money is stated as it is.
pub fn for_report(
    amount: &BoundAmount,
    basis: &ReportingBasis,
    rate: Option<&RateRef>,
) -> Result<Valued, LedgerError> {
    if amount.currency.same_currency(&basis.currency) {
        return Ok(Valued {
            entered: amount.clone(),
            converted: BoundAmount {
                basis: Basis::Reporting,
                ..amount.clone()
            },
        });
    }
    let rate = crate::currency::rate_reference::required(rate)?;
    convert(amount, rate, Basis::Reporting)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn a_report_in_another_money_needs_a_rate_and_leaves_the_source_amount_as_it_was() {
        let usd = CurrencyRef::new("USD", 1).unwrap();
        let source = BoundAmount {
            amount: Money::parse("5").unwrap(),
            currency: usd.clone(),
            basis: Basis::Functional,
        };
        let in_euros = ReportingBasis {
            currency: CurrencyRef::new("EUR", 1).unwrap(),
            edition: 1,
        };
        assert!(for_report(&source, &in_euros, None).is_err());
        let in_dollars = ReportingBasis {
            currency: usd,
            edition: 1,
        };
        let stated = for_report(&source, &in_dollars, None).unwrap();
        assert_eq!(stated.entered, source);
        assert_eq!(stated.converted.basis, Basis::Reporting);
    }
}
