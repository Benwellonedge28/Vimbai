//! The direct method: qualified cash receipts and payments, by evidence and class. Movements that are not cash are left
//! out.

use vimbai_common::Money;

pub struct Movement {
    pub class: String,
    pub amount: Money,
    pub is_cash: bool,
    pub verified: bool,
}

pub fn direct(movements: &[Movement]) -> Vec<(String, Money)> {
    let mut totals: Vec<(String, Money)> = Vec::new();
    for movement in movements
        .iter()
        .filter(|movement| movement.is_cash && movement.verified)
    {
        match totals
            .iter_mut()
            .find(|(class, _)| class == &movement.class)
        {
            Some((_, total)) => *total = total.plus(&movement.amount),
            None => totals.push((movement.class.clone(), movement.amount.clone())),
        }
    }
    totals
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depreciation_is_not_a_cash_flow() {
        let money = |text: &str| Money::parse(text).unwrap();
        let movements = vec![
            Movement {
                class: "customers".into(),
                amount: money("85"),
                is_cash: true,
                verified: true,
            },
            Movement {
                class: "depreciation".into(),
                amount: money("-12"),
                is_cash: false,
                verified: true,
            },
            Movement {
                class: "customers".into(),
                amount: money("5"),
                is_cash: true,
                verified: false,
            },
        ];
        assert_eq!(
            direct(&movements),
            vec![("customers".to_string(), money("85"))]
        );
    }
}
