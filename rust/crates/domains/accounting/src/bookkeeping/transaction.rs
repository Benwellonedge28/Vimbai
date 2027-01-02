//! A bookkeeping transaction: one source transaction in one Book, with its effects in order. Every change adds a version;
//! none rewrites an earlier one.

#[derive(Debug, Default)]
pub struct Transaction {
    pub book: String,
    pub source: String,
    pub versions: Vec<Vec<String>>,
}

impl Transaction {
    pub fn amend(&mut self, expected_version: usize, effects: &[&str]) -> Result<usize, String> {
        if self.versions.len() != expected_version {
            return Err(format!(
                "The transaction is at version {}, not {expected_version}.",
                self.versions.len()
            ));
        }
        self.versions
            .push(effects.iter().map(|effect| (*effect).to_owned()).collect());
        Ok(self.versions.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_appended_not_rewritten() {
        let mut transaction = Transaction {
            book: "book-b".into(),
            source: "inv-1".into(),
            versions: vec![],
        };
        assert_eq!(transaction.amend(0, &["revenue", "receivable"]).unwrap(), 1);
        assert!(transaction.amend(0, &["revenue"]).is_err());
        assert_eq!(
            transaction
                .amend(1, &["revenue", "receivable", "tax"])
                .unwrap(),
            2
        );
        assert_eq!(transaction.versions[0].len(), 2);
    }
}
