//! Offsetting: the gross effects are kept. A net figure is shown only under approved criteria with evidence, and then
//! with references to both gross amounts.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Shown {
    Gross {
        asset: Money,
        liability: Money,
    },
    Net {
        amount: Money,
        asset_ref: String,
        liability_ref: String,
    },
}

pub fn show(
    asset: (&str, Money),
    liability: (&str, Money),
    offset_evidence_in_this_book: bool,
) -> Shown {
    if offset_evidence_in_this_book {
        Shown::Net {
            amount: asset.1.minus(&liability.1),
            asset_ref: asset.0.into(),
            liability_ref: liability.0.into(),
        }
    } else {
        Shown::Gross {
            asset: asset.1,
            liability: liability.1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gross_unless_offsetting_is_evidenced() {
        let (asset, liability) = (Money::parse("100").unwrap(), Money::parse("80").unwrap());
        assert_eq!(
            show(("a", asset.clone()), ("l", liability.clone()), false),
            Shown::Gross {
                asset: asset.clone(),
                liability: liability.clone()
            }
        );
        assert_eq!(
            show(("a", asset), ("l", liability), true),
            Shown::Net {
                amount: Money::parse("20").unwrap(),
                asset_ref: "a".into(),
                liability_ref: "l".into()
            }
        );
    }
}
