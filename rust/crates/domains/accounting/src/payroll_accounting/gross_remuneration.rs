//! Gross remuneration: the approved run total, checked against its exact components. If a component is missing the run
//! is not fully qualified.

use vimbai_common::Money;

pub fn qualify(total: &Money, components: &[Option<Money>]) -> Result<(), String> {
    let mut sum = Money::zero();
    for component in components {
        sum = sum.plus(
            component
                .as_ref()
                .ok_or("A component of gross pay is missing.")?,
        );
    }
    if &sum != total {
        return Err("The components do not add up to the run total.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_component_blocks_qualification() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(qualify(&money("240"), &[Some(money("200")), Some(money("40"))]).is_ok());
        assert!(qualify(&money("240"), &[Some(money("200")), None]).is_err());
        assert!(qualify(&money("240"), &[Some(money("200"))]).is_err());
    }
}
