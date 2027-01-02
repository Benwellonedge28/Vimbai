//! Principal or agent: gross or net is decided from documented control facts under the approved basis. Cash passing
//! through a party does not change it.

#[derive(Debug, PartialEq, Eq)]
pub enum Basis {
    Gross,
    Net,
}

pub fn basis(controls_before_transfer: bool, _cash_passed_through: bool) -> Basis {
    if controls_before_transfer {
        Basis::Gross
    } else {
        Basis::Net
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cash_flow_does_not_decide() {
        assert_eq!(basis(false, true), Basis::Net);
        assert_eq!(basis(true, false), Basis::Gross);
    }
}
