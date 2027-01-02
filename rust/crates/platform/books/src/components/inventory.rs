//! The components a Book uses, as a list for administration: each with its schema version and where it stands.

use serde_json::{json, Value};

use super::ComponentRecord;

pub fn inventory(records: &[ComponentRecord]) -> Vec<Value> {
    records
        .iter()
        .map(|record| {
            json!({
                "component": record.component,
                "schema_version": record.schema_version,
                "stage": format!("{:?}", record.stage).to_lowercase(),
                "verified": record.verified,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::record;
    use crate::contracts::Stage;

    #[test]
    fn each_line_says_where_it_stands() {
        let lines = inventory(&[record("ledger", 2, Stage::Interrupted)]);
        assert_eq!(lines[0]["stage"], json!("interrupted"));
    }
}
