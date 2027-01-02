//! Turning a capability off, as when a plan ends. New actions stop; what was recorded with it stays readable by whoever
//! may see it.

/// What still works after a capability is turned off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AfterDeactivation {
    pub new_actions: bool,
    pub read_history: bool,
}

pub fn after(authorised_to_read: bool) -> AfterDeactivation {
    AfterDeactivation {
        new_actions: false,
        read_history: authorised_to_read,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn losing_a_paid_feature_keeps_its_history() {
        assert_eq!(
            after(true),
            AfterDeactivation {
                new_actions: false,
                read_history: true
            }
        );
    }
}
