//! An older response read as it was, with its standing kept apart: it is legacy, not verified.

use serde_json::Value;

use crate::foundation::results::Grade;

pub fn read(response: Value) -> (Value, Grade) {
    (response, Grade::Unknown)
}
