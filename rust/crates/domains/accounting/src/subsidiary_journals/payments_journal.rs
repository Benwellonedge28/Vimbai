//! The subsidiary payments journal: outflows qualified by verified settlement, or clearly marked provisional. No money is
//! moved from here; an outflow with no settlement proof stays unqualified.

#[derive(Debug, PartialEq, Eq)]
pub enum Outflow {
    Qualified,
    Provisional,
}

pub fn qualify(settlement_proof: Option<&str>) -> Outflow {
    if settlement_proof.is_some() {
        Outflow::Qualified
    } else {
        Outflow::Provisional
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_proof_no_qualification() {
        assert_eq!(qualify(None), Outflow::Provisional);
        assert_eq!(qualify(Some("bank-stmt-7")), Outflow::Qualified);
    }
}
