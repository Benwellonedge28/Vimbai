//! The posting gateway: exact Accounting candidates go to Ledger Services under stable original operation ids. The ledger
//! core enforces its own invariants; this gateway does not restate them.

use std::collections::BTreeMap;

#[derive(Default)]
pub struct Gateway {
    sent: BTreeMap<String, String>,
}

impl Gateway {
    /// Send a candidate once per operation; resending the same content is a retry, different content is refused.
    pub fn send(&mut self, operation: &str, candidate_digest: &str) -> Result<bool, String> {
        match self.sent.get(operation) {
            Some(held) if held == candidate_digest => Ok(false),
            Some(_) => Err(format!(
                "{operation} was already sent with a different candidate."
            )),
            None => {
                self.sent
                    .insert(operation.to_owned(), candidate_digest.to_owned());
                Ok(true)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_operation_id_is_stable() {
        let mut gateway = Gateway::default();
        assert!(gateway.send("op-1", "c1").unwrap());
        assert!(!gateway.send("op-1", "c1").unwrap());
        assert!(gateway.send("op-1", "c2").is_err());
    }
}
