//! Work split between threads.

use std::thread;

use vimbai_common::accumulation::{merge_totals, Measure, RunningTotal};
use vimbai_common::errors::CommonError;
use vimbai_common::foundation::Name;
use vimbai_common::numeric::decimal::parse_decimal;
use vimbai_common::primitives::identifiers::{Identifier, Namespace};
use vimbai_common::primitives::sequences::SequencePlace;

use super::{budget, written, Answer, Case};

type Total = RunningTotal<&'static str>;

pub fn run(case: &Case) -> Option<Answer> {
    match case.operation.as_str() {
        "sum_split" => Some(sum_split(case)),
        "failed_update" => Some(failed_update(case)),
        _ => None,
    }
}

fn place(ordinal: usize) -> Result<SequencePlace, CommonError> {
    let till = Identifier::new(Namespace::everywhere(Name::new("till")?), "1")?;
    Ok(SequencePlace::new(till, ordinal as u64))
}

fn total(first: usize, values: &[&str]) -> Result<Total, CommonError> {
    let mut total = RunningTotal::new("USD");
    for (number, value) in values.iter().enumerate() {
        let value = Measure::new(parse_decimal(value, &mut budget())?, "USD");
        total.add(&place(first + number)?, &value, &mut budget())?;
    }
    Ok(total)
}

fn shown(total: &Total) -> Answer {
    Ok(format!(
        "{} in {}",
        written(&total.total().value)?,
        total.count()
    ))
}

/// Every thread adds up its own stretch. Joined from the last to the first, it has to be the sum in order.
fn sum_split(case: &Case) -> Answer {
    let values = case.list("values");
    let stretch = values.len().div_ceil(case.number("threads"));
    let parts: Result<Vec<Total>, CommonError> = thread::scope(|scope| {
        let threads: Vec<_> = values
            .chunks(stretch)
            .enumerate()
            .map(|(number, chunk)| scope.spawn(move || total(number * stretch, chunk)))
            .collect();
        let joined = threads
            .into_iter()
            .map(|part| part.join().expect("no panic"));
        joined.collect()
    });
    let mut parts = parts?.into_iter().rev();
    let last = parts.next().expect("at least one part");
    let joined = parts.try_fold(last, |sum, part| merge_totals(&sum, &part, &mut budget()))?;
    assert_eq!(joined, total(0, &values)?);
    shown(&joined)
}

/// The total before the update that fails, then the failure. Nothing of the update may show.
fn failed_update(case: &Case) -> Answer {
    let mut held = total(0, &case.list("values"))?;
    let value = Measure::new(case.decimal("next")?, "USD");
    let failure = held.add(&place(case.number("place"))?, &value, &mut budget());
    let failure = failure.expect_err("the update has to fail");
    Ok(format!("{} then {}", shown(&held)?, failure.code()))
}
