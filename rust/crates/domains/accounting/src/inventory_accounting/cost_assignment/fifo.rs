//! First in, first out: Costing's layer order follows the recording and receipt order, and the exact layers consumed are
//! kept.

use vimbai_common::Money;

/// The cost of units consumed, and how many units came from each layer.
pub type Consumed<'a> = (Money, Vec<(&'a str, Money)>);

pub struct Layer<'a> {
    pub id: &'a str,
    pub units: Money,
    pub unit_cost: Money,
}

pub fn consume<'a>(layers: &[Layer<'a>], units: &Money) -> Result<Consumed<'a>, String> {
    let mut left = units.clone();
    let mut cost = Money::zero();
    let mut used = Vec::new();
    for layer in layers {
        if left.is_zero() {
            break;
        }
        let take = if left.minus(&layer.units).is_negative() {
            left.clone()
        } else {
            layer.units.clone()
        };
        cost = cost.plus(&take.times(&layer.unit_cost));
        used.push((layer.id, take.clone()));
        left = left.minus(&take);
    }
    if !left.is_zero() {
        return Err("There are not enough units in the layers.".into());
    }
    Ok((cost, used))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_oldest_layer_is_used_first() {
        let money = |text: &str| Money::parse(text).unwrap();
        let layers = [
            Layer {
                id: "L1",
                units: money("2"),
                unit_cost: money("10"),
            },
            Layer {
                id: "L2",
                units: money("5"),
                unit_cost: money("12"),
            },
        ];
        let (cost, used) = consume(&layers, &money("3")).unwrap();
        assert_eq!(cost, money("32"));
        assert_eq!(used, vec![("L1", money("2")), ("L2", money("1"))]);
        assert!(consume(&layers, &money("8")).is_err());
    }
}
