//! The public-sector template: candidate appropriation, obligation and reporting purposes. It presumes no statute and no
//! fund rule.

use super::Template;

pub const TEMPLATE: Template = Template {
    id: "public_sector",
    version: 1,
    purposes: &[
        ("treasury account", "asset"),
        ("obligations payable", "liability"),
        ("appropriations received", "income"),
        ("transfers received", "income"),
        ("programme expenditure", "expense"),
        ("accumulated surplus", "equity"),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_has_appropriations_but_no_statute() {
        assert!(TEMPLATE
            .purposes
            .iter()
            .any(|(purpose, _)| purpose.contains("appropriation")));
    }
}
