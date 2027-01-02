//! Consistency of cuts: a cut is fit for a coherent report only when its revisions align, its coverage is complete and
//! nothing it depends on is stale. An incomplete projection is never treated as ledger truth.

pub mod completeness_checks;
pub mod revision_barriers;
pub mod snapshot_alignment;
pub mod stale_detection;

use super::Revisions;

/// A report is final only on one set of revisions with complete coverage.
pub fn final_publication(cuts: &[&Revisions], complete: bool) -> Result<(), String> {
    if !complete {
        return Err("Coverage is incomplete, so the report is provisional.".into());
    }
    match cuts.split_first() {
        Some((first, rest)) if rest.iter().all(|cut| cut == first) => Ok(()),
        Some(_) => Err("The cuts were taken at different revisions.".into()),
        None => Err("There is nothing to publish.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_revisions_are_not_final_even_with_equal_totals() {
        let (c1, c2) = (
            Revisions::new("book-b", 5, 1, 7),
            Revisions::new("book-b", 5, 2, 7),
        );
        assert!(final_publication(&[&c1, &c2], true).is_err());
        assert!(final_publication(&[&c1, &c1], true).is_ok());
        assert!(final_publication(&[&c1], false).is_err());
    }
}
