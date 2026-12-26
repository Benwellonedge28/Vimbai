#![forbid(unsafe_code)]

//! Ten cents and twenty cents are exactly thirty cents, and dollars and euros do not add up.

use vimbai_common::errors::CommonError;
use vimbai_common::monetary::arithmetic::add;
use vimbai_common::monetary::representation::{
    read_amount, write_amount, CurrencyAmount, CurrencyId,
};
use vimbai_common::validation::{WorkBudget, WorkCost};

fn main() -> Result<(), CommonError> {
    // how much work the calculation may take
    let budget = &mut WorkBudget::new(WorkCost {
        work: 10_000,
        bytes: 10_000,
    });
    let (usd, eur) = (CurrencyId::new("USD")?, CurrencyId::new("EUR")?);
    let ten = CurrencyAmount::new(read_amount("0.1", budget)?, usd.clone());
    let twenty = CurrencyAmount::new(read_amount("0.2", budget)?, usd);
    let sum = add(&ten, &twenty, budget)?;
    println!(
        "0.1 + 0.2 = {} {}",
        write_amount(sum.amount(), budget)?,
        sum.currency().as_str()
    );

    let euro = CurrencyAmount::new(read_amount("1", budget)?, eur);
    match add(&sum, &euro, budget) {
        Ok(_) => unreachable!("two currencies were added"),
        Err(refused) => println!("adding 1 EUR is refused: {refused}"),
    }
    Ok(())
}
