//! A trial balance request: the Book, the window, which trial balance, and whether a part of the Book will do.

use crate::ledger_read::Window;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Opening,
    Movement,
    Closing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrialBalanceRequest {
    pub kind: Kind,
    pub window: Window,
    /// Accounts to show; `None` is the whole Book.
    pub accounts: Option<Vec<String>>,
}
