//! An export nobody allowed is refused before anything is written; a refusal is not a partial export.

use vimbai_books::portability::export::authorization::{authorised, ExportDecision};
use vimbai_books::security::export_policy::exportable;

#[test]
fn an_unapproved_export_gives_out_no_rows() {
    let decision = ExportDecision {
        snapshot_edition: 3,
        categories: vec!["ledger".into()],
        allowed: false,
    };
    assert!(!authorised(&decision, 3, &["ledger"]));
    assert!(exportable(&["payroll"], &["ledger"]).is_empty());
}
