//! The household template: shared income and shared spending. It invents no access for household members and no business
//! obligations.

use super::Template;

pub const TEMPLATE: Template = Template {
    id: "household",
    version: 1,
    purposes: &[
        ("household bank", "asset"),
        ("shared income", "income"),
        ("groceries", "expense"),
        ("utilities", "expense"),
        ("rent or mortgage", "expense"),
        ("household equity", "equity"),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_household_has_no_cost_of_sales() {
        assert!(!TEMPLATE
            .purposes
            .iter()
            .any(|(purpose, _)| purpose.contains("cost of sales")));
    }
}
