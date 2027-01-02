//! Eliminating intra-group receivables and payables: matched on currency, the counterparty's identity and scoped evidence
//! from the other side, never because two balances happen to be equal.

use vimbai_common::Money;

pub struct Balance {
    pub member: String,
    pub counterparty: String,
    pub currency: String,
    pub amount: Money,
    pub reference: String,
}

pub fn eliminate(receivable: &Balance, payable: &Balance) -> Result<Money, String> {
    if receivable.member != payable.counterparty || payable.member != receivable.counterparty {
        return Err("These balances are not with each other.".into());
    }
    if receivable.currency != payable.currency || receivable.reference != payable.reference {
        return Err("The balances differ in currency or reference.".into());
    }
    if receivable.amount != payable.amount {
        return Err("The balances differ in amount; explain the difference first.".into());
    }
    Ok(receivable.amount.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn balance(member: &str, counterparty: &str, reference: &str) -> Balance {
        Balance {
            member: member.into(),
            counterparty: counterparty.into(),
            currency: "USD".into(),
            amount: Money::parse("50").unwrap(),
            reference: reference.into(),
        }
    }

    #[test]
    fn equal_amounts_alone_do_not_match() {
        assert!(eliminate(&balance("a", "b", "inv-1"), &balance("b", "a", "inv-1")).is_ok());
        assert!(eliminate(&balance("a", "b", "inv-1"), &balance("c", "a", "inv-1")).is_err());
        assert!(eliminate(&balance("a", "b", "inv-1"), &balance("b", "a", "inv-2")).is_err());
    }
}
