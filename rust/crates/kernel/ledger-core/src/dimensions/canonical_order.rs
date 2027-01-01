//! Dimensions in one order everywhere: by key. A key given twice is refused, never settled by keeping the last.

use std::collections::BTreeMap;

use crate::dimensions::reference::{dimensions_of, DimensionRef};
use crate::foundation::errors::LedgerError;

pub fn in_canonical_order(given: &[DimensionRef]) -> Result<Vec<(String, String)>, LedgerError> {
    let ordered: BTreeMap<String, String> = dimensions_of(given)?;
    Ok(ordered.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_given_order_comes_out_by_key_and_a_repeated_key_is_refused() {
        let a = DimensionRef::new("region", "north").unwrap();
        let b = DimensionRef::new("department", "sales").unwrap();
        assert_eq!(
            in_canonical_order(&[a.clone(), b.clone()]).unwrap(),
            in_canonical_order(&[b.clone(), a]).unwrap()
        );
        let again = DimensionRef::new("department", "admin").unwrap();
        assert!(in_canonical_order(&[b, again]).is_err());
    }
}
