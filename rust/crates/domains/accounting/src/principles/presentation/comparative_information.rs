//! Comparatives: the figures as first issued and as restated are kept distinguishable, and a period that cannot be
//! compared is shown with the reason.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Comparative {
    AsIssued(Money),
    Restated {
        original: Money,
        restated: Money,
        reason: String,
    },
    NotComparable(String),
}

pub fn comparative(
    original: Money,
    restated: Option<(Money, &str)>,
    comparable: Result<(), &str>,
) -> Comparative {
    if let Err(reason) = comparable {
        return Comparative::NotComparable(reason.into());
    }
    match restated {
        Some((figure, reason)) => Comparative::Restated {
            original,
            restated: figure,
            reason: reason.into(),
        },
        None => Comparative::AsIssued(original),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restated_figures_keep_the_original() {
        let shown = comparative(
            Money::parse("100").unwrap(),
            Some((Money::parse("90").unwrap(), "error corrected")),
            Ok(()),
        );
        assert!(
            matches!(shown, Comparative::Restated { original, .. } if original == Money::parse("100").unwrap())
        );
        assert!(matches!(
            comparative(Money::zero(), None, Err("first year")),
            Comparative::NotComparable(_)
        ));
    }
}
