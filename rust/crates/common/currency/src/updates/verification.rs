//! Whether a file may take the place of the register the program came with.

use vimbai_common::temporal::read_date;

use super::{ChangeSet, Edition, UpdatePackage};
use crate::registry::CurrencyRegistry;
use crate::CurrencyError;

impl UpdatePackage {
    /// The register in the file, and what is new in it. Nothing takes effect here.
    ///
    /// Refused are a file whose content is not what it says, one made for another program, one that lost a currency, and one that
    /// tells a known currency differently without a higher edition. The decimal places, the code and the kind of a known currency
    /// cannot be changed at all, because recorded amounts were rounded by them.
    pub fn verified(
        &self,
        built_in: &CurrencyRegistry,
    ) -> Result<(Edition, ChangeSet), CurrencyError> {
        let wrong = |why: String| CurrencyError::InvalidUpdate(why);
        if self.number == 0 {
            return Err(wrong("its number has to be 1 or more".into()));
        }
        let made_on = read_date(&self.made_on)
            .map_err(|_| wrong(format!("{:?} is not a day", self.made_on)))?;
        if self.made_for != built_in.snapshot_id().as_str() {
            return Err(wrong(
                "it was made for another version of the program".into(),
            ));
        }
        let register = CurrencyRegistry::try_from(&self.register)?;
        if self.content != register.snapshot_id().as_str() {
            return Err(wrong(
                "its content is not what it was when it was sealed".into(),
            ));
        }
        let changes = ChangeSet::between(built_in, &register);
        if let Some(lost) = changes.lost.first() {
            return Err(wrong(format!("{lost} is missing from it")));
        }
        for old in built_in.definitions() {
            let Some(new) = register.by_identity(old.currency()) else {
                continue;
            };
            if (&new.code, new.class, new.minor_units) != (&old.code, old.class, old.minor_units) {
                return Err(wrong(format!(
                    "{} has another code, kind or number of decimal places in it",
                    old.currency()
                )));
            }
            if new != old && new.id.edition() <= old.id.edition() {
                return Err(wrong(format!(
                    "{} is told differently in it and needs a higher edition",
                    old.currency()
                )));
            }
        }
        let edition = Edition {
            number: self.number,
            made_on: Some(made_on),
            register,
        };
        Ok((edition, changes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::bundled;

    fn package(edit: impl Fn(&str) -> String) -> Result<ChangeSet, CurrencyError> {
        let text = UpdatePackage::of(bundled(), 1, "2027-01-15").write()?;
        let edited = edit(&text);
        assert_ne!(edited, text, "the edit has to change something");
        let package = UpdatePackage::read(&edited)?;
        package.verified(bundled()).map(|(_, changes)| changes)
    }

    fn sealed(edit: impl Fn(&str) -> String) -> Result<ChangeSet, CurrencyError> {
        let text = UpdatePackage::of(bundled(), 1, "2027-01-15").write()?;
        let edited = edit(&text);
        assert_ne!(edited, text, "the edit has to change something");
        let package = UpdatePackage::read(&edited)?.seal()?;
        package.verified(bundled()).map(|(_, changes)| changes)
    }

    fn why(answer: Result<ChangeSet, CurrencyError>) -> String {
        answer.expect_err("refused").to_string()
    }

    /// The first row of the register: its `field` has `from`, and gets `to`.
    fn row(identity: &str, from: &str, to: &str) -> impl Fn(&str) -> String {
        let start = format!("\"identity\": \"{identity}\"");
        let (from, to) = (from.to_owned(), to.to_owned());
        move |text| {
            let at = text.find(&start).expect("the currency");
            format!("{}{}", &text[..at], text[at..].replacen(&from, &to, 1))
        }
    }

    #[test]
    fn a_new_currency_and_a_better_name_are_taken() {
        let added = r#""currencies": [
      {"identity": "iso4217/QQQ", "edition": 1, "code": "QQQ", "number": null, "name": "New money", "class": "official",
       "divided": {"places": 2}, "used": {"first": "2027-02-01", "last": null}, "source": "a test"},"#;
        let edit = |text: &str| {
            let text = text.replacen("\"currencies\": [", added, 1);
            let text = row("iso4217/USD", "US Dollar", "United States Dollar")(&text);
            row("iso4217/USD", "\"edition\": 1", "\"edition\": 2")(&text)
        };
        let changes = sealed(edit).expect("taken");
        assert_eq!(changes.added, ["iso4217/QQQ"]);
        assert_eq!(changes.revised, ["iso4217/USD"]);
        assert!(changes.lost.is_empty() && changes.lists.is_empty());
        // the same file, changed after it was sealed or never sealed
        assert!(why(package(edit)).contains("sealed"));
    }

    #[test]
    fn known_money_cannot_be_divided_differently_or_be_lost() {
        let places = row("iso4217/USD", "\"places\": 2", "\"places\": 4");
        assert!(why(sealed(&places)).contains("decimal places"));
        let edition =
            |text: &str| row("iso4217/USD", "\"edition\": 1", "\"edition\": 2")(&places(text));
        assert!(why(sealed(edition)).contains("decimal places"));
        let renamed = row("iso4217/USD", "US Dollar", "Dollar");
        assert!(why(sealed(renamed)).contains("higher edition"));
        // the first currency of the list is replaced by one with another identity
        let first = bundled().definitions()[0].currency().to_string();
        let lost = |text: &str| text.replace(&format!("\"{first}\""), "\"private/OTHER\"");
        assert!(why(sealed(lost)).contains("is missing"));
    }

    #[test]
    fn a_file_for_another_program_or_of_another_kind_is_refused() {
        let id = bundled().snapshot_id().to_string();
        let made_for = format!("\"made_for\": \"{id}\"");
        assert!(
            why(sealed(|text| text.replace(&made_for, "\"made_for\": \"x\"")))
                .contains("another version")
        );
        assert!(
            why(sealed(|text| text.replace("register/1", "register/2"))).contains("kind of file")
        );
        assert!(why(sealed(
            |text| text.replace("\"number\": 1,", "\"number\": 0,")
        ))
        .contains("1 or more"));
        assert!(why(sealed(|text| text.replace("2027-01-15", "soon"))).contains("not a day"));
        assert!(why(sealed(|text| text[..text.len() / 2].to_owned())).contains("EOF"));
        let huge = " ".repeat(17 * 1024 * 1024);
        assert!(UpdatePackage::read(&huge).is_err());
    }
}
