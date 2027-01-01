//! A batch of postings: its id, the exact list of what it holds and the source edition it came from. The order they arrived in is not
//! their order; the list is.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    pub id: String,
    pub members: Vec<String>,
    pub source_edition: u32,
}

impl Batch {
    pub fn holds_exactly(&self, arrived: &[String]) -> bool {
        let mut a = self.members.clone();
        let mut b = arrived.to_vec();
        a.sort();
        b.sort();
        a == b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_batch_is_its_list_whatever_order_things_arrived_in() {
        let batch = Batch {
            id: "bt-1".into(),
            members: vec!["e1".into(), "e2".into()],
            source_edition: 3,
        };
        assert!(batch.holds_exactly(&["e2".into(), "e1".into()]));
        assert!(!batch.holds_exactly(&["e1".into()]));
        assert_eq!(batch.members, vec!["e1".to_owned(), "e2".to_owned()]);
    }
}
