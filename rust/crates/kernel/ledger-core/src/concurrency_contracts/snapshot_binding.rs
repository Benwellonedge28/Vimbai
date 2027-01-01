//! Everything a proposal read must come from one cut of one Book. Reads from two cuts describe no single state and are refused.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    pub record: String,
    pub scope: LedgerScope,
    pub cut: u64,
}

pub fn one_cut(reads: &[Read]) -> Result<Option<u64>, LedgerError> {
    let Some(first) = reads.first() else {
        return Ok(None);
    };
    for one in reads {
        first.scope.require(&one.scope)?;
        if one.cut != first.cut {
            return Err(LedgerError::IncomparableCut);
        }
    }
    Ok(Some(first.cut))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::scope;

    #[test]
    fn reads_from_two_cuts_are_refused() {
        let read = |record: &str, cut| Read {
            record: record.into(),
            scope: scope("b"),
            cut,
        };
        assert_eq!(one_cut(&[read("a", 4), read("b", 4)]), Ok(Some(4)));
        assert!(one_cut(&[read("a", 4), read("b", 5)]).is_err());
    }
}
