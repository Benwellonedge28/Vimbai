//! Acquisition accounting: the approved acquisition date, scope, consideration and measurement evidence are all bound
//! before anything takes effect.

use vimbai_common::Money;

pub struct Acquisition {
    pub date: String,
    pub scope: Vec<String>,
    pub consideration: Money,
}

pub fn bind(
    date: Option<&str>,
    scope: &[&str],
    consideration: Option<&Money>,
    measured: bool,
) -> Result<Acquisition, String> {
    let date = date.ok_or("The acquisition date has not been approved.")?;
    let consideration = consideration.ok_or("The consideration is not known.")?;
    if scope.is_empty() || !measured {
        return Err("The acquired scope and its measurement are needed.".into());
    }
    Ok(Acquisition {
        date: date.into(),
        scope: scope.iter().map(|item| (*item).to_owned()).collect(),
        consideration: consideration.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_element_is_bound_first() {
        let price = Money::parse("1000").unwrap();
        assert!(bind(Some("2027-01-15"), &["sub-b"], Some(&price), true).is_ok());
        assert!(bind(None, &["sub-b"], Some(&price), true).is_err());
        assert!(bind(Some("2027-01-15"), &["sub-b"], Some(&price), false).is_err());
    }
}
