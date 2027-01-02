//! What a view needs: its sources and its order.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewDefinition {
    pub name: &'static str,
    pub sources: &'static [&'static str],
}

pub const GENERAL_LEDGER: ViewDefinition = ViewDefinition {
    name: "general_ledger",
    sources: &["journal"],
};
pub const TRIAL_BALANCE: ViewDefinition = ViewDefinition {
    name: "trial_balance",
    sources: &["journal", "chart"],
};
