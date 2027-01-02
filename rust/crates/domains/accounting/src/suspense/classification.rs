//! Classifying a suspense item: an unresolved amount goes to a permitted suspense class only with its cause shown and a
//! stable identity. Two unknown amounts of the same value with different causes stay two items.

#[derive(Debug, PartialEq, Eq)]
pub struct SuspenseItem {
    pub id: String,
    pub class: String,
    pub cause: String,
}

pub fn classify(
    id: &str,
    class: &str,
    permitted: &[&str],
    cause: Option<&str>,
) -> Result<SuspenseItem, String> {
    if !permitted.contains(&class) {
        return Err(format!("{class} is not a permitted suspense class."));
    }
    Ok(SuspenseItem {
        id: id.into(),
        class: class.into(),
        cause: cause.ok_or("A suspense item needs its cause.")?.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_item_keeps_its_cause() {
        let first = classify(
            "s-1",
            "unidentified receipt",
            &["unidentified receipt"],
            Some("cause-a"),
        )
        .unwrap();
        let second = classify(
            "s-2",
            "unidentified receipt",
            &["unidentified receipt"],
            Some("cause-b"),
        )
        .unwrap();
        assert_ne!(first, second);
        assert!(classify("s-3", "misc", &["unidentified receipt"], Some("cause-c")).is_err());
    }
}
