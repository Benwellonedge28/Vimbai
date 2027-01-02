//! The personal template: spending and personal holdings, with no company accounts required. Obligations such as loans
//! still have their place.

use super::Template;

pub const TEMPLATE: Template = Template {
    id: "personal",
    version: 1,
    purposes: &[
        ("current account", "asset"),
        ("savings", "asset"),
        ("investments", "asset"),
        ("loans", "liability"),
        ("salary", "income"),
        ("living costs", "expense"),
        ("net worth", "equity"),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obligations_are_not_suppressed() {
        assert!(TEMPLATE
            .purposes
            .iter()
            .any(|(_, category)| *category == "liability"));
    }
}
