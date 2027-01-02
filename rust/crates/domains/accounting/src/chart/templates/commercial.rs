//! The commercial template: candidate purposes for trading, services and inventory. It grants no posting and sets no tax
//! rate.

use super::Template;

pub const TEMPLATE: Template = Template {
    id: "commercial",
    version: 1,
    purposes: &[
        ("cash", "asset"),
        ("bank", "asset"),
        ("trade receivables", "asset"),
        ("inventory", "asset"),
        ("trade payables", "liability"),
        ("sales", "income"),
        ("service income", "income"),
        ("cost of sales", "expense"),
        ("operating expenses", "expense"),
        ("owner capital", "equity"),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_names_purposes_not_tax_rates() {
        assert!(TEMPLATE
            .purposes
            .iter()
            .all(|(purpose, _)| !purpose.contains('%')));
        assert!(TEMPLATE
            .purposes
            .iter()
            .any(|(purpose, _)| *purpose == "inventory"));
    }
}
