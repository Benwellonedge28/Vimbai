//! A ledger request names what it reads (an account or the whole Book), the window and the most lines it will take in one answer.

use crate::ledger_read::ledger_reference::LedgerRef;
use crate::ledger_read::ledger_window::Window;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerRequest {
    pub ledger: LedgerRef,
    pub window: Window,
    pub most: Option<usize>,
}
