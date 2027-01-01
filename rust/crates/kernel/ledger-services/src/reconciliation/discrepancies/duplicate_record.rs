//! A row seen twice. The same id with the same content is a repeated delivery; two ids for what should be one row are a duplicate.

use crate::reconciliation::matching::candidate::Row;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Repeat {
    Redelivered,
    Duplicate,
}

pub fn of(one: &Row, two: &Row) -> Repeat {
    if one.id == two.id && one == two {
        Repeat::Redelivered
    } else {
        Repeat::Duplicate
    }
}
