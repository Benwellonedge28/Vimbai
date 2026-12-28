//! Adding, subtracting, multiplying, dividing and comparing.

use vimbai_common::numeric::decimal::{
    add_decimal, compare_decimal, divide_decimal, multiply_decimal, subtract_decimal, Decimal,
};
use vimbai_common::numeric::fractions::Rational;

use super::{budget, fraction, written, Answer, Case};

pub fn run(case: &Case) -> Option<Answer> {
    let budget = &mut budget();
    let pair = || Ok((case.decimal("a")?, case.decimal("b")?));
    let both =
        |act: &mut dyn FnMut(&Decimal, &Decimal) -> Answer| pair().and_then(|(a, b)| act(&a, &b));
    Some(match case.operation.as_str() {
        "add" => both(&mut |a, b| written(&add_decimal(a, b, budget)?)),
        "subtract" => both(&mut |a, b| written(&subtract_decimal(a, b, budget)?)),
        "multiply" => both(&mut |a, b| written(&multiply_decimal(a, b, budget)?)),
        "divide" => both(&mut |a, b| Ok(fraction(&divide_decimal(a, b, budget)?))),
        "compare" => both(&mut |a, b| Ok(format!("{:?}", compare_decimal(a, b, budget)?))),
        "add_fractions" => (|| {
            let read = |name: &str| {
                let (over, under) = case.text(name).split_once('/').expect("a fraction");
                let whole = |text: &str| text.parse().expect("a whole number");
                Rational::new(whole(over), whole(under), &mut super::budget())
            };
            Ok(fraction(&read("a")?.plus(&read("b")?, budget)?))
        })(),
        _ => return None,
    })
}
