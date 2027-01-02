//! Clearing reconciling items: each resolved item needs evidence. A zero residual on its own proves nothing.

pub fn cleared(items: &[(&str, Option<&str>)]) -> Result<(), Vec<String>> {
    let unproven: Vec<String> = items
        .iter()
        .filter(|(_, evidence)| evidence.is_none())
        .map(|(item, _)| (*item).to_owned())
        .collect();
    if unproven.is_empty() {
        Ok(())
    } else {
        Err(unproven)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_cleared_item_needs_evidence() {
        assert!(cleared(&[("r1", Some("letter"))]).is_ok());
        assert_eq!(
            cleared(&[("r1", Some("letter")), ("r2", None)]).unwrap_err(),
            vec!["r2".to_string()]
        );
    }
}
