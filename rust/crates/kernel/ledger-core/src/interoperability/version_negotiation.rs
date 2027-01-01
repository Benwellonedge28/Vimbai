//! Choosing an encoding to exchange records in. Only an encoding that keeps amounts exact may carry amounts; one that shares a name but
//! loses digits is refused for them.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Encoding {
    pub name: String,
    pub version: u32,
    pub exact_decimals: bool,
}

/// The first encoding offered that both sides know and that keeps amounts exact.
pub fn negotiate<'a>(offered: &'a [Encoding], known: &[Encoding]) -> Option<&'a Encoding> {
    offered
        .iter()
        .find(|one| one.exact_decimals && known.contains(one))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_format_with_the_right_name_that_loses_digits_is_not_chosen() {
        let exact = Encoding {
            name: "ledger-json".into(),
            version: 2,
            exact_decimals: true,
        };
        let lossy = Encoding {
            name: "ledger-json".into(),
            version: 1,
            exact_decimals: false,
        };
        let known = [exact.clone(), lossy.clone()];
        assert_eq!(
            negotiate(&[lossy.clone(), exact.clone()], &known),
            Some(&exact)
        );
        assert_eq!(negotiate(std::slice::from_ref(&lossy), &known), None);
    }
}
