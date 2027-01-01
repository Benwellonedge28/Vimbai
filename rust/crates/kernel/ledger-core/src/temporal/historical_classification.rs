//! An old entry is read with the chart and dimension editions it was posted under, even if an account has since been renamed or moved
//! under another heading.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChartEdition {
    pub edition: u64,
    pub account: String,
    pub name: String,
    pub parent: Option<String>,
}

pub fn as_posted<'a>(
    editions: &'a [ChartEdition],
    account: &str,
    posted_under: u64,
) -> Option<&'a ChartEdition> {
    editions
        .iter()
        .find(|one| one.account == account && one.edition == posted_under)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_renamed_account_reads_by_its_name_when_the_entry_was_posted() {
        let editions = [
            ChartEdition {
                edition: 1,
                account: "4000".into(),
                name: "Sales".into(),
                parent: None,
            },
            ChartEdition {
                edition: 2,
                account: "4000".into(),
                name: "Revenue".into(),
                parent: Some("4".into()),
            },
        ];
        assert_eq!(as_posted(&editions, "4000", 1).unwrap().name, "Sales");
        assert_eq!(as_posted(&editions, "4000", 3), None);
    }
}
