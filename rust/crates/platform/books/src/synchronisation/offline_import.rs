//! Work a device did offline, brought in. It keeps the edition it was made on and stays pending until the server
//! accepts it; bringing it in neither makes the device a member nor changes the Book.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfflineWork {
    pub operation: String,
    pub source_edition: u32,
    pub accepted: bool,
}

pub fn changes_book(work: &OfflineWork) -> bool {
    work.accepted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_work_is_pending_until_accepted() {
        let work = OfflineWork {
            operation: "op-1".into(),
            source_edition: 2,
            accepted: false,
        };
        assert!(!changes_book(&work));
    }
}
