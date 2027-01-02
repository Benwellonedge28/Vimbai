//! Policy alignment: members on compatible measurement bases, or separately evidenced adjustments that align them, with
//! the originals kept.

use vimbai_common::Money;

pub struct Aligned {
    pub original: Money,
    pub adjustment: Money,
    pub aligned: Money,
}

pub fn align(
    member_basis: &str,
    group_basis: &str,
    original: &Money,
    evidenced_adjustment: Option<&Money>,
) -> Result<Aligned, String> {
    if member_basis == group_basis {
        return Ok(Aligned {
            original: original.clone(),
            adjustment: Money::zero(),
            aligned: original.clone(),
        });
    }
    let adjustment = evidenced_adjustment.ok_or_else(|| {
        format!(
            "The member uses {member_basis}; an evidenced adjustment to {group_basis} is needed."
        )
    })?;
    Ok(Aligned {
        original: original.clone(),
        adjustment: adjustment.clone(),
        aligned: original.plus(adjustment),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_different_basis_needs_an_evidenced_adjustment() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(align("fifo", "average", &money("100"), None).is_err());
        let aligned = align("fifo", "average", &money("100"), Some(&money("-4"))).unwrap();
        assert_eq!(
            (aligned.original, aligned.aligned),
            (money("100"), money("96"))
        );
    }
}
