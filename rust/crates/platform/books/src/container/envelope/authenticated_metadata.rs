//! Metadata bound to the protected content: the public metadata and header, so neither can be swapped without the
//! content failing to open.

use serde_json::Value;

use crate::container::serialization::canonical;

pub fn bound(header: &Value, public: &Value) -> Vec<u8> {
    let mut bytes = canonical::to_bytes(header);
    bytes.push(b'|');
    bytes.extend(canonical::to_bytes(public));
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_swapped_public_record_changes_the_bound_data() {
        let header = json!({"major": 1});
        assert_ne!(
            bound(&header, &json!({"book_id": "a"})),
            bound(&header, &json!({"book_id": "b"}))
        );
    }
}
