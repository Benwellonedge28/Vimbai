//! Contract modifications: the original and modified terms are both frozen, and whether the change is prospective or a
//! cumulative catch-up is decided under the approved treatment.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Treatment {
    Prospective { remaining_price: Money },
    CumulativeCatchUp { adjustment: Money },
}

pub fn treat(
    remaining_goods_distinct: bool,
    new_price: &Money,
    progress: &Money,
    recognised_to_date: &Money,
    remaining_old: &Money,
    added: &Money,
) -> Treatment {
    if remaining_goods_distinct {
        Treatment::Prospective {
            remaining_price: remaining_old.plus(added),
        }
    } else {
        Treatment::CumulativeCatchUp {
            adjustment: new_price.times(progress).minus(recognised_to_date),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinct_goods_go_forward_and_others_catch_up() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            treat(
                true,
                &money("0"),
                &money("0"),
                &money("0"),
                &money("600"),
                &money("200")
            ),
            Treatment::Prospective {
                remaining_price: money("800")
            }
        );
        assert_eq!(
            treat(
                false,
                &money("1400"),
                &money("0.5"),
                &money("600"),
                &money("0"),
                &money("0")
            ),
            Treatment::CumulativeCatchUp {
                adjustment: money("100")
            }
        );
    }
}
