//! Which copy of a Book this is: the original, or a replica restored from it. A restored replica starts without the
//! write lease the original held, so two copies never both believe they may write.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Generation {
    /// The original Book's generation, raised each time it is restored in place.
    pub original: u32,
    /// Which replica this is, when it is one.
    pub replica: Option<u32>,
    /// Whether this copy holds the lease to write.
    pub write_lease: bool,
}

impl Generation {
    pub fn original() -> Self {
        Generation {
            original: 1,
            replica: None,
            write_lease: true,
        }
    }

    /// The Book restored in place: the next generation of the original, which takes the lease again only once its
    /// own checks pass.
    pub fn restored_in_place(self) -> Self {
        Generation {
            original: self.original.saturating_add(1),
            replica: None,
            write_lease: false,
        }
    }

    /// A replica restored elsewhere: numbered, and never with the original's lease.
    pub fn restored_as_replica(self, replica: u32) -> Self {
        Generation {
            original: self.original,
            replica: Some(replica),
            write_lease: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restored_copy_never_carries_the_old_write_lease() {
        let book = Generation::original();
        assert!(book.write_lease);
        let again = book.restored_in_place();
        assert_eq!(again.original, 2);
        assert!(!again.write_lease);
        let replica = book.restored_as_replica(1);
        assert_eq!(replica.replica, Some(1));
        assert!(!replica.write_lease);
        assert_ne!(replica, book);
    }
}
