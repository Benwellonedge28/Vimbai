//! The intent builder: turns a recognised decision into a balanced candidate entry with exact values and every line
//! mapped, then hands it to the ledger to validate. It does not post.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateLine {
    pub account: String,
    pub debit: Money,
    pub credit: Money,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub decision: String,
    pub lines: Vec<CandidateLine>,
}

/// Build a two-sided candidate; refuse one that does not balance or leaves a line without an account.
pub fn build(
    decision: &str,
    lines: Vec<(Option<String>, &str, &str)>,
) -> Result<Candidate, String> {
    let mut built = Vec::new();
    let (mut debits, mut credits) = (Money::zero(), Money::zero());
    for (account, debit, credit) in lines {
        let account = account.ok_or("Every line needs an account.")?;
        let debit = Money::parse(debit).map_err(|error| error.to_string())?;
        let credit = Money::parse(credit).map_err(|error| error.to_string())?;
        debits = debits.plus(&debit);
        credits = credits.plus(&credit);
        built.push(CandidateLine {
            account,
            debit,
            credit,
        });
    }
    if built.len() < 2 || debits != credits {
        return Err(format!(
            "The candidate does not balance: debits {} and credits {}.",
            debits.to_every_place(),
            credits.to_every_place()
        ));
    }
    Ok(Candidate {
        decision: decision.to_owned(),
        lines: built,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_candidate_balances_and_maps_every_line() {
        assert!(build(
            "d",
            vec![
                (Some("1100".into()), "25.00", "0"),
                (Some("4000".into()), "0", "25.00")
            ]
        )
        .is_ok());
        assert!(build(
            "d",
            vec![
                (Some("1100".into()), "25.00", "0"),
                (Some("4000".into()), "0", "24.00")
            ]
        )
        .is_err());
        assert!(build(
            "d",
            vec![(Some("1100".into()), "25.00", "0"), (None, "0", "25.00")]
        )
        .is_err());
    }
}
