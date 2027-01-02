//! Stock adjustments for accounting: an approved count difference is tied to the owner's exact movement and the committed
//! journal. Earlier stock history is never overwritten.

pub struct Adjustment<'a> {
    pub count_difference_approved: bool,
    pub owner_movement: Option<&'a str>,
    pub journal: Option<&'a str>,
}

pub fn complete(adjustment: &Adjustment) -> bool {
    adjustment.count_difference_approved
        && adjustment.owner_movement.is_some()
        && adjustment.journal.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_difference_needs_its_movement_and_journal() {
        assert!(!complete(&Adjustment {
            count_difference_approved: true,
            owner_movement: Some("mv-3"),
            journal: None
        }));
        assert!(complete(&Adjustment {
            count_difference_approved: true,
            owner_movement: Some("mv-3"),
            journal: Some("je-9")
        }));
    }
}
