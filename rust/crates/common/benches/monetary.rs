#![forbid(unsafe_code)]

//! Adding and comparing amounts, beside the older `Money` that most of the program still uses.

mod timing;

use timing::{conditions, time};
use vimbai_common::monetary::arithmetic::{add, compare};
use vimbai_common::monetary::representation::{CurrencyAmount, CurrencyId};
use vimbai_common::Money;

fn main() {
    conditions("adding 0.02 to an amount");
    let usd = CurrencyId::new("USD").expect("a currency");
    let read = |text: &str| Money::parse(text).expect("an amount");
    let cents = read("0.02");
    for size in [20, 200, 2_000] {
        let zeros = "0".repeat(size - 1);
        let (before, after) = (read(&format!("1{zeros}.01")), read(&format!("1{zeros}.03")));
        time("Money::plus", size, &after, |_| Ok(before.plus(&cents)));
        let of = |amount: &Money| CurrencyAmount::new(amount.clone(), usd.clone());
        let (before, cents, after) = (of(&before), of(&cents), of(&after));
        time("add", size, &after, |budget| add(&before, &cents, budget));
        time("compare", size, &std::cmp::Ordering::Less, |budget| {
            compare(&before, &after, budget)
        });
    }
}
