//! The documents component's descriptor.

use crate::components::descriptor::ComponentDescriptor;
use crate::foundation::book_type::BookTypeId;

pub fn descriptor() -> ComponentDescriptor {
    ComponentDescriptor {
        id: "documents".into(),
        reads: vec![1],
        writes: 1,
        suits: BookTypeId::ALL.to_vec(),
        needs: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_profile_keeps_documents() {
        assert_eq!(descriptor().suits.len(), 6);
    }
}
