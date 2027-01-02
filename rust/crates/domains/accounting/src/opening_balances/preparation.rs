//! Preparing the opening balances: the sources, the known omissions and the exact cutoff are captured before authority
//! moves anywhere.

pub struct Prepared {
    pub sources: Vec<String>,
    pub omissions: Vec<String>,
    pub cutoff: String,
}

pub fn prepare(
    sources: &[&str],
    omissions: &[&str],
    cutoff: Option<&str>,
) -> Result<Prepared, String> {
    if sources.is_empty() {
        return Err("No source is named.".into());
    }
    Ok(Prepared {
        sources: sources.iter().map(|item| (*item).to_owned()).collect(),
        omissions: omissions.iter().map(|item| (*item).to_owned()).collect(),
        cutoff: cutoff.ok_or("The cutoff is not set.")?.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cutoff_is_required() {
        assert!(prepare(&["legacy-gl"], &["petty cash"], None).is_err());
        assert_eq!(
            prepare(&["legacy-gl"], &["petty cash"], Some("2026-12-31"))
                .unwrap()
                .omissions,
            vec!["petty cash".to_string()]
        );
    }
}
