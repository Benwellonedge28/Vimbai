//! Unresolved suspense items: the item id and its open amount are carried through each cut. A partial clearance never
//! closes the whole case: USD 50 at C1 with USD 20 cleared at C2 is USD 30 unresolved at C2, and C1 is unchanged.

use vimbai_common::Money;

pub fn open_at(original: &Money, clearances: &[(u64, Money)], cut: u64) -> Money {
    clearances
        .iter()
        .filter(|(at, _)| *at <= cut)
        .fold(original.clone(), |left, (_, cleared)| left.minus(cleared))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_clearance_leaves_the_rest_open() {
        let money = |text: &str| Money::parse(text).unwrap();
        let clearances = [(2, money("20"))];
        assert_eq!(open_at(&money("50"), &clearances, 1), money("50"));
        assert_eq!(open_at(&money("50"), &clearances, 2), money("30"));
    }
}
