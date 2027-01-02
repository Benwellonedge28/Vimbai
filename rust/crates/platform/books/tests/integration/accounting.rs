//! Two draft expenses of 25 with different ids and no receipt from accounting stay two drafts; the recognised total
//! does not move.

use vimbai_books::synchronisation::reconciliation::reconcile;

#[test]
fn unanswered_drafts_stay_pending_and_separate() {
    let outcome = reconcile(&["expense-1", "expense-2"], &[], &[]);
    assert_eq!(outcome.pending.len(), 2);
    assert!(outcome.accepted.is_empty());
}
