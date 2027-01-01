//! A device's work matched with the server's outcome by the operation id it was made under. Sending it was not posting it.

use crate::offline_verification::confirmation_status::Confirmation;
use crate::offline_verification::pending_movements::Pending;

pub fn settle(pending: &[Pending], posted: &[&str]) -> Vec<(String, Confirmation)> {
    pending
        .iter()
        .map(|one| {
            (
                one.operation.clone(),
                if posted.contains(&one.operation.as_str()) {
                    Confirmation::Posted
                } else {
                    one.status
                },
            )
        })
        .collect()
}
