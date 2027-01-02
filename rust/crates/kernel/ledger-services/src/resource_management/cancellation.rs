//! Stopping a read: no more work starts, what was saved stays saved, and stopping undoes nothing another owner did.

use vimbai_common::validation::Cancellation;

pub fn stopped(cancellation: &Cancellation) -> bool {
    cancellation.is_cancelled()
}
