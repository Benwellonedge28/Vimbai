//! The subsidiary adjustment journal: accepts authorised corrections that link to the effect they adjust and explain
//! themselves. A proposed adjustment to a committed journal leaves the journal in place and the adjustment provisional.

#[derive(Debug, PartialEq, Eq)]
pub enum Adjustment {
    Provisional { adjusts: String },
    Accepted { adjusts: String },
}

pub fn accept(
    adjusts: Option<&str>,
    explanation: Option<&str>,
    authorised: bool,
    replaces_history: bool,
) -> Result<Adjustment, String> {
    if replaces_history {
        return Err("An adjustment cannot replace history.".into());
    }
    let adjusts = adjusts
        .ok_or("The adjustment does not link to an effect.")?
        .to_owned();
    explanation.ok_or("The adjustment is not explained.")?;
    Ok(if authorised {
        Adjustment::Accepted { adjusts }
    } else {
        Adjustment::Provisional { adjusts }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unauthorised_adjustment_stays_provisional() {
        assert_eq!(
            accept(Some("J1"), Some("price"), false, false).unwrap(),
            Adjustment::Provisional {
                adjusts: "J1".into()
            }
        );
        assert!(accept(Some("J1"), Some("price"), true, true).is_err());
    }
}
