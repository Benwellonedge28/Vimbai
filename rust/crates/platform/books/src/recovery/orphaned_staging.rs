//! Staging left behind by an operation that never finished. It is found by its operation id and only cleared when that
//! operation is known to be over; live staging is never touched.

pub fn clearable<'a>(staged: &'a [(&'a str, bool)]) -> Vec<&'a str> {
    staged
        .iter()
        .filter(|(_, operation_over)| *operation_over)
        .map(|(operation, _)| *operation)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_staging_of_finished_operations_is_cleared() {
        assert_eq!(clearable(&[("op-1", true), ("op-2", false)]), ["op-1"]);
    }
}
