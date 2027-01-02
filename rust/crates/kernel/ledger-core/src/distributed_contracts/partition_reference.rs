//! Which part of a split system a record was written in. Records from a part cut off from the server are provisional until it
//! reconnects and the server accepts them.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartitionRef {
    pub partition: String,
    pub connected_to_authority: bool,
}

impl PartitionRef {
    pub fn provisional(&self) -> bool {
        !self.connected_to_authority
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_written_while_cut_off_is_provisional() {
        assert!(PartitionRef {
            partition: "phone".into(),
            connected_to_authority: false
        }
        .provisional());
        assert!(!PartitionRef {
            partition: "server".into(),
            connected_to_authority: true
        }
        .provisional());
    }
}
