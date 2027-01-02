//! Building the statement of financial position: published as qualified only when its parts share the same cut, the
//! policy editions it depends on are pinned, and the equation holds.

use vimbai_common::Money;

use super::super::super::{Cut, Figure};

pub struct Position {
    pub assets: Figure,
    pub liabilities: Figure,
    pub equity: Figure,
    pub qualified: bool,
}

pub fn build(
    cuts: [&Cut; 3],
    assets: Figure,
    liabilities: Figure,
    equity: Figure,
) -> Result<Position, String> {
    cuts[0].compatible(cuts[1])?;
    cuts[0].compatible(cuts[2])?;
    let difference = assets.minus(&liabilities.plus(&equity));
    let qualified = difference.qualified().is_some_and(Money::is_zero);
    Ok(Position {
        assets,
        liabilities,
        equity,
        qualified,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_qualified_position_balances_on_one_cut() {
        let cut = Cut::new("book-b", "2027-01-31");
        assert!(
            build(
                [&cut, &cut, &cut],
                Figure::money("900"),
                Figure::money("400"),
                Figure::money("500")
            )
            .unwrap()
            .qualified
        );
        assert!(
            !build(
                [&cut, &cut, &cut],
                Figure::money("900"),
                Figure::Unknown("loan".into()),
                Figure::money("500")
            )
            .unwrap()
            .qualified
        );
        let other = Cut::new("book-b", "2027-02-28");
        assert!(build(
            [&cut, &other, &cut],
            Figure::money("1"),
            Figure::money("1"),
            Figure::money("0")
        )
        .is_err());
    }
}
