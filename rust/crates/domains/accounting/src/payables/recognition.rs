//! Recognising a payable: goods or services received and accepted create the liability once, whatever happens with the
//! cash later. A bill with no recognition record has an unknown recognised balance.

use std::collections::BTreeSet;

pub fn recognise(
    recognised: &mut BTreeSet<String>,
    bill: &str,
    received_and_accepted: bool,
) -> Result<bool, String> {
    if !received_and_accepted {
        return Err(format!(
            "{bill} has nothing received and accepted behind it."
        ));
    }
    Ok(recognised.insert(bill.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_liability_is_recognised_once() {
        let mut recognised = BTreeSet::new();
        assert!(recognise(&mut recognised, "bill-1", true).unwrap());
        assert!(!recognise(&mut recognised, "bill-1", true).unwrap());
        assert!(recognise(&mut recognised, "bill-2", false).is_err());
    }
}
