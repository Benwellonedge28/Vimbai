//! Recognising an asset needs accepted control, a measurement, and the ready-for-use date, each as its own evidence. The
//! asset is recorded without inventing when it became ready.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct Recognised {
    pub cost: Money,
    pub ready_on: Option<String>,
}

pub fn recognise(
    control: bool,
    cost: Option<&Money>,
    ready_on: Option<&str>,
) -> Result<Recognised, String> {
    if !control {
        return Err("There is no accepted evidence of control.".into());
    }
    let cost = cost.ok_or("There is no measurement of cost.")?;
    Ok(Recognised {
        cost: cost.clone(),
        ready_on: ready_on.map(str::to_owned),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readiness_is_not_invented() {
        let asset = recognise(true, Some(&Money::parse("120").unwrap()), None).unwrap();
        assert_eq!(asset.ready_on, None);
        assert!(recognise(false, Some(&Money::parse("120").unwrap()), None).is_err());
    }
}
