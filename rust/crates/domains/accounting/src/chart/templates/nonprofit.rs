//! The nonprofit template: unrestricted, restricted and designated purposes, leaving the approved fund classification as
//! it is.

use super::Template;

pub const TEMPLATE: Template = Template {
    id: "nonprofit",
    version: 1,
    purposes: &[
        ("bank", "asset"),
        ("donations unrestricted", "income"),
        ("donations restricted", "income"),
        ("grants", "income"),
        ("programme costs", "expense"),
        ("unrestricted funds", "equity"),
        ("restricted funds", "equity"),
        ("designated funds", "equity"),
    ],
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restricted_and_unrestricted_are_kept_apart() {
        assert!(TEMPLATE
            .purposes
            .iter()
            .any(|(purpose, _)| *purpose == "restricted funds"));
        assert!(TEMPLATE
            .purposes
            .iter()
            .any(|(purpose, _)| *purpose == "unrestricted funds"));
    }
}
