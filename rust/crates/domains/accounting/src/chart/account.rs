//! An account's identity: stable, and independent of its label, number, parent and the language it is shown in.
//! Renaming, renumbering or moving an account keeps the same identity.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub id: String,
    pub number: String,
    pub labels: Vec<(String, String)>,
    pub parent: Option<String>,
}

impl Account {
    pub fn renumber(&self, number: &str) -> Account {
        Account {
            number: number.into(),
            ..self.clone()
        }
    }

    pub fn label(&self, language: &str) -> Option<&str> {
        self.labels
            .iter()
            .find(|(held, _)| held == language)
            .map(|(_, label)| label.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renumbering_keeps_the_identity() {
        let account = Account {
            id: "acc-7".into(),
            number: "A-1".into(),
            labels: vec![
                ("en".into(), "Sales".into()),
                ("pt".into(), "Vendas".into()),
            ],
            parent: None,
        };
        assert_eq!(account.renumber("B-2").id, "acc-7");
        assert_eq!(account.label("pt"), Some("Vendas"));
    }
}
