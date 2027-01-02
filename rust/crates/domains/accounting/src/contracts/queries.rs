//! The queries contract: an answer carries the cut it was read at and whether each figure is posted. Answering a query
//! never qualifies a figure as posted.

use vimbai_common::Money;

pub struct Figure {
    pub amount: Money,
    pub posted: bool,
}

pub struct QueryAnswer {
    pub cut: u64,
    pub figures: Vec<Figure>,
}

pub fn posted_total(answer: &QueryAnswer) -> Money {
    answer
        .figures
        .iter()
        .filter(|figure| figure.posted)
        .fold(Money::zero(), |sum, figure| sum.plus(&figure.amount))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unposted_figures_stay_out_of_the_posted_total() {
        let money = |text: &str| Money::parse(text).unwrap();
        let answer = QueryAnswer {
            cut: 9,
            figures: vec![
                Figure {
                    amount: money("10"),
                    posted: true,
                },
                Figure {
                    amount: money("5"),
                    posted: false,
                },
            ],
        };
        assert_eq!(posted_total(&answer), money("10"));
    }
}
