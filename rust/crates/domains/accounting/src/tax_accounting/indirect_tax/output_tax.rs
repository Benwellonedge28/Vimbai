//! Output tax: the versioned basis is applied to an approved taxable event, keeping the exact rounding and where the figure
//! came from.

use vimbai_common::Money;

pub struct Output {
    pub tax: Money,
    pub unrounded: Money,
    pub basis_version: String,
}

pub fn output(net: &Money, rate: &Money, basis_version: &str, places: i64) -> Output {
    let unrounded = net.times(rate);
    Output {
        tax: unrounded.round_half_up(places),
        unrounded,
        basis_version: basis_version.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unrounded_figure_is_kept() {
        let money = |text: &str| Money::parse(text).unwrap();
        let output = output(&money("10.05"), &money("0.15"), "v3", 2);
        assert_eq!(
            (output.tax, output.unrounded),
            (money("1.51"), money("1.5075"))
        );
    }
}
