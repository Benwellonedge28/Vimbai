//! Approval requirements: which actions, at which revisions, need the owner's approval. Whether the approval was actually
//! verified is kept separately, and two requirements sharing an action name stay distinct by edition.

pub struct Requirement<'a> {
    pub action: &'a str,
    pub edition: &'a str,
    pub approval_reference: Option<&'a str>,
    pub verified: bool,
}

pub fn outstanding<'a>(requirements: &'a [Requirement<'a>]) -> Vec<(&'a str, &'a str)> {
    requirements
        .iter()
        .filter(|requirement| !requirement.verified)
        .map(|requirement| (requirement.action, requirement.edition))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requirements_are_kept_by_edition() {
        let requirements = [
            Requirement {
                action: "close",
                edition: "e1",
                approval_reference: Some("a1"),
                verified: true,
            },
            Requirement {
                action: "close",
                edition: "e2",
                approval_reference: Some("a2"),
                verified: false,
            },
        ];
        assert_eq!(outstanding(&requirements), vec![("close", "e2")]);
    }
}
