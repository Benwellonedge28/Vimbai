//! The grade of assurance reached: the whole history is verified only when every required check passed over the whole span. Passing many
//! optional checks does not raise the grade.

use crate::verification::request::Grade;

/// `_optional_passed` is taken so a caller can see that it counts for nothing.
pub fn grade_reached(
    required_passed: &[bool],
    _optional_passed: usize,
    covers_whole: bool,
) -> Option<Grade> {
    if required_passed.is_empty() || !required_passed.iter().all(|one| *one) {
        return None;
    }
    Some(if covers_whole {
        Grade::WholeHistory
    } else {
        Grade::OneCheck
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_optional_passes_do_not_make_up_for_one_required_failure() {
        assert_eq!(grade_reached(&[true, false], 50, true), None);
        assert_eq!(
            grade_reached(&[true, true], 0, true),
            Some(Grade::WholeHistory)
        );
        assert_eq!(grade_reached(&[true], 0, false), Some(Grade::OneCheck));
    }
}
