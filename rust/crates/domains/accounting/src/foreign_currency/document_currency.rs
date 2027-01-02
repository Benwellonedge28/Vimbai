//! The document currency: an issued document keeps its currency and amounts. A conversion adds another representation
//! beside it; it never overwrites the document.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    pub currency: String,
    pub total: Money,
    pub representations: Vec<(String, Money, String)>,
}

impl Document {
    pub fn add_representation(&mut self, currency: &str, rate: &Money, quote: &str) {
        self.representations.push((
            currency.to_owned(),
            self.total.times(rate),
            quote.to_owned(),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conversion_sits_beside_the_document() {
        let mut document = Document {
            currency: "EUR".into(),
            total: Money::parse("100").unwrap(),
            representations: vec![],
        };
        document.add_representation("USD", &Money::parse("1.1").unwrap(), "q-1");
        assert_eq!(document.total, Money::parse("100").unwrap());
        assert_eq!(document.representations[0].1, Money::parse("110").unwrap());
    }
}
