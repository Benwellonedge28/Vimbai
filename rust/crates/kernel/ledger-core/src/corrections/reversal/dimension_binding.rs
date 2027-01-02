//! Each mirror line carries exactly its original line's dimensions. A dimension left off is missing, not an empty value.

use crate::model::line::Line;

pub fn same_dimensions(original: &Line, mirror: &Line) -> bool {
    original.dimensions == mirror.dimensions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::line;

    #[test]
    fn a_mirror_that_drops_a_dimension_does_not_bind() {
        let mut tagged = line("1", "cash", "5", "0");
        tagged
            .dimensions
            .insert("department".into(), "sales".into());
        let mut mirror = line("1", "cash", "0", "5");
        assert!(!same_dimensions(&tagged, &mirror));
        mirror.dimensions.insert("department".into(), String::new());
        assert!(!same_dimensions(&tagged, &mirror));
        mirror
            .dimensions
            .insert("department".into(), "sales".into());
        assert!(same_dimensions(&tagged, &mirror));
    }
}
