//! Expense attribution: a qualified expense is assigned to the service periods and cost objects its evidence supports.
//! What cannot be assigned stays as a traceable unallocated amount; no consumption is invented.

use vimbai_common::Money;

pub struct Attribution {
    pub allocated: Vec<(String, Money)>,
    pub unallocated: Money,
}

/// Allocate by supported shares (each an exact fraction); the remainder is kept unallocated.
pub fn attribute(total: &Money, shares: &[(&str, Money)]) -> Result<Attribution, String> {
    let mut allocated = Vec::new();
    let mut used = Money::zero();
    for (object, share) in shares {
        let amount = total.times(share);
        used = used.plus(&amount);
        allocated.push(((*object).to_owned(), amount));
    }
    let unallocated = total.minus(&used);
    if unallocated.is_negative() {
        return Err("The shares come to more than the whole expense.".into());
    }
    Ok(Attribution {
        allocated,
        unallocated,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_cannot_be_assigned_stays_traceable() {
        let result = attribute(
            &Money::parse("120").unwrap(),
            &[("january", Money::parse("0.5").unwrap())],
        )
        .unwrap();
        assert_eq!(result.allocated[0].1, Money::parse("60").unwrap());
        assert_eq!(result.unallocated, Money::parse("60").unwrap());
        assert!(attribute(
            &Money::parse("1").unwrap(),
            &[("a", Money::parse("1.5").unwrap())]
        )
        .is_err());
    }
}
