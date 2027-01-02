//! Provenance: each statement line is bound to the effects that make it up and the classification and policy editions
//! used. A line without its sources is not a reported line.

use super::Line;

pub struct Bound {
    pub line: Line,
    pub classification_edition: String,
    pub policy_edition: String,
}

pub fn bind(
    line: Line,
    classification_edition: &str,
    policy_edition: &str,
) -> Result<Bound, String> {
    if line.sources.is_empty() {
        return Err(format!("{} names no source effects.", line.name));
    }
    Ok(Bound {
        line,
        classification_edition: classification_edition.into(),
        policy_edition: policy_edition.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::super::Figure;
    use super::*;

    #[test]
    fn a_line_needs_its_sources() {
        let line = Line {
            name: "Revenue".into(),
            figure: Figure::money("85"),
            sources: vec!["e1".into(), "e2".into()],
        };
        assert!(bind(line.clone(), "c1", "p1").is_ok());
        assert!(bind(
            Line {
                sources: vec![],
                ..line
            },
            "c1",
            "p1"
        )
        .is_err());
    }
}
