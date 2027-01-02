//! Backdated events: the original posting and knowledge times are recorded alongside the backdated effective date, with the
//! approved treatment that allowed it.

pub struct Backdated<'a> {
    pub recorded: &'a str,
    pub effective: &'a str,
    pub treatment: Option<&'a str>,
}

pub fn accept<'a>(
    recorded: &'a str,
    effective: &'a str,
    treatment: Option<&'a str>,
) -> Result<Backdated<'a>, String> {
    if effective > recorded {
        return Err("An effective date after the recording date is not backdating.".into());
    }
    treatment.ok_or("Backdating needs an approved treatment.")?;
    Ok(Backdated {
        recorded,
        effective,
        treatment,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_dates_are_kept() {
        let event = accept("2027-03-05", "2027-02-28", Some("late invoice policy")).unwrap();
        assert_eq!(
            (event.recorded, event.effective),
            ("2027-03-05", "2027-02-28")
        );
        assert!(accept("2027-03-05", "2027-02-28", None).is_err());
    }
}
