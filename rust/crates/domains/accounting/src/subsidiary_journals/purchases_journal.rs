//! The subsidiary purchases journal: purchases supported by accepted economic evidence. When a supplier sends the same
//! document again, no second liability is made.

use std::collections::BTreeSet;

pub fn record(
    recorded: &mut BTreeSet<(String, String)>,
    supplier: &str,
    document: &str,
    accepted: bool,
) -> Result<bool, String> {
    if !accepted {
        return Err("The goods or services are not accepted.".into());
    }
    Ok(recorded.insert((supplier.to_owned(), document.to_owned())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_retransmitted_bill_is_not_a_second_liability() {
        let mut recorded = BTreeSet::new();
        assert!(record(&mut recorded, "sup-1", "bill-9", true).unwrap());
        assert!(!record(&mut recorded, "sup-1", "bill-9", true).unwrap());
    }
}
