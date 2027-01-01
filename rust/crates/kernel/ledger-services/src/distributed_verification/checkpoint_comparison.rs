//! Positions compared only within one epoch and one stream.

pub fn comparable(one: (&str, u64), two: (&str, u64)) -> bool {
    one == two
}
