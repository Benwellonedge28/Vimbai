//! Public-sector requirements, including fiscal controls kept apart from financial reporting. Only requirements from an
//! authorised source are used; no local statute is made up.

pub struct PublicRequirement {
    pub id: String,
    pub source: Option<String>,
    pub fiscal_control: bool,
}

pub fn admitted(requirements: &[PublicRequirement]) -> (Vec<&str>, Vec<&str>) {
    let sourced: Vec<&PublicRequirement> = requirements
        .iter()
        .filter(|requirement| requirement.source.is_some())
        .collect();
    let controls = sourced
        .iter()
        .filter(|requirement| requirement.fiscal_control)
        .map(|requirement| requirement.id.as_str())
        .collect();
    let reporting = sourced
        .iter()
        .filter(|requirement| !requirement.fiscal_control)
        .map(|requirement| requirement.id.as_str())
        .collect();
    (controls, reporting)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsourced_requirements_are_not_used() {
        let requirements = vec![
            PublicRequirement {
                id: "appropriation limit".into(),
                source: Some("finance act".into()),
                fiscal_control: true,
            },
            PublicRequirement {
                id: "made up".into(),
                source: None,
                fiscal_control: false,
            },
            PublicRequirement {
                id: "annual statements".into(),
                source: Some("ipsas 1".into()),
                fiscal_control: false,
            },
        ];
        assert_eq!(
            admitted(&requirements),
            (vec!["appropriation limit"], vec!["annual statements"])
        );
    }
}
