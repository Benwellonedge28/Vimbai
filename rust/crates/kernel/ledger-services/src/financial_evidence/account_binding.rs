//! Evidence tied to an account by its number and the chart edition. Renaming the account does not change which account it was.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountBinding {
    pub account: String,
    pub chart_edition: u64,
}
