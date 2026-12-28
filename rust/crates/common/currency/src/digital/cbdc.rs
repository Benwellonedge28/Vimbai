//! Digital money of a central bank.

use vimbai_common::temporal::CivilDate;

use crate::identity::CurrencyId;
use crate::jurisdiction::JurisdictionReference;
use crate::provenance::SourceReference;
use crate::registry::CurrencyRegistry;
use crate::standards::iso_4217::day;
use crate::CurrencyError;

/// A digital form of official money, such as the eNaira. It is the naira itself in another form, so it has no code, no places and no
/// rate of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DigitalForm {
    pub currency: CurrencyId,
    pub name: String,
    pub place: JurisdictionReference,
    /// The first day, or `None` when it is not recorded.
    pub first: Option<CivilDate>,
    pub source: SourceReference,
}

impl DigitalForm {
    pub fn check(&self) -> Result<(), CurrencyError> {
        if self.name.trim().is_empty() {
            let named = format!("the digital form of {}", self.currency);
            return Err(CurrencyError::InvalidDefinition(named));
        }
        Ok(())
    }
}

type Row = (
    &'static str,
    &'static str,
    &'static str,
    Option<(u16, u8, u8)>,
);

/// Only what everybody in the country can use. Trials are left out.
const FORMS: &[Row] = &[
    ("iso4217/BSD", "Sand Dollar", "BS", Some((2020, 10, 20))),
    ("iso4217/JMD", "JAM-DEX", "JM", None),
    ("iso4217/NGN", "eNaira", "NG", Some((2021, 10, 25))),
];

pub(crate) fn every_digital_form() -> Result<Vec<DigitalForm>, CurrencyError> {
    let read = |&(currency, name, place, first): &Row| {
        Ok(DigitalForm {
            currency: CurrencyId::parse(currency)?,
            name: name.to_owned(),
            place: JurisdictionReference::read(place)?,
            first: first.map(day).transpose()?,
            source: SourceReference::new("Vimbai's own table of digital money")?,
        })
    };
    FORMS.iter().map(read).collect()
}

impl CurrencyRegistry {
    pub fn digital_forms_of<'a>(
        &'a self,
        currency: &'a CurrencyId,
    ) -> impl Iterator<Item = &'a DigitalForm> + 'a {
        self.digital_forms()
            .iter()
            .filter(move |one| one.currency == *currency)
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::bundled;

    #[test]
    fn the_digital_form_of_the_naira_is_the_naira() {
        let naira = bundled().money("NGN").expect("a currency");
        let forms: Vec<&str> = bundled()
            .digital_forms_of(naira.currency())
            .map(|form| form.name.as_str())
            .collect();
        assert_eq!(forms, ["eNaira"]);
        // whoever looks for the eNaira finds the naira
        let found: Vec<&str> = bundled()
            .search("enaira")
            .map(|one| one.code.as_str())
            .collect();
        assert_eq!(found, ["NGN"]);
        let dollar = bundled().money("USD").expect("a currency");
        assert_eq!(bundled().digital_forms_of(dollar.currency()).count(), 0);
    }
}
