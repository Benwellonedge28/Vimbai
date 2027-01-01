//! Why a query may have stopped short: every row read, a filter only partly applied, or the work budget spent.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stopped {
    AllRead,
    FilterPartial,
    BudgetSpent { after: usize },
}
