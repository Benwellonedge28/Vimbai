//! The same values in another field order encode to the same bytes; a zero amount and an absent one stay different.

use serde_json::json;
use vimbai_books::container::serialization::{canonical, decoder};

#[test]
fn field_order_does_not_matter_but_zero_and_absent_do() {
    let one = json!({"amount": "0.00", "id": "e1"});
    let two = json!({"id": "e1", "amount": "0.00"});
    assert_eq!(canonical::to_bytes(&one), canonical::to_bytes(&two));
    let absent = json!({"id": "e1"});
    assert_ne!(canonical::to_bytes(&one), canonical::to_bytes(&absent));
    assert_eq!(decoder::decode(&canonical::to_bytes(&one)).unwrap(), one);
}
