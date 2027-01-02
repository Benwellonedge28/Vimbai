//! The persistence port: Accounting's decisions and receipt reconciliation go through the owner's transaction boundaries.
//! No authoritative journal is stored here.

pub trait Persistence {
    fn save_decision(&mut self, decision: &str, expected_version: u32) -> Result<u32, String>;
}

#[derive(Default)]
pub struct Memory {
    pub decisions: Vec<String>,
}

impl Persistence for Memory {
    fn save_decision(&mut self, decision: &str, expected_version: u32) -> Result<u32, String> {
        let current =
            u32::try_from(self.decisions.len()).map_err(|_| "Too many decisions.".to_string())?;
        if current != expected_version {
            return Err(format!(
                "The store is at version {current}, not {expected_version}."
            ));
        }
        self.decisions.push(decision.to_owned());
        Ok(current + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stale_write_is_refused() {
        let mut store = Memory::default();
        assert_eq!(store.save_decision("d-1", 0).unwrap(), 1);
        assert!(store.save_decision("d-2", 0).is_err());
    }
}
