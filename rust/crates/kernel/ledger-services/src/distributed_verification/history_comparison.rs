//! Two copies' histories: how far they agree, and where they part.

pub fn shared_prefix(one: &[String], two: &[String]) -> usize {
    one.iter()
        .zip(two.iter())
        .take_while(|(left, right)| left == right)
        .count()
}
