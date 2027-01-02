//! Timeliness: observations are tagged with their evidence cutoff and any known late arrival. A refresh window that has
//! passed affects whether a report is ready; it never rewrites results already issued.

pub struct Observation {
    pub cutoff: String,
    pub late: bool,
}

pub fn ready(observations: &[Observation], refresh_until: &str, now: &str) -> Result<(), String> {
    if now > refresh_until {
        return Err("The refresh window has passed; refresh before issuing.".into());
    }
    if observations.iter().any(|observation| observation.late) {
        return Err("Some evidence is known to be arriving late.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_expired_window_blocks_readiness() {
        let on_time = [Observation {
            cutoff: "2027-01-31".into(),
            late: false,
        }];
        assert!(ready(&on_time, "2027-02-05", "2027-02-03").is_ok());
        assert!(ready(&on_time, "2027-02-05", "2027-02-06").is_err());
        assert!(ready(
            &[Observation {
                cutoff: "2027-01-31".into(),
                late: true
            }],
            "2027-02-05",
            "2027-02-03"
        )
        .is_err());
    }
}
