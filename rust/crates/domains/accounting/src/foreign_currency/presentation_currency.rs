//! The presentation currency is a reporting choice. Picking one does not change the Book's functional currency.

pub struct BookCurrencies {
    pub functional: String,
    pub presentation: String,
}

impl BookCurrencies {
    pub fn present_in(&self, currency: &str) -> BookCurrencies {
        BookCurrencies {
            functional: self.functional.clone(),
            presentation: currency.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presenting_does_not_change_the_functional_currency() {
        let book = BookCurrencies {
            functional: "USD".into(),
            presentation: "USD".into(),
        };
        let shown = book.present_in("ZWG");
        assert_eq!(
            (shown.functional.as_str(), shown.presentation.as_str()),
            ("USD", "ZWG")
        );
    }
}
