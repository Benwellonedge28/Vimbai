//! Whether an action a screen showed may still run. The screen's copy may be old: the action is checked again when it
//! is run, and the screen's word is not enough.

use crate::capabilities::availability::Availability;

pub fn may_run(_shown_as_available: bool, checked_now: &Availability) -> bool {
    checked_now.is_available()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_screen_does_not_authorise() {
        assert!(!may_run(
            true,
            &Availability::Unauthorized("removed".into())
        ));
        assert!(may_run(false, &Availability::Available));
    }
}
