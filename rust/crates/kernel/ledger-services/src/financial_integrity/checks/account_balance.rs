//! Each account figure kept elsewhere agrees with its opening plus the journal's movements, in its currency.

use vimbai_common::Money;

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::checks::lines;
use crate::financial_integrity::evidence::Evidence;

pub fn check(evidence: &Evidence) -> Status {
    let Some(figures) = &evidence.accounts else {
        return Status::Indeterminate("no account figures were given to compare".into());
    };
    let mut problems = Vec::new();
    for figure in figures {
        let moved = lines(evidence)
            .filter(|(_, line)| line.account == figure.account && line.currency == figure.currency)
            .fold(Money::zero(), |held, (_, line)| {
                held.plus(&line.debit).minus(&line.credit)
            });
        let worked = figure.opening.plus(&moved);
        if worked != figure.closing {
            problems.push(format!(
                "account {} holds {} but its opening and movements come to {}",
                figure.account,
                figure.closing.to_every_place(),
                worked.to_every_place()
            ));
        }
    }
    Status::of_problems(problems)
}
