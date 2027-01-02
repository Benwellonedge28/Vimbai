//! What an export came to: the container id and the three separate answers about it.

use serde_json::{json, Value};

use crate::container::Status;

pub fn result(container_id: &str, status: Status) -> Value {
    json!({
        "container_id": container_id,
        "structurally_complete": status.structurally_complete,
        "protected": status.protected,
        "published": status.published,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_result_keeps_the_answers_apart() {
        let shown = result(
            "vbook-1",
            Status {
                structurally_complete: true,
                protected: false,
                published: false,
            },
        );
        assert_eq!(shown["structurally_complete"], json!(true));
        assert_eq!(shown["published"], json!(false));
    }
}
