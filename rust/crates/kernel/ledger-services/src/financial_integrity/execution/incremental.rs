//! An earlier outcome is used again only when it was reached under the same rule edition over evidence at the same cut.

use crate::financial_integrity::check_status::Status;

pub struct Earlier {
    pub edition: u64,
    pub cut: u64,
    pub status: Status,
}

pub fn reusable(earlier: &Earlier, edition: u64, cut: u64) -> Option<&Status> {
    (earlier.edition == edition && earlier.cut == cut).then_some(&earlier.status)
}
