//! Restatements: a linked new edition under an approved treatment. The earlier report and the journals beneath it stay.

pub struct Restatement<'a> {
    pub restates: &'a str,
    pub edition: u32,
    pub treatment: &'a str,
}

pub fn restate<'a>(
    previous: &'a str,
    previous_edition: u32,
    treatment: Option<&'a str>,
) -> Result<Restatement<'a>, String> {
    Ok(Restatement {
        restates: previous,
        edition: previous_edition + 1,
        treatment: treatment.ok_or("A restatement needs an approved treatment.")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restatement_is_a_new_linked_edition() {
        let restated = restate("fy2026-v1", 1, Some("IAS 8 error")).unwrap();
        assert_eq!((restated.restates, restated.edition), ("fy2026-v1", 2));
        assert!(restate("fy2026-v1", 1, None).is_err());
    }
}
