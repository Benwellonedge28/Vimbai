//! Obligation vocabulary shared by evaluator output and enforcement.

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Obligation {
    Warning,
    Approval,
}

#[derive(Clone, Copy)]
pub(crate) struct JournalObligations {
    pub(crate) warning: bool,
    pub(crate) approval: bool,
}
