//! A figure worked out from the ledger is compared with another only when both came from the same cut by the same edition of the same
//! working-out. Two reports of ten dollars made two different ways are not the same ten dollars.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Derived {
    pub cut: u64,
    pub transform_edition: u32,
    pub amount: vimbai_common::Money,
}

pub fn comparable(a: &Derived, b: &Derived) -> Result<(), &'static str> {
    if a.cut != b.cut {
        return Err("worked out from different points");
    }
    if a.transform_edition != b.transform_edition {
        return Err("worked out by different editions");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn two_tens_from_different_editions_are_not_compared() {
        let ten = |edition| Derived {
            cut: 40,
            transform_edition: edition,
            amount: Money::parse("10").unwrap(),
        };
        assert_eq!(
            comparable(&ten(1), &ten(2)),
            Err("worked out by different editions")
        );
        assert!(comparable(&ten(1), &ten(1)).is_ok());
    }
}
