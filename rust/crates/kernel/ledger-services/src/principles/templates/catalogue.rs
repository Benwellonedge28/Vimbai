//! The templates this build ships, by id, each with what it records.

pub fn ids() -> Vec<&'static str> {
    vec![
        "sale",
        "purchase",
        "cash_receipt",
        "cash_payment",
        "depreciation",
        "bad_debt",
        "provision_doubtful_debt",
    ]
}

pub fn described(id: &str) -> Option<String> {
    crate::double_entry::journal_template(id)
        .ok()
        .and_then(|body| body["description"].as_str().map(str::to_owned))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_template_describes_itself() {
        for id in ids() {
            assert!(described(id).is_some(), "{id}");
        }
    }
}
