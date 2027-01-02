//! The right-of-use asset: the initial liability plus approved adjustments, linked to the lease through depreciation and
//! any modification.

use vimbai_common::Money;

pub struct RightOfUse {
    pub lease: String,
    pub basis: Money,
    pub adjustments: Vec<(String, Money)>,
}

pub fn initial(
    lease: &str,
    liability: &Money,
    direct_costs: &Money,
    incentives: &Money,
) -> RightOfUse {
    RightOfUse {
        lease: lease.into(),
        basis: liability.plus(direct_costs).minus(incentives),
        adjustments: vec![],
    }
}

pub fn straight_line(asset: &RightOfUse, periods: u32) -> Money {
    asset
        .basis
        .over(&Money::from_i64(i64::from(periods)))
        .round_half_up(6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_asset_starts_from_the_liability() {
        let money = |text: &str| Money::parse(text).unwrap();
        let asset = initial("lease-1", &money("480"), &money("30"), &money("10"));
        assert_eq!(asset.basis, money("500"));
        assert_eq!(straight_line(&asset, 10), money("50"));
    }
}
