//! Account classification: the category and subcategory are checked against the chart schema in force. A change is a new
//! dated classification; the historical one is never changed in place.

pub struct Classified {
    pub account: String,
    pub category: String,
    pub subcategory: String,
    pub from: String,
}

pub fn classify(
    history: &mut Vec<Classified>,
    schema: &[(&str, &str)],
    account: &str,
    category: &str,
    subcategory: &str,
    from: &str,
) -> Result<(), String> {
    if !schema.contains(&(category, subcategory)) {
        return Err(format!(
            "{category}/{subcategory} is not in the chart schema."
        ));
    }
    history.push(Classified {
        account: account.into(),
        category: category.into(),
        subcategory: subcategory.into(),
        from: from.into(),
    });
    Ok(())
}

pub fn as_at<'a>(history: &'a [Classified], account: &str, on: &str) -> Option<&'a Classified> {
    history
        .iter()
        .filter(|entry| entry.account == account && entry.from.as_str() <= on)
        .max_by(|a, b| a.from.cmp(&b.from))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reclassification_keeps_history() {
        let schema = [("asset", "current"), ("asset", "noncurrent")];
        let mut history = Vec::new();
        classify(
            &mut history,
            &schema,
            "acc-1",
            "asset",
            "current",
            "2026-01-01",
        )
        .unwrap();
        classify(
            &mut history,
            &schema,
            "acc-1",
            "asset",
            "noncurrent",
            "2027-01-01",
        )
        .unwrap();
        assert_eq!(
            as_at(&history, "acc-1", "2026-06-30").unwrap().subcategory,
            "current"
        );
        assert!(classify(
            &mut history,
            &schema,
            "acc-1",
            "asset",
            "magic",
            "2027-02-01"
        )
        .is_err());
    }
}
