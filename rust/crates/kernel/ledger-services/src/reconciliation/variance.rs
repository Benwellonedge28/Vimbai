//! The difference between two amounts in one currency. Amounts in two currencies have no difference here; nothing is put in its place.

use vimbai_common::Money;

pub fn between(left: (&str, &Money), right: (&str, &Money)) -> Option<Money> {
    (left.0 == right.0).then(|| left.1.minus(right.1))
}
