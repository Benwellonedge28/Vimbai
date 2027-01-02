//! Restored offline work may be read; work the ledger had not posted goes back to saved on the device, to be sent and confirmed again,
//! and old device permissions do not come back with it.

use crate::offline_verification::confirmation_status::Confirmation;

pub fn after_restore(status: Confirmation) -> Confirmation {
    if status == Confirmation::Posted {
        Confirmation::Posted
    } else {
        Confirmation::SavedLocally
    }
}
