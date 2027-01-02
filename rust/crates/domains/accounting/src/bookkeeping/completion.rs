//! Completion in bookkeeping: complete only when the required ledger effects and downstream receipts match the original
//! decision. Captured and classified with no owner effect is partial, and says so.

pub fn stage(
    captured: bool,
    classified: bool,
    owner_effect: bool,
    receipts_match: bool,
) -> &'static str {
    match (captured, classified, owner_effect, receipts_match) {
        (true, true, true, true) => "complete",
        (true, true, _, _) => "partial",
        (true, false, _, _) => "captured",
        _ => "not started",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_owner_effect_is_partial() {
        assert_eq!(stage(true, true, false, false), "partial");
        assert_eq!(stage(true, true, true, true), "complete");
    }
}
