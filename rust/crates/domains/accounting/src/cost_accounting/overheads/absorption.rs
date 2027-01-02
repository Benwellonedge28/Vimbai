//! Absorption: the pool's actual cost, the basis allocated, the total absorbed and the variance reconcile. Allocating again
//! cannot consume the same pool twice.

use std::collections::BTreeSet;

use vimbai_common::Money;

pub fn absorb(
    done: &mut BTreeSet<(String, String)>,
    pool: &str,
    period: &str,
    actual: &Money,
    rate: &Money,
    basis: &Money,
) -> Result<(Money, Money), String> {
    if !done.insert((pool.to_owned(), period.to_owned())) {
        return Err(format!("{pool} has already been absorbed for {period}."));
    }
    let absorbed = rate.times(basis);
    Ok((absorbed.clone(), actual.minus(&absorbed)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pool_is_absorbed_once() {
        let money = |text: &str| Money::parse(text).unwrap();
        let mut done = BTreeSet::new();
        assert_eq!(
            absorb(
                &mut done,
                "p2",
                "2027-01",
                &money("110"),
                &money("5"),
                &money("20")
            )
            .unwrap(),
            (money("100"), money("10"))
        );
        assert!(absorb(
            &mut done,
            "p2",
            "2027-01",
            &money("110"),
            &money("5"),
            &money("20")
        )
        .is_err());
    }
}
