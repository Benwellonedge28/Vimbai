//! Evidence references: the stable owner, record, edition and scope. A value, or a status carried over from an old system,
//! never stands in for where the evidence came from. Two observations showing 10 with different sources stay two.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceRef {
    pub owner: String,
    pub record: String,
    pub edition: u32,
    pub scope: String,
}

pub fn reference(
    owner: Option<&str>,
    record: Option<&str>,
    edition: Option<u32>,
    scope: &str,
) -> Result<EvidenceRef, String> {
    Ok(EvidenceRef {
        owner: owner.ok_or("The evidence has no owner.")?.into(),
        record: record.ok_or("The evidence has no record id.")?.into(),
        edition: edition.ok_or("The evidence has no edition.")?,
        scope: scope.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provenance_is_required() {
        assert!(reference(None, Some("r1"), Some(1), "book-b").is_err());
        let first = reference(Some("bank"), Some("r1"), Some(1), "book-b").unwrap();
        let second = reference(Some("bank"), Some("r2"), Some(1), "book-b").unwrap();
        assert_ne!(first, second);
    }
}
