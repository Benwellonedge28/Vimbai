//! The general ledger: every posted line in the window, in order, each with its entry's business day.

use crate::journal_read::journal_reader::Journal;
use crate::ledger_views::completeness::grade;
use crate::ledger_views::view_request::ViewRequest;
use crate::ledger_views::view_result::ViewResult;
use crate::queries::{run, Row};

pub fn general_ledger(journal: &Journal, asked: &ViewRequest, cut: u64) -> ViewResult<Vec<Row>> {
    let found = run(journal, &asked.query, cut);
    ViewResult {
        read: grade(&found.coverage),
        value: found.rows,
        asked: asked.grade,
        cut,
    }
}
