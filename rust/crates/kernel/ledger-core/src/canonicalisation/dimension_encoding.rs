//! How a line's dimensions are written: a list of key and value records in key order, so the order they were given in never changes the
//! bytes.

use std::collections::BTreeMap;

use crate::canonicalisation::encoding::Encoder;
use crate::foundation::errors::LedgerError;

pub fn put_dimensions(
    out: &mut Encoder<'_>,
    number: u16,
    dimensions: &BTreeMap<String, String>,
) -> Result<(), LedgerError> {
    let pairs: Vec<(&String, &String)> = dimensions.iter().collect();
    out.list(number, &pairs, |pair, (key, value)| {
        pair.text(1, key)?;
        pair.text(2, value)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::budget;

    #[test]
    fn the_same_dimensions_given_in_any_order_write_the_same_bytes() {
        let bytes = |pairs: &[(&str, &str)]| {
            let map: BTreeMap<String, String> = pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect();
            let mut work = budget();
            let mut out = Encoder::new(&mut work);
            put_dimensions(&mut out, 7, &map).unwrap();
            out.finish()
        };
        assert_eq!(
            bytes(&[("region", "north"), ("department", "sales")]),
            bytes(&[("department", "sales"), ("region", "north")])
        );
        assert_ne!(
            bytes(&[("department", "sales")]),
            bytes(&[("department", "admin")])
        );
    }
}
