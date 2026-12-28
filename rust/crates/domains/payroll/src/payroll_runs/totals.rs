//! What a whole run comes to: the sum of its payslips and nothing else.

use serde_json::{json, Value};
use vimbai_common::Money;
use vimbai_store::amounts::wire;

use super::input_snapshot::HELD_FOR;
use super::worker_results::WorkerResult;

/// Add the people up. Every total is a sum of figures already on a payslip, so it cannot differ from them by a cent.
pub fn of(people: &[WorkerResult]) -> Value {
    let sum = |figure: fn(&WorkerResult) -> &Money| Money::sum(people.iter().map(figure));
    let gross = sum(|one| &one.gross);
    let employer = sum(|one| &one.employer);
    let mut held = json!({});
    for whom in HELD_FOR {
        held[whom] = json!(wire(&Money::sum(
            people
                .iter()
                .flat_map(|one| &one.lines)
                .filter(|line| line.item.held_for == whom)
                .map(|line| &line.amount),
        )));
    }
    json!({
        "gross": wire(&gross),
        "withheld": wire(&sum(|one| &one.withheld)),
        "held_for": held,
        "net": wire(&sum(|one| &one.net)),
        "employer": wire(&employer),
        "cost": wire(&gross.plus(&employer)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::payroll_runs::{input_snapshot::people, worker_results::work_out};

    #[test]
    fn a_run_is_the_sum_of_its_payslips_to_the_cent() {
        // a third of a cent on each payslip: three rounded payslips are 0.99, one rounding of the whole would be 1.00
        let read = people(
            &json!({
                "for_everyone": [{"name": "Levy", "effect": "deduction", "held_for": "other", "percent": "1"}],
                "people": (1..=3)
                    .map(|n| json!({"name": format!("Worker {n}"), "items": [
                        {"name": "Wages", "effect": "earning", "amount": "33.33"}]}))
                    .collect::<Vec<_>>(),
            }),
            2,
        )
        .expect("read");
        let paid: Vec<_> = read
            .iter()
            .map(|person| work_out(person, 2).expect("worked out"))
            .collect();
        let totals = of(&paid);
        assert_eq!(totals["gross"], json!("99.990000"));
        assert_eq!(totals["withheld"], json!("0.990000"));
        assert_eq!(totals["held_for"]["other"], json!("0.990000"));
        assert_eq!(totals["held_for"]["income_tax"], json!("0.000000"));
        assert_eq!(totals["net"], json!("99.000000"));
    }

    #[test]
    fn a_persons_own_item_takes_the_place_of_the_shared_one() {
        let read = people(
            &json!({
                "for_everyone": [{"name": "Tax", "effect": "deduction", "held_for": "income_tax", "percent": "10"}],
                "people": [
                    {"name": "Rudo", "items": [{"name": "Wages", "effect": "earning", "amount": "100"}]},
                    {"name": "Tino", "items": [
                        {"name": "Wages", "effect": "earning", "amount": "100"},
                        {"name": "Tax", "effect": "deduction", "held_for": "income_tax", "amount": "0"}]},
                ],
            }),
            2,
        )
        .expect("read");
        let nets: Vec<String> = read
            .iter()
            .map(|person| work_out(person, 2).expect("worked out").net.to_fixed(2))
            .collect();
        assert_eq!(nets, ["90.00", "100.00"]);
    }
}
