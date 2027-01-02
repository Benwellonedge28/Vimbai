//! The general journal: an entry's intent is classified and sent through the one qualified Ledger Services path. No second
//! ledger is stored here.

pub fn route(intent: &str) -> (&'static str, String) {
    ("ledger services", format!("general:{intent}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_goes_through_one_path() {
        assert_eq!(route("accrual").0, "ledger services");
    }
}
